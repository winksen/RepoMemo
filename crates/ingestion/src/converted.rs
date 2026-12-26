//! Formats that are read as text with headings (V0.14.46 and after), and have no page of their own in the client.

use std::path::Path;

use anyhow::{bail, Context, Result};
use quick_xml::events::Event;
use serde_json::Value;

use crate::documents::{attribute, push_reference, xml_reader, MAX_INDEX_CHARS};
use crate::{extension, html, mailbox, markup, read_zip_member};

/// The text of the file, its headings marked as in Markdown.
pub(crate) fn text(path: &Path, bytes: &[u8], left_out: &mut Vec<String>) -> Result<String> {
    let text = || repomemo_domain::decode_text_lossy(bytes);
    match extension(path).as_deref() {
        Some("epub") => book(bytes, left_out),
        Some("ipynb") => notebook(&text(), left_out),
        Some("log") => Ok(log(&text(), left_out)),
        Some("xml") => Ok(elements(&text(), left_out)),
        Some("html" | "htm") => Ok(web_page(&text())),
        Some("rst") => Ok(markup::restructured(&text())),
        Some("adoc" | "asciidoc") => Ok(markup::asciidoc(&text())),
        Some("org") => Ok(markup::org(&text())),
        Some("tex") => Ok(markup::latex(&text())),
        Some("srt" | "vtt") => Ok(subtitles(&text())),
        Some("ics" | "vcf") => Ok(cards(&text())),
        Some("jsonl" | "ndjson") => Ok(records(&text(), left_out)),
        Some("drawio") => drawing(&text()),
        Some("mmd") => Ok(format!("```mermaid\n{}\n```", text().trim())),
        Some("puml" | "plantuml") => Ok(format!("```plantuml\n{}\n```", text().trim())),
        Some("mbox" | "pst") => mailbox::listing(path, bytes, left_out),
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
        let chapter = html::markdown(&page, &[]);
        if chapter.is_empty() {
            continue;
        }
        text.push_str(&titled(&page, chapter));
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

/// The text of a page, under the page's title when it has no heading.
fn titled(page: &str, text: String) -> String {
    if text.starts_with('#') || text.contains("\n#") {
        return text;
    }
    match html::element(page, "title").map(|title| html::markdown(title, &[])) {
        Some(title) if !title.is_empty() => format!("# {}\n{text}", title.replace('\n', " ")),
        _ => text,
    }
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

/// The most of a log that is read: its end, where the latest lines are.
const MAX_LOG_BYTES: usize = 2 * 1024 * 1024;

/// The lines of a log under the hour they were written in.
fn log(text: &str, left_out: &mut Vec<String>) -> String {
    let mut start = text.len().saturating_sub(MAX_LOG_BYTES);
    while !text.is_char_boundary(start) {
        start += 1;
    }
    if start > 0 {
        start += text[start..].find('\n').map_or(0, |end| end + 1);
        left_out.push("Only the last 2 MB of this log were read.".to_owned());
    }
    let (mut read, mut hour) = (String::new(), String::new());
    for line in text[start..].lines() {
        // The colours of a terminal.
        let line: String = line
            .split('\u{1b}')
            .enumerate()
            .map(|(at, part)| match part.split_once('m') {
                Some((code, rest)) if at > 0 && code.starts_with('[') => rest,
                _ => part,
            })
            .collect();
        if let Some(new) = hour_of(&line).filter(|new| *new != hour) {
            read.push_str(&format!("# {new}\n"));
            hour = new;
        }
        if line.trim_start().starts_with('#') {
            read.push('\\');
        }
        read.push_str(&line);
        read.push('\n');
    }
    read.trim_end().to_owned()
}

/// The day and hour at the start of a line of a log, as it writes them: `2026-03-14 10:00`, `Mar 14 10:00`.
fn hour_of(line: &str) -> Option<String> {
    let head: String = line.chars().take(80).collect();
    let bytes = head.as_bytes();
    let two_digits = |at: usize| {
        bytes
            .get(at..at + 2)
            .is_some_and(|pair| pair.iter().all(u8::is_ascii_digit))
    };
    let colon = |at: usize| bytes.get(at) == Some(&b':');
    let time = |at: &usize| {
        (*at == 0 || !bytes[at - 1].is_ascii_digit())
            && two_digits(*at)
            && colon(at + 2)
            && two_digits(at + 3)
            && colon(at + 5)
            && two_digits(at + 6)
    };
    let at = (0..bytes.len()).find(time)?;
    let before = head[..at].trim_end_matches([' ', 'T', ':', ',']);
    let mut words = before
        .rsplit([' ', '[', '(', '"', '\t'])
        .filter(|word| !word.is_empty());
    let last = words.next().unwrap_or_default();
    let number = last.starts_with(|first: char| first.is_ascii_digit());
    let day = match last.len() {
        1 | 2 if number => format!("{} {last} ", words.next().unwrap_or_default()),
        6..=11 if number && last.contains(['-', '/', '.']) => format!("{last} "),
        _ => String::new(),
    };
    Some(format!("{day}{}:00", &head[at..at + 2]))
}

/// Each element of an XML file that holds text, and each attribute, after its path from the root.
fn elements(xml: &str, left_out: &mut Vec<String>) -> String {
    let mut reader = xml_reader(xml.as_bytes());
    let (mut buffer, mut text) = (Vec::new(), String::new());
    let (mut path, mut value): (Vec<String>, String) = (Vec::new(), String::new());
    fn write(text: &mut String, path: &[String], name: &str, value: &str) {
        let value = value.split_whitespace().collect::<Vec<_>>().join(" ");
        if !value.is_empty() {
            // The root is the title of the file, not repeated on each line.
            let path = path.get(1..).unwrap_or_default().join("/");
            let name = format!(
                "{path}{}{name}",
                if path.is_empty() || name.is_empty() { "" } else { "/" }
            );
            text.push_str(&if name.is_empty() {
                value
            } else {
                format!("{name}: {value}")
            });
            text.push('\n');
        }
    }
    loop {
        // One path a line can be far more than the file itself.
        if text.len() > MAX_INDEX_CHARS {
            left_out.push("The end of this file was not read.".to_owned());
            break;
        }
        let event = reader.read_event_into(&mut buffer);
        match event {
            Ok(Event::Start(ref tag) | Event::Empty(ref tag)) => {
                write(&mut text, &path, "", &std::mem::take(&mut value));
                let name = tag.local_name().as_ref().to_owned();
                if path.is_empty() {
                    text.push_str(&format!("# {name}\n"));
                }
                path.push(name);
                for attribute in tag.attributes().flatten() {
                    let name = attribute.key.as_ref();
                    if let Ok(value) = attribute.normalized_value(quick_xml::XmlVersion::Implicit1_0) {
                        if !name.starts_with("xmlns") {
                            write(&mut text, &path, &format!("@{name}"), &value);
                        }
                    }
                }
                if matches!(event, Ok(Event::Empty(_))) {
                    path.pop();
                }
            }
            Ok(Event::End(_)) => {
                write(&mut text, &path, "", &std::mem::take(&mut value));
                path.pop();
            }
            Ok(Event::Text(words)) => value.push_str(&words.xml10_content()),
            Ok(Event::CData(words)) => value.push_str(&words.xml10_content()),
            Ok(Event::GeneralRef(reference)) => push_reference(&mut value, &reference),
            Ok(Event::Eof) => break,
            Err(_) => {
                left_out.push("This file stops being valid XML at some point, and was read up to there.".to_owned());
                break;
            }
            _ => {}
        }
        buffer.clear();
    }
    text.trim_end().to_owned()
}

/// The article of a web page, under the title of the page when it has no heading of its own.
fn web_page(page: &str) -> String {
    let whole = || html::element(page, "body").unwrap_or(page);
    let main = html::element(page, "main").or_else(|| html::element(page, "article"));
    // What is around the article where a page does not say which part it is.
    let around = ["header", "footer", "aside"];
    let mut text = html::markdown(main.unwrap_or_else(whole), &around);
    if text.is_empty() {
        text = html::markdown(whole(), &[]);
    }
    titled(page, text)
}

/// What is said in subtitles, each line after its time, under the minute it is said in.
fn subtitles(text: &str) -> String {
    let (mut read, mut minute, mut before) = (String::new(), String::new(), String::new());
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        let Some((start, _)) = line.split_once("-->") else {
            continue;
        };
        // `01:02,500` and `00:01:02.500`.
        let start = start.trim().split([',', '.']).next().unwrap_or_default();
        let start = if start.matches(':').count() < 2 {
            format!("00:{start}")
        } else {
            start.to_owned()
        };
        let said = lines.by_ref().take_while(|line| !line.trim().is_empty());
        // `<v Ada>` names who speaks.
        let said: Vec<String> = said
            .map(
                |line| match line.strip_prefix("<v ").and_then(|line| line.split_once('>')) {
                    Some((who, words)) => html::markdown(&format!("{who}: {words}"), &[]),
                    None => html::markdown(line, &[]),
                },
            )
            // A caption that scrolls says the same line again.
            .filter(|line| !line.is_empty() && std::mem::replace(&mut before, line.clone()) != *line)
            .collect();
        if said.is_empty() {
            continue;
        }
        let now = start.rsplit_once(':').map_or(start.as_str(), |(minute, _)| minute);
        if now != minute {
            read.push_str(&format!("# {now}:00\n"));
            minute = now.to_owned();
        }
        read.push_str(&format!("{start} {}\n", said.join(" ")));
    }
    read.trim_end().to_owned()
}

/// A line of a calendar or a contact: its name, its settings and its value.
struct Property {
    name: String,
    settings: String,
    value: String,
}

/// The lines of a calendar or of contacts, those that were folded put back together.
fn properties(text: &str) -> Vec<Property> {
    let text = text.replace("\r\n", "\n").replace("\n ", "").replace("\n\t", "");
    // The old way to write accents has its own way to fold.
    let text = if text.contains("QUOTED-PRINTABLE") {
        text.replace("=\n", "")
    } else {
        text
    };
    let property = |line: &str| {
        let mut quoted = false;
        let end = line.find(|sign| {
            quoted ^= sign == '"';
            sign == ':' && !quoted
        })?;
        let (name, settings) = line[..end].split_once(';').unwrap_or((&line[..end], ""));
        let mut value = line[end + 1..].to_owned();
        if settings.to_ascii_uppercase().contains("QUOTED-PRINTABLE") {
            let decoded = mail_parser::decoders::quoted_printable::quoted_printable_decode(value.as_bytes());
            value = decoded.map_or(value, |decoded| {
                repomemo_domain::decode_text_lossy(&decoded).into_owned()
            });
        }
        let value = value.replace("\\\\", "\u{1}").replace("\\n", "\n").replace("\\N", "\n");
        let value = value.replace("\\,", ",").replace("\\;", ";").replace('\u{1}', "\\");
        Some(Property {
            // `item1.EMAIL` is an e-mail with a group.
            name: name.rsplit('.').next().unwrap_or(name).to_ascii_uppercase(),
            settings: settings.to_owned(),
            value: value.trim().to_owned(),
        })
    };
    text.lines().filter_map(property).collect()
}

impl Property {
    fn setting(&self, name: &str) -> Option<&str> {
        let mut settings = self.settings.split(';').filter_map(|setting| setting.split_once('='));
        settings
            .find(|(known, _)| known.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.trim_matches('"'))
    }

    /// `20260314T100000Z` as `2026-03-14 10:00 UTC`.
    fn date(&self) -> String {
        let value = &self.value;
        let part = |from: usize, to: usize| value.get(from..to).unwrap_or_default();
        if value.len() < 8 || !part(0, 8).bytes().all(|digit| digit.is_ascii_digit()) {
            return value.clone();
        }
        let day = format!("{}-{}-{}", part(0, 4), part(4, 6), part(6, 8));
        match (part(9, 11), part(11, 13), self.setting("TZID")) {
            ("", ..) => day,
            (hour, minute, _) if value.ends_with('Z') => format!("{day} {hour}:{minute} UTC"),
            (hour, minute, Some(zone)) => format!("{day} {hour}:{minute} ({zone})"),
            (hour, minute, None) => format!("{day} {hour}:{minute}"),
        }
    }

    fn person(&self) -> String {
        let address = self
            .value
            .strip_prefix("mailto:")
            .or_else(|| self.value.strip_prefix("MAILTO:"));
        let address = address.unwrap_or(&self.value);
        self.setting("CN")
            .map_or(address.to_owned(), |name| format!("{name} <{address}>"))
    }
}

/// The events and the tasks of a calendar, or the people of an address book, each under its name.
fn cards(text: &str) -> String {
    let properties = properties(text);
    let mut read = String::new();
    let mut open: Option<(String, usize)> = None;
    for (at, property) in properties.iter().enumerate() {
        let kind = property.value.to_ascii_uppercase();
        let is_card = matches!(kind.as_str(), "VEVENT" | "VTODO" | "VJOURNAL" | "VCARD");
        match (property.name.as_str(), &open) {
            ("BEGIN", None) if is_card => open = Some((kind, at + 1)),
            ("END", Some((opened, start))) if *opened == kind => {
                read.push_str(&card(&properties[*start..at]));
                open = None;
            }
            _ => {}
        }
    }
    read.trim_end().to_owned()
}

fn card(properties: &[Property]) -> String {
    let (mut name, mut lines, mut people, mut inside) = (String::new(), Vec::new(), Vec::new(), 0);
    let mut end = None;
    for property in properties {
        let value = property.value.as_str();
        match property.name.as_str() {
            // An alarm inside an event has words of its own.
            "BEGIN" => inside += 1,
            "END" => inside -= 1,
            _ if inside > 0 || value.is_empty() => {}
            "SUMMARY" | "FN" => name = value.to_owned(),
            "N" if name.is_empty() => {
                let mut parts = value.split(';');
                let family = parts.next().unwrap_or_default();
                name = format!("{} {family}", parts.next().unwrap_or_default())
                    .trim()
                    .to_owned();
            }
            "DTSTART" => lines.push(format!("When: {}", property.date())),
            "DTEND" => end = Some(property.date()),
            "DUE" => lines.push(format!("Due: {}", property.date())),
            "LOCATION" => lines.push(format!("Where: {value}")),
            "ORGANIZER" => lines.push(format!("Organizer: {}", property.person())),
            "ATTENDEE" => people.push(property.person()),
            "RRULE" => lines.push(format!("Repeats: {value}")),
            "STATUS" => lines.push(format!("Status: {value}")),
            "ORG" => lines.push(format!("Organization: {}", value.trim_matches(';').replace(';', ", "))),
            "TITLE" => lines.push(format!("Title: {value}")),
            "ROLE" => lines.push(format!("Role: {value}")),
            "EMAIL" => lines.push(format!("Email: {value}")),
            "TEL" => lines.push(format!("Phone: {}", value.trim_start_matches("tel:"))),
            "ADR" => {
                let parts: Vec<&str> = value
                    .split(';')
                    .map(str::trim)
                    .filter(|part| !part.is_empty())
                    .collect();
                lines.push(format!("Address: {}", parts.join(", ")));
            }
            "BDAY" => lines.push(format!("Birthday: {}", property.date())),
            "URL" => lines.push(format!("Link: {value}")),
            "DESCRIPTION" | "NOTE" | "COMMENT" => lines.push(value.to_owned()),
            _ => {}
        }
    }
    if let (Some(end), Some(when)) = (end, lines.iter_mut().find(|line| line.starts_with("When: "))) {
        when.push_str(&format!(" to {end}"));
    }
    if !people.is_empty() {
        lines.push(format!("With: {}", people.join(", ")));
    }
    let name = if name.is_empty() { "Without a name" } else { &name };
    format!("# {}\n{}\n\n", name.replace('\n', " "), lines.join("\n"))
}

/// Each record of a JSON Lines file on a line of its own, so that a line number is the number of a record.
fn records(text: &str, left_out: &mut Vec<String>) -> String {
    fn flat(name: &str, value: &Value, parts: &mut Vec<String>) {
        let inside = |key: &str| {
            if name.is_empty() {
                key.to_owned()
            } else {
                format!("{name}.{key}")
            }
        };
        match value {
            Value::Null => {}
            Value::Object(fields) => fields.iter().for_each(|(key, value)| flat(&inside(key), value, parts)),
            Value::Array(values) if values.iter().any(|value| value.is_object() || value.is_array()) => {
                values
                    .iter()
                    .enumerate()
                    .for_each(|(at, value)| flat(&inside(&(at + 1).to_string()), value, parts));
            }
            Value::Array(values) => {
                let values: Vec<String> = values.iter().map(plain).collect();
                parts.push(format!("{name}: {}", values.join(", ")));
            }
            value if name.is_empty() => parts.push(plain(value)),
            value => parts.push(format!("{name}: {}", plain(value))),
        }
    }
    fn plain(value: &Value) -> String {
        match value {
            Value::String(text) => text.split_whitespace().collect::<Vec<_>>().join(" "),
            value => value.to_string(),
        }
    }
    let (mut read, mut unread) = (String::new(), 0);
    for line in text.lines() {
        match serde_json::from_str::<Value>(line) {
            Ok(record) => {
                let mut parts = Vec::new();
                flat("", &record, &mut parts);
                read.push_str(&parts.join(" · "));
            }
            Err(_) if line.trim().is_empty() => {}
            Err(_) => {
                unread += 1;
                read.push_str(line);
            }
        }
        read.push('\n');
    }
    if unread > 0 {
        left_out.push(format!(
            "{unread} lines are not valid JSON, and were kept as they are written."
        ));
    }
    read.trim_end().to_owned()
}

/// The labels of a draw.io diagram, page by page, and what its arrows join.
fn drawing(xml: &str) -> Result<String> {
    let mut read = String::new();
    let (mut page, mut packed) = (None, String::new());
    let mut reader = xml_reader(xml.as_bytes());
    let mut buffer = Vec::new();
    let mut shapes = Shapes::default();
    loop {
        let event = reader.read_event_into(&mut buffer);
        match event {
            Ok(Event::Start(tag) | Event::Empty(tag)) if tag.local_name().as_ref() == "diagram" => {
                page = attribute(&tag, "name");
            }
            Ok(Event::Start(tag) | Event::Empty(tag)) => shapes.add(tag.local_name().as_ref(), &tag),
            Ok(Event::Text(text)) => packed.push_str(text.xml10_content().trim()),
            Ok(Event::End(tag)) if tag.local_name().as_ref() == "diagram" => {
                // A page is often packed.
                if !packed.is_empty() {
                    each(unpacked(&packed)?.as_bytes(), |name, tag| shapes.add(name, tag))?;
                    packed.clear();
                }
                let name = page.take().unwrap_or_else(|| "Page".to_owned());
                read.push_str(&format!("# {name}\n{}\n", std::mem::take(&mut shapes).text()));
            }
            Ok(Event::Eof) => break,
            Err(error) => bail!("this does not look like a draw.io diagram: {error}"),
            _ => {}
        }
        buffer.clear();
    }
    // A diagram without pages.
    read.push_str(&shapes.text());
    Ok(read.trim_end().to_owned())
}

#[derive(Default)]
struct Shapes {
    /// The id, the label and the two ends of each shape or arrow, in their order.
    all: Vec<[String; 4]>,
}

impl Shapes {
    fn add(&mut self, name: &str, tag: &quick_xml::events::BytesStart) {
        let value = |key: &str| attribute(tag, key).unwrap_or_default();
        let one_line = |label: String| {
            html::markdown(&label, &[])
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        };
        match name {
            "mxCell" => {
                let ends = [value("source"), value("target")];
                // A cell inside an object has the id and the label of the object.
                match self.all.last_mut().filter(|_| attribute(tag, "id").is_none()) {
                    Some(object) => [object[2], object[3]] = ends,
                    None => {
                        let [source, target] = ends;
                        self.all.push([value("id"), one_line(value("value")), source, target]);
                    }
                }
            }
            "object" | "UserObject" => {
                self.all
                    .push([value("id"), one_line(value("label")), String::new(), String::new()]);
            }
            _ => {}
        }
    }

    fn text(self) -> String {
        let labels: std::collections::HashMap<&str, &str> = self
            .all
            .iter()
            .map(|[id, label, ..]| (id.as_str(), label.as_str()))
            .collect();
        let named = |id: &str| labels.get(id).copied().filter(|label| !label.is_empty());
        let mut text = String::new();
        for [_, label, source, target] in &self.all {
            match (named(source), named(target)) {
                (Some(source), Some(target)) if label.is_empty() => text.push_str(&format!("{source} → {target}\n")),
                (Some(source), Some(target)) => text.push_str(&format!("{source} → {target}: {label}\n")),
                _ if label.is_empty() => {}
                _ => text.push_str(&format!("{label}\n")),
            }
        }
        text
    }
}

/// A packed page: base64 of a raw deflate of a percent-encoded text.
fn unpacked(packed: &str) -> Result<String> {
    use base64::Engine;
    use std::io::Read;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(packed)
        .context("a page of the diagram is damaged")?;
    let mut text = String::new();
    let mut inflated = flate2::read::DeflateDecoder::new(&bytes[..]).take(MAX_INDEX_CHARS as u64);
    inflated
        .read_to_string(&mut text)
        .context("a page of the diagram is damaged")?;
    Ok(percent_encoding::percent_decode_str(&text)
        .decode_utf8_lossy()
        .into_owned())
}
