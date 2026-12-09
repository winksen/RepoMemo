//! Attributed revisions of a memory card (V0.6.3): written with every change to the card, never edited, restorable as a
//! new revision.

use super::*;
use serde::{Deserialize, Serialize};

/// How many revisions one page of a card's history holds at most, and by default.
pub const MAX_REVISION_PAGE: i64 = 200;
pub const DEFAULT_REVISION_PAGE: i64 = 50;

const REVISION_SELECT: &str = r#"
    SELECT revision.id, revision.card_id, revision.workspace_id, revision.revision, revision.title,
           revision.body_markdown, revision.source, revision.confidence, revision.citations_json,
           revision.created_at, revision.restored_from, revision.author_label,
           users.id AS author_id, users.display_name AS author_name, users.email AS author_email
    FROM memory_card_revisions AS revision
    LEFT JOIN users ON users.id = revision.created_by_user_id"#;

/// One cited passage or file as a revision kept it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RevisionCitation {
    pub target_type: String,
    pub target_id: String,
    pub confidence: Option<f64>,
    pub metadata: String,
    pub title: String,
    pub path: String,
    /// The cited file and the hash of its content when the revision was saved (V0.6.10); empty for a revision that
    /// predates the binding.
    #[serde(default)]
    pub artifact_id: String,
    #[serde(default)]
    pub content_hash: String,
    /// True when the cited passage or file was already gone at the moment of the save, so there was nothing to record.
    #[serde(default)]
    pub missing_at_save: bool,
}

#[derive(Debug, Clone)]
pub struct StoredMemoryRevision {
    pub id: String,
    pub card_id: String,
    pub workspace_id: String,
    pub revision: i64,
    pub title: String,
    pub body_markdown: String,
    pub source: String,
    pub confidence: Option<f64>,
    pub citations: Vec<RevisionCitation>,
    pub author: Option<SharedUser>,
    /// The author's name on the server an imported revision came from (V0.6.14).
    pub author_label: Option<String>,
    pub created_at: String,
    pub restored_from: Option<i64>,
}

/// The result of a restore: the card, the new revision's number and the citations that could not come back because
/// the cited passage or file is gone.
#[derive(Debug, Clone)]
pub struct MemoryRestore {
    pub card: MemoryCard,
    pub revision: i64,
    pub skipped: Vec<RevisionCitation>,
}

/// Writes the card as it is now as the next revision. Called inside the transaction that changed the card, so a
/// revision and the state it describes cannot disagree. The author is written in the same insert (V0.6.11), so two
/// near-simultaneous saves each credit their own writer.
///
/// A citation keeps the content it first recorded (V0.6.10): a save that leaves a citation alone, or a restore of an
/// earlier revision, carries that record forward instead of replacing it with whatever the file is now. Only a
/// citation that is new to the card records the file as it is at the save. `recorded` names the citations to carry
/// from (a restore passes the revision it restores); otherwise the card's newest earlier revision is used.
pub(crate) async fn snapshot_memory_card(
    connection: &mut sqlx::SqliteConnection,
    card_id: &str,
    restored_from: Option<i64>,
    recorded: Option<&[RevisionCitation]>,
    author: Option<&str>,
) -> Result<i64> {
    let row =
        sqlx::query("SELECT workspace_id, title, body_markdown, source, confidence FROM memory_cards WHERE id = ?1")
            .bind(card_id)
            .fetch_one(&mut *connection)
            .await?;
    let links = sqlx::query(
        r#"
        SELECT link.to_type, link.to_id, link.confidence, link.metadata_json,
               COALESCE(artifact.title, '') AS title, COALESCE(artifact.path, '') AS path,
               COALESCE(artifact.id, '') AS artifact_id, COALESCE(artifact.content_hash, '') AS content_hash
        FROM links AS link
        LEFT JOIN chunks AS chunk ON link.to_type = 'chunk' AND chunk.id = link.to_id
        LEFT JOIN artifacts AS artifact ON artifact.id = CASE WHEN link.to_type = 'artifact' THEN link.to_id ELSE chunk.artifact_id END
        WHERE link.from_type = 'memory_card' AND link.from_id = ?1 AND link.relation_type = 'cites'
        ORDER BY link.created_at ASC, link.id ASC
        "#,
    )
    .bind(card_id)
    .fetch_all(&mut *connection)
    .await?;
    let earlier: Vec<RevisionCitation> = match recorded {
        Some(citations) => citations.to_vec(),
        None => sqlx::query_scalar::<_, String>(
            "SELECT citations_json FROM memory_card_revisions WHERE card_id = ?1 ORDER BY revision DESC LIMIT 1",
        )
        .bind(card_id)
        .fetch_optional(&mut *connection)
        .await?
        .and_then(|json| serde_json::from_str(&json).ok())
        .unwrap_or_default(),
    };
    let citations: Vec<RevisionCitation> = links
        .iter()
        .map(|link| {
            let target_id: String = link.get("to_id");
            let artifact_id: String = link.get("artifact_id");
            let carried = earlier.iter().find(|citation| citation.target_id == target_id);
            let content_hash = match carried {
                Some(found) => found.content_hash.clone(),
                None => link.get("content_hash"),
            };
            RevisionCitation {
                target_type: link.get("to_type"),
                missing_at_save: artifact_id.is_empty(),
                target_id,
                confidence: link.get("confidence"),
                metadata: link.get("metadata_json"),
                title: link.get("title"),
                path: link.get("path"),
                artifact_id,
                content_hash,
            }
        })
        .collect();
    let next = sqlx::query_scalar::<_, i64>(
        "SELECT COALESCE(MAX(revision), 0) + 1 FROM memory_card_revisions WHERE card_id = ?1",
    )
    .bind(card_id)
    .fetch_one(&mut *connection)
    .await?;
    sqlx::query(
        r#"INSERT INTO memory_card_revisions
           (id, card_id, workspace_id, revision, title, body_markdown, source, confidence, citations_json, created_by_user_id, created_at, restored_from)
           VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?12, ?10, ?11)"#,
    )
    .bind(Uuid::new_v4().to_string())
    .bind(card_id)
    .bind(row.get::<String, _>("workspace_id"))
    .bind(next)
    .bind(row.get::<String, _>("title"))
    .bind(row.get::<String, _>("body_markdown"))
    .bind(row.get::<String, _>("source"))
    .bind(row.get::<Option<f64>, _>("confidence"))
    .bind(serde_json::to_string(&citations)?)
    .bind(Utc::now().to_rfc3339())
    .bind(restored_from)
    .bind(author)
    .execute(&mut *connection)
    .await?;
    Ok(next)
}

