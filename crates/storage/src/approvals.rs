//! Approval of one revision of a memory card (V0.6.8).

use super::*;

#[derive(Debug, Clone)]
pub struct StoredApproval {
    pub revision: i64,
    /// `approved` or `withdrawn`.
    pub decision: String,
    pub user: Option<SharedUser>,
    pub note: String,
    pub created_at: String,
}

/// A decision that arrived with an imported archive (V0.6.14): a record, never an approval.
#[derive(Debug, Clone)]
pub struct StoredImportedApproval {
    pub revision: i64,
    pub decision: String,
    pub person: String,
    pub note: String,
    pub decided_at: String,
}

impl StorageEngine {
    /// The decisions that came with an imported archive, newest first.
    pub async fn imported_approvals(&self, card_id: &str) -> Result<Vec<StoredImportedApproval>> {
        let rows = self
            .db
            .read(
                r#"SELECT revision, decision, person_label, note, decided_at
               FROM memory_card_imported_approvals WHERE card_id = ?1 ORDER BY id DESC"#,
            )
            .bind(card_id)
            .fetch_all_as::<(i64, String, String, String, String)>()
            .await?;
        Ok(rows
            .into_iter()
            .map(
                |(revision, decision, person, note, decided_at)| StoredImportedApproval {
                    revision,
                    decision,
                    person,
                    note,
                    decided_at,
                },
            )
            .collect())
    }

    /// Every decision about the card, newest first.
    pub async fn memory_approval_history(&self, card_id: &str) -> Result<Vec<StoredApproval>> {
        let rows = self
            .db
            .read(
                r#"
            SELECT approval.revision, approval.decision, approval.note, approval.created_at,
                   users.id, users.display_name, users.email
            FROM memory_card_approvals AS approval
            LEFT JOIN users ON users.id = approval.user_id
            WHERE approval.card_id = ?1
            ORDER BY approval.id DESC
            "#,
            )
            .bind(card_id)
            .fetch_all()
            .await?;
        Ok(rows
            .iter()
            .map(|row| {
                let user_id: Option<String> = row.get(4)?;
                Ok(StoredApproval {
                    revision: row.get(0)?,
                    decision: row.get(1)?,
                    note: row.get(2)?,
                    created_at: row.get(3)?,
                    user: match user_id {
                        Some(id) => Some(SharedUser {
                            id,
                            display_name: row.get(5)?,
                            email: row.get(6)?,
                        }),
                        None => None,
                    },
                })
            })
            .collect::<Result<_, sqlx::Error>>()?)
    }

    /// Records a decision about `revision`. An approval is refused with a conflict unless `revision` is still the card's
    /// newest, so a reviewer cannot approve text that has changed since they read it.
    pub async fn record_memory_approval(
        &self,
        card_id: &str,
        revision: i64,
        decision: &str,
        user_id: &str,
        note: &str,
    ) -> Result<()> {
        let mut tx = self.db.begin().await?;
        let workspace_id = tx
            .query("SELECT workspace_id FROM memory_cards WHERE id = ?1")
            .bind(card_id)
            .scalar_optional::<String>()
            .await?
            .ok_or_else(|| repomemo_domain::not_found!("Memory card was not found."))?;
        let newest = tx
            .query("SELECT COALESCE(MAX(revision), 0) FROM memory_card_revisions WHERE card_id = ?1")
            .bind(card_id)
            .scalar::<i64>()
            .await?;
        if revision != newest {
            repomemo_domain::bail_conflict!(
                "This card is now at revision {newest}; revision {revision} is not the one to decide on. Read the newer text first."
            );
        }
        tx.query(
            r#"INSERT INTO memory_card_approvals (card_id, workspace_id, revision, decision, user_id, note, created_at)
               VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)"#,
        )
        .bind(card_id)
        .bind(workspace_id)
        .bind(revision)
        .bind(decision)
        .bind(user_id)
        .bind(note.trim())
        .bind(Utc::now().to_rfc3339())
        .execute()
        .await?;
        tx.commit().await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    crate::tests_postgres::on_both! {
        async fn only_the_newest_revision_is_approved(storage) {
            let (user, workspace, _) = crate::tests_postgres::person_workspace_file(storage, "guide.md").await;
            for sql in [
                "INSERT INTO memory_cards (id, workspace_id, title, body_markdown, source, created_at, updated_at) VALUES ('card', ?1, 'Card', 'It', 'user', '', '')",
                "INSERT INTO memory_card_revisions (id, card_id, workspace_id, revision, title, body_markdown, source, created_at) VALUES ('r1', 'card', ?1, 1, 'Card', 'It', 'user', '')",
                "INSERT INTO memory_card_revisions (id, card_id, workspace_id, revision, title, body_markdown, source, created_at) VALUES ('r2', 'card', ?1, 2, 'Card', 'It', 'user', '')",
                "INSERT INTO memory_card_imported_approvals (card_id, workspace_id, revision, decision, person_label, note, decided_at, imported_at) VALUES ('card', ?1, 1, 'approved', 'Ada', 'fine', '', '')",
            ] {
                storage.db.write(sql).bind(&workspace).execute().await.unwrap();
            }
            assert!(storage.record_memory_approval("card", 1, "approved", &user, "").await.is_err());
            assert!(storage.record_memory_approval("nothing", 1, "approved", &user, "").await.is_err());
            storage.record_memory_approval("card", 2, "approved", &user, " good ").await.unwrap();
            storage.record_memory_approval("card", 2, "withdrawn", &user, "").await.unwrap();
            let history = storage.memory_approval_history("card").await.unwrap();
            assert_eq!(
                history.iter().map(|entry| (entry.decision.as_str(), entry.note.as_str())).collect::<Vec<_>>(),
                [("withdrawn", ""), ("approved", "good")]
            );
            assert_eq!(history[0].user.as_ref().unwrap().display_name, "Me");
            assert_eq!(storage.imported_approvals("card").await.unwrap()[0].person, "Ada");
        }
    }
}
