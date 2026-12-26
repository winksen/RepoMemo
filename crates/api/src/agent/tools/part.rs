//! A named place of a file (V0.14.12): lines, pages, slides, the rows of a sheet, or the text around a passage.

use crate::agent::shorten;
use repomemo_domain::Chunk;

/// What a model is told when it names a place in another way.
pub(in crate::agent) const PART_FORMS: &str =
    "\"lines 120-180\", \"page 4\", \"slides 2-3\", \"sheet Budget\", \"sheet Budget rows 10-40\" \"around E5\" or \"outline\"";

#[derive(Debug, PartialEq)]
pub(in crate::agent) enum Part {
    Lines(i64, i64),
    /// `Page` or `Slide`, and the first and the last number.
    Numbered(&'static str, i64, i64),
    /// A sheet by its name (the only or the first one without it), and rows of it counted from its header, which is 1.
    Sheet(Option<String>, Option<(i64, i64)>),
    /// A passage by its handle, with the one before and the one after.
    Around(String),
}

/// `4`, `4-6` or `4 to 6`.
fn range(text: &str) -> Option<(i64, i64)> {
    let numbers: Vec<i64> = text
        .split(|character: char| !character.is_ascii_digit())
        .filter(|digits| !digits.is_empty())
        .map(|digits| digits.parse().ok())
        .collect::<Option<_>>()?;
    match numbers[..] {
        [one] => Some((one, one)),
        [first, last] if first <= last => Some((first, last)),
        _ => None,
    }
}

pub(in crate::agent) fn parse_part(text: &str) -> Option<Part> {
    let text = text.trim();
    let lower = text.to_ascii_lowercase();
    let (word, rest) = lower.split_once(' ').unwrap_or(("lines", &lower));
    match word {
        "line" | "lines" => range(rest).map(|(first, last)| Part::Lines(first, last)),
        "page" | "pages" => range(rest).map(|(first, last)| Part::Numbered("Page", first, last)),
        "slide" | "slides" => range(rest).map(|(first, last)| Part::Numbered("Slide", first, last)),
        "row" | "rows" => range(rest).map(|rows| Part::Sheet(None, Some(rows))),
        "around" => Some(Part::Around(rest.trim().to_owned())),
        "sheet" => {
            // The name is taken as it was written; only its rows are read apart.
            let name = text["sheet ".len()..].trim();
            let rows = name.to_ascii_lowercase().rfind(" row").and_then(|at| {
                let rows = range(name[at..].trim_start_matches(|character: char| !character.is_ascii_digit()))?;
                Some((at, rows))
            });
            let (name, rows) = rows.map_or((name, None), |(at, rows)| (&name[..at], Some(rows)));
            let name = name.trim().trim_end_matches(',').trim_matches('"');
            (!name.is_empty()).then(|| Part::Sheet(Some(name.to_owned()), rows))
        }
        _ => None,
    }
}

/// The number of a page or a slide passage: `Page 4`, `Slide 2: Risks`. Only passages that were cut by their place have a
/// locator, so a heading that happens to be called "Page 4" is not one.
fn numbered(chunk: &Chunk, word: &str) -> Option<i64> {
    chunk.metadata.get("locator")?;
    let rest = chunk.heading_path.as_deref()?.strip_prefix(word)?.trim_start();
    rest.split(|character: char| !character.is_ascii_digit())
        .next()?
        .parse()
        .ok()
}

/// The lines of a passage with their numbers in the file, and how many of the first `top` are repeated from above: a sheet's
/// passages after the first carry its name and header. Nothing when a line was cut in two, since the numbers cannot be told then.
pub(in crate::agent) fn numbered_lines(chunk: &Chunk, top: usize) -> Option<(usize, Vec<(i64, &str)>)> {
    let (start, end) = (chunk.start_line?, chunk.end_line?);
    let lines: Vec<&str> = chunk.text.split('\n').collect();
    let count = (end - start + 1) as usize;
    let repeated = if lines.len() == count + top { top } else { 0 };
    (lines.len() == count + repeated).then(|| {
        let from = start - repeated as i64;
        (repeated, (from..).zip(lines).collect())
    })
}

/// The passages that touch these lines, each with only those lines. A passage whose lines cannot be told apart (one of them was
/// cut in two) is given whole. The two top lines of a sheet's passage are kept.
fn with_lines(chunks: Vec<Chunk>, first: i64, last: i64, top: usize) -> Vec<Chunk> {
    let mut out = Vec::new();
    for mut chunk in chunks {
        let (Some(start), Some(end)) = (chunk.start_line, chunk.end_line) else {
            continue;
        };
        if end < first || start > last {
            continue;
        }
        if let Some((_, lines)) = numbered_lines(&chunk, top) {
            let kept: Vec<&str> = lines
                .iter()
                .enumerate()
                .filter(|(at, (line, _))| *at < top || (first..=last).contains(line))
                .map(|(_, (_, text))| *text)
                .collect();
            if kept.len() <= top && last > start + top as i64 {
                continue;
            }
            chunk.text = kept.join("\n");
        }
        out.push(chunk);
    }
    out
}

/// The sections of a file from a passage on (V0.14.13): each heading, page, slide, sheet or symbol with its lines and the chunk it
/// starts at, up to `room` characters; then where the rest starts.
pub(in crate::agent) fn outline(chunks: &[Chunk], from_chunk: usize, mut room: usize) -> (Vec<String>, Option<usize>) {
    let mut lines = Vec::new();
    let mut at = from_chunk;
    while at < chunks.len() {
        let first = &chunks[at];
        let same = |chunk: &&Chunk| chunk.heading_path == first.heading_path;
        let count = chunks[at..].iter().take_while(same).count();
        let heading = first.heading_path.as_deref().unwrap_or_default();
        // A page number says nothing about the page, so its first words do.
        let name = if heading.is_empty() || numbered(first, "Page").is_some() {
            format!("{heading} “{}”", shorten(&first.text, 60))
        } else {
            shorten(heading, 160)
        };
        let last = &chunks[at + count - 1];
        let place = match (first.start_line, last.end_line) {
            (Some(start), Some(end)) => format!("lines {start}-{end}, "),
            _ => String::new(),
        };
        let line = format!("- {} ({place}from_chunk={at})", name.trim_start());
        let size = line.chars().count() + 1;
        if size > room {
            return (lines, Some(at));
        }
        room -= size;
        lines.push(line);
        at += count;
    }
    (lines, None)
}

/// The passages of the named place, cut to it, or what the file has instead. `around` is the passage a handle stands for.
pub(in crate::agent) fn choose_part(
    part: &Part,
    chunks: Vec<Chunk>,
    around: Option<&str>,
) -> Result<Vec<Chunk>, String> {
    match part {
        Part::Lines(first, last) => {
            let end = chunks.iter().filter_map(|chunk| chunk.end_line).max();
            let found = with_lines(chunks, *first, *last, 0);
            match end {
                _ if !found.is_empty() => Ok(found),
                Some(end) => Err(format!("has no text at those lines; it has lines 1 to {end}")),
                None => Err("does not say where its lines are; read it by from_chunk".to_owned()),
            }
        }
        Part::Numbered(word, first, last) => {
            let end = chunks.iter().filter_map(|chunk| numbered(chunk, word)).max();
            let mut found = chunks;
            found.retain(|chunk| numbered(chunk, word).is_some_and(|number| (*first..=*last).contains(&number)));
            let word = word.to_lowercase();
            match end {
                _ if !found.is_empty() => Ok(found),
                Some(end) => Err(format!("has no text there; its last {word} with text is {end}")),
                None => Err(format!("has no {word}s; name its lines instead")),
            }
        }
        Part::Sheet(name, rows) => {
            let mut sheets: Vec<String> = Vec::new();
            for chunk in chunks.iter().filter(|chunk| chunk.text.starts_with("Sheet: ")) {
                if let Some(sheet) = chunk.heading_path.as_ref().filter(|sheet| !sheets.contains(sheet)) {
                    sheets.push(sheet.clone());
                }
            }
            let wanted = |sheet: &&String| {
                let plain = sheet.strip_suffix(repomemo_ingestion::HIDDEN_SHEET).unwrap_or(sheet);
                name.as_ref().is_none_or(|name| {
                    [plain, sheet]
                        .iter()
                        .any(|sheet| sheet.to_lowercase() == name.to_lowercase())
                })
            };
            let Some(sheet) = sheets.iter().find(wanted) else {
                return Err(match sheets.is_empty() {
                    true => "has no sheets; name its lines instead".to_owned(),
                    false => format!("has no such sheet; it has {}", sheets.join(", ")),
                });
            };
            let mut found = chunks;
            found.retain(|chunk| chunk.heading_path.as_ref() == Some(sheet));
            let Some((first, last)) = rows else {
                return Ok(found);
            };
            // The sheet's name is on its first line, and its header, row 1, on the next.
            let title = found.iter().filter_map(|chunk| chunk.start_line).min().unwrap_or(0);
            let end = found.iter().filter_map(|chunk| chunk.end_line).max().unwrap_or(0) - title;
            let found = with_lines(found, title + first, title + last, 2);
            if found.is_empty() {
                return Err(format!("has no such rows in {sheet}; its last row is {end}"));
            }
            Ok(found)
        }
        Part::Around(handle) => {
            let Some(at) = around.and_then(|id| chunks.iter().position(|chunk| chunk.id == id)) else {
                return Err(format!(
                    "has no passage {} in this request; name its lines instead",
                    handle.to_uppercase()
                ));
            };
            Ok(chunks
                .into_iter()
                .skip(at.saturating_sub(1))
                .take(if at == 0 { 2 } else { 3 })
                .collect())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn passage(at: i64, heading: &str, lines: (i64, i64), text: &str) -> Chunk {
        Chunk {
            id: format!("c{at}"),
            artifact_id: String::new(),
            workspace_id: String::new(),
            chunk_index: at,
            text: text.to_owned(),
            token_count: None,
            start_line: Some(lines.0),
            end_line: Some(lines.1),
            heading_path: Some(heading.to_owned()),
            content_hash: String::new(),
            embedding_status: String::new(),
            metadata: json!({ "locator": heading.to_lowercase() }),
        }
    }

    fn texts(part: &str, chunks: &[Chunk]) -> Result<Vec<String>, String> {
        let found = choose_part(&parse_part(part).unwrap(), chunks.to_vec(), Some("c1"))?;
        Ok(found.into_iter().map(|chunk| chunk.text).collect())
    }

    #[test]
    fn a_place_is_read_in_the_ways_it_is_written() {
        assert_eq!(parse_part("lines 120-180"), Some(Part::Lines(120, 180)));
        assert_eq!(parse_part("Lines 120 to 180"), Some(Part::Lines(120, 180)));
        assert_eq!(parse_part("45"), Some(Part::Lines(45, 45)));
        assert_eq!(parse_part("Page 4"), Some(Part::Numbered("Page", 4, 4)));
        assert_eq!(parse_part("rows 2-3"), Some(Part::Sheet(None, Some((2, 3)))));
        let sheet = Part::Sheet(Some("Été 2026".to_owned()), Some((10, 40)));
        assert_eq!(parse_part("sheet Été 2026, rows 10–40"), Some(sheet));
        assert_eq!(
            parse_part("sheet Row 4"),
            Some(Part::Sheet(Some("Row 4".to_owned()), None))
        );
        assert_eq!(parse_part("around [E5]"), Some(Part::Around("[e5]".to_owned())));
        for wrong in ["", "the end", "page four", "lines 9-2", "sheet "] {
            assert_eq!(parse_part(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn lines_and_pages_give_that_text_and_nothing_else() {
        let pages = [
            passage(0, "Page 1", (1, 3), "one\ntwo\nthree"),
            passage(1, "Page 2", (5, 6), "five\nsix"),
            passage(2, "Page 2", (7, 7), "seven"),
        ];
        assert_eq!(texts("lines 3-5", &pages).unwrap(), ["three", "five"]);
        assert_eq!(texts("page 2", &pages).unwrap(), ["five\nsix", "seven"]);
        assert_eq!(texts("around E1", &pages).unwrap().len(), 3);
        assert!(texts("line 4", &pages).unwrap_err().contains("lines 1 to 7"));
        assert!(texts("page 9", &pages).unwrap_err().contains("page with text is 2"));
        assert!(texts("slide 1", &pages).unwrap_err().contains("no slides"));
        assert!(texts("rows 1-2", &pages).unwrap_err().contains("no sheets"));
        // A passage that holds a line cut in two is given whole.
        let cut = [passage(0, "", (1, 1), "long\nline")];
        assert_eq!(texts("line 1", &cut).unwrap(), ["long\nline"]);
    }

    #[test]
    fn an_outline_names_each_section_once_and_goes_on_where_it_stopped() {
        let file = [
            passage(0, "Guide", (1, 3), "# Guide"),
            passage(1, "Guide > Install", (4, 30), "a"),
            passage(2, "Guide > Install", (31, 40), "b"),
            passage(3, "Page 7", (41, 60), "Termination of\nthe contract"),
        ];
        let (all, rest) = outline(&file, 0, 1_000);
        assert_eq!(
            (all.join("\n"), rest),
            (
                "- Guide (lines 1-3, from_chunk=0)\n- Guide > Install (lines 4-40, from_chunk=1)\n- Page 7 “Termination of the contract” (lines 41-60, from_chunk=3)".to_owned(),
                None
            )
        );
        let (some, rest) = outline(&file, 0, 90);
        assert_eq!((some.len(), rest), (2, Some(3)));
        assert_eq!(outline(&file, 3, 90).0.len(), 1);
    }

    #[test]
    fn rows_come_under_the_name_and_header_of_their_sheet() {
        let top = "Sheet: Costs\nItem | Price";
        let sheet = [
            passage(
                0,
                "Notes (hidden sheet)",
                (1, 3),
                "Sheet: Notes (hidden sheet)\nNote\nhello",
            ),
            passage(1, "Costs", (5, 8), &format!("{top}\na | 1\nb | 2")),
            passage(2, "Costs", (9, 10), &format!("{top}\nc | 3\nd | 4")),
        ];
        let under = |rows: &str| format!("{top}\n{rows}");
        assert_eq!(
            texts("sheet costs rows 3-4", &sheet).unwrap(),
            [under("b | 2"), under("c | 3")]
        );
        assert_eq!(texts("sheet Costs rows 5", &sheet).unwrap(), [under("d | 4")]);
        assert_eq!(texts("sheet Costs", &sheet).unwrap().len(), 2);
        assert_eq!(
            texts("rows 2", &sheet).unwrap(),
            ["Sheet: Notes (hidden sheet)\nNote\nhello"]
        );
        assert!(texts("sheet Costs rows 50", &sheet)
            .unwrap_err()
            .contains("last row is 5"));
        assert!(texts("sheet Sales", &sheet)
            .unwrap_err()
            .contains("Notes (hidden sheet), Costs"));
        assert_eq!(texts("sheet notes", &sheet).unwrap().len(), 1);
    }
}
