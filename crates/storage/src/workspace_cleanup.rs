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

impl StorageEngine {
    /// Removes everything stored in the workspace, for good. `confirm_name` must be the workspace's name.
    pub async fn empty_workspace(&self, workspace_id: &str, confirm_name: &str) -> Result<()> {
        let mut tx = self.db.writer().begin().await?;
        let name = sqlx::query_scalar::<_, String>("SELECT name FROM workspaces WHERE id = ?1")
            .bind(workspace_id)
            .fetch_optional(&mut *tx)
            .await?
            .ok_or_else(|| repomemo_domain::not_found!("Workspace was not found."))?;
        if name != confirm_name {
            repomemo_domain::bail_invalid!("Type the workspace's name exactly to confirm the cleanup.");
        }
        sqlx::query(
            "DELETE FROM artifact_index_failures WHERE artifact_id IN (SELECT id FROM artifacts WHERE workspace_id = ?1)",
        )
        .bind(workspace_id)
        .execute(&mut *tx)
        .await?;
        for table in CONTENT_TABLES {
            sqlx::query(sqlx::AssertSqlSafe(format!(
                "DELETE FROM {table} WHERE workspace_id = ?1"
            )))
            .bind(workspace_id)
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await?;
        self.vectors.forget(workspace_id);
        self.vector_changes.touch_everything(workspace_id);
        Ok(())
    }
}