impl StorageEngine {
    /// Every revision of the card, newest first. This reads the whole history: use it for an export or an archive, and
    /// `memory_revision`, `newest_memory_revision` or `memory_revisions_page` anywhere a request needs less.
    pub async fn memory_revisions(&self, card_id: &str) -> Result<Vec<StoredMemoryRevision>> {
        let rows = sqlx::query(sqlx::AssertSqlSafe(format!(
            "{REVISION_SELECT} WHERE revision.card_id = ?1 ORDER BY revision.revision DESC"
        )))
        .bind(card_id)
        .fetch_all(self.reader())
        .await?;
        Ok(rows.iter().map(stored_revision).collect())
    }

    /// One revision, read directly (V0.6.19).
    pub async fn memory_revision(&self, card_id: &str, revision: i64) -> Result<StoredMemoryRevision> {
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "{REVISION_SELECT} WHERE revision.card_id = ?1 AND revision.revision = ?2"
        )))
        .bind(card_id)
        .bind(revision)
        .fetch_optional(self.reader())
        .await?
        .as_ref()
        .map(stored_revision)
        .ok_or_else(|| repomemo_domain::not_found!("That revision was not found."))
    }

    /// The card's newest revision, or none for a card that has no revisions, read directly (V0.6.19).
    pub async fn newest_memory_revision(&self, card_id: &str) -> Result<Option<StoredMemoryRevision>> {
        Ok(sqlx::query(sqlx::AssertSqlSafe(format!(
            "{REVISION_SELECT} WHERE revision.card_id = ?1 ORDER BY revision.revision DESC LIMIT 1"
        )))
        .bind(card_id)
        .fetch_optional(self.reader())
        .await?
        .as_ref()
        .map(stored_revision))
    }

    /// A page of the card's revisions, newest first: at most `limit` of those numbered below `before` (all of them when
    /// it is none), the number to pass as `before` for the next page, and how many revisions the card has (V0.6.19).
    pub async fn memory_revisions_page(
        &self,
        card_id: &str,
        before: Option<i64>,
        limit: i64,
    ) -> Result<(Vec<StoredMemoryRevision>, Option<i64>, i64)> {
        let limit = limit.clamp(1, MAX_REVISION_PAGE);
        let rows = sqlx::query(sqlx::AssertSqlSafe(format!(
            "{REVISION_SELECT} WHERE revision.card_id = ?1 AND (?2 IS NULL OR revision.revision < ?2) ORDER BY revision.revision DESC LIMIT ?3"
        )))
        .bind(card_id)
        .bind(before)
        .bind(limit + 1)
        .fetch_all(self.reader())
        .await?;
        let mut items: Vec<StoredMemoryRevision> = rows.iter().map(stored_revision).collect();
        let next = (items.len() as i64 > limit).then(|| {
            items.truncate(limit as usize);
            items.last().map_or(0, |last| last.revision)
        });
        let total = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM memory_card_revisions WHERE card_id = ?1")
            .bind(card_id)
            .fetch_one(self.reader())
            .await?;
        Ok((items, next, total))
    }

    /// Makes an earlier revision the card's current content as a new revision. History is never rewritten. A cited
    /// passage or file that no longer exists is left out and reported, not invented back.
    pub async fn restore_memory_revision(&self, card_id: &str, revision: i64) -> Result<MemoryRestore> {
        self.restore_memory_revision_by(card_id, revision, None).await
    }

    /// Like `restore_memory_revision`, crediting the new revision to `author` in the same transaction.
    pub async fn restore_memory_revision_by(
        &self,
        card_id: &str,
        revision: i64,
        author: Option<&str>,
    ) -> Result<MemoryRestore> {
        let earlier = self.memory_revision(card_id, revision).await?;
        let mut tx = self.db.writer().begin().await?;
        let now = Utc::now().to_rfc3339();
        sqlx::query(
            "UPDATE memory_cards SET title = ?1, body_markdown = ?2, source = ?3, confidence = ?4, updated_at = ?5 WHERE id = ?6",
        )
        .bind(&earlier.title)
        .bind(&earlier.body_markdown)
        .bind(&earlier.source)
        .bind(earlier.confidence)
        .bind(&now)
        .bind(card_id)
        .execute(&mut *tx)
        .await?;
        sqlx::query("DELETE FROM links WHERE from_type = 'memory_card' AND from_id = ?1 AND relation_type = 'cites'")
            .bind(card_id)
            .execute(&mut *tx)
            .await?;
        let mut skipped = Vec::new();
        for citation in &earlier.citations {
            let table = if citation.target_type == "chunk" {
                "chunks"
            } else {
                "artifacts"
            };
            let exists = sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(format!(
                "SELECT COUNT(*) FROM {table} WHERE id = ?1"
            )))
            .bind(&citation.target_id)
            .fetch_one(&mut *tx)
            .await?
                > 0;
            if !exists {
                skipped.push(citation.clone());
                continue;
            }
            sqlx::query(
                r#"INSERT INTO links (id, workspace_id, from_id, from_type, to_id, to_type, relation_type, confidence, created_by, metadata_json, created_at)
                   VALUES (?1, ?2, ?3, 'memory_card', ?4, ?5, 'cites', ?6, 'user', ?7, ?8)"#,
            )
            .bind(Uuid::new_v4().to_string())
            .bind(&earlier.workspace_id)
            .bind(card_id)
            .bind(&citation.target_id)
            .bind(&citation.target_type)
            .bind(citation.confidence)
            .bind(&citation.metadata)
            .bind(&now)
            .execute(&mut *tx)
            .await?;
        }
        let created = snapshot_memory_card(&mut tx, card_id, Some(revision), Some(&earlier.citations), author).await?;
        tx.commit().await?;
        let card = self.get_memory_card(card_id).await?.card;
        Ok(MemoryRestore {
            card,
            revision: created,
            skipped,
        })
    }
}

