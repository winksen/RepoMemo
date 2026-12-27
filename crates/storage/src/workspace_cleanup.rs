//! Full cleanup of a workspace: everything stored in it goes, the workspace itself stays with its members and settings
//! (models, abilities, task labels and states, destinations) and its activity trail. Nothing goes to trash; stored file
//! contents nothing else refers to are removed by the next blob collection.

use crate::*;

/// The content tables, in an order the foreign keys accept. Each is emptied for the one workspace; what hangs off a row
/// (passages, comments, chat turns and so on) goes with it.
const CONTENT_TABLES: &[&str] = &[
    "links",
    "trash_items",
    "publications",
    "search_feedback",
    "search_checks",
    "search_log",
    "workspace_health_actions",
    "review_assignments",
    "review_reminders",
    "review_snoozes",
    "memory_cards",
    "agent_routines",
    "agent_runs",
    "agent_run_reservations",
    "agent_corrections",
    "agent_conversation_shares",
    "assistant_conversations",
    "agent_personal_memory",
    "agent_upkeep_findings",
    "cairn_briefs",
    "recurring_tasks",
    "task_imports",
    "task_reminders",
    "task_dependencies",
    "task_references",
    "task_comments",
    "workspace_task_checklist_items",
    "workspace_tasks",
    "workspace_task_tombstones",
    "project_updates",
    "project_milestones",
    "project_references",
    "workspace_projects",
    "saved_task_views",
    "workspace_saved_searches",
    "outbound_deliveries",
    "workspace_notifications",
    "connector_quarantine",
    "indexing_jobs",
    "artifacts",
    "folders",
    "sources",
];

/// What a workspace has many rows of: deleted a few at a time when the workspace goes. The rest goes with the workspace.
const DELETED_IN_STEPS: &[&str] = &["chunks", "symbols", "links", "artifacts", "workspace_activity"];

/// Rows deleted in one transaction.
const DELETED_AT_ONCE: i64 = 500;

/// The mark of a workspace that is being deleted, in its settings.
const DELETING_SETTING: &str = "deleting_since";

impl StorageEngine {
    /// Deletes a workspace for good.
    pub async fn delete_workspace(&self, workspace_id: &str) -> Result<()> {
        self.begin_workspace_deletion(workspace_id).await?;
        self.finish_workspace_deletion(workspace_id).await
    }

    /// Takes a workspace away from everyone (V0.12.133): nobody can open it from here on and background work leaves it alone.
    /// [`finish_workspace_deletion`](Self::finish_workspace_deletion) removes what is in it.
    pub async fn begin_workspace_deletion(&self, workspace_id: &str) -> Result<()> {
        let now = serde_json::json!(chrono::Utc::now().to_rfc3339());
        self.set_workspace_setting(workspace_id, DELETING_SETTING, now.clone())
            .await?;
        self.set_workspace_setting(workspace_id, workspace_archive::ARCHIVED_SETTING, now)
            .await?;
        let mut tx = self.db.begin().await?;
        // These name one of two kinds, so no constraint takes them along with the workspace.
        tx.query("DELETE FROM identity_group_grants WHERE scope = 'workspace' AND target_id = ?1")
            .bind(workspace_id)
            .execute()
            .await?;
        tx.query("DELETE FROM invitations WHERE target_type = 'workspace' AND target_id = ?1")
            .bind(workspace_id)
            .execute()
            .await?;
        for table in [
            "workspace_organizations",
            "workspace_membership_removals",
            "workspace_memberships",
        ] {
            tx.query(format!("DELETE FROM {table} WHERE workspace_id = ?1"))
                .bind(workspace_id)
                .execute()
                .await?;
        }
        tx.commit().await?;
        self.vectors.forget(workspace_id);
        self.vector_changes.touch_everything(workspace_id);
        Ok(())
    }

    /// Removes a workspace whose deletion began, in small transactions, so other people keep working meanwhile.
    pub async fn finish_workspace_deletion(&self, workspace_id: &str) -> Result<()> {
        for table in DELETED_IN_STEPS {
            loop {
                let deleted = self
                    .db
                    .write(format!(
                        "DELETE FROM {table} WHERE id IN (SELECT id FROM {table} WHERE workspace_id = ?1 LIMIT ?2)"
                    ))
                    .bind(workspace_id)
                    .bind(DELETED_AT_ONCE)
                    .execute()
                    .await?;
                if deleted == 0 {
                    break;
                }
            }
        }
        self.db
            .write("DELETE FROM workspaces WHERE id = ?1")
            .bind(workspace_id)
            .execute()
            .await?;
        Ok(())
    }

    /// The workspaces whose deletion began and did not end, because the server stopped.
    pub async fn unfinished_workspace_deletions(&self) -> Result<Vec<String>> {
        let deleting = dialect::json_text(self.db.backend(), "settings_json", "$.deleting_since");
        Ok(self
            .db
            .read(format!("SELECT id FROM workspaces WHERE {deleting} IS NOT NULL"))
            .scalar_all()
            .await?)
    }

    /// Removes everything stored in the workspace, for good. `confirm_name` must be the workspace's name.
    pub async fn empty_workspace(&self, workspace_id: &str, confirm_name: &str) -> Result<()> {
        let mut tx = self.db.begin().await?;
        let name = tx
            .query("SELECT name FROM workspaces WHERE id = ?1")
            .bind(workspace_id)
            .scalar_optional::<String>()
            .await?
            .ok_or_else(|| repomemo_domain::not_found!("Workspace was not found."))?;
        if name != confirm_name {
            repomemo_domain::bail_invalid!("Type the workspace's name exactly to confirm the cleanup.");
        }
        tx.query(
            "DELETE FROM artifact_index_failures WHERE artifact_id IN (SELECT id FROM artifacts WHERE workspace_id = ?1)",
        )
        .bind(workspace_id)
        .execute()
        .await?;
        for table in CONTENT_TABLES {
            tx.query(format!("DELETE FROM {table} WHERE workspace_id = ?1"))
                .bind(workspace_id)
                .execute()
                .await?;
        }
        tx.commit().await?;
        self.vectors.forget(workspace_id);
        self.vector_changes.touch_everything(workspace_id);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::tests_postgres::{add_passage, on_both, person_workspace_file};

    on_both! {
        async fn a_workspace_is_closed_at_once_and_its_content_goes_in_steps(storage) {
            let (person, workspace, file) = person_workspace_file(storage, "guide.md").await;
            add_passage(storage, &workspace, &file, "Harbour", "The harbour closes at six").await;
            storage.begin_workspace_deletion(&workspace).await.unwrap();
            assert!(storage.workspace_role_for_user(&person, &workspace).await.unwrap().is_none());
            assert!(storage.workspace_is_archived(&workspace).await.unwrap());
            assert_eq!(storage.count_for_workspace("chunks", &workspace).await.unwrap(), 1, "still there");
            assert_eq!(storage.unfinished_workspace_deletions().await.unwrap(), std::slice::from_ref(&workspace));

            storage.finish_workspace_deletion(&workspace).await.unwrap();
            for table in ["chunks", "artifacts", "sources"] {
                assert_eq!(storage.count_for_workspace(table, &workspace).await.unwrap(), 0, "{table}");
            }
            assert!(storage.unfinished_workspace_deletions().await.unwrap().is_empty());
            assert!(storage.delete_workspace(&workspace).await.is_err(), "it is gone");
        }
    }
}
