use std::collections::{HashMap, VecDeque};
use std::fs;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use flate2::read::DeflateDecoder;
use quick_xml::events::Event;
use quick_xml::Reader;
use repomemo_domain::{ArtifactType, ImportSkippedItem, SourceType};

mod archive;
mod attachments;
mod budget;
mod converted;
mod csv;
mod decision;
mod documents;
mod facts;
mod front_matter;
mod gate;
mod html;
mod kinds;
mod mailbox;
mod markup;
mod odf;
mod onenote;
mod pdf_layout;
mod reader;
mod recognition;
pub mod repo;
mod rtf;
pub use archive::{archive_entries, archive_entry_preview, ArchiveEntry};
pub use attachments::{mail_attachments, MailAttachment};
pub use budget::{abandoned_readings, set_time_limit as set_document_time_limit};
pub use decision::{decision_status, read_decision, DECISION_STATUSES};
pub use documents::{
    document_extensions, document_kind, document_preview, extract_document_text, is_document, note_recognized_pages,
    read_document, recent_readings_of, started_readings, DocumentKind, DocumentRead, ATTACHMENTS_APART, HIDDEN_SHEET,
    PROTECTED, QUOTED_MESSAGES,
};
pub use facts::document_facts;
pub use front_matter::{front_matter_fields, front_matter_list};
pub use gate::{default_reader_limit, set_reader_limit, with_reader_cancel};
pub use kinds::kind_from_rules;
pub use reader::{
    killed_readings, probe_reader, reads_in_a_process, run_as_document_reader_if_requested, serve_one_reading,
    set_memory_limit_mb as set_document_memory_limit_mb, set_reader_process, LimitedAllocator, Probe, ReaderProcess,
    DEFAULT_MEMORY_LIMIT_MB, MEMORY_EXIT_CODE, READER_ARGUMENT,
};
pub use recognition::{page_pictures, PagePicture, RecognizedText, TextRecognizer};

const DEFAULT_MAX_FILE_BYTES: u64 = 5 * 1024 * 1024;
const BINARY_SAMPLE_BYTES: usize = 8192;

const ACCEPTED_EXTENSIONS: &[&str] = &[
    "md",
    "mdx",
    "txt",
    "rs",
    "ts",
    "tsx",
    "js",
    "jsx",
    "py",
    "go",
    "java",
    "cs",
    "php",
    "json",
    "toml",
    "yaml",
    "yml",
    "c",
    "h",
    "cc",
    "cpp",
    "cxx",
    "hpp",
    "hh",
    "rb",
    "kt",
    "kts",
    "swift",
    "scala",
    "bash",
    "tf",
    "dart",
    "lua",
    "ex",
    "exs",
    "vue",
    "svelte",
    "astro",
    "dockerfile",
    "makefile",
    "proto",
    "graphql",
    "gql",
    "sql",
    "html",
    "css",
    "sh",
    "ps1",
    "doc",
    "docx",
    "xlsx",
    "xlsm",
    "xls",
    "pptx",
    "ppt",
    "pdf",
    "one",
    "eml",
    "msg",
    "pst",
    "mbox",
    "plantuml",
    "puml",
    "mmd",
    "drawio",
    "ndjson",
    "jsonl",
    "vcf",
    "ics",
    "vtt",
    "srt",
    "tex",
    "org",
    "asciidoc",
    "adoc",
    "rst",
    "htm",
    "xml",
    "log",
    "ipynb",
    "epub",
    "rtf",
    "ods",
    "odp",
    "odt",
    "tsv",
    "csv",
    "png",
    "jpg",
    "jpeg",
    "gif",
    "webp",
    "svg",
    "bmp",
    "heic",
    "heif",
    "avif",
    "mp3",
    "wav",
    "m4a",
    "ogg",
    "flac",
    "mp4",
    "webm",
    "mov",
    "zip",
];

/// Sound and video, kept to be played (V0.14.154).
const RECORDING_EXTENSIONS: &[&str] = &["mp3", "wav", "m4a", "ogg", "flac", "mp4", "webm", "mov"];

/// Whether a file is a ZIP archive.
pub fn is_archive(path: &Path) -> bool {
    extension(path).is_some_and(|extension| extension == "zip")
}

/// Whether a file's name says it is sound or video.
pub fn is_recording(path: &Path) -> bool {
    extension(path).is_some_and(|extension| RECORDING_EXTENSIONS.contains(&extension.as_str()))
}

const IMAGE_EXTENSIONS: &[&str] = &[
    "png", "jpg", "jpeg", "gif", "webp", "svg", "bmp", "heic", "heif", "avif",
];

pub fn is_image_extension(ext: &str) -> bool {
    IMAGE_EXTENSIONS.contains(&ext)
}

pub fn is_word_extension(ext: &str) -> bool {
    matches!(ext, "doc" | "docx")
}

pub fn is_word_document(path: &Path) -> bool {
    extension(path).is_some_and(|extension| is_word_extension(&extension))
}

const IGNORED_DIRECTORIES: &[&str] = &[".git", "node_modules", "target", "dist", "build", ".next", ".vite"];

#[derive(Debug, Clone)]
pub struct ImportOptions {
    pub max_file_bytes: u64,
}

