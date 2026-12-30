//! What CAIRN is told of a sheet kept as a table (V0.14.18): worked out here from every row, so that none is sent to a model.

use crate::agent::run::arg_text;
use crate::agent::tools::atoms::{bounded, EvidenceKind, EvidenceLedger, ToolOutput, TOOL_OUTPUT_CHARS};
use crate::agent::*;
use crate::provenance::{quote_untrusted, untrusted_label};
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

/// The most groups one calculation names.
const GROUPS: usize = 30;

/// The value of the cell of a row under a column, empty when the row is shorter.
fn cell(row: &[String], at: usize) -> &str {
    row.get(at).map_or("", |value| value.trim())
}

/// A condition on a row. Both sides compare as numbers when both are numbers, and as text otherwise, which orders ISO days.
fn holds(value: &str, op: &str, wanted: &str) -> bool {
    use std::cmp::Ordering;
    if op == "contains" {
        return value.to_lowercase().contains(&wanted.to_lowercase());
    }
    let order = match (value.parse::<f64>(), wanted.parse::<f64>()) {
        (Ok(value), Ok(wanted)) => value.partial_cmp(&wanted).unwrap_or(Ordering::Equal),
        _ => value.to_lowercase().cmp(&wanted.to_lowercase()),
    };
    match op {
        "=" => order.is_eq(),
        "!=" => order.is_ne(),
        ">" => order.is_gt(),
        ">=" => order.is_ge(),
        "<" => order.is_lt(),
        "<=" => order.is_le(),
        _ => false,
    }
}

/// Counts, sums, averages or finds the least or most of a column over the rows that meet every condition (V0.14.163).
/// The request is checked first: a column or operator that is not there is an error the model reads, never a wrong number.
pub(super) fn calculate(table: &SheetTable, request: &serde_json::Value) -> std::result::Result<String, String> {
    let text = |value: &serde_json::Value, key: &str| match value.get(key) {
        Some(serde_json::Value::String(text)) => text.trim().to_owned(),
        Some(serde_json::Value::Null) | None => String::new(),
        Some(other) => other.to_string(),
    };
    let column = |name: &str| {
        table
            .columns
            .iter()
            .position(|column| column.name.eq_ignore_ascii_case(name))
            .ok_or_else(|| {
                let known = table.columns.iter().map(|column| column.name.as_str());
                format!(
                    "Sheet {} has no column “{name}”. Its columns are: {}.",
                    table.name,
                    known.collect::<Vec<_>>().join("; ")
                )
            })
    };
    let operation = text(request, "operation").to_lowercase();
    if !["count", "sum", "average", "min", "max"].contains(&operation.as_str()) {
        return Err("operation is count, sum, average, min or max.".to_owned());
    }
    let target = match operation.as_str() {
        "count" => None,
        _ => {
            let at = column(&text(request, "column"))?;
            if table.columns[at].kind != TableColumnKind::Number {
                return Err(format!("“{}” does not hold numbers only.", table.columns[at].name));
            }
            Some(at)
        }
    };
    let mut conditions = Vec::new();
    for condition in request
        .get("where")
        .and_then(serde_json::Value::as_array)
        .into_iter()
        .flatten()
    {
        let op = text(condition, "op");
        if !["=", "!=", ">", ">=", "<", "<=", "contains"].contains(&op.as_str()) {
            return Err(format!(
                "“{op}” is not an operator: use =, !=, >, >=, <, <= or contains."
            ));
        }
        conditions.push((column(&text(condition, "column"))?, op, text(condition, "value")));
    }
    let group = match text(request, "group_by") {
        name if name.is_empty() => None,
        name => Some(column(&name)?),
    };
    let mut groups: std::collections::BTreeMap<String, Vec<f64>> = Default::default();
    let (mut first, mut last, mut matched) = (0, 0, 0);
    for (at, row) in table.rows.iter().enumerate() {
        if !conditions
            .iter()
            .all(|(column, op, wanted)| holds(cell(row, *column), op, wanted))
        {
            continue;
        }
        let value = match target {
            // An empty cell has no number to add.
            Some(target) => match cell(row, target).parse::<f64>() {
                Ok(value) => value,
                Err(_) => continue,
            },
            None => 1.0,
        };
        if matched == 0 {
            first = at + 1;
        }
        (last, matched) = (at + 1, matched + 1);
        let key = group.map_or(String::new(), |group| cell(row, group).to_owned());
        groups.entry(key).or_default().push(value);
    }
    if matched == 0 {
        return Ok(format!("No row of sheet {} meets this.", table.name));
    }
    let result = |values: &[f64]| {
        rounded(match operation.as_str() {
            "count" => values.len() as f64,
            "sum" => values.iter().sum(),
            "average" => values.iter().sum::<f64>() / values.len() as f64,
            "min" => values.iter().copied().fold(f64::INFINITY, f64::min),
            _ => values.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        })
    };
    let answer = match group {
        None => format!("{operation} = {}", result(&groups[""])),
        Some(_) => {
            let lines = groups
                .iter()
                .take(GROUPS)
                .map(|(key, values)| format!("{key}: {}", result(values)));
            let more = groups.len().saturating_sub(GROUPS);
            let lines = lines.collect::<Vec<_>>().join("; ");
            match more {
                0 => format!("{operation} by group = {lines}"),
                _ => format!("{operation} by group = {lines}; and {more} more groups"),
            }
        }
    };
    Ok(format!(
        "{answer}\nSheet {}: {matched} of {} rows, from data row {first} to {last} (counted after the header, empty rows left out).",
        table.name,
        table.rows.len()
    ))
}

