//! Rich text (`.rtf`, V0.14.45).

use std::collections::HashMap;

use anyhow::{bail, Result};
use encoding_rs::{Encoding, WINDOWS_1252};

/// What a brace opens; its settings end with it.
#[derive(Clone, Copy, Default)]
struct Group {
    /// Not text: fonts, pictures, headers.
    skipped: bool,
    /// The styles of the document, read for their heading levels.
    styles: bool,
    footnote: bool,
    /// How many plain letters follow each `\u` for the programs that do not know it.
    fallback: usize,
}

struct Rtf {
    text: String,
    marked: bool,
    encoding: &'static Encoding,
    /// Letters written in the document's own encoding, until something else comes.
    raw: Vec<u8>,
    group: Group,
    outer: Vec<Group>,
    /// The heading level of each style that has one, the style being described, and the level of this paragraph.
    levels: HashMap<i32, usize>,
    style: i32,
    level: Option<usize>,
    paragraph_at: usize,
    in_table: bool,
    to_skip: usize,
}

/// The text of a document, one line a paragraph and a table row. `marked` writes the headings as in Markdown.
pub(crate) fn text(bytes: &[u8], marked: bool) -> Result<String> {
    if !bytes.trim_ascii_start().starts_with(b"{\\rtf") {
        bail!("This file is not rich text (RTF).");
    }
    let mut rtf = Rtf {
        text: String::new(),
        marked,
        encoding: WINDOWS_1252,
        raw: Vec::new(),
        group: Group {
            fallback: 1,
            ..Group::default()
        },
        outer: Vec::new(),
        levels: HashMap::new(),
        style: 0,
        level: None,
        paragraph_at: 0,
        in_table: false,
        to_skip: 0,
    };
    rtf.read(bytes);
    rtf.end_paragraph();
    let text = rtf.text.trim();
    if text.is_empty() {
        bail!("The document contains no readable text.");
    }
    Ok(text.to_owned())
}

impl Rtf {
    fn read(&mut self, bytes: &[u8]) {
        let mut at = 0;
        while let Some(&byte) = bytes.get(at) {
            at += 1;
            match byte {
                b'{' => {
                    self.flush();
                    self.outer.push(self.group);
                }
                b'}' => {
                    self.flush();
                    let closed = self.group;
                    self.group = self.outer.pop().unwrap_or(closed);
                    if closed.footnote && !self.group.footnote {
                        self.text.push(')');
                    }
                }
                b'\\' => at = self.control(bytes, at),
                b'\r' | b'\n' => {}
                _ => self.letter(byte),
            }
        }
        self.flush();
    }

    /// What follows a backslash; gives where to go on.
    fn control(&mut self, bytes: &[u8], at: usize) -> usize {
        let Some(&first) = bytes.get(at) else { return at };
        if first == b'\'' {
            let code = bytes
                .get(at + 1..at + 3)
                .and_then(|code| std::str::from_utf8(code).ok());
            if let Some(byte) = code.and_then(|code| u8::from_str_radix(code, 16).ok()) {
                self.letter(byte);
            }
            return at + 3;
        }
        if !first.is_ascii_alphabetic() {
            match first {
                b'~' => self.push(" "),
                b'_' => self.push("-"),
                b'*' => self.group.skipped = true,
                b'\\' | b'{' | b'}' => self.letter(first),
                _ => {}
            }
            return at + 1;
        }
        let until = |from: usize, holds: fn(&u8) -> bool| {
            let rest = bytes.get(from..).unwrap_or_default();
            from + rest.iter().take_while(|byte| holds(byte)).count()
        };
        let word_end = until(at, u8::is_ascii_alphabetic);
        let digits = word_end + usize::from(bytes.get(word_end) == Some(&b'-'));
        let digits_end = until(digits, u8::is_ascii_digit);
        let has_number = digits_end > digits;
        let end = if has_number { digits_end } else { word_end };
        let word = std::str::from_utf8(&bytes[at..word_end]).unwrap_or_default();
        let number = std::str::from_utf8(&bytes[word_end..end])
            .ok()
            .and_then(|text| text.parse().ok());
        let next = end + usize::from(bytes.get(end) == Some(&b' '));
        if word == "bin" {
            return next.saturating_add(usize::try_from(number.unwrap_or(0)).unwrap_or(0));
        }
        self.word(word, number);
        next
    }

