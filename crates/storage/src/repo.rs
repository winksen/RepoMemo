//! Storage for git repository sources: the sources themselves and the
//! `repo_files` table that maps each tracked path to the artifact holding it.

use std::collections::HashMap;

use anyhow::Result;
use chrono::Utc;
use repomemo_domain::{ArtifactSummary, ArtifactType, IndexingJobStatus, RepoFile, Source, SourceType};
use serde_json::Value;
use uuid::Uuid;

use super::{
    artifact_type_from_db, artifact_type_to_db, db, dialect, source_type_to_db, ArtifactSummaryRow, IndexingJobRow,
    SourceRow, StorageEngine,
};

/// A row of `repo_files`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoFileRecord {
    pub path: String,
    pub artifact_id: String,
    pub blob_sha: String,
    pub commit_sha: String,
    pub removed: bool,
}

/// Who last changed a repository file, as the repository's history says.
#[derive(Debug, Clone)]
pub struct RepoLastChange {
    pub path: String,
    pub author_name: String,
    pub authored_at: String,
    pub commit_sha: String,
    /// What the commit says, when the history was read for it (V0.14.72).
    pub message: Option<String>,
}

/// The stored state of one repository file after a sync wrote it.
#[derive(Debug, Clone)]
pub struct RepoFileWrite {
    pub path: String,
    pub title: String,
    pub artifact_type: ArtifactType,
    pub language: Option<String>,
    pub mime_type: Option<String>,
    pub content_hash: String,
    pub size_bytes: i64,
    pub blob_sha: String,
    pub commit_sha: String,
    pub metadata: Value,
}

const SOURCE_COLUMNS: &str = "id, workspace_id, type AS source_type, name, root_uri, \
    last_indexed_at, status, metadata_json, created_at, updated_at";

impl StorageEngine {
    /// Creates a repository source. A workspace connects a repository root
    /// once; connecting it again is refused instead of returning the existing
    /// source, so the caller can say so.
    /// Whether a repository is connected with this branch; each branch of one is followed as a source of its own
    /// (V0.14.133). No branch is the one HEAD points at.
    pub async fn repo_branch_connected(
        &self,
        workspace_id: &str,
        root_path: &str,
        branch: Option<&str>,
    ) -> Result<bool> {
        let kept: Vec<String> = self
            .db
            .read("SELECT metadata_json FROM sources WHERE workspace_id = ?1 AND type = ?2 AND root_uri = ?3")
            .bind(workspace_id)
            .bind(source_type_to_db(&SourceType::GitRepo))
            .bind(root_path)
            .scalar_all()
            .await?;
        Ok(kept.iter().any(|metadata| {
            let metadata: Value = serde_json::from_str(metadata).unwrap_or_default();
            metadata["settings"]["branch"].as_str() == branch
        }))
    }

