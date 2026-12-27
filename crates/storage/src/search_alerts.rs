//! Saved searches someone asked to be told about (V0.14.125).

use super::*;

impl StorageEngine {
    /// Turns the alert of a saved search on or off for a person. Turning it on starts from now.
    pub async fn set_search_alert(&self, search_id: &str, user_id: &str, on: bool) -> Result<()> {
        let sql = if on {
            "INSERT INTO search_alerts (search_id, user_id, checked_at) VALUES (?1, ?2, ?3) \
             ON CONFLICT (search_id, user_id) DO NOTHING"
        } else {
            "DELETE FROM search_alerts WHERE search_id = ?1 AND user_id = ?2 AND ?3 <> ''"
        };
        self.db
            .write(sql)
            .bind(search_id)
            .bind(user_id)
            .bind(Utc::now().to_rfc3339())
            .execute()
            .await?;
        Ok(())
    }

    /// The saved searches of a workspace a person is told about.
    pub async fn alerted_searches(&self, workspace_id: &str, user_id: &str) -> Result<Vec<String>> {
        Ok(self
            .db
            .read(
                "SELECT alerts.search_id FROM search_alerts AS alerts \
                 JOIN workspace_saved_searches AS search ON search.id = alerts.search_id \
                 WHERE search.workspace_id = ?1 AND alerts.user_id = ?2",
            )
            .bind(workspace_id)
            .bind(user_id)
            .scalar_all()
            .await?)
    }

    /// The alerts not looked at since `before`: the search, the person and when it was last looked at.
    pub async fn due_search_alerts(&self, before: &str) -> Result<Vec<(String, String, String)>> {
        Ok(self
            .db
            .read(
                "SELECT search_id, user_id, checked_at FROM search_alerts WHERE checked_at <= ?1 \
                 ORDER BY checked_at LIMIT 200",
            )
            .bind(before)
            .fetch_all_as()
            .await?)
    }

    /// Moves an alert's mark forward. False when another pass moved it first.
    pub async fn claim_search_alert(&self, search_id: &str, user_id: &str, seen: &str) -> Result<bool> {
        let changed = self
            .db
            .write(
                "UPDATE search_alerts SET checked_at = ?4 WHERE search_id = ?1 AND user_id = ?2 AND checked_at = ?3",
            )
            .bind(search_id)
            .bind(user_id)
            .bind(seen)
            .bind(Utc::now().to_rfc3339())
            .execute()
            .await?;
        Ok(changed > 0)
    }
}
