//! How well a passage matches a keyword search on PostgreSQL (V0.14.19): BM25, the formula of SQLite's FTS5, with its constants
//! and the same weights, so that both databases put the same passage first. `ts_rank` does not weigh a rare word above a common one.

use super::*;

/// How many passages are scored: those that `ts_rank`, with each word weighed by how rare it is, puts first.
const SCORED: i64 = 500;
/// How many passages say how long a passage is on average.
const MEASURED: i64 = 1000;

/// One word or phrase of the search.
struct Term {
    /// As `to_tsquery` reads it.
    query: String,
    words: Vec<String>,
    /// Whether the last word is the start of one.
    prefix: bool,
    /// How rare it is in the workspace.
    rarity: f64,
}

fn terms(words: &str) -> Vec<Term> {
    // What `word_query` writes: `('one' <-> 'two':*) & ('three')`, of letters and digits.
    words
        .split(')')
        .filter_map(|part| part.split_once('('))
        .map(|(_, phrase)| Term {
            query: phrase.to_owned(),
            words: phrase
                .split(" <-> ")
                .map(|word| word.trim_end_matches(":*").trim_matches('\'').to_owned())
                .collect(),
            prefix: phrase.ends_with(":*"),
            rarity: 0.0,
        })
        .collect()
}

impl StorageEngine {
    /// The start of a search on PostgreSQL: `found (id, score)`, the best passages of a workspace for `words` that `push_filters`
    /// lets through. The first value of the statement is `words`.
    pub(crate) async fn ranked_passages(
        &self,
        workspace_id: &str,
        words: &str,
        push_filters: impl FnOnce(&mut db::Statement),
    ) -> Result<db::Statement> {
        let mut terms = terms(words);
        let mut counts = db::Statement::new("SELECT ");
        let workspace = counts.value(workspace_id);
        counts.push(format!(
            "(SELECT COUNT(*) FROM chunks WHERE workspace_id = {workspace}), (SELECT CAST(AVG(length(words)) AS DOUBLE PRECISION) \
             FROM (SELECT words FROM chunks WHERE workspace_id = {workspace} LIMIT {MEASURED}) AS measured)"
        ));
        for term in &terms {
            counts.push(format!(
                ", (SELECT COUNT(*) FROM chunks WHERE workspace_id = {workspace} AND words @@ to_tsquery('repomemo', "
            ));
            counts.push_bind(&term.query).push("))");
        }
        let counted = self.db.read_statement(counts).fetch_one().await?;
        let passages = counted.get::<i64>(0)? as f64;
        let usual_length = counted.get::<Option<f64>>(1)?.unwrap_or(1.0).max(1.0);
        for (at, term) in terms.iter_mut().enumerate() {
            let holding = counted.get::<i64>(at + 2)? as f64;
            term.rarity = ((passages - holding + 0.5) / (holding + 0.5)).ln().max(1e-6);
        }

        let mut query = db::Statement::new("");
        let all = query.value(words);
        query.push("WITH asked (term, place, size, prefix, rarity, word) AS (SELECT given.term, given.place, given.size, given.prefix, \
             given.rarity, (SELECT lexeme FROM unnest(to_tsvector('repomemo', given.word)) LIMIT 1) FROM (");
        let mut rough = Vec::new();
        for (number, term) in terms.iter().enumerate() {
            let rarity = query.value(term.rarity);
            let as_query = query.value(&term.query);
            rough.push(format!(
                "CAST({rarity} AS DOUBLE PRECISION) * ts_rank('{{0.5, 0.5, 0.6, 1.0}}', chunks.words, to_tsquery('repomemo', {as_query}), 1)"
            ));
            for (place, word) in term.words.iter().enumerate() {
                let word = query.value(word);
                let joiner = if number + place == 0 { "" } else { " UNION ALL " };
                query.push(format!(
                    "{joiner}SELECT {number} AS term, {place} AS place, {size} AS size, {prefix} AS prefix, \
                     CAST({rarity} AS DOUBLE PRECISION) AS rarity, CAST({word} AS TEXT) AS word",
                    size = term.words.len(),
                    prefix = term.prefix && place + 1 == term.words.len(),
                ));
            }
        }
        query.push(format!(
            ") AS given), likely AS MATERIALIZED (SELECT chunks.id, chunks.words FROM chunks \
             JOIN artifacts ON artifacts.id = chunks.artifact_id JOIN sources ON sources.id = artifacts.source_id \
             WHERE chunks.words @@ to_tsquery('repomemo', {all}) AND chunks.workspace_id = "
        ));
        query.push_bind(workspace_id);
        push_filters(&mut query);
        query.push(format!(
            " ORDER BY {} DESC, chunks.id LIMIT {SCORED})",
            rough.join(" + ")
        ));
        let usual_length = query.value(usual_length);
        // A phrase is there where each of its words stands at its place after the first.
        query.push(format!(
            ", found AS (SELECT likely.id, (SELECT SUM(counted.rarity * counted.times * 2.2 / (counted.times + 1.2 * (0.25 + 0.75 * \
             length(likely.words) / CAST({usual_length} AS DOUBLE PRECISION)))) FROM (SELECT places.rarity, SUM(places.weight) AS times \
             FROM (SELECT asked.term, asked.rarity, MAX(CASE spot.weight WHEN 'A' THEN 2.0 WHEN 'B' THEN 1.2 ELSE 1.0 END) AS weight \
             FROM unnest(likely.words) AS held JOIN asked ON held.lexeme = asked.word \
             OR (asked.prefix AND starts_with(held.lexeme, asked.word)) \
             CROSS JOIN LATERAL unnest(held.positions, held.weights) AS spot (position, weight) \
             GROUP BY asked.term, asked.rarity, asked.size, spot.position - asked.place \
             HAVING COUNT(DISTINCT asked.place) = asked.size) AS places GROUP BY places.term, places.rarity) AS counted) AS score \
             FROM likely) "
        ));
        Ok(query)
    }
}
