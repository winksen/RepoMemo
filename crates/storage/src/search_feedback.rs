//! Search feedback (V0.6.25): a question the evidence could not answer, or a result that did not help, kept as a request the
//! workspace's owners can resolve with evidence or a memory card. Retention is stated here and applied on every read and
//! write: an open request lasts at most `OPEN_RETENTION_DAYS`, a resolved or declined one `CLOSED_RETENTION_DAYS`.

use super::*;

/// An open request is removed after this long without an answer.
pub const OPEN_RETENTION_DAYS: i64 = 180;
/// A resolved or declined request, and the query text in it, is removed this long after it was closed.
pub const CLOSED_RETENTION_DAYS: i64 = 30;
/// The most open requests one person can have in a workspace.
pub const MAX_OPEN_PER_USER: i64 = 25;

#[derive(Debug, Clone)]
pub struct StoredSearchFeedback {
    pub id: String,
    pub workspace_id: String,
    pub user: Option<SharedUser>,
    pub kind: String,
    pub query: String,
    pub artifact_id: Option<String>,
    pub artifact_title: Option<String>,
    pub note: String,
    pub status: String,
    pub resolution_kind: Option<String>,
    pub resolution_id: Option<String>,
    pub resolution_title: Option<String>,
    pub resolved_by: Option<SharedUser>,
    pub resolved_note: String,
    pub resolved_at: Option<String>,
    pub created_at: String,
}

const SELECT_FEEDBACK: &str = r#"
    SELECT feedback.id, feedback.workspace_id, feedback.kind, feedback.query, feedback.artifact_id, feedback.note,
           feedback.status, feedback.resolution_kind, feedback.resolution_id, feedback.resolved_note,
           feedback.resolved_at, feedback.created_at,
           asker.id AS asker_id, asker.display_name AS asker_name, asker.email AS asker_email,
           resolver.id AS resolver_id, resolver.display_name AS resolver_name, resolver.email AS resolver_email,
           artifact.title AS artifact_title,
           COALESCE(
             (SELECT title FROM artifacts WHERE artifacts.id = feedback.resolution_id AND feedback.resolution_kind = 'evidence'),
             (SELECT title FROM memory_cards WHERE memory_cards.id = feedback.resolution_id AND feedback.resolution_kind = 'memory_card')
           ) AS resolution_title
    FROM search_feedback AS feedback
    LEFT JOIN users AS asker ON asker.id = feedback.user_id
    LEFT JOIN users AS resolver ON resolver.id = feedback.resolved_by_user_id
    LEFT JOIN artifacts AS artifact ON artifact.id = feedback.artifact_id"#;

/// The person whose id, name and address start at column `first`.
fn person(row: &db::DbRow, first: usize) -> Result<Option<SharedUser>, sqlx::Error> {
    Ok(match row.get(first)? {
        Some(id) => Some(SharedUser {
            id,
            display_name: row.get(first + 1)?,
            email: row.get(first + 2)?,
        }),
        None => None,
    })
}

/// The columns of `SELECT_FEEDBACK`, in its order.
impl db::FromDbRow for StoredSearchFeedback {
    fn from_db_row(row: &db::DbRow) -> Result<Self, sqlx::Error> {
        Ok(Self {
            id: row.get(0)?,
            workspace_id: row.get(1)?,
            kind: row.get(2)?,
            query: row.get(3)?,
            artifact_id: row.get(4)?,
            note: row.get(5)?,
            status: row.get(6)?,
            resolution_kind: row.get(7)?,
            resolution_id: row.get(8)?,
            resolved_note: row.get(9)?,
            resolved_at: row.get(10)?,
            created_at: row.get(11)?,
            user: person(row, 12)?,
            resolved_by: person(row, 15)?,
            artifact_title: row.get(18)?,
            resolution_title: row.get(19)?,
        })
    }
}

