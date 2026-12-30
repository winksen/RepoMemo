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
           users.id, users.display_name, users.email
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
    tx: &mut db::Tx,
    card_id: &str,
    restored_from: Option<i64>,
    recorded: Option<&[RevisionCitation]>,
    author: Option<&str>,
) -> Result<i64> {
    let row = tx
        .query("SELECT workspace_id, title, body_markdown, source, confidence FROM memory_cards WHERE id = ?1")
        .bind(card_id)
        .fetch_one()
        .await?;
    let links = tx
        .query(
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
        .fetch_all()
        .await?;
    let earlier: Vec<RevisionCitation> = match recorded {
        Some(citations) => citations.to_vec(),
        None => tx
            .query("SELECT citations_json FROM memory_card_revisions WHERE card_id = ?1 ORDER BY revision DESC LIMIT 1")
            .bind(card_id)
            .scalar_optional::<String>()
            .await?
            .and_then(|json| serde_json::from_str(&json).ok())
            .unwrap_or_default(),
    };
    let citations = links
        .iter()
        .map(|link| {
            let target_id: String = link.get(1)?;
            let artifact_id: String = link.get(6)?;
            let carried = earlier.iter().find(|citation| citation.target_id == target_id);
            // What is gone has no name of its own any more.
            let named = carried.filter(|_| artifact_id.is_empty());
            let content_hash = match carried {
                Some(found) => found.content_hash.clone(),
                None => link.get(7)?,
            };
            Ok(RevisionCitation {
                target_type: link.get(0)?,
                missing_at_save: artifact_id.is_empty(),
                target_id,
                confidence: link.get(2)?,
                metadata: link.get(3)?,
                title: named.map_or_else(|| link.get(4), |found| Ok(found.title.clone()))?,
                path: named.map_or_else(|| link.get(5), |found| Ok(found.path.clone()))?,
                artifact_id,
                content_hash,
            })
        })
        .collect::<Result<Vec<_>, sqlx::Error>>()?;
    tx.lock("memory_cards", card_id).await?;
    // The cast is for PostgreSQL, which would give the sum a narrower type than it is read as.
    let next = tx
        .query("SELECT CAST(COALESCE(MAX(revision), 0) + 1 AS BIGINT) FROM memory_card_revisions WHERE card_id = ?1")
        .bind(card_id)
        .scalar::<i64>()
        .await?;
    tx.query(
        r#"INSERT INTO memory_card_revisions
           (id, card_id, workspace_id, revision, title, body_markdown, source, confidence, citations_json, created_by_user_id, created_at, restored_from)
           VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?12, ?10, ?11)"#,
    )
    .bind(Uuid::new_v4().to_string())
    .bind(card_id)
    .bind(row.get::<String>(0)?)
    .bind(next)
    .bind(row.get::<String>(1)?)
    .bind(row.get::<String>(2)?)
    .bind(row.get::<String>(3)?)
    .bind(row.get::<Option<f64>>(4)?)
    .bind(serde_json::to_string(&citations)?)
    .bind(Utc::now().to_rfc3339())
    .bind(restored_from)
    .bind(author)
    .execute()
    .await?;
    Ok(next)
}

impl StorageEngine {
    /// Every revision of the card, newest first. This reads the whole history: use it for an export or an archive, and
    /// `memory_revision`, `newest_memory_revision` or `memory_revisions_page` anywhere a request needs less.
    pub async fn memory_revisions(&self, card_id: &str) -> Result<Vec<StoredMemoryRevision>> {
        let rows = self
            .db
            .read(format!(
                "{REVISION_SELECT} WHERE revision.card_id = ?1 ORDER BY revision.revision DESC"
            ))
            .bind(card_id)
            .fetch_all()
            .await?;
        Ok(rows.iter().map(stored_revision).collect::<Result<_, _>>()?)
    }

    /// One revision, read directly (V0.6.19).
    pub async fn memory_revision(&self, card_id: &str, revision: i64) -> Result<StoredMemoryRevision> {
        self.db
            .read(format!(
                "{REVISION_SELECT} WHERE revision.card_id = ?1 AND revision.revision = ?2"
            ))
            .bind(card_id)
            .bind(revision)
            .fetch_optional()
            .await?
            .as_ref()
            .map(stored_revision)
            .transpose()?
            .ok_or_else(|| repomemo_domain::not_found!("That revision was not found."))
    }