    pub async fn create_repo_source(
        &self,
        workspace_id: &str,
        name: &str,
        root_path: &str,
        metadata: &Value,
    ) -> Result<Source> {
        if self
            .repo_branch_connected(workspace_id, root_path, metadata["settings"]["branch"].as_str())
            .await?
        {
            repomemo_domain::bail_conflict!("This branch of the repository is already connected to the workspace.");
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
            .bind(source_type_to_db(&SourceType::GitRepo))
            .bind(name)
            .bind(root_path)
            .bind(serde_json::to_string(metadata)?)
            .bind(&now)
            .execute()
            .await?;
        self.get_source(&id).await
    }

    pub async fn get_source(&self, source_id: &str) -> Result<Source> {
        let row = self
            .db
            .read(format!("SELECT {SOURCE_COLUMNS} FROM sources WHERE id = ?1"))
            .bind(source_id)
            .fetch_optional_as::<SourceRow>()
            .await?;
        match row {
            Some(row) => Ok(Source::from(row)),
            None => repomemo_domain::bail_not_found!("Source was not found."),
        }
    }

    /// Sources of one type, oldest first, in one workspace or in all of them.
    pub async fn list_sources_of_type(
        &self,
        workspace_id: Option<&str>,
        source_type: SourceType,
    ) -> Result<Vec<Source>> {
        let rows = self.db.read(format!(
            "SELECT {SOURCE_COLUMNS} FROM sources WHERE (CAST(?1 AS TEXT) IS NULL OR workspace_id = ?1) AND type = ?2 ORDER BY created_at ASC, id"
        ))
        .bind(workspace_id)
        .bind(source_type_to_db(&source_type))
        .fetch_all_as::<SourceRow>()
        .await?;
        Ok(rows.into_iter().map(Source::from).collect())
    }

    pub async fn update_source(
        &self,
        source_id: &str,
        name: &str,
        status: &str,
        metadata: &Value,
        indexed: bool,
    ) -> Result<Source> {
        let now = Utc::now().to_rfc3339();
        self.db
            .write(
                r#"
            UPDATE sources
            SET name = ?2, status = ?3, metadata_json = ?4, updated_at = ?5,
                last_indexed_at = CASE WHEN ?6 = 1 THEN ?5 ELSE last_indexed_at END
            WHERE id = ?1
            "#,
            )
            .bind(source_id)
            .bind(name)
            .bind(status)
            .bind(serde_json::to_string(metadata)?)
            .bind(&now)
            .bind(indexed)
            .execute()
            .await?;
        self.get_source(source_id).await
    }

    /// As [`Self::update_source`], unless the source has changed since `seen` was read; answers whether it was saved.
    pub async fn update_source_unchanged(
        &self,
        seen: &Source,
        name: &str,
        status: &str,
        metadata: &Value,
        indexed: bool,
    ) -> Result<bool> {
        let saved = self
            .db
            .write(
                r#"
            UPDATE sources
            SET name = ?2, status = ?3, metadata_json = ?4, updated_at = ?5,
                last_indexed_at = CASE WHEN ?6 = 1 THEN ?5 ELSE last_indexed_at END
            WHERE id = ?1 AND updated_at = ?7
            "#,
            )
            .bind(&seen.id)
            .bind(name)
            .bind(status)
            .bind(serde_json::to_string(metadata)?)
            .bind(Utc::now().to_rfc3339())
            .bind(indexed)
            .bind(&seen.updated_at)
            .execute()
            .await?;
        Ok(saved == 1)
    }

    pub async fn set_source_status(&self, source_id: &str, status: &str) -> Result<()> {
        self.db
            .write("UPDATE sources SET status = ?2, updated_at = ?3 WHERE id = ?1")
            .bind(source_id)
            .bind(status)
            .bind(Utc::now().to_rfc3339())
            .execute()
            .await?;
        Ok(())
    }

    /// Deletes a source with all of its artifacts and chunks. Memory cards keep naming what they cited.
    pub async fn delete_source(&self, source_id: &str) -> Result<()> {
        let source = self.get_source(source_id).await?;
        let mut tx = self.db.begin().await?;
        let files = "SELECT id FROM artifacts WHERE source_id = ?2";
        crate::artifacts::drop_links_to_files(&mut tx, &source.workspace_id, files, source_id).await?;
        tx.query("DELETE FROM sources WHERE id = ?1")
            .bind(source_id)
            .execute()
            .await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn list_repo_files(&self, source_id: &str) -> Result<Vec<RepoFileRecord>> {
        let rows = self.db.read(
            "SELECT path, artifact_id, blob_sha, commit_sha, removed_at FROM repo_files WHERE source_id = ?1 ORDER BY path",
        )
        .bind(source_id)
        .fetch_all_as::<(String, String, String, String, Option<String>)>()
        .await?;
        Ok(rows
            .into_iter()
            .map(|(path, artifact_id, blob_sha, commit_sha, removed_at)| RepoFileRecord {
                path,
                artifact_id,
                blob_sha,
                commit_sha,
                removed: removed_at.is_some(),
            })
            .collect())
    }

    /// Stores a file that is new to the repository source as a new artifact.
    /// The content blob must already be stored. Returns the artifact id.
    pub async fn add_repo_file(&self, workspace_id: &str, source_id: &str, file: RepoFileWrite) -> Result<String> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        let mut tx = self.db.begin().await?;
        tx.query(
            r#"
            INSERT INTO artifacts (
              id, workspace_id, source_id, type, title, path, content_hash, mime_type,
              language, size_bytes, created_at, updated_at, metadata_json
            )
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?11, ?12)
            "#,
        )
        .bind(&id)
        .bind(workspace_id)
        .bind(source_id)
        .bind(artifact_type_to_db(&file.artifact_type))
        .bind(&file.title)
        .bind(&file.path)
        .bind(&file.content_hash)
        .bind(&file.mime_type)
        .bind(&file.language)
        .bind(file.size_bytes)
        .bind(&now)
        .bind(serde_json::to_string(&file.metadata)?)
        .execute()
        .await?;
        tx.query(
            r#"
            INSERT INTO repo_files (source_id, path, artifact_id, blob_sha, commit_sha, removed_at, updated_at)
            VALUES (?1, ?2, ?3, ?4, ?5, NULL, ?6)
            "#,
        )
        .bind(source_id)
        .bind(&file.path)
        .bind(&id)
        .bind(&file.blob_sha)
        .bind(&file.commit_sha)
        .bind(&now)
        .execute()
        .await?;
        tx.commit().await?;
        Ok(id)
    }

    /// Points an existing repository artifact at new content and/or a new
    /// path (an edit, a rename, or a file that came back). Changed content, or
    /// `force_reindex`, queues it for re-indexing; a verified file whose content changed is
    /// flagged for review, and a file that came back is made active again.
    pub async fn update_repo_file(
        &self,
        source_id: &str,
        artifact_id: &str,
        previous_path: &str,
        restored: bool,
        force_reindex: bool,
        file: RepoFileWrite,
    ) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        let mut tx = self.db.begin().await?;
        let (workspace_id, previous_hash) = tx
            .query("SELECT workspace_id, content_hash FROM artifacts WHERE id = ?1")
            .bind(artifact_id)
            .fetch_one_as::<(String, String)>()
            .await?;
        let content_changed = previous_hash != file.content_hash;
        let backend = tx.backend();
        let document = dialect::json_text(backend, "metadata_json", "$.document");
        let with_document = dialect::json_put(backend, "?9", "document", &document);