impl Default for ImportOptions {
    fn default() -> Self {
        Self {
            max_file_bytes: DEFAULT_MAX_FILE_BYTES,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ImportCandidate {
    pub path: PathBuf,
    pub source_root: PathBuf,
    pub source_type: SourceType,
    pub relative_path: String,
    pub artifact_type: ArtifactType,
    pub language: Option<String>,
    pub mime_type: Option<String>,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Default)]
pub struct ImportDiscovery {
    pub scanned: usize,
    pub candidates: Vec<ImportCandidate>,
    pub skipped_items: Vec<ImportSkippedItem>,
}

pub fn discover_import_candidates(paths: &[PathBuf], options: &ImportOptions) -> Result<ImportDiscovery> {
    let mut discovery = ImportDiscovery::default();

    for path in paths {
        let path = normalize_path(path);
        match fs::metadata(&path) {
            Ok(metadata) if metadata.is_file() => {
                inspect_file(
                    &path,
                    &path,
                    SourceType::Upload,
                    metadata.len(),
                    options,
                    &mut discovery,
                );
            }
            Ok(metadata) if metadata.is_dir() => {
                if is_ignored_directory(&path) {
                    push_skip(&mut discovery, &path, "ignored directory");
                    continue;
                }
                inspect_directory(&path, options, &mut discovery)?;
            }
            Ok(_) => push_skip(&mut discovery, &path, "unsupported path type"),
            Err(error) => push_skip(&mut discovery, &path, &format!("could not read path metadata: {error}")),
        }
    }

    Ok(discovery)
}

pub fn accepted_extensions() -> &'static [&'static str] {
    ACCEPTED_EXTENSIONS
}

pub fn ignored_directories() -> &'static [&'static str] {
    IGNORED_DIRECTORIES
}

pub fn detect_artifact_type(path: &Path) -> Option<ArtifactType> {
    let extension = extension_or_name(path)?;
    match extension.as_str() {
        "md" | "mdx" => Some(ArtifactType::MarkdownDoc),
        "txt" => Some(ArtifactType::File),
        value if document_extensions().contains(&value) => Some(ArtifactType::File),
        value if IMAGE_EXTENSIONS.contains(&value) => Some(ArtifactType::Image),
        value if RECORDING_EXTENSIONS.contains(&value) => Some(ArtifactType::File),
        "zip" => Some(ArtifactType::File),
        value if ACCEPTED_EXTENSIONS.contains(&value) => Some(ArtifactType::CodeFile),
        _ => None,
    }
}

/// The kinds of file an administrator can limit apart (V0.12.151).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UploadKind {
    Image,
    /// PDF, Office files and mail.
    Document,
    /// Text, notes and source code.
    Text,
}

/// What a file counts as when its size is limited, by its name.
pub fn upload_kind(path: &Path) -> UploadKind {
    let extension = extension(path).unwrap_or_default();
    if IMAGE_EXTENSIONS.contains(&extension.as_str()) {
        UploadKind::Image
    } else if document_extensions().contains(&extension.as_str())
        || RECORDING_EXTENSIONS.contains(&extension.as_str())
        || extension == "zip"
    {
        UploadKind::Document
    } else {
        UploadKind::Text
    }
}

/// A `Dockerfile` has no extension; its name says what it is (V0.14.65).
fn extension_or_name(path: &Path) -> Option<String> {
    extension(path).or_else(|| Some(path.file_name()?.to_str()?.to_ascii_lowercase()))
}

pub fn detect_language(path: &Path) -> Option<String> {
    let extension = extension_or_name(path)?;
    let language = match extension.as_str() {
        "md" | "mdx" => "Markdown",
        "txt" => "Text",
        "doc" | "docx" | "odt" | "rtf" => "Word",
        "xlsx" | "xlsm" | "xls" | "csv" | "tsv" | "ods" => "Excel",
        "pptx" | "ppt" | "odp" => "PowerPoint",
        "pdf" => "PDF",
        "one" => "OneNote",
        "eml" | "msg" => "Email",
        "epub" => "EPUB",
        "ipynb" => "Jupyter Notebook",
        "log" => "Log",
        "xml" => "XML",
        "rst" => "reStructuredText",
        "adoc" | "asciidoc" => "AsciiDoc",
        "org" => "Org",
        "tex" => "LaTeX",
        "srt" | "vtt" => "Subtitles",
        "ics" => "Calendar",
        "vcf" => "Contacts",
        "jsonl" | "ndjson" => "JSON Lines",
        "drawio" | "mmd" | "puml" | "plantuml" => "Diagram",
        "mbox" | "pst" => "Mailbox",
        "c" | "h" => "C",
        "cc" | "cpp" | "cxx" | "hpp" | "hh" => "C++",
        "rb" => "Ruby",
        "kt" | "kts" => "Kotlin",
        "swift" => "Swift",
        "scala" => "Scala",
        "tf" => "Terraform",
        "dart" => "Dart",
        "lua" => "Lua",
        "ex" | "exs" => "Elixir",
        "vue" => "Vue",
        "svelte" => "Svelte",
        "astro" => "Astro",
        "dockerfile" => "Dockerfile",
        "makefile" => "Makefile",
        "proto" => "Protocol Buffers",
        "graphql" | "gql" => "GraphQL",
        "rs" => "Rust",
        "ts" | "tsx" => "TypeScript",
        "js" | "jsx" => "JavaScript",
        "py" => "Python",
        "go" => "Go",
        "java" => "Java",
        "cs" => "C#",
        "php" => "PHP",
        "json" => "JSON",
        "toml" => "TOML",
        "yaml" | "yml" => "YAML",
        "sql" => "SQL",
        "html" | "htm" => "HTML",
        "css" => "CSS",
        "sh" | "bash" => "Shell",
        "ps1" => "PowerShell",
        _ => return None,
    };

    Some(language.to_owned())
}

