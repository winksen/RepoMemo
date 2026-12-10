//! Storage for git repository sources: the sources themselves and the
//! `repo_files` table that maps each tracked path to the artifact holding it.

use std::collections::HashMap;

use anyhow::Result;
use chrono::Utc;
use repomemo_domain::{ArtifactSummary, ArtifactType, IndexingJobStatus, RepoFile, Source, SourceType};
use serde_json::Value;
use sqlx::{QueryBuilder, Row, Sqlite};
use uuid::Uuid;

use super::{
    artifact_type_from_db, artifact_type_to_db, source_type_to_db, ArtifactSummaryRow, IndexingJobRow, SourceRow,
    StorageEngine,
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
    pub async fn create_repo_source(
        &self,
        workspace_id: &str,
        name: &str,
        root_path: &str,
        metadata: &Value,
    ) -> Result<Source> {
        let existing = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM sources WHERE workspace_id = ?1 AND type = ?2 AND root_uri = ?3",
        )
        .bind(workspace_id)
        .bind(source_type_to_db(&SourceType::GitRepo))
        .bind(root_path)
        .fetch_one(self.reader())
        .await?;
        if existing > 0 {
            repomemo_domain::bail_conflict!("This repository is already connected to the workspace.");
        }

        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        sqlx::query(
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
        .execute(self.db.writer())
        .await?;
        self.get_source(&id).await
    }

    pub async fn get_source(&self, source_id: &str) -> Result<Source> {
        let row = sqlx::query_as::<_, SourceRow>(sqlx::AssertSqlSafe(format!(
            "SELECT {SOURCE_COLUMNS} FROM sources WHERE id = ?1"
        )))
        .bind(source_id)
        .fetch_optional(self.reader())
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
        let rows = sqlx::query_as::<_, SourceRow>(sqlx::AssertSqlSafe(format!(
            "SELECT {SOURCE_COLUMNS} FROM sources WHERE (?1 IS NULL OR workspace_id = ?1) AND type = ?2 ORDER BY created_at ASC"
        )))
        .bind(workspace_id)
        .bind(source_type_to_db(&source_type))
        .fetch_all(self.reader())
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
        sqlx::query(
            r#"
            UPDATE sources
            SET name = ?2, status = ?3, metadata_json = ?4, updated_at = ?5,
                last_indexed_at = CASE WHEN ?6 THEN ?5 ELSE last_indexed_at END
            WHERE id = ?1
            "#,
        )
        .bind(source_id)
        .bind(name)
        .bind(status)
        .bind(serde_json::to_string(metadata)?)
        .bind(&now)
        .bind(indexed)
        .execute(self.db.writer())
        .await?;
        self.get_source(source_id).await
    }

    pub async fn set_source_status(&self, source_id: &str, status: &str) -> Result<()> {
        sqlx::query("UPDATE sources SET status = ?2, updated_at = ?3 WHERE id = ?1")
            .bind(source_id)
            .bind(status)
            .bind(Utc::now().to_rfc3339())
            .execute(self.db.writer())
            .await?;
        Ok(())
    }

    /// Deletes a source with all of its artifacts, chunks and memory links.
    pub async fn delete_source(&self, source_id: &str) -> Result<()> {
        let source = self.get_source(source_id).await?;
        let mut tx = self.db.writer().begin().await?;
        sqlx::query(
            r#"
            DELETE FROM links
            WHERE workspace_id = ?1
              AND (to_id IN (SELECT id FROM artifacts WHERE source_id = ?2)
                OR (to_type = 'chunk' AND to_id IN (
                  SELECT chunks.id FROM chunks JOIN artifacts ON artifacts.id = chunks.artifact_id
                  WHERE artifacts.source_id = ?2)))
            "#,
        )
        .bind(&source.workspace_id)
        .bind(source_id)
        .execute(&mut *tx)
        .await?;
        sqlx::query("DELETE FROM sources WHERE id = ?1")
            .bind(source_id)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn list_repo_files(&self, source_id: &str) -> Result<Vec<RepoFileRecord>> {
        let rows = sqlx::query(
            "SELECT path, artifact_id, blob_sha, commit_sha, removed_at FROM repo_files WHERE source_id = ?1",
        )
        .bind(source_id)
        .fetch_all(self.reader())
        .await?;
        Ok(rows
            .into_iter()
            .map(|row| RepoFileRecord {
                path: row.get("path"),
                artifact_id: row.get("artifact_id"),
                blob_sha: row.get("blob_sha"),
                commit_sha: row.get("commit_sha"),
                removed: row.get::<Option<String>, _>("removed_at").is_some(),
            })
            .collect())
    }

    /// Stores a file that is new to the repository source as a new artifact.
    /// The content blob must already be stored. Returns the artifact id.
    pub async fn add_repo_file(&self, workspace_id: &str, source_id: &str, file: RepoFileWrite) -> Result<String> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        let mut tx = self.db.writer().begin().await?;
        sqlx::query(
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
        .execute(&mut *tx)
        .await?;
        sqlx::query(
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
        .execute(&mut *tx)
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
        let mut tx = self.db.writer().begin().await?;
        let (workspace_id, previous_hash) =
            sqlx::query_as::<_, (String, String)>("SELECT workspace_id, content_hash FROM artifacts WHERE id = ?1")
                .bind(artifact_id)
                .fetch_one(&mut *tx)
                .await?;
        let content_changed = previous_hash != file.content_hash;

        sqlx::query(
            r#"
            UPDATE artifacts
            SET type = CASE WHEN kind_set_by IS NOT NULL OR (kind_rule IS NOT NULL AND NOT ?11) THEN type ELSE ?2 END,
                title = ?3, path = ?4, content_hash = ?5, mime_type = ?6,
                language = ?7, size_bytes = ?8, updated_at = ?10,
                -- A file that is not read again keeps what its properties said.
                metadata_json = CASE
                  WHEN NOT ?11 AND json_extract(metadata_json, '$.document') IS NOT NULL
                  THEN json_set(?9, '$.document', json(json_extract(metadata_json, '$.document')))
                  ELSE ?9 END,
                indexed_at = CASE WHEN ?11 THEN NULL ELSE indexed_at END
            WHERE id = ?1
            "#,
        )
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
        .execute(&mut *tx)
        .await?;

        if previous_path != file.path {
            sqlx::query("DELETE FROM repo_files WHERE source_id = ?1 AND path = ?2")
                .bind(source_id)
                .bind(previous_path)
                .execute(&mut *tx)
                .await?;
        }
        sqlx::query(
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
        .execute(&mut *tx)
        .await?;

        let short_commit = &file.commit_sha[..file.commit_sha.len().min(10)];
        if restored {
            set_system_lifecycle(
                &mut tx,
                artifact_id,
                &workspace_id,
                &["outdated"],
                "active",
                &format!("Back in the repository at commit {short_commit}."),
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
                &format!("Changed in the repository at commit {short_commit}; it was verified before the change."),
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
        let mut tx = self.db.writer().begin().await?;
        let Some((artifact_id, workspace_id)) = sqlx::query_as::<_, (String, String)>(
            r#"
            SELECT repo_files.artifact_id, artifacts.workspace_id
            FROM repo_files JOIN artifacts ON artifacts.id = repo_files.artifact_id
            WHERE repo_files.source_id = ?1 AND repo_files.path = ?2
            "#,
        )
        .bind(source_id)
        .bind(path)
        .fetch_optional(&mut *tx)
        .await?
        else {
            return Ok(());
        };
        sqlx::query(
            "UPDATE repo_files SET removed_at = ?3, commit_sha = ?4, updated_at = ?3 WHERE source_id = ?1 AND path = ?2",
        )
        .bind(source_id)
        .bind(path)
        .bind(&now)
        .bind(commit_sha)
        .execute(&mut *tx)
        .await?;
        sqlx::query("DELETE FROM chunks WHERE artifact_id = ?1")
            .bind(&artifact_id)
            .execute(&mut *tx)
            .await?;
        sqlx::query("DELETE FROM symbols WHERE artifact_id = ?1")
            .bind(&artifact_id)
            .execute(&mut *tx)
            .await?;
        sqlx::query("DELETE FROM artifact_index_failures WHERE artifact_id = ?1")
            .bind(&artifact_id)
            .execute(&mut *tx)
            .await?;
        // Leave it out of pending indexing, so an indexer upgrade does not
        // bring the chunks back.
        sqlx::query("UPDATE artifacts SET indexed_at = COALESCE(indexed_at, ?2) WHERE id = ?1")
            .bind(&artifact_id)
            .bind(&now)
            .execute(&mut *tx)
            .await?;
        let short_commit = &commit_sha[..commit_sha.len().min(10)];
        set_system_lifecycle(
            &mut tx,
            &artifact_id,
            &workspace_id,
            &["active", "needs_review", "verified"],
            "outdated",
            &format!("Removed from the repository at commit {short_commit}."),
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
        let rows = sqlx::query_as::<_, ArtifactSummaryRow>(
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
        .fetch_all(self.reader())
        .await?;
        Ok(rows.into_iter().map(ArtifactSummary::from).collect())
    }

    /// `source id -> (files in the tree, of which indexed)` for a workspace.
    pub async fn repo_source_file_counts(&self, workspace_id: &str) -> Result<HashMap<String, (i64, i64)>> {
        let rows = sqlx::query(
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
        .fetch_all(self.reader())
        .await?;
        Ok(rows
            .into_iter()
            .map(|row| {
                (
                    row.get::<String, _>("source_id"),
                    (row.get::<i64, _>("files"), row.get::<i64, _>("indexed")),
                )
            })
            .collect())
    }

    /// The files of a repository source currently in its tree, by path.
    /// The repository and path a repository file's artifact stands for.
    pub async fn repo_file_of_artifact(&self, artifact_id: &str) -> Result<Option<(String, String)>> {
        Ok(
            sqlx::query_as::<_, (String, String)>("SELECT source_id, path FROM repo_files WHERE artifact_id = ?1")
                .bind(artifact_id)
                .fetch_optional(self.reader())
                .await?,
        )
    }

    /// Records who last changed each file, on the file's row and in its
    /// artifact's metadata (so its page and search results show it). Rows that
    /// already say so are left alone. Returns how many changed.
    pub async fn set_repo_file_last_changes(&self, source_id: &str, changes: &[RepoLastChange]) -> Result<usize> {
        if changes.is_empty() {
            return Ok(0);
        }
        let mut tx = self.db.writer().begin().await?;
        let mut changed = 0;
        for change in changes {
            let updated = sqlx::query(
                r#"UPDATE repo_files SET last_author = ?1, last_authored_at = ?2, last_change_commit = ?3
                   WHERE source_id = ?4 AND path = ?5 AND removed_at IS NULL
                     AND COALESCE(last_change_commit, '') != ?3"#,
            )
            .bind(&change.author_name)
            .bind(&change.authored_at)
            .bind(&change.commit_sha)
            .bind(source_id)
            .bind(&change.path)
            .execute(&mut *tx)
            .await?
            .rows_affected();
            if updated == 0 {
                continue;
            }
            changed += 1;
            sqlx::query(
                r#"UPDATE artifacts SET metadata_json = json_set(metadata_json,
                       '$.last_author', ?1, '$.last_changed_at', ?2, '$.last_change_commit', ?3)
                   WHERE id = (SELECT artifact_id FROM repo_files WHERE source_id = ?4 AND path = ?5)"#,
            )
            .bind(&change.author_name)
            .bind(&change.authored_at)
            .bind(&change.commit_sha)
            .bind(source_id)
            .bind(&change.path)
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await?;
        Ok(changed)
    }

    /// The owners `CODEOWNERS` named for a file the last time its repository was synced (V0.3.15); none for a
    /// file that has none, and for one that is not a repository's.
    pub async fn artifact_code_owners(&self, artifact_id: &str) -> Result<Vec<String>> {
        let raw = sqlx::query_scalar::<_, Option<String>>(
            "SELECT json_extract(metadata_json, '$.code_owners') FROM artifacts WHERE id = ?1",
        )
        .bind(artifact_id)
        .fetch_optional(self.reader())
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
        let mut tx = self.db.writer().begin().await?;
        let mut changed = 0;
        for (path, names) in owners {
            let value = serde_json::to_string(names)?;
            changed += sqlx::query(
                r#"UPDATE artifacts SET metadata_json = json_set(metadata_json, '$.code_owners', json(?1))
                   WHERE id = (SELECT artifact_id FROM repo_files
                               WHERE source_id = ?2 AND path = ?3 AND removed_at IS NULL)
                     AND COALESCE(json_extract(metadata_json, '$.code_owners'), '[]') != ?1"#,
            )
            .bind(value)
            .bind(source_id)
            .bind(path)
            .execute(&mut *tx)
            .await?
            .rows_affected() as usize;
        }
        tx.commit().await?;
        Ok(changed)
    }

    /// Forgets every file's owners (the repository has no `CODEOWNERS`).
    pub async fn clear_repo_file_code_owners(&self, source_id: &str) -> Result<u64> {
        Ok(sqlx::query(
            r#"UPDATE artifacts SET metadata_json = json_remove(metadata_json, '$.code_owners')
               WHERE id IN (SELECT artifact_id FROM repo_files WHERE source_id = ?1)
                 AND json_extract(metadata_json, '$.code_owners') IS NOT NULL"#,
        )
        .bind(source_id)
        .execute(self.db.writer())
        .await?
        .rows_affected())
    }

    pub async fn list_repo_file_entries(&self, source_id: &str) -> Result<Vec<RepoFile>> {
        let rows = sqlx::query(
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
        .fetch_all(self.reader())
        .await?;
        Ok(rows
            .into_iter()
            .map(|row| {
                let indexed = row.get::<Option<String>, _>("indexed_at").is_some();
                RepoFile {
                    path: row.get("path"),
                    artifact_id: row.get("artifact_id"),
                    artifact_type: artifact_type_from_db(&row.get::<String, _>("artifact_type")),
                    language: row.get("language"),
                    size_bytes: row.get("size_bytes"),
                    index_failure: if indexed { None } else { row.get("failure") },
                    indexed,
                    commit_sha: row.get("commit_sha"),
                    last_author: row.get("last_author"),
                    last_changed_at: row.get("last_authored_at"),
                    last_change_commit: row.get("last_change_commit"),
                }
            })
            .collect())
    }

    /// `artifact id -> repository source id` for every repository file of a
    /// workspace, including files that left their repository.
    /// The repository of each of these artifacts that belongs to one (a page's
    /// worth, not the workspace's).
    pub async fn repo_artifact_sources_for(&self, artifact_ids: &[String]) -> Result<HashMap<String, String>> {
        let mut found = HashMap::new();
        for ids in artifact_ids.chunks(500) {
            let mut builder =
                QueryBuilder::<Sqlite>::new("SELECT artifact_id, source_id FROM repo_files WHERE artifact_id IN (");
            let mut separated = builder.separated(", ");
            for id in ids {
                separated.push_bind(id.clone());
            }
            builder.push(")");
            for row in builder.build().fetch_all(self.reader()).await? {
                found.insert(row.get("artifact_id"), row.get("source_id"));
            }
        }
        Ok(found)
    }

    pub async fn repo_artifact_sources(&self, workspace_id: &str) -> Result<HashMap<String, String>> {
        let rows = sqlx::query_as::<_, (String, String)>(
            r#"
            SELECT repo_files.artifact_id, repo_files.source_id
            FROM repo_files JOIN sources ON sources.id = repo_files.source_id
            WHERE sources.workspace_id = ?1
            "#,
        )
        .bind(workspace_id)
        .fetch_all(self.reader())
        .await?;
        Ok(rows.into_iter().collect())
    }

    /// Writes the artifact that stands for a whole repository: created on
    /// the first sync, then updated in place so its comments, lifecycle and
    /// memory links stay attached. New content is queued for indexing. The
    /// content blob must already be stored. Returns the artifact id.
    #[allow(clippy::too_many_arguments)]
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
            let updated = sqlx::query(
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
            .execute(self.db.writer())
            .await?;
            if updated.rows_affected() > 0 {
                return Ok(id.to_owned());
            }
        }
        let id = Uuid::new_v4().to_string();
        sqlx::query(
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
        .execute(self.db.writer())
        .await?;
        Ok(id)
    }

    /// The name of the repository an artifact comes from, if it is one of a
    /// repository's files or the item that stands for the repository.
    pub async fn repo_name_for_artifact(&self, artifact_id: &str) -> Result<Option<String>> {
        Ok(sqlx::query_scalar::<_, String>(
            r#"
            SELECT sources.name FROM artifacts JOIN sources ON sources.id = artifacts.source_id
            WHERE artifacts.id = ?1 AND sources.type = 'git_repo'
            "#,
        )
        .bind(artifact_id)
        .fetch_optional(self.reader())
        .await?)
    }

    /// The most recent job of a kind for a source.
    pub async fn latest_source_job(&self, source_id: &str, kind: &str) -> Result<Option<IndexingJobStatus>> {
        let row = sqlx::query_as::<_, IndexingJobRow>(
            r#"
            SELECT id, workspace_id, source_id, kind, status, stage, progress_current,
                   progress_total, error_message, cancel_requested, created_at, updated_at, attempts, next_attempt_at, artifact_id
            FROM indexing_jobs
            WHERE source_id = ?1 AND kind = ?2
            ORDER BY created_at DESC
            LIMIT 1
            "#,
        )
        .bind(source_id)
        .bind(kind)
        .fetch_optional(self.reader())
        .await?;
        Ok(row.map(IndexingJobStatus::from))
    }

    /// Marks jobs of a kind left running by a stopped process as failed.
    pub async fn fail_interrupted_jobs(&self, kind: &str, message: &str) -> Result<u64> {
        let result = sqlx::query(
            "UPDATE indexing_jobs SET status = 'failed', stage = 'failed', error_message = ?2, updated_at = ?3 WHERE kind = ?1 AND status = 'running'",
        )
        .bind(kind)
        .bind(message)
        .bind(Utc::now().to_rfc3339())
        .execute(self.db.writer())
        .await?;
        Ok(result.rows_affected())
    }

    pub async fn set_job_progress_total(&self, job_id: &str, total: i64) -> Result<()> {
        sqlx::query("UPDATE indexing_jobs SET progress_total = ?2 WHERE id = ?1")
            .bind(job_id)
            .bind(total)
            .execute(self.db.writer())
            .await?;
        Ok(())
    }
}

/// Changes a file's lifecycle on behalf of a repository sync (no user acts),
/// but only from one of the `from` statuses, so a reviewer's decision is not
/// overwritten. Files without a lifecycle row count as active.
#[allow(clippy::too_many_arguments)]
pub(super) async fn set_system_lifecycle(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    artifact_id: &str,
    workspace_id: &str,
    from: &[&str],
    to: &str,
    note: &str,
    action: &str,
    now: &str,
) -> Result<()> {
    let current = sqlx::query_scalar::<_, String>("SELECT status FROM artifact_lifecycle WHERE artifact_id = ?1")
        .bind(artifact_id)
        .fetch_optional(&mut **tx)
        .await?
        .unwrap_or_else(|| "active".to_owned());
    if !from.contains(&current.as_str()) || current == to {
        return Ok(());
    }
    sqlx::query(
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
    .execute(&mut **tx)
    .await?;
    sqlx::query(
        "INSERT INTO artifact_lifecycle_events (id, artifact_id, actor_user_id, action, detail, created_at) VALUES (?1, ?2, NULL, ?3, ?4, ?5)",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(artifact_id)
    .bind(action)
    .bind(note)
    .bind(now)
    .execute(&mut **tx)
    .await?;
    Ok(())
}
