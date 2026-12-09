//! CAIRN runs that have started and not finished (V0.11.235, audit SA-18).
//!
//! A run reaches `agent_runs` only when its answer exists, so a run still waiting for the model used tokens the budgets could not
//! see, and nothing stopped one person from starting many at once. A reservation covers that gap: it is taken just before the model
//! is called, counted by the person's and the organization's budgets, and released when the run is stored or the request is dropped.

use super::*;

/// How long a reservation is believed. A run that lasts longer has lost its server (the guard that releases it never ran).
const STALE_AFTER_MINUTES: i64 = 30;

impl StorageEngine {
    /// Reserves `tokens` for a run of `user_id`, or `None` when that person already has a run that has not finished.
    pub async fn reserve_agent_run(&self, user_id: &str, workspace_id: &str, tokens: i64) -> Result<Option<String>> {
        let mut transaction = self.db.writer().begin().await?;
        let cutoff = (Utc::now() - chrono::Duration::minutes(STALE_AFTER_MINUTES)).to_rfc3339();
        sqlx::query("DELETE FROM agent_run_reservations WHERE started_at < ?1")
            .bind(cutoff)
            .execute(&mut *transaction)
            .await?;
        let waiting: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM agent_run_reservations WHERE user_id = ?1")
            .bind(user_id)
            .fetch_one(&mut *transaction)
            .await?;
        if waiting > 0 {
            transaction.commit().await?;
            return Ok(None);
        }
        let id = Uuid::new_v4().to_string();
        sqlx::query(
            "INSERT INTO agent_run_reservations (id, user_id, workspace_id, tokens, started_at) VALUES (?1, ?2, ?3, ?4, ?5)",
        )
        .bind(&id)
        .bind(user_id)
        .bind(workspace_id)
        .bind(tokens.max(0))
        .bind(Utc::now().to_rfc3339())
        .execute(&mut *transaction)
        .await?;
        transaction.commit().await?;
        Ok(Some(id))
    }

    /// Releases a reservation; true when it was still there.
    pub async fn release_agent_run(&self, id: &str) -> Result<bool> {
        let done = sqlx::query("DELETE FROM agent_run_reservations WHERE id = ?1")
            .bind(id)
            .execute(self.db.writer())
            .await?;
        Ok(done.rows_affected() > 0)
    }

    /// Forgets every reservation. A starting server owns its database alone, so what is left belongs to a process that ended.
    pub async fn clear_agent_run_reservations(&self) -> Result<u64> {
        let done = sqlx::query("DELETE FROM agent_run_reservations")
            .execute(self.db.writer())
            .await?;
        Ok(done.rows_affected())
    }

    /// The reservations now held, for the budgets' tests and the server's own checks.
    pub async fn agent_run_reservation_count(&self, user_id: &str) -> Result<i64> {
        Ok(
            sqlx::query_scalar("SELECT COUNT(*) FROM agent_run_reservations WHERE user_id = ?1")
                .bind(user_id)
                .fetch_one(self.reader())
                .await?,
        )
    }
}