fn stored_revision(row: &SqliteRow) -> StoredMemoryRevision {
    let author_id: Option<String> = row.get("author_id");
    StoredMemoryRevision {
        id: row.get("id"),
        card_id: row.get("card_id"),
        workspace_id: row.get("workspace_id"),
        revision: row.get("revision"),
        title: row.get("title"),
        body_markdown: row.get("body_markdown"),
        source: row.get("source"),
        confidence: row.get("confidence"),
        citations: serde_json::from_str(&row.get::<String, _>("citations_json")).unwrap_or_default(),
        author: author_id.map(|id| SharedUser {
            id,
            display_name: row.get("author_name"),
            email: row.get("author_email"),
        }),
        author_label: row.get("author_label"),
        created_at: row.get("created_at"),
        restored_from: row.get("restored_from"),
    }
}

impl StorageEngine {
    /// Citations of the card's newest revision whose passage or file no longer exists, as that revision kept them
    /// (title and path as they were). Used to explain a "missing" review reason when the old text is not available.
    pub async fn missing_cited_targets(&self, card_id: &str) -> Result<Vec<RevisionCitation>> {
        let Some(newest) = self.newest_memory_revision(card_id).await? else {
            return Ok(Vec::new());
        };
        let mut missing = Vec::new();
        for citation in newest.citations {
            let table = if citation.target_type == "chunk" {
                "chunks"
            } else {
                "artifacts"
            };
            let exists = sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(format!(
                "SELECT COUNT(*) FROM {table} WHERE id = ?1"
            )))
            .bind(&citation.target_id)
            .fetch_one(self.reader())
            .await?
                > 0;
            if !exists {
                missing.push(citation);
            }
        }
        Ok(missing)
    }
}
