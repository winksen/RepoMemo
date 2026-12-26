//! HTML as text with its headings, lists and tables marked as in Markdown (V0.14.46).

use quick_xml::escape::resolve_predefined_entity;

/// Parts of a page that are no text of it.
const NOT_TEXT: &[&str] = &[
    "script", "style", "head", "noscript", "template", "svg", "iframe", "select", "button", "nav",
];
const NEVER_CLOSED: &[&str] = &["br", "hr", "img", "input", "meta", "link", "wbr", "source", "col"];

/// `left_out` names more elements that are not kept.
pub(crate) fn markdown(html: &str, left_out: &[&'static str]) -> String {
    let mut page = Page {
        html,
        // The same bytes at the same places, to look for a tag whatever its case.
        lower: html.to_ascii_lowercase(),
        at: 0,
        text: String::new(),
        lists: 0,
        cells: 0,
        kept_as_written: 0,
        unclosed: Vec::new(),
        left_out: [NOT_TEXT, left_out].concat(),
    };
    page.read();
    let lines = page.text.lines().map(str::trim_end);
    let mut lines: Vec<&str> = lines.collect();
    lines.dedup_by(|line, before| line.is_empty() && before.is_empty());
    lines.join("\n").trim().to_owned()
}

/// The text between the first `<name …>` and its end.
pub(crate) fn element<'a>(html: &'a str, name: &str) -> Option<&'a str> {
    let lower = html.to_ascii_lowercase();
    let start = next_tag(&lower, name, 0)?;
    let inside = start + tag_end(&lower[start..]);
    let end = end_of(&lower, name, inside)?;
    html.get(inside..end)
}

struct Page<'a> {
    html: &'a str,
    lower: String,
    at: usize,
    text: String,
    lists: usize,
    cells: usize,
    kept_as_written: usize,
    /// Elements looked for once without an end, so that a page full of them is not searched again for each.
    unclosed: Vec<&'static str>,
    left_out: Vec<&'static str>,
}

impl Page<'_> {
    fn read(&mut self) {
        while self.at < self.html.len() {
            let rest = &self.html[self.at..];
            let Some(open) = rest.find('<') else {
                self.words(rest.to_owned());
                break;
            };
            self.words(rest[..open].to_owned());
            self.at += open;
            let tag = &self.lower[self.at..];
            if tag.starts_with("<!--") {
                self.at += tag.find("-->").map_or(tag.len(), |end| end + 3);
                continue;
            }
            let after = tag[1..].trim_start_matches('/');
            // A lone `<` is a letter.
            if !after.starts_with(|first: char| first.is_ascii_alphabetic() || matches!(first, '!' | '?')) {
                self.words("&lt;".to_owned());
                self.at += 1;
                continue;
            }
            let length = tag_end(tag);
            let closes = tag.starts_with("</");
            let name: String = after.chars().take_while(char::is_ascii_alphanumeric).collect();
            self.at += length;
            self.tag(&name, closes);
        }
    }

    fn tag(&mut self, name: &str, closes: bool) {
        if let Some(known) = self.left_out.iter().copied().find(|known| *known == name) {
            if !closes && !self.unclosed.contains(&known) {
                match end_of(&self.lower, name, self.at) {
                    Some(end) => self.at = end,
                    None => self.unclosed.push(known),
                }
            }
            return;
        }
        match name {
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" if self.cells == 0 => {
                self.new_line();
                if !closes {
                    let level = usize::from(name.as_bytes()[1] - b'0');
                    self.text.push_str(&"#".repeat(level));
                    self.text.push(' ');
                }
            }
            "ul" | "ol" => {
                self.lists = if closes {
                    self.lists.saturating_sub(1)
                } else {
                    self.lists + 1
                };
                self.new_line();
            }
            "li" => {
                self.new_line();
                if !closes {
                    self.text.push_str(&"  ".repeat(self.lists.saturating_sub(1).min(8)));
                    self.text.push_str("- ");
                }
            }
            "td" | "th" => {
                if closes {
                    self.text.truncate(self.text.trim_end_matches(' ').len());
                    self.text.push_str(" | ");
                }
                self.cells = usize::from(!closes);
            }
            "tr" => {
                self.cells = 0;
                let end = self.text.trim_end_matches([' ', '|']).len();
                // Only the bars after the last cell, not the line before.
                if closes {
                    self.text.truncate(end);
                }
                self.new_line();
            }
            "pre" => {
                self.kept_as_written = usize::from(!closes);
                self.new_line();
            }
            "br" if self.cells == 0 => self.text.push('\n'),
            "br" | "p" | "div" if self.cells > 0 => self.space(),
            "p" | "div" | "section" | "article" | "main" | "table" | "blockquote" | "dl" | "dt" | "dd" | "figure"
            | "figcaption" | "header" | "footer" | "aside" | "address" | "hr" | "form" | "fieldset" | "body" => {
                self.new_line()
            }
            _ => {}
        }
    }

    fn words(&mut self, piece: String) {
        let piece = resolve(&piece);
        if self.kept_as_written > 0 {
            self.text.push_str(&piece);
            return;
        }
        if piece.starts_with(|letter: char| letter.is_ascii_whitespace()) {
            self.space();
        }
        self.text
            .push_str(&piece.split_ascii_whitespace().collect::<Vec<_>>().join(" "));
        if piece.ends_with(|letter: char| letter.is_ascii_whitespace()) {
            self.space();
        }
    }

    fn space(&mut self) {
        if !self.text.is_empty() && !self.text.ends_with(['\n', ' ']) {
            self.text.push(' ');
        }
    }

    /// Ends the line, unless it holds only the mark of a list's item, which waits for its words.
    fn new_line(&mut self) {
        let line = self.text.rsplit('\n').next().unwrap_or_default().trim();
        if line == "-" {
            return;
        }
        if !self.text.is_empty() && !self.text.ends_with('\n') {
            self.text.push('\n');
        }
    }
}

