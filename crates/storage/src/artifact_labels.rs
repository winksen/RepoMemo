//! Labels on files (V0.11.290): the same labels tasks carry. Like on a task, a label only organizes and filters.

use super::*;
use crate::task_labels::{tag, MAX_LABELS_PER_TASK};
use repomemo_domain::TaskLabelTag;

impl StorageEngine {
    /// The labels on a file, by name.
    pub async fn artifact_labels(&self, artifact_id: &str) -> Result<Vec<TaskLabelTag>> {
        let rows = sqlx::query_as::<_, (String, String, String)>(
            "SELECT label.id, label.name, label.color FROM artifact_labels AS link \
             JOIN task_labels AS label ON label.id = link.label_id \
             WHERE link.artifact_id = ?1 ORDER BY label.name_key",
        )
        .bind(artifact_id)
        .fetch_all(self.reader())
        .await?;
        Ok(rows.into_iter().map(|(id, name, color)| tag(id, name, color)).collect())
    }

    /// Replaces the labels on a file. Every label must belong to the file's workspace.
    pub async fn set_artifact_labels(
        &self,
        workspace_id: &str,
        artifact_id: &str,
        label_ids: &[String],
    ) -> Result<Vec<TaskLabelTag>> {
        let mut wanted: Vec<&String> = label_ids.iter().collect();
        wanted.sort();
        wanted.dedup();
        if wanted.len() > MAX_LABELS_PER_TASK {
            repomemo_domain::bail_invalid!("A file can have at most {MAX_LABELS_PER_TASK} labels.");
        }
        let mut transaction = self.db.writer().begin().await?;
        sqlx::query("DELETE FROM artifact_labels WHERE artifact_id = ?1")
            .bind(artifact_id)
            .execute(&mut *transaction)
            .await?;
        let now = Utc::now().to_rfc3339();
        for id in wanted {
            let added = sqlx::query(
                "INSERT INTO artifact_labels (artifact_id, label_id, created_at) \
                 SELECT ?1, id, ?4 FROM task_labels WHERE id = ?2 AND workspace_id = ?3",
            )
            .bind(artifact_id)
            .bind(id)
            .bind(workspace_id)
            .bind(&now)
            .execute(&mut *transaction)
            .await?;
            // Nothing added: the label is not this workspace's. The transaction is dropped, so nothing changes.
            if added.rows_affected() == 0 {
                repomemo_domain::bail_invalid!("Every label must belong to the file's workspace.");
            }
        }
        transaction.commit().await?;
        self.artifact_labels(artifact_id).await
    }

    /// Every label on a file of the workspace: the file, the label's id and its name in lower case.
    pub async fn workspace_artifact_labels(&self, workspace_id: &str) -> Result<Vec<(String, String, String)>> {
        Ok(sqlx::query_as::<_, (String, String, String)>(
            "SELECT link.artifact_id, label.id, label.name_key FROM artifact_labels AS link \
             JOIN task_labels AS label ON label.id = link.label_id \
             WHERE label.workspace_id = ?1 ORDER BY link.artifact_id, label.name_key",
        )
        .bind(workspace_id)
        .fetch_all(self.reader())
        .await?)
    }
}
