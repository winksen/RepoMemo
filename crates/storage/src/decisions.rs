//! Decision records kept in a file's metadata under `decision` (V0.11.297), and what the product knows around them.

use super::*;
use repomemo_domain::DecisionRecord;
use std::collections::HashMap;

/// One file that holds a decision record, with its place in the lifecycle.
#[derive(Debug, Clone)]
pub struct DecisionRow {
    pub artifact_id: String,
    pub title: String,
    pub path: String,
    pub record: DecisionRecord,
    pub superseded_by: Option<String>,
}

impl StorageEngine {
    /// Keeps the record a file's text gives, or forgets it when the file is no decision now. A record a person set is left alone.
    pub async fn set_decision_from_text(&self, artifact_id: &str, record: Option<&DecisionRecord>) -> Result<()> {
        let backend = self.db.backend();
        let decision = dialect::json_text(backend, "metadata_json", "$.decision");
        let origin = dialect::json_text(backend, "metadata_json", "$.decision.origin");
        match record {
            Some(record) => {
                let set = dialect::json_put(backend, "metadata_json", "decision", "?2");
                self.db
                    .write(format!(
                        "UPDATE artifacts SET metadata_json = {set} \
                         WHERE id = ?1 AND COALESCE({origin}, '') <> 'person'"
                    ))
                    .bind(artifact_id)
                    .bind(serde_json::to_string(record)?)
                    .execute()
                    .await?;
            }
            None => {
                let dropped = dialect::json_drop(backend, "metadata_json", "decision");
                self.db
                    .write(format!(
                        "UPDATE artifacts SET metadata_json = {dropped} \
                         WHERE id = ?1 AND {decision} IS NOT NULL AND COALESCE({origin}, '') <> 'person'"
                    ))
                    .bind(artifact_id)
                    .execute()
                    .await?;
            }
        }
        Ok(())
    }

    /// Keeps a record a person set. Indexing does not change it afterwards.
    pub async fn set_decision_by_person(&self, artifact_id: &str, record: &DecisionRecord) -> Result<()> {
        let mut record = record.clone();
        record.origin = "person".to_owned();
        let set = dialect::json_put(self.db.backend(), "metadata_json", "decision", "?2");
        self.db
            .write(format!("UPDATE artifacts SET metadata_json = {set} WHERE id = ?1"))
            .bind(artifact_id)
            .bind(serde_json::to_string(&record)?)
            .execute()
            .await?;
        Ok(())
    }

    /// The record a file holds, if it holds one.
    pub async fn decision_of(&self, artifact_id: &str) -> Result<Option<DecisionRecord>> {
        let decision = dialect::json_text(self.db.backend(), "metadata_json", "$.decision");
        let text = self
            .db
            .read(format!("SELECT {decision} FROM artifacts WHERE id = ?1"))
            .bind(artifact_id)
            .scalar_optional::<Option<String>>()
            .await?
            .flatten();
        Ok(text.and_then(|text| serde_json::from_str(&text).ok()))
    }

    /// Every file of a workspace that holds a decision record.
    pub async fn decision_rows(&self, workspace_id: &str) -> Result<Vec<DecisionRow>> {
        let decision = dialect::json_text(self.db.backend(), "artifacts.metadata_json", "$.decision");
        let rows = self
            .db
            .read(format!(
                "SELECT artifacts.id, artifacts.title, artifacts.path, {decision}, \
                        CASE WHEN lifecycle.status = 'superseded' THEN lifecycle.superseded_by_artifact_id END \
                 FROM artifacts LEFT JOIN artifact_lifecycle AS lifecycle ON lifecycle.artifact_id = artifacts.id \
                 WHERE artifacts.workspace_id = ?1 AND {decision} IS NOT NULL \
                 ORDER BY artifacts.path, artifacts.id LIMIT 1000"
            ))
            .bind(workspace_id)
            .fetch_all_as::<(String, String, String, String, Option<String>)>()
            .await?;
        Ok(rows
            .into_iter()
            .filter_map(|(artifact_id, title, path, record, superseded_by)| {
                Some(DecisionRow {
                    artifact_id,
                    title,
                    path,
                    record: serde_json::from_str(&record).ok()?,
                    superseded_by,
                })
            })
            .collect())
    }

    /// The status of every decision file of a workspace, by file id; a file that was replaced is `superseded`.
    pub async fn decision_statuses(&self, workspace_id: &str) -> Result<HashMap<String, String>> {
        Ok(self
            .decision_rows(workspace_id)
            .await?
            .into_iter()
            .map(|row| {
                let status = if row.superseded_by.is_some() {
                    "superseded".to_owned()
                } else {
                    row.record.status
                };
                (row.artifact_id, status)
            })
            .collect())
    }

    /// How many tasks, projects and memory cards name each decision file: `(tasks, projects, cards)` by file id.
    pub async fn decision_citations(&self, workspace_id: &str) -> Result<HashMap<String, (i64, i64, i64)>> {
        let decision = dialect::json_text(self.db.backend(), "metadata_json", "$.decision");
        let rows = self
            .db
            .read(format!(
                "SELECT target_id, source_kind, COUNT(DISTINCT source_id) FROM knowledge_edges \
                 WHERE workspace_id = ?1 AND target_kind = 'file' AND source_kind IN ('task', 'project', 'card') \
                   AND target_id IN (SELECT id FROM artifacts WHERE workspace_id = ?1 AND {decision} IS NOT NULL) \
                 GROUP BY target_id, source_kind"
            ))
            .bind(workspace_id)
            .fetch_all_as::<(String, String, i64)>()
            .await?;
        let mut counts: HashMap<String, (i64, i64, i64)> = HashMap::new();
        for (id, kind, count) in rows {
            let entry = counts.entry(id).or_default();
            match kind.as_str() {
                "task" => entry.0 = count,
                "project" => entry.1 = count,
                _ => entry.2 = count,
            }
        }
        Ok(counts)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    crate::tests_postgres::on_both! {
        async fn a_record_a_person_set_outlives_indexing(storage) {
            let (_, workspace, file) = crate::tests_postgres::person_workspace_file(storage, "adr.md").await;
            let record: DecisionRecord = serde_json::from_value(serde_json::json!({ "status": "accepted", "deciders": [], "origin": "adr" })).unwrap();
            storage.set_decision_from_text(&file, Some(&record)).await.unwrap();
            assert_eq!(storage.decision_of(&file).await.unwrap().unwrap().status, "accepted");
            storage.set_decision_from_text(&file, None).await.unwrap();
            assert!(storage.decision_of(&file).await.unwrap().is_none());
            storage.set_decision_by_person(&file, &record).await.unwrap();
            storage.set_decision_from_text(&file, None).await.unwrap();
            assert_eq!(storage.decision_statuses(&workspace).await.unwrap()[&file], "accepted");
            assert!(storage.decision_citations(&workspace).await.unwrap().is_empty());
        }
    }
}