    /// The card's newest revision, or none for a card that has no revisions, read directly (V0.6.19).
    pub async fn newest_memory_revision(&self, card_id: &str) -> Result<Option<StoredMemoryRevision>> {
        Ok(self
            .db
            .read(format!(
                "{REVISION_SELECT} WHERE revision.card_id = ?1 ORDER BY revision.revision DESC LIMIT 1"
            ))
            .bind(card_id)
            .fetch_optional()
            .await?
            .as_ref()
            .map(stored_revision)
            .transpose()?)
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
        let rows = self
            .db
            .read(format!(
                "{REVISION_SELECT} WHERE revision.card_id = ?1 AND revision.revision < COALESCE(?2, 9223372036854775807) ORDER BY revision.revision DESC LIMIT ?3"
            ))
            .bind(card_id)
            .bind(before)
            .bind(limit + 1)
            .fetch_all()
            .await?;
        let mut items = rows.iter().map(stored_revision).collect::<Result<Vec<_>, _>>()?;
        let next = (items.len() as i64 > limit).then(|| {
            items.truncate(limit as usize);
            items.last().map_or(0, |last| last.revision)
        });
        let total = self
            .db
            .read("SELECT COUNT(*) FROM memory_card_revisions WHERE card_id = ?1")
            .bind(card_id)
            .scalar::<i64>()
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
        let mut tx = self.db.begin().await?;
        let now = Utc::now().to_rfc3339();
        tx.query(
            "UPDATE memory_cards SET title = ?1, body_markdown = ?2, source = ?3, confidence = ?4, updated_at = ?5 WHERE id = ?6",
        )
        .bind(&earlier.title)
        .bind(&earlier.body_markdown)
        .bind(&earlier.source)
        .bind(earlier.confidence)
        .bind(&now)
        .bind(card_id)
        .execute()
        .await?;
        tx.query("DELETE FROM links WHERE from_type = 'memory_card' AND from_id = ?1 AND relation_type = 'cites'")
            .bind(card_id)
            .execute()
            .await?;
        let mut skipped = Vec::new();
        for citation in &earlier.citations {
            let table = if citation.target_type == "chunk" {
                "chunks"
            } else {
                "artifacts"
            };
            let exists = tx
                .query(format!("SELECT COUNT(*) FROM {table} WHERE id = ?1"))
                .bind(&citation.target_id)
                .scalar::<i64>()
                .await?
                > 0;
            if !exists {
                skipped.push(citation.clone());
                continue;
            }
            tx.query(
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
            .execute()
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

fn stored_revision(row: &db::DbRow) -> Result<StoredMemoryRevision, sqlx::Error> {
    let author_id: Option<String> = row.get(12)?;
    Ok(StoredMemoryRevision {
        id: row.get(0)?,
        card_id: row.get(1)?,
        workspace_id: row.get(2)?,
        revision: row.get(3)?,
        title: row.get(4)?,
        body_markdown: row.get(5)?,
        source: row.get(6)?,
        confidence: row.get(7)?,
        citations: serde_json::from_str(&row.get::<String>(8)?).unwrap_or_default(),
        author: match author_id {
            Some(id) => Some(SharedUser {
                id,
                display_name: row.get(13)?,
                email: row.get(14)?,
            }),
            None => None,
        },
        author_label: row.get(11)?,
        created_at: row.get(9)?,
        restored_from: row.get(10)?,
    })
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
            let exists = self
                .db
                .read(format!("SELECT COUNT(*) FROM {table} WHERE id = ?1"))
                .bind(&citation.target_id)
                .scalar::<i64>()
                .await?
                > 0;
            if !exists {
                missing.push(citation);
            }
        }
        Ok(missing)
    }
}

#[cfg(test)]
mod tests {
    crate::tests_postgres::on_both! {
        async fn a_revision_is_paged_and_restored(storage) {
            let (user, workspace, _) = crate::tests_postgres::person_workspace_file(storage, "guide.md").await;
            let card = storage
                .create_memory_card_by(&workspace, "Retries", "First.", "user", Some(0.5), &[], Some(&user))
                .await
                .unwrap();
            storage.update_memory_card(&card.id, "Retries", "Second.", "user", None, None).await.unwrap();
            let (page, next, total) = storage.memory_revisions_page(&card.id, None, 1).await.unwrap();
            assert_eq!((page[0].revision, next, total), (2, Some(2), 2));
            let (older, next, _) = storage.memory_revisions_page(&card.id, next, 1).await.unwrap();
            assert_eq!((older[0].body_markdown.as_str(), next), ("First.", None));
            assert_eq!(older[0].author.as_ref().unwrap().display_name, "Me");
            let restored = storage.restore_memory_revision(&card.id, 1).await.unwrap();
            assert_eq!((restored.revision, restored.card.body_markdown.as_str()), (3, "First."));
            assert_eq!(storage.newest_memory_revision(&card.id).await.unwrap().unwrap().restored_from, Some(1));
            assert_eq!(storage.memory_revisions(&card.id).await.unwrap().len(), 3);
            assert!(storage.memory_revision(&card.id, 9).await.is_err());
            assert!(storage.missing_cited_targets(&card.id).await.unwrap().is_empty());
        }
    }

    crate::tests_postgres::on_both! {
        async fn a_card_keeps_naming_a_file_that_is_gone(storage) {
            let (_, workspace, file) = crate::tests_postgres::person_workspace_file(storage, "guide.md").await;
            let citation: repomemo_domain::Citation = serde_json::from_value(serde_json::json!({
                "artifact_id": file, "chunk_id": null, "title": "", "path": "", "start_line": null, "end_line": null, "confidence": null,
            }))
            .unwrap();
            let card = storage
                .create_memory_card_by(&workspace, "Retries", "First.", "user", None, &[citation], None)
                .await
                .unwrap();
            let there = storage.get_memory_card(&card.id).await.unwrap().evidence.remove(0);
            assert!(there.exists && there.title.is_some());
            storage.delete_artifact(&file).await.unwrap();
            // Also after saves that leave the citations alone, each of which makes the newest revision.
            for body in ["Second.", "Third."] {
                let gone = storage.get_memory_card(&card.id).await.unwrap().evidence.remove(0);
                assert!(!gone.exists);
                assert_eq!((&gone.title, &gone.path), (&there.title, &there.path));
                storage.update_memory_card(&card.id, "Retries", body, "user", None, None).await.unwrap();
            }
            let missing = storage.missing_cited_targets(&card.id).await.unwrap();
            assert_eq!((Some(&missing[0].title), missing[0].missing_at_save), (there.title.as_ref(), true));
        }
    }
}