pub fn is_probably_binary(path: &Path) -> bool {
    let mut file = match fs::File::open(path) {
        Ok(file) => file,
        Err(_) => return false,
    };
    let mut sample = vec![0; BINARY_SAMPLE_BYTES];
    let bytes_read = match file.read(&mut sample) {
        Ok(bytes_read) => bytes_read,
        Err(_) => return false,
    };

    sample[..bytes_read].contains(&0) && repomemo_domain::decode_text(&sample[..bytes_read]).is_none()
}

fn inspect_directory(root: &Path, options: &ImportOptions, discovery: &mut ImportDiscovery) -> Result<()> {
    let mut queue = VecDeque::from([root.to_path_buf()]);

    while let Some(directory) = queue.pop_front() {
        for entry in fs::read_dir(&directory)? {
            let entry = entry?;
            let path = entry.path();
            let metadata = match entry.metadata() {
                Ok(metadata) => metadata,
                Err(error) => {
                    push_skip(discovery, &path, &format!("could not read path metadata: {error}"));
                    continue;
                }
            };

            if metadata.is_dir() {
                if is_ignored_directory(&path) {
                    push_skip(discovery, &path, "ignored directory");
                } else {
                    queue.push_back(path);
                }
                continue;
            }

            if metadata.is_file() {
                inspect_file(&path, root, SourceType::Folder, metadata.len(), options, discovery);
            }
        }
    }

    Ok(())
}

fn inspect_file(
    path: &Path,
    source_root: &Path,
    source_type: SourceType,
    size_bytes: u64,
    options: &ImportOptions,
    discovery: &mut ImportDiscovery,
) {
    discovery.scanned += 1;

    if size_bytes > options.max_file_bytes {
        push_skip(discovery, path, "file is larger than 5 MB");
        return;
    }

    let Some(artifact_type) = detect_artifact_type(path) else {
        push_skip(discovery, path, "unsupported file extension");
        return;
    };

    let is_image = matches!(artifact_type, ArtifactType::Image);

    if !is_image && !is_document(path) && !is_recording(path) && !is_archive(path) && is_probably_binary(path) {
        push_skip(discovery, path, "binary file");
        return;
    }

    discovery.candidates.push(ImportCandidate {
        path: path.to_path_buf(),
        source_root: source_root.to_path_buf(),
        source_type,
        relative_path: relative_path(path, source_root),
        artifact_type,
        language: detect_language(path),
        mime_type: detect_mime(path),
        size_bytes,
    });
}

