//! How common a word is in a workspace (V0.14.89).

use super::*;

/// The most passages one search counts for a word.
const COUNTED: i64 = 5_000;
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
}
