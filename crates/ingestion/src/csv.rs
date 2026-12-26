//! Tables kept as text: `.csv` and `.tsv` (V0.14.42).

/// The rows of a table in text, whatever separates its cells: a comma, a semicolon, a tab or a bar.
pub(crate) fn rows(text: &str) -> Vec<Vec<String>> {
    // Excel can name the separator on a first line of its own.
    if let Some((first, rest)) = text.split_once('\n') {
        let named = first.trim_end_matches('\r').strip_prefix("sep=");
        if let Some(separator) = named.and_then(|name| name.chars().next()) {
            return split(rest, separator, usize::MAX);
        }
    }
    split(text, separator_of(text), usize::MAX)
}

/// The separator that cuts the first rows into the same number of cells most often, and into the most cells.
fn separator_of(text: &str) -> char {
    let score = |separator: &char| {
        let sample = split(text, *separator, 20);
        let width = sample.first().map_or(0, Vec::len);
        let alike = sample.iter().filter(|row| row.len() == width).count();
        if width > 1 {
            (alike, width)
        } else {
            (0, 0)
        }
    };
    // The last of equals is kept, so the comma comes last.
    ['|', '\t', ';', ','].into_iter().max_by_key(score).unwrap_or(',')
}

/// A cell between quotes may hold separators, line breaks and doubled quotes.
fn split(text: &str, separator: char, most: usize) -> Vec<Vec<String>> {
    let (mut rows, mut row, mut cell) = (Vec::new(), Vec::new(), String::new());
    let mut quoted = false;
    let mut letters = text.chars().peekable();
    while let Some(letter) = letters.next() {
        match letter {
            '\r' => {}
            '"' if quoted && letters.next_if_eq(&'"').is_some() => cell.push('"'),
            '"' if quoted => quoted = false,
            '"' if cell.is_empty() => quoted = true,
            _ if quoted => cell.push(letter),
            '\n' => {
                row.push(std::mem::take(&mut cell));
                rows.push(std::mem::take(&mut row));
                if rows.len() == most {
                    return rows;
                }
            }
            _ if letter == separator => row.push(std::mem::take(&mut cell)),
            _ => cell.push(letter),
        }
    }
    if !cell.is_empty() || !row.is_empty() {
        row.push(cell);
        rows.push(row);
    }
    rows
}
