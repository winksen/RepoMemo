use super::*;
use std::collections::BTreeMap;

impl StorageEngine {
    pub async fn record_health_action(
        &self,
        workspace_id: &str,
        fingerprint: &str,
        detector: &str,
        action: &str,
        actor_user_id: Option<&str>,
    ) -> Result<()> {
        self.db
            .write(
                r#"
            INSERT INTO workspace_health_actions
              (id, workspace_id, fingerprint, detector, action, actor_user_id, created_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
            "#,
            )
            .bind(Uuid::new_v4().to_string())
            .bind(workspace_id)
            .bind(fingerprint)
            .bind(detector)
            .bind(action)
            .bind(actor_user_id)
            .bind(Utc::now().to_rfc3339())
            .execute()
            .await?;
        Ok(())
    }

    /// `(fingerprint, detector, action)` for every recorded health action.
    pub async fn list_health_actions(&self, workspace_id: &str) -> Result<Vec<(String, String, String)>> {
        let rows = self
            .db
            .read("SELECT fingerprint, detector, action FROM workspace_health_actions WHERE workspace_id = ?1")
            .bind(workspace_id)
            .fetch_all_as()
            .await?;
        Ok(rows)
    }

    pub async fn app_ai_status(&self) -> Result<(bool, Option<String>)> {
        let row = self
            .db
            .read("SELECT name FROM provider_settings WHERE enabled = 1 ORDER BY updated_at DESC LIMIT 1")
            .fetch_optional()
            .await?;
        Ok(match row {
            Some(row) => (true, Some(row.get("name")?)),
            None => (false, None),
        })
    }

    pub async fn create_indexing_job(
        &self,
        workspace_id: &str,
        source_id: Option<&str>,
        stage: &str,
        progress_total: Option<i64>,
    ) -> Result<IndexingJobStatus> {
        self.create_job(workspace_id, source_id, "indexing", stage, progress_total)
            .await
    }

    pub async fn create_job(
        &self,
        workspace_id: &str,
        source_id: Option<&str>,
        kind: &str,
        stage: &str,
        progress_total: Option<i64>,
    ) -> Result<IndexingJobStatus> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();

        self.db
            .write(
                r#"
            INSERT INTO indexing_jobs (
              id,
              workspace_id,
              source_id,
              kind,
              status,
              stage,
              progress_current,
              progress_total,
              cancel_requested,
              created_at,
              updated_at
            )
            VALUES (?1, ?2, ?3, ?4, 'running', ?5, 0, ?6, 0, ?7, ?8)
            "#,
            )
            .bind(&id)
            .bind(workspace_id)
            .bind(source_id)
            .bind(kind)
            .bind(stage)
            .bind(progress_total)
            .bind(&now)
            .bind(&now)
            .execute()
            .await?;

        let job = self.get_indexing_job(&id).await?;
        self.emit_job(&job);
        Ok(job)
    }

    pub async fn update_indexing_job(
        &self,
        job_id: &str,
        status: &str,
        stage: &str,
        progress_current: i64,
        error_message: Option<&str>,
    ) -> Result<IndexingJobStatus> {
        let now = Utc::now().to_rfc3339();

        self.db
            .write(
                r#"
            UPDATE indexing_jobs
            SET status = ?1,
                stage = ?2,
                progress_current = ?3,
                error_message = ?4,
                updated_at = ?5
            WHERE id = ?6
            "#,
            )
            .bind(status)
            .bind(stage)
            .bind(progress_current)
            .bind(error_message)
            .bind(&now)
            .bind(job_id)
            .execute()
            .await?;

        let job = self.get_indexing_job(job_id).await?;
        if matches!(status, "completed" | "failed" | "cancelled") {
            let started = chrono::DateTime::parse_from_rfc3339(&job.created_at);
            let took = started
                .ok()
                .and_then(|started| (Utc::now() - started.to_utc()).to_std().ok());
            repomemo_domain::timings::observe("job", &job.kind, took.unwrap_or_default());
        }
        self.emit_job(&job);
        Ok(job)
    }

