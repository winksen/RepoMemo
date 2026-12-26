//! What CAIRN is told of a sheet kept as a table (V0.14.18): worked out here from every row, so that none is sent to a model.

use crate::agent::*;
use repomemo_domain::{SheetTable, TableColumnKind};

/// The most columns one line describes.
const COLUMNS: usize = 30;

/// `Sheet Sales: 20000 rows after the header. Columns: Region (text); Amount (number, 20000 values, sum 1200.5, from -3 to 90)`.
pub(super) fn table_line(table: &SheetTable) -> String {
    let columns = table.columns.iter().enumerate().take(COLUMNS).map(|(at, column)| {
        let name = match column.name.is_empty() {
            true => format!("column {}", at + 1),
            false => shorten(&column.name, 60),
        };
        let kind = match column.kind {
            TableColumnKind::Text => "text",
            TableColumnKind::Date => "date",
            TableColumnKind::Boolean => "yes or no",
            TableColumnKind::Number => return format!("{name} ({})", numbers(table, at)),
        };
        format!("{name} ({kind})")
    });
    let columns = columns.collect::<Vec<_>>().join("; ");
    let more = table.columns.len().saturating_sub(COLUMNS);
    format!(
        "Sheet {}: {} {} after the header. Columns: {columns}{}",
        shorten(&table.name, 60),
        table.rows.len(),
        plural(table.rows.len(), "row", "rows"),
        if more > 0 {
            format!("; and {more} more")
        } else {
            String::new()
        }
    )
}

fn numbers(table: &SheetTable, at: usize) -> String {
    let values: Vec<f64> = table
        .rows
        .iter()
        .filter_map(|row| row.get(at)?.trim().parse().ok())
        .collect();
    let least = values.iter().copied().fold(f64::INFINITY, f64::min);
    let most = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    format!(
        "number, {} {}, sum {}, from {} to {}",
        values.len(),
        plural(values.len(), "value", "values"),
        rounded(values.iter().sum()),
        rounded(least),
        rounded(most)
    )
}

/// Without the last digits, which adding decimals gets wrong: `0.1 + 0.2` is `0.3`.
fn rounded(value: f64) -> f64 {
    let scaled = (value * 1e6).round() / 1e6;
    // A number too large or too small for that keeps its own digits.
    if scaled.is_finite() && (scaled != 0.0 || value == 0.0) {
        scaled
    } else {
        value
    }
}

#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../tests/made_files/mod.rs"]
pub(in crate::agent) mod made_files;
