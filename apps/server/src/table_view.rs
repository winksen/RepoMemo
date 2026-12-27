//! A sheet's rows a page at a time, sorted and filtered here so a large table is not sent whole (V0.14.147).

use std::cmp::Ordering;

use axum::extract::{Path, Query, State};
use axum::Json;
use serde::{Deserialize, Serialize};

use crate::{map_storage_error, require_workspace_read, ApiError, AppState, AuthenticatedSubject};

const PAGE: usize = 200;

#[derive(Debug, Default, Deserialize)]
pub(crate) struct TableRowsQuery {
    #[serde(default)]
    sheet: usize,
    #[serde(default)]
    offset: usize,
    sort: Option<usize>,
    #[serde(default)]
    descending: bool,
    #[serde(default)]
    filter: String,
}

#[derive(Debug, Serialize)]
pub(crate) struct TableRowsView {
    /// The names of the sheets; none when the file holds no table that was read.
    sheets: Vec<String>,
    columns: Vec<String>,
    rows: Vec<Vec<String>>,
    /// The rows that match the filter.
    total: usize,
}

pub(crate) async fn artifact_table_rows(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(artifact_id): Path<String>,
    Query(query): Query<TableRowsQuery>,
) -> Result<Json<TableRowsView>, ApiError> {
    let summary = state
        .storage
        .get_artifact_summary(&artifact_id)
        .await
        .map_err(|_| ApiError::bad_request("Artifact was not found."))?;
    require_workspace_read(&state, &subject, &summary.workspace_id).await?;
    let mut tables = state
        .storage
        .artifact_tables(&artifact_id)
        .await
        .map_err(map_storage_error)?;
    let sheets = tables.iter().map(|table| table.name.clone()).collect();
    let table = (query.sheet < tables.len()).then(|| tables.swap_remove(query.sheet));
    let (columns, rows) = match table {
        Some(table) => (
            table.columns.into_iter().map(|column| column.name).collect(),
            table.rows,
        ),
        None => (Vec::new(), Vec::new()),
    };
    let (rows, total) = page_of(rows, &query);
    Ok(Json(TableRowsView {
        sheets,
        columns,
        rows,
        total,
    }))
}

fn page_of(mut rows: Vec<Vec<String>>, query: &TableRowsQuery) -> (Vec<Vec<String>>, usize) {
    let wanted = query.filter.trim().to_lowercase();
    if !wanted.is_empty() {
        rows.retain(|row| row.iter().any(|cell| cell.to_lowercase().contains(&wanted)));
    }
    if let Some(column) = query.sort {
        rows.sort_by(|a, b| {
            let cell = |row: &[String]| row.get(column).map(|cell| cell.trim().to_owned()).unwrap_or_default();
            let (a, b) = (cell(a), cell(b));
            // Empty cells stay at the end in both directions.
            match (a.is_empty(), b.is_empty()) {
                (true, true) => Ordering::Equal,
                (true, false) => Ordering::Greater,
                (false, true) => Ordering::Less,
                (false, false) => {
                    let order = match (a.parse::<f64>(), b.parse::<f64>()) {
                        (Ok(a), Ok(b)) => a.total_cmp(&b),
                        _ => a.to_lowercase().cmp(&b.to_lowercase()),
                    };
                    if query.descending {
                        order.reverse()
                    } else {
                        order
                    }
                }
            }
        });
    }
    let total = rows.len();
    (rows.into_iter().skip(query.offset).take(PAGE).collect(), total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_are_filtered_and_sorted_as_numbers_with_empty_last() {
        let rows = ["9", "", "10", "x"].map(|value| vec![value.to_owned()]).to_vec();
        let query = TableRowsQuery {
            sort: Some(0),
            descending: true,
            ..Default::default()
        };
        let (sorted, total) = page_of(rows, &query);
        assert_eq!(total, 4);
        assert_eq!(sorted.concat(), ["x", "10", "9", ""]);
    }
}
