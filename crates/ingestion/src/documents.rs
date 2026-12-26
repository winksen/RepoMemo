//! Text extraction and previews for business documents: Word, Excel,
//! PowerPoint, PDF, OneNote and Outlook messages.
//!
//! Everything here only reads bytes. Nothing is executed, no macros run and no
//! external references are followed. Archive members are read through the
//! bounded ZIP reader in the parent module, so a hostile file cannot expand
//! without limit.

use std::collections::{HashMap, HashSet, VecDeque};
use std::io::{Cursor, Read};
use std::panic::AssertUnwindSafe;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

use anyhow::{bail, Context, Result};
use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;
use repomemo_domain::{
    ArtifactType, DocumentPreview, DocumentReading, EmailAttachmentInfo, MailThread, SheetPreview, SheetTable,
    SlidePreview, TableColumn, TableColumnKind,
};
use serde::{Deserialize, Serialize};

use super::attachments::MailAttachment;
use pdf_extract::encryption::DecryptionError;

use super::budget::within_budget;
use super::reader::{read_in_process, RequestKind};
use super::{extension, extract_word_outline, extract_word_text, read_zip_member, zip_entry_names};

const MAX_SHEET_ROWS: usize = 50_000;
const MAX_SHEET_COLUMNS: usize = 256;
const MAX_CELL_CHARS: usize = 2_000;
const MAX_SHEETS: usize = 50;
/// The most text the tables of one workbook hold together; a sheet past it is only read as text.
const MAX_TABLE_BYTES: usize = 16 * 1024 * 1024;
const MAX_SLIDES: usize = 500;
pub(crate) const MAX_INDEX_CHARS: usize = 12 * 1024 * 1024;
const MAX_STREAM_BYTES: u64 = 64 * 1024 * 1024;

const PREVIEW_ROWS: usize = 100;

/// File names of the last readings that were started, for tests that must show
/// a request started none.
const RECENT_READINGS: usize = 512;
static STARTED_READINGS: AtomicU64 = AtomicU64::new(0);
static RECENT_NAMES: Mutex<VecDeque<String>> = Mutex::new(VecDeque::new());

/// Readings (text or preview) started since the program began.
pub fn started_readings() -> u64 {
    STARTED_READINGS.load(Ordering::Relaxed)
}

/// How many of the last readings were of a file with this name.
pub fn recent_readings_of(name: &str) -> usize {
    RECENT_NAMES
        .lock()
        .map_or(0, |names| names.iter().filter(|recent| recent.as_str() == name).count())
}

fn note_reading(name: &str) {
    STARTED_READINGS.fetch_add(1, Ordering::Relaxed);
    if let Ok(mut names) = RECENT_NAMES.lock() {
        if names.len() >= RECENT_READINGS {
            names.pop_front();
        }
        names.push_back(name.to_owned());
    }
}
const PREVIEW_COLUMNS: usize = 30;
const PREVIEW_CELL_CHARS: usize = 200;
const PREVIEW_SHEETS: usize = 10;
const PREVIEW_SLIDES: usize = 100;
const PREVIEW_TEXT_CHARS: usize = 200_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentKind {
    Word,
    Excel,
    PowerPoint,
    Pdf,
    OneNote,
    Email,
    /// Read by `converted.rs` as text with headings (V0.14.46).
    Converted,
}

impl DocumentKind {
    /// The label stored as the artifact language and shown in the interface.
    pub fn label(self) -> &'static str {
        match self {
            Self::Word => "Word",
            Self::Excel => "Excel",
            Self::PowerPoint => "PowerPoint",
            Self::Pdf => "PDF",
            Self::OneNote => "OneNote",
            Self::Email => "Email",
            Self::Converted => "Text",
        }
    }
}

pub fn document_kind(path: &Path) -> Option<DocumentKind> {
    match extension(path)?.as_str() {
        "doc" | "docx" | "odt" | "rtf" => Some(DocumentKind::Word),
        "xlsx" | "xlsm" | "xls" | "csv" | "tsv" | "ods" => Some(DocumentKind::Excel),
        "pptx" | "ppt" | "odp" => Some(DocumentKind::PowerPoint),
        "pdf" => Some(DocumentKind::Pdf),
        "one" => Some(DocumentKind::OneNote),
        "eml" | "msg" => Some(DocumentKind::Email),
        "epub" | "pst" | "mbox" | "plantuml" | "puml" | "mmd" | "drawio" | "ndjson" | "jsonl" | "vcf" | "ics"
        | "vtt" | "srt" | "ipynb" | "log" | "xml" | "htm" | "html" | "rst" | "adoc" | "asciidoc" | "org" | "tex" => {
            Some(DocumentKind::Converted)
        }
        _ => None,
    }
}

pub fn is_document(path: &Path) -> bool {
    document_kind(path).is_some()
}

pub fn document_extensions() -> &'static [&'static str] {
    &[
        "doc", "docx", "xlsx", "xlsm", "xls", "pptx", "ppt", "pdf", "one", "eml", "msg", "pst", "mbox", "plantuml",
        "puml", "mmd", "drawio", "ndjson", "jsonl", "vcf", "ics", "vtt", "srt", "tex", "org", "asciidoc", "adoc",
        "rst", "html", "htm", "xml", "log", "ipynb", "epub", "rtf", "ods", "odp", "odt", "tsv", "csv",
    ]
}

/// Searchable text for any supported business document, or `None` for other
/// file types. A document with no readable text (for example a scanned PDF)
/// yields an empty string rather than an error.
pub fn extract_document_text(path: &Path, bytes: &[u8]) -> Result<Option<String>> {
    Ok(read_document(path, bytes)?.map(|read| read.text))
}

/// What a document holds.
#[derive(Debug, Serialize, Deserialize)]
pub struct DocumentRead {
    pub text: String,
    /// How much of the file the text is (V0.14.16).
    pub reading: DocumentReading,
    /// The sheets of a workbook that hold a header and rows (V0.14.18).
    pub tables: Vec<SheetTable>,
}

/// The text of [`extract_document_text`], with how much of the file it is and its tables.
pub fn read_document(path: &Path, bytes: &[u8]) -> Result<Option<DocumentRead>> {
    if document_kind(path).is_none() {
        return Ok(None);
    }
    let name = file_name(path);
    note_reading(&name);
    if let Some(answer) = read_in_process(RequestKind::Text, "document reader", &name, bytes) {
        let answer = answer?;
        return serde_json::from_slice(&answer).context("The document reader gave an answer that could not be read.");
    }
    let (path, bytes) = (path.to_path_buf(), bytes.to_vec());
    within_budget("document reader", move || read_document_text(&path, &bytes))
}

/// The file name alone: all a reader needs to tell the kind, and no folder of this server.
fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// The reader process's side of [`read_document`]: what the document holds, as JSON.
pub(crate) fn serve_text(path: &Path, bytes: &[u8]) -> Result<Vec<u8>> {
    Ok(serde_json::to_vec(&read_document_text(path, bytes)?)?)
}

/// The reader process's side of [`document_preview`]: the preview, as JSON.
pub(crate) fn serve_preview(path: &Path, bytes: &[u8]) -> Result<Vec<u8>> {
    Ok(serde_json::to_vec(&read_document_preview(path, bytes))?)
}

/// How the sentence starts about attachments that could be files of their own (V0.14.36). It goes when they are.
pub const ATTACHMENTS_APART: &str = "The attachments are not read";

/// What the file's page says of one that opens only with a password (V0.14.39).
pub const PROTECTED: &str =
    "The file is protected by a password, so none of its text was read. Upload a copy without the password.";

/// Whether an Office file opens only with a password. A new one is then wrapped in the container of the old ones.
fn needs_password(path: &Path, bytes: &[u8]) -> bool {
    if matches!(extension(path).as_deref(), Some("odt" | "odp" | "ods")) {
        return crate::odf::needs_password(bytes);
    }
    let Ok(mut file) = cfb::CompoundFile::open(Cursor::new(bytes)) else {
        return false;
    };
    match extension(path).as_deref() {
        // A flag of the first block says that the text is encrypted.
        Some("doc") => msg_stream(&mut file, "/WordDocument")
            .and_then(|data| data.get(11).copied())
            .is_some_and(|flags| flags & 1 == 1),
        // The FILEPASS record comes right after the first ones.
        Some("xls") => {
            let Some(data) = msg_stream(&mut file, "/Workbook").or_else(|| msg_stream(&mut file, "/Book")) else {
                return false;
            };
            let mut rest = &data[..];
            for _ in 0..20 {
                let Some((head, after)) = rest.split_first_chunk::<4>() else {
                    return false;
                };
                if head[..2] == [0x2f, 0] {
                    return true;
                }
                let length = u16::from_le_bytes([head[2], head[3]]) as usize;
                rest = after.get(length..).unwrap_or_default();
            }
            false
        }
        Some("ppt") => file.is_stream("/EncryptedSummary"),
        _ => file.is_stream("/EncryptedPackage"),
    }
}

fn read_document_text(path: &Path, bytes: &[u8]) -> Result<Option<DocumentRead>> {
    let Some(kind) = document_kind(path) else {
        return Ok(None);
    };
    let mut reading = DocumentReading::default();
    if needs_password(path, bytes) {
        reading.left_out.push(PROTECTED.to_owned());
        return Ok(Some(DocumentRead {
            text: String::new(),
            reading,
            tables: Vec::new(),
        }));
    }
    let mut tables = Vec::new();
    let left_out = &mut reading.left_out;
    let text = match kind {
        DocumentKind::Word => match extract_word_outline(path, bytes)? {
            Some(text) => text,
            None => return Ok(None),
        },
        DocumentKind::Excel => {
            let sheets = read_sheets(path, bytes, left_out)?;
            reading.sheets = Some(sheets.len() as i64);
            let filled = |sheet: &ParsedSheet| sheet.rows.iter().filter(|row| holds_something(row)).count() as i64;
            reading.rows = Some(sheets.iter().map(filled).sum());
            let mut text = sheets_to_text(&sheets);
            if let Some(names) = named_ranges(bytes, &sheets) {
                text.push_str("\n\n");
                text.push_str(&sheets_to_text(&[names]));
            }
            tables = sheet_tables(sheets, left_out);
            text
        }
        DocumentKind::PowerPoint => match extension(path).as_deref() {
            Some("ppt") => legacy_ppt_text(bytes, left_out)?,
            _ => {
                let slides = read_slides(path, bytes, left_out)?;
                reading.slides = Some(slides.len() as i64);
                slides_to_text(&slides)
            }
        },
        DocumentKind::Pdf => {
            let (text, pages) = pdf_text(bytes, left_out)?;
            reading.pages = pages;
            text
        }
        DocumentKind::OneNote => crate::onenote::section_text(path, bytes, true).unwrap_or_else(|| onenote_text(bytes)),
        DocumentKind::Converted => crate::converted::text(path, bytes, left_out)?,
        DocumentKind::Email => {
            let email = read_email(path, bytes)?;
            let is_read = |file: &&EmailAttachmentInfo| super::detect_artifact_type(Path::new(&file.name)).is_some();
            let (read, other): (Vec<_>, Vec<_>) = email.attachments.iter().partition(is_read);
            for (files, sentence) in [
                (read, ATTACHMENTS_APART),
                (other, "Attachments of a kind that is not read"),
            ] {
                if files.is_empty() {
                    continue;
                }
                let names: Vec<&str> = files.iter().take(5).map(|file| file.name.as_str()).collect();
                let more = files.len() - names.len();
                left_out.push(format!(
                    "{sentence}: {}{}.",
                    names.join(", "),
                    if more > 0 {
                        format!(" and {more} more")
                    } else {
                        String::new()
                    }
                ));
            }
            email_to_text(&email)
        }
    };
    let (text, cut) = truncate_chars(&text, MAX_INDEX_CHARS);
    if cut {
        reading.left_out.push(format!(
            "The text after its first {} characters was not read.",
            grouped(MAX_INDEX_CHARS)
        ));
    }
    reading.characters = text.chars().count() as i64;
    Ok(Some(DocumentRead { text, reading, tables }))
}

