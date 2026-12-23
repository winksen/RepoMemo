//! Storage for connector sources (roadmap F17, V0.2.27): trackers whose issues
//! and, later, pull requests are kept as artifacts.

use anyhow::Result;
use chrono::Utc;
use repomemo_domain::{ArtifactSummary, ArtifactType, Source, SourceType};
use serde_json::Value;
use uuid::Uuid;

use super::{artifact_type_to_db, source_type_to_db, ArtifactSummaryRow, StorageEngine};

/// What a sync gives for one tracker item.
#[derive(Debug, Clone)]
pub struct ConnectorItemWrite {
    /// Stable within the source, such as `issue:123`.
    pub external_id: String,
    /// `issue` or `pull_request`.
    pub kind: String,
    pub artifact_type: ArtifactType,
    pub title: String,
    pub path: String,
    /// The text of the item, whose blob is already stored.
    pub content_hash: String,
    pub size_bytes: i64,
    /// `open`, `closed`, or `merged` (a pull request that was merged).
    pub state: String,
    /// The tracker's own update time.
    pub remote_updated_at: String,
    pub metadata: Value,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectorItemOutcome {
    Added,
    Updated,
    Unchanged,
}

impl StorageEngine {
    /// Creates a connector source. `location` names what it reads (such as
    /// `https://github.com/acme/app`) and is unique within a workspace.
    pub async fn create_connector_source(
        &self,
        workspace_id: &str,
        name: &str,
        location: &str,
        metadata: &Value,
    ) -> Result<Source> {
        let existing = self
            .db
            .read("SELECT COUNT(*) FROM sources WHERE workspace_id = ?1 AND type = ?2 AND root_uri = ?3")
            .bind(workspace_id)
            .bind(source_type_to_db(&SourceType::Connector))
            .bind(location)
            .scalar::<i64>()
            .await?;
        if existing > 0 {
            repomemo_domain::bail_conflict!("This tracker is already connected to the workspace.");
        }
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        self.db
            .write(
                r#"
            INSERT INTO sources (id, workspace_id, type, name, root_uri, status, metadata_json, created_at, updated_at)
            VALUES (?1, ?2, ?3, ?4, ?5, 'pending', ?6, ?7, ?7)
            "#,
            )
            .bind(&id)
            .bind(workspace_id)
            .bind(source_type_to_db(&SourceType::Connector))
            .bind(name)
            .bind(location)
            .bind(serde_json::to_string(metadata)?)
            .bind(&now)
            .execute()
            .await?;
        self.get_source(&id).await
    }

    /// The tracker ids of the items kept for a source.
    pub async fn connector_external_ids(&self, source_id: &str) -> Result<Vec<String>> {
        Ok(self
            .db
            .read("SELECT external_id FROM connector_items WHERE source_id = ?1 ORDER BY external_id")
            .bind(source_id)
            .scalar_all::<String>()
            .await?)
    }

    /// Takes one item out of the evidence: its file, index and links go with it. `true` when there was one.
    pub async fn remove_connector_item(&self, source_id: &str, external_id: &str) -> Result<bool> {
        let artifact_id = self
            .db
            .read("SELECT artifact_id FROM connector_items WHERE source_id = ?1 AND external_id = ?2")
            .bind(source_id)
            .bind(external_id)
            .scalar_optional::<String>()
            .await?;
        match artifact_id {
            Some(artifact_id) => {
                self.delete_artifact(&artifact_id).await?;
                Ok(true)
            }
            None => Ok(false),
        }
    }

    /// Items kept for a source, by state: `(open, closed)`.
    pub async fn connector_item_counts(&self, source_id: &str) -> Result<(i64, i64)> {
        Ok(self
            .db
            .read(
                r#"SELECT COALESCE(SUM(CASE WHEN state = 'open' THEN 1 ELSE 0 END), 0) AS open,
                      COALESCE(SUM(CASE WHEN state != 'open' THEN 1 ELSE 0 END), 0) AS closed
               FROM connector_items WHERE source_id = ?1"#,
            )
            .bind(source_id)
            .fetch_one_as()
            .await?)
    }

