//! Formats that are read as text with headings (V0.14.46 and after), and have no page of their own in the client.

use std::path::Path;

use anyhow::{bail, Context, Result};
use quick_xml::events::Event;
use serde_json::Value;

use crate::documents::{attribute, xml_reader};
use crate::{extension, html, read_zip_member};

/// The text of the file, its headings marked as in Markdown.
pub(crate) fn text(path: &Path, bytes: &[u8], left_out: &mut Vec<String>) -> Result<String> {
    let text = || repomemo_domain::decode_text_lossy(bytes);
    match extension(path).as_deref() {
        Some("epub") => book(bytes, left_out),
        Some("ipynb") => notebook(&text(), left_out),
        _ => bail!("This format is not read."),
    }
}

/// The chapters of a book in the order they are read.
fn book(bytes: &[u8], left_out: &mut Vec<String>) -> Result<String> {
    let container = read_zip_member(bytes, "META-INF/container.xml").context("this does not look like an EPUB book")?;
    let mut package = None;
    each(&container, |name, tag| {
        if name == "rootfile" && package.is_none() {
            package = attribute(tag, "full-path");
        }
    })?;
    let package = package.context("the EPUB does not say where its chapters are")?;
    let folder = package.rsplit_once('/').map_or("", |(folder, _)| folder);
    let (mut files, mut order) = (std::collections::HashMap::new(), Vec::new());
    each(&read_zip_member(bytes, &package)?, |name, tag| match name {
        "item" => files.extend(attribute(tag, "id").zip(attribute(tag, "href"))),
        "itemref" => order.extend(attribute(tag, "idref")),
        _ => {}
    })?;
    // It names the files that are encrypted; the fonts of a free book often are.
    let locked = read_zip_member(bytes, "META-INF/encryption.xml").unwrap_or_default();
    let locked = String::from_utf8_lossy(&locked);
    let (mut text, mut unread) = (String::new(), 0);
    for file in order.iter().filter_map(|id| files.get(id)) {
        let file = member_of(folder, file);
        let page = match read_zip_member(bytes, &file) {
            Ok(page) if !locked.contains(&file) => page,
            _ => {
                unread += 1;
                continue;
            }
        };
        let page = repomemo_domain::decode_text_lossy(&page);
        let chapter = html::markdown(&page);
        if chapter.is_empty() {
            continue;
        }
        // A chapter without a heading has the title of its file.
        if !chapter.starts_with('#') && !chapter.contains("\n#") {
            if let Some(title) = html::element(&page, "title")
                .map(html::markdown)
                .filter(|title| !title.is_empty())
            {
                text.push_str(&format!("# {}\n", title.replace('\n', " ")));
            }
        }
        text.push_str(&chapter);
        text.push_str("\n\n");
    }
    if unread > 0 {
        left_out.push(format!(
            "{unread} of {} chapters are missing or encrypted, and were not read.",
            order.len()
        ));
    }
    Ok(text.trim_end().to_owned())
}

/// The path of a file inside the archive, as a chapter list names it from its folder.
fn member_of(folder: &str, href: &str) -> String {
    let href = href.split('#').next().unwrap_or_default().replace("%20", " ");
    let mut parts: Vec<&str> = folder.split('/').filter(|part| !part.is_empty()).collect();
    for part in href.split('/') {
        match part {
            ".." => drop(parts.pop()),
            "" | "." => {}
            part => parts.push(part),
        }
    }
    parts.join("/")
}

/// Each element of an XML file, by its name without a prefix.
fn each(xml: &[u8], mut found: impl FnMut(&str, &quick_xml::events::BytesStart)) -> Result<()> {
    let mut reader = xml_reader(xml);
    let mut buffer = Vec::new();
    loop {
        match reader.read_event_into(&mut buffer) {
            Ok(Event::Start(tag) | Event::Empty(tag)) => found(tag.local_name().as_ref(), &tag),
            Ok(Event::Eof) => return Ok(()),
            Err(error) => bail!("invalid XML: {error}"),
            _ => {}
        }
        buffer.clear();
    }
}

/// The cells of a Jupyter notebook in order, the code between fences. What the code printed is left out.
fn notebook(text: &str, left_out: &mut Vec<String>) -> Result<String> {
    let notebook: Value = serde_json::from_str(text).context("this does not look like a Jupyter notebook")?;
    // Before version 4 the cells were in a worksheet.
    let cells = notebook["cells"].as_array();
    let cells = cells.or_else(|| notebook["worksheets"][0]["cells"].as_array());
    let cells = cells.context("the notebook holds no cells")?;
    let language = notebook["metadata"]["kernelspec"]["language"].as_str();
    let language = language.or_else(|| notebook["metadata"]["language_info"]["name"].as_str());
    let written = |cell: &Value| match cell.get("source").or_else(|| cell.get("input")) {
        Some(Value::String(source)) => source.clone(),
        Some(Value::Array(lines)) => lines.iter().filter_map(Value::as_str).collect(),
        _ => String::new(),
    };
    let (mut text, mut printed) = (String::new(), 0);
    for cell in cells {
        let source = written(cell);
        printed += usize::from(cell["outputs"].as_array().is_some_and(|outputs| !outputs.is_empty()));
        if source.trim().is_empty() {
            continue;
        }
        if cell["cell_type"] == "code" {
            text.push_str(&format!(
                "```{}\n{}\n```\n\n",
                language.unwrap_or("python"),
                source.trim_end()
            ));
        } else {
            text.push_str(&format!("{}\n\n", source.trim_end()));
        }
    }
    if printed > 0 {
        left_out.push(format!("What the code of {printed} cells printed was not read."));
    }
    Ok(text.trim_end().to_owned())
}
