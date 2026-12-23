//! Labels on files (V0.11.290): the same labels tasks carry. Like on a task, a label only organizes and filters.

use super::*;
use crate::task_labels::{tag, MAX_LABELS_PER_TASK};
use repomemo_domain::TaskLabelTag;

impl StorageEngine {
    /// The labels on a file, by name.
    pub async fn artifact_labels(&self, artifact_id: &str) -> Result<Vec<TaskLabelTag>> {
        let rows = self
            .db
            .read(
                "SELECT label.id, label.name, label.color FROM artifact_labels AS link \
             JOIN task_labels AS label ON label.id = link.label_id \
             WHERE link.artifact_id = ?1 ORDER BY label.name_key",
            )
            .bind(artifact_id)
            .fetch_all_as::<(String, String, String)>()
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
        let mut transaction = self.db.begin().await?;
        transaction
            .query("DELETE FROM artifact_labels WHERE artifact_id = ?1")
            .bind(artifact_id)
            .execute()
            .await?;
        let now = Utc::now().to_rfc3339();
        for id in wanted {
            let added = transaction
                .query(
                    "INSERT INTO artifact_labels (artifact_id, label_id, created_at) \
                 SELECT ?1, id, ?4 FROM task_labels WHERE id = ?2 AND workspace_id = ?3",
                )
                .bind(artifact_id)
                .bind(id)
                .bind(workspace_id)
                .bind(&now)
                .execute()
                .await?;
            // Nothing added: the label is not this workspace's. The transaction is dropped, so nothing changes.
            if added == 0 {
                repomemo_domain::bail_invalid!("Every label must belong to the file's workspace.");
            }
        }
        transaction.commit().await?;
        self.artifact_labels(artifact_id).await
    }

    /// Every label on a file of the workspace: the file, the label's id and its name in lower case.
    pub async fn workspace_artifact_labels(&self, workspace_id: &str) -> Result<Vec<(String, String, String)>> {
        Ok(self
            .db
            .read(
                "SELECT link.artifact_id, label.id, label.name_key FROM artifact_labels AS link \
             JOIN task_labels AS label ON label.id = link.label_id \
             WHERE label.workspace_id = ?1 ORDER BY link.artifact_id, label.name_key",
            )
            .bind(workspace_id)
            .fetch_all_as::<(String, String, String)>()
            .await?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    crate::tests_postgres::on_both! {
        async fn a_file_carries_labels_of_its_own_workspace(storage) {
            let (_, workspace, file) = crate::tests_postgres::person_workspace_file(storage, "guide.md").await;
            let elsewhere = storage.create_workspace("Elsewhere").await.unwrap().id;
            for (id, home, name) in [("l1", &workspace, "Urgent"), ("l2", &workspace, "Legal"), ("l3", &elsewhere, "Other")] {
                storage
                    .db
                    .write("INSERT INTO task_labels (id, workspace_id, name, name_key, color, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, 'gray', '', '')")
                    .bind(id)
                    .bind(home)
                    .bind(name)
                    .bind(name.to_lowercase())
                    .execute()
                    .await
                    .unwrap();
            }
            let ids = |all: &[&str]| all.iter().map(|id| (*id).to_owned()).collect::<Vec<_>>();
            let names = |tags: Vec<TaskLabelTag>| tags.into_iter().map(|tag| tag.name).collect::<Vec<_>>();

            let set = storage.set_artifact_labels(&workspace, &file, &ids(&["l1", "l2", "l1"])).await.unwrap();
            assert_eq!(names(set), ["Legal", "Urgent"]);
            assert!(storage.set_artifact_labels(&workspace, &file, &ids(&["l3"])).await.is_err());
            assert_eq!(names(storage.artifact_labels(&file).await.unwrap()), ["Legal", "Urgent"]);
            assert_eq!(
                storage.workspace_artifact_labels(&workspace).await.unwrap(),
                [
                    (file.clone(), "l2".to_owned(), "legal".to_owned()),
                    (file.clone(), "l1".to_owned(), "urgent".to_owned())
                ]
            );
            assert!(storage.set_artifact_labels(&workspace, &file, &[]).await.unwrap().is_empty());
        }
    }
}