        tx.query(format!(
            r#"
            UPDATE artifacts
            SET type = CASE WHEN kind_set_by IS NOT NULL OR (kind_rule IS NOT NULL AND ?11 = 0) THEN type ELSE ?2 END,
                title = ?3, path = ?4, content_hash = ?5, mime_type = ?6,
                language = ?7, size_bytes = ?8, updated_at = ?10,
                -- A file that is not read again keeps what its properties said.
                metadata_json = CASE
                  WHEN ?11 = 0 AND {document} IS NOT NULL THEN {with_document}
                  ELSE ?9 END,
                indexed_at = CASE WHEN ?11 = 1 THEN NULL ELSE indexed_at END
            WHERE id = ?1
            "#
        ))
        .bind(artifact_id)
        .bind(artifact_type_to_db(&file.artifact_type))
        .bind(&file.title)
        .bind(&file.path)
        .bind(&file.content_hash)
        .bind(&file.mime_type)
        .bind(&file.language)
        .bind(file.size_bytes)
        .bind(serde_json::to_string(&file.metadata)?)
        .bind(&now)
        // A file that came back had its chunks dropped, so it is re-indexed
        // even when its content is the same as before.
        .bind(content_changed || restored || force_reindex)
        .execute()
        .await?;

        if previous_path != file.path {
            tx.query("DELETE FROM repo_files WHERE source_id = ?1 AND path = ?2")
                .bind(source_id)
                .bind(previous_path)
                .execute()
                .await?;
        }
        tx.query(
            r#"
            INSERT INTO repo_files (source_id, path, artifact_id, blob_sha, commit_sha, removed_at, updated_at)
            VALUES (?1, ?2, ?3, ?4, ?5, NULL, ?6)
            ON CONFLICT(source_id, path) DO UPDATE SET
              artifact_id = excluded.artifact_id, blob_sha = excluded.blob_sha,
              commit_sha = excluded.commit_sha, removed_at = NULL, updated_at = excluded.updated_at
            "#,
        )
        .bind(source_id)
        .bind(&file.path)
        .bind(artifact_id)
        .bind(&file.blob_sha)
        .bind(&file.commit_sha)
        .bind(&now)
        .execute()
        .await?;

