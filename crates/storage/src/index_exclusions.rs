//! Folders and patterns a workspace leaves out of its index (V0.14.141), kept in its settings.

use super::*;

/// The key of the patterns in a workspace's settings.
pub const INDEX_EXCLUSIONS: &str = "index_exclusions";

impl StorageEngine {
    pub async fn index_exclusions(&self, workspace_id: &str) -> Result<Vec<String>> {
        let mut settings = self.workspace_settings(workspace_id).await?;
        Ok(serde_json::from_value(settings[INDEX_EXCLUSIONS].take()).unwrap_or_default())
    }

    /// What is derived from a file's passages and would outlive them.
    pub async fn forget_derived_of_excluded(&self, artifact_id: &str) -> Result<()> {
        for statement in [
            "DELETE FROM artifact_digests WHERE artifact_id = ?1",
            "DELETE FROM artifact_tables WHERE artifact_id = ?1",
        ] {
            self.db.write(statement).bind(artifact_id).execute().await?;
        }
        Ok(())
    }

    /// Queues the files to be read again. A file that left its repository stays without passages.
    pub async fn requeue_artifacts(&self, artifact_ids: &[String]) -> Result<()> {
        let mut tx = self.db.begin().await?;
        for artifact_id in artifact_ids {
            tx.query(
                "UPDATE artifacts SET indexed_at = NULL WHERE id = ?1 AND id NOT IN \
                 (SELECT artifact_id FROM repo_files WHERE removed_at IS NOT NULL)",
            )
            .bind(artifact_id)
            .execute()
            .await?;
        }
        tx.commit().await?;
        Ok(())
    }
}
