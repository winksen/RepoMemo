//! Periodic housekeeping that keeps a long-running server healthy.
//!
//! Each pass, every `maintenance_interval`:
//! - purges expired refresh tokens and finished jobs past their retention;
//! - deletes blobs no artifact references any more, and their cached
//!   previews (blob garbage collection);
//! - retries indexing that failed and embeddings that are missing, so a
//!   provider that comes back is picked up without a restart;
//! - forgets idle rate-limit counters, event channels and client sightings,
//!   and system audit events past their retention;
//! - refreshes the statistics of the database; SQLite folds its write-ahead
//!   log back, PostgreSQL says what its autovacuum has not come to.
//!
//! A step that fails is logged and the others still run. The interval and the
//! other settings are read again before every pass, so changes a system
//! administrator makes apply without a restart. A system administrator can
//! also start a pass by hand ([`run_tracked`]).

use std::time::{Duration, Instant};

use chrono::Utc;
use serde::Serialize;

use crate::AppState;

/// Blobs stored again (or newly stored) within this window are never
/// collected, whatever references them yet.
pub(crate) const BLOB_GRACE: Duration = Duration::from_secs(3600);
/// Blobs examined per pass, so a large backlog is spread over passes.
pub(crate) const BLOB_BATCH: i64 = 20_000;
/// Files in the blob folder with no record are swept this often.
const UNTRACKED_SWEEP_EVERY: Duration = Duration::from_secs(24 * 3600);
/// First pass shortly after startup, once startup work has settled.
const FIRST_PASS_DELAY: Duration = Duration::from_secs(60);
/// While maintenance is turned off, the setting is checked again this often.
const DISABLED_RECHECK: Duration = Duration::from_secs(60);

#[derive(Debug, Clone)]
pub struct MaintenanceSettings {
    pub interval: Duration,
    /// Delete unreferenced blobs and their previews.
    pub blob_gc: bool,
    /// Finished jobs are kept this many days; 0 keeps them forever.
    pub job_retention_days: i64,
    /// Indexing that failed for good is retried this often.
    pub index_retry_interval: Duration,
}

impl Default for MaintenanceSettings {
    fn default() -> Self {
        Self {
            interval: Duration::from_secs(3600),
            blob_gc: true,
            job_retention_days: 90,
            index_retry_interval: Duration::from_secs(6 * 3600),
        }
    }
}

/// What one pass did, for the log, the System page and tests.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize)]
pub struct MaintenanceReport {
    pub refresh_tokens_purged: u64,
    /// Invitation and password reset links that expired more than a week ago.
    pub access_links_purged: u64,
    pub jobs_pruned: u64,
    pub blobs_removed: usize,
    pub blob_bytes_reclaimed: i64,
    pub previews_removed: usize,
    pub untracked_files_removed: u64,
    pub counters_pruned: usize,
    pub channels_pruned: usize,
    pub system_events_pruned: u64,
    /// CAIRN run traces past their retention (V0.9.39).
    pub agent_runs_pruned: u64,
    pub log_files_removed: usize,
    /// What the database did for its own upkeep and what it found, a line each.
    pub database: Vec<String>,
    pub failures: usize,
    /// The steps that failed, by name.
    pub failed_steps: Vec<String>,
}

impl MaintenanceReport {
    fn is_noteworthy(&self) -> bool {
        self.refresh_tokens_purged > 0
            || self.access_links_purged > 0
            || self.jobs_pruned > 0
            || self.agent_runs_pruned > 0
            || self.blobs_removed > 0
            || self.previews_removed > 0
            || self.untracked_files_removed > 0
            || self.log_files_removed > 0
            || self.failures > 0
    }
}