/// A preview for the reader. Never fails: a file that cannot be read yields
/// `Unavailable` with the reason, so the client can still offer to open it.
pub fn document_preview(path: &Path, bytes: &[u8]) -> DocumentPreview {
    if document_kind(path).is_none() {
        return unavailable("This file type has no preview.");
    }
    let name = file_name(path);
    note_reading(&name);
    if let Some(answer) = read_in_process(RequestKind::Preview, "preview reader", &name, bytes) {
        return answer
            .and_then(|answer| {
                serde_json::from_slice::<DocumentPreview>(&answer)
                    .context("The preview reader gave an answer that could not be read.")
            })
            .unwrap_or_else(|error| unavailable(&format!("{error:#}")));
    }
    let (path, bytes) = (path.to_path_buf(), bytes.to_vec());
    within_budget("preview reader", move || Ok(read_document_preview(&path, &bytes)))
        .unwrap_or_else(|error| unavailable(&format!("{error:#}")))
}

fn read_document_preview(path: &Path, bytes: &[u8]) -> DocumentPreview {
    let Some(kind) = document_kind(path) else {
        return unavailable("This file type has no preview.");
    };
    if needs_password(path, bytes) {
        return unavailable("The file is protected by a password, so it has no preview.");
    }
    let result: Result<DocumentPreview> = (|| match kind {
        DocumentKind::Word => {
            let text = extract_word_text(path, bytes)?.unwrap_or_default();
            Ok(text_preview(text, false))
        }
        DocumentKind::Excel => {
            let sheets = read_sheets(path, bytes, &mut Vec::new())?;
            let total_sheets = sheets.len();
            Ok(DocumentPreview::Sheets {
                sheets: sheets.into_iter().take(PREVIEW_SHEETS).map(sheet_preview).collect(),
                total_sheets,
            })
        }
        DocumentKind::PowerPoint => {
            if extension(path).as_deref() == Some("ppt") {
                return Ok(text_preview(legacy_ppt_text(bytes, &mut Vec::new())?, true));
            }
            let slides = read_slides(path, bytes, &mut Vec::new())?;
            let total_slides = slides.len();
            Ok(DocumentPreview::Slides {
                slides: slides.into_iter().take(PREVIEW_SLIDES).collect(),
                total_slides,
            })
        }
        DocumentKind::Pdf => {
            if !bytes.starts_with(b"%PDF-") {
                anyhow::bail!("The file is not a PDF.")
            }
            Ok(DocumentPreview::Pdf {
                page_count: pdf_page_count(bytes),
            })
        }
        DocumentKind::OneNote => Ok(match crate::onenote::section_text(path, bytes, false) {
            Some(text) => text_preview(text, false),
            None => text_preview(onenote_text(bytes), true),
        }),
        DocumentKind::Converted => {
            crate::converted::text(path, bytes, &mut Vec::new()).map(|text| text_preview(text, false))
        }
        DocumentKind::Email => {
            let email = read_email(path, bytes)?;
            let (body, truncated) = truncate_chars(&email.body, PREVIEW_TEXT_CHARS);
            Ok(DocumentPreview::Email {
                subject: email.subject,
                from: email.from,
                to: email.to,
                cc: email.cc,
                date: email.date,
                body,
                truncated,
                attachments: email.attachments,
            })
        }
    })();
    result.unwrap_or_else(|error| unavailable(&format!("{error:#}")))
}

fn unavailable(reason: &str) -> DocumentPreview {
    DocumentPreview::Unavailable {
        reason: reason.to_owned(),
    }
}

fn text_preview(text: String, approximate: bool) -> DocumentPreview {
    let (text, truncated) = truncate_chars(&text, PREVIEW_TEXT_CHARS);
    DocumentPreview::Text {
        text,
        truncated,
        approximate,
    }
}

fn truncate_chars(value: &str, limit: usize) -> (String, bool) {
    if value.chars().count() <= limit {
        return (value.to_owned(), false);
    }
    (value.chars().take(limit).collect(), true)
}

// ---------------------------------------------------------------------------
// XML helpers
// ---------------------------------------------------------------------------

fn local(name: &str) -> &str {
    name.rsplit(':').next().unwrap_or(name)
}

pub(crate) fn attribute(event: &BytesStart, key: &str) -> Option<String> {
    event.attributes().flatten().find_map(|attribute| {
        (local(attribute.key.as_ref()) == key)
            .then(|| {
                attribute
                    .normalized_value(quick_xml::XmlVersion::Implicit1_0)
                    .ok()
                    .map(|value| value.into_owned())
            })
            .flatten()
    })
}

pub(crate) fn push_reference(output: &mut String, reference: &quick_xml::events::BytesRef) {
    if let Ok(Some(character)) = reference.resolve_char_ref() {
        output.push(character);
        return;
    }
    if let Some(resolved) = quick_xml::escape::resolve_predefined_entity(reference.as_ref()) {
        output.push_str(resolved);
    }
}

pub(crate) fn xml_reader(bytes: &[u8]) -> Reader<&[u8]> {
    let mut reader = Reader::from_reader(bytes);
    reader.config_mut().trim_text(false);
    reader
}

// ---------------------------------------------------------------------------
// Excel
// ---------------------------------------------------------------------------

#[derive(Default)]
struct ParsedSheet {
    name: String,
    rows: Vec<Vec<String>>,
    /// The cells whose format shows more than their plain value, by row and column (V0.14.33).
    shown: HashMap<(usize, usize), String>,
    /// Whether people see the sheet, and the rows of it that they do not (V0.14.34).
    hidden: bool,
    hidden_rows: HashSet<usize>,
}

impl ParsedSheet {
    /// The name as it is read and shown.
    fn title(&self) -> String {
        format!(
            "{}{}",
            one_line_cell(&self.name),
            if self.hidden { HIDDEN_SHEET } else { "" }
        )
    }

    /// A row as people see it.
    fn shown_row(&self, at: usize) -> Vec<String> {
        let shown = |(column, cell): (usize, &String)| self.shown.get(&(at, column)).unwrap_or(cell).clone();
        self.rows[at].iter().enumerate().map(shown).collect()
    }
}

/// What follows the name of a sheet that people do not see.
pub const HIDDEN_SHEET: &str = " (hidden sheet)";

/// The sheets with a header and at least one row, as tables (V0.14.18).
fn sheet_tables(sheets: Vec<ParsedSheet>, left_out: &mut Vec<String>) -> Vec<SheetTable> {
    let mut room = MAX_TABLE_BYTES;
    let mut tables = Vec::new();
    for sheet in sheets {
        let mut rows = sheet.rows.into_iter().filter(|row| holds_something(row));
        let Some(header) = rows.next() else { continue };
        let rows: Vec<Vec<String>> = rows.collect();
        if rows.is_empty() {
            continue;
        }
        // Three bytes for the quotes and the comma around a cell.
        let size: usize = rows.iter().flatten().map(|cell| cell.len() + 3).sum();
        if size > room {
            left_out.push(format!("Sheet {}: too large to count or sum its rows.", sheet.name));
            continue;
        }
        room -= size;
        let width = rows.iter().map(Vec::len).max().unwrap_or(0).max(header.len());
        let columns = (0..width)
            .map(|at| TableColumn {
                name: header.get(at).map(|name| one_line_cell(name)).unwrap_or_default(),
                kind: column_kind(rows.iter().filter_map(|row| row.get(at))),
            })
            .collect();
        tables.push(SheetTable {
            name: sheet.name,
            columns,
            rows,
        });
    }
    tables
}

fn column_kind<'a>(cells: impl Iterator<Item = &'a String>) -> TableColumnKind {
    let mut kinds = cells
        .map(|cell| cell.trim())
        .filter(|cell| !cell.is_empty())
        .map(cell_kind);
    let Some(first) = kinds.next() else {
        return TableColumnKind::Text;
    };
    if kinds.all(|kind| kind == first) {
        first
    } else {
        TableColumnKind::Text
    }
}

fn cell_kind(cell: &str) -> TableColumnKind {
    let digits = cell.trim_start_matches(['-', '+']).as_bytes();
    // `007` is a code, not the number 7.
    let code = digits.len() > 1 && digits[0] == b'0' && digits[1].is_ascii_digit();
    let day = cell.as_bytes().get(..10).is_some_and(|day| {
        day.iter().enumerate().all(|(at, byte)| match at {
            4 | 7 => *byte == b'-',
            _ => byte.is_ascii_digit(),
        })
    });
    if matches!(cell, "TRUE" | "FALSE") {
        TableColumnKind::Boolean
    } else if !code && cell.parse::<f64>().is_ok_and(f64::is_finite) {
        TableColumnKind::Number
    } else if day {
        TableColumnKind::Date
    } else {
        TableColumnKind::Text
    }
}