        let place = history_place(&file.commit_sha);
        if restored {
            set_system_lifecycle(
                &mut tx,
                artifact_id,
                &workspace_id,
                &["outdated"],
                "active",
                &format!("Back in {place}."),
                "repo_file_restored",
                &now,
            )
            .await?;
        } else if content_changed {
            set_system_lifecycle(
                &mut tx,
                artifact_id,
                &workspace_id,
                &["verified"],
                "needs_review",
                &format!("Changed in {place}; it was verified before the change."),
                "repo_file_changed",
                &now,
            )
            .await?;
        }
        tx.commit().await?;
        // A renamed file is found by its new name at once, even when it is not read again.
        self.refresh_search_context(&[artifact_id.to_owned()]).await
    }

    /// Marks a file that left the repository tree. The artifact is kept for
    /// the comments and memory cards that point at it, but its chunks are
    /// dropped so search and Ask stop returning code that no longer exists.
    pub async fn remove_repo_file(&self, source_id: &str, path: &str, commit_sha: &str) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        let mut tx = self.db.begin().await?;
        let Some((artifact_id, workspace_id)) = tx
            .query(
                r#"
            SELECT repo_files.artifact_id, artifacts.workspace_id
            FROM repo_files JOIN artifacts ON artifacts.id = repo_files.artifact_id
            WHERE repo_files.source_id = ?1 AND repo_files.path = ?2
            "#,
            )
            .bind(source_id)
            .bind(path)
            .fetch_optional_as::<(String, String)>()
            .await?
        else {
            return Ok(());
        };
        tx.query(
            "UPDATE repo_files SET removed_at = ?3, commit_sha = ?4, updated_at = ?3 WHERE source_id = ?1 AND path = ?2",
        )
        .bind(source_id)
        .bind(path)
        .bind(&now)
        .bind(commit_sha)
        .execute()
        .await?;
        tx.query("DELETE FROM chunks WHERE artifact_id = ?1")
            .bind(&artifact_id)
            .execute()
            .await?;
        tx.query("DELETE FROM symbols WHERE artifact_id = ?1")
            .bind(&artifact_id)
            .execute()
            .await?;
        tx.query("DELETE FROM artifact_tables WHERE artifact_id = ?1")
            .bind(&artifact_id)
            .execute()
            .await?;
        tx.query("DELETE FROM artifact_index_failures WHERE artifact_id = ?1")
            .bind(&artifact_id)
            .execute()
            .await?;
        // Leave it out of pending indexing, so an indexer upgrade does not
        // bring the chunks back.
        tx.query("UPDATE artifacts SET indexed_at = COALESCE(indexed_at, ?2) WHERE id = ?1")
            .bind(&artifact_id)
            .bind(&now)
            .execute()
            .await?;
        let place = history_place(commit_sha);
        set_system_lifecycle(
            &mut tx,
            &artifact_id,
            &workspace_id,
            &["active", "needs_review", "verified"],
            "outdated",
            &format!("Removed from {place}."),
            "repo_file_removed",
            &now,
        )
        .await?;
        tx.commit().await?;
        // Its passages are gone: derived results must not keep counting them.
        self.vector_changes.touch(&workspace_id, [artifact_id.as_str()]);
        Ok(())
    }

    /// Files of a repository source still in its tree that need (re)indexing.
    pub async fn list_repo_artifacts_needing_index(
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
            FROM repo_files
            JOIN artifacts ON artifacts.id = repo_files.artifact_id
            JOIN sources ON sources.id = artifacts.source_id
            WHERE repo_files.source_id = ?1
              AND repo_files.removed_at IS NULL
              AND (artifacts.indexed_at IS NULL OR artifacts.index_version < ?2)
            ORDER BY repo_files.path ASC
            "#,
            )
            .bind(source_id)
            .bind(current_index_version)
            .fetch_all_as::<ArtifactSummaryRow>()
            .await?;
        Ok(rows.into_iter().map(ArtifactSummary::from).collect())
    }

    /// `source id -> (files in the tree, of which indexed)` for a workspace.
    pub async fn repo_source_file_counts(&self, workspace_id: &str) -> Result<HashMap<String, (i64, i64)>> {
        let rows = self
            .db
            .read(
                r#"
            SELECT repo_files.source_id,
                   COUNT(*) AS files,
                   SUM(CASE WHEN artifacts.indexed_at IS NOT NULL THEN 1 ELSE 0 END) AS indexed
            FROM repo_files JOIN artifacts ON artifacts.id = repo_files.artifact_id
            WHERE artifacts.workspace_id = ?1 AND repo_files.removed_at IS NULL
            GROUP BY repo_files.source_id
            "#,
            )
            .bind(workspace_id)
            .fetch_all_as::<(String, i64, i64)>()
            .await?;
        Ok(rows
            .into_iter()
            .map(|(source_id, files, indexed)| (source_id, (files, indexed)))
            .collect())
    }

    /// The files of a repository source currently in its tree, by path.
    /// The repository and path a repository file's artifact stands for.
    pub async fn repo_file_of_artifact(&self, artifact_id: &str) -> Result<Option<(String, String)>> {
        Ok(self
            .db
            .read("SELECT source_id, path FROM repo_files WHERE artifact_id = ?1")
            .bind(artifact_id)
            .fetch_optional_as::<(String, String)>()
            .await?)
    }

    /// Records who last changed each file, on the file's row and in its
    /// artifact's metadata (so its page and search results show it). Rows that
    /// already say so are left alone. Returns how many changed.
    pub async fn set_repo_file_last_changes(&self, source_id: &str, changes: &[RepoLastChange]) -> Result<usize> {
        if changes.is_empty() {
            return Ok(0);
        }
        let mut tx = self.db.begin().await?;
        let mut changed = 0;
        let metadata = [
            ("last_author", "?1"),
            ("last_changed_at", "?2"),
            ("last_change_commit", "?3"),
            ("last_change_message", "?6"),
        ]
        .into_iter()
        .fold("metadata_json".to_owned(), |object, (key, value)| {
            dialect::json_put(tx.backend(), &object, key, value)
        });
        for change in changes {
            let updated = tx
                .query(
                    r#"UPDATE repo_files SET last_author = ?1, last_authored_at = ?2, last_change_commit = ?3
                   WHERE source_id = ?4 AND path = ?5 AND removed_at IS NULL
                     AND COALESCE(last_change_commit, '') != ?3"#,
                )
                .bind(&change.author_name)
                .bind(&change.authored_at)
                .bind(&change.commit_sha)
                .bind(source_id)
                .bind(&change.path)
                .execute()
                .await?;
            if updated == 0 && change.message.is_none() {
                continue;
            }
            changed += updated.min(1) as usize;
            tx.query(format!(
                r#"UPDATE artifacts SET metadata_json = {metadata}
                   WHERE id = (SELECT artifact_id FROM repo_files WHERE source_id = ?4 AND path = ?5)"#
            ))
            .bind(serde_json::to_string(&change.author_name)?)
            .bind(serde_json::to_string(&change.authored_at)?)
            .bind(serde_json::to_string(&change.commit_sha)?)
            .bind(source_id)
            .bind(&change.path)
            .bind(serde_json::to_string(&change.message)?)
            .execute()
            .await?;
        }
        tx.commit().await?;
        Ok(changed)
    }

    /// The owners `CODEOWNERS` named for a file the last time its repository was synced (V0.3.15); none for a
    /// file that has none, and for one that is not a repository's.
    pub async fn artifact_code_owners(&self, artifact_id: &str) -> Result<Vec<String>> {
        let raw = self
            .db
            .read(format!(
                "SELECT {} FROM artifacts WHERE id = ?1",
                dialect::json_text(self.db.backend(), "metadata_json", "$.code_owners")
            ))
            .bind(artifact_id)
            .scalar_optional::<Option<String>>()
            .await?
            .flatten();
        Ok(raw
            .and_then(|text| serde_json::from_str::<Vec<String>>(&text).ok())
            .unwrap_or_default())
    }

    /// Records which owners `CODEOWNERS` names for each file, in its
    /// artifact's metadata (`code_owners`). Rows that already say so are left
    /// alone. Returns how many changed.
    pub async fn set_repo_file_code_owners(&self, source_id: &str, owners: &[(String, Vec<String>)]) -> Result<usize> {
        if owners.is_empty() {
            return Ok(0);
        }
        let mut tx = self.db.begin().await?;
        let mut changed = 0;
        let backend = tx.backend();
        let (held, with_owners) = (
            dialect::json_text(backend, "metadata_json", "$.code_owners"),
            dialect::json_put(backend, "metadata_json", "code_owners", "?1"),
        );
        // PostgreSQL gives a list back in its own spacing, so what it is compared with is written the same way.
        let wanted = match backend {
            dialect::Backend::Sqlite => "?1",
            dialect::Backend::Postgres => "?1::jsonb::text",
        };
        for (path, names) in owners {
            let value = serde_json::to_string(names)?;
            changed += tx
                .query(format!(
                    r#"UPDATE artifacts SET metadata_json = {with_owners}
                   WHERE id = (SELECT artifact_id FROM repo_files
                               WHERE source_id = ?2 AND path = ?3 AND removed_at IS NULL)
                     AND COALESCE({held}, '[]') != {wanted}"#
                ))
                .bind(value)
                .bind(source_id)
                .bind(path)
                .execute()
                .await? as usize;
        }
        tx.commit().await?;
        Ok(changed)
    }

    /// Forgets every file's owners (the repository has no `CODEOWNERS`).
    pub async fn clear_repo_file_code_owners(&self, source_id: &str) -> Result<u64> {
        let backend = self.db.backend();
        Ok(self
            .db
            .write(format!(
                r#"UPDATE artifacts SET metadata_json = {}
               WHERE id IN (SELECT artifact_id FROM repo_files WHERE source_id = ?1) AND {} IS NOT NULL"#,
                dialect::json_drop(backend, "metadata_json", "code_owners"),
                dialect::json_text(backend, "metadata_json", "$.code_owners")
            ))
            .bind(source_id)
            .execute()
            .await?)
    }

    pub async fn list_repo_file_entries(&self, source_id: &str) -> Result<Vec<RepoFile>> {
        let rows = self
            .db
            .read(
                r#"
            SELECT repo_files.path, repo_files.artifact_id, repo_files.commit_sha,
                   repo_files.last_author, repo_files.last_authored_at, repo_files.last_change_commit,
                   artifacts.type AS artifact_type, artifacts.language, artifacts.size_bytes,
                   artifacts.indexed_at, failures.message AS failure
            FROM repo_files
            JOIN artifacts ON artifacts.id = repo_files.artifact_id
            LEFT JOIN artifact_index_failures failures ON failures.artifact_id = artifacts.id
            WHERE repo_files.source_id = ?1 AND repo_files.removed_at IS NULL
            ORDER BY repo_files.path ASC
            "#,
            )
            .bind(source_id)
            .fetch_all()
            .await?;
        Ok(rows
            .into_iter()
            .map(|row| {
                let indexed = row.get::<Option<String>>(9)?.is_some();
                Ok(RepoFile {
                    path: row.get(0)?,
                    artifact_id: row.get(1)?,
                    commit_sha: row.get(2)?,
                    last_author: row.get(3)?,
                    last_changed_at: row.get(4)?,
                    last_change_commit: row.get(5)?,
                    artifact_type: artifact_type_from_db(&row.get::<String>(6)?),
                    language: row.get(7)?,
                    size_bytes: row.get(8)?,
                    index_failure: if indexed { None } else { row.get(10)? },
                    indexed,
                })
            })
            .collect::<Result<_, sqlx::Error>>()?)
    }

    /// `artifact id -> repository source id` for every repository file of a
    /// workspace, including files that left their repository.
    /// The repository of each of these artifacts that belongs to one (a page's
    /// worth, not the workspace's).
    pub async fn repo_artifact_sources_for(&self, artifact_ids: &[String]) -> Result<HashMap<String, String>> {
        let wanted = dialect::json_items(self.db.backend(), "?1", "$");
        let rows = self
            .db
            .read(format!(
                "SELECT artifact_id, source_id FROM repo_files WHERE artifact_id IN (SELECT value FROM {wanted})"
            ))
            .bind(serde_json::to_string(artifact_ids)?)
            .fetch_all_as::<(String, String)>()
            .await?;
        Ok(rows.into_iter().collect())
    }

    pub async fn repo_artifact_sources(&self, workspace_id: &str) -> Result<HashMap<String, String>> {
        let rows = self
            .db
            .read(
                r#"
            SELECT repo_files.artifact_id, repo_files.source_id
            FROM repo_files JOIN sources ON sources.id = repo_files.source_id
            WHERE sources.workspace_id = ?1
            "#,
            )
            .bind(workspace_id)
            .fetch_all_as::<(String, String)>()
            .await?;
        Ok(rows.into_iter().collect())
    }

    /// Writes the artifact that stands for a whole repository: created on
    /// the first sync, then updated in place so its comments, lifecycle and
    /// memory links stay attached. New content is queued for indexing. The
    /// content blob must already be stored. Returns the artifact id.
    #[expect(clippy::too_many_arguments, reason = "CPLX-4: the columns of the row")]
    pub async fn write_repo_overview_artifact(
        &self,
        workspace_id: &str,
        source_id: &str,
        existing_id: Option<&str>,
        title: &str,
        path: &str,
        content_hash: &str,
        size_bytes: i64,
        metadata: &Value,
    ) -> Result<String> {
        let now = Utc::now().to_rfc3339();
        let metadata_json = serde_json::to_string(metadata)?;
        if let Some(id) = existing_id {
            let updated = self
                .db
                .write(
                    r#"
                UPDATE artifacts
                SET title = ?2, path = ?3, metadata_json = ?6, updated_at = ?7, size_bytes = ?5,
                    indexed_at = CASE WHEN content_hash = ?4 THEN indexed_at ELSE NULL END,
                    content_hash = ?4
                WHERE id = ?1 AND source_id = ?8 AND type = 'repository'
                "#,
                )
                .bind(id)
                .bind(title)
                .bind(path)
                .bind(content_hash)
                .bind(size_bytes)
                .bind(&metadata_json)
                .bind(&now)
                .bind(source_id)
                .execute()
                .await?;
            if updated > 0 {
                return Ok(id.to_owned());
            }
        }
        let id = Uuid::new_v4().to_string();
        self.db
            .write(
                r#"
            INSERT INTO artifacts (
              id, workspace_id, source_id, type, title, path, content_hash, mime_type,
              language, size_bytes, created_at, updated_at, metadata_json
            )
            VALUES (?1, ?2, ?3, 'repository', ?4, ?5, ?6, 'text/markdown', 'Markdown', ?7, ?8, ?8, ?9)
            "#,
            )
            .bind(&id)
            .bind(workspace_id)
            .bind(source_id)
            .bind(title)
            .bind(path)
            .bind(content_hash)
            .bind(size_bytes)
            .bind(&now)
            .bind(&metadata_json)
            .execute()
            .await?;
        Ok(id)
    }

    /// The name of the repository an artifact comes from, if it is one of a
    /// repository's files or the item that stands for the repository.
    pub async fn repo_name_for_artifact(&self, artifact_id: &str) -> Result<Option<String>> {
        Ok(self
            .db
            .read(
                r#"
            SELECT sources.name FROM artifacts JOIN sources ON sources.id = artifacts.source_id
            WHERE artifacts.id = ?1 AND sources.type = 'git_repo'
            "#,
            )
            .bind(artifact_id)
            .scalar_optional::<String>()
            .await?)
    }

    /// The most recent job of a kind for a source.
    pub async fn latest_source_job(&self, source_id: &str, kind: &str) -> Result<Option<IndexingJobStatus>> {
        let row = self.db.read(
            r#"
            SELECT id, workspace_id, source_id, kind, status, stage, progress_current,
                   progress_total, error_message, cancel_requested, created_at, updated_at, attempts, next_attempt_at, artifact_id
            FROM indexing_jobs
            WHERE source_id = ?1 AND kind = ?2
            ORDER BY created_at DESC, id DESC
            LIMIT 1
            "#,
        )
        .bind(source_id)
        .bind(kind)
        .fetch_optional_as::<IndexingJobRow>()
        .await?;
        Ok(row.map(IndexingJobStatus::from))
    }

    /// Marks jobs of a kind left running by a stopped process as failed.
    pub async fn fail_interrupted_jobs(&self, kind: &str, message: &str) -> Result<u64> {
        let result = self.db.write(
            "UPDATE indexing_jobs SET status = 'failed', stage = 'failed', error_message = ?2, updated_at = ?3 WHERE kind = ?1 AND status = 'running'",
        )
        .bind(kind)
        .bind(message)
        .bind(Utc::now().to_rfc3339())
        .execute()
        .await?;
        Ok(result)
    }

    pub async fn set_job_progress_total(&self, job_id: &str, total: i64) -> Result<()> {
        self.db
            .write("UPDATE indexing_jobs SET progress_total = ?2 WHERE id = ?1")
            .bind(job_id)
            .bind(total)
            .execute()
            .await?;
        Ok(())
    }
}

