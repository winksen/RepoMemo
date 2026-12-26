//! The text of a PDF's pages in the order a person reads it (V0.14.25).
//!
//! A PDF says where each letter stands and nothing about lines, columns or tables, and a program may draw them in any order. The
//! letters are joined into runs as they come, and the runs are put in order by where they stand on the page.

use pdf_extract::{output_doc_page, Document, MediaBox, OutputDev, OutputError, Transform};

/// Letters that follow each other on one line without a gap wider than between words.
#[derive(Debug, Clone)]
struct Run {
    left: f64,
    right: f64,
    /// Where the letters stand, from the top of the page.
    base: f64,
    size: f64,
    text: String,
}

/// A line of the page, and whether the page leaves a space above it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct PageLine {
    pub(crate) text: String,
    pub(crate) after_space: bool,
}

/// A column has at least this many lines, of this many letters in the middle one: cells of a table are shorter.
const COLUMN_LINES: usize = 4;
const COLUMN_LETTERS: usize = 18;

/// The lines of a page in reading order.
pub(crate) fn page_lines(document: &Document, page: u32) -> Result<Vec<PageLine>, OutputError> {
    let mut runs = Runs::default();
    output_doc_page(document, &mut runs, page)?;
    let mut lines = Vec::new();
    in_order(runs.found, &mut lines);
    Ok(lines)
}

/// Lines as text, with one blank line where the page leaves a space.
pub(crate) fn text_of(lines: &[PageLine]) -> String {
    let mut text = String::new();
    for line in lines {
        if !text.is_empty() {
            text.push_str(if line.after_space { "\n\n" } else { "\n" });
        }
        text.push_str(&line.text);
    }
    text
}

#[derive(Default)]
struct Runs {
    found: Vec<Run>,
    flip: Option<Transform>,
    word_starts: bool,
}

impl OutputDev for Runs {
    fn begin_page(&mut self, _page: u32, page: &MediaBox, _: Option<(f64, f64, f64, f64)>) -> Result<(), OutputError> {
        self.flip = Some(Transform::row_major(1., 0., 0., -1., 0., page.ury - page.lly));
        Ok(())
    }

    fn output_character(
        &mut self,
        place: &Transform,
        width: f64,
        _spacing: f64,
        font_size: f64,
        letter: &str,
    ) -> Result<(), OutputError> {
        let at = self.flip.map_or(*place, |flip| place.post_transform(&flip));
        let (left, base) = (at.m31, at.m32);
        // The side of a square as large as the letter's box, which holds for turned and stretched letters too.
        let size = (font_size * font_size * (place.m11 * place.m22 - place.m12 * place.m21).abs()).sqrt();
        let right = left + width * size;
        let word_starts = std::mem::take(&mut self.word_starts);
        if letter.is_empty() || !left.is_finite() || !base.is_finite() || !size.is_finite() {
            return Ok(());
        }
        if let Some(run) = self.found.last_mut() {
            let gap = left - run.right;
            let same_line = (base - run.base).abs() < size.max(run.size) * 0.5;
            if same_line && gap > -size && gap < size * 1.5 {
                if word_starts && gap > size * 0.1 && !run.text.ends_with(' ') {
                    run.text.push(' ');
                }
                run.text.push_str(letter);
                run.right = run.right.max(right);
                run.size = run.size.max(size);
                return Ok(());
            }
        }
        let text = letter.to_owned();
        self.found.push(Run {
            left,
            right,
            base,
            size,
            text,
        });
        Ok(())
    }

    fn begin_word(&mut self) -> Result<(), OutputError> {
        self.word_starts = true;
        Ok(())
    }

    fn end_word(&mut self) -> Result<(), OutputError> {
        Ok(())
    }

    fn end_line(&mut self) -> Result<(), OutputError> {
        Ok(())
    }

    fn end_page(&mut self) -> Result<(), OutputError> {
        self.found.retain(|run| !run.text.trim().is_empty());
        Ok(())
    }
}

/// Adds the lines of these runs: column by column between the lines that go across, or row by row where there are no columns.
fn in_order(mut runs: Vec<Run>, lines: &mut Vec<PageLine>) {
    runs.sort_by(|one, other| one.base.total_cmp(&other.base));
    let Some(gutter) = gutter(&runs) else {
        rows(runs, lines);
        return;
    };
    let (mut left, mut right) = (Vec::new(), Vec::new());
    for run in runs {
        if run.left >= gutter {
            right.push(run);
        } else if run.right < gutter {
            left.push(run);
        } else {
            in_order(std::mem::take(&mut left), lines);
            in_order(std::mem::take(&mut right), lines);
            rows(vec![run], lines);
        }
    }
    in_order(left, lines);
    in_order(right, lines);
}

/// Where the second of two columns starts, when most lines keep to one side of a gap between them.
fn gutter(runs: &[Run]) -> Option<f64> {
    if runs.len() < COLUMN_LINES * 2 {
        return None;
    }
    let mut starts: Vec<i64> = runs.iter().map(|run| run.left.floor() as i64).collect();
    starts.sort_unstable();
    starts.dedup();
    let columns = starts.into_iter().map(|start| start as f64).filter_map(|start| {
        let left: Vec<&Run> = runs.iter().filter(|run| run.right < start - run.size * 0.5).collect();
        let right: Vec<&Run> = runs.iter().filter(|run| run.left >= start).collect();
        let across = runs.len() - left.len() - right.len();
        // Beside each other, not one below the other.
        let side_by_side = left.first()?.base < right.last()?.base && right.first()?.base < left.last()?.base;
        let columns = is_column(&left) && is_column(&right) && side_by_side && across * 3 <= runs.len();
        columns.then_some((across, start))
    });
    columns
        .min_by(|one, other| one.0.cmp(&other.0).then(other.1.total_cmp(&one.1)))
        .map(|(_, start)| start)
}