impl StorageEngine {
    /// Removes what has outlived its retention, in one workspace.
    async fn purge_search_feedback(&self, workspace_id: &str) -> Result<()> {
        let now = Utc::now();
        self.db.write(
            r#"DELETE FROM search_feedback WHERE workspace_id = ?1 AND (
                 (status = 'open' AND created_at < ?2) OR (status <> 'open' AND COALESCE(resolved_at, created_at) < ?3))"#,
        )
        .bind(workspace_id)
        .bind((now - chrono::Duration::days(OPEN_RETENTION_DAYS)).to_rfc3339())
        .bind((now - chrono::Duration::days(CLOSED_RETENTION_DAYS)).to_rfc3339())
        .execute()
        .await?;
        Ok(())
    }

    /// Records a request. A result that did not help must be a file of this workspace.
    /// Marks the source of a wrong answer for review (V0.8.14): a verified file becomes *needs review*, so its reviewers see
    /// that an answer built on it was reported as wrong. A file in any other state is left as it is. `true` when it was flagged.
    pub async fn flag_answer_source(&self, workspace_id: &str, artifact_id: &str, note: &str) -> Result<bool> {
        let now = Utc::now().to_rfc3339();
        let mut tx = self.db.begin().await?;
        let before: Option<String> = tx
            .query("SELECT status FROM artifact_lifecycle WHERE artifact_id = ?1 AND workspace_id = ?2")
            .bind(artifact_id)
            .bind(workspace_id)
            .scalar_optional()
            .await?;
        super::repo::set_system_lifecycle(
            &mut tx,
            artifact_id,
            workspace_id,
            &["verified"],
            "needs_review",
            note,
            "answer_reported_wrong",
            &now,
        )
        .await?;
        tx.commit().await?;
        let after: Option<String> = self
            .db
            .read("SELECT status FROM artifact_lifecycle WHERE artifact_id = ?1")
            .bind(artifact_id)
            .scalar_optional()
            .await?;
        Ok(before.as_deref() == Some("verified") && after.as_deref() == Some("needs_review"))
    }

    pub async fn submit_search_feedback(
        &self,
        workspace_id: &str,
        user_id: &str,
        kind: &str,
        query: &str,
        artifact_id: Option<&str>,
        note: &str,
    ) -> Result<StoredSearchFeedback> {
        self.purge_search_feedback(workspace_id).await?;
        if let Some(artifact_id) = artifact_id {
            let in_workspace = self
                .db
                .read("SELECT COUNT(*) FROM artifacts WHERE id = ?1 AND workspace_id = ?2")
                .bind(artifact_id)
                .bind(workspace_id)
                .scalar::<i64>()
                .await?
                > 0;
            if !in_workspace {
                repomemo_domain::bail_not_found!("That result was not found in this workspace.");
            }
        }
        let open = self
            .db
            .read("SELECT COUNT(*) FROM search_feedback WHERE workspace_id = ?1 AND user_id = ?2 AND status = 'open'")
            .bind(workspace_id)
            .bind(user_id)
            .scalar::<i64>()
            .await?;
        if open >= MAX_OPEN_PER_USER {
            repomemo_domain::bail_conflict!(
                "You already have {MAX_OPEN_PER_USER} open requests in this workspace. Wait for some to be answered."
            );
        }
        let id = Uuid::new_v4().to_string();
        self.db
            .write(
                r#"INSERT INTO search_feedback (id, workspace_id, user_id, kind, query, artifact_id, note, created_at)
               VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)"#,
            )
            .bind(&id)
            .bind(workspace_id)
            .bind(user_id)
            .bind(kind)
            .bind(query)
            .bind(artifact_id)
            .bind(note)
            .bind(Utc::now().to_rfc3339())
            .execute()
            .await?;
        self.search_feedback(workspace_id, &id).await
    }

    pub async fn search_feedback(&self, workspace_id: &str, id: &str) -> Result<StoredSearchFeedback> {
        self.db
            .read(format!(
                "{SELECT_FEEDBACK} WHERE feedback.id = ?1 AND feedback.workspace_id = ?2"
            ))
            .bind(id)
            .bind(workspace_id)
            .fetch_optional_as()
            .await?
            .ok_or_else(|| repomemo_domain::not_found!("That request was not found."))
    }

    /// The requests of a workspace, newest first: all of them (`only_user` none, for administrators) or one person's own.
    pub async fn list_search_feedback(
        &self,
        workspace_id: &str,
        only_user: Option<&str>,
        status: Option<&str>,
    ) -> Result<Vec<StoredSearchFeedback>> {
        self.purge_search_feedback(workspace_id).await?;
        Ok(self.db.read(format!(
            r#"{SELECT_FEEDBACK}
               WHERE feedback.workspace_id = ?1 AND (CAST(?2 AS TEXT) IS NULL OR feedback.user_id = ?2) AND (CAST(?3 AS TEXT) IS NULL OR feedback.status = ?3)
               ORDER BY feedback.created_at DESC, feedback.id LIMIT 200"#
        ))
        .bind(workspace_id)
        .bind(only_user)
        .bind(status)
        .fetch_all_as()
        .await?)
    }

    /// Closes a request: resolved with a file or a memory card of this workspace, or declined. An already closed request
    /// is a conflict, so two administrators cannot both answer it.
    pub async fn resolve_search_feedback(
        &self,
        workspace_id: &str,
        id: &str,
        resolver_id: &str,
        resolution_kind: Option<&str>,
        target_id: Option<&str>,
        note: &str,
    ) -> Result<StoredSearchFeedback> {
        let mut tx = self.db.begin().await?;
        if let (Some(kind), Some(target)) = (resolution_kind, target_id) {
            let table = if kind == "memory_card" {
                "memory_cards"
            } else {
                "artifacts"
            };
            let found = tx
                .query(format!(
                    "SELECT COUNT(*) FROM {table} WHERE id = ?1 AND workspace_id = ?2"
                ))
                .bind(target)
                .bind(workspace_id)
                .scalar::<i64>()
                .await?
                > 0;
            if !found {
                repomemo_domain::bail_not_found!("That evidence or memory card was not found in this workspace.");
            }
        }
        let changed = tx.query(
            r#"UPDATE search_feedback
               SET status = ?3, resolution_kind = ?4, resolution_id = ?5, resolved_by_user_id = ?6, resolved_note = ?7, resolved_at = ?8
               WHERE id = ?1 AND workspace_id = ?2 AND status = 'open'"#,
        )
        .bind(id)
        .bind(workspace_id)
        .bind(if resolution_kind.is_some() { "resolved" } else { "declined" })
        .bind(resolution_kind)
        .bind(target_id)
        .bind(resolver_id)
        .bind(note)
        .bind(Utc::now().to_rfc3339())
        .execute()
        .await?
        ;
        if changed == 0 {
            let exists = tx
                .query("SELECT COUNT(*) FROM search_feedback WHERE id = ?1 AND workspace_id = ?2")
                .bind(id)
                .bind(workspace_id)
                .scalar::<i64>()
                .await?
                > 0;
            if !exists {
                repomemo_domain::bail_not_found!("That request was not found.");
            }
            repomemo_domain::bail_conflict!("That request was already answered.");
        }
        tx.commit().await?;
        self.search_feedback(workspace_id, id).await
    }
}