    /// Stores one tracker item as an artifact: new, changed (queued for
    /// re-indexing, flagged for review when it was verified) or unchanged. A
    /// closed item becomes *outdated* and a reopened one active again.
    pub async fn write_connector_item(
        &self,
        workspace_id: &str,
        source_id: &str,
        item: &ConnectorItemWrite,
    ) -> Result<(String, ConnectorItemOutcome)> {
        let now = Utc::now().to_rfc3339();
        let mut tx = self.db.begin().await?;
        let existing = tx.query(
            "SELECT artifact_id, content_hash, state FROM connector_items WHERE source_id = ?1 AND external_id = ?2",
        )
        .bind(source_id)
        .bind(&item.external_id)
        .fetch_optional_as::<(String, String, String)>()
        .await?;
        let closed_note = "Closed in the tracker.";
        let (artifact_id, outcome) = match existing {
            None => {
                let id = Uuid::new_v4().to_string();
                tx.query(
                    r#"
                    INSERT INTO artifacts (
                      id, workspace_id, source_id, type, title, path, content_hash, mime_type,
                      language, size_bytes, created_at, updated_at, metadata_json
                    )
                    VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'text/markdown', 'markdown', ?8, ?9, ?9, ?10)
                    "#,
                )
                .bind(&id)
                .bind(workspace_id)
                .bind(source_id)
                .bind(artifact_type_to_db(&item.artifact_type))
                .bind(&item.title)
                .bind(&item.path)
                .bind(&item.content_hash)
                .bind(item.size_bytes)
                .bind(&now)
                .bind(serde_json::to_string(&item.metadata)?)
                .execute()
                .await?;
                tx.query(
                    r#"INSERT INTO connector_items
                       (source_id, external_id, artifact_id, kind, state, content_hash, remote_updated_at, updated_at)
                       VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)"#,
                )
                .bind(source_id)
                .bind(&item.external_id)
                .bind(&id)
                .bind(&item.kind)
                .bind(&item.state)
                .bind(&item.content_hash)
                .bind(&item.remote_updated_at)
                .bind(&now)
                .execute()
                .await?;
                if item.state == "closed" {
                    super::repo::set_system_lifecycle(
                        &mut tx,
                        &id,
                        workspace_id,
                        &["active"],
                        "outdated",
                        closed_note,
                        "connector_item_closed",
                        &now,
                    )
                    .await?;
                }
                (id, ConnectorItemOutcome::Added)
            }
            Some((artifact_id, previous_hash, previous_state)) => {
                let content_changed = previous_hash != item.content_hash;
                let state_changed = previous_state != item.state;
                if !content_changed && !state_changed {
                    tx.query(
                        "UPDATE connector_items SET remote_updated_at = ?3, updated_at = ?4 WHERE source_id = ?1 AND external_id = ?2",
                    )
                    .bind(source_id)
                    .bind(&item.external_id)
                    .bind(&item.remote_updated_at)
                    .bind(&now)
                    .execute()
                    .await?;
                    tx.commit().await?;
                    return Ok((artifact_id, ConnectorItemOutcome::Unchanged));
                }
                tx.query(
                    r#"
                    UPDATE artifacts
                    SET title = ?2, path = ?3, content_hash = ?4, size_bytes = ?5, metadata_json = ?6,
                        updated_at = ?7, indexed_at = CASE WHEN ?8 = 1 THEN NULL ELSE indexed_at END
                    WHERE id = ?1
                    "#,
                )
                .bind(&artifact_id)
                .bind(&item.title)
                .bind(&item.path)
                .bind(&item.content_hash)
                .bind(item.size_bytes)
                .bind(serde_json::to_string(&item.metadata)?)
                .bind(&now)
                .bind(content_changed)
                .execute()
                .await?;
                tx.query(
                    r#"UPDATE connector_items SET state = ?3, content_hash = ?4, remote_updated_at = ?5, updated_at = ?6
                       WHERE source_id = ?1 AND external_id = ?2"#,
                )
                .bind(source_id)
                .bind(&item.external_id)
                .bind(&item.state)
                .bind(&item.content_hash)
                .bind(&item.remote_updated_at)
                .bind(&now)
                .execute()
                .await?;
                if item.state == "closed" && state_changed {
                    super::repo::set_system_lifecycle(
                        &mut tx,
                        &artifact_id,
                        workspace_id,
                        &["active", "verified", "needs_review"],
                        "outdated",
                        closed_note,
                        "connector_item_closed",
                        &now,
                    )
                    .await?;
                } else if item.state != "closed" && state_changed {
                    super::repo::set_system_lifecycle(
                        &mut tx,
                        &artifact_id,
                        workspace_id,
                        &["outdated"],
                        "active",
                        "Open or merged in the tracker again.",
                        "connector_item_reopened",
                        &now,
                    )
                    .await?;
                } else if content_changed {
                    super::repo::set_system_lifecycle(
                        &mut tx,
                        &artifact_id,
                        workspace_id,
                        &["verified"],
                        "needs_review",
                        "Changed in the tracker; it was verified before the change.",
                        "connector_item_changed",
                        &now,
                    )
                    .await?;
                }
                (artifact_id, ConnectorItemOutcome::Updated)
            }
        };
        tx.commit().await?;
        Ok((artifact_id, outcome))
    }

    /// Artifacts of a connector source that still need indexing.
    pub async fn list_connector_artifacts_needing_index(
        &self,
        source_id: &str,
        current_index_version: i64,
    ) -> Result<Vec<ArtifactSummary>> {
        let rows = self
            .db
            .read(
                r#"
            SELECT
              artifacts.id, artifacts.workspace_id, artifacts.source_id, sources.name AS source_name,
              artifacts.type AS artifact_type, artifacts.title, artifacts.path, artifacts.content_hash,
              artifacts.mime_type, artifacts.language, artifacts.size_bytes, artifacts.created_at,
              artifacts.updated_at, artifacts.indexed_at
            FROM connector_items
            JOIN artifacts ON artifacts.id = connector_items.artifact_id
            JOIN sources ON sources.id = artifacts.source_id
            WHERE connector_items.source_id = ?1
              AND (artifacts.indexed_at IS NULL OR artifacts.index_version < ?2)
            ORDER BY artifacts.path ASC, artifacts.id
            "#,
            )
            .bind(source_id)
            .bind(current_index_version)
            .fetch_all_as::<ArtifactSummaryRow>()
            .await?;
        Ok(rows.into_iter().map(ArtifactSummary::from).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    crate::tests_postgres::on_both! {
        #[ignore = "needs trash (V0.12.32)"]
        async fn an_item_of_a_tracker_follows_the_tracker(storage) {
            let workspace = storage.create_workspace("Tracker").await.unwrap().id;
            let address = "https://example.com/acme/app";
            let none = serde_json::json!({});
            let source = storage.create_connector_source(&workspace, "app", address, &none).await.unwrap().id;
            assert!(storage.create_connector_source(&workspace, "app", address, &none).await.is_err());
            for content in ["one", "two"] {
                let hash = StorageEngine::content_hash(content.as_bytes());
                storage.store_blob(&hash, content.as_bytes(), None).await.unwrap();
            }
            let item = |content: &str, state: &str| ConnectorItemWrite {
                external_id: "issue:1".to_owned(),
                kind: "issue".to_owned(),
                artifact_type: ArtifactType::Issue,
                title: "It fails".to_owned(),
                path: "issues/1".to_owned(),
                content_hash: StorageEngine::content_hash(content.as_bytes()),
                size_bytes: 3,
                state: state.to_owned(),
                remote_updated_at: "2026-12-01".to_owned(),
                metadata: serde_json::json!({}),
            };
            let mut file = String::new();
            for (content, state, outcome, lifecycle) in [
                ("one", "open", ConnectorItemOutcome::Added, None),
                ("one", "open", ConnectorItemOutcome::Unchanged, None),
                ("two", "open", ConnectorItemOutcome::Updated, None),
                ("two", "closed", ConnectorItemOutcome::Updated, Some("outdated")),
                ("two", "open", ConnectorItemOutcome::Updated, Some("active")),
            ] {
                let (id, done) = storage.write_connector_item(&workspace, &source, &item(content, state)).await.unwrap();
                assert_eq!(done, outcome, "{content} {state}");
                let found: Option<String> = storage
                    .db
                    .read("SELECT status FROM artifact_lifecycle WHERE artifact_id = ?1")
                    .bind(&id)
                    .scalar_optional()
                    .await
                    .unwrap();
                assert_eq!(found.as_deref(), lifecycle, "{content} {state}");
                let counts = if state == "open" { (1, 0) } else { (0, 1) };
                assert_eq!(storage.connector_item_counts(&source).await.unwrap(), counts);
                file = id;
            }
            assert_eq!(storage.connector_external_ids(&source).await.unwrap(), ["issue:1"]);
            assert_eq!(storage.list_connector_artifacts_needing_index(&source, 1).await.unwrap()[0].id, file);
            assert!(storage.remove_connector_item(&source, "issue:1").await.unwrap());
            assert!(!storage.remove_connector_item(&source, "issue:1").await.unwrap());
            assert_eq!(storage.connector_item_counts(&source).await.unwrap(), (0, 0));
        }
    }
}
