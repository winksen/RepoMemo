//! Daily-knowledge state of the 0.6 line: the checklist's facts and a person's dismissal of it (V0.6.1).

use super::*;

/// What exists in a workspace, counted for the first-value checklist.
#[derive(Debug, Clone, Default)]
pub struct OnboardingFacts {
    pub artifacts: i64,
    /// Files that are searchable: indexed.
    pub indexed: i64,
    /// Memory cards citing at least one passage or file.
    pub cited_cards: i64,
    pub members: i64,
}

impl StorageEngine {
    pub async fn onboarding_facts(&self, workspace_id: &str) -> Result<OnboardingFacts> {
        let (artifacts, indexed) = self
            .db
            .read("SELECT COUNT(*), CAST(COALESCE(SUM(CASE WHEN indexed_at IS NOT NULL THEN 1 ELSE 0 END), 0) AS BIGINT) FROM artifacts WHERE workspace_id = ?1")
            .bind(workspace_id)
            .fetch_one_as::<(i64, i64)>()
            .await?;
        let cited_cards = self
            .db
            .read(
                r#"SELECT COUNT(DISTINCT links.from_id) FROM links
               JOIN memory_cards ON memory_cards.id = links.from_id
               WHERE links.workspace_id = ?1 AND links.from_type = 'memory_card'"#,
            )
            .bind(workspace_id)
            .scalar::<i64>()
            .await?;
        let members = self
            .db
            .read("SELECT COUNT(*) FROM workspace_memberships WHERE workspace_id = ?1")
            .bind(workspace_id)
            .scalar::<i64>()
            .await?;
        Ok(OnboardingFacts {
            artifacts,
            indexed,
            cited_cards,
            members,
        })
    }

    pub async fn onboarding_dismissed(&self, user_id: &str, workspace_id: &str) -> Result<bool> {
        Ok(self
            .db
            .read("SELECT COUNT(*) FROM onboarding_dismissals WHERE user_id = ?1 AND workspace_id = ?2")
            .bind(user_id)
            .bind(workspace_id)
            .scalar::<i64>()
            .await?
            > 0)
    }

    /// Hides the checklist from this person (`true`) or shows it again (`false`).
    pub async fn set_onboarding_dismissed(&self, user_id: &str, workspace_id: &str, dismissed: bool) -> Result<()> {
        if dismissed {
            self.db.write(
                "INSERT INTO onboarding_dismissals (user_id, workspace_id, dismissed_at) VALUES (?1, ?2, ?3) ON CONFLICT (user_id, workspace_id) DO UPDATE SET dismissed_at = excluded.dismissed_at",
            )
            .bind(user_id)
            .bind(workspace_id)
            .bind(Utc::now().to_rfc3339())
            .execute()
            .await?;
        } else {
            self.db
                .write("DELETE FROM onboarding_dismissals WHERE user_id = ?1 AND workspace_id = ?2")
                .bind(user_id)
                .bind(workspace_id)
                .execute()
                .await?;
        }
        Ok(())
    }
}

/// A file marked *needs review* whose owner is the person (V0.6.2), with the workspace it is in.
#[derive(Debug, Clone)]
pub struct OwnedReview {
    pub workspace_id: String,
    pub workspace_name: String,
    pub artifact_id: String,
    pub title: String,
    pub reason: String,
    pub since: String,
}

impl StorageEngine {
    /// The files waiting for this person's review across workspaces they can still open: they own the file, its state
    /// is *needs review*, and their membership has not ended. A workspace they left or lost drops out here, so a count
    /// built from this cannot reveal it.
    pub async fn evidence_reviews_owned_by(&self, user_id: &str) -> Result<Vec<OwnedReview>> {
        let rows = self
            .db
            .read(
                r#"
            SELECT lifecycle.workspace_id, workspaces.name AS workspace_name, artifacts.id AS artifact_id,
                   artifacts.title, lifecycle.review_note, lifecycle.updated_at
            FROM artifact_lifecycle AS lifecycle
            JOIN artifacts ON artifacts.id = lifecycle.artifact_id
            JOIN workspaces ON workspaces.id = lifecycle.workspace_id
            JOIN workspace_memberships AS membership
              ON membership.workspace_id = lifecycle.workspace_id AND membership.user_id = ?1
             AND (membership.expires_at IS NULL OR membership.expires_at > ?2)
            WHERE lifecycle.owner_user_id = ?1 AND lifecycle.status = 'needs_review'
            ORDER BY lifecycle.updated_at ASC, artifacts.title ASC, artifacts.id ASC
            LIMIT 200
            "#,
            )
            .bind(user_id)
            .bind(Utc::now().to_rfc3339())
            .fetch_all_as::<(String, String, String, String, String, String)>()
            .await?;
        Ok(rows
            .into_iter()
            .map(
                |(workspace_id, workspace_name, artifact_id, title, reason, since)| OwnedReview {
                    workspace_id,
                    workspace_name,
                    artifact_id,
                    title,
                    reason,
                    since,
                },
            )
            .collect())
    }

    /// Unread mentions of this person in workspaces they can still open.
    pub async fn unread_mentions_for(&self, user_id: &str) -> Result<Vec<SharedNotification>> {
        let rows = self
            .db
            .read(
                r#"
            SELECT n.id, n.workspace_id, n.notification_type, n.title, n.body, n.href, n.read_at, n.created_at
            FROM workspace_notifications AS n
            JOIN workspace_memberships AS membership
              ON membership.workspace_id = n.workspace_id AND membership.user_id = ?1
             AND (membership.expires_at IS NULL OR membership.expires_at > ?2)
            WHERE n.user_id = ?1 AND n.notification_type = 'evidence_mention' AND n.read_at IS NULL
            ORDER BY n.created_at DESC, n.id DESC
            LIMIT 100
            "#,
            )
            .bind(user_id)
            .bind(Utc::now().to_rfc3339())
            .fetch_all_as::<SharedNotificationRow>()
            .await?;
        Ok(rows.into_iter().map(SharedNotification::from).collect())
    }
}

#[cfg(test)]
mod tests {
    crate::tests_postgres::on_both! {
        async fn the_checklist_and_what_waits_for_a_person(storage) {
            let (user, workspace, file) = crate::tests_postgres::person_workspace_file(storage, "guide.md").await;
            storage.db.write("INSERT INTO workspace_memberships (workspace_id, user_id, role, created_at, updated_at) VALUES (?1, ?2, 'owner', '', '')")
                .bind(&workspace).bind(&user).execute().await.unwrap();
            storage.db.write("INSERT INTO artifact_lifecycle (artifact_id, workspace_id, status, owner_user_id, review_note, created_at, updated_at) VALUES (?1, ?2, 'needs_review', ?3, 'old', '', '')")
                .bind(&file).bind(&workspace).bind(&user).execute().await.unwrap();
            let facts = storage.onboarding_facts(&workspace).await.unwrap();
            assert_eq!((facts.artifacts, facts.indexed, facts.cited_cards, facts.members), (1, 0, 0, 1));
            storage.set_onboarding_dismissed(&user, &workspace, true).await.unwrap();
            assert!(storage.onboarding_dismissed(&user, &workspace).await.unwrap());
            storage.set_onboarding_dismissed(&user, &workspace, false).await.unwrap();
            assert!(!storage.onboarding_dismissed(&user, &workspace).await.unwrap());
            assert_eq!(storage.evidence_reviews_owned_by(&user).await.unwrap()[0].reason, "old");
            assert!(storage.unread_mentions_for(&user).await.unwrap().is_empty());
        }
    }
}
