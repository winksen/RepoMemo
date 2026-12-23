//! Stored AI usage and the workspace's own limit (V0.8.13).

use super::*;

/// What the server did on its own for one workspace and one kind of work over a period (V0.11.82).
#[derive(Debug, Clone, serde::Serialize)]
pub struct BackgroundUsage {
    pub organization_name: String,
    pub workspace_name: String,
    pub kind: String,
    pub calls: i64,
    pub refused: i64,
    /// Estimated: providers report none for search vectors or image descriptions.
    pub tokens: i64,
}

/// What a request to spend calls was told.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AiSpend {
    pub allowed: bool,
    /// The limit that applied (0 is none) and where it came from.
    pub limit: u32,
    pub limit_source: &'static str,
    /// Calls made today across all kinds, including this one when it was allowed.
    pub spent_today: i64,
}

/// One kind of call on one day.
#[derive(Debug, Clone)]
pub struct AiUsageRow {
    pub day: String,
    pub kind: String,
    pub calls: i64,
    pub refused: i64,
}

fn today() -> String {
    Utc::now().format("%Y-%m-%d").to_string()
}

impl StorageEngine {
    /// The limit a workspace set for itself, if it did (0 is no limit).
    pub async fn workspace_ai_limit(&self, workspace_id: &str) -> Result<Option<u32>> {
        let limit: Option<i64> = self
            .db
            .read("SELECT daily_calls FROM workspace_ai_limits WHERE workspace_id = ?1")
            .bind(workspace_id)
            .scalar_optional()
            .await?;
        Ok(limit.map(|value| value.clamp(0, i64::from(u32::MAX)) as u32))
    }

    /// Sets the workspace's own daily limit, or clears it (the server's default applies again).
    pub async fn set_workspace_ai_limit(
        &self,
        workspace_id: &str,
        limit: Option<u32>,
        user_id: Option<&str>,
    ) -> Result<()> {
        match limit {
            Some(limit) => {
                self.db
                    .write(
                        r#"INSERT INTO workspace_ai_limits (workspace_id, daily_calls, updated_by_user_id, updated_at)
                       VALUES (?1, ?2, ?3, ?4)
                       ON CONFLICT(workspace_id) DO UPDATE SET daily_calls = excluded.daily_calls,
                         updated_by_user_id = excluded.updated_by_user_id, updated_at = excluded.updated_at"#,
                    )
                    .bind(workspace_id)
                    .bind(i64::from(limit))
                    .bind(user_id)
                    .bind(Utc::now().to_rfc3339())
                    .execute()
                    .await?;
            }
            None => {
                self.db
                    .write("DELETE FROM workspace_ai_limits WHERE workspace_id = ?1")
                    .bind(workspace_id)
                    .execute()
                    .await?;
            }
        }
        Ok(())
    }

    /// Spends `calls` of today's allowance for a kind of call, under the workspace's limit or the server's default
    /// (`default_limit`, 0 is none). Nothing is spent, and the refusal is counted, when it would go over. The count is stored,
    /// so it is the same after a restart.
    pub async fn spend_ai_calls(
        &self,
        workspace_id: &str,
        kind: &str,
        calls: u32,
        default_limit: u32,
    ) -> Result<AiSpend> {
        let (limit, limit_source) = match self.workspace_ai_limit(workspace_id).await? {
            Some(limit) => (limit, "workspace"),
            None if default_limit > 0 => (default_limit, "server"),
            None => (0, "none"),
        };
        let day = today();
        let mut tx = self.db.begin().await?;
        tx.lock("workspaces", workspace_id).await?;
        let spent: i64 = tx.query(
            "SELECT CAST(COALESCE(SUM(calls), 0) AS BIGINT) FROM ai_usage_daily WHERE workspace_id = ?1 AND day = ?2",
        )
        .bind(workspace_id)
        .bind(&day)
        .scalar()
        .await?;
        let allowed = limit == 0 || spent + i64::from(calls) <= i64::from(limit);
        tx.query(
            r#"INSERT INTO ai_usage_daily (workspace_id, day, kind, calls, refused) VALUES (?1, ?2, ?3, ?4, ?5)
               ON CONFLICT(workspace_id, day, kind) DO UPDATE SET calls = ai_usage_daily.calls + excluded.calls,
                 refused = ai_usage_daily.refused + excluded.refused"#,
        )
        .bind(workspace_id)
        .bind(&day)
        .bind(kind)
        .bind(if allowed { i64::from(calls) } else { 0 })
        .bind(if allowed { 0 } else { i64::from(calls) })
        .execute()
        .await?;
        tx.commit().await?;
        Ok(AiSpend {
            allowed,
            limit,
            limit_source,
            spent_today: if allowed { spent + i64::from(calls) } else { spent },
        })
    }