    fn word(&mut self, word: &str, number: Option<i32>) {
        self.flush();
        match word {
            "ansicpg" => {
                let label = format!("windows-{}", number.unwrap_or(1252));
                let label = match number {
                    Some(932) => "shift_jis",
                    Some(936) => "gbk",
                    Some(949) => "euc-kr",
                    Some(950) => "big5",
                    Some(10000) => "macintosh",
                    Some(65001) => "utf-8",
                    _ => &label,
                };
                self.encoding = Encoding::for_label(label.as_bytes()).unwrap_or(WINDOWS_1252);
            }
            "uc" => self.group.fallback = usize::try_from(number.unwrap_or(1)).unwrap_or(1),
            "u" => {
                // A letter past the first 32,767 is written as a negative number, and a rare one as two.
                let unit = number.unwrap_or(0) as u16;
                if !self.group.skipped && !self.group.styles {
                    self.wide(unit);
                }
                self.to_skip = self.group.fallback;
            }
            "stylesheet" => self.group.styles = true,
            "fonttbl" | "colortbl" | "info" | "pict" | "object" | "header" | "headerl" | "headerr" | "headerf"
            | "footer" | "footerl" | "footerr" | "footerf" | "themedata" | "listtable" | "generator" => {
                self.group.skipped = true
            }
            "listtext" | "pntext" => {
                self.push("- ");
                self.group.skipped = true;
            }
            "footnote" => {
                self.push(" (");
                self.group.footnote = true;
            }
            "s" => {
                self.style = number.unwrap_or(0);
                if !self.group.styles {
                    self.level = self.levels.get(&self.style).copied();
                }
            }
            "outlinelevel" => {
                let level = number
                    .and_then(|level| usize::try_from(level).ok())
                    .filter(|level| *level < 6);
                let level = level.map(|level| level + 1);
                if self.group.styles {
                    self.levels.extend(level.map(|level| (self.style, level)));
                } else {
                    self.level = level;
                }
            }
            "pard" => {
                self.level = None;
                self.in_table = false;
            }
            "intbl" => self.in_table = true,
            "par" | "sect" | "page" if self.in_table || self.group.footnote => self.push(" "),
            "par" | "sect" | "page" => {
                if !self.group.skipped && !self.group.styles {
                    self.end_paragraph();
                }
            }
            "cell" => self.push(" | "),
            "row" => {
                let end = self.text.trim_end_matches([' ', '|']).len();
                self.text.truncate(end.max(self.paragraph_at));
                self.level = None;
                self.end_paragraph();
            }
            "line" => self.push(if self.in_table { " " } else { "\n" }),
            "tab" => self.push("\t"),
            "emdash" => self.push("\u{2014}"),
            "endash" => self.push("\u{2013}"),
            "bullet" => self.push("\u{2022}"),
            "lquote" => self.push("\u{2018}"),
            "rquote" => self.push("\u{2019}"),
            "ldblquote" => self.push("\u{201c}"),
            "rdblquote" => self.push("\u{201d}"),
            _ => {}
        }
    }

    fn letter(&mut self, byte: u8) {
        if self.to_skip > 0 {
            self.to_skip -= 1;
        } else if !self.group.skipped && !self.group.styles {
            self.raw.push(byte);
        }
    }

    fn push(&mut self, text: &str) {
        self.flush();
        if !self.group.skipped && !self.group.styles {
            self.text.push_str(text);
        }
    }

    /// One unit of UTF-16. The first half of a pair waits as a private letter for the second.
    fn wide(&mut self, unit: u16) {
        const HALF: u32 = 0x10_0000;
        let waiting = self.text.chars().last().map(u32::from).filter(|last| *last >= HALF);
        let units = match (waiting, unit) {
            (_, 0xd800..=0xdbff) => {
                self.text.extend(char::from_u32(HALF + u32::from(unit) - 0xd800));
                return;
            }
            (Some(half), 0xdc00..=0xdfff) => {
                self.text.pop();
                vec![(half - HALF) as u16 + 0xd800, unit]
            }
            _ => vec![unit],
        };
        self.text.push_str(&String::from_utf16_lossy(&units));
    }

    fn flush(&mut self) {
        if !self.raw.is_empty() {
            let raw = std::mem::take(&mut self.raw);
            self.text.push_str(&self.encoding.decode_without_bom_handling(&raw).0);
        }
    }

    fn end_paragraph(&mut self) {
        self.flush();
        if self.text[self.paragraph_at..].trim().is_empty() {
            self.text.truncate(self.paragraph_at);
            return;
        }
        if let Some(level) = self.level.filter(|_| self.marked) {
            self.text
                .insert_str(self.paragraph_at, &format!("{} ", "#".repeat(level)));
        }
        self.text.push('\n');
        self.paragraph_at = self.text.len();
    }
}
