//! Archived workspaces: kept whole and read-only. The mark is `archived_at` in the workspace's settings, so it needs no
//! migration; background work leaves such a workspace alone.

use crate::*;

pub(crate) const ARCHIVED_SETTING: &str = "archived_at";

/// The ids of the archived workspaces, for `workspace_id NOT IN (...)` in the queries of background work.
pub(crate) fn archived_workspace_ids(backend: dialect::Backend) -> String {
    let archived_at = dialect::json_text(backend, "settings_json", "$.archived_at");
    format!("SELECT id FROM workspaces WHERE {archived_at} IS NOT NULL")
}

impl StorageEngine {
    pub async fn workspace_is_archived(&self, workspace_id: &str) -> Result<bool> {
        Ok(self
            .db
            .read(format!(
                "SELECT COUNT(*) FROM workspaces WHERE id = ?1 AND id IN ({})",
                archived_workspace_ids(self.db.backend())
            ))
            .bind(workspace_id)
            .scalar::<i64>()
            .await?
            > 0)
    }

    /// Archives or restores a workspace and returns when it was archived. Archiving twice keeps the first date.
    pub async fn set_workspace_archived(&self, workspace_id: &str, archived: bool) -> Result<Option<String>> {
        let current = self
            .workspace_settings(workspace_id)
            .await?
            .get(ARCHIVED_SETTING)
            .and_then(|value| value.as_str().map(str::to_owned));
        let at = archived.then(|| current.unwrap_or_else(|| chrono::Utc::now().to_rfc3339()));
        self.set_workspace_setting(workspace_id, ARCHIVED_SETTING, serde_json::json!(at))
            .await?;
        Ok(at)
    }
}
