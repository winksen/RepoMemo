//! OpenDocument text and slides (V0.14.43): `content.xml`, which LibreOffice and others write.

use anyhow::{anyhow, bail, Context, Result};
use quick_xml::events::{BytesStart, Event};
use repomemo_domain::SlidePreview;

use crate::documents::{attribute, push_reference, xml_reader};
use crate::read_zip_member;

/// The text of a document, one line a paragraph and a table row. `marked` writes the headings as in Markdown.
pub(crate) fn text(bytes: &[u8], marked: bool) -> Result<String> {
    let text = read(bytes, marked)?.0;
    if text.trim().is_empty() {
        bail!("The document contains no readable text.");
    }
    Ok(text.trim().to_owned())
}

pub(crate) fn slides(bytes: &[u8]) -> Result<Vec<SlidePreview>> {
    let slides = read(bytes, false)?.1;
    if slides.is_empty() {
        bail!("The presentation has no readable slides.");
    }
    Ok(slides)
}

/// Whether the file opens only with a password: its list of parts then says how each is encrypted.
pub(crate) fn needs_password(bytes: &[u8]) -> bool {
    read_zip_member(bytes, "META-INF/manifest.xml")
        .is_ok_and(|xml| String::from_utf8_lossy(&xml).contains("encryption-data"))
}

#[derive(Default)]
struct Page {
    text: String,
    slides: Vec<SlidePreview>,
    title: Option<String>,
    notes: Option<String>,
    /// Where the title or the notes being read start.
    from: usize,
    marked: bool,
    paragraphs: usize,
    rows: usize,
    footnotes: usize,
    items: usize,
    /// The next paragraph is the first of a list's item.
    starts_item: bool,
}

fn read(bytes: &[u8], marked: bool) -> Result<(String, Vec<SlidePreview>)> {
    let xml = read_zip_member(bytes, "content.xml").context("this does not look like an OpenDocument file")?;
    let mut reader = xml_reader(&xml);
    let (mut buffer, mut skipped) = (Vec::new(), Vec::new());
    let mut page = Page {
        marked,
        ..Page::default()
    };
    // A frame is a title by its class, which its end does not repeat.
    let mut frames = Vec::new();
    loop {
        match reader.read_event_into(&mut buffer) {
            Ok(Event::Start(event)) => match event.local_name().as_ref() {
                // What was deleted, a note's number and a comment are no text of the document.
                "tracked-changes" | "note-citation" | "annotation" => {
                    reader.read_to_end_into(event.name(), &mut skipped)?;
                    skipped.clear();
                }
                "frame" => {
                    let is_title = attribute(&event, "class").as_deref() == Some("title");
                    page.from = if is_title { page.text.len() } else { page.from };
                    frames.push(is_title);
                }
                _ => page.start(&event),
            },
            Ok(Event::Empty(event)) => match event.local_name().as_ref() {
                "tab" => page.text.push('\t'),
                "line-break" if page.rows == 0 => page.text.push('\n'),
                "s" | "line-break" => page.text.push(' '),
                // An empty cell keeps its place.
                "table-cell" | "covered-table-cell" if page.rows > 0 => page.text.push_str(" | "),
                _ => {}
            },
            Ok(Event::End(event)) => match event.local_name().as_ref() {
                "frame" => {
                    if frames.pop() == Some(true) {
                        page.title = page.taken();
                    }
                }
                name => page.end(name),
            },
            Ok(Event::Text(text)) if page.paragraphs > 0 => page.text.push_str(&text.xml10_content()),
            Ok(Event::GeneralRef(reference)) if page.paragraphs > 0 => push_reference(&mut page.text, &reference),
            Ok(Event::Eof) => break,
            Err(error) => return Err(anyhow!("invalid OpenDocument text: {error}")),
            _ => {}
        }
        buffer.clear();
    }
    Ok((page.text, page.slides))
}

impl Page {
    fn start(&mut self, event: &BytesStart) {
        match event.local_name().as_ref() {
            name @ ("p" | "h") => {
                self.paragraphs += 1;
                if self.rows > 0 || self.footnotes > 0 {
                    if !self.text.is_empty() && !self.text.ends_with(['\n', ' ', '(']) {
                        self.text.push(' ');
                    }
                    return;
                }
                self.new_line();
                let level = attribute(event, "outline-level").and_then(|level| level.parse().ok());
                if name == "h" && self.marked {
                    self.text.push_str(&"#".repeat(level.unwrap_or(1).clamp(1, 6)));
                    self.text.push(' ');
                } else if std::mem::take(&mut self.starts_item) {
                    self.text.push_str(&"  ".repeat(self.items.saturating_sub(1)));
                    self.text.push_str("- ");
                }
            }
            "list-item" => {
                self.items += 1;
                self.starts_item = true;
            }
            "table-row" => {
                if self.rows == 0 {
                    self.new_line();
                }
                self.rows += 1;
            }
            "note" => {
                self.footnotes += 1;
                self.text.push_str(" (");
            }
            "page" => self.text.clear(),
            "notes" => self.from = self.text.len(),
            _ => {}
        }
    }

    fn end(&mut self, name: &str) {
        match name {
            "p" | "h" => self.paragraphs = self.paragraphs.saturating_sub(1),
            "list-item" => {
                self.items = self.items.saturating_sub(1);
                self.starts_item = false;
            }
            "table-cell" | "covered-table-cell" if self.rows > 0 => self.text.push_str(" | "),
            "table-row" => {
                let end = self.text.trim_end_matches([' ', '|']).len();
                self.text.truncate(end);
                self.rows = self.rows.saturating_sub(1);
                self.new_line();
            }
            "note" => {
                self.footnotes = self.footnotes.saturating_sub(1);
                self.text.push(')');
            }
            "notes" => self.notes = self.taken(),
            "page" => {
                let lines = self.text.lines().map(str::trim).filter(|line| !line.is_empty());
                self.slides.push(SlidePreview {
                    number: self.slides.len() + 1,
                    title: self.title.take(),
                    text: lines.map(str::to_owned).collect(),
                    notes: self.notes.take(),
                });
                self.text.clear();
            }
            _ => {}
        }
    }

    fn new_line(&mut self) {
        if !self.text.is_empty() && !self.text.ends_with('\n') {
            self.text.push('\n');
        }
    }

    /// The title or the notes just read, taken out of the slide's text.
    fn taken(&mut self) -> Option<String> {
        let taken = self.text.split_off(self.from.min(self.text.len()));
        let taken = taken.trim();
        (!taken.is_empty()).then(|| taken.to_owned())
    }
}