/// Starts the maintenance loop on the current runtime.
pub fn start(state: AppState) -> tokio::task::JoinHandle<()> {
    if state.settings().maintenance.interval.is_zero() {
        tracing::info!("Background maintenance is turned off");
    }
    tokio::spawn(async move {
        let mut wait = FIRST_PASS_DELAY.min(state.settings().maintenance.interval.max(DISABLED_RECHECK));
        let mut last_index_retry = Instant::now();
        let mut last_untracked_sweep: Option<Instant> = None;
        loop {
            set_next_run(&state, Some(wait));
            tokio::time::sleep(wait).await;
            let settings = state.settings().maintenance.clone();
            if settings.interval.is_zero() || state.settings().read_only.is_some() {
                set_next_run(&state, None);
                wait = DISABLED_RECHECK;
                continue;
            }
            let retry_indexing = last_index_retry.elapsed() >= settings.index_retry_interval;
            if retry_indexing {
                last_index_retry = Instant::now();
            }
            let sweep_untracked = match last_untracked_sweep {
                Some(last) => last.elapsed() >= UNTRACKED_SWEEP_EVERY,
                None => true,
            };
            if sweep_untracked {
                last_untracked_sweep = Some(Instant::now());
            }
            if let Some(report) = run_tracked(&state, "scheduled", retry_indexing, sweep_untracked).await {
                if report.is_noteworthy() {
                    tracing::info!(?report, "Background maintenance pass finished");
                } else {
                    tracing::debug!(?report, "Background maintenance pass finished");
                }
            }
            crate::backup::run_scheduled(&state);
            wait = state.settings().maintenance.interval.max(DISABLED_RECHECK);
        }
    })
}

fn set_next_run(state: &AppState, wait: Option<Duration>) {
    if let Ok(mut status) = state.maintenance_status.lock() {
        status.next_run_at = wait
            .and_then(|wait| chrono::Duration::from_std(wait).ok())
            .map(|wait| (Utc::now() + wait).to_rfc3339());
    }
}

/// Runs a pass and records it for the System page. Returns `None` without
/// running when another pass is still in progress, here or in another server on the same database.
pub async fn run_tracked(
    state: &AppState,
    trigger: &'static str,
    retry_indexing: bool,
    sweep_untracked: bool,
) -> Option<MaintenanceReport> {
    {
        let mut status = state.maintenance_status.lock().ok()?;
        if status.running {
            return None;
        }
        status.running = true;
        status.last_trigger = Some(trigger);
        status.last_started_at = Some(Utc::now().to_rfc3339());
    }
    let claim = state.storage.exclusive("maintenance").await;
    let report = match &claim {
        Ok(Some(_)) => run_pass(state, retry_indexing, sweep_untracked).await,
        Ok(None) => {
            tracing::warn!("Another server on this database is doing its maintenance, so this pass was skipped");
            if let Ok(mut status) = state.maintenance_status.lock() {
                status.running = false;
            }
            return None;
        }
        Err(error) => {
            tracing::warn!(error = %format!("{error:#}"), "Maintenance could not start");
            MaintenanceReport {
                failures: 1,
                ..MaintenanceReport::default()
            }
        }
    };
    drop(claim);
    if let Ok(mut status) = state.maintenance_status.lock() {
        status.running = false;
        status.last_finished_at = Some(Utc::now().to_rfc3339());
        status.last_report = Some(report.clone());
    }
    Some(report)
}