impl RepoMemoCore {
    /// A calculation over one file's table, cited by its sheet and rows.
    pub(in crate::agent) async fn tool_query_table(
        &self,
        ledger: &mut EvidenceLedger,
        arguments: &serde_json::Value,
    ) -> Result<ToolOutput> {
        let summary = match self.tool_file(ledger, &arg_text(arguments, "file")).await? {
            Ok(summary) => summary,
            Err(problem) => return Ok(ToolOutput::text(problem)),
        };
        let tables = self.storage.artifact_tables(&summary.id).await?;
        let sheet = arg_text(arguments, "sheet");
        let Some(table) = tables
            .iter()
            .find(|table| sheet.is_empty() || table.name.eq_ignore_ascii_case(&sheet))
        else {
            let names = tables.iter().map(|table| table.name.as_str()).collect::<Vec<_>>();
            return Ok(ToolOutput::text(match names.is_empty() {
                true => format!("{} is not kept as a table. Read it with read_file.", summary.path),
                false => format!("There is no sheet “{sheet}”. The sheets are: {}.", names.join("; ")),
            }));
        };
        let answer = match calculate(table, arguments) {
            Ok(answer) => answer,
            Err(problem) => return Ok(ToolOutput::text(problem)),
        };
        let lifecycle = self.storage.get_artifact_lifecycle(&summary.id).await;
        let state = lifecycle.map_or_else(|_| "active".to_owned(), |found| found.status);
        let handle = ledger.handle_for(
            EvidenceKind::File,
            &summary.id,
            None,
            &summary.title,
            &summary.path,
            Some(state.as_str()),
        );
        ledger.set_locator(&handle, answer.lines().last().map(str::to_owned));
        let label = untrusted_label(&summary.artifact_type, &summary.path);
        if let Some(label) = label {
            ledger.mark_untrusted(&handle, label);
        }
        let answer = match label {
            Some(label) => quote_untrusted(label, &answer),
            None => answer,
        };
        Ok(ToolOutput {
            for_model: format!("[{handle}] {}", bounded(&[answer], TOOL_OUTPUT_CHARS)),
            handles: vec![handle],
        })
    }
}

#[cfg(test)]
mod calculation {
    use super::*;

    #[test]
    fn a_sum_counts_the_rows_that_meet_the_conditions() {
        let column = |name: &str, kind| repomemo_domain::TableColumn {
            name: name.to_owned(),
            kind,
        };
        let row = |a: &str, b: &str| vec![a.to_owned(), b.to_owned()];
        let table = SheetTable {
            name: "Sales".to_owned(),
            columns: vec![
                column("Region", TableColumnKind::Text),
                column("Amount", TableColumnKind::Number),
            ],
            rows: vec![row("north", "10"), row("south", "5"), row("north", "2.5")],
        };
        let asked = serde_json::json!({
            "operation": "sum",
            "column": "amount",
            "where": [{ "column": "Region", "op": "=", "value": "North" }]
        });
        let answer = calculate(&table, &asked).unwrap();
        assert!(answer.starts_with("sum = 12.5\n"), "{answer}");
        assert!(answer.contains("2 of 3 rows, from data row 1 to 3"), "{answer}");
        assert!(calculate(&table, &serde_json::json!({ "operation": "sum", "column": "Region" })).is_err());
    }
}

#[cfg(test)]
#[allow(dead_code, reason = "RUST-7: shared by several tests, each of which uses a part")]
#[path = "../../../tests/made_files/mod.rs"]
pub(in crate::agent) mod made_files;
