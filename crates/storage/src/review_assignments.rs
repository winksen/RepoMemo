//! Review ownership (V0.6.6): the accountable reviewer and next-review date of a file or memory card.

use super::*;

/// A reviewer and a due date for one item.
#[derive(Debug, Clone)]
pub struct ReviewAssignment {
    pub item_kind: String,
    pub item_id: String,
    pub workspace_id: String,
    pub reviewer: Option<SharedUser>,
    /// The reviewer's account is gone, deactivated or no longer in the workspace.
    pub reviewer_departed: bool,
    /// The name the reviewer had when assigned; shown when the account is gone.
    pub reviewer_label: Option<String>,
    pub next_review_at: Option<String>,
    pub last_reviewed_at: Option<String>,
    pub updated_at: String,
}

/// An item whose review date has passed, with what is needed to list it.
#[derive(Debug, Clone)]
pub struct DueReview {
    pub item_kind: String,
    pub item_id: String,
    pub workspace_id: String,
    pub title: String,
    pub detail: String,
    pub artifact_id: Option<String>,
    pub next_review_at: String,
}

const ASSIGNMENT_SELECT: &str = r#"
    SELECT a.item_kind, a.item_id, a.workspace_id, a.reviewer_user_id, a.reviewer_label, a.next_review_at,
           a.last_reviewed_at, a.updated_at,
           u.display_name AS reviewer_name, u.email AS reviewer_email, u.deactivated_at AS reviewer_deactivated,
           (SELECT COUNT(*) FROM workspace_memberships m
             WHERE m.workspace_id = a.workspace_id AND m.user_id = a.reviewer_user_id
               AND (m.expires_at IS NULL OR m.expires_at > ?1)) AS reviewer_member
    FROM review_assignments AS a
    LEFT JOIN users AS u ON u.id = a.reviewer_user_id
"#;

fn assignment(row: &db::DbRow) -> Result<ReviewAssignment, sqlx::Error> {
    let reviewer_id: Option<String> = row.get(3)?;
    let label: Option<String> = row.get(4)?;
    let deactivated: Option<String> = row.get(10)?;
    let member: i64 = row.get(11)?;
    let departed =
        reviewer_id.is_none() && label.is_some() || deactivated.is_some() || (reviewer_id.is_some() && member == 0);
    Ok(ReviewAssignment {
        item_kind: row.get(0)?,
        item_id: row.get(1)?,
        workspace_id: row.get(2)?,
        reviewer: match reviewer_id {
            Some(id) => Some(SharedUser {
                id,
                display_name: row.get(8)?,
                email: row.get(9)?,
            }),
            None => None,
        },
        reviewer_departed: departed,
        reviewer_label: label,
        next_review_at: row.get(5)?,
        last_reviewed_at: row.get(6)?,
        updated_at: row.get(7)?,
    })
}

impl StorageEngine {
    /// Every assignment in a workspace, by `(kind, id)`.
    pub async fn review_assignments(&self, workspace_id: &str) -> Result<HashMap<(String, String), ReviewAssignment>> {
        let rows = self
            .db
            .read(format!("{ASSIGNMENT_SELECT} WHERE a.workspace_id = ?2"))
            .bind(Utc::now().to_rfc3339())
            .bind(workspace_id)
            .fetch_all()
            .await?;
        Ok(rows
            .iter()
            .map(|row| assignment(row).map(|found| ((found.item_kind.clone(), found.item_id.clone()), found)))
            .collect::<Result<_, _>>()?)
    }

    pub async fn review_assignment(&self, kind: &str, item_id: &str) -> Result<Option<ReviewAssignment>> {
        let row = self
            .db
            .read(format!("{ASSIGNMENT_SELECT} WHERE a.item_kind = ?2 AND a.item_id = ?3"))
            .bind(Utc::now().to_rfc3339())
            .bind(kind)
            .bind(item_id)
            .fetch_optional()
            .await?;
        Ok(row.as_ref().map(assignment).transpose()?)
    }

    /// Sets the reviewer and the next review date together (either may be cleared). The reviewer must already have been
    /// checked against the workspace by the caller.
    pub async fn set_review_assignment(
        &self,
        workspace_id: &str,
        kind: &str,
        item_id: &str,
        reviewer_user_id: Option<&str>,
        next_review_at: Option<&str>,
        assigned_by: &str,
    ) -> Result<()> {
        let label = match reviewer_user_id {
            Some(id) => {
                self.db
                    .read("SELECT display_name FROM users WHERE id = ?1")
                    .bind(id)
                    .scalar_optional::<String>()
                    .await?
            }
            None => None,
        };
        self.db.write(
            r#"INSERT INTO review_assignments
                 (item_kind, item_id, workspace_id, reviewer_user_id, reviewer_label, next_review_at, assigned_by_user_id, updated_at)
               VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
               ON CONFLICT(item_kind, item_id) DO UPDATE SET
                 reviewer_user_id = excluded.reviewer_user_id, reviewer_label = excluded.reviewer_label,
                 next_review_at = excluded.next_review_at, assigned_by_user_id = excluded.assigned_by_user_id,
                 updated_at = excluded.updated_at"#,
        )
        .bind(kind)
        .bind(item_id)
        .bind(workspace_id)
        .bind(reviewer_user_id)
        .bind(label)
        .bind(next_review_at)
        .bind(assigned_by)
        .bind(Utc::now().to_rfc3339())
        .execute()
        .await?;
        Ok(())
    }

