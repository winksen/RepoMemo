//! What a document says about itself (V0.11.283): its title, who wrote it and when, from the properties of a Word, Excel,
//! PowerPoint or PDF file, a mail's headers, or a Markdown file's front matter. All of it is the file's own text: an author
//! is a name, never an account.

use std::path::Path;

use anyhow::{Context, Result};
use quick_xml::events::Event;
use repomemo_domain::DocumentFacts;

use super::budget::within_budget;
use super::documents::{push_reference, read_email, xml_reader};
use super::reader::{read_in_process, RequestKind};
use super::{extension, read_zip_member};

/// The longest title or author name kept.
const MAX_VALUE_CHARS: usize = 200;

/// The facts a file carries, or nothing when it says nothing. A binary document is parsed where its text is: in a reader
/// process, or within the same time budget.
pub fn document_facts(path: &Path, bytes: &[u8]) -> Result<Option<DocumentFacts>> {
    match extension(path).as_deref() {
        Some("md" | "mdx") => Ok(repomemo_domain::decode_text(bytes)
            .and_then(|text| front_matter_facts(&text))
            .filter(says_something)),
        Some("docx" | "xlsx" | "xlsm" | "pptx" | "odt" | "odp" | "ods" | "pdf" | "eml" | "msg") => {
            let name = path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
            if let Some(answer) = read_in_process(RequestKind::Facts, "document reader", &name, bytes) {
                return serde_json::from_slice(&answer?)
                    .context("The document reader gave an answer that could not be read.");
            }
            let (path, bytes) = (path.to_path_buf(), bytes.to_vec());
            within_budget("document reader", move || Ok(read_facts(&path, &bytes)))
        }
        _ => Ok(None),
    }
}

/// The reader process's side of [`document_facts`]: the facts, as JSON.
pub(crate) fn serve_facts(path: &Path, bytes: &[u8]) -> Result<Vec<u8>> {
    Ok(serde_json::to_vec(&read_facts(path, bytes))?)
}

fn read_facts(path: &Path, bytes: &[u8]) -> Option<DocumentFacts> {
    match extension(path).as_deref() {
        Some("pdf") => pdf_facts(bytes),
        Some("eml" | "msg") => mail_facts(path, bytes),
        _ => office_facts(bytes),
    }
    .filter(says_something)
}

fn says_something(facts: &DocumentFacts) -> bool {
    *facts != DocumentFacts::default()
}

fn clean(value: &str) -> Option<String> {
    let value: String = value
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(MAX_VALUE_CHARS)
        .collect();
    (!value.is_empty()).then_some(value)
}

/// The day of a date written `YYYY-MM-DD…`.
fn day(value: &str) -> Option<String> {
    let day = value.trim().get(..10)?;
    day.bytes()
        .enumerate()
        .all(|(index, byte)| match index {
            4 | 7 => byte == b'-',
            _ => byte.is_ascii_digit(),
        })
        .then(|| day.to_owned())
}

/// `docProps/core.xml`, which Word, Excel and PowerPoint all write, or the `meta.xml` of an OpenDocument file.
fn office_facts(bytes: &[u8]) -> Option<DocumentFacts> {
    let xml = read_zip_member(bytes, "docProps/core.xml")
        .or_else(|_| read_zip_member(bytes, "meta.xml"))
        .ok()?;
    Some(core_properties(&xml))
}

