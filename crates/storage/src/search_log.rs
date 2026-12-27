//! What people searched for (V0.14.124).

use super::*;

/// How long a search is kept.
pub const SEARCH_LOG_DAYS: i64 = 90;
/// The recent and the frequent searches offered to a person.
const OFFERED: usize = 5;

impl StorageEngine {
    /// Keeps a search someone made and how many results it had, and drops what is older than [`SEARCH_LOG_DAYS`].
    pub async fn log_search(&self, workspace_id: &str, user_id: &str, query: &str, results: i64) -> Result<()> {
        let query = query.split_whitespace().collect::<Vec<_>>().join(" ");
        if query.is_empty() {
            return Ok(());
        }
        let now = Utc::now();
        self.db
            .write("DELETE FROM search_log WHERE workspace_id = ?1 AND created_at < ?2")
            .bind(workspace_id)
            .bind((now - chrono::Duration::days(SEARCH_LOG_DAYS)).to_rfc3339())
            .execute()
            .await?;
        self.db
            .write(
                "INSERT INTO search_log (id, workspace_id, user_id, query, results, created_at) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            )
            .bind(Uuid::new_v4().to_string())
            .bind(workspace_id)
            .bind(user_id)
            .bind(query)
            .bind(results)
            .bind(now.to_rfc3339())
            .execute()
            .await?;
        Ok(())
    }

    /// A person's own searches: the last ones, and those made more than once.
    pub async fn search_history(&self, workspace_id: &str, user_id: &str) -> Result<repomemo_domain::SearchHistory> {
        let newest: Vec<String> = self
            .db
            .read(
                "SELECT query FROM search_log WHERE workspace_id = ?1 AND user_id = ?2 \
                 ORDER BY created_at DESC LIMIT 500",
            )
            .bind(workspace_id)
            .bind(user_id)
            .scalar_all()
            .await?;
        let mut order: Vec<(String, usize)> = Vec::new();
        for query in newest {
            match order.iter_mut().find(|(kept, _)| kept.eq_ignore_ascii_case(&query)) {
                Some((_, count)) => *count += 1,
                None => order.push((query, 1)),
            }
        }
        let recent: Vec<String> = order.iter().take(OFFERED).map(|(query, _)| query.clone()).collect();
        // A stable sort: of two as frequent, the newer comes first.
        order.sort_by(|left, right| right.1.cmp(&left.1));
        let frequent = order
            .into_iter()
            .filter(|(query, count)| *count > 1 && !recent.contains(query))
            .take(OFFERED)
            .map(|(query, _)| query)
            .collect();
        Ok(repomemo_domain::SearchHistory { recent, frequent })
    }

    /// Forgets what a person searched for in a workspace.
    pub async fn clear_search_history(&self, workspace_id: &str, user_id: &str) -> Result<()> {
        self.db
            .write("DELETE FROM search_log WHERE workspace_id = ?1 AND user_id = ?2")
            .bind(workspace_id)
            .bind(user_id)
            .execute()
            .await?;
        Ok(())
    }
}
