//! A OneNote section (`.one`), page by page (V0.14.37).

use std::path::Path;

use onenote_parser::contents::{Content, Image, OutlineElement, OutlineItem};
use onenote_parser::page::{Page, PageContent};
use onenote_parser::section::Section;
use onenote_parser::Parser;

/// The text of a section, or none when it cannot be opened or holds no text. `marked` writes the section, its pages and their
/// subpages as headings, for a passage to name them.
pub(crate) fn section_text(path: &Path, bytes: &[u8], marked: bool) -> Option<String> {
    let name = path.file_name()?.to_string_lossy().into_owned();
    let section = Parser::new().parse_section_buffer(bytes, name.as_str().into()).ok()?;
    text_of(&section, marked)
}

fn text_of(section: &Section, marked: bool) -> Option<String> {
    let mut lines = Vec::new();
    if marked {
        lines.push(format!("# {}", section.display_name().trim_end_matches(".one")));
    }
    let titles = lines.len();
    for page in section.page_series().iter().flat_map(|series| series.pages()) {
        let title = page.title_text().map(clean).filter(|title| !title.is_empty());
        let title = title.unwrap_or_else(|| "Untitled page".to_owned());
        let mut body = Vec::new();
        page_lines(page, &mut body);
        // A page without a title takes the first line of its text as one.
        if body.first() == Some(&title) {
            body.remove(0);
        }
        if body.is_empty() && page.title_text().is_none() {
            continue;
        }
        // Level 1 is a page, 2 and 3 its subpages.
        let depth = page.level().clamp(1, 3) as usize + 1;
        let mark = if marked {
            format!("{} ", "#".repeat(depth))
        } else {
            String::new()
        };
        lines.push(format!("\n{mark}{}", title.replace('\n', " ")));
        lines.extend(body);
    }
    (lines.len() > titles).then(|| lines.join("\n").trim().to_owned())
}

fn page_lines(page: &Page, lines: &mut Vec<String>) {
    for content in page.contents() {
        match content {
            PageContent::Outline(outline) => items(outline.items(), lines),
            PageContent::Image(image) => image_lines(image, lines),
            PageContent::EmbeddedFile(file) => lines.push(format!("[Attached file: {}]", clean(file.filename()))),
            PageContent::Ink(_) | PageContent::Unknown => {}
        }
    }
    // What OneNote itself read in the handwriting.
    if let Some(ink) = page.ink_recognition() {
        push(&ink.text(), lines);
    }
}

fn items(outline: &[OutlineItem], lines: &mut Vec<String>) {
    for item in outline {
        match item {
            OutlineItem::Group(group) => items(group.outlines(), lines),
            OutlineItem::Element(element) => element_lines(element, lines),
        }
    }
}

fn element_lines(element: &OutlineElement, lines: &mut Vec<String>) {
    let start = lines.len();
    for content in element.contents() {
        match content {
            Content::RichText(text) => push(text.text(), lines),
            Content::Table(table) => {
                for row in table.contents() {
                    let cells = row.contents().iter().map(|cell| {
                        let mut inside = Vec::new();
                        cell.contents()
                            .iter()
                            .for_each(|element| element_lines(element, &mut inside));
                        inside.join(" ").replace('\n', " ")
                    });
                    lines.push(cells.collect::<Vec<_>>().join(" | "));
                }
            }
            Content::Image(image) => image_lines(image, lines),
            Content::EmbeddedFile(file) => lines.push(format!("[Attached file: {}]", clean(file.filename()))),
            Content::Ink(_) | Content::Unknown => {}
        }
    }
    if let Some(line) = lines.get_mut(start).filter(|_| !element.list_contents().is_empty()) {
        line.insert_str(0, "- ");
    }
    items(element.children(), lines);
}

/// The words that OneNote read in a picture.
fn image_lines(image: &Image, lines: &mut Vec<String>) {
    if let Some(text) = image.text().filter(|text| !text.trim().is_empty()).or(image.alt_text()) {
        push(text, lines);
    }
}

fn push(text: &str, lines: &mut Vec<String>) {
    let text = clean(text);
    if !text.is_empty() {
        lines.push(text);
    }
}

/// Without the hidden mark that holds the address of a link, and with a line break where OneNote has a vertical tab.
fn clean(text: &str) -> String {
    const LINK: &str = "\u{fddf}HYPERLINK \"";
    let mut kept = String::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once(LINK) {
        kept.push_str(before);
        rest = after.split_once('"').map_or("", |(_, shown)| shown);
    }
    kept.push_str(rest);
    kept.replace(['\u{b}', '\r'], "\n").replace('\0', "").trim().to_owned()
}