    /// Records that the item was reviewed now and sets (or clears) the next date. The assignment must exist.
    pub async fn complete_review(&self, kind: &str, item_id: &str, next_review_at: Option<&str>) -> Result<()> {
        let now = Utc::now().to_rfc3339();
        let changed = self.db.write(
            "UPDATE review_assignments SET last_reviewed_at = ?3, next_review_at = ?4, updated_at = ?3 WHERE item_kind = ?1 AND item_id = ?2",
        )
        .bind(kind)
        .bind(item_id)
        .bind(&now)
        .bind(next_review_at)
        .execute()
        .await?;
        if changed == 0 {
            repomemo_domain::bail_not_found!("Nobody is assigned to review that yet.");
        }
        Ok(())
    }

    /// Items of a workspace whose review date has passed, oldest due first. Items that no longer exist are not listed.
    pub async fn due_reviews(&self, workspace_id: &str) -> Result<Vec<DueReview>> {
        let now = Utc::now().to_rfc3339();
        let rows = self
            .db
            .read(
                r#"
            SELECT a.item_kind, a.item_id, a.workspace_id, a.next_review_at,
                   COALESCE(artifact.title, card.title) AS title,
                   COALESCE(artifact.path, '') AS detail,
                   artifact.id AS artifact_id
            FROM review_assignments AS a
            LEFT JOIN artifacts AS artifact ON a.item_kind = 'evidence' AND artifact.id = a.item_id
            LEFT JOIN memory_cards AS card ON a.item_kind = 'memory_card' AND card.id = a.item_id
            WHERE a.workspace_id = ?1 AND a.next_review_at IS NOT NULL AND a.next_review_at <= ?2
              AND COALESCE(artifact.id, card.id) IS NOT NULL
            ORDER BY a.next_review_at ASC, a.item_id ASC
            "#,
            )
            .bind(workspace_id)
            .bind(&now)
            .fetch_all()
            .await?;
        Ok(rows.iter().map(due_review).collect::<Result<_, _>>()?)
    }

    /// Items whose review date has passed and whose reviewer is this person, across the workspaces they can still open.
    pub async fn due_reviews_for(&self, user_id: &str) -> Result<Vec<(DueReview, String)>> {
        let now = Utc::now().to_rfc3339();
        let rows = self
            .db
            .read(
                r#"
            SELECT a.item_kind, a.item_id, a.workspace_id, a.next_review_at,
                   COALESCE(artifact.title, card.title) AS title,
                   COALESCE(artifact.path, '') AS detail,
                   artifact.id AS artifact_id,
                   workspaces.name AS workspace_name
            FROM review_assignments AS a
            JOIN workspaces ON workspaces.id = a.workspace_id
            JOIN workspace_memberships AS membership
              ON membership.workspace_id = a.workspace_id AND membership.user_id = ?1
             AND (membership.expires_at IS NULL OR membership.expires_at > ?2)
            LEFT JOIN artifacts AS artifact ON a.item_kind = 'evidence' AND artifact.id = a.item_id
            LEFT JOIN memory_cards AS card ON a.item_kind = 'memory_card' AND card.id = a.item_id
            WHERE a.reviewer_user_id = ?1 AND a.next_review_at IS NOT NULL AND a.next_review_at <= ?2
              AND COALESCE(artifact.id, card.id) IS NOT NULL
            ORDER BY a.next_review_at ASC, a.item_id ASC
            LIMIT 200
            "#,
            )
            .bind(user_id)
            .bind(&now)
            .fetch_all()
            .await?;
        Ok(rows
            .iter()
            .map(|row| Ok((due_review(row)?, row.get(7)?)))
            .collect::<Result<_, sqlx::Error>>()?)
    }
}

fn due_review(row: &db::DbRow) -> Result<DueReview, sqlx::Error> {
    Ok(DueReview {
        item_kind: row.get(0)?,
        item_id: row.get(1)?,
        workspace_id: row.get(2)?,
        next_review_at: row.get(3)?,
        title: row.get(4)?,
        detail: row.get(5)?,
        artifact_id: row.get(6)?,
    })
}

/// A reviewer who is owed a reminder for an item whose date has passed (V0.6.7).
#[derive(Debug, Clone)]
pub struct ReminderCandidate {
    pub item_kind: String,
    pub item_id: String,
    pub workspace_id: String,
    pub user_id: String,
    pub email: String,
    pub display_name: String,
    pub title: String,
    pub next_review_at: String,
}

