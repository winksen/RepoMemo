//! What a file's own properties say, kept in its metadata under `document` (V0.11.283).

use super::*;
use repomemo_domain::DocumentFacts;

impl StorageEngine {
    /// Keeps what a file says about itself, or forgets it when it says nothing now.
    pub async fn set_document_facts(&self, artifact_id: &str, facts: Option<&DocumentFacts>) -> Result<()> {
        let query = match facts {
            Some(facts) => sqlx::query(
                "UPDATE artifacts SET metadata_json = json_set(metadata_json, '$.document', json(?2)) WHERE id = ?1",
            )
            .bind(artifact_id)
            .bind(serde_json::to_string(facts)?),
            None => sqlx::query(
                "UPDATE artifacts SET metadata_json = json_remove(metadata_json, '$.document') \
                 WHERE id = ?1 AND json_extract(metadata_json, '$.document') IS NOT NULL",
            )
            .bind(artifact_id),
        };
        query.execute(self.db.writer()).await?;
        Ok(())
    }
}