    /// Mark a job as cancellation-requested. Long-running loops poll
    /// `is_job_cancel_requested` between units of work and stop cooperatively.
    /// Returns the refreshed job. Emits a job event so SSE subscribers see
    /// the flag flip immediately.
    pub async fn request_job_cancel(&self, job_id: &str) -> Result<IndexingJobStatus> {
        let now = Utc::now().to_rfc3339();
        let affected = self
            .db
            .write(
                r#"
            UPDATE indexing_jobs
            SET cancel_requested = 1,
                updated_at = ?1
            WHERE id = ?2
              AND status IN ('running', 'pending')
            "#,
            )
            .bind(&now)
            .bind(job_id)
            .execute()
            .await?;

        let job = self.get_indexing_job(job_id).await?;
        if affected > 0 {
            self.emit_job(&job);
        }
        Ok(job)
    }

    /// Marks every job a stopped process left `running` or `pending` as
    /// failed, whatever its kind, so no job shows progress forever after a
    /// crash or restart. Call once at startup, before new work begins.
    pub async fn fail_all_interrupted_jobs(&self, message: &str) -> Result<u64> {
        Ok(self
            .db
            .write(
                r#"
            UPDATE indexing_jobs
            SET status = 'failed', stage = 'failed', error_message = ?1, updated_at = ?2
            WHERE status IN ('running', 'pending')
            "#,
            )
            .bind(message)
            .bind(Utc::now().to_rfc3339())
            .execute()
            .await?)
    }

    /// Before a stop that was asked for: a file being indexed goes on at the next start, every other running job is over (V0.12.139).
    /// Gives how many were returned that way and how many were closed.
    pub async fn close_jobs_for_stop(&self, message: &str) -> Result<(u64, u64)> {
        let returned = self
            .db
            .write("UPDATE indexing_jobs SET status = 'pending' WHERE status = 'running' AND kind = 'indexing' AND artifact_id IS NOT NULL")
            .execute()
            .await?;
        let closed = self
            .db
            .write(
                "UPDATE indexing_jobs SET status = 'failed', stage = 'failed', error_message = ?1, updated_at = ?2 \
                 WHERE status = 'running' OR (status = 'pending' AND artifact_id IS NULL)",
            )
            .bind(message)
            .bind(Utc::now().to_rfc3339())
            .execute()
            .await?;
        Ok((returned, closed))
    }

    /// The files the last process was indexing when it ended, to go on with (V0.12.139). Read before
    /// [`Self::fail_all_interrupted_jobs`].
    pub async fn interrupted_index_jobs(&self) -> Result<Vec<InterruptedIndexJob>> {
        let rows = self
            .db
            .read(
                "SELECT artifact_id, MAX(started_by), MAX(CASE WHEN status = 'running' THEN attempts ELSE attempts - 1 END) FROM indexing_jobs \
                 WHERE status IN ('running', 'pending') AND kind = 'indexing' AND artifact_id IS NOT NULL \
                 AND EXISTS (SELECT 1 FROM artifacts WHERE artifacts.id = indexing_jobs.artifact_id) \
                 GROUP BY artifact_id ORDER BY MIN(created_at), artifact_id",
            )
            .fetch_all_as::<(String, Option<String>, i64)>()
            .await?;
        Ok(rows
            .into_iter()
            .map(|(artifact_id, started_by, starts)| InterruptedIndexJob {
                artifact_id,
                started_by,
                starts,
            })
            .collect())
    }

    /// Files whose indexing was given up with this message.
    pub async fn files_given_up(&self, message: &str) -> Result<HashSet<String>> {
        let ids = self
            .db
            .read("SELECT artifact_id FROM artifact_index_failures WHERE message = ?1")
            .bind(message)
            .scalar_all::<String>()
            .await?;
        Ok(ids.into_iter().collect())
    }

    /// How the jobs of each kind went since a time: how many ended how, and how long the ones that were completed took (V0.12.143).
    pub async fn job_history(&self, since: &str) -> Result<Vec<JobKindHistory>> {
        let counts = self
            .db
            .read("SELECT kind, status, COUNT(*) FROM indexing_jobs WHERE created_at >= ?1 GROUP BY kind, status ORDER BY kind")
            .bind(since)
            .fetch_all_as::<(String, String, i64)>()
            .await?;
        let mut kinds: BTreeMap<String, JobKindHistory> = BTreeMap::new();
        for (kind, status, count) in counts {
            let history = kinds.entry(kind.clone()).or_default();
            history.kind = kind;
            match status.as_str() {
                "completed" => history.completed = count,
                "failed" => history.failed = count,
                "cancelled" => history.cancelled = count,
                _ => history.running += count,
            }
        }
        for history in kinds.values_mut() {
            let times = self
                .db
                .read(
                    "SELECT created_at, updated_at FROM indexing_jobs WHERE kind = ?1 AND status = 'completed' AND created_at >= ?2 \
                     ORDER BY created_at DESC LIMIT 500",
                )
                .bind(&history.kind)
                .bind(since)
                .fetch_all_as::<(String, String)>()
                .await?;
            let mut seconds: Vec<f64> = times
                .iter()
                .filter_map(|(from, to)| {
                    let from = chrono::DateTime::parse_from_rfc3339(from).ok()?;
                    let to = chrono::DateTime::parse_from_rfc3339(to).ok()?;
                    Some((to - from).num_milliseconds().max(0) as f64 / 1000.0)
                })
                .collect();
            seconds.sort_by(f64::total_cmp);
            history.median_seconds = seconds.get(seconds.len() / 2).copied();
        }
        Ok(kinds.into_values().collect())
    }