fn relative_path(path: &Path, source_root: &Path) -> String {
    if source_root.is_file() {
        return path
            .file_name()
            .and_then(|value| value.to_str())
            .map(str::to_owned)
            .unwrap_or_else(|| path.to_string_lossy().to_string())
            .replace('\\', "/");
    }

    path.strip_prefix(source_root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

/// The content type RepoMemo stores and serves for a file, from its name only:
/// never what an uploader claimed. Types a browser would run as a page
/// (HTML, scripts, anything unknown) are served as plain text; SVG keeps its
/// type for `<img>` previews, which do not run scripts.
pub fn served_mime_type(path: &Path) -> &'static str {
    match extension(path).as_deref() {
        Some("md" | "mdx") => "text/markdown; charset=utf-8",
        Some("doc") => "application/msword",
        Some("docx") => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        Some("xlsx") => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        Some("xlsm") => "application/vnd.ms-excel.sheet.macroEnabled.12",
        Some("xls") => "application/vnd.ms-excel",
        Some("pptx") => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        Some("ppt") => "application/vnd.ms-powerpoint",
        Some("pdf") => "application/pdf",
        Some("one") => "application/onenote",
        Some("msg") => "application/vnd.ms-outlook",
        Some("mbox" | "pst") => "application/octet-stream",
        Some("odt") => "application/vnd.oasis.opendocument.text",
        Some("odp") => "application/vnd.oasis.opendocument.presentation",
        Some("ods") => "application/vnd.oasis.opendocument.spreadsheet",
        Some("rtf") => "application/rtf",
        Some("epub") => "application/epub+zip",
        Some("eml") => "message/rfc822",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("heic" | "heif") => "image/heic",
        Some("avif") => "image/avif",
        Some("svg") => "image/svg+xml",
        Some("bmp") => "image/bmp",
        _ => "text/plain; charset=utf-8",
    }
}

pub fn detect_mime(path: &Path) -> Option<String> {
    let extension = extension(path)?;
    let mime = match extension.as_str() {
        "md" | "mdx" => "text/markdown",
        "zip" => "application/zip",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "m4a" => "audio/mp4",
        "ogg" => "audio/ogg",
        "flac" => "audio/flac",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        "mov" => "video/quicktime",
        "txt" => "text/plain",
        "doc" => "application/msword",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "xlsm" => "application/vnd.ms-excel.sheet.macroEnabled.12",
        "xls" => "application/vnd.ms-excel",
        "pptx" => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        "ppt" => "application/vnd.ms-powerpoint",
        "pdf" => "application/pdf",
        "one" => "application/onenote",
        "msg" => "application/vnd.ms-outlook",
        "odt" => "application/vnd.oasis.opendocument.text",
        "odp" => "application/vnd.oasis.opendocument.presentation",
        "ods" => "application/vnd.oasis.opendocument.spreadsheet",
        "rtf" => "application/rtf",
        "epub" => "application/epub+zip",
        "ipynb" => "application/x-ipynb+json",
        "log" => "text/plain",
        "xml" => "application/xml",
        "htm" => "text/html",
        "rst" => "text/x-rst",
        "adoc" => "text/plain",
        "asciidoc" => "text/plain",
        "org" => "text/plain",
        "tex" => "text/x-tex",
        "srt" => "text/plain",
        "vtt" => "text/vtt",
        "ics" => "text/calendar",
        "vcf" => "text/vcard",
        "jsonl" => "application/x-ndjson",
        "ndjson" => "application/x-ndjson",
        "drawio" => "application/xml",
        "mmd" => "text/plain",
        "puml" => "text/plain",
        "plantuml" => "text/plain",
        "mbox" => "application/mbox",
        "pst" => "application/vnd.ms-outlook-pst",
        "eml" => "message/rfc822",
        "json" => "application/json",
        "html" => "text/html",
        "css" => "text/css",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "heic" | "heif" => "image/heic",
        "avif" => "image/avif",
        "svg" => "image/svg+xml",
        "bmp" => "image/bmp",
        _ => "text/plain",
    };

    Some(mime.to_owned())
}

/// Returns an indexable, human-readable representation for a Word document.
/// DOCX is decoded from its WordprocessingML body. Legacy DOC reads the
/// WordDocument stream, which covers the common text-only Word layouts.
pub fn extract_word_text(path: &Path, bytes: &[u8]) -> Result<Option<String>> {
    match extension(path).as_deref() {
        Some("docx") => extract_docx_text(bytes, false).map(Some),
        Some("doc") => extract_legacy_doc_text(bytes).map(Some),
        Some("odt") => odf::text(bytes, false).map(Some),
        Some("rtf") => rtf::text(bytes, false).map(Some),
        _ => Ok(None),
    }
}

/// A Word document as it is indexed (V0.11.279): its headings marked as in Markdown (`## Budget`), so each starts a
/// passage under its path, and each table row on one line. A document without heading styles or tables reads as
/// [`extract_word_text`] does.
pub(crate) fn extract_word_outline(path: &Path, bytes: &[u8]) -> Result<Option<String>> {
    match extension(path).as_deref() {
        Some("docx") => extract_docx_text(bytes, true).map(Some),
        Some("odt") => odf::text(bytes, true).map(Some),
        Some("rtf") => rtf::text(bytes, true).map(Some),
        _ => extract_word_text(path, bytes),
    }
}

const MAX_WORD_XML_BYTES: u64 = 64 * 1024 * 1024;

fn extract_docx_text(bytes: &[u8], outline: bool) -> Result<String> {
    let document_xml =
        read_zip_member(bytes, "word/document.xml").context("could not read word/document.xml from the DOCX file")?;
    let mut reader = Reader::from_reader(document_xml.as_slice());
    reader.config_mut().trim_text(false);
    let mut buffer = Vec::new();
    let mut text = String::new();
    // Where the paragraph being read starts, the heading level its style gives it, and how deep in table rows it is.
    let mut paragraph_at = 0;
    let mut heading: Option<usize> = None;
    let mut rows = 0_usize;
    // The comments are shown and read after the text, each with the words it is about (V0.14.29).
    let mut comments = word_notes(bytes, "word/comments.xml", "comment");
    let mut commented: HashMap<String, usize> = HashMap::new();
    // A note stands under the paragraph or the table row that has its mark (V0.14.30).
    let footnotes = word_notes(bytes, "word/footnotes.xml", "footnote");
    let endnotes = word_notes(bytes, "word/endnotes.xml", "endnote");
    let mut marks = 0;
    let mut below = String::new();
    let mut skipped = Vec::new();

    loop {
        match reader.read_event_into(&mut buffer) {
            // The text as it is once the tracked changes are accepted, and without the instructions of its fields.
            Ok(Event::Start(event))
                if ["del", "moveFrom", "instrText"]
                    .iter()
                    .any(|tag| word_tag(event.name().as_ref(), tag)) =>
            {
                reader.read_to_end_into(event.name(), &mut skipped)?;
                skipped.clear();
            }
            Ok(Event::Empty(event))
                if word_tag(event.name().as_ref(), "footnoteReference")
                    || word_tag(event.name().as_ref(), "endnoteReference") =>
            {
                let notes = if word_tag(event.name().as_ref(), "footnoteReference") {
                    &footnotes
                } else {
                    &endnotes
                };
                let id = documents::attribute(&event, "id").unwrap_or_default();
                if let Some(note) = notes.iter().find(|note| note.id == id) {
                    marks += 1;
                    text.push_str(&format!("[{marks}]"));
                    below.push_str(&format!("\n[{marks}] {}", note.text));
                }
            }
            Ok(Event::Empty(event)) if word_tag(event.name().as_ref(), "commentRangeStart") => {
                commented.extend(documents::attribute(&event, "id").map(|id| (id, text.len())));
            }
            Ok(Event::Empty(event)) if word_tag(event.name().as_ref(), "commentRangeEnd") => {
                let id = documents::attribute(&event, "id").unwrap_or_default();
                let about = commented
                    .remove(&id)
                    .and_then(|start| text.get(start..))
                    .unwrap_or_default();
                if let Some(comment) = comments.iter_mut().find(|comment| comment.id == id) {
                    comment.about = about.split_whitespace().collect::<Vec<_>>().join(" ");
                }
            }
            Ok(Event::Start(event)) if word_tag(event.name().as_ref(), "p") => {
                if rows > 0 {
                    // A paragraph inside a cell stays on its row's line.
                    if !text.is_empty() && !text.ends_with(['\n', ' ']) {
                        text.push(' ');
                    }
                } else if !text.is_empty() && !text.ends_with('\n') {
                    text.push('\n');
                }
                paragraph_at = text.len();
                heading = None;
            }
            Ok(Event::Start(event)) | Ok(Event::Empty(event))
                if outline
                    && heading.is_none()
                    && (word_tag(event.name().as_ref(), "pStyle") || word_tag(event.name().as_ref(), "outlineLvl")) =>
            {
                heading = heading_level(&event);
            }
            Ok(Event::End(event)) if rows == 0 && word_tag(event.name().as_ref(), "p") => {
                if let Some(level) = heading.take() {
                    if !text[paragraph_at..].trim().is_empty() {
                        text.insert_str(paragraph_at, &format!("{} ", "#".repeat(level.min(6))));
                    }
                }
                text.push_str(&std::mem::take(&mut below));
            }
            Ok(Event::Start(event)) if outline && word_tag(event.name().as_ref(), "tr") => {
                if rows == 0 && !text.is_empty() && !text.ends_with('\n') {
                    text.push('\n');
                }
                rows += 1;
            }
            Ok(Event::End(event)) if rows > 0 && word_tag(event.name().as_ref(), "tc") => {
                text.truncate(text.trim_end_matches(' ').len());
                text.push_str(" | ");
            }
            Ok(Event::End(event)) if rows > 0 && word_tag(event.name().as_ref(), "tr") => {
                rows -= 1;
                if text.ends_with(" | ") {
                    text.truncate(text.len() - 3);
                }
                if rows == 0 {
                    text.push_str(&std::mem::take(&mut below));
                }
                text.push('\n');
            }
            Ok(Event::Empty(event)) if word_tag(event.name().as_ref(), "tab") => text.push('\t'),
            Ok(Event::Empty(event))
                if word_tag(event.name().as_ref(), "br") || word_tag(event.name().as_ref(), "cr") =>
            {
                text.push('\n')
            }
            Ok(Event::Text(event)) => text.push_str(&event.xml10_content()),
            Ok(Event::GeneralRef(reference)) => documents::push_reference(&mut text, &reference),
            Ok(Event::Eof) => break,
            Err(error) => return Err(anyhow::anyhow!("invalid WordprocessingML: {error}")),
            _ => {}
        }
        buffer.clear();
    }

    if !comments.is_empty() {
        text.push_str(if outline { "\n# Comments\n" } else { "\nComments\n" });
    }
    for comment in comments {
        let author = if comment.author.is_empty() {
            "Comment"
        } else {
            &comment.author
        };
        let about = comment.about.chars().take(200).collect::<String>();
        let about = if about.is_empty() {
            about
        } else {
            format!(" on \u{201c}{about}\u{201d}")
        };
        text.push_str(&format!("{author}{about}: {}\n", comment.text));
    }
    let text = normalize_word_text(&text);
    if text.is_empty() {
        bail!("The DOCX file contains no readable body text.");
    }
    Ok(text)
}

/// A comment, a footnote or an endnote of a Word file.
#[derive(Default)]
struct WordNote {
    id: String,
    author: String,
    text: String,
    /// The words of the text that it is about.
    about: String,
}

/// The comments or the notes of a Word file, each on one line. A part that is missing or broken gives none: the text is read all the same.
fn word_notes(bytes: &[u8], member: &str, tag: &str) -> Vec<WordNote> {
    let xml = read_zip_member(bytes, member).unwrap_or_default();
    let mut reader = Reader::from_reader(xml.as_slice());
    let mut buffer = Vec::new();
    let mut notes: Vec<WordNote> = Vec::new();
    loop {
        match reader.read_event_into(&mut buffer) {
            Ok(Event::Start(event)) if word_tag(event.name().as_ref(), tag) => notes.push(WordNote {
                id: documents::attribute(&event, "id").unwrap_or_default(),
                author: documents::attribute(&event, "author").unwrap_or_default(),
                ..WordNote::default()
            }),
            Ok(Event::Start(event)) if word_tag(event.name().as_ref(), "p") => {
                notes.iter_mut().last().into_iter().for_each(|note| note.text.push(' '));
            }
            Ok(Event::Text(event)) => {
                notes
                    .iter_mut()
                    .last()
                    .into_iter()
                    .for_each(|note| note.text.push_str(&event.xml10_content()));
            }
            Ok(Event::GeneralRef(reference)) => {
                notes
                    .iter_mut()
                    .last()
                    .into_iter()
                    .for_each(|note| documents::push_reference(&mut note.text, &reference));
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buffer.clear();
    }
    for note in &mut notes {
        note.text = note.text.split_whitespace().collect::<Vec<_>>().join(" ");
    }
    notes.retain(|note| !note.text.is_empty());
    notes
}

/// The heading level a paragraph property gives: the style `Heading1` to `Heading9`, or an outline level, where 0 is the
/// top.
fn heading_level(event: &quick_xml::events::BytesStart) -> Option<usize> {
    let value = documents::attribute(event, "val")?;
    if word_tag(event.name().as_ref(), "pStyle") {
        value
            .strip_prefix("Heading")?
            .parse()
            .ok()
            .filter(|level| (1..=9).contains(level))
    } else {
        value
            .parse::<usize>()
            .ok()
            .filter(|level| *level < 9)
            .map(|level| level + 1)
    }
}

fn word_tag(name: &str, local_name: &str) -> bool {
    name == local_name || name.strip_prefix("w:") == Some(local_name)
}

/// Names of every member in a ZIP archive, from its central directory.
fn zip_entry_names(bytes: &[u8]) -> Result<Vec<String>> {
    Ok(zip_entries(bytes)?.into_iter().map(|(name, _)| name).collect())
}

/// Every member with its size when unpacked, as the central directory says it.
fn zip_entries(bytes: &[u8]) -> Result<Vec<(String, u64)>> {
    let eocd_start = bytes.len().saturating_sub(65_557);
    let eocd = bytes[eocd_start..]
        .windows(4)
        .rposition(|window| window == [0x50, 0x4b, 0x05, 0x06])
        .map(|offset| eocd_start + offset)
        .ok_or_else(|| anyhow::anyhow!("ZIP end record was not found"))?;
    let entries = le_u16(bytes, eocd + 10)? as usize;
    let mut cursor = le_u32(bytes, eocd + 16)? as usize;
    let mut names = Vec::new();
    for _ in 0..entries.min(20_000) {
        if bytes.get(cursor..cursor + 4) != Some(&[0x50, 0x4b, 0x01, 0x02]) {
            bail!("ZIP central directory is malformed");
        }
        let filename_length = le_u16(bytes, cursor + 28)? as usize;
        let extra_length = le_u16(bytes, cursor + 30)? as usize;
        let comment_length = le_u16(bytes, cursor + 32)? as usize;
        let filename_start = cursor + 46;
        let filename_end = filename_start + filename_length;
        let filename = bytes
            .get(filename_start..filename_end)
            .ok_or_else(|| anyhow::anyhow!("ZIP filename is truncated"))?;
        names.push((
            String::from_utf8_lossy(filename).into_owned(),
            u64::from(le_u32(bytes, cursor + 24)?),
        ));
        cursor = filename_end + extra_length + comment_length;
    }
    Ok(names)
}

fn read_zip_member(bytes: &[u8], member_name: &str) -> Result<Vec<u8>> {
    let eocd_start = bytes.len().saturating_sub(65_557);
    let eocd = bytes[eocd_start..]
        .windows(4)
        .rposition(|window| window == [0x50, 0x4b, 0x05, 0x06])
        .map(|offset| eocd_start + offset)
        .ok_or_else(|| anyhow::anyhow!("DOCX ZIP end record was not found"))?;
    let central_directory_offset = le_u32(bytes, eocd + 16)? as usize;
    let entries = le_u16(bytes, eocd + 10)? as usize;
    let mut cursor = central_directory_offset;

    for _ in 0..entries {
        if bytes.get(cursor..cursor + 4) != Some(&[0x50, 0x4b, 0x01, 0x02]) {
            bail!("DOCX ZIP central directory is malformed");
        }
        let compression = le_u16(bytes, cursor + 10)?;
        let compressed_size = le_u32(bytes, cursor + 20)? as usize;
        let filename_length = le_u16(bytes, cursor + 28)? as usize;
        let extra_length = le_u16(bytes, cursor + 30)? as usize;
        let comment_length = le_u16(bytes, cursor + 32)? as usize;
        let local_header_offset = le_u32(bytes, cursor + 42)? as usize;
        let filename_start = cursor + 46;
        let filename_end = filename_start + filename_length;
        let filename = std::str::from_utf8(
            bytes
                .get(filename_start..filename_end)
                .ok_or_else(|| anyhow::anyhow!("DOCX ZIP filename is truncated"))?,
        )?;
        cursor = filename_end + extra_length + comment_length;

        if filename != member_name {
            continue;
        }
        if bytes.get(local_header_offset..local_header_offset + 4) != Some(&[0x50, 0x4b, 0x03, 0x04]) {
            bail!("DOCX ZIP local entry is malformed");
        }
        let local_name_length = le_u16(bytes, local_header_offset + 26)? as usize;
        let local_extra_length = le_u16(bytes, local_header_offset + 28)? as usize;
        let data_start = local_header_offset + 30 + local_name_length + local_extra_length;
        let data_end = data_start + compressed_size;
        let compressed = bytes
            .get(data_start..data_end)
            .ok_or_else(|| anyhow::anyhow!("DOCX ZIP entry is truncated"))?;
        let mut output = Vec::new();
        match compression {
            0 => output.extend_from_slice(compressed),
            8 => {
                DeflateDecoder::new(compressed)
                    .take(MAX_WORD_XML_BYTES + 1)
                    .read_to_end(&mut output)?;
            }
            _ => bail!("DOCX uses unsupported ZIP compression method {compression}"),
        }
        if output.len() as u64 > MAX_WORD_XML_BYTES {
            bail!("DOCX body exceeds the 64 MiB extraction limit");
        }
        return Ok(output);
    }
    bail!("The file does not contain {member_name}")
}

fn le_u16(bytes: &[u8], offset: usize) -> Result<u16> {
    let value = bytes
        .get(offset..offset + 2)
        .ok_or_else(|| anyhow::anyhow!("DOCX ZIP metadata is truncated"))?;
    Ok(u16::from_le_bytes([value[0], value[1]]))
}

fn le_u32(bytes: &[u8], offset: usize) -> Result<u32> {
    let value = bytes
        .get(offset..offset + 4)
        .ok_or_else(|| anyhow::anyhow!("DOCX ZIP metadata is truncated"))?;
    Ok(u32::from_le_bytes([value[0], value[1], value[2], value[3]]))
}

fn extract_legacy_doc_text(bytes: &[u8]) -> Result<String> {
    let mut compound = cfb::CompoundFile::open(Cursor::new(bytes))
        .context("legacy .doc files must use the Microsoft Compound File format")?;
    let stream = compound
        .open_stream("/WordDocument")
        .context("legacy .doc is missing its WordDocument stream")?;
    let mut word_document = Vec::new();
    stream.take(MAX_WORD_XML_BYTES + 1).read_to_end(&mut word_document)?;
    if word_document.len() as u64 > MAX_WORD_XML_BYTES {
        bail!("legacy .doc body exceeds the 64 MiB extraction limit");
    }

    let fc_min = le_u32(&word_document, 24).unwrap_or(0) as usize;
    let fc_mac = le_u32(&word_document, 28).unwrap_or(word_document.len() as u32) as usize;
    let body = word_document.get(fc_min..fc_mac).unwrap_or(&word_document);
    let likely_utf16 = body
        .chunks(2)
        .take(128)
        .filter(|pair| pair.len() == 2 && pair[1] == 0)
        .count()
        > 12;
    let text = if likely_utf16 {
        let units = body
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| u16::from_le_bytes(*pair))
            .collect::<Vec<_>>();
        String::from_utf16_lossy(&units)
    } else {
        body.iter().map(|byte| *byte as char).collect()
    };
    let text = normalize_word_text(&text);
    if text.is_empty() {
        bail!("The legacy .doc file contains no readable body text.");
    }
    Ok(text)
}

fn normalize_word_text(value: &str) -> String {
    value
        .chars()
        .map(|character| match character {
            '\r' | '\n' => '\n',
            '\t' => '\t',
            character if character.is_control() => ' ',
            character => character,
        })
        .collect::<String>()
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

fn extension(path: &Path) -> Option<String> {
    path.extension()
        .and_then(|value| value.to_str())
        .map(|value| value.to_ascii_lowercase())
}

fn is_ignored_directory(path: &Path) -> bool {
    path.file_name()
        .and_then(|value| value.to_str())
        .map(|name| IGNORED_DIRECTORIES.contains(&name))
        .unwrap_or(false)
}

fn normalize_path(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

fn push_skip(discovery: &mut ImportDiscovery, path: &Path, reason: &str) {
    discovery.skipped_items.push(ImportSkippedItem {
        path: path.to_string_lossy().to_string(),
        reason: reason.to_owned(),
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn detects_supported_artifact_types() {
        assert!(matches!(
            detect_artifact_type(Path::new("README.md")),
            Some(ArtifactType::MarkdownDoc)
        ));
        assert!(matches!(
            detect_artifact_type(Path::new("main.rs")),
            Some(ArtifactType::CodeFile)
        ));
        assert!(matches!(
            detect_artifact_type(Path::new("notes.txt")),
            Some(ArtifactType::File)
        ));
        assert!(matches!(
            detect_artifact_type(Path::new("photo.png")),
            Some(ArtifactType::Image)
        ));
        assert!(detect_artifact_type(Path::new("blob.bin")).is_none());
    }

    #[test]
    fn detects_language_from_extension() {
        assert_eq!(
            detect_language(Path::new("component.tsx")).as_deref(),
            Some("TypeScript")
        );
        assert_eq!(detect_language(Path::new("script.py")).as_deref(), Some("Python"));
        assert_eq!(detect_language(Path::new("unknown.bin")), None);
    }

    #[test]
    fn discovers_files_and_skips_ignored_directories() {
        let root = temp_path("repomemo-ingestion-discovery");
        let ignored = root.join("node_modules");
        fs::create_dir_all(&ignored).unwrap();
        fs::write(root.join("README.md"), "# RepoMemo").unwrap();
        fs::write(ignored.join("package.json"), "{}").unwrap();

        let discovery = discover_import_candidates(std::slice::from_ref(&root), &ImportOptions::default()).unwrap();

        assert_eq!(discovery.scanned, 1);
        assert_eq!(discovery.candidates.len(), 1);
        assert_eq!(discovery.candidates[0].relative_path, "README.md");
        assert!(discovery
            .skipped_items
            .iter()
            .any(|item| item.reason == "ignored directory"));

        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn detects_binary_sample() {
        let root = temp_path("repomemo-ingestion-binary");
        fs::create_dir_all(&root).unwrap();
        let file = root.join("binary.txt");
        fs::write(&file, b"\x7fELF\x02\x01\x01\x00\x00\x00\x00\x00").unwrap();

        assert!(is_probably_binary(&file));

        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn extracts_paragraphs_from_docx_body() {
        let xml = br#"<?xml version="1.0"?><w:document xmlns:w="urn:word"><w:body><w:p><w:r><w:t>Project brief</w:t></w:r></w:p><w:p><w:r><w:t>Searchable evidence</w:t></w:r></w:p></w:body></w:document>"#;
        let text = extract_word_text(Path::new("brief.docx"), &stored_docx(xml))
            .unwrap()
            .unwrap();

        assert_eq!(text, "Project brief\nSearchable evidence");
    }

    #[test]
    fn headings_are_marked_and_table_rows_kept_whole_for_indexing_only() {
        let xml = br#"<?xml version="1.0"?><w:document xmlns:w="urn:word"><w:body><w:p><w:pPr><w:pStyle w:val="Heading2"/></w:pPr><w:r><w:t>Budget</w:t></w:r></w:p><w:tbl><w:tr><w:tc><w:p><w:r><w:t>Item</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>Cost</w:t></w:r></w:p></w:tc></w:tr></w:tbl><w:p><w:r><w:t>Approved.</w:t></w:r></w:p></w:body></w:document>"#;
        let file = stored_docx(xml);
        let indexed = extract_word_outline(Path::new("plan.docx"), &file).unwrap().unwrap();
        assert_eq!(indexed, "## Budget\nItem | Cost\nApproved.");
        let shown = extract_word_text(Path::new("plan.docx"), &file).unwrap().unwrap();
        assert_eq!(shown, "Budget\nItem\nCost\nApproved.");
    }

    fn stored_docx(xml: &[u8]) -> Vec<u8> {
        let name = b"word/document.xml";
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&[0x50, 0x4b, 0x03, 0x04]);
        bytes.extend_from_slice(&20_u16.to_le_bytes());
        bytes.extend_from_slice(&0_u16.to_le_bytes());
        bytes.extend_from_slice(&0_u16.to_le_bytes());
        bytes.extend_from_slice(&0_u16.to_le_bytes());
        bytes.extend_from_slice(&0_u16.to_le_bytes());
        bytes.extend_from_slice(&0_u32.to_le_bytes());
        bytes.extend_from_slice(&(xml.len() as u32).to_le_bytes());
        bytes.extend_from_slice(&(xml.len() as u32).to_le_bytes());
        bytes.extend_from_slice(&(name.len() as u16).to_le_bytes());
        bytes.extend_from_slice(&0_u16.to_le_bytes());
        bytes.extend_from_slice(name);
        bytes.extend_from_slice(xml);

        let central_directory_offset = bytes.len() as u32;
        bytes.extend_from_slice(&[0x50, 0x4b, 0x01, 0x02]);
        bytes.extend_from_slice(&20_u16.to_le_bytes());
        bytes.extend_from_slice(&20_u16.to_le_bytes());
        bytes.extend_from_slice(&0_u16.to_le_bytes());
        bytes.extend_from_slice(&0_u16.to_le_bytes());
        bytes.extend_from_slice(&0_u16.to_le_bytes());
        bytes.extend_from_slice(&0_u16.to_le_bytes());
        bytes.extend_from_slice(&0_u32.to_le_bytes());
        bytes.extend_from_slice(&(xml.len() as u32).to_le_bytes());
        bytes.extend_from_slice(&(xml.len() as u32).to_le_bytes());
        bytes.extend_from_slice(&(name.len() as u16).to_le_bytes());
        bytes.extend_from_slice(&0_u16.to_le_bytes());
        bytes.extend_from_slice(&0_u16.to_le_bytes());
        bytes.extend_from_slice(&0_u16.to_le_bytes());
        bytes.extend_from_slice(&0_u16.to_le_bytes());
        bytes.extend_from_slice(&0_u32.to_le_bytes());
        bytes.extend_from_slice(&0_u32.to_le_bytes());
        bytes.extend_from_slice(name);

        let central_directory_size = bytes.len() as u32 - central_directory_offset;
        bytes.extend_from_slice(&[0x50, 0x4b, 0x05, 0x06]);
        bytes.extend_from_slice(&0_u16.to_le_bytes());
        bytes.extend_from_slice(&0_u16.to_le_bytes());
        bytes.extend_from_slice(&1_u16.to_le_bytes());
        bytes.extend_from_slice(&1_u16.to_le_bytes());
        bytes.extend_from_slice(&central_directory_size.to_le_bytes());
        bytes.extend_from_slice(&central_directory_offset.to_le_bytes());
        bytes.extend_from_slice(&0_u16.to_le_bytes());
        bytes
    }

    fn temp_path(prefix: &str) -> PathBuf {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        std::env::temp_dir().join(format!("{prefix}-{nanos}"))
    }
}
