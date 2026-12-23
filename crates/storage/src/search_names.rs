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

/// A `LIKE` pattern for the text anywhere in a name.
fn holding(text: &str) -> String {
    format!(
        "%{}%",
        text.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_")
    )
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
        // A file is listed once, by its best name: exact before prefix before the rest, and the shorter name first.
        let backend = self.db.backend();
        let at = dialect::position(backend, "lower(search_names.name)", "lower(?1)");
        let rank = format!(
            "((CASE WHEN lower(search_names.name) = lower(?1) THEN 0 WHEN {at} = 1 THEN 1 ELSE 2 END) * 100000 \
             + length(search_names.name))"
        );
        let (from, holds, wanted) = match backend {
            dialect::Backend::Sqlite => (
                "search_names_fts JOIN search_names ON search_names.id = search_names_fts.rowid",
                "search_names_fts MATCH ?2",
                quoted(name),
            ),
            dialect::Backend::Postgres => ("search_names", "search_names.name ILIKE ?2", holding(name)),
        };
        let mut query = db::Statement::new(format!(
            "SELECT * FROM (SELECT artifacts.id AS artifact_id, chunks.id AS chunk_id, artifacts.title, artifacts.path, \
             artifacts.type AS artifact_type, artifacts.language, substr(chunks.text, 1, 360) AS snippet, \
             chunks.start_line, chunks.end_line, CAST(0 AS DOUBLE PRECISION) AS score, sources.name AS source_name, {rank} AS name_rank, \
             ROW_NUMBER() OVER (PARTITION BY artifacts.id ORDER BY {rank}, chunks.chunk_index) AS place \
             FROM {from} \
             JOIN artifacts ON artifacts.id = search_names.artifact_id \
             JOIN sources ON sources.id = artifacts.source_id \
             LEFT JOIN symbols ON symbols.id = search_names.symbol_id \
             JOIN chunks ON chunks.id = COALESCE( \
             (SELECT defining.id FROM chunks AS defining WHERE defining.artifact_id = artifacts.id \
             AND defining.start_line <= symbols.start_line AND defining.end_line >= symbols.start_line \
             ORDER BY defining.chunk_index LIMIT 1), \
             (SELECT first.id FROM chunks AS first WHERE first.artifact_id = artifacts.id ORDER BY first.chunk_index LIMIT 1)) \
             WHERE {holds} AND search_names.workspace_id = "
        ));
        query.value(name);
        query.value(wanted);
        query.push_bind(&request.workspace_id);
        push_search_filters(backend, &mut query, request, &folders);
        query.push(") AS named WHERE place = 1 ORDER BY name_rank, path LIMIT ");
        query.push_bind(request.limit.unwrap_or(20).clamp(1, 100));
        let rows = self.db.read_statement(query).fetch_all_as::<SearchResultRow>().await?;
        Ok(rows
            .into_iter()
            .map(|row| {
                let mut found = SearchResult::from(row);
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
        // shortcut: PostgreSQL compares every name of the workspace, once per search that found nothing; filter with the
        // trigram index when that is slow.
        let backend = self.db.backend();
        let (from, best_first, wanted) = match backend {
            dialect::Backend::Sqlite => (
                "search_names_fts JOIN search_names ON search_names.id = search_names_fts.rowid AND search_names_fts MATCH ?1",
                "bm25(search_names_fts)",
                runs,
            ),
            dialect::Backend::Postgres => (
                "search_names",
                "public.word_similarity(?1, search_names.name) DESC, search_names.name",
                typed.to_owned(),
            ),
        };
        let mut query = db::Statement::new(format!(
            "SELECT search_names.name FROM {from} JOIN artifacts ON artifacts.id = search_names.artifact_id \
             WHERE search_names.workspace_id = "
        ));
        query.value(wanted);
        query.push_bind(workspace_id);
        push_search_filters(backend, &mut query, &request, &[]);
        query.push(format!(" ORDER BY {best_first} LIMIT "));
        query.push_bind(CANDIDATES);
        let rows = self.db.read_statement(query).scalar_all::<String>().await?;
        let best = rows
            .into_iter()
            .flat_map(|name| {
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

    crate::tests_postgres::on_both! {
        async fn a_name_is_found_by_a_part_and_the_closest_is_offered(storage) {
            use crate::tests_postgres::{add_file, add_passage, person_workspace_file};
            let (_, workspace, policy) = person_workspace_file(storage, "RetryPolicy.md").await;
            let other = add_file(storage, &workspace, "Old_RetryPolicy.md").await;
            for file in [&policy, &other] {
                add_passage(storage, &workspace, file, "Waiting", "It waits.").await;
            }
            let asked = |query: &str| crate::SearchRequest {
                workspace_id: workspace.clone(),
                query: query.to_owned(),
                ..Default::default()
            };
            let found = storage.search_chunks_by_name(&asked("retrypol")).await.unwrap();
            assert_eq!(found.iter().map(|hit| hit.artifact_id.as_str()).collect::<Vec<_>>(), [&policy, &other]);
            assert_eq!(storage.search_chunks_by_name(&asked("d_r")).await.unwrap().len(), 1);
            assert_eq!(storage.search_chunks_by_name(&asked("retrieve_art")).await.unwrap().len(), 2, "by a symbol");
            assert_eq!(storage.closest_name(&workspace, "retrypolcy").await.unwrap().as_deref(), Some("RetryPolicy"));
            assert_eq!(storage.closest_name(&workspace, "invoice").await.unwrap(), None);
        }
    }
}