    /// Adds the estimated tokens of a call to today's figures; the call itself is counted by `spend_ai_calls` (V0.11.82).
    pub async fn record_ai_tokens(&self, workspace_id: &str, kind: &str, tokens: i64) -> Result<()> {
        self.db.write(
            r#"INSERT INTO ai_usage_daily (workspace_id, day, kind, calls, refused, tokens) VALUES (?1, ?2, ?3, 0, 0, ?4)
               ON CONFLICT(workspace_id, day, kind) DO UPDATE SET tokens = ai_usage_daily.tokens + excluded.tokens"#,
        )
        .bind(workspace_id)
        .bind(today())
        .bind(kind)
        .bind(tokens.max(0))
        .execute()
        .await?;
        Ok(())
    }

    /// The background work of the last `days` days in the organizations given (every organization for `None`).
    pub async fn background_ai_usage(
        &self,
        days: i64,
        organizations: Option<&[String]>,
    ) -> Result<Vec<BackgroundUsage>> {
        let since = (Utc::now() - chrono::Duration::days(days.max(1) - 1))
            .format("%Y-%m-%d")
            .to_string();
        let wanted = serde_json::to_string(&organizations.unwrap_or_default())?;
        let listed = dialect::json_items(self.db.backend(), "?3", "$");
        Ok(self.db.read(
            format!(r#"SELECT COALESCE(o.name, ''), w.name, u.kind, CAST(SUM(u.calls) AS BIGINT), CAST(SUM(u.refused) AS BIGINT), CAST(SUM(u.tokens) AS BIGINT)
               FROM ai_usage_daily u
               JOIN workspaces w ON w.id = u.workspace_id
               LEFT JOIN workspace_organizations wo ON wo.workspace_id = u.workspace_id
               LEFT JOIN organizations o ON o.id = wo.organization_id
               WHERE u.day >= ?1 AND (?2 = 1 OR wo.organization_id IN (SELECT value FROM {listed}))
               GROUP BY u.workspace_id, o.name, w.name, u.kind
               ORDER BY 1, 2, 3, u.workspace_id"#),
        )
        .bind(since)
        .bind(organizations.is_none())
        .bind(wanted)
        .fetch_all_as::<(String, String, String, i64, i64, i64)>()
        .await?
        .into_iter()
        .map(
            |(organization_name, workspace_name, kind, calls, refused, tokens)| BackgroundUsage {
                organization_name,
                workspace_name,
                kind,
                calls,
                refused,
                tokens,
            },
        )
        .collect())
    }

    /// The usage of the last `days` days, newest first.
    pub async fn ai_usage_days(&self, workspace_id: &str, days: i64) -> Result<Vec<AiUsageRow>> {
        let since = (Utc::now() - chrono::Duration::days(days.clamp(1, 90) - 1))
            .format("%Y-%m-%d")
            .to_string();
        Ok(self.db.read(
            "SELECT day, kind, calls, refused FROM ai_usage_daily WHERE workspace_id = ?1 AND day >= ?2 ORDER BY day DESC, kind ASC",
        )
        .bind(workspace_id)
        .bind(since)
        .fetch_all_as::<(String, String, i64, i64)>()
        .await?
        .into_iter()
        .map(|(day, kind, calls, refused)| AiUsageRow {
            day,
            kind,
            calls,
            refused,
        })
        .collect())
    }

    /// The counts a workspace holds that AI work is made from: files, passages and stored vectors.
    pub async fn ai_stored_counts(&self, workspace_id: &str) -> Result<(i64, i64, i64)> {
        let artifacts: i64 = self
            .db
            .read("SELECT COUNT(*) FROM artifacts WHERE workspace_id = ?1")
            .bind(workspace_id)
            .scalar()
            .await?;
        let chunks: i64 = self
            .db
            .read("SELECT COUNT(*) FROM chunks WHERE workspace_id = ?1")
            .bind(workspace_id)
            .scalar()
            .await?;
        Ok((artifacts, chunks, self.embedding_count(workspace_id).await?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    async fn engine() -> (StorageEngine, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!(
            "repomemo-ai-usage-{}",
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
        ));
        (StorageEngine::open(StorageConfig::new(dir.clone())).await.unwrap(), dir)
    }

    #[tokio::test]
    async fn a_limit_stops_calls_the_same_way_after_a_restart() {
        let (storage, dir) = engine().await;
        let workspace = storage.create_workspace("AI usage").await.unwrap();
        // The server's default applies until the workspace sets its own.
        let first = storage.spend_ai_calls(&workspace.id, "embedding", 2, 3).await.unwrap();
        assert!(first.allowed && first.limit == 3 && first.limit_source == "server" && first.spent_today == 2);
        assert!(
            !storage
                .spend_ai_calls(&workspace.id, "vision", 2, 3)
                .await
                .unwrap()
                .allowed
        );
        assert!(
            storage
                .spend_ai_calls(&workspace.id, "vision", 1, 3)
                .await
                .unwrap()
                .allowed
        );

        // The counts are stored: a new engine on the same data sees them and refuses the same way.
        drop(storage);
        let storage = StorageEngine::open(StorageConfig::new(dir.clone())).await.unwrap();
        // Estimated tokens are kept beside the calls without spending any (V0.11.82).
        storage.record_ai_tokens(&workspace.id, "vision", 40).await.unwrap();
        let background = storage.background_ai_usage(7, None).await.unwrap();
        assert!(background.iter().any(|row| row.kind == "vision" && row.tokens == 40));
        let after = storage.spend_ai_calls(&workspace.id, "embedding", 1, 3).await.unwrap();
        assert!(!after.allowed, "the day's calls were not forgotten");
        assert_eq!(after.spent_today, 3);

        // The workspace's own limit replaces the default; 0 is no limit; clearing returns to the default.
        storage
            .set_workspace_ai_limit(&workspace.id, Some(10), None)
            .await
            .unwrap();
        let own = storage.spend_ai_calls(&workspace.id, "embedding", 1, 3).await.unwrap();
        assert!(own.allowed && own.limit_source == "workspace" && own.limit == 10);
        storage
            .set_workspace_ai_limit(&workspace.id, Some(0), None)
            .await
            .unwrap();
        assert!(
            storage
                .spend_ai_calls(&workspace.id, "embedding", 50, 3)
                .await
                .unwrap()
                .allowed
        );
        storage.set_workspace_ai_limit(&workspace.id, None, None).await.unwrap();
        assert_eq!(storage.workspace_ai_limit(&workspace.id).await.unwrap(), None);

        // The refusals are counted, by kind, next to the calls.
        let rows = storage.ai_usage_days(&workspace.id, 7).await.unwrap();
        let vision = rows.iter().find(|row| row.kind == "vision").unwrap();
        assert_eq!((vision.calls, vision.refused), (1, 2));
        let _ = std::fs::remove_dir_all(dir);
    }

    crate::tests_postgres::on_both! {
        async fn counters_keep_every_change_made_at_once(storage) {
            let (user, workspace, _) = crate::tests_postgres::person_workspace_file(storage, "guide.md").await;
            let mut adding = tokio::task::JoinSet::new();
            for at in 0..50 {
                let (storage, workspace, user) = (storage.clone(), workspace.clone(), user.clone());
                adding.spawn(async move {
                    let task = crate::NewCollaborationTask {
                        title: format!("Task {at}"), status: "open".into(), priority: "low".into(), ..Default::default()
                    };
                    let key = storage.create_collaboration_task(&workspace, &user, task).await.unwrap().key;
                    let spend = storage.spend_ai_calls(&workspace, "vision", 1, 20).await.unwrap();
                    (key, spend.allowed, storage.reserve_agent_run(&user, &workspace, 1).await.unwrap().is_some())
                });
            }
            let done = adding.join_all().await;
            assert_eq!(done.iter().map(|(key, ..)| key).collect::<std::collections::HashSet<_>>().len(), 50);
            assert_eq!(done.iter().filter(|(_, allowed, _)| *allowed).count(), 20, "never past the limit");
            assert_eq!(done.iter().filter(|(.., reserved)| *reserved).count(), 1, "one run at a time");
        }
    }
}