fn is_column(runs: &[&Run]) -> bool {
    let mut letters: Vec<usize> = runs.iter().map(|run| run.text.chars().count()).collect();
    letters.sort_unstable();
    letters.len() >= COLUMN_LINES && letters[letters.len() / 2] >= COLUMN_LETTERS
}

/// Adds runs that stand in no columns, one line for those at the same height; the rows of a table have a bar between their cells.
fn rows(runs: Vec<Run>, lines: &mut Vec<PageLine>) {
    let mut rows: Vec<Vec<Run>> = Vec::new();
    for run in runs {
        match rows.last_mut() {
            Some(row) if (run.base - row[0].base).abs() < run.size.max(row[0].size) * 0.5 => row.push(run),
            _ => rows.push(vec![run]),
        }
    }
    let mut above: Option<f64> = None;
    let mut place = |row: &[Run]| {
        let size = row.iter().map(|run| run.size).fold(0.0, f64::max);
        let far = above.is_none_or(|above| row[0].base - above > size * 1.5);
        above = Some(row[0].base);
        far
    };
    let mut at = 0;
    while at < rows.len() {
        let height = table_height(&rows[at..]);
        if height > 0 {
            let after_space = place(&rows[at]);
            for (number, text) in table_rows(&rows[at..at + height]).into_iter().enumerate() {
                lines.push(PageLine {
                    text,
                    after_space: number == 0 && after_space,
                });
            }
            place(&rows[at + height - 1]);
            at += height;
            continue;
        }
        let row = &mut rows[at];
        let from_right = row.iter().any(|run| is_from_right(&run.text));
        row.sort_by(|one, other| {
            if from_right {
                other.left.total_cmp(&one.left)
            } else {
                one.left.total_cmp(&other.left)
            }
        });
        let text = row.iter().map(|run| run.text.trim()).collect::<Vec<_>>().join(" ");
        lines.push(PageLine {
            text,
            after_space: place(row),
        });
        at += 1;
    }
}

/// How many of the first rows make a table (V0.14.26): at least three with cells that stand under each other, a cell that goes on
/// below its row included. Nothing else on a page has two gaps in the same place three times.
fn table_height(rows: &[Vec<Run>]) -> usize {
    if rows[0].len() < 2 {
        return 0;
    }
    let mut columns = Vec::new();
    let (mut height, mut full) = (0, 0);
    for row in rows {
        let mut wider = columns.clone();
        for run in row {
            widen(&mut wider, run);
        }
        let cells = row.len();
        // A line of its own may only go on in a cell after the first; under the first, the table has ended.
        let goes_on = cells == 1 && full > 0 && columns.iter().skip(1).any(|column| within(*column, &row[0]));
        if !(goes_on || (cells > 1 && wider.len() >= 2 && (height == 0 || wider.len() >= columns.len().max(2)))) {
            break;
        }
        if cells > 1 && height > 0 && cells > wider.len() {
            break;
        }
        columns = wider;
        height += 1;
        full += usize::from(cells > 1);
    }
    if full >= 3 {
        height
    } else {
        0
    }
}

fn within(column: (f64, f64), run: &Run) -> bool {
    run.left >= column.0 - run.size && run.right <= column.1 + run.size * 8.0
}

/// Adds a cell to the columns, joining those it touches.
fn widen(columns: &mut Vec<(f64, f64)>, run: &Run) {
    let mut cell = (run.left, run.right);
    columns.retain(|column| {
        let apart = column.1 < cell.0 || column.0 > cell.1;
        if !apart {
            cell = (cell.0.min(column.0), cell.1.max(column.1));
        }
        apart
    });
    columns.push(cell);
    columns.sort_by(|one, other| one.0.total_cmp(&other.0));
}

fn table_rows(rows: &[Vec<Run>]) -> Vec<String> {
    let mut columns = Vec::new();
    rows.iter().flatten().for_each(|run| widen(&mut columns, run));
    let mut table: Vec<Vec<String>> = Vec::new();
    for row in rows {
        // A line in a cell after the first belongs to the row above it.
        let goes_on = row.len() == 1 && !table.is_empty();
        if !goes_on {
            table.push(vec![String::new(); columns.len()]);
        }
        let Some(cells) = table.last_mut() else { continue };
        for run in row {
            if let Some(at) = columns
                .iter()
                .position(|column| run.left >= column.0 && run.right <= column.1)
            {
                if !cells[at].is_empty() {
                    cells[at].push(' ');
                }
                cells[at].push_str(run.text.trim());
            }
        }
    }
    table
        .into_iter()
        .map(|cells| cells.join(" | ").trim_end().to_owned())
        .collect()
}

/// Whether most letters are Hebrew or Arabic, which run from right to left.
fn is_from_right(text: &str) -> bool {
    let from_right = text
        .chars()
        .filter(|letter| matches!(letter, '\u{590}'..='\u{8ff}' | '\u{fb1d}'..='\u{fefc}'))
        .count();
    from_right * 2 > text.chars().filter(|letter| letter.is_alphabetic()).count()
}