    /// Deletes finished jobs (completed, failed or cancelled) last updated
    /// before `cutoff`. The failed job of a file that still cannot be indexed stays: it says why (V0.12.144).
    pub async fn prune_finished_jobs(&self, cutoff: &str) -> Result<u64> {
        Ok(self
            .db
            .write("DELETE FROM indexing_jobs WHERE status IN ('completed', 'failed', 'cancelled') AND updated_at < ?1 \
                 AND NOT (status = 'failed' AND EXISTS (SELECT 1 FROM artifact_index_failures \
                   WHERE artifact_index_failures.artifact_id = indexing_jobs.artifact_id) \
                   AND NOT EXISTS (SELECT 1 FROM indexing_jobs later \
                     WHERE later.artifact_id = indexing_jobs.artifact_id AND later.created_at > indexing_jobs.created_at))")
            .bind(cutoff)
            .execute()
            .await?)
    }

    /// Records who started a job, for the rule on who may cancel it. A job
    /// left without a starter (the server's own work, older jobs) is cancelled
    /// by an administrator only.
    pub async fn set_job_started_by(&self, job_id: &str, user_id: &str) -> Result<()> {
        self.db
            .write("UPDATE indexing_jobs SET started_by = ?1 WHERE id = ?2")
            .bind(user_id)
            .bind(job_id)
            .execute()
            .await?;
        Ok(())
    }

    /// The account that started a job, if one did.
    pub async fn job_started_by(&self, job_id: &str) -> Result<Option<String>> {
        Ok(self
            .db
            .read("SELECT started_by FROM indexing_jobs WHERE id = ?1")
            .bind(job_id)
            .scalar_optional::<Option<String>>()
            .await?
            .flatten())
    }

    /// Records which try a job is and, when it failed for a passing reason, when it is tried again (V0.11.246).
    pub async fn set_job_retry(&self, job_id: &str, attempts: i64, next_attempt_at: Option<&str>) -> Result<()> {
        self.db
            .write("UPDATE indexing_jobs SET attempts = ?1, next_attempt_at = ?2 WHERE id = ?3")
            .bind(attempts)
            .bind(next_attempt_at)
            .bind(job_id)
            .execute()
            .await?;
        let job = self.get_indexing_job(job_id).await?;
        self.emit_job(&job);
        Ok(())
    }

    /// Records the one file a job indexes, so a failed job can be run again for it.
    pub async fn set_job_artifact(&self, job_id: &str, artifact_id: &str) -> Result<()> {
        self.db
            .write("UPDATE indexing_jobs SET artifact_id = ?1 WHERE id = ?2")
            .bind(artifact_id)
            .bind(job_id)
            .execute()
            .await?;
        Ok(())
    }

    pub async fn is_job_cancel_requested(&self, job_id: &str) -> Result<bool> {
        let value = self
            .db
            .read("SELECT cancel_requested FROM indexing_jobs WHERE id = ?1")
            .bind(job_id)
            .scalar_optional::<i64>()
            .await?;
        Ok(value.unwrap_or(0) != 0)
    }

    pub async fn get_job(&self, job_id: &str) -> Result<Option<IndexingJobStatus>> {
        let row = self
            .db
            .read(
                r#"
            SELECT
              id,
              workspace_id,
              source_id,
              kind,
              status,
              stage,
              progress_current,
              progress_total,
              error_message,
              cancel_requested,
              created_at,
              updated_at,
              attempts,
              next_attempt_at,
              artifact_id
            FROM indexing_jobs
            WHERE id = ?1
            "#,
            )
            .bind(job_id)
            .fetch_optional_as::<IndexingJobRow>()
            .await?;
        Ok(row.map(IndexingJobStatus::from))
    }