/// `50000` as `50,000`.
fn grouped(number: usize) -> String {
    let digits = number.to_string();
    let mut text = String::new();
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

fn holds_something(row: &[String]) -> bool {
    row.iter().any(|cell| !cell.trim().is_empty())
}

/// Says what of a sheet of `rows` by `columns` is past the limits, and how many cells were shortened.
fn note_cut_sheet(left_out: &mut Vec<String>, name: &str, rows: usize, columns: usize, shortened: usize) {
    if rows > MAX_SHEET_ROWS {
        left_out.push(format!(
            "Sheet {name}: rows after the first {} of {} were not read.",
            grouped(MAX_SHEET_ROWS),
            grouped(rows)
        ));
    }
    if columns > MAX_SHEET_COLUMNS {
        left_out.push(format!(
            "Sheet {name}: columns after the first {MAX_SHEET_COLUMNS} of {} were not read.",
            grouped(columns)
        ));
    }
    if shortened > 0 {
        left_out.push(format!(
            "Sheet {name}: long cells were read up to {} characters ({} cut).",
            grouped(MAX_CELL_CHARS),
            grouped(shortened)
        ));
    }
}

fn note_cut_workbook(left_out: &mut Vec<String>, sheets: usize) {
    if sheets > MAX_SHEETS {
        left_out.push(format!(
            "Sheets after the first {MAX_SHEETS} of {sheets} were not read."
        ));
    }
}

fn read_sheets(path: &Path, bytes: &[u8], left_out: &mut Vec<String>) -> Result<Vec<ParsedSheet>> {
    match extension(path).as_deref() {
        Some("xls") => {
            let workbook = calamine::open_workbook_from_rs(Cursor::new(bytes));
            let workbook: calamine::Xls<_> = workbook.context("could not read the legacy Excel workbook")?;
            read_workbook(workbook, left_out)
        }
        Some("ods") => {
            let workbook = calamine::open_workbook_from_rs(Cursor::new(bytes));
            let workbook: calamine::Ods<_> = workbook.context("could not read the OpenDocument workbook")?;
            read_workbook(workbook, left_out)
        }
        Some("csv" | "tsv") => {
            let name = path.file_stem().map(|name| name.to_string_lossy().into_owned());
            let rows = crate::csv::rows(&repomemo_domain::decode_text_lossy(bytes));
            Ok(vec![plain_sheet(name.unwrap_or_default(), rows, left_out)])
        }
        _ => read_xlsx(bytes, left_out),
    }
}

/// A sheet of plain cells, within the limits of a workbook.
fn plain_sheet(name: String, mut rows: Vec<Vec<String>>, left_out: &mut Vec<String>) -> ParsedSheet {
    let width = rows.iter().map(Vec::len).max().unwrap_or(0);
    let height = rows.len();
    rows.truncate(MAX_SHEET_ROWS);
    let mut shortened = 0;
    for row in &mut rows {
        row.truncate(MAX_SHEET_COLUMNS);
        for cell in row {
            let (text, cut) = truncate_chars(cell.trim(), MAX_CELL_CHARS);
            shortened += usize::from(cut);
            *cell = text;
        }
    }
    note_cut_sheet(left_out, &name, height, width, shortened);
    trim_trailing_empty_rows(&mut rows);
    ParsedSheet {
        name,
        rows,
        ..ParsedSheet::default()
    }
}

/// The sheets of a workbook that `calamine` reads: an old Excel one, or an OpenDocument one (V0.14.44).
fn read_workbook<'a, W: calamine::Reader<Cursor<&'a [u8]>>>(
    mut workbook: W,
    left_out: &mut Vec<String>,
) -> Result<Vec<ParsedSheet>> {
    use calamine::Data;
    let mut sheets = Vec::new();
    let worksheets = workbook.worksheets();
    let unseen = workbook.sheets_metadata().iter();
    let unseen = unseen.filter(|sheet| sheet.visible != calamine::SheetVisible::Visible);
    let hidden: HashSet<String> = unseen.map(|sheet| sheet.name.clone()).collect();
    note_cut_workbook(left_out, worksheets.len());
    for (name, range) in worksheets.into_iter().take(MAX_SHEETS) {
        let mut rows = Vec::new();
        let mut shortened = 0;
        for row in range.rows().take(MAX_SHEET_ROWS) {
            rows.push(
                row.iter()
                    .take(MAX_SHEET_COLUMNS)
                    .map(|cell| match cell {
                        Data::Empty => String::new(),
                        Data::DateTime(value) => excel_serial_text(value.as_f64()),
                        other => {
                            let (text, cut) = truncate_chars(&other.to_string(), MAX_CELL_CHARS);
                            shortened += usize::from(cut);
                            text
                        }
                    })
                    .collect::<Vec<_>>(),
            );
        }
        note_cut_sheet(left_out, &name, range.height(), range.width(), shortened);
        trim_trailing_empty_rows(&mut rows);
        let hidden = hidden.contains(&name);
        sheets.push(ParsedSheet {
            name,
            rows,
            hidden,
            ..ParsedSheet::default()
        });
    }
    Ok(sheets)
}

fn read_xlsx(bytes: &[u8], left_out: &mut Vec<String>) -> Result<Vec<ParsedSheet>> {
    let workbook = read_zip_member(bytes, "xl/workbook.xml").context("this does not look like an Excel workbook")?;
    let relationships = read_zip_member(bytes, "xl/_rels/workbook.xml.rels")?;
    let declared = workbook_sheets(&workbook)?;
    let targets = relationship_targets(&relationships)?;
    let shared = match read_zip_member(bytes, "xl/sharedStrings.xml") {
        Ok(xml) => shared_strings(&xml)?,
        Err(_) => Vec::new(),
    };
    let styles = read_zip_member(bytes, "xl/styles.xml")
        .map(|xml| cell_styles(&xml))
        .unwrap_or_default();

    let mut sheets = Vec::new();
    note_cut_workbook(left_out, declared.len());
    for (name, relationship, hidden) in declared.into_iter().take(MAX_SHEETS) {
        let Some(target) = targets.get(&relationship) else {
            left_out.push(format!("Sheet {name} was not found in the file."));
            continue;
        };
        let member = match target.strip_prefix('/') {
            Some(absolute) => absolute.to_owned(),
            None => format!("xl/{target}"),
        };
        let xml = match read_zip_member(bytes, &member) {
            Ok(xml) => xml,
            Err(error) => {
                left_out.push(format!("Sheet {name} was not read: {error:#}."));
                continue;
            }
        };
        let parsed = match parse_sheet_rows(&xml, &shared, &styles) {
            Ok(parsed) => parsed,
            Err(error) => {
                left_out.push(format!("Sheet {name} was not read: {error:#}."));
                continue;
            }
        };
        note_cut_sheet(left_out, &name, parsed.height, parsed.width, parsed.shortened);
        sheets.push(ParsedSheet {
            name,
            rows: parsed.rows,
            shown: parsed.shown,
            hidden,
            hidden_rows: parsed.hidden_rows,
        });
    }
    if sheets.is_empty() {
        bail!("The workbook has no readable sheets.");
    }
    Ok(sheets)
}

/// The names a workbook gives to its cells, as one more sheet of the text (V0.14.32): each with its place, and with its value when it
/// is one cell or no cell at all. The names Excel makes for itself, such as print areas, are left out.
/// shortcut: an old .xls file gives no names; calamine lists them if somebody misses them.
fn named_ranges(bytes: &[u8], sheets: &[ParsedSheet]) -> Option<ParsedSheet> {
    let xml = read_zip_member(bytes, "xl/workbook.xml").ok()?;
    let mut reader = xml_reader(&xml);
    let mut buffer = Vec::new();
    let mut names: Vec<(String, String)> = Vec::new();
    let mut in_name = false;
    loop {
        match reader.read_event_into(&mut buffer) {
            Ok(Event::Start(event)) if local(event.name().as_ref()) == "definedName" => {
                let name = attribute(&event, "name").unwrap_or_default();
                in_name = !name.starts_with("_xl") && attribute(&event, "hidden").as_deref() != Some("1");
                if in_name {
                    names.push((name, String::new()));
                }
            }
            Ok(Event::Text(text)) if in_name => {
                names
                    .iter_mut()
                    .last()
                    .into_iter()
                    .for_each(|name| name.1.push_str(&text.xml10_content()));
            }
            Ok(Event::GeneralRef(reference)) if in_name => {
                names
                    .iter_mut()
                    .last()
                    .into_iter()
                    .for_each(|name| push_reference(&mut name.1, &reference));
            }
            Ok(Event::End(event)) if local(event.name().as_ref()) == "definedName" => in_name = false,
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buffer.clear();
    }
    if names.is_empty() {
        return None;
    }
    let mut rows = vec![vec!["Name".to_owned(), "Place".to_owned(), "Value".to_owned()]];
    rows.extend(names.into_iter().take(MAX_SHEET_ROWS).map(|(name, refers)| {
        let Some((sheet, cells)) = refers.rsplit_once('!') else {
            return vec![name, String::new(), refers];
        };
        let sheet = sheet.trim_matches('\'').replace("\'\'", "\'");
        let cells = cells.replace('$', "");
        let row = cells
            .trim_start_matches(|letter: char| letter.is_ascii_alphabetic())
            .parse::<usize>()
            .ok();
        let value = sheets
            .iter()
            .find(|found| found.name == sheet)
            .zip(row.zip(column_index(&cells)))
            .and_then(|(found, (row, column))| found.rows.get(row.checked_sub(1)?)?.get(column));
        vec![name, format!("{sheet}!{cells}"), value.cloned().unwrap_or_default()]
    }));
    Some(ParsedSheet {
        name: "Named ranges".to_owned(),
        rows,
        ..ParsedSheet::default()
    })
}

/// Each sheet's name, its relationship, and whether it is hidden.
fn workbook_sheets(xml: &[u8]) -> Result<Vec<(String, String, bool)>> {
    let mut reader = xml_reader(xml);
    let mut buffer = Vec::new();
    let mut sheets = Vec::new();
    loop {
        match reader.read_event_into(&mut buffer) {
            Ok(Event::Start(event)) | Ok(Event::Empty(event)) if local(event.name().as_ref()) == "sheet" => {
                if let (Some(name), Some(id)) = (attribute(&event, "name"), attribute(&event, "id")) {
                    let hidden = attribute(&event, "state").is_some_and(|state| state != "visible");
                    sheets.push((name, id, hidden));
                }
            }
            Ok(Event::Eof) => break,
            Err(error) => bail!("invalid workbook.xml: {error}"),
            _ => {}
        }
        buffer.clear();
    }
    Ok(sheets)
}

fn relationship_targets(xml: &[u8]) -> Result<HashMap<String, String>> {
    let mut reader = xml_reader(xml);
    let mut buffer = Vec::new();
    let mut targets = HashMap::new();
    loop {
        match reader.read_event_into(&mut buffer) {
            Ok(Event::Start(event)) | Ok(Event::Empty(event)) if local(event.name().as_ref()) == "Relationship" => {
                if let (Some(id), Some(target)) = (attribute(&event, "Id"), attribute(&event, "Target")) {
                    targets.insert(id, target);
                }
            }
            Ok(Event::Eof) => break,
            Err(error) => bail!("invalid relationships: {error}"),
            _ => {}
        }
        buffer.clear();
    }
    Ok(targets)
}

fn shared_strings(xml: &[u8]) -> Result<Vec<String>> {
    let mut reader = xml_reader(xml);
    let mut buffer = Vec::new();
    let mut strings = Vec::new();
    let mut current = String::new();
    let mut in_item = false;
    let mut in_text = false;
    let mut in_phonetic = false;
    loop {
        match reader.read_event_into(&mut buffer) {
            Ok(Event::Start(event)) => match local(event.name().as_ref()) {
                "si" => {
                    in_item = true;
                    current.clear();
                }
                "rPh" => in_phonetic = true,
                "t" if in_item && !in_phonetic => in_text = true,
                _ => {}
            },
            Ok(Event::End(event)) => match local(event.name().as_ref()) {
                "si" => {
                    in_item = false;
                    // One more than a cell keeps, so that a cell it is in is known to be cut.
                    strings.push(clip(std::mem::take(&mut current), MAX_CELL_CHARS + 1));
                }
                "rPh" => in_phonetic = false,
                "t" => in_text = false,
                _ => {}
            },
            Ok(Event::Text(text)) if in_text => current.push_str(&text.xml10_content()),
            Ok(Event::GeneralRef(reference)) if in_text => push_reference(&mut current, &reference),
            Ok(Event::Eof) => break,
            Err(error) => bail!("invalid sharedStrings.xml: {error}"),
            _ => {}
        }
        buffer.clear();
    }
    Ok(strings)
}

/// How a cell shows its number.
#[derive(Clone, Default)]
enum CellStyle {
    #[default]
    Plain,
    /// With the format's code when it writes the month as a word.
    Date(Option<String>),
    /// With so many decimals.
    Percent(usize),
    Money(&'static str),
}

impl CellStyle {
    fn of(id: u32, code: Option<&str>) -> CellStyle {
        let code = code.unwrap_or(match id {
            9 => "0%",
            10 => "0.00%",
            15 => "d-mmm-yy",
            16 => "d-mmm",
            17 => "mmm-yy",
            _ => "",
        });
        if is_date_format(id, Some(code)) {
            return CellStyle::Date(plain_code(code).contains("mmm").then(|| code.to_owned()));
        }
        // The first part is for numbers above zero.
        let code = code.split(';').next().unwrap_or_default();
        if plain_code(code).contains('%') {
            let decimals = code
                .split_once('.')
                .map_or(0, |(_, rest)| rest.chars().take_while(|c| *c == '0').count());
            return CellStyle::Percent(decimals.min(10));
        }
        let money = ["€", "£", "¥", "CHF"].into_iter().find(|symbol| code.contains(symbol));
        let dollar = plain_code(code).contains('$') || code.contains("\"$\"") || code.contains("[$$");
        match money.or(dollar.then_some("$")) {
            Some(symbol) => CellStyle::Money(symbol),
            None => CellStyle::Plain,
        }
    }

    /// The number as it is shown, when that says more than the plain value.
    fn shown(&self, number: f64, plain: &str) -> Option<String> {
        match self {
            CellStyle::Percent(decimals) => Some(format!("{:.*}%", *decimals, number * 100.0)),
            CellStyle::Money(symbol) => Some(format!("{plain} {symbol}")),
            CellStyle::Date(Some(code)) if number >= 1.0 => Some(format!("{plain} ({})", date_in_words(number, code))),
            _ => None,
        }
    }
}

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const MOIS: [&str; 12] = [
    "janvier",
    "février",
    "mars",
    "avril",
    "mai",
    "juin",
    "juillet",
    "août",
    "septembre",
    "octobre",
    "novembre",
    "décembre",
];

/// `15 March 2023`, with the parts that the format shows.
/// shortcut: French when the format says so and English otherwise; add a list for another language people keep their files in.
fn date_in_words(serial: f64, code: &str) -> String {
    let (year, month, day) = civil_from_days(serial.floor() as i64 - 25_569);
    // `[$-40C]`: the last two digits are the language, whatever the country.
    let language = code.split_once("[$-").and_then(|(_, rest)| rest.split(']').next());
    let french = language.is_some_and(|language| language.to_ascii_uppercase().ends_with("0C"));
    let month = if french { MOIS } else { MONTHS }[month as usize - 1];
    let code = plain_code(code);
    let mut parts = Vec::new();
    if code.contains('d') {
        parts.push(day.to_string());
    }
    parts.push(month.to_owned());
    if code.contains('y') {
        parts.push(year.to_string());
    }
    parts.join(" ")
}

/// For each cell style index, how it shows a number.
fn cell_styles(xml: &[u8]) -> Vec<CellStyle> {
    let mut reader = xml_reader(xml);
    let mut buffer = Vec::new();
    let mut custom: HashMap<u32, String> = HashMap::new();
    let mut styles = Vec::new();
    let mut in_cell_xfs = false;
    loop {
        match reader.read_event_into(&mut buffer) {
            Ok(Event::Start(event)) | Ok(Event::Empty(event)) => match local(event.name().as_ref()) {
                "numFmt" => {
                    if let (Some(id), Some(code)) = (attribute(&event, "numFmtId"), attribute(&event, "formatCode")) {
                        if let Ok(id) = id.parse() {
                            custom.insert(id, code);
                        }
                    }
                }
                "cellXfs" => in_cell_xfs = true,
                "xf" if in_cell_xfs => {
                    let id = attribute(&event, "numFmtId")
                        .and_then(|value| value.parse::<u32>().ok())
                        .unwrap_or(0);
                    styles.push(CellStyle::of(id, custom.get(&id).map(String::as_str)));
                }
                _ => {}
            },
            Ok(Event::End(event)) if local(event.name().as_ref()) == "cellXfs" => in_cell_xfs = false,
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buffer.clear();
    }
    styles
}

fn is_date_format(id: u32, code: Option<&str>) -> bool {
    if matches!(id, 14..=22 | 27..=36 | 45..=47 | 50..=58) {
        return true;
    }
    let stripped = plain_code(code.unwrap_or_default());
    stripped.contains(['y', 'd', 'h', 's']) || (stripped.contains('m') && !stripped.contains(['0', '#']))
}

/// The code of a number format without what it quotes or puts in brackets, in small letters.
fn plain_code(code: &str) -> String {
    let mut stripped = String::new();
    let mut quoted = false;
    let mut bracketed = false;
    for character in code.chars() {
        match character {
            '"' => quoted = !quoted,
            '[' if !quoted => bracketed = true,
            ']' if !quoted => bracketed = false,
            _ if quoted || bracketed => {}
            _ => stripped.push(character.to_ascii_lowercase()),
        }
    }
    stripped
}

fn column_index(reference: &str) -> Option<usize> {
    let letters = reference
        .chars()
        .take_while(|character| character.is_ascii_alphabetic())
        .collect::<String>();
    if letters.is_empty() {
        return None;
    }
    let mut index = 0_usize;
    for character in letters.chars() {
        index = index * 26 + (character.to_ascii_uppercase() as usize - 'A' as usize + 1);
    }
    Some(index - 1)
}

/// A sheet's rows within the limits, with how far the sheet goes and how many of its cells were shortened.
#[derive(Default)]
struct SheetRows {
    rows: Vec<Vec<String>>,
    shown: HashMap<(usize, usize), String>,
    hidden_rows: HashSet<usize>,
    height: usize,
    width: usize,
    shortened: usize,
}

fn parse_sheet_rows(xml: &[u8], shared: &[String], styles: &[CellStyle]) -> Result<SheetRows> {
    let mut reader = xml_reader(xml);
    let mut buffer = Vec::new();
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut shown = HashMap::new();
    let mut hidden_rows = HashSet::new();
    let (mut height, mut width, mut shortened) = (0, 0, 0);
    let mut row_index = 0_usize;
    let mut next_column = 0_usize;

    let mut cell_type = String::new();
    let mut cell_style = 0_usize;
    let mut cell_column = 0_usize;
    let mut value = String::new();
    let mut in_cell = false;
    let mut in_value = false;
    let mut in_inline_text = false;

    loop {
        match reader.read_event_into(&mut buffer) {
            Ok(Event::Start(event)) => match local(event.name().as_ref()) {
                "row" => {
                    row_index = attribute(&event, "r")
                        .and_then(|value| value.parse::<usize>().ok())
                        .map(|number| number.saturating_sub(1))
                        .unwrap_or(rows.len());
                    next_column = 0;
                    if attribute(&event, "hidden").is_some_and(|hidden| matches!(hidden.as_str(), "1" | "true")) {
                        hidden_rows.insert(row_index);
                    }
                }
                "c" => {
                    in_cell = true;
                    value.clear();
                    cell_type = attribute(&event, "t").unwrap_or_default();
                    cell_style = attribute(&event, "s").and_then(|value| value.parse().ok()).unwrap_or(0);
                    cell_column = attribute(&event, "r")
                        .and_then(|reference| column_index(&reference))
                        .unwrap_or(next_column);
                }
                "v" if in_cell => in_value = true,
                "t" if in_cell => in_inline_text = true,
                _ => {}
            },
            Ok(Event::Text(text)) if in_value || in_inline_text => value.push_str(&text.xml10_content()),
            Ok(Event::GeneralRef(reference)) if in_value || in_inline_text => push_reference(&mut value, &reference),
            Ok(Event::End(event)) => match local(event.name().as_ref()) {
                "v" => in_value = false,
                "t" => in_inline_text = false,
                "c" => {
                    in_cell = false;
                    next_column = cell_column + 1;
                    if !value.trim().is_empty() {
                        height = height.max(row_index + 1);
                        width = width.max(cell_column + 1);
                    }
                    if row_index >= MAX_SHEET_ROWS || cell_column >= MAX_SHEET_COLUMNS {
                        buffer.clear();
                        continue;
                    }
                    let style = styles.get(cell_style).unwrap_or(&CellStyle::Plain);
                    let text = render_cell(&cell_type, &value, shared, matches!(style, CellStyle::Date(_)));
                    if text.is_empty() {
                        buffer.clear();
                        continue;
                    }
                    if let ("" | "n", Ok(number)) = (cell_type.as_str(), value.trim().parse::<f64>()) {
                        shown.extend(
                            style
                                .shown(number, &text)
                                .map(|shown| ((row_index, cell_column), shown)),
                        );
                    }
                    if rows.len() <= row_index {
                        rows.resize_with(row_index + 1, Vec::new);
                    }
                    let row = &mut rows[row_index];
                    if row.len() <= cell_column {
                        row.resize(cell_column + 1, String::new());
                    }
                    let (text, cut) = truncate_chars(&text, MAX_CELL_CHARS);
                    shortened += usize::from(cut);
                    row[cell_column] = text;
                }
                _ => {}
            },
            Ok(Event::Eof) => break,
            Err(error) => bail!("invalid worksheet XML: {error}"),
            _ => {}
        }
        buffer.clear();
    }
    trim_trailing_empty_rows(&mut rows);
    Ok(SheetRows {
        rows,
        shown,
        hidden_rows,
        height,
        width,
        shortened,
    })
}

fn render_cell(cell_type: &str, value: &str, shared: &[String], is_date: bool) -> String {
    match cell_type {
        "s" => value
            .trim()
            .parse::<usize>()
            .ok()
            .and_then(|index| shared.get(index))
            .cloned()
            .unwrap_or_default(),
        "str" | "inlineStr" | "e" | "d" => value.to_owned(),
        "b" => if value.trim() == "1" { "TRUE" } else { "FALSE" }.to_owned(),
        _ => {
            let trimmed = value.trim();
            let Ok(number) = trimmed.parse::<f64>() else {
                return trimmed.to_owned();
            };
            if is_date {
                excel_serial_text(number)
            } else if number.is_finite() && number.fract() == 0.0 && number.abs() < 1e15 {
                format!("{}", number as i64)
            } else {
                trimmed.to_owned()
            }
        }
    }
}

/// Converts an Excel date serial (1900 system) into readable text.
fn excel_serial_text(serial: f64) -> String {
    if !serial.is_finite() || serial < 0.0 {
        return serial.to_string();
    }
    let day_number = serial.floor() as i64;
    let seconds = ((serial - serial.floor()) * 86_400.0).round() as i64;
    let time = format!("{:02}:{:02}", seconds / 3600, (seconds % 3600) / 60);
    if day_number == 0 {
        return time;
    }
    // Days since 1899-12-30 (Excel's epoch, which absorbs its 1900 leap bug).
    let (year, month, day) = civil_from_days(day_number - 25_569);
    let date = format!("{year:04}-{month:02}-{day:02}");
    if seconds == 0 {
        date
    } else {
        format!("{date} {time}")
    }
}

/// Days since 1970-01-01 to a proleptic Gregorian date.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097);
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_part = (5 * day_of_year + 2) / 153;
    let day = (day_of_year - (153 * month_part + 2) / 5 + 1) as u32;
    let month = if month_part < 10 {
        month_part + 3
    } else {
        month_part - 9
    } as u32;
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

fn trim_trailing_empty_rows(rows: &mut Vec<Vec<String>>) {
    while rows.last().is_some_and(|row| row.iter().all(String::is_empty)) {
        rows.pop();
    }
}

fn clip(value: String, limit: usize) -> String {
    if value.chars().count() <= limit {
        value
    } else {
        value.chars().take(limit).collect()
    }
}

fn sheet_preview(sheet: ParsedSheet) -> SheetPreview {
    let sheet = ParsedSheet {
        rows: (0..sheet.rows.len()).map(|at| sheet.shown_row(at)).collect(),
        ..sheet
    };
    let name = sheet.title();
    let total_rows = sheet.rows.len();
    let total_columns = sheet.rows.iter().map(Vec::len).max().unwrap_or(0);
    let rows = sheet
        .rows
        .into_iter()
        .take(PREVIEW_ROWS)
        .map(|row| {
            let mut cells = row
                .into_iter()
                .take(PREVIEW_COLUMNS)
                .map(|cell| clip(cell, PREVIEW_CELL_CHARS))
                .collect::<Vec<_>>();
            cells.resize(total_columns.min(PREVIEW_COLUMNS), String::new());
            cells
        })
        .collect();
    SheetPreview {
        name,
        rows,
        total_rows,
        total_columns,
    }
}

/// A table this wide or narrower names the column of every cell.
const NAMED_COLUMNS: usize = 6;

/// A sheet as text: its name, its first row with something in it (the header), then a line for each row after it. In a
/// narrow table each cell says its column (`Item: R&D; Due: 2023-03-15`), so a row is understood on its own; a wide one
/// keeps the `a | b | c` form. The indexer repeats the name and the header above each passage (V0.11.278).
fn sheets_to_text(sheets: &[ParsedSheet]) -> String {
    let mut text = String::new();
    for sheet in sheets {
        text.push_str(&format!("Sheet: {}\n", sheet.title()));
        let narrow = sheet.rows.iter().all(|row| row.len() <= NAMED_COLUMNS);
        let mut filled = (0..sheet.rows.len()).filter(|at| holds_something(&sheet.rows[*at]));
        if let Some(header) = filled.next() {
            let header = sheet.shown_row(header);
            text.push_str(&row_to_text(&header, &[]));
            text.push('\n');
            let names: &[String] = if narrow { &header } else { &[] };
            for row in filled {
                if sheet.hidden_rows.contains(&row) {
                    text.push_str("(hidden row) ");
                }
                text.push_str(&row_to_text(&sheet.shown_row(row), names));
                text.push('\n');
                // The caller cuts the text; four bytes hold the widest character.
                if text.len() > MAX_INDEX_CHARS * 4 {
                    break;
                }
            }
        }
        text.push('\n');
        if text.len() > MAX_INDEX_CHARS * 4 {
            break;
        }
    }
    text.trim().to_owned()
}

/// One row on one line: the cells that hold something, each after its column's name when there is one.
fn row_to_text(row: &[String], names: &[String]) -> String {
    let cells = row
        .iter()
        .enumerate()
        .filter(|(_, cell)| !cell.trim().is_empty())
        .map(
            |(column, cell)| match names.get(column).filter(|name| !name.trim().is_empty()) {
                Some(name) => format!("{}: {}", one_line_cell(name), one_line_cell(cell)),
                None => one_line_cell(cell),
            },
        )
        .collect::<Vec<_>>();
    cells.join(if names.is_empty() { " | " } else { "; " })
}

/// A cell may hold line breaks; a row may not.
fn one_line_cell(cell: &str) -> String {
    cell.split(['\r', '\n'])
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

// ---------------------------------------------------------------------------
// PowerPoint
// ---------------------------------------------------------------------------

fn read_slides(path: &Path, bytes: &[u8], left_out: &mut Vec<String>) -> Result<Vec<SlidePreview>> {
    if extension(path).as_deref() == Some("odp") {
        return crate::odf::slides(bytes);
    }
    let mut numbered = zip_entry_names(bytes)?
        .into_iter()
        .filter_map(|name| {
            let number = name
                .strip_prefix("ppt/slides/slide")?
                .strip_suffix(".xml")?
                .parse::<usize>()
                .ok()?;
            Some((number, name))
        })
        .collect::<Vec<_>>();
    if numbered.is_empty() {
        bail!("This does not look like a PowerPoint presentation.");
    }
    // The files are numbered as the slides were made; the presentation says in which order they are shown (V0.14.31).
    let order = slide_order(bytes);
    numbered.sort_by_key(|(number, name)| {
        (
            order.iter().position(|slide| slide == name).unwrap_or(usize::MAX),
            *number,
        )
    });
    if numbered.len() > MAX_SLIDES {
        left_out.push(format!(
            "Slides after the first {MAX_SLIDES} of {} were not read.",
            numbered.len()
        ));
    }
    numbered.truncate(MAX_SLIDES);

    let mut slides = Vec::new();
    for (at, (file_number, member)) in numbered.into_iter().enumerate() {
        let number = if order.is_empty() { file_number } else { at + 1 };
        let read = read_zip_member(bytes, &member).and_then(|xml| slide_paragraphs(&xml, false));
        let (title, text) = match read {
            Ok(slide) => slide,
            Err(error) => {
                left_out.push(format!("Slide {number} was not read: {error:#}."));
                continue;
            }
        };
        let linked = read_zip_member(bytes, &format!("ppt/slides/_rels/slide{file_number}.xml.rels"))
            .and_then(|xml| relationship_targets(&xml))
            .map(|targets| targets.into_values().find(|target| target.contains("notesSlides/")));
        let notes = match linked {
            Ok(notes) => notes.map(|target| target.replacen("..", "ppt", 1)),
            Err(_) => Some(format!("ppt/notesSlides/notesSlide{file_number}.xml")),
        };
        let notes = notes
            .and_then(|member| read_zip_member(bytes, member.trim_start_matches('/')).ok())
            .and_then(|xml| slide_paragraphs(&xml, true).ok())
            .map(|(_, paragraphs)| paragraphs.join("\n"))
            .filter(|notes| !notes.trim().is_empty());
        slides.push(SlidePreview {
            number,
            title,
            text,
            notes,
        });
    }
    if slides.is_empty() {
        bail!("The presentation has no readable slides.");
    }
    Ok(slides)
}

/// The files of the slides in the order they are shown, or nothing when the presentation does not say.
fn slide_order(bytes: &[u8]) -> Vec<String> {
    let read = |member: &str| read_zip_member(bytes, member);
    let targets = read("ppt/_rels/presentation.xml.rels").and_then(|xml| relationship_targets(&xml));
    let (Ok(targets), Ok(xml)) = (targets, read("ppt/presentation.xml")) else {
        return Vec::new();
    };
    let mut reader = xml_reader(&xml);
    let mut buffer = Vec::new();
    let mut slides = Vec::new();
    loop {
        match reader.read_event_into(&mut buffer) {
            Ok(Event::Start(event)) | Ok(Event::Empty(event)) if local(event.name().as_ref()) == "sldId" => {
                // The slide has a number of its own, `id`, beside the one of its file, `r:id`.
                let file = event
                    .attributes()
                    .flatten()
                    .find(|attribute| attribute.key.as_ref() == "r:id");
                let file = file.and_then(|attribute| targets.get(attribute.value.as_ref()));
                slides.extend(file.map(|target| match target.strip_prefix('/') {
                    Some(target) => target.to_owned(),
                    None => format!("ppt/{target}"),
                }));
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buffer.clear();
    }
    slides
}

/// Half an inch: shapes that start within the same one stand beside each other.
const SLIDE_BAND: i64 = 457_200;

/// The band and the distance from the left where a shape stands, when it says, and its lines.
type PlacedText = (Option<(i64, i64)>, Vec<String>);

/// Paragraph text of a slide in the order of the slide, from the top and then from the left, each table row on one line, with its
/// title separated. For a notes page only the body placeholder is kept (not the slide image or page number).
fn slide_paragraphs(xml: &[u8], notes_page: bool) -> Result<(Option<String>, Vec<String>)> {
    let mut reader = xml_reader(xml);
    let mut buffer = Vec::new();
    let mut title = None;
    // Each shape's place and text. One without a place, as its layout gives it, stands above the others.
    let mut shapes: Vec<PlacedText> = vec![(None, Vec::new())];
    let mut groups = 0_usize;
    let mut row: Option<Vec<String>> = None;

    let mut placeholder: Option<String> = None;
    let mut paragraph = String::new();
    let mut in_paragraph = false;
    let mut in_text = false;

    loop {
        match reader.read_event_into(&mut buffer) {
            Ok(Event::Start(event)) | Ok(Event::Empty(event)) if local(event.name().as_ref()) == "ph" => {
                placeholder = Some(attribute(&event, "type").unwrap_or_else(|| "body".into()));
            }
            Ok(Event::Start(event)) | Ok(Event::Empty(event)) if local(event.name().as_ref()) == "off" => {
                let at = |key| attribute(&event, key).and_then(|value| value.parse::<i64>().ok());
                if let (Some((place @ None, _)), Some(x), Some(y)) = (shapes.last_mut(), at("x"), at("y")) {
                    *place = Some((y / SLIDE_BAND, x));
                }
            }
            Ok(Event::Start(event)) => match local(event.name().as_ref()) {
                name @ ("sp" | "graphicFrame" | "grpSp") => {
                    placeholder = None;
                    // The shapes of a group are placed inside it, so they stay together.
                    if groups == 0 {
                        shapes.push((None, Vec::new()));
                    }
                    groups += usize::from(name == "grpSp");
                }
                "tr" => row = Some(Vec::new()),
                "tc" => row.iter_mut().for_each(|cells| cells.push(String::new())),
                "p" => {
                    in_paragraph = true;
                    paragraph.clear();
                }
                "t" if in_paragraph => in_text = true,
                "br" if in_paragraph => paragraph.push('\n'),
                _ => {}
            },
            Ok(Event::Text(text)) if in_text => paragraph.push_str(&text.xml10_content()),
            Ok(Event::GeneralRef(reference)) if in_text => push_reference(&mut paragraph, &reference),
            Ok(Event::End(event)) => match local(event.name().as_ref()) {
                "t" => in_text = false,
                "grpSp" => groups = groups.saturating_sub(1),
                "tr" => {
                    let cells = row.take().unwrap_or_default();
                    if let (true, Some((_, lines))) = (cells.iter().any(|cell| !cell.is_empty()), shapes.last_mut()) {
                        lines.push(cells.join(" | ").trim_end().to_owned());
                    }
                }
                "p" => {
                    in_paragraph = false;
                    let value = paragraph.trim().to_owned();
                    if value.is_empty() {
                        buffer.clear();
                        continue;
                    }
                    let kind = placeholder.as_deref().unwrap_or("");
                    let skipped = if notes_page {
                        kind != "body"
                    } else {
                        matches!(kind, "sldNum" | "dt" | "ftr" | "hdr")
                    };
                    if skipped {
                        // not slide content
                    } else if !notes_page && matches!(kind, "title" | "ctrTitle") && title.is_none() {
                        title = Some(value);
                    } else if let Some(cell) = row.as_mut().and_then(|cells| cells.last_mut()) {
                        if !cell.is_empty() {
                            cell.push(' ');
                        }
                        cell.push_str(&value.replace('\n', " "));
                    } else if let Some((_, lines)) = shapes.last_mut() {
                        lines.push(value);
                    }
                }
                _ => {}
            },
            Ok(Event::Eof) => break,
            Err(error) => bail!("invalid slide XML: {error}"),
            _ => {}
        }
        buffer.clear();
    }
    shapes.sort_by_key(|(place, _)| *place);
    Ok((title, shapes.into_iter().flat_map(|(_, lines)| lines).collect()))
}

fn slides_to_text(slides: &[SlidePreview]) -> String {
    let mut text = String::new();
    for slide in slides {
        text.push_str(&format!("Slide {}", slide.number));
        if let Some(title) = &slide.title {
            text.push_str(&format!(": {title}"));
        }
        text.push('\n');
        for line in &slide.text {
            text.push_str(line);
            text.push('\n');
        }
        if let Some(notes) = &slide.notes {
            text.push_str("Speaker notes: ");
            text.push_str(notes);
            text.push('\n');
        }
        text.push('\n');
    }
    text.trim().to_owned()
}

/// Legacy .ppt: text lives in TextCharsAtom (UTF-16) and TextBytesAtom
/// (Latin-1) records of the "PowerPoint Document" stream.
fn legacy_ppt_text(bytes: &[u8], left_out: &mut Vec<String>) -> Result<String> {
    let mut compound = cfb::CompoundFile::open(Cursor::new(bytes))
        .context("legacy .ppt files must use the Microsoft Compound File format")?;
    let stream = compound
        .open_stream("/PowerPoint Document")
        .context("legacy .ppt is missing its PowerPoint Document stream")?;
    let mut data = Vec::new();
    stream.take(MAX_STREAM_BYTES).read_to_end(&mut data)?;
    if data.len() as u64 == MAX_STREAM_BYTES {
        left_out.push("The presentation was read up to its first 64 MB.".to_owned());
    }

    let mut text = String::new();
    let mut offset = 0;
    while offset + 8 <= data.len() {
        let version = data[offset] & 0x0f;
        let record_type = u16::from_le_bytes([data[offset + 2], data[offset + 3]]);
        let length =
            u32::from_le_bytes([data[offset + 4], data[offset + 5], data[offset + 6], data[offset + 7]]) as usize;
        offset += 8;
        if version == 0x0f {
            continue; // a container: step inside it
        }
        let Some(body) = data.get(offset..offset.saturating_add(length)) else {
            break;
        };
        match record_type {
            0x0fa0 => {
                let units = body
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|pair| u16::from_le_bytes(*pair))
                    .collect::<Vec<_>>();
                text.push_str(&String::from_utf16_lossy(&units));
                text.push('\n');
            }
            0x0fa8 => {
                text.extend(body.iter().map(|byte| *byte as char));
                text.push('\n');
            }
            _ => {}
        }
        offset += length;
    }
    Ok(text
        .replace('\r', "\n")
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n"))
}

// ---------------------------------------------------------------------------
// PDF
// ---------------------------------------------------------------------------

/// A PDF's pages as text (V0.11.280): a line holding only a form feed between two pages, and one blank line where the
/// page has a break between paragraphs.
fn pages_to_text(pages: &[String]) -> String {
    pages
        .iter()
        .map(|page| {
            let page = page.replace('\u{c}', " ");
            let mut lines: Vec<&str> = Vec::new();
            for line in page.lines().map(str::trim) {
                if !line.is_empty() || lines.last().is_some_and(|last| !last.is_empty()) {
                    lines.push(line);
                }
            }
            if lines.last().is_some_and(|last| last.is_empty()) {
                lines.pop();
            }
            lines.join("\n")
        })
        .collect::<Vec<_>>()
        .join("\n\u{c}\n")
}

/// A PDF's text and how many pages it has.
fn pdf_text(bytes: &[u8], left_out: &mut Vec<String>) -> Result<(String, Option<i64>)> {
    let mut failed = Vec::new();
    let outcome = std::panic::catch_unwind(AssertUnwindSafe(|| -> Result<Vec<String>, pdf_extract::OutputError> {
        let mut document = pdf_extract::Document::load_mem(bytes)?;
        if document.is_encrypted() {
            document.decrypt("")?;
        }
        // A page that cannot be read costs its own text, not the file's (V0.14.40).
        let mut pages = Vec::new();
        for number in document.get_pages().into_keys() {
            let read = AssertUnwindSafe(|| crate::pdf_layout::page_lines(&document, number));
            let lines = std::panic::catch_unwind(read).ok().and_then(Result::ok);
            if lines.is_none() {
                failed.push(number);
            }
            pages.push(lines.unwrap_or_default());
        }
        crate::pdf_layout::drop_repeated(&mut pages);
        crate::pdf_layout::mark_headings(&document, &mut pages);
        Ok(pages.iter().map(|page| crate::pdf_layout::text_of(page)).collect())
    }));
    match outcome {
        Ok(Err(pdf_extract::OutputError::PdfError(
            pdf_extract::Error::InvalidPassword | pdf_extract::Error::Decryption(DecryptionError::IncorrectPassword),
        ))) => {
            left_out.push(PROTECTED.to_owned());
            Ok((String::new(), None))
        }
        Ok(Ok(pages)) => {
            left_out.extend(pages_said(&failed, pages.len(), FAILED));
            note_pages_without_text(&pages, &failed, left_out);
            Ok((pages_to_text(&pages), Some(pages.len() as i64)))
        }
        Ok(Err(error)) => {
            // Scanned or encrypted PDFs have no extractable text: keep them
            // stored and viewable instead of failing indexing forever.
            if bytes.starts_with(b"%PDF") {
                left_out.push(format!("The PDF's text could not be read: {error}."));
                Ok((String::new(), None))
            } else {
                bail!("This file is not a valid PDF.")
            }
        }
        Err(_) => {
            left_out.push("The PDF's text could not be read.".to_owned());
            Ok((String::new(), None))
        }
    }
}

fn note_pages_without_text(pages: &[String], failed: &[u32], left_out: &mut Vec<String>) {
    let empty: Vec<u32> = (1..)
        .zip(pages)
        .filter(|(number, page)| page.trim().is_empty() && !failed.contains(number))
        .map(|(number, _)| number)
        .collect();
    left_out.extend(pages_said(&empty, pages.len(), WITHOUT_TEXT));
}

const FAILED: &str = "pages are damaged and could not be read";

const WITHOUT_TEXT: &str = "pages hold no text that can be read, as in a scan";

/// The sentence that says which pages of a PDF gave no text, and why.
fn pages_said(empty: &[u32], pages: usize, why: &str) -> Option<String> {
    let named: Vec<String> = empty.iter().take(10).map(u32::to_string).collect();
    (!empty.is_empty()).then(|| {
        format!(
            "{} of {pages} {why}: {}{}{}.",
            empty.len(),
            if empty.len() == 1 { "page " } else { "pages " },
            named.join(", "),
            if empty.len() > 10 { " and others" } else { "" }
        )
    })
}

/// Says again which pages gave no text, once text recognition has read some of them (V0.14.22).
pub fn note_recognized_pages(reading: &mut DocumentReading, still_empty: &[u32], characters: usize) {
    let pages = reading.pages.unwrap_or_default() as usize;
    reading.characters += characters as i64;
    reading
        .left_out
        .retain(|sentence| !sentence.contains(WITHOUT_TEXT) && !sentence.contains(FAILED));
    reading.left_out.extend(pages_said(still_empty, pages, WITHOUT_TEXT));
}

fn pdf_page_count(bytes: &[u8]) -> Option<usize> {
    std::panic::catch_unwind(|| pdf_extract::Document::load_mem(bytes).ok())
        .ok()
        .flatten()
        .map(|document| document.get_pages().len())
}

// ---------------------------------------------------------------------------
// OneNote
// ---------------------------------------------------------------------------

/// For a section that the parser of `onenote.rs` cannot open. Page text is stored as
/// UTF-16 strings, so this recovers readable runs. It is approximate: it can
/// miss text and may include a few labels that are not page content.
fn onenote_text(bytes: &[u8]) -> String {
    let mut runs: Vec<String> = Vec::new();
    let mut current: Vec<u16> = Vec::new();
    let mut index = 0;
    while index + 1 < bytes.len() {
        let unit = u16::from_le_bytes([bytes[index], bytes[index + 1]]);
        // Latin, Greek and Cyrillic text plus common punctuation. Wider ranges
        // would also match misaligned binary, so other scripts are not recovered.
        let printable = matches!(
            unit,
            0x09 | 0x0a | 0x0d | 0x20..=0x7e | 0xa0..=0x24f | 0x370..=0x52f | 0x2013..=0x2026 | 0x20ac
        );
        if printable {
            current.push(unit);
            index += 2;
        } else {
            flush_onenote_run(&mut current, &mut runs);
            // Strings are 2-byte aligned relative to each other, but record
            // boundaries are not, so advance one byte on a miss.
            index += 1;
        }
    }
    flush_onenote_run(&mut current, &mut runs);
    runs.dedup();
    runs.join("\n")
}

fn flush_onenote_run(current: &mut Vec<u16>, runs: &mut Vec<String>) {
    if current.len() >= 8 {
        let text = String::from_utf16_lossy(current).replace('\r', "\n").trim().to_owned();
        let letters = text.chars().filter(|c| c.is_alphabetic()).count();
        let total = text.chars().count();
        let has_word = text
            .split_whitespace()
            .any(|word| word.chars().filter(|c| c.is_alphabetic()).count() >= 3);
        let looks_like_id = text.starts_with('{') || text.chars().filter(|c| *c == '-').count() > 3;
        if total > 0 && letters * 100 / total >= 55 && has_word && !looks_like_id {
            runs.push(text);
        }
    }
    current.clear();
}

// ---------------------------------------------------------------------------
// Outlook messages
// ---------------------------------------------------------------------------

pub(crate) struct EmailData {
    pub(crate) subject: Option<String>,
    pub(crate) from: Option<String>,
    to: Vec<String>,
    cc: Vec<String>,
    pub(crate) date: Option<String>,
    body: String,
    attachments: Vec<EmailAttachmentInfo>,
    pub(crate) thread: Option<MailThread>,
}

/// The thread that a mail's headers name: the first message it refers to, the one it answers, or itself when it starts one.
fn thread_of(
    references: Option<&str>,
    answers: Option<&str>,
    own: Option<&str>,
    sent: Option<i64>,
) -> Option<MailThread> {
    let first = |ids: Option<&str>| Some(ids?.split_whitespace().next()?.trim_matches(['<', '>']).to_owned());
    let root = first(references).or_else(|| first(answers)).or_else(|| first(own))?;
    (!root.is_empty()).then(|| MailThread {
        root: clip(root, 300),
        sent: sent.unwrap_or_default(),
    })
}

pub(crate) fn read_email(path: &Path, bytes: &[u8]) -> Result<EmailData> {
    match extension(path).as_deref() {
        Some("msg") => read_msg(bytes),
        _ => read_eml(bytes),
    }
}

fn read_eml(bytes: &[u8]) -> Result<EmailData> {
    use mail_parser::{Address, MessageParser, MimeHeaders};
    let message = MessageParser::default()
        .parse(bytes)
        .context("could not parse this e-mail message")?;

    fn people(address: Option<&Address>) -> Vec<String> {
        address
            .map(|address| {
                address
                    .iter()
                    .map(|addr| match (addr.name(), addr.address()) {
                        (Some(name), Some(email)) => format!("{name} <{email}>"),
                        (None, Some(email)) => email.to_owned(),
                        (Some(name), None) => name.to_owned(),
                        (None, None) => String::new(),
                    })
                    .filter(|entry| !entry.is_empty())
                    .collect()
            })
            .unwrap_or_default()
    }

    let body = match message.text_part(0).map(|part| &part.body) {
        Some(mail_parser::PartType::Html(html)) => html_text(html),
        _ => message.body_text(0).map(|text| text.into_owned()).unwrap_or_default(),
    };
    let attachments = message
        .attachments()
        .map(|part| EmailAttachmentInfo {
            name: part
                .attachment_name()
                .map(str::to_owned)
                .unwrap_or_else(|| "attachment".to_owned()),
            size_bytes: part.len(),
        })
        .collect();
    Ok(EmailData {
        subject: message.subject().map(str::to_owned),
        from: people(message.from()).into_iter().next(),
        to: people(message.to()),
        cc: people(message.cc()),
        date: message.date().map(|date| date.to_rfc3339()),
        body: normalize_body(&body),
        attachments,
        thread: thread_of(
            message
                .references()
                .as_text_list()
                .and_then(|ids| ids.first())
                .map(|id| id.as_ref()),
            message.in_reply_to().as_text(),
            message.message_id(),
            message.date().map(|date| date.to_timestamp()),
        ),
    })
}

fn read_msg(bytes: &[u8]) -> Result<EmailData> {
    let mut compound =
        cfb::CompoundFile::open(Cursor::new(bytes)).context("this does not look like an Outlook .msg file")?;

    let subject = msg_text(&mut compound, 0x0037);
    let sender_name = msg_text(&mut compound, 0x0C1A);
    let sender_address = msg_text(&mut compound, 0x5D01).or_else(|| msg_text(&mut compound, 0x0C1F));
    let to = msg_text(&mut compound, 0x0E04);
    let cc = msg_text(&mut compound, 0x0E03);
    let mut body = msg_text(&mut compound, 0x1000).unwrap_or_default();
    if body.trim().is_empty() {
        if let Some(html) = msg_stream(&mut compound, "/__substg1.0_10130102") {
            body = html_text(&repomemo_domain::decode_text_lossy(&html));
        }
    }
    let [references, answers, own] = [0x1039, 0x1042, 0x1035].map(|id| msg_text(&mut compound, id));
    let headers = msg_text(&mut compound, 0x007D);
    let properties = msg_stream(&mut compound, "/__properties_version1.0");

    let from = match (sender_name, sender_address) {
        (Some(name), Some(address)) if !name.is_empty() && name != address => Some(format!("{name} <{address}>")),
        (_, Some(address)) if !address.is_empty() => Some(address),
        (Some(name), _) if !name.is_empty() => Some(name),
        _ => None,
    };
    let date = headers
        .as_deref()
        .and_then(|headers| {
            headers
                .lines()
                .find_map(|line| line.strip_prefix("Date:").map(|value| value.trim().to_owned()))
        })
        .or_else(|| properties.as_deref().and_then(msg_submitted).map(minute_text));
    let sent = properties.as_deref().and_then(msg_submitted);

    let attachments = msg_attachments(&mut compound).into_iter();
    let attachments = attachments.map(|file| EmailAttachmentInfo {
        size_bytes: file.bytes.len(),
        name: if file.name.is_empty() {
            "attachment".to_owned()
        } else {
            file.name
        },
    });
    let attachments = attachments.collect();

    let split = |value: Option<String>| -> Vec<String> {
        value
            .map(|value| {
                value
                    .split(';')
                    .map(|entry| entry.trim().to_owned())
                    .filter(|entry| !entry.is_empty())
                    .collect()
            })
            .unwrap_or_default()
    };
    Ok(EmailData {
        subject: subject.filter(|value| !value.is_empty()),
        from,
        to: split(to),
        cc: split(cc),
        date,
        body: normalize_body(&body),
        attachments,
        thread: thread_of(references.as_deref(), answers.as_deref(), own.as_deref(), sent),
    })
}

/// The files in an Outlook message, without the pictures of its text.
pub(crate) fn msg_attachments(compound: &mut Msg) -> Vec<MailAttachment> {
    let storages = match compound.read_storage("/") {
        Ok(entries) => entries
            .filter(|entry| entry.is_storage() && entry.name().starts_with("__attach_version1.0_"))
            .map(|entry| entry.name().to_owned())
            .collect::<Vec<_>>(),
        Err(_) => Vec::new(),
    };
    let mut files = Vec::new();
    for storage in storages {
        let mut stream = |id: &str| msg_stream(compound, &format!("/{storage}/__substg1.0_{id}"));
        let name = stream("3707001F").or_else(|| stream("3704001F"));
        let name = name.map(|data| utf16_text(&data)).unwrap_or_default();
        let of_text = stream("3712001F").is_some_and(|id| !id.is_empty());
        if of_text && matches!(super::detect_artifact_type(Path::new(&name)), Some(ArtifactType::Image)) {
            continue;
        }
        let bytes = stream("37010102").unwrap_or_default();
        files.push(MailAttachment { name, bytes });
    }
    files
}

pub(crate) type Msg<'a> = cfb::CompoundFile<Cursor<&'a [u8]>>;

fn msg_stream(compound: &mut Msg, path: &str) -> Option<Vec<u8>> {
    let stream = compound.open_stream(path).ok()?;
    let mut data = Vec::new();
    stream.take(MAX_STREAM_BYTES).read_to_end(&mut data).ok()?;
    Some(data)
}

fn utf16_text(data: &[u8]) -> String {
    let units = data
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u16::from_le_bytes(*pair))
        .collect::<Vec<_>>();
    String::from_utf16_lossy(&units)
}

/// A string property: UTF-16 (type 001F) or single-byte (type 001E).
fn msg_text(compound: &mut Msg, id: u16) -> Option<String> {
    if let Some(data) = msg_stream(compound, &format!("/__substg1.0_{id:04X}001F")) {
        return Some(utf16_text(&data));
    }
    msg_stream(compound, &format!("/__substg1.0_{id:04X}001E"))
        .map(|data| data.iter().map(|byte| *byte as char).collect())
}

/// `2023-03-14 10:00 UTC`.
fn minute_text(unix: i64) -> String {
    let (year, month, day) = civil_from_days(unix.div_euclid(86_400));
    let seconds = unix.rem_euclid(86_400);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02} UTC",
        seconds / 3600,
        (seconds % 3600) / 60
    )
}

/// PidTagClientSubmitTime from the top-level property stream, in seconds since 1970.
fn msg_submitted(properties: &[u8]) -> Option<i64> {
    let mut offset = 32;
    while offset + 16 <= properties.len() {
        let tag = u32::from_le_bytes(properties[offset..offset + 4].try_into().ok()?);
        if tag == 0x0039_0040 {
            let filetime = u64::from_le_bytes(properties[offset + 8..offset + 16].try_into().ok()?);
            return Some((filetime / 10_000_000).checked_sub(11_644_473_600)? as i64);
        }
        offset += 16;
    }
    None
}

/// The text of a message written in HTML: a block, an item and a table row on lines of their own, and a bar between cells.
fn html_text(html: &str) -> String {
    let mut marked = String::with_capacity(html.len());
    for (at, piece) in html.split('<').enumerate() {
        if at == 0 {
            marked.push_str(piece);
            continue;
        }
        let closes = piece.starts_with('/');
        let tag: String = piece
            .trim_start_matches('/')
            .chars()
            .take_while(char::is_ascii_alphanumeric)
            .collect();
        marked.push_str(match (tag.to_ascii_lowercase().as_str(), closes) {
            ("div" | "p" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "ul" | "ol" | "table" | "blockquote", _) => "<br>",
            ("li" | "tr", false) => "<br>",
            ("td" | "th", true) => " | ",
            _ => "",
        });
        marked.push('<');
        marked.push_str(piece);
    }
    let text = mail_parser::decoders::html::html_to_text(&marked);
    let mut lines: Vec<&str> = text
        .lines()
        .map(|line| line.trim_end_matches([' ', '|']).trim())
        .collect();
    lines.dedup_by(|line, before| line.is_empty() && before.is_empty());
    lines.join("\n")
}

fn normalize_body(value: &str) -> String {
    value
        .replace("\r\n", "\n")
        .replace('\r', "\n")
        .lines()
        .map(str::trim_end)
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_owned()
}

fn email_to_text(email: &EmailData) -> String {
    let mut text = String::new();
    if let Some(subject) = &email.subject {
        text.push_str(&format!("Subject: {subject}\n"));
    }
    if let Some(from) = &email.from {
        text.push_str(&format!("From: {from}\n"));
    }
    if !email.to.is_empty() {
        text.push_str(&format!("To: {}\n", email.to.join(", ")));
    }
    if !email.cc.is_empty() {
        text.push_str(&format!("Cc: {}\n", email.cc.join(", ")));
    }
    if let Some(date) = &email.date {
        text.push_str(&format!("Date: {date}\n"));
    }
    if !email.attachments.is_empty() {
        let names = email
            .attachments
            .iter()
            .map(|attachment| attachment.name.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        text.push_str(&format!("Attachments: {names}\n"));
    }
    text.push('\n');
    let (written, quoted) = part_quoted(&email.body);
    text.push_str(&written);
    if !quoted.is_empty() {
        text.push_str(&format!("\n\n{QUOTED_MESSAGES}\n{quoted}"));
    }
    text.trim().to_owned()
}

/// The line above the older messages that a mail repeats, which are passages of their own (V0.14.35). They are kept, since the last
/// mail of a thread is often the only one people file.
pub const QUOTED_MESSAGES: &str = "[Earlier messages, quoted]";

/// What a mail says itself, and the older messages it repeats: lines after `>`, and all that follows the line an answer starts its
/// quote with, in English, French or German.
fn part_quoted(body: &str) -> (String, String) {
    let lines: Vec<&str> = body.lines().collect();
    let starts_quote = |at: usize| {
        let line = lines[at].trim();
        let lower = line.to_lowercase();
        let is_field = |line: &str, names: &[&str]| {
            line.split_once(':')
                .is_some_and(|(name, _)| names.contains(&name.trim().to_lowercase().as_str()))
        };
        // `On Tuesday, Ada wrote:`, over two lines at times.
        let two = format!(
            "{lower} {}",
            lines
                .get(at + 1)
                .map(|next| next.trim().to_lowercase())
                .unwrap_or_default()
        );
        let introduces = [
            ("on ", "wrote:"),
            ("le ", "a écrit :"),
            ("le ", "a écrit:"),
            ("am ", "schrieb:"),
        ];
        let introduced = introduces
            .iter()
            .any(|(start, end)| lower.starts_with(start) && (lower.ends_with(end) || two.trim_end().ends_with(end)));
        let ruled = lower.starts_with("-----")
            && ["original", "origine", "ursprüngliche"]
                .iter()
                .any(|word| lower.contains(word));
        // The block of fields that Outlook puts above the message it answers.
        let block = is_field(line, &["from", "de", "von"])
            && lines[at + 1..]
                .iter()
                .take(3)
                .any(|next| is_field(next, &["sent", "date", "envoyé", "gesendet"]));
        introduced || ruled || block
    };
    let end = (0..lines.len()).find(|at| starts_quote(*at)).unwrap_or(lines.len());
    // An answer may stand between the lines that it quotes, also under them.
    let below: Vec<&str> = lines[end..].to_vec();
    let quoted_below = below.iter().any(|line| line.starts_with('>'));
    let (mut written, mut quoted) = (Vec::new(), Vec::new());
    for (at, line) in lines.iter().enumerate() {
        let own = !line.starts_with('>') && (at < end || (quoted_below && at > end + 1));
        if own { &mut written } else { &mut quoted }.push(line.trim_start_matches(['>', ' ']));
    }
    // A mail that is nothing but a quote is what it says.
    if written.iter().all(|line| line.is_empty()) {
        return (body.to_owned(), String::new());
    }
    (
        written.join("\n").trim().to_owned(),
        quoted.join("\n").trim().to_owned(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A ZIP archive of stored (uncompressed) entries.
    pub fn stored_zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut bytes = Vec::new();
        let mut central = Vec::new();
        for (name, data) in entries {
            let offset = bytes.len() as u32;
            bytes.extend_from_slice(&[0x50, 0x4b, 0x03, 0x04]);
            bytes.extend_from_slice(&20_u16.to_le_bytes());
            bytes.extend_from_slice(&[0; 8]);
            bytes.extend_from_slice(&0_u32.to_le_bytes());
            bytes.extend_from_slice(&(data.len() as u32).to_le_bytes());
            bytes.extend_from_slice(&(data.len() as u32).to_le_bytes());
            bytes.extend_from_slice(&(name.len() as u16).to_le_bytes());
            bytes.extend_from_slice(&0_u16.to_le_bytes());
            bytes.extend_from_slice(name.as_bytes());
            bytes.extend_from_slice(data);

            central.extend_from_slice(&[0x50, 0x4b, 0x01, 0x02]);
            central.extend_from_slice(&20_u16.to_le_bytes());
            central.extend_from_slice(&20_u16.to_le_bytes());
            central.extend_from_slice(&[0; 8]);
            central.extend_from_slice(&0_u32.to_le_bytes());
            central.extend_from_slice(&(data.len() as u32).to_le_bytes());
            central.extend_from_slice(&(data.len() as u32).to_le_bytes());
            central.extend_from_slice(&(name.len() as u16).to_le_bytes());
            central.extend_from_slice(&[0; 12]);
            central.extend_from_slice(&offset.to_le_bytes());
            central.extend_from_slice(name.as_bytes());
        }
        let central_offset = bytes.len() as u32;
        bytes.extend_from_slice(&central);
        bytes.extend_from_slice(&[0x50, 0x4b, 0x05, 0x06]);
        bytes.extend_from_slice(&[0; 4]);
        bytes.extend_from_slice(&(entries.len() as u16).to_le_bytes());
        bytes.extend_from_slice(&(entries.len() as u16).to_le_bytes());
        bytes.extend_from_slice(&(central.len() as u32).to_le_bytes());
        bytes.extend_from_slice(&central_offset.to_le_bytes());
        bytes.extend_from_slice(&0_u16.to_le_bytes());
        bytes
    }

    fn sample_xlsx() -> Vec<u8> {
        stored_zip(&[
            (
                "xl/workbook.xml",
                br#"<workbook xmlns:r="r"><sheets><sheet name="Budget" sheetId="1" r:id="rId1"/></sheets></workbook>"#,
            ),
            (
                "xl/_rels/workbook.xml.rels",
                br#"<Relationships><Relationship Id="rId1" Target="worksheets/sheet1.xml"/></Relationships>"#,
            ),
            (
                "xl/sharedStrings.xml",
                br#"<sst><si><t>Item</t></si><si><t>R&amp;D</t></si></sst>"#,
            ),
            (
                "xl/styles.xml",
                br#"<styleSheet><cellXfs count="2"><xf numFmtId="0"/><xf numFmtId="14"/></cellXfs></styleSheet>"#,
            ),
            (
                "xl/worksheets/sheet1.xml",
                br#"<worksheet><sheetData><row r="1"><c r="A1" t="s"><v>0</v></c><c r="B1" t="inlineStr"><is><t>Due</t></is></c></row><row r="2"><c r="A2" t="s"><v>1</v></c><c r="B2" s="1"><v>45000</v></c><c r="C2"><v>12.5</v></c></row></sheetData></worksheet>"#,
            ),
        ])
    }

    #[test]
    fn reads_xlsx_cells_dates_and_entities() {
        let sheets = read_xlsx(&sample_xlsx(), &mut Vec::new()).unwrap();
        assert_eq!(sheets.len(), 1);
        assert_eq!(sheets[0].name, "Budget");
        assert_eq!(sheets[0].rows[0], vec!["Item", "Due"]);
        assert_eq!(sheets[0].rows[1], vec!["R&D", "2023-03-15", "12.5"]);

        let text = extract_document_text(Path::new("budget.xlsx"), &sample_xlsx())
            .unwrap()
            .unwrap();
        assert!(text.contains("Sheet: Budget"));
        assert!(text.contains("Item | Due"), "{text}");
        assert!(text.contains("Item: R&D; Due: 2023-03-15; 12.5"), "{text}");
    }

    #[test]
    fn reads_pptx_titles_text_and_notes() {
        let slide = br#"<p:sld><p:cSld><p:spTree>
            <p:sp><p:nvSpPr><p:nvPr><p:ph type="title"/></p:nvPr></p:nvSpPr><p:txBody><a:p><a:r><a:t>Quarterly plan</a:t></a:r></a:p></p:txBody></p:sp>
            <p:sp><p:nvSpPr><p:nvPr><p:ph type="body"/></p:nvPr></p:nvSpPr><p:txBody><a:p><a:r><a:t>Ship the </a:t></a:r><a:r><a:t>pilot</a:t></a:r></a:p></p:txBody></p:sp>
            <p:sp><p:nvSpPr><p:nvPr><p:ph type="sldNum"/></p:nvPr></p:nvSpPr><p:txBody><a:p><a:r><a:t>1</a:t></a:r></a:p></p:txBody></p:sp>
        </p:spTree></p:cSld></p:sld>"#;
        let notes = br#"<p:notes><p:cSld><p:spTree>
            <p:sp><p:nvSpPr><p:nvPr><p:ph type="sldImg"/></p:nvPr></p:nvSpPr></p:sp>
            <p:sp><p:nvSpPr><p:nvPr><p:ph type="body"/></p:nvPr></p:nvSpPr><p:txBody><a:p><a:r><a:t>Mention the budget</a:t></a:r></a:p></p:txBody></p:sp>
            <p:sp><p:nvSpPr><p:nvPr><p:ph type="sldNum"/></p:nvPr></p:nvSpPr><p:txBody><a:p><a:r><a:t>1</a:t></a:r></a:p></p:txBody></p:sp>
        </p:spTree></p:cSld></p:notes>"#;
        let bytes = stored_zip(&[
            ("ppt/slides/slide1.xml", slide),
            ("ppt/notesSlides/notesSlide1.xml", notes),
        ]);
        let slides = read_slides(Path::new("deck.pptx"), &bytes, &mut Vec::new()).unwrap();
        assert_eq!(slides.len(), 1);
        assert_eq!(slides[0].title.as_deref(), Some("Quarterly plan"));
        assert_eq!(slides[0].text, vec!["Ship the pilot"]);
        assert_eq!(slides[0].notes.as_deref(), Some("Mention the budget"));
    }

    #[test]
    fn reads_eml_headers_body_and_attachments() {
        let eml = b"From: Ada Lovelace <ada@example.com>\r\nTo: bob@example.com\r\nSubject: =?UTF-8?B?UXVhcnRlcmx5IHBsYW4=?=\r\nDate: Tue, 14 Mar 2023 10:00:00 +0000\r\nContent-Type: text/plain; charset=utf-8\r\n\r\nPlease review the plan.\r\n";
        let preview = document_preview(Path::new("plan.eml"), eml);
        match preview {
            DocumentPreview::Email {
                subject,
                from,
                to,
                body,
                ..
            } => {
                assert_eq!(subject.as_deref(), Some("Quarterly plan"));
                assert_eq!(from.as_deref(), Some("Ada Lovelace <ada@example.com>"));
                assert_eq!(to, vec!["bob@example.com"]);
                assert_eq!(body, "Please review the plan.");
            }
            other => panic!("unexpected preview: {other:?}"),
        }
    }

    #[test]
    fn recovers_utf16_text_from_onenote_bytes() {
        let mut bytes = vec![0xde, 0xad, 0xbe, 0xef];
        for unit in "Meeting notes for the migration".encode_utf16() {
            bytes.extend_from_slice(&unit.to_le_bytes());
        }
        bytes.extend_from_slice(&[0, 0, 0xff, 0x01]);
        assert_eq!(onenote_text(&bytes), "Meeting notes for the migration");
    }

    #[test]
    fn unreadable_documents_fall_back_to_unavailable() {
        let preview = document_preview(Path::new("broken.xlsx"), b"not a zip");
        assert!(matches!(preview, DocumentPreview::Unavailable { .. }));
        let empty_pdf = extract_document_text(Path::new("scan.pdf"), b"%PDF-1.4\n%%EOF").unwrap();
        assert_eq!(empty_pdf.as_deref(), Some(""));
    }

    fn sample_pdf() -> Vec<u8> {
        let objects = [
            "<</Type/Catalog/Pages 2 0 R>>".to_owned(),
            "<</Type/Pages/Kids[3 0 R]/Count 1>>".to_owned(),
            "<</Type/Page/Parent 2 0 R/MediaBox[0 0 200 200]/Contents 4 0 R/Resources<</Font<</F1 5 0 R>>>>>>"
                .to_owned(),
            {
                let content = "BT /F1 12 Tf 20 100 Td (Hello PDF world) Tj ET";
                format!("<</Length {}>>\nstream\n{content}\nendstream", content.len())
            },
            "<</Type/Font/Subtype/Type1/BaseFont/Helvetica>>".to_owned(),
        ];
        let mut pdf = String::from("%PDF-1.4\n");
        let mut offsets = Vec::new();
        for (index, object) in objects.iter().enumerate() {
            offsets.push(pdf.len());
            pdf.push_str(&format!("{} 0 obj\n{object}\nendobj\n", index + 1));
        }
        let xref = pdf.len();
        pdf.push_str(&format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1));
        for offset in offsets {
            pdf.push_str(&format!("{offset:010} 00000 n \n"));
        }
        pdf.push_str(&format!(
            "trailer\n<</Size {}/Root 1 0 R>>\nstartxref\n{xref}\n%%EOF\n",
            objects.len() + 1
        ));
        pdf.into_bytes()
    }

    #[test]
    fn pages_are_kept_apart_with_their_paragraph_breaks() {
        let pages = [
            "  Title \n\n\n\nFirst.\n\n".to_owned(),
            String::new(),
            "Third".to_owned(),
        ];
        assert_eq!(pages_to_text(&pages), "Title\n\nFirst.\n\u{c}\n\n\u{c}\nThird");
    }

    #[test]
    fn reads_pdf_text_and_page_count() {
        let pdf = sample_pdf();
        let text = extract_document_text(Path::new("brief.pdf"), &pdf).unwrap().unwrap();
        assert!(text.contains("Hello PDF world"), "got: {text:?}");
        match document_preview(Path::new("brief.pdf"), &pdf) {
            DocumentPreview::Pdf { page_count } => assert_eq!(page_count, Some(1)),
            other => panic!("unexpected preview: {other:?}"),
        }
    }

    #[test]
    fn reads_outlook_msg_properties_and_attachments() {
        fn utf16(value: &str) -> Vec<u8> {
            value.encode_utf16().flat_map(u16::to_le_bytes).collect()
        }
        fn write(compound: &mut cfb::CompoundFile<Cursor<Vec<u8>>>, path: &str, data: &[u8]) {
            use std::io::Write;
            compound.create_stream(path).unwrap().write_all(data).unwrap();
        }
        let mut compound = cfb::CompoundFile::create(Cursor::new(Vec::new())).unwrap();
        write(&mut compound, "/__substg1.0_0037001F", &utf16("Budget approval"));
        write(&mut compound, "/__substg1.0_0C1A001F", &utf16("Ada Lovelace"));
        write(&mut compound, "/__substg1.0_5D01001F", &utf16("ada@example.com"));
        write(&mut compound, "/__substg1.0_0E04001F", &utf16("Bob; Carol"));
        write(
            &mut compound,
            "/__substg1.0_1000001F",
            &utf16(
                "Numbers attached.
Thanks",
            ),
        );
        compound.create_storage("/__attach_version1.0_#00000000").unwrap();
        write(
            &mut compound,
            "/__attach_version1.0_#00000000/__substg1.0_3707001F",
            &utf16("budget.xlsx"),
        );
        write(
            &mut compound,
            "/__attach_version1.0_#00000000/__substg1.0_37010102",
            &[1, 2, 3, 4],
        );
        let bytes = compound.into_inner().into_inner();

        match document_preview(Path::new("budget.msg"), &bytes) {
            DocumentPreview::Email {
                subject,
                from,
                to,
                body,
                attachments,
                ..
            } => {
                assert_eq!(subject.as_deref(), Some("Budget approval"));
                assert_eq!(from.as_deref(), Some("Ada Lovelace <ada@example.com>"));
                assert_eq!(to, vec!["Bob", "Carol"]);
                assert_eq!(body, "Numbers attached.\nThanks");
                assert_eq!(attachments.len(), 1);
                assert_eq!(attachments[0].name, "budget.xlsx");
                assert_eq!(attachments[0].size_bytes, 4);
            }
            other => panic!("unexpected preview: {other:?}"),
        }
    }

    #[test]
    fn excel_serial_dates_convert() {
        assert_eq!(excel_serial_text(45000.0), "2023-03-15");
        assert_eq!(excel_serial_text(45000.5), "2023-03-15 12:00");
    }
}