/// Runs one maintenance pass.
pub async fn run_pass(state: &AppState, retry_indexing: bool, sweep_untracked: bool) -> MaintenanceReport {
    let runtime = state.settings();
    let settings = &runtime.maintenance;
    let storage = &state.storage;
    let mut report = MaintenanceReport::default();
    fn failed(report: &mut MaintenanceReport, step: &str, error: anyhow::Error) {
        tracing::warn!(step, error = %format!("{error:#}"), "A maintenance step failed");
        report.failures += 1;
        report.failed_steps.push(step.to_owned());
    }

    // Workspaces that were being deleted when the server stopped; their files are collected below.
    match storage.unfinished_workspace_deletions().await {
        Ok(unfinished) => {
            for workspace_id in unfinished {
                if let Err(error) = storage.finish_workspace_deletion(&workspace_id).await {
                    failed(&mut report, "workspace deletion", error);
                }
            }
        }
        Err(error) => failed(&mut report, "workspace deletion", error),
    }

    match storage.purge_expired_refresh_tokens(&Utc::now().to_rfc3339()).await {
        Ok(count) => report.refresh_tokens_purged = count,
        Err(error) => failed(&mut report, "refresh tokens", error),
    }

    // The free space of the day, for the forecast (V0.12.194).
    if let Some(free) = crate::quotas::free_disk_bytes(storage.data_dir()) {
        if let Err(error) = crate::disk_days::note(storage.data_dir(), Utc::now().date_naive(), free) {
            failed(&mut report, "disk forecast", error);
        }
    }

    // The answers kept for a repeated request (V0.12.160).
    if let Err(error) = storage.purge_idempotency_keys().await {
        failed(&mut report, "idempotency keys", error);
    }

    // Reviewers whose items are past their review date get a reminder, once per window.
    match crate::review_reminders::send_due(state).await {
        Ok(0) => {}
        Ok(count) => tracing::info!(count, "Review reminders were sent"),
        Err(error) => failed(&mut report, "review reminders", error),
    }

    // CAIRN's routines whose date has come (V0.9.63).
    match crate::agent_routines::run_due(state).await {
        Ok(0) => {}
        Ok(count) => tracing::info!(count, "CAIRN routines ran"),
        Err(error) => failed(&mut report, "routines", error),
    }

    // Routines that run on an event (V0.9.64): files indexed or marked outdated since they last looked.
    match crate::agent_routines::run_due_events(state).await {
        Ok(0) => {}
        Ok(count) => tracing::info!(count, "CAIRN event routines ran"),
        Err(error) => failed(&mut report, "event routines", error),
    }

    // CAIRN's weekly memory upkeep, for the workspaces that turned it on (V0.9.56).
    match crate::agent_upkeep::run_due(state).await {
        Ok(0) => {}
        Ok(count) => tracing::info!(count, "Memory upkeep added findings to the review queue"),
        Err(error) => failed(&mut report, "memory upkeep", error),
    }

    // Recurring tasks make the tasks that are owed, once for each occurrence date.
    match crate::recurring::make_due(state).await {
        Ok(0) => {}
        Ok(count) => tracing::info!(count, "Recurring tasks made tasks"),
        Err(error) => failed(&mut report, "recurring tasks", error),
    }

    // Owners of workspaces that are nearly at their storage allowance (V0.12.155).
    match crate::quotas::warn_nearly_full(state).await {
        Ok(0) => {}
        Ok(count) => tracing::info!(count, "Owners were told that a workspace is nearly full"),
        Err(error) => failed(&mut report, "storage warnings", error),
    }

    // The people whose tasks are due or overdue are told once for each due date.
    match crate::task_reminders::send_due(state).await {
        Ok(0) => {}
        Ok(count) => tracing::info!(count, "Task reminders were sent"),
        Err(error) => failed(&mut report, "task reminders", error),
    }

    // Saved searches someone asked to be told about, once a day.
    match crate::search_alerts::run_due(state).await {
        Ok(0) => {}
        Ok(count) => tracing::info!(count, "Saved search alerts were sent"),
        Err(error) => failed(&mut report, "search alerts", error),
    }

    // Chat digests: a count and a link, once a day per destination and kind.
    match crate::chat::send_due(state).await {
        Ok(0) => {}
        Ok(count) => tracing::info!(count, "Chat digests were sent"),
        Err(error) => failed(&mut report, "chat digests", error),
    }

    // Access to a workspace ends at a guest's end date whether or not this has run; it writes the end to the trail.
    if let Err(error) = storage.record_expired_guests().await {
        failed(&mut report, "guest expiry", error);
    }

    // Kept a week past expiry, so "this link expired" can still be explained.
    match storage
        .purge_expired_access_links(&(Utc::now() - chrono::Duration::days(7)).to_rfc3339())
        .await
    {
        Ok(count) => report.access_links_purged = count,
        Err(error) => failed(&mut report, "invitation and reset links", error),
    }

    // The clocks this one has to agree with (V0.12.195).
    match storage.database_time().await {
        Ok(Some(time)) => crate::clock::heard("database", time),
        Ok(None) => {}
        Err(error) => failed(&mut report, "the database's clock", error),
    }
    crate::identity::check_clock(state).await;

    for problem in crate::attention::problems(state) {
        tracing::warn!("{problem}");
    }

    if settings.job_retention_days > 0 {
        let cutoff = (Utc::now() - chrono::Duration::days(settings.job_retention_days)).to_rfc3339();
        match storage.prune_finished_jobs(&cutoff).await {
            Ok(count) => report.jobs_pruned = count,
            Err(error) => failed(&mut report, "jobs", error),
        }
    }

    if settings.blob_gc {
        let grace = chrono::Duration::from_std(BLOB_GRACE).unwrap_or_else(|_| chrono::Duration::hours(1));
        match storage.collect_orphan_blobs(grace, BLOB_BATCH).await {
            Ok(collection) => {
                report.blobs_removed = collection.removed.len();
                report.blob_bytes_reclaimed = collection.bytes;
                for hash in &collection.removed {
                    if state.converter.forget(hash) {
                        report.previews_removed += 1;
                    }
                }
            }
            Err(error) => failed(&mut report, "blobs", error),
        }
        match state.converter.prune_orphans(storage).await {
            Ok(count) => report.previews_removed += count,
            Err(error) => failed(&mut report, "previews", error),
        }
        if sweep_untracked {
            match storage.sweep_untracked_blob_files(BLOB_GRACE).await {
                Ok(count) => report.untracked_files_removed = count,
                Err(error) => failed(&mut report, "untracked blob files", error),
            }
        }
    }

    if runtime.system_audit_retention_days > 0 {
        let cutoff = (Utc::now() - chrono::Duration::days(runtime.system_audit_retention_days)).to_rfc3339();
        match storage.prune_system_events(&cutoff).await {
            Ok(count) => report.system_events_pruned = count,
            Err(error) => failed(&mut report, "system audit events", error),
        }
    }

    if runtime.cairn_trace_days > 0 {
        let cutoff = (Utc::now() - chrono::Duration::days(runtime.cairn_trace_days)).to_rfc3339();
        match storage.prune_agent_runs(&cutoff).await {
            Ok(count) => report.agent_runs_pruned = count,
            Err(error) => failed(&mut report, "CAIRN run traces", error),
        }
    }

    // What each organization keeps of CAIRN's history, chats and personal memory (V0.9.100): the shorter of its setting and the server's.
    if let Ok(organizations) = storage.organization_ids().await {
        for organization_id in organizations {
            match storage.apply_organization_retention(&organization_id).await {
                Ok(removed) => report.agent_runs_pruned += removed.run_histories as u64,
                Err(error) => failed(&mut report, "organization retention", error),
            }
        }
    }

    let data_dir = std::path::PathBuf::from(&state.instance.data_dir);
    let retention = runtime.logging.retention_days;
    match tokio::task::spawn_blocking(move || crate::logs::prune_log_files(&data_dir, retention)).await {
        Ok(count) => report.log_files_removed = count,
        Err(error) => failed(&mut report, "log files", error.into()),
    }

    report.counters_pruned = state.guards.prune() + state.telemetry.prune();
    report.channels_pruned = state.event_bus.prune();

    if retry_indexing {
        state.index_queue.resume_pending().await;
    }
    // Cheap when nothing is missing: no job is created for an up-to-date
    // workspace or one without an embedding provider.
    state.embedding_queue.resume_pending().await;

    match storage.optimize().await {
        Ok(done) => report.database = done,
        Err(error) => failed(&mut report, "database optimize", error),
    }
    // Reads every record and looks for every stored file, so it goes with the daily sweep.
    if sweep_untracked {
        match storage.check_consistency().await {
            Ok(found) if found.is_empty() => report.database.push("the records agree with each other".to_owned()),
            Ok(found) => {
                tracing::warn!(found = found.join("; "), "The check of the data found something");
                report.database.extend(found);
            }
            Err(error) => failed(&mut report, "data check", error),
        }
    }
    report
}