    /// Lists jobs for a workspace, newest first. Optional filters narrow by
    /// job kind or status; pass `None`/empty to skip a filter. `limit` is
    /// clamped to a sensible upper bound.
    pub async fn list_workspace_jobs(
        &self,
        workspace_id: &str,
        kind: Option<&str>,
        status: Option<&str>,
        limit: i64,
    ) -> Result<Vec<IndexingJobStatus>> {
        let mut builder = db::Statement::new(
            r#"
            SELECT
              id,
              workspace_id,
              source_id,
              kind,
              status,
              stage,
              progress_current,
              progress_total,
              error_message,
              cancel_requested,
              created_at,
              updated_at,
              attempts,
              next_attempt_at,
              artifact_id
            FROM indexing_jobs
            WHERE workspace_id =
            "#,
        );
        builder.push_bind(workspace_id.to_owned());
        if let Some(kind) = kind {
            builder.push(" AND kind = ").push_bind(kind.to_owned());
        }
        if let Some(status) = status {
            builder.push(" AND status = ").push_bind(status.to_owned());
        }
        builder.push(" ORDER BY created_at DESC, id DESC LIMIT ");
        builder.push_bind(limit.clamp(1, 201));

        let rows = self.db.read_statement(builder).fetch_all_as::<IndexingJobRow>().await?;
        Ok(rows.into_iter().map(IndexingJobStatus::from).collect())
    }

    /// A stable page of filtered jobs after the supplied job ID.
    pub async fn list_workspace_jobs_after(
        &self,
        workspace_id: &str,
        kind: Option<&str>,
        status: Option<&str>,
        after_id: &str,
        limit: i64,
    ) -> Result<Vec<IndexingJobStatus>> {
        let mut builder = db::Statement::new(
            "SELECT id, workspace_id, source_id, kind, status, stage, progress_current, progress_total, error_message, cancel_requested, created_at, updated_at, attempts, next_attempt_at, artifact_id FROM indexing_jobs WHERE workspace_id = ",
        );
        builder.push_bind(workspace_id.to_owned());
        if let Some(kind) = kind {
            builder.push(" AND kind = ").push_bind(kind.to_owned());
        }
        if let Some(status) = status {
            builder.push(" AND status = ").push_bind(status.to_owned());
        }
        builder
            .push(" AND EXISTS (SELECT 1 FROM indexing_jobs cursor WHERE cursor.id = ")
            .push_bind(after_id.to_owned());
        builder
            .push(" AND cursor.workspace_id = ")
            .push_bind(workspace_id.to_owned());
        builder.push(" AND (indexing_jobs.created_at < cursor.created_at OR (indexing_jobs.created_at = cursor.created_at AND indexing_jobs.id < cursor.id)))");
        builder
            .push(" ORDER BY created_at DESC, id DESC LIMIT ")
            .push_bind(limit.clamp(1, 201));
        let rows = self.db.read_statement(builder).fetch_all_as::<IndexingJobRow>().await?;
        Ok(rows.into_iter().map(IndexingJobStatus::from).collect())
    }

    pub(crate) async fn get_indexing_job(&self, job_id: &str) -> Result<IndexingJobStatus> {
        let row = self
            .db
            .read(
                r#"
            SELECT
              id,
              workspace_id,
              source_id,
              kind,
              status,
              stage,
              progress_current,
              progress_total,
              error_message,
              cancel_requested,
              created_at,
              updated_at,
              attempts,
              next_attempt_at,
              artifact_id
            FROM indexing_jobs
            WHERE id = ?1
            "#,
            )
            .bind(job_id)
            .fetch_one_as::<IndexingJobRow>()
            .await?;

        Ok(IndexingJobStatus::from(row))
    }
}

/// One kind of job over some days.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct JobKindHistory {
    pub kind: String,
    pub completed: i64,
    pub failed: i64,
    pub cancelled: i64,
    pub running: i64,
    /// The median time of the newest 500 that were completed.
    pub median_seconds: Option<f64>,
}

/// A file that was being indexed when the server ended.
#[derive(Debug, Clone, PartialEq)]
pub struct InterruptedIndexJob {
    pub artifact_id: String,
    pub started_by: Option<String>,
    /// How many times a server ended while it indexed the file; a stop that was asked for does not count.
    pub starts: i64,
}