fn core_properties(xml: &[u8]) -> DocumentFacts {
    let mut reader = xml_reader(xml);
    let mut buffer = Vec::new();
    let mut value = String::new();
    let mut facts = DocumentFacts::default();
    loop {
        match reader.read_event_into(&mut buffer) {
            Ok(Event::Start(_)) => value.clear(),
            Ok(Event::Text(text)) => value.push_str(&text.xml10_content()),
            Ok(Event::GeneralRef(reference)) => push_reference(&mut value, &reference),
            Ok(Event::End(element)) => {
                match element.name().as_ref().rsplit(':').next().unwrap_or_default() {
                    "title" => facts.title = clean(&value),
                    // In an OpenDocument file `creator` is who saved it last.
                    "initial-creator" => facts.author = clean(&value),
                    "creator" => facts.author = facts.author.take().or_else(|| clean(&value)),
                    "created" | "creation-date" => facts.created = day(&value),
                    "modified" | "date" => facts.modified = day(&value),
                    _ => {}
                }
                value.clear();
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buffer.clear();
    }
    facts
}

/// The PDF's information dictionary.
fn pdf_facts(bytes: &[u8]) -> Option<DocumentFacts> {
    std::panic::catch_unwind(|| {
        let document = pdf_extract::Document::load_mem(bytes).ok()?;
        let info = document.trailer.get(b"Info").ok()?;
        let info = match info.as_reference() {
            Ok(id) => document.get_object(id).ok()?,
            Err(_) => info,
        };
        let info = info.as_dict().ok()?;
        let text = |key: &[u8]| info.get(key).ok().and_then(|value| value.as_str().ok()).map(pdf_string);
        Some(DocumentFacts {
            title: text(b"Title").as_deref().and_then(clean),
            author: text(b"Author").as_deref().and_then(clean),
            created: text(b"CreationDate").as_deref().and_then(pdf_day),
            modified: text(b"ModDate").as_deref().and_then(pdf_day),
            ..Default::default()
        })
    })
    .ok()
    .flatten()
}

/// A PDF string is UTF-16 when it starts with its mark, else near enough to Latin-1.
fn pdf_string(bytes: &[u8]) -> String {
    match bytes.strip_prefix(&[0xFE, 0xFF]) {
        Some(wide) => {
            let units: Vec<u16> = wide
                .as_chunks::<2>()
                .0
                .iter()
                .map(|pair| u16::from_be_bytes(*pair))
                .collect();
            String::from_utf16_lossy(&units)
        }
        None => std::str::from_utf8(bytes)
            .map(str::to_owned)
            .unwrap_or_else(|_| bytes.iter().map(|&byte| byte as char).collect()),
    }
}

/// `D:20240131120000+01'00'` is 31 January 2024.
fn pdf_day(value: &str) -> Option<String> {
    let digits = value.strip_prefix("D:").unwrap_or(value).get(..8)?;
    digits
        .bytes()
        .all(|byte| byte.is_ascii_digit())
        .then(|| format!("{}-{}-{}", &digits[..4], &digits[4..6], &digits[6..]))
}

fn mail_facts(path: &Path, bytes: &[u8]) -> Option<DocumentFacts> {
    let mail = read_email(path, bytes).ok()?;
    Some(DocumentFacts {
        title: mail.subject.as_deref().and_then(clean),
        author: mail.from.as_deref().and_then(clean),
        created: mail.date.as_deref().and_then(day),
        thread: mail.thread,
        ..Default::default()
    })
}

/// `title`, `author`, `date` and `updated` from the block between two `---` at the top of a Markdown file.
fn front_matter_facts(text: &str) -> Option<DocumentFacts> {
    let mut lines = text.trim_start_matches('\u{feff}').lines();
    if lines.next()?.trim_end() != "---" {
        return None;
    }
    let mut facts = DocumentFacts::default();
    for line in lines.take(40).take_while(|line| line.trim_end() != "---") {
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let value = value.trim().trim_matches(['"', '\'']);
        match key {
            "title" => facts.title = clean(value),
            "author" => facts.author = clean(value),
            "date" | "created" => facts.created = day(value),
            "updated" | "modified" => facts.modified = day(value),
            _ => {}
        }
    }
    Some(facts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn front_matter_gives_a_title_an_author_and_days() {
        let text =
            "---\ntitle: \"Retention\"\nauthor: Ada Lovelace\ndate: 2026-03-01T10:00:00Z\nupdated: soon\n---\n# x";
        let facts = document_facts(Path::new("a.md"), text.as_bytes()).unwrap().unwrap();
        assert_eq!(facts.title.as_deref(), Some("Retention"));
        assert_eq!(facts.author.as_deref(), Some("Ada Lovelace"));
        assert_eq!(facts.created.as_deref(), Some("2026-03-01"));
        assert_eq!(facts.modified, None);
        assert_eq!(document_facts(Path::new("a.md"), b"# No front matter").unwrap(), None);
    }

    #[test]
    fn office_properties_and_pdf_dates_are_read() {
        let xml = br#"<cp:coreProperties><dc:title>Q&amp;A</dc:title><dc:creator>Ada</dc:creator><dcterms:modified>2026-04-02T08:00:00Z</dcterms:modified></cp:coreProperties>"#;
        let facts = core_properties(xml);
        assert_eq!(facts.title.as_deref(), Some("Q&A"));
        assert_eq!(facts.modified.as_deref(), Some("2026-04-02"));
        assert_eq!(pdf_day("D:20240131120000+01'00'").as_deref(), Some("2024-01-31"));
        assert_eq!(pdf_string(&[0xFE, 0xFF, 0x00, 0x41]), "A");
    }
}