/// SQL that is true of a source that is a linked folder: figures count these apart from repositories.
pub(crate) fn is_linked_folder(backend: dialect::Backend) -> String {
    // SQLite answers 1 for a JSON `true`, PostgreSQL the word.
    let flag = dialect::json_text(backend, "metadata_json", "$.folder");
    format!("COALESCE(CAST({flag} AS TEXT), '') IN ('1', 'true')")
}

/// Where a file's history says a sync found the change. A linked folder's files carry no commit.
fn history_place(commit_sha: &str) -> String {
    match &commit_sha[..commit_sha.len().min(10)] {
        "" => "the linked folder".to_owned(),
        commit => format!("the repository at commit {commit}"),
    }
}

/// Changes a file's lifecycle on behalf of a repository sync (no user acts),
/// but only from one of the `from` statuses, so a reviewer's decision is not
/// overwritten. Files without a lifecycle row count as active.
#[expect(
    clippy::too_many_arguments,
    reason = "CPLX-4: the change and the history line it writes"
)]
pub(super) async fn set_system_lifecycle(
    tx: &mut db::Tx,
    artifact_id: &str,
    workspace_id: &str,
    from: &[&str],
    to: &str,
    note: &str,
    action: &str,
    now: &str,
) -> Result<()> {
    let current = tx
        .query("SELECT status FROM artifact_lifecycle WHERE artifact_id = ?1")
        .bind(artifact_id)
        .scalar_optional::<String>()
        .await?
        .unwrap_or_else(|| "active".to_owned());
    if !from.contains(&current.as_str()) || current == to {
        return Ok(());
    }
    tx.query(
        r#"
        INSERT INTO artifact_lifecycle (
          artifact_id, workspace_id, status, owner_user_id, review_note,
          reviewed_by_user_id, reviewed_at, superseded_by_artifact_id, created_at, updated_at
        ) VALUES (?1, ?2, ?3, NULL, ?4, NULL, ?5, NULL, ?5, ?5)
        ON CONFLICT(artifact_id) DO UPDATE SET
          status = excluded.status, review_note = excluded.review_note,
          reviewed_by_user_id = NULL, reviewed_at = excluded.reviewed_at,
          updated_at = excluded.updated_at
        "#,
    )
    .bind(artifact_id)
    .bind(workspace_id)
    .bind(to)
    .bind(note)
    .bind(now)
    .execute()
    .await?;
    tx.query(
        "INSERT INTO artifact_lifecycle_events (id, artifact_id, actor_user_id, action, detail, created_at) VALUES (?1, ?2, NULL, ?3, ?4, ?5)",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(artifact_id)
    .bind(action)
    .bind(note)
    .bind(now)
    .execute()
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A file of the repository at `commit`, whose content is `content`.
    fn file(path: &str, content: &str, commit: &str) -> RepoFileWrite {
        RepoFileWrite {
            path: path.to_owned(),
            title: path.to_owned(),
            artifact_type: ArtifactType::CodeFile,
            language: Some("Rust".to_owned()),
            mime_type: None,
            content_hash: StorageEngine::content_hash(content.as_bytes()),
            size_bytes: 4,
            blob_sha: content.to_owned(),
            commit_sha: commit.to_owned(),
            metadata: serde_json::json!({ "from": commit }),
        }
    }

    async fn state(storage: &StorageEngine, artifact: &str) -> Option<String> {
        storage
            .db
            .read("SELECT status FROM artifact_lifecycle WHERE artifact_id = ?1")
            .bind(artifact)
            .scalar_optional()
            .await
            .unwrap()
    }

    crate::tests_postgres::on_both! {
        async fn a_repository_is_connected_followed_and_removed(storage) {
            let workspace = storage.create_workspace("Code").await.unwrap().id;
            let none = serde_json::json!({});
            let source = storage.create_repo_source(&workspace, "app", "/code/app", &none).await.unwrap().id;
            assert!(storage.create_repo_source(&workspace, "app", "/code/app", &none).await.is_err());
            for content in ["one", "two", "three"] {
                let hash = StorageEngine::content_hash(content.as_bytes());
                storage.store_blob(&hash, content.as_bytes(), None).await.unwrap();
            }
            let main = storage.add_repo_file(&workspace, &source, file("main.rs", "one", "c1")).await.unwrap();
            let lib = storage.add_repo_file(&workspace, &source, file("lib.rs", "two", "c1")).await.unwrap();
            let both = [main.clone(), lib.clone()];
            assert_eq!(storage.repo_artifact_sources_for(&both).await.unwrap().len(), 2);
            assert_eq!(storage.repo_artifact_sources(&workspace).await.unwrap()[&main], source);
            assert_eq!(
                storage.repo_file_of_artifact(&main).await.unwrap(),
                Some((source.clone(), "main.rs".to_owned()))
            );
            assert_eq!(storage.repo_name_for_artifact(&main).await.unwrap().as_deref(), Some("app"));
            assert_eq!(storage.list_repo_artifacts_needing_index(&source, 1).await.unwrap().len(), 2);

            // Who changed a file last, and who owns it: written once, then left alone.
            let change = RepoLastChange {
                path: "main.rs".to_owned(),
                author_name: "Ada \"A\" L".to_owned(),
                authored_at: "2026-12-01".to_owned(),
                commit_sha: "c1".to_owned(),
                message: Some("Say \"hello\"".to_owned()),
            };
            assert_eq!(storage.set_repo_file_last_changes(&source, std::slice::from_ref(&change)).await.unwrap(), 1);
            assert_eq!(storage.set_repo_file_last_changes(&source, &[change]).await.unwrap(), 0);
            let owners = [("main.rs".to_owned(), vec!["@ada".to_owned(), "@grace".to_owned()])];
            assert_eq!(storage.set_repo_file_code_owners(&source, &owners).await.unwrap(), 1);
            assert_eq!(storage.set_repo_file_code_owners(&source, &owners).await.unwrap(), 0);
            assert_eq!(storage.artifact_code_owners(&main).await.unwrap(), ["@ada", "@grace"]);
            let metadata = storage.get_artifact(&main).await.unwrap().metadata;
            assert_eq!(metadata["last_author"], "Ada \"A\" L");
            assert_eq!(metadata["last_change_message"], "Say \"hello\"");
            assert_eq!(metadata["from"], "c1");
            assert_eq!(storage.clear_repo_file_code_owners(&source).await.unwrap(), 1);
            assert!(storage.artifact_code_owners(&main).await.unwrap().is_empty());

            // A renamed file that is not read again keeps what its properties said; one with new content does not.
            let facts = repomemo_domain::DocumentFacts { title: Some("Main".to_owned()), ..Default::default() };
            storage.set_document_facts(&main, Some(&facts)).await.unwrap();
            storage.update_repo_file(&source, &main, "main.rs", false, false, file("app.rs", "one", "c2")).await.unwrap();
            let metadata = storage.get_artifact(&main).await.unwrap().metadata;
            assert_eq!((&metadata["from"], &metadata["document"]["title"]), (&"c2".into(), &"Main".into()));
            storage.db.write("INSERT INTO artifact_lifecycle (artifact_id, workspace_id, status, created_at, updated_at) VALUES (?1, ?2, 'verified', '', '')")
                .bind(&main).bind(&workspace).execute().await.unwrap();
            storage.update_repo_file(&source, &main, "app.rs", false, false, file("app.rs", "three", "c3")).await.unwrap();
            assert!(storage.get_artifact(&main).await.unwrap().metadata.get("document").is_none());
            assert_eq!(state(storage, &main).await.as_deref(), Some("needs_review"));

            // A file that leaves the tree is kept, out of date, until it comes back.
            storage.remove_repo_file(&source, "lib.rs", "c4").await.unwrap();
            assert_eq!(state(storage, &lib).await.as_deref(), Some("outdated"));
            let files = storage.list_repo_files(&source).await.unwrap();
            assert_eq!(
                files.iter().map(|file| (file.path.as_str(), file.removed)).collect::<Vec<_>>(),
                [("app.rs", false), ("lib.rs", true)]
            );
            assert_eq!(storage.repo_source_file_counts(&workspace).await.unwrap()[&source], (1, 0));
            let entries = storage.list_repo_file_entries(&source).await.unwrap();
            assert_eq!((entries.len(), entries[0].indexed, entries[0].last_author.as_deref()), (1, false, None));
            storage.update_repo_file(&source, &lib, "lib.rs", true, false, file("lib.rs", "two", "c5")).await.unwrap();
            assert_eq!(state(storage, &lib).await.as_deref(), Some("active"));

            // The item that stands for the repository is written once and then updated in place.
            let hash = StorageEngine::content_hash(b"one");
            let overview = storage
                .write_repo_overview_artifact(&workspace, &source, None, "app", "app", &hash, 4, &none)
                .await
                .unwrap();
            let again = storage
                .write_repo_overview_artifact(&workspace, &source, Some(&overview), "app 2", "app", &hash, 4, &none)
                .await
                .unwrap();
            assert_eq!(overview, again);

            // The source itself, its jobs and its removal.
            let updated = storage.update_source(&source, "App", "ready", &none, true).await.unwrap();
            assert!(updated.last_indexed_at.is_some());
            let kept = storage.update_source(&source, "App", "ready", &none, false).await.unwrap();
            assert_eq!(kept.last_indexed_at, updated.last_indexed_at);
            storage.set_source_status(&source, "syncing").await.unwrap();
            assert_eq!(storage.list_sources_of_type(None, SourceType::GitRepo).await.unwrap()[0].status, "syncing");
            assert!(storage.list_sources_of_type(Some("elsewhere"), SourceType::GitRepo).await.unwrap().is_empty());
            storage.db.write("INSERT INTO indexing_jobs (id, workspace_id, source_id, kind, status, stage, created_at, updated_at) VALUES ('job', ?1, ?2, 'sync', 'running', 'reading', '', '')")
                .bind(&workspace).bind(&source).execute().await.unwrap();
            storage.set_job_progress_total("job", 5).await.unwrap();
            assert_eq!(storage.fail_interrupted_jobs("sync", "stopped").await.unwrap(), 1);
            let job = storage.latest_source_job(&source, "sync").await.unwrap().unwrap();
            assert_eq!((job.progress_total, job.error_message.as_deref()), (Some(5), Some("stopped")));
            storage.delete_source(&source).await.unwrap();
            assert!(storage.get_source(&source).await.is_err());
            assert!(storage.list_artifacts(&workspace).await.unwrap().is_empty());
        }
    }
}
