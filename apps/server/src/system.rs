//! System administration: the `/v1/system/*` API, settings that system
//! administrators change at run time, and what the server observes about
//! itself (its instance, the clients calling it, its traffic).
//!
//! Every route here requires a system administrator. Changes are recorded in
//! the durable system audit trail and logged under the `audit` target.

pub(crate) mod console;

use std::{
    collections::{BTreeMap, HashMap, VecDeque},
    net::SocketAddr,
    path::PathBuf,
    sync::{
        atomic::{AtomicU64, AtomicUsize, Ordering},
        Arc, Mutex, RwLock,
    },
    time::{Duration, Instant},
};

use axum::{
    extract::{ConnectInfo, Path, Query, Request, State},
    http::{header, HeaderMap, HeaderName, HeaderValue, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use chrono::Utc;
use repomemo_domain::{
    CountByLabel, IndexingJobStatus, SystemAuditEvent, SystemStatistics, SystemUser, WorkspaceUsage,
    CONNECTOR_SYNC_JOB_KIND, REPO_SYNC_JOB_KIND,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::{
    logs::{self, ConsoleFormat, LogFileInfo, LogQuery, LogRecord, CATEGORIES},
    maintenance::{self, MaintenanceReport},
    map_storage_error,
    security::client_ip,
    ApiError, AppState, AuthenticatedSubject, Quota, RuntimeSettings, SessionSubject,
};

mod log_views;
mod overview;
mod settings;
mod support;
mod users;
pub(crate) use log_views::*;
pub(crate) use overview::*;
pub(crate) use settings::*;
pub(crate) use support::support_bundle;
pub(crate) use users::*;

// ---------------------------------------------------------------------------
// Maintenance status

#[derive(Debug, Clone, Default, Serialize)]
pub(crate) struct MaintenanceStatus {
    pub running: bool,
    pub last_started_at: Option<String>,
    pub last_finished_at: Option<String>,
    /// `scheduled` or `manual`.
    pub last_trigger: Option<&'static str>,
    pub last_report: Option<MaintenanceReport>,
    pub next_run_at: Option<String>,
}

// ---------------------------------------------------------------------------
// Handlers

/// A personal access token without the `admin` or `system` scope (a session has none to lack).
fn lacks_admin_scope(subject: &AuthenticatedSubject) -> bool {
    subject
        .token
        .as_ref()
        .is_some_and(|grant| !(grant.admin || grant.system))
}

/// The system pages and API: open to system administrators and app administrators.
pub(crate) fn require_system_admin(subject: &AuthenticatedSubject) -> Result<(), ApiError> {
    // A token reads the System area only with the `admin` or `system` scope, as the API guide says.
    if lacks_admin_scope(subject) {
        return Err(ApiError::forbidden_because(
            "Reading the System area with a token needs the admin or system scope.",
        ));
    }
    if subject.is_system_admin || subject.is_app_admin {
        Ok(())
    } else {
        Err(ApiError::forbidden_because(
            "Only system and app administrators can use this.",
        ))
    }
}

/// CAIRN's administration (V0.9.71): system administrators by right and the people they made CAIRN administrators, with a
/// signed-in session or a personal access token with the `system` scope, so a leaked read-and-write token cannot change how
/// CAIRN is administered.
pub(crate) fn require_cairn_admin(subject: &AuthenticatedSubject) -> Result<(), ApiError> {
    if !(subject.is_system_admin || subject.is_cairn_admin) {
        return Err(ApiError::forbidden_because(
            "Only system administrators and CAIRN administrators can change how CAIRN is administered.",
        ));
    }
    require_system_change(subject)
}

/// Reading CAIRN's administration: the people of [`require_cairn_admin`] and app administrators, who read and change nothing,
/// as they do in System.
pub(crate) fn require_cairn_reader(subject: &AuthenticatedSubject) -> Result<(), ApiError> {
    if lacks_admin_scope(subject) {
        return Err(ApiError::forbidden_because(
            "Reading CAIRN's administration with a token needs the admin or system scope.",
        ));
    }
    if subject.is_system_admin || subject.is_cairn_admin || subject.is_app_admin {
        Ok(())
    } else {
        Err(ApiError::forbidden_because(
            "Only system, CAIRN and app administrators can read how CAIRN is administered.",
        ))
    }
}

/// What only system administrators do (review M8): roles, run-time settings,
/// other people's sessions, lockouts and passwords, the environment, and the
/// raw log files. App administrators read the System pages and run jobs and
/// maintenance.
pub(crate) fn require_full_system_admin(subject: &AuthenticatedSubject) -> Result<(), ApiError> {
    if lacks_admin_scope(subject) {
        return Err(ApiError::forbidden_because(
            "Using the System area with a token needs the admin or system scope.",
        ));
    }
    if subject.is_system_admin {
        Ok(())
    } else {
        Err(ApiError::forbidden_because(
            "Only system administrators can do this; app administrators read these pages and run jobs and maintenance.",
        ))
    }
}

/// Changes in the System area need a signed-in session or a personal access
/// token with the `system` scope, so a leaked read-and-write token cannot
/// sign people out or run maintenance.
pub(crate) fn require_system_change(subject: &AuthenticatedSubject) -> Result<(), ApiError> {
    if subject.token.as_ref().is_some_and(|token| !token.system) {
        return Err(ApiError::forbidden_because(
            "System changes need a signed-in session or a personal access token with the system scope.",
        ));
    }
    Ok(())
}

/// Records a system administration action durably and in the log.
pub(crate) async fn audit(state: &AppState, subject: &AuthenticatedSubject, action: &str, detail: String) {
    tracing::info!(target: "audit", user_id = %subject.user_id, action, detail = %detail, "System administration");
    if let Err(error) = state
        .storage
        .record_system_event(Some(&subject.user_id), action, &detail)
        .await
    {
        tracing::error!(error = %error, "Failed to record a system audit event");
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct JobsQuery {
    status: Option<String>,
    limit: Option<i64>,
    cursor: Option<String>,
}

#[derive(Debug, Serialize)]
pub(crate) struct SystemJob {
    #[serde(flatten)]
    job: IndexingJobStatus,
    workspace_name: Option<String>,
    /// Whether *Retry* can run it again.
    retryable: bool,
    /// What to change so that it does not fail again, for a failed job (V0.12.144).
    advice: Option<&'static str>,
}

/// A failed job can be run again when what it was for is known: a file, a workspace, or the repository or tracker of a sync.
fn retryable(job: &IndexingJobStatus) -> bool {
    job.status == "failed"
        && match job.kind.as_str() {
            "indexing" => job.artifact_id.is_some() || job.source_id.is_none(),
            "embedding" => true,
            REPO_SYNC_JOB_KIND | CONNECTOR_SYNC_JOB_KIND => job.source_id.is_some(),
            _ => false,
        }
}

/// What to change after a failure, from what it says. The words are the ones the providers, the git client, the database and this
/// server use; what none of them matches gets the advice for its kind.
fn advice(kind: &str, message: &str) -> &'static str {
    let message = message.to_lowercase();
    let says = |words: &[&str]| words.iter().any(|word| message.contains(word));
    if says(&["interrupted by a server", "server stopped"]) {
        return "The server stopped while this ran. Run it again; if the server stops each time, look at its memory and its log.";
    }
    if says(&["disk is full", "no space left", "out of disk space"]) {
        return "The disk is full. Free some space or move the data folder, then run it again.";
    }
    if says(&["allowance", "storage limit", "larger than"]) {
        return "A limit was reached. Raise it in System › Settings › Limits, or make what it read smaller.";
    }
    if says(&["database is locked", "pool timed out"]) {
        return "The database was busy. Run it again; if it repeats, lower the number of files indexed at once.";
    }
    if says(&["rate limit", "too many requests", "429"]) {
        return "The other side asked to wait. Run it again later, or ask it for a higher limit.";
    }
    if says(&[
        "401",
        "403",
        "api key",
        "unauthorized",
        "refused the token",
        "authentication",
        "permission denied",
    ]) {
        return match kind {
            REPO_SYNC_JOB_KIND => {
                "Replace the repository's token or deploy key in the workspace's Settings › Repositories."
            }
            CONNECTOR_SYNC_JOB_KIND => "Replace the connector's token in the workspace's Settings › Connectors.",
            _ => "Check the key of the AI provider in CAIRN's administration.",
        };
    }
    if says(&[
        "timed out",
        "timeout",
        "to connect",
        "connection",
        "dns",
        "unreachable",
        "error sending request",
    ]) {
        return "The other side did not answer. Check that this server can reach its address, then run it again.";
    }
    match kind {
        REPO_SYNC_JOB_KIND => {
            "Check the repository's address, branch and token in the workspace's Settings › Repositories."
        }
        CONNECTOR_SYNC_JOB_KIND => "Check the connector's address and token in the workspace's Settings › Connectors.",
        "embedding" => "Check the embedding model and its address in CAIRN's administration.",
        "cairn_init" => "Set CAIRN up again in the workspace's Settings › CAIRN and models.",
        _ => "Open the file to see whether it can be read; replace it with a good copy, or delete it.",
    }
}

/// Runs a failed job again (V0.11.246): its one file or the whole workspace; since V0.12.144 also a sync, or the passages of a
/// workspace that have no search vector yet. Answers with the new job, or the failed one when the work waits for its turn.
pub(crate) async fn retry_job(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(job_id): Path<String>,
) -> Result<(StatusCode, Json<IndexingJobStatus>), ApiError> {
    require_system_admin(&subject)?;
    require_system_change(&subject)?;
    let job = state
        .storage
        .get_job(&job_id)
        .await
        .map_err(map_storage_error)?
        .ok_or_else(|| ApiError::not_found("Job was not found."))?;
    if !retryable(&job) {
        return Err(ApiError::conflict(
            "Only a failed job whose file, workspace, repository or tracker is known can be run again.",
        ));
    }
    let running = || ApiError::conflict("This is already running.");
    let actor = Some(subject.user_id.clone());
    let started = match (job.kind.as_str(), job.source_id.as_deref()) {
        ("embedding", _) => {
            state.embedding_queue.request(&job.workspace_id);
            job
        }
        (REPO_SYNC_JOB_KIND, Some(source_id)) => {
            let source = state
                .core
                .repo_source(source_id)
                .await
                .map_err(crate::errors::map_core_error)?;
            let started = state.repo_sync.start(&source, actor).await;
            started.map_err(crate::errors::map_core_error)?.ok_or_else(running)?
        }
        (CONNECTOR_SYNC_JOB_KIND, Some(source_id)) => {
            let source = state
                .core
                .connector_source(source_id)
                .await
                .map_err(crate::errors::map_core_error)?;
            let started = state.connector_sync.start(&source, actor).await;
            started.map_err(crate::errors::map_core_error)?.ok_or_else(running)?
        }
        _ => index_again(&state, &subject, &job).await?,
    };
    audit(
        &state,
        &subject,
        "job_retried",
        format!("Ran a failed job again: {job_id}."),
    )
    .await;
    Ok((StatusCode::ACCEPTED, Json(started)))
}

async fn index_again(
    state: &AppState,
    subject: &AuthenticatedSubject,
    job: &IndexingJobStatus,
) -> Result<IndexingJobStatus, ApiError> {
    match job.artifact_id.as_deref() {
        Some(artifact_id) => state
            .index_queue
            .enqueue_manual(artifact_id, &subject.user_id)
            .await
            .map_err(crate::errors::map_core_error),
        None => crate::artifacts::start_workspace_index(state, &subject.user_id, job.workspace_id.clone()).await,
    }
}

pub(crate) async fn jobs(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Query(query): Query<JobsQuery>,
) -> Result<(HeaderMap, Json<Vec<SystemJob>>), ApiError> {
    require_system_admin(&subject)?;
    let names = state.storage.workspace_names().await.map_err(map_storage_error)?;
    let limit = query.limit.unwrap_or(100).clamp(1, 100);
    let (mut jobs, total) = state
        .storage
        .list_all_jobs_page(
            query.status.as_deref().filter(|status| !status.is_empty()),
            query.cursor.as_deref(),
            limit + 1,
        )
        .await
        .map_err(map_storage_error)?;
    let more = jobs.len() as i64 > limit;
    jobs.truncate(limit as usize);
    let mut headers = HeaderMap::new();
    headers.insert(
        HeaderName::from_static("x-total-count"),
        HeaderValue::from(total.max(0) as u64),
    );
    if more {
        if let Some(last) = jobs.last() {
            headers.insert(
                HeaderName::from_static("x-next-cursor"),
                HeaderValue::try_from(&last.id).map_err(|_| ApiError::bad_request("Invalid cursor"))?,
            );
        }
    }
    Ok((
        headers,
        Json(
            jobs.into_iter()
                .map(|job| SystemJob {
                    workspace_name: names.get(&job.workspace_id).cloned(),
                    retryable: retryable(&job),
                    advice: (job.status == "failed")
                        .then(|| advice(&job.kind, job.error_message.as_deref().unwrap_or_default())),
                    job,
                })
                .collect(),
        ),
    ))
}

pub(crate) async fn get_maintenance(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
) -> Result<Json<MaintenanceStatus>, ApiError> {
    require_system_admin(&subject)?;
    Ok(Json(maintenance_status(&state)))
}

/// Runs a maintenance pass now, including the steps that normally run less
/// often (retrying failed indexing, sweeping untracked files).
pub(crate) async fn run_maintenance(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
) -> Result<Json<MaintenanceStatus>, ApiError> {
    require_system_admin(&subject)?;
    require_system_change(&subject)?;
    let report = maintenance::run_tracked(&state, "manual", true, true)
        .await
        .ok_or_else(|| ApiError::conflict("Maintenance is already running."))?;
    audit(
        &state,
        &subject,
        "maintenance_run",
        format!(
            "Ran maintenance: {} blobs removed, {} jobs pruned, {} tokens purged, {} failures.",
            report.blobs_removed, report.jobs_pruned, report.refresh_tokens_purged, report.failures
        ),
    )
    .await;
    Ok(Json(maintenance_status(&state)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failure_says_what_to_change() {
        for (kind, message, expected) in [
            ("indexing", "Interrupted by a server restart.", "The server stopped"),
            ("indexing", "database or disk is full", "The disk is full"),
            (
                "repo_sync",
                "Authentication failed for the repository",
                "Replace the repository's token",
            ),
            (
                "connector_sync",
                "The tracker refused the token.",
                "Replace the connector's token",
            ),
            (
                "connector_sync",
                "Connector was not found.",
                "Check the connector's address",
            ),
            (
                "embedding",
                "error sending request for url",
                "The other side did not answer",
            ),
            ("embedding", "The model gave no vector", "Check the embedding model"),
            ("indexing", "", "Open the file"),
        ] {
            assert!(advice(kind, message).starts_with(expected), "{kind}: {message}");
        }
    }
    #[test]
    fn every_setting_reads_back_what_was_applied() {
        let mut settings = crate::tests_support::runtime_settings();
        for spec in SETTINGS {
            let value = match spec.kind {
                SettingKind::Boolean => json!(false),
                SettingKind::Integer => json!(spec.max),
                SettingKind::Choice => json!(spec.options.last().unwrap().0),
            };
            apply_setting(&mut settings, spec.key, &value).unwrap();
            assert_eq!(read_setting(&settings, spec.key), value, "{}", spec.key);
        }
        assert!(apply_setting(&mut settings, "login_max_failures", &json!(-1)).is_err());
        assert!(apply_setting(&mut settings, "blob_gc", &json!("yes")).is_err());
        assert!(apply_setting(&mut settings, "repo_poll_seconds", &json!(10)).is_err());
        assert!(apply_setting(&mut settings, "jwt_secret", &json!("x")).is_err());
        apply_setting(&mut settings, "repo_poll_seconds", &json!(0)).unwrap();
        assert_eq!(settings.repo_poll_interval, None);
        assert!(apply_setting(&mut settings, "log_http_level", &json!("loud")).is_err());
        assert!(
            apply_setting(&mut settings, "log_level", &json!("off")).is_err(),
            "the default level stays on"
        );

        // Choosing levels here replaces a RUST_LOG filter from the environment.
        let mut settings = crate::tests_support::runtime_settings();
        settings.logging.env_filter = Some("debug".to_owned());
        apply_setting(&mut settings, "log_console_format", &json!("json")).unwrap();
        assert_eq!(
            settings.logging.env_filter.as_deref(),
            Some("debug"),
            "the format does not touch the filter"
        );
        apply_setting(&mut settings, "log_http_level", &json!("debug")).unwrap();
        assert_eq!(settings.logging.env_filter, None);
        assert!(settings.logging.directives().contains("tower_http=debug"));
    }

    #[test]
    fn metrics_are_written_in_the_openmetrics_text_format() {
        let mut out = Exposition::default();
        out.gauge("repomemo_users", "Accounts.", 3);
        out.counter("repomemo_http_requests", "Requests.", 10);
        out.labelled_gauge(
            "repomemo_jobs",
            "Jobs.",
            "status",
            &[("running".to_owned(), 2), ("say \"hi\"".to_owned(), 1)],
        );
        repomemo_domain::timings::observe("exposition test", "a\"b", Duration::from_millis(300));
        out.times("repomemo_wait_seconds", "Waits.", "queue", "exposition test");
        let text = out.finish();
        for line in [
            "# TYPE repomemo_wait_seconds histogram",
            r#"repomemo_wait_seconds_bucket{queue="a\"b",le="0.25"} 0"#,
            r#"repomemo_wait_seconds_bucket{queue="a\"b",le="0.5"} 1"#,
            r#"repomemo_wait_seconds_bucket{queue="a\"b",le="+Inf"} 1"#,
            r#"repomemo_wait_seconds_sum{queue="a\"b"} 0.3"#,
        ] {
            assert!(text.lines().any(|found| found == line), "{line} in {text}");
        }
        assert!(text.contains(
            "# TYPE repomemo_users gauge
# HELP repomemo_users Accounts.
repomemo_users 3
"
        ));
        assert!(text.contains(
            "repomemo_http_requests_total 10
"
        ));
        assert!(text.contains(
            "repomemo_jobs{status=\"running\"} 2
"
        ));
        assert!(text.contains(
            "repomemo_jobs{status=\"say \\\"hi\\\"\"} 1
"
        ));
        assert!(text.ends_with(
            "# EOF
"
        ));
    }

    #[test]
    fn user_agents_are_summarised() {
        assert_eq!(
            describe_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0 Safari/537.36 Edg/130.0"),
            "Edge on Windows"
        );
        assert_eq!(
            describe_agent("Mozilla/5.0 (Macintosh; Intel Mac OS X 14_0) Gecko/20100101 Firefox/131.0"),
            "Firefox on macOS"
        );
        assert_eq!(describe_agent("curl/8.4.0"), "curl");
        assert_eq!(describe_agent(""), "Unknown client");
    }

    #[test]
    fn telemetry_counts_requests_and_clients() {
        let telemetry = Telemetry::default();
        let sighting = || {
            Some((
                "10.0.0.1".to_owned(),
                Some("http://127.0.0.1:3021".to_owned()),
                Some("web".to_owned()),
                "Chrome on Windows".to_owned(),
            ))
        };
        telemetry.record(StatusCode::OK, sighting());
        telemetry.record(StatusCode::TOO_MANY_REQUESTS, sighting());
        telemetry.record(StatusCode::INTERNAL_SERVER_ERROR, None);
        let traffic = telemetry.traffic();
        assert_eq!(
            (
                traffic.requests,
                traffic.client_errors,
                traffic.server_errors,
                traffic.rate_limited
            ),
            (3, 1, 1, 1)
        );
        assert_eq!(traffic.requests_last_hour, 3);
        assert_eq!(traffic.requests_per_minute_last_hour.len(), TRAFFIC_MINUTES);
        let clients = telemetry.clients();
        assert_eq!(clients.len(), 1);
        assert_eq!(clients[0].requests, 2);
    }
}