#[cfg(test)]
mod tests {
    crate::tests_postgres::on_both! {
        async fn a_request_is_asked_answered_once_and_forgotten(storage) {
            let (user, workspace, file) = crate::tests_postgres::person_workspace_file(storage, "guide.md").await;
            let ask = |kind: &'static str, about: Option<String>| {
                let (workspace, user) = (workspace.clone(), user.clone());
                async move {
                    storage
                        .submit_search_feedback(&workspace, &user, kind, "How?", about.as_deref(), "note")
                        .await
                }
            };
            let first = ask("no_answer", None).await.unwrap();
            assert_eq!((first.user.unwrap().display_name.as_str(), first.status.as_str()), ("Me", "open"));
            let second = ask("unhelpful_result", Some(file.clone())).await.unwrap();
            assert_eq!(second.artifact_title.as_deref(), Some("guide.md"));
            assert!(ask("unhelpful_result", Some("elsewhere".to_owned())).await.is_err());

            let answer = |id: String, target: &'static str| {
                let (workspace, user, file) = (workspace.clone(), user.clone(), file.clone());
                async move {
                    let target = if target.is_empty() { file } else { target.to_owned() };
                    storage
                        .resolve_search_feedback(&workspace, &id, &user, Some("evidence"), Some(&target), "here")
                        .await
                }
            };
            assert!(answer(first.id.clone(), "nothing").await.is_err());
            let answered = answer(first.id.clone(), "").await.unwrap();
            assert_eq!(answered.resolution_title.as_deref(), Some("guide.md"));
            assert_eq!(answered.resolved_by.unwrap().email.as_deref(), Some("me@example.com"));
            assert!(answer(first.id.clone(), "").await.is_err());
            assert!(answer("nothing".to_owned(), "").await.is_err());

            let count = |person: Option<&'static str>, status: Option<&'static str>| {
                let workspace = workspace.clone();
                async move { storage.list_search_feedback(&workspace, person, status).await.unwrap().len() }
            };
            assert_eq!((count(None, None).await, count(None, Some("open")).await), (2, 1));
            assert_eq!(count(Some("someone"), None).await, 0);
            storage.db.write("UPDATE search_feedback SET created_at = '2020-01-01', resolved_at = NULL").execute().await.unwrap();
            assert_eq!(count(None, None).await, 0);

            // A wrong answer sends a verified file back to its reviewers, once.
            storage
                .db
                .write("INSERT INTO artifact_lifecycle (artifact_id, workspace_id, status, created_at, updated_at) VALUES (?1, ?2, 'verified', '', '')")
                .bind(&file)
                .bind(&workspace)
                .execute()
                .await
                .unwrap();
            assert!(storage.flag_answer_source(&workspace, &file, "wrong").await.unwrap());
            assert!(!storage.flag_answer_source(&workspace, &file, "wrong").await.unwrap());
        }
    }
}
