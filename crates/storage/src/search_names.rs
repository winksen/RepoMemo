//! Searching by name (V0.11.286): the files whose title, path or a symbol holds what was typed, and the closest name
//! when nothing does.

use std::collections::HashSet;

use super::*;

/// How alike a name must be to what was typed to be offered instead of it, from 0 to 1.
const CLOSE_ENOUGH: f64 = 0.4;
/// The most names compared when looking for the closest one.
const CANDIDATES: i64 = 200;

/// The shortest text the index can look for.
const SHORTEST: usize = 3;

/// A text as one quoted string of the search language.
fn quoted(text: &str) -> String {
    format!("\"{}\"", text.replace('"', "\"\""))
}

/// The runs of three letters of a word, with its start and end marked, as PostgreSQL's `pg_trgm` counts them.
fn trigrams(text: &str) -> HashSet<[char; 3]> {
    let padded: Vec<char> = format!("  {} ", text.to_lowercase()).chars().collect();
    padded.windows(3).map(|run| [run[0], run[1], run[2]]).collect()
}

/// The share of their runs of three letters that two texts have in common.
fn similarity(left: &str, right: &str) -> f64 {
    let (left, right) = (trigrams(left), trigrams(right));
    let shared = left.intersection(&right).count();
    let all = left.len() + right.len() - shared;
    if all == 0 {
        return 0.0;
    }
    shared as f64 / all as f64
}

/// `docs/RetryPolicy.md` is also known as `RetryPolicy`.
fn short_name(name: &str) -> &str {
    let last = name.rsplit(['/', '\\']).next().unwrap_or(name);
    last.rsplit_once('.')
        .map_or(last, |(stem, _)| if stem.is_empty() { last } else { stem })
}

impl StorageEngine {
    /// One passage of each file whose title, path or a symbol is, starts with or holds the query, in that order. For a
    /// symbol, the passage that defines it.
    pub async fn search_chunks_by_name(&self, request: &SearchRequest) -> Result<Vec<SearchResult>> {
        let name = request.query.trim();
        if name.chars().count() < SHORTEST {
            return Ok(Vec::new());
        }
        let folders = match request.folder_id.as_deref().filter(|id| !id.is_empty()) {
            Some(folder_id) => self.folder_subtree(folder_id).await?.0,
            None => Vec::new(),
        };
        // One MIN, so the other columns come from the row that gave it: exact before prefix before the rest, and the
        // shorter name first.
        let mut query = QueryBuilder::<Sqlite>::new(
            "SELECT artifacts.id AS artifact_id, chunks.id AS chunk_id, artifacts.title, artifacts.path, \
             artifacts.type AS artifact_type, artifacts.language, substr(chunks.text, 1, 360) AS snippet, \
             chunks.start_line, chunks.end_line, sources.name AS source_name, \
             MIN((CASE WHEN lower(search_names.name) = lower(",
        );
        query.push_bind(name);
        query.push(") THEN 0 WHEN instr(lower(search_names.name), lower(");
        query.push_bind(name);
        query.push(
            ")) = 1 THEN 1 ELSE 2 END) * 100000 + length(search_names.name)) AS name_rank \
             FROM search_names_fts \
             JOIN search_names ON search_names.id = search_names_fts.rowid \
             JOIN artifacts ON artifacts.id = search_names.artifact_id \
             JOIN sources ON sources.id = artifacts.source_id \
             LEFT JOIN symbols ON symbols.id = search_names.symbol_id \
             JOIN chunks ON chunks.id = COALESCE( \
             (SELECT defining.id FROM chunks AS defining WHERE defining.artifact_id = artifacts.id \
             AND defining.start_line <= symbols.start_line AND defining.end_line >= symbols.start_line \
             ORDER BY defining.chunk_index LIMIT 1), \
             (SELECT first.id FROM chunks AS first WHERE first.artifact_id = artifacts.id ORDER BY first.chunk_index LIMIT 1)) \
             WHERE search_names_fts MATCH ",
        );
        query.push_bind(quoted(name));
        query.push(" AND search_names.workspace_id = ");
        query.push_bind(&request.workspace_id);
        push_search_filters(&mut query, request, &folders);
        query.push(" GROUP BY artifacts.id ORDER BY name_rank, artifacts.path LIMIT ");
        query.push_bind(request.limit.unwrap_or(20).clamp(1, 100));
        let rows = query.build().fetch_all(self.reader()).await?;
        Ok(rows
            .into_iter()
            .map(|row| {
                let mut found = SearchResult::from(SearchResultRow {
                    artifact_id: row.get("artifact_id"),
                    chunk_id: row.get("chunk_id"),
                    title: row.get("title"),
                    path: row.get("path"),
                    artifact_type: row.get("artifact_type"),
                    language: row.get("language"),
                    snippet: row.get("snippet"),
                    start_line: row.get("start_line"),
                    end_line: row.get("end_line"),
                    score: 0.0,
                    source_name: row.get("source_name"),
                });
                found.match_kind = "name".to_owned();
                found
            })
            .collect())
    }

    /// The name in the workspace closest to what was typed, when one is close enough: what to offer when a search finds
    /// nothing. Only names of files a search would show are offered.
    pub async fn closest_name(&self, workspace_id: &str, typed: &str) -> Result<Option<String>> {
        let typed = typed.trim();
        let letters: Vec<char> = typed.to_lowercase().chars().take(40).collect();
        if letters.len() < SHORTEST {
            return Ok(None);
        }
        // Any of its runs of three letters makes a name a candidate.
        let runs = letters
            .windows(SHORTEST)
            .map(|run| quoted(&run.iter().collect::<String>()))
            .collect::<Vec<_>>()
            .join(" OR ");
        let request = SearchRequest {
            workspace_id: workspace_id.to_owned(),
            ..SearchRequest::default()
        };
        let mut query = QueryBuilder::<Sqlite>::new(
            "SELECT search_names.name FROM search_names_fts \
             JOIN search_names ON search_names.id = search_names_fts.rowid \
             JOIN artifacts ON artifacts.id = search_names.artifact_id \
             WHERE search_names_fts MATCH ",
        );
        query.push_bind(runs);
        query.push(" AND search_names.workspace_id = ");
        query.push_bind(workspace_id);
        push_search_filters(&mut query, &request, &[]);
        query.push(" ORDER BY bm25(search_names_fts) LIMIT ");
        query.push_bind(CANDIDATES);
        let rows = query.build().fetch_all(self.reader()).await?;
        let best = rows
            .iter()
            .flat_map(|row| {
                let name: String = row.get("name");
                let short = short_name(&name).to_owned();
                [name, short]
            })
            .filter(|name| !name.eq_ignore_ascii_case(typed))
            .map(|name| (similarity(typed, &name), name))
            .filter(|(score, _)| *score >= CLOSE_ENOUGH)
            .max_by(|left, right| {
                left.0
                    .total_cmp(&right.0)
                    .then_with(|| right.1.len().cmp(&left.1.len()))
            });
        Ok(best.map(|(_, name)| name))
    }
}

#[cfg(test)]
mod tests {
    use super::{short_name, similarity, CLOSE_ENOUGH};

    #[test]
    fn a_misspelt_name_is_close_and_another_word_is_not() {
        assert!(similarity("retrypolcy", "RetryPolicy") >= CLOSE_ENOUGH);
        assert!(similarity("invoice", "RetryPolicy") < CLOSE_ENOUGH);
        assert_eq!(short_name("docs/RetryPolicy.md"), "RetryPolicy");
        assert_eq!(short_name(".env"), ".env");
    }
}