impl StorageEngine {
    /// Reviewers owed a reminder now: the item is due, the reviewer is an active member who can edit and has not
    /// snoozed it, and no reminder about this date went out in the last `window_days`. Moving the date makes the item
    /// eligible again at once.
    pub async fn reminder_candidates(&self, window_days: i64) -> Result<Vec<ReminderCandidate>> {
        let now = Utc::now();
        let archived = dialect::json_text(self.db.backend(), "settings_json", "$.archived_at");
        let rows = self
            .db
            .read(format!(
                r#"
            SELECT a.item_kind, a.item_id, a.workspace_id, a.reviewer_user_id AS user_id, u.email, u.display_name,
                   COALESCE(artifact.title, card.title) AS title, a.next_review_at
            FROM review_assignments AS a
            JOIN users AS u ON u.id = a.reviewer_user_id AND u.deactivated_at IS NULL
            JOIN workspace_memberships AS m
              ON m.workspace_id = a.workspace_id AND m.user_id = a.reviewer_user_id AND m.role != 'viewer'
             AND (m.expires_at IS NULL OR m.expires_at > ?1)
            LEFT JOIN artifacts AS artifact ON a.item_kind = 'evidence' AND artifact.id = a.item_id
            LEFT JOIN memory_cards AS card ON a.item_kind = 'memory_card' AND card.id = a.item_id
            LEFT JOIN review_reminders AS r
              ON r.item_kind = a.item_kind AND r.item_id = a.item_id AND r.user_id = a.reviewer_user_id
            WHERE a.next_review_at IS NOT NULL AND a.next_review_at <= ?1
              AND COALESCE(artifact.id, card.id) IS NOT NULL
              AND (r.last_sent_at IS NULL OR r.due_at IS DISTINCT FROM a.next_review_at OR r.last_sent_at <= ?2)
              AND a.workspace_id NOT IN (SELECT id FROM workspaces WHERE {archived} IS NOT NULL)
              AND NOT EXISTS (
                SELECT 1 FROM review_snoozes AS s
                WHERE s.user_id = a.reviewer_user_id AND s.workspace_id = a.workspace_id
                  AND s.item_kind = a.item_kind AND s.item_id = a.item_id AND s.until > ?1)
            ORDER BY a.next_review_at ASC, a.item_id ASC
            LIMIT 500
            "#
            ))
            .bind(now.to_rfc3339())
            .bind((now - chrono::Duration::days(window_days)).to_rfc3339())
            .fetch_all_as::<(String, String, String, String, String, String, String, String)>()
            .await?;
        Ok(rows
            .into_iter()
            .map(
                |(item_kind, item_id, workspace_id, user_id, email, display_name, title, next_review_at)| {
                    ReminderCandidate {
                        item_kind,
                        item_id,
                        workspace_id,
                        user_id,
                        email,
                        display_name,
                        title,
                        next_review_at,
                    }
                },
            )
            .collect())
    }

    /// Notes that a reminder about this date went to this reviewer now.
    pub async fn record_reminder(&self, candidate: &ReminderCandidate) -> Result<()> {
        self.db
            .write(
                r#"INSERT INTO review_reminders (item_kind, item_id, user_id, workspace_id, due_at, last_sent_at)
               VALUES (?1, ?2, ?3, ?4, ?5, ?6)
               ON CONFLICT(item_kind, item_id, user_id) DO UPDATE SET
                 due_at = excluded.due_at, last_sent_at = excluded.last_sent_at"#,
            )
            .bind(&candidate.item_kind)
            .bind(&candidate.item_id)
            .bind(&candidate.user_id)
            .bind(&candidate.workspace_id)
            .bind(&candidate.next_review_at)
            .bind(Utc::now().to_rfc3339())
            .execute()
            .await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    crate::tests_postgres::on_both! {
        async fn a_due_review_is_listed_reminded_once_and_completed(storage) {
            let (user, workspace, file) = crate::tests_postgres::person_workspace_file(storage, "guide.md").await;
            storage.db.write("INSERT INTO workspace_memberships (workspace_id, user_id, role, created_at, updated_at) VALUES (?1, ?2, 'owner', '', '')")
                .bind(&workspace).bind(&user).execute().await.unwrap();
            let past = "2000-01-01T00:00:00+00:00";
            storage.set_review_assignment(&workspace, "evidence", &file, Some(&user), Some(past), &user).await.unwrap();
            let found = storage.review_assignment("evidence", &file).await.unwrap().unwrap();
            assert_eq!((found.reviewer.unwrap().display_name.as_str(), found.reviewer_departed), ("Me", false));
            assert_eq!(storage.review_assignments(&workspace).await.unwrap().len(), 1);
            assert_eq!(storage.due_reviews(&workspace).await.unwrap()[0].title, "guide.md");
            assert_eq!(storage.due_reviews_for(&user).await.unwrap()[0].1, "Files");
            let owed = storage.reminder_candidates(7).await.unwrap();
            assert_eq!(owed.len(), 1);
            storage.record_reminder(&owed[0]).await.unwrap();
            assert!(storage.reminder_candidates(7).await.unwrap().is_empty());
            storage.complete_review("evidence", &file, None).await.unwrap();
            assert!(storage.due_reviews(&workspace).await.unwrap().is_empty());
            assert!(storage.complete_review("evidence", "nothing", None).await.is_err());
        }
    }
}
