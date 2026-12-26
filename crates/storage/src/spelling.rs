//! Words that occur nowhere in a workspace, and the word that was probably meant (V0.14.90).

use super::*;

/// The most passages one search counts for a word, and the most of a workspace PostgreSQL reads for its words.
const COUNTED: i64 = 5_000;
const READ_FOR_WORDS: i64 = 20_000;
/// The most words that are close enough to be looked up in the workspace.
const TRIED: usize = 12;

/// A letter without its accent, as the keyword index keeps it.
fn bare(letter: char) -> char {
    match letter {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => 'a',
        'ç' => 'c',
        'è' | 'é' | 'ê' | 'ë' => 'e',
        'ì' | 'í' | 'î' | 'ï' => 'i',
        'ñ' => 'n',
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' => 'o',
        'ù' | 'ú' | 'û' | 'ü' => 'u',
        other => other,
    }
}

/// How many letters to add, drop, change or swap with their neighbour to make one word of the other.
fn distance(left: &[char], right: &[char]) -> usize {
    let mut rows = vec![(0..=right.len()).collect::<Vec<usize>>()];
    for i in 1..=left.len() {
        let mut row = vec![i];
        for j in 1..=right.len() {
            let change = rows[i - 1][j - 1] + usize::from(left[i - 1] != right[j - 1]);
            let mut best = change.min(rows[i - 1][j] + 1).min(row[j - 1] + 1);
            if i > 1 && j > 1 && left[i - 1] == right[j - 2] && left[i - 2] == right[j - 1] {
                best = best.min(rows[i - 2][j - 2] + 1);
            }
            row.push(best);
        }
        rows.push(row);
    }
    rows[left.len()][right.len()]
}

impl StorageEngine {
    /// In how many passages of the workspace each of these keyword queries finds something, up to 5,000.
    pub async fn passages_with(&self, workspace_id: &str, fts_queries: &[String]) -> Result<Vec<i64>> {
        let from = match self.db.backend() {
            dialect::Backend::Sqlite => {
                "chunks_fts JOIN chunks ON chunks.rowid = chunks_fts.rowid WHERE chunks_fts MATCH ?1"
            }
            dialect::Backend::Postgres => "chunks WHERE chunks.words @@ to_tsquery('repomemo', ?1)",
        };
        let count = format!(
            "SELECT COUNT(*) FROM (SELECT chunks.id FROM {from} AND chunks.workspace_id = ?2 LIMIT {COUNTED}) AS found"
        );
        let mut counts = Vec::new();
        for fts_query in fts_queries {
            let query = self
                .db
                .read(count.clone())
                .bind(self.db.words(fts_query))
                .bind(workspace_id);
            counts.push(query.scalar::<i64>().await?);
        }
        Ok(counts)
    }

    /// The word of the workspace closest to one that it does not hold: up to two letters away, or one for a short word.
    pub async fn nearest_word(&self, workspace_id: &str, typed: &str) -> Result<Option<String>> {
        let letters: Vec<char> = typed.to_lowercase().chars().map(bare).collect();
        let Some(first) = letters
            .first()
            .filter(|_| letters.len() > 3 && letters.iter().all(|c| c.is_alphabetic()))
        else {
            return Ok(None);
        };
        // A misspelt word mostly starts with the right letter.
        let words: Vec<String> = match self.db.backend() {
            // The words of every workspace: one is offered only when this workspace holds it.
            dialect::Backend::Sqlite => {
                let after = char::from_u32(*first as u32 + 1).unwrap_or(*first);
                let query = self.db.read(
                    "SELECT term FROM chunks_fts_words WHERE term >= ?1 AND term < ?2 AND length(term) BETWEEN ?3 AND ?4",
                );
                let size = letters.len() as i64;
                let query = query
                    .bind(first.to_string())
                    .bind(after.to_string())
                    .bind(size - 2)
                    .bind(size + 2);
                query.scalar_all().await?
            }
            dialect::Backend::Postgres => {
                let passages = format!(
                    "SELECT words FROM chunks WHERE workspace_id = '{}' LIMIT {READ_FOR_WORDS}",
                    workspace_id.replace('\'', "''")
                );
                let query = self.db.read("SELECT word FROM ts_stat(?1) WHERE starts_with(word, ?2)");
                query.bind(passages).bind(first.to_string()).scalar_all().await?
            }
        };
        let most = if letters.len() < 6 { 1 } else { 2 };
        let mut close: Vec<(usize, String)> = words
            .into_iter()
            .map(|word| (distance(&letters, &word.chars().collect::<Vec<_>>()), word))
            .filter(|(far, _)| (1..=most).contains(far))
            .collect();
        close.sort();
        close.truncate(TRIED);
        let asked: Vec<String> = close.iter().map(|(_, word)| format!("\"{word}\"")).collect();
        let counts = self.passages_with(workspace_id, &asked).await?;
        // The closest first, then the most common.
        let best = close.into_iter().zip(counts).filter(|(_, count)| *count > 0);
        let best = best.min_by_key(|((far, _), count)| (*far, -count));
        Ok(best.map(|((_, word), _)| word))
    }
}

#[cfg(test)]
mod tests {
    crate::tests_postgres::on_both! {
        async fn the_nearest_word_of_the_workspace_is_found(storage) {
            use crate::tests_postgres::{add_passage, person_workspace_file};
            let (_, workspace, file) = person_workspace_file(storage, "guide.md").await;
            add_passage(storage, &workspace, &file, "Cluster", "Kubernetes runs the déploiement of the port.").await;
            let near = |word: &'static str| storage.nearest_word(&workspace, word);
            assert_eq!(near("kuberentes").await.unwrap().as_deref(), Some("kubernetes"));
            assert_eq!(near("déploiment").await.unwrap().as_deref(), Some("deploiement"));
            assert_eq!(near("kitchen").await.unwrap(), None);
            assert_eq!(storage.nearest_word("another", "kuberentes").await.unwrap(), None);
            let counts = storage.passages_with(&workspace, &["\"port\"*".into(), "\"ship\"*".into()]).await.unwrap();
            assert_eq!(counts, [1, 0]);
        }
    }
}