/// How long a tag is; a `>` between quotes does not end it.
fn tag_end(tag: &str) -> usize {
    let mut quote = None;
    for (at, letter) in tag.char_indices() {
        match (quote, letter) {
            (None, '>') => return at + 1,
            (None, '"' | '\'') => quote = Some(letter),
            (Some(open), _) if open == letter => quote = None,
            _ => {}
        }
    }
    // A quote that never ends: the first `>` it is.
    tag.find('>').map_or(tag.len(), |at| at + 1)
}

fn next_tag(lower: &str, name: &str, from: usize) -> Option<usize> {
    let open = format!("<{name}");
    let found = lower.get(from..)?.match_indices(&open).find(|(at, _)| {
        let after = lower.as_bytes().get(from + at + open.len());
        after.is_none_or(|after| !after.is_ascii_alphanumeric() && *after != b'-')
    })?;
    Some(from + found.0)
}

/// Where the element that was opened before `from` closes, those of the same name inside it left aside.
fn end_of(lower: &str, name: &str, mut from: usize) -> Option<usize> {
    let close = format!("/{name}");
    let mut depth = 1;
    loop {
        let end = next_tag(lower, &close, from)?;
        let open = if NEVER_CLOSED.contains(&name) {
            None
        } else {
            next_tag(&lower[..end], name, from)
        };
        match open {
            Some(open) => {
                depth += 1;
                from = open + 1;
            }
            None if depth == 1 => return Some(end),
            None => {
                depth -= 1;
                from = end + 1;
            }
        }
    }
}

/// The text with its `&eacute;` and `&#233;` as letters.
fn resolve(text: &str) -> String {
    let mut resolved = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('&') {
        resolved.push_str(before);
        let name = after.split(';').next().unwrap_or_default();
        let known = (name.len() < after.len() && name.len() <= 32)
            .then(|| letter(name))
            .flatten();
        match known {
            Some(letter) => {
                resolved.push_str(&letter);
                rest = &after[name.len() + 1..];
            }
            None => {
                resolved.push('&');
                rest = after;
            }
        }
    }
    resolved.push_str(rest);
    resolved
}

fn letter(name: &str) -> Option<String> {
    let Some(code) = name.strip_prefix('#') else {
        return resolve_predefined_entity(name).map(str::to_owned);
    };
    let code = match code.strip_prefix(['x', 'X']) {
        Some(code) => u32::from_str_radix(code, 16).ok()?,
        None => code.parse().ok()?,
    };
    char::from_u32(code).map(String::from)
}