#[cfg(test)]
mod tests {
    crate::tests_postgres::on_both! {
        async fn a_file_being_indexed_goes_on_after_a_stop(storage) {
            let (user, workspace, file) = crate::tests_postgres::person_workspace_file(storage, "guide.md").await;
            let job = storage.create_indexing_job(&workspace, None, "reading", Some(1)).await.unwrap();
            storage.set_job_artifact(&job.id, &file).await.unwrap();
            storage.set_job_started_by(&job.id, &user).await.unwrap();
            storage.set_job_retry(&job.id, 2, None).await.unwrap();
            let sync = storage.create_job(&workspace, None, "sync", "reading", None).await.unwrap();
            let found = storage.interrupted_index_jobs().await.unwrap();
            assert_eq!((found.len(), found[0].starts, found[0].started_by.as_ref()), (1, 2, Some(&user)));

            // A stop that was asked for is not held against the file.
            assert_eq!(storage.close_jobs_for_stop("Stopped").await.unwrap(), (1, 1));
            assert_eq!(storage.get_job(&sync.id).await.unwrap().unwrap().status, "failed");
            assert_eq!(storage.interrupted_index_jobs().await.unwrap()[0].starts, 1);
            assert_eq!(storage.fail_all_interrupted_jobs("Restart").await.unwrap(), 1);
            assert!(storage.interrupted_index_jobs().await.unwrap().is_empty());

            storage.record_index_failure(&file, "It stops the server", 4).await.unwrap();
            assert!(storage.files_given_up("It stops the server").await.unwrap().contains(&file));
            assert!(storage.files_given_up("Another reason").await.unwrap().is_empty());
        }
    }

    crate::tests_postgres::on_both! {
        async fn a_restart_ends_the_jobs_it_interrupted(storage) {
            let (user, workspace, file) = crate::tests_postgres::person_workspace_file(storage, "guide.md").await;
            let first = storage.create_indexing_job(&workspace, None, "reading", Some(3)).await.unwrap();
            let second = storage.create_job(&workspace, None, "embedding", "waiting", None).await.unwrap();
            storage.set_job_started_by(&first.id, &user).await.unwrap();
            storage.set_job_artifact(&first.id, &file).await.unwrap();
            storage.set_job_retry(&first.id, 1, Some("2026-12-24T00:00:00Z")).await.unwrap();
            storage.update_indexing_job(&second.id, "completed", "done", 1, None).await.unwrap();
            assert!(storage.request_job_cancel(&first.id).await.unwrap().cancel_requested);
            assert!(storage.is_job_cancel_requested(&first.id).await.unwrap());
            assert_eq!(storage.job_started_by(&first.id).await.unwrap(), Some(user));

            assert_eq!(storage.fail_all_interrupted_jobs("The server stopped").await.unwrap(), 1);
            let failed = storage.list_workspace_jobs(&workspace, Some("indexing"), Some("failed"), 5).await.unwrap();
            assert_eq!(failed[0].error_message.as_deref(), Some("The server stopped"));
            let all = storage.list_workspace_jobs(&workspace, None, None, 5).await.unwrap();
            let rest = storage.list_workspace_jobs_after(&workspace, None, None, &all[0].id, 5).await.unwrap();
            assert_eq!(rest.iter().map(|job| &job.id).collect::<Vec<_>>(), [&all[1].id]);
            let history = storage.job_history("2000").await.unwrap();
            assert_eq!(history.iter().map(|kind| kind.kind.as_str()).collect::<Vec<_>>(), ["embedding", "indexing"]);
            assert_eq!((history[0].completed, history[0].median_seconds.is_some()), (1, true));
            assert_eq!((history[1].failed, history[1].median_seconds), (1, None));
            assert!(storage.job_history("2999").await.unwrap().is_empty());
            storage.record_index_failure(&file, "The server stopped", 1).await.unwrap();
            assert_eq!(storage.prune_finished_jobs("2999").await.unwrap(), 1, "a file that still fails keeps its job");
            storage.clear_index_failure(&file).await.unwrap();
            assert_eq!(storage.prune_finished_jobs("2999").await.unwrap(), 1);

            storage.record_health_action(&workspace, "f", "duplicates", "dismiss", None).await.unwrap();
            assert_eq!(storage.list_health_actions(&workspace).await.unwrap().len(), 1);
        }
    }
}
