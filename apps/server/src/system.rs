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

// ---------------------------------------------------------------------------
// Run-time settings

/// The run-time settings in force, swapped as a whole when a system
/// administrator changes one, plus the defaults the environment gave.
pub(crate) struct SettingsCell {
    defaults: RuntimeSettings,
    current: RwLock<Arc<RuntimeSettings>>,
    /// Where log files go when file logging is on.
    data_dir: PathBuf,
    /// The daily allowance of background AI calls the core spends from.
    background_limit: std::sync::OnceLock<Arc<std::sync::atomic::AtomicU32>>,
    /// The clone size and time limits the core reads.
    clone_limits: std::sync::OnceLock<repomemo_api::CloneLimitHandles>,
}

impl SettingsCell {
    pub(crate) fn new(defaults: RuntimeSettings, data_dir: PathBuf) -> Self {
        Self {
            current: RwLock::new(Arc::new(defaults.clone())),
            defaults,
            data_dir,
            background_limit: std::sync::OnceLock::new(),
            clone_limits: std::sync::OnceLock::new(),
        }
    }

    /// Keeps `limit` equal to the background AI allowance of the settings in
    /// force, now and after every change.
    pub(crate) fn share_background_limit(&self, limit: Arc<std::sync::atomic::AtomicU32>) {
        limit.store(
            self.current().background_ai_per_day,
            std::sync::atomic::Ordering::Relaxed,
        );
        let _ = self.background_limit.set(limit);
    }

    /// Keeps the core's clone limits equal to the settings in force.
    pub(crate) fn share_clone_limits(&self, handles: repomemo_api::CloneLimitHandles) {
        let settings = self.current();
        handles
            .max_mb
            .store(settings.repo_clone_max_mb, std::sync::atomic::Ordering::Relaxed);
        handles.timeout_minutes.store(
            settings.repo_clone_timeout_minutes,
            std::sync::atomic::Ordering::Relaxed,
        );
        let _ = self.clone_limits.set(handles);
    }

    pub(crate) fn current(&self) -> Arc<RuntimeSettings> {
        self.current
            .read()
            .map(|settings| settings.clone())
            .unwrap_or_else(|poisoned| poisoned.into_inner().clone())
    }

    /// Swaps in new settings and applies the logging part to the running
    /// log stack.
    fn replace(&self, settings: RuntimeSettings) {
        if let Err(error) = logs::apply(&settings.logging, &self.data_dir) {
            tracing::warn!(error = %format!("{error:#}"), "The logging settings could not be applied");
        }
        if let Some(limit) = self.background_limit.get() {
            limit.store(settings.background_ai_per_day, std::sync::atomic::Ordering::Relaxed);
        }
        if let Some(handles) = self.clone_limits.get() {
            handles
                .max_mb
                .store(settings.repo_clone_max_mb, std::sync::atomic::Ordering::Relaxed);
            handles.timeout_minutes.store(
                settings.repo_clone_timeout_minutes,
                std::sync::atomic::Ordering::Relaxed,
            );
        }
        let mut current = self.current.write().unwrap_or_else(|poisoned| poisoned.into_inner());
        *current = Arc::new(settings);
    }

    /// Applies the stored overrides on top of the defaults. Invalid stored
    /// values (from an older version, or edited by hand) are logged and
    /// skipped.
    pub(crate) fn load_overrides(&self, overrides: &[(String, Value)]) {
        let mut settings = self.defaults.clone();
        for (key, value) in overrides {
            if let Err(message) = apply_setting(&mut settings, key, value) {
                tracing::warn!(setting = %key, error = %message, "Ignoring an invalid stored system setting");
            }
        }
        self.replace(settings);
    }
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
enum SettingKind {
    Boolean,
    Integer,
    /// One of `options`.
    Choice,
}

struct SettingSpec {
    key: &'static str,
    group: &'static str,
    label: &'static str,
    description: &'static str,
    kind: SettingKind,
    min: i64,
    max: i64,
    unit: &'static str,
    /// The allowed values of a choice, with their labels.
    options: &'static [(&'static str, &'static str)],
}

const LEVEL_OPTIONS: &[(&str, &str)] = &[
    ("off", "Off"),
    ("error", "Errors only"),
    ("warn", "Warnings and errors"),
    ("info", "Information and up"),
    ("debug", "Debug and up"),
    ("trace", "Everything (trace)"),
];

const FORMAT_OPTIONS: &[(&str, &str)] = &[
    ("text", "Readable text"),
    ("compact", "Compact text"),
    ("json", "JSON lines"),
];

/// The setting holding a log category's level.
fn category_setting(category: &str) -> String {
    format!("log_{category}_level")
}

const ORGANIZATION_CREATOR_OPTIONS: &[(&str, &str)] = &[
    ("administrators", "System administrators only"),
    ("everyone", "Every verified account"),
];

const TWO_STEP_OPTIONS: &[(&str, &str)] = &[
    ("nobody", "Nobody"),
    ("administrators", "Administrators"),
    ("everyone", "Everyone"),
];

const LOCAL_LINKER_OPTIONS: &[(&str, &str)] = &[
    ("system_admins", "System administrators only"),
    ("workspace_admins", "Workspace administrators"),
];

const SETTINGS: &[SettingSpec] = &[
    SettingSpec { key: "allow_registration", group: "Accounts", label: "Open registration", description: "Anyone who can reach the server can create an account. When off, people join with an invitation link from a workspace or organization administrator; the first account can always register. Email addresses are not verified, so leave it off on a server others can reach.", kind: SettingKind::Boolean, min: 0, max: 1, unit: "", options: &[] },
    SettingSpec { key: "organization_creators", group: "Accounts", label: "Who can create organizations", description: "An organization is a boundary of its own, and its creator becomes its owner. By default only system administrators create one and invite people into it; open it to every verified account only on a server where everyone is trusted to start teams.", kind: SettingKind::Choice, min: 0, max: 0, unit: "", options: ORGANIZATION_CREATOR_OPTIONS },
    SettingSpec { key: "local_repository_linkers", group: "Accounts", label: "Who can link a local repository", description: "A local link makes the server read a folder of its own disk, under the folders the operator listed in REPOMEMO_REPO_ROOTS, which may belong to other teams. By default only system administrators link one; the other choice lets any workspace administrator. Remote repositories are not affected.", kind: SettingKind::Choice, min: 0, max: 0, unit: "", options: LOCAL_LINKER_OPTIONS },
    SettingSpec { key: "access_token_ttl_minutes", group: "Accounts", label: "Access token lifetime", description: "How long a sign-in token is valid before the browser renews it silently.", kind: SettingKind::Integer, min: 5, max: 1440, unit: "minutes", options: &[] },
    SettingSpec { key: "refresh_token_ttl_days", group: "Accounts", label: "Session lifetime", description: "How long a session lasts without use before people must sign in again.", kind: SettingKind::Integer, min: 1, max: 365, unit: "days", options: &[] },
    SettingSpec { key: "auth_requests_per_minute", group: "Protection", label: "Sign-in requests per address", description: "Sign-ins and registrations allowed per client address each minute (session renewals get four times as many). 0 turns the limit off.", kind: SettingKind::Integer, min: 0, max: 10_000, unit: "per minute", options: &[] },
    SettingSpec { key: "two_step_requirement", group: "Protection", label: "Require two-step sign-in", description: "Who must use two-step sign-in. A covered person who has not set it up has seven days, from when this was set or their account was made; after that they can only sign in and set it up. Personal access tokens are not affected.", kind: SettingKind::Choice, min: 0, max: 0, unit: "", options: TWO_STEP_OPTIONS },
    SettingSpec { key: "login_max_failures", group: "Protection", label: "Failed sign-ins before lockout", description: "Consecutive failures for one account from one address before it is locked; after five times as many from all addresses the account is locked everywhere. 0 turns lockout off.", kind: SettingKind::Integer, min: 0, max: 1_000, unit: "failures", options: &[] },
    SettingSpec { key: "login_lockout_minutes", group: "Protection", label: "Lockout length", description: "How long a locked account waits before sign-in is allowed again.", kind: SettingKind::Integer, min: 1, max: 1440, unit: "minutes", options: &[] },
    SettingSpec { key: "ai_requests_per_hour", group: "AI", label: "AI requests per person", description: "Answers, overviews, summaries and assistant AI actions each person may start per hour. 0 is unlimited.", kind: SettingKind::Integer, min: 0, max: 100_000, unit: "per hour", options: &[] },
    SettingSpec { key: "heavy_requests_per_minute", group: "Protection", label: "Heavy requests per person", description: "Searches, questions to the map, health checks, figures and file queries each person may make per minute. 0 turns the limit off.", kind: SettingKind::Integer, min: 0, max: 100_000, unit: "per minute", options: &[] },
    SettingSpec { key: "background_ai_per_day", group: "AI", label: "Background AI calls per workspace", description: "Image descriptions and embedding batches the server makes on its own for one workspace per day. Work beyond it waits for the next day. 0 is unlimited.", kind: SettingKind::Integer, min: 0, max: 1_000_000, unit: "per day", options: &[] },
    SettingSpec { key: "workspace_storage_mb", group: "Limits", label: "Storage per workspace", description: "The most evidence one workspace may hold. Uploads and new notes that would go over are refused. 0 is unlimited.", kind: SettingKind::Integer, min: 0, max: 100_000_000, unit: "MiB", options: &[] },
    SettingSpec { key: "uploads_per_hour", group: "Limits", label: "Uploads per person", description: "Files and new file versions each person may upload per hour. 0 is unlimited.", kind: SettingKind::Integer, min: 0, max: 1_000_000, unit: "per hour", options: &[] },
    SettingSpec { key: "workspaces_per_person", group: "Limits", label: "Workspaces per person", description: "Workspaces one person may own at once. 0 is unlimited.", kind: SettingKind::Integer, min: 0, max: 100_000, unit: "workspaces", options: &[] },
    SettingSpec { key: "disk_floor_mb", group: "Limits", label: "Free disk floor", description: "Uploads are refused while less than this is free on the disk that holds the data folder. 0 turns the check off.", kind: SettingKind::Integer, min: 0, max: 100_000_000, unit: "MiB", options: &[] },
    SettingSpec { key: "backup_interval_hours", group: "Background", label: "Automatic backups", description: "How often the server backs up the environment by itself (see Maintenance). 0 turns automatic backups off.", kind: SettingKind::Integer, min: 0, max: 8_760, unit: "hours", options: &[] },
    SettingSpec { key: "backup_keep", group: "Background", label: "Backups kept", description: "How many backups are kept; older ones are deleted after a new one is made.", kind: SettingKind::Integer, min: 1, max: 1_000, unit: "backups", options: &[] },
    SettingSpec { key: "repo_poll_seconds", group: "Background", label: "Repository check interval", description: "How often linked repositories are checked for new commits and synced. 0 turns automatic syncing off; otherwise at least 30 seconds.", kind: SettingKind::Integer, min: 0, max: 86_400, unit: "seconds", options: &[] },
    SettingSpec { key: "repo_clone_max_mb", group: "Limits", label: "Repository clone size", description: "The most the server's copy of one remote repository may grow to. A clone or fetch that goes over is stopped. Files over 1 MiB are never copied. 0 is no cap.", kind: SettingKind::Integer, min: 0, max: 1_048_576, unit: "MiB", options: &[] },
    SettingSpec { key: "repo_clone_timeout_minutes", group: "Limits", label: "Repository clone time", description: "The longest one clone or fetch of a remote repository may take before it is stopped.", kind: SettingKind::Integer, min: 1, max: 1_440, unit: "minutes", options: &[] },
    SettingSpec { key: "maintenance_interval_minutes", group: "Background", label: "Maintenance interval", description: "How often background maintenance runs (cleanup, garbage collection, retries, database checkpoint). 0 turns it off.", kind: SettingKind::Integer, min: 0, max: 10_080, unit: "minutes", options: &[] },
    SettingSpec { key: "blob_gc", group: "Background", label: "Delete unused stored files", description: "Maintenance deletes stored files that no evidence references any more, and their cached previews.", kind: SettingKind::Boolean, min: 0, max: 1, unit: "", options: &[] },
    SettingSpec { key: "job_retention_days", group: "Background", label: "Job history", description: "Finished jobs are kept this long. 0 keeps them forever.", kind: SettingKind::Integer, min: 0, max: 3_650, unit: "days", options: &[] },
    SettingSpec { key: "index_retry_hours", group: "Background", label: "Failed indexing retry", description: "How often indexing that failed for good is tried again.", kind: SettingKind::Integer, min: 1, max: 720, unit: "hours", options: &[] },
    SettingSpec { key: "log_level", group: "Logging", label: "Default level", description: "Applies to the server itself and to every source not listed below. Debug and trace are verbose and can include request details: use them briefly. Changing any level here replaces a RUST_LOG filter set in the environment.", kind: SettingKind::Choice, min: 0, max: 0, unit: "", options: LEVEL_OPTIONS },
    SettingSpec { key: "log_security_level", group: "Logging", label: "Security events", description: "Sign-ins, failed sign-ins and lockouts, role changes, settings changes, provider keys.", kind: SettingKind::Choice, min: 0, max: 0, unit: "", options: LEVEL_OPTIONS },
    SettingSpec { key: "log_activity_level", group: "Logging", label: "Workspace activity", description: "Every action recorded in a workspace's activity feed, with its workspace, so the Logs page can filter by workspace.", kind: SettingKind::Choice, min: 0, max: 0, unit: "", options: LEVEL_OPTIONS },
    SettingSpec { key: "log_jobs_level", group: "Logging", label: "Background jobs", description: "Indexing, search vectors, repository syncs, previews and maintenance; finished and failed jobs.", kind: SettingKind::Choice, min: 0, max: 0, unit: "", options: LEVEL_OPTIONS },
    SettingSpec { key: "log_http_level", group: "Logging", label: "HTTP requests", description: "Requests the API serves. Debug lists every request with its status and duration.", kind: SettingKind::Choice, min: 0, max: 0, unit: "", options: LEVEL_OPTIONS },
    SettingSpec { key: "log_ai_level", group: "Logging", label: "AI providers", description: "Calls to the configured AI providers.", kind: SettingKind::Choice, min: 0, max: 0, unit: "", options: LEVEL_OPTIONS },
    SettingSpec { key: "log_database_level", group: "Logging", label: "Database", description: "Storage and SQL. Debug lists every query.", kind: SettingKind::Choice, min: 0, max: 0, unit: "", options: LEVEL_OPTIONS },
    SettingSpec { key: "log_performance_level", group: "Logging", label: "Performance", description: "How long searches, questions, metrics, the artifact query, the knowledge map and health checks take, with the workspace and how much they handled. Debug records each one.", kind: SettingKind::Choice, min: 0, max: 0, unit: "", options: LEVEL_OPTIONS },
    SettingSpec { key: "log_console_format", group: "Logging", label: "Console format", description: "How the server prints logs to its console (what a service manager or container collects). Log files are always JSON lines so they can be searched here.", kind: SettingKind::Choice, min: 0, max: 0, unit: "", options: FORMAT_OPTIONS },
    SettingSpec { key: "log_to_file", group: "Logging", label: "Write log files", description: "Keeps logs in one file per day (JSON lines) in the logs folder of the data folder. Past days can be browsed and downloaded under Logs.", kind: SettingKind::Boolean, min: 0, max: 1, unit: "", options: &[] },
    SettingSpec { key: "log_retention_days", group: "Logging", label: "Log file retention", description: "Daily log files older than this are deleted by maintenance. 0 keeps them forever.", kind: SettingKind::Integer, min: 0, max: 3_650, unit: "days", options: &[] },
    SettingSpec { key: "system_audit_retention_days", group: "Background", label: "System audit history", description: "System administration events are kept this long. 0 keeps them forever.", kind: SettingKind::Integer, min: 0, max: 3_650, unit: "days", options: &[] },
    SettingSpec { key: "cairn_max_steps", group: "AI", label: "CAIRN steps per request", description: "The most model calls one CAIRN request makes in Agent mode; each uses one of the person's AI requests for the hour. A request that needs more ends with a partial answer.", kind: SettingKind::Integer, min: 1, max: 30, unit: "calls", options: &[] },
    SettingSpec { key: "cairn_max_run_seconds", group: "AI", label: "CAIRN time per request", description: "The longest one CAIRN request takes in Agent mode before it answers with what it has.", kind: SettingKind::Integer, min: 10, max: 600, unit: "seconds", options: &[] },
    SettingSpec { key: "cairn_max_run_tokens", group: "AI", label: "CAIRN tokens per request", description: "The most tokens, read and written, one CAIRN request uses in Agent mode before it answers with what it has. 0 sets no limit.", kind: SettingKind::Integer, min: 0, max: 2_000_000, unit: "tokens", options: &[] },
    SettingSpec { key: "cairn_background_max_files", group: "AI", label: "CAIRN files per analysis", description: "The most files one analysis reads in a CAIRN request in Agent mode, in batches of eight; the analysis ends partial, listing the files not read.", kind: SettingKind::Integer, min: 8, max: 1_000, unit: "files", options: &[] },
    SettingSpec { key: "cairn_trace_days", group: "Background", label: "CAIRN run history", description: "What CAIRN did for each answer (its steps, not their text) is kept this long, personal to the person who asked. 0 keeps it forever.", kind: SettingKind::Integer, min: 0, max: 3_650, unit: "days", options: &[] },
];

fn spec(key: &str) -> Option<&'static SettingSpec> {
    SETTINGS.iter().find(|spec| spec.key == key)
}

fn read_setting(settings: &RuntimeSettings, key: &str) -> Value {
    let maintenance = &settings.maintenance;
    match key {
        "allow_registration" => json!(settings.allow_registration),
        "organization_creators" => json!(settings.organization_creators),
        "two_step_requirement" => json!(settings.two_step_requirement),
        "local_repository_linkers" => json!(settings.local_repository_linkers),
        "access_token_ttl_minutes" => json!(settings.access_token_ttl_minutes),
        "refresh_token_ttl_days" => json!(settings.refresh_token_ttl_days),
        "auth_requests_per_minute" => json!(settings.auth_quota.limit),
        "login_max_failures" => json!(settings.login_max_failures),
        "login_lockout_minutes" => json!(settings.login_lockout.as_secs() / 60),
        "ai_requests_per_hour" => json!(settings.ai_quota.limit),
        "heavy_requests_per_minute" => json!(settings.heavy_quota.limit),
        "background_ai_per_day" => json!(settings.background_ai_per_day),
        "workspace_storage_mb" => json!(settings.workspace_storage_mb),
        "uploads_per_hour" => json!(settings.upload_quota.limit),
        "workspaces_per_person" => json!(settings.workspaces_per_person),
        "disk_floor_mb" => json!(settings.disk_floor_mb),
        "backup_interval_hours" => json!(settings.backup_interval_hours),
        "backup_keep" => json!(settings.backup_keep),
        "repo_poll_seconds" => json!(settings.repo_poll_interval.map_or(0, |interval| interval.as_secs())),
        "repo_clone_max_mb" => json!(settings.repo_clone_max_mb),
        "repo_clone_timeout_minutes" => json!(settings.repo_clone_timeout_minutes),
        "maintenance_interval_minutes" => json!(maintenance.interval.as_secs() / 60),
        "blob_gc" => json!(maintenance.blob_gc),
        "job_retention_days" => json!(maintenance.job_retention_days),
        "index_retry_hours" => json!(maintenance.index_retry_interval.as_secs() / 3600),
        "system_audit_retention_days" => json!(settings.system_audit_retention_days),
        "cairn_trace_days" => json!(settings.cairn_trace_days),
        "cairn_max_steps" => json!(settings.cairn_max_steps),
        "cairn_max_run_seconds" => json!(settings.cairn_max_run_seconds),
        "cairn_max_run_tokens" => json!(settings.cairn_max_run_tokens),
        "cairn_background_max_files" => json!(settings.cairn_background_max_files),
        "log_level" => json!(settings.logging.level),
        "log_console_format" => json!(settings.logging.console_format.as_str()),
        "log_to_file" => json!(settings.logging.to_file),
        "log_retention_days" => json!(settings.logging.retention_days),
        _ => CATEGORIES
            .iter()
            .find(|category| category_setting(category.key) == key)
            .map(|category| {
                json!(settings
                    .logging
                    .categories
                    .get(category.key)
                    .map_or(category.default_level, String::as_str))
            })
            .unwrap_or(Value::Null),
    }
}

/// Validates `value` against the setting's spec and writes it into
/// `settings`.
fn apply_setting(settings: &mut RuntimeSettings, key: &str, value: &Value) -> Result<(), String> {
    let spec = spec(key).ok_or_else(|| format!("{key} is not a setting that can be changed here."))?;
    match spec.kind {
        SettingKind::Boolean => {
            let flag = value
                .as_bool()
                .ok_or_else(|| format!("{} must be true or false.", spec.label))?;
            match key {
                "allow_registration" => settings.allow_registration = flag,
                "blob_gc" => settings.maintenance.blob_gc = flag,
                "log_to_file" => settings.logging.to_file = flag,
                _ => unreachable!("every boolean setting is handled"),
            }
        }
        SettingKind::Choice => {
            let choice = value
                .as_str()
                .filter(|choice| spec.options.iter().any(|(option, _)| option == choice))
                .ok_or_else(|| {
                    format!(
                        "{} must be one of: {}.",
                        spec.label,
                        spec.options
                            .iter()
                            .map(|(option, _)| *option)
                            .collect::<Vec<_>>()
                            .join(", ")
                    )
                })?;
            if key == "two_step_requirement" {
                settings.two_step_requirement = choice.to_owned();
            } else if key == "organization_creators" {
                settings.organization_creators = choice.to_owned();
            } else if key == "local_repository_linkers" {
                settings.local_repository_linkers = choice.to_owned();
            } else if key == "log_console_format" {
                settings.logging.console_format = ConsoleFormat::parse(choice).expect("listed formats parse");
            } else if key == "log_level" {
                if choice == "off" {
                    return Err(format!(
                        "{} cannot be off; turn single sources off instead.",
                        spec.label
                    ));
                }
                settings.logging.level = choice.to_owned();
                // Levels set here replace a RUST_LOG filter from the environment.
                settings.logging.env_filter = None;
            } else {
                let category = CATEGORIES
                    .iter()
                    .find(|category| category_setting(category.key) == key)
                    .expect("every choice setting is handled");
                settings.logging.categories.insert(category.key, choice.to_owned());
                settings.logging.env_filter = None;
            }
        }
        SettingKind::Integer => {
            let number = value
                .as_i64()
                .filter(|number| (spec.min..=spec.max).contains(number))
                .ok_or_else(|| {
                    format!(
                        "{} must be a whole number from {} to {}.",
                        spec.label, spec.min, spec.max
                    )
                })?;
            let count = number as u32;
            let seconds = number as u64;
            match key {
                "access_token_ttl_minutes" => settings.access_token_ttl_minutes = number,
                "refresh_token_ttl_days" => settings.refresh_token_ttl_days = number,
                "auth_requests_per_minute" => settings.auth_quota = Quota::per_minute(count),
                "login_max_failures" => settings.login_max_failures = count,
                "login_lockout_minutes" => settings.login_lockout = Duration::from_secs(seconds * 60),
                "ai_requests_per_hour" => settings.ai_quota = Quota::per_hour(count),
                "heavy_requests_per_minute" => settings.heavy_quota = Quota::per_minute(count),
                "background_ai_per_day" => settings.background_ai_per_day = count,
                "workspace_storage_mb" => settings.workspace_storage_mb = seconds,
                "uploads_per_hour" => settings.upload_quota = Quota::per_hour(count),
                "workspaces_per_person" => settings.workspaces_per_person = count,
                "disk_floor_mb" => settings.disk_floor_mb = seconds,
                "backup_interval_hours" => settings.backup_interval_hours = seconds,
                "backup_keep" => settings.backup_keep = count,
                "repo_clone_max_mb" => settings.repo_clone_max_mb = seconds,
                "repo_clone_timeout_minutes" => settings.repo_clone_timeout_minutes = seconds,
                "repo_poll_seconds" => {
                    if number > 0 && number < 30 {
                        return Err(format!("{} must be 0 (off) or at least 30 seconds.", spec.label));
                    }
                    settings.repo_poll_interval = (number > 0).then(|| Duration::from_secs(seconds));
                }
                "maintenance_interval_minutes" => settings.maintenance.interval = Duration::from_secs(seconds * 60),
                "job_retention_days" => settings.maintenance.job_retention_days = number,
                "index_retry_hours" => settings.maintenance.index_retry_interval = Duration::from_secs(seconds * 3600),
                "system_audit_retention_days" => settings.system_audit_retention_days = number,
                "cairn_trace_days" => settings.cairn_trace_days = number,
                "cairn_max_steps" => settings.cairn_max_steps = number,
                "cairn_max_run_seconds" => settings.cairn_max_run_seconds = number,
                "cairn_max_run_tokens" => settings.cairn_max_run_tokens = number,
                "cairn_background_max_files" => settings.cairn_background_max_files = number,
                "log_retention_days" => settings.logging.retention_days = number,
                _ => unreachable!("every integer setting is handled"),
            }
        }
    }
    Ok(())
}

#[derive(Debug, Serialize)]
struct SettingView {
    key: &'static str,
    group: &'static str,
    label: &'static str,
    description: &'static str,
    kind: SettingKind,
    min: i64,
    max: i64,
    unit: &'static str,
    options: Vec<SettingOption>,
    value: Value,
    default_value: Value,
    /// Changed by a system administrator, overriding the server default.
    overridden: bool,
    updated_at: Option<String>,
    updated_by: Option<String>,
}

#[derive(Debug, Serialize)]
struct SettingOption {
    value: &'static str,
    label: &'static str,
}

#[derive(Debug, Serialize)]
pub(crate) struct SettingsResponse {
    settings: Vec<SettingView>,
    /// Settings only the server's environment can change, shown for reference.
    environment: Vec<EnvironmentFact>,
}

#[derive(Debug, Serialize)]
struct EnvironmentFact {
    label: &'static str,
    value: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct UpdateSettingsRequest {
    values: BTreeMap<String, Value>,
}

// ---------------------------------------------------------------------------
// What the server knows about itself

/// Facts about this server process, fixed at startup.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct InstanceInfo {
    pub service_name: String,
    pub version: &'static str,
    pub host_name: String,
    pub operating_system: &'static str,
    pub architecture: &'static str,
    pub process_id: u32,
    pub bind_address: String,
    pub data_dir: String,
    pub started_at: String,
    #[serde(skip)]
    pub started: Instant,
    #[serde(skip)]
    pub environment: Vec<(&'static str, String)>,
}

impl InstanceInfo {
    pub(crate) fn new(config: &crate::ServerConfig, converter: &crate::conversion::Converter) -> Self {
        let configured = config.data_dir.clone().unwrap_or_default();
        let data_dir = std::fs::canonicalize(&configured)
            .unwrap_or(configured)
            .to_string_lossy()
            .trim_start_matches(r"\\?\")
            .to_owned();
        let list = |items: &[String]| {
            if items.is_empty() {
                "any".to_owned()
            } else {
                items.join(", ")
            }
        };
        let environment = vec![
            ("Listening address", config.bind_address.to_string()),
            ("Data folder", data_dir.clone()),
            (
                "Allowed browser origins",
                config
                    .allowed_origins
                    .iter()
                    .filter_map(|origin| origin.to_str().ok())
                    .collect::<Vec<_>>()
                    .join(", "),
            ),
            ("Behind a trusted proxy", yes_no(config.trust_proxy)),
            (
                "Largest upload",
                format!("{} MiB", config.max_upload_bytes / (1024 * 1024)),
            ),
            (
                "Request timeout",
                if config.request_timeout.is_zero() {
                    "none".to_owned()
                } else {
                    format!("{} s (live streams excepted)", config.request_timeout.as_secs())
                },
            ),
            ("Live streams per person", config.max_event_streams_per_user.to_string()),
            ("Indexing at once", config.index_concurrency.to_string()),
            ("Embedding workspaces at once", config.embedding_concurrency.to_string()),
            ("Database read connections", config.db_read_connections.to_string()),
            (
                "Requests served at once",
                if config.max_in_flight == 0 {
                    "no limit".to_owned()
                } else {
                    config.max_in_flight.to_string()
                },
            ),
            (
                "Requests served at once for one account",
                if config.max_in_flight_per_account == 0 {
                    "no limit".to_owned()
                } else {
                    config.max_in_flight_per_account.to_string()
                },
            ),
            (
                "Page cache of each read connection",
                if config.db_read_cache_mb == 0 {
                    "SQLite's own (about 2 MiB)".to_owned()
                } else {
                    format!("{} MiB", config.db_read_cache_mb)
                },
            ),
            (
                "Memory-mapped reads of each read connection",
                if config.db_read_mmap_mb == 0 {
                    "off".to_owned()
                } else {
                    format!("{} MiB", config.db_read_mmap_mb)
                },
            ),
            (
                "Memory for vector indexes",
                if config.vector_index_mb == 0 {
                    "off (meaning search scans the database)".to_owned()
                } else {
                    format!("{} MiB", config.vector_index_mb)
                },
            ),
            (
                "Time to read one document",
                if config.document_time_limit.is_zero() {
                    "no limit".to_owned()
                } else {
                    format!("{} s", config.document_time_limit.as_secs())
                },
            ),
            (
                "Document readings",
                if repomemo_api::reads_in_a_process() {
                    if config.document_memory_mb == 0 {
                        "in a process of their own, no memory limit".to_owned()
                    } else {
                        format!(
                            "in a process of their own, up to {} MiB each",
                            config.document_memory_mb
                        )
                    }
                } else {
                    "on a thread of the server (no memory limit, cannot be killed)".to_owned()
                },
            ),
            (
                "Secret key for stored credentials",
                if config.secret_key.is_some() {
                    "from REPOMEMO_SECRET_KEY".to_owned()
                } else {
                    "key file in the data folder".to_owned()
                },
            ),
            (
                "AI provider hosts",
                config
                    .ai_allowed_hosts
                    .as_deref()
                    .map_or_else(|| "any (* set; metadata addresses refused)".to_owned(), list),
            ),
            (
                "Repository folders",
                list(
                    &config
                        .repo_roots
                        .iter()
                        .map(|root| root.to_string_lossy().into_owned())
                        .collect::<Vec<_>>(),
                ),
            ),
            (
                "Remote repository hosts",
                if config.git_allowed_hosts.is_empty() {
                    "none (remote links are off)".to_owned()
                } else {
                    config.git_allowed_hosts.join(", ")
                },
            ),
            (
                "System administrators from the environment",
                config.system_admin_emails.len().to_string(),
            ),
            ("LibreOffice previews", office_previews_text(converter)),
            (
                "Log filter from RUST_LOG",
                config
                    .logging
                    .env_filter
                    .clone()
                    .unwrap_or_else(|| "not set".to_owned()),
            ),
        ];
        Self {
            service_name: config.service_name.clone(),
            version: env!("CARGO_PKG_VERSION"),
            host_name: std::env::var("COMPUTERNAME")
                .or_else(|_| std::env::var("HOSTNAME"))
                .unwrap_or_else(|_| "unknown".to_owned()),
            operating_system: std::env::consts::OS,
            architecture: std::env::consts::ARCH,
            process_id: std::process::id(),
            bind_address: config.bind_address.to_string(),
            data_dir,
            started_at: Utc::now().to_rfc3339(),
            started: Instant::now(),
            environment,
        }
    }
}

fn yes_no(value: bool) -> String {
    if value { "yes" } else { "no" }.to_owned()
}

/// A browser or tool seen calling the API.
#[derive(Debug, Clone, Serialize)]
struct ClientSighting {
    origin: Option<String>,
    /// The `X-RepoMemo-Client` header the web client sends, such as `web`.
    client: Option<String>,
    agent: String,
    last_address: String,
    first_seen_at: String,
    last_seen_at: String,
    requests: u64,
    #[serde(skip)]
    last_seen: Instant,
}

const MAX_CLIENTS: usize = 500;
const TRAFFIC_MINUTES: usize = 60;

/// Request counters and the clients seen, kept in memory since startup.
#[derive(Default)]
pub(crate) struct Telemetry {
    clients: Mutex<HashMap<String, ClientSighting>>,
    requests: AtomicU64,
    client_errors: AtomicU64,
    server_errors: AtomicU64,
    unauthorized: AtomicU64,
    forbidden: AtomicU64,
    rate_limited: AtomicU64,
    /// Requests per minute for the last hour: (minute since the epoch, count).
    per_minute: Mutex<VecDeque<(u64, u64)>>,
    pub(crate) open_event_streams: AtomicUsize,
    /// Open event streams per account (review N7, M11).
    streams_by_user: Mutex<HashMap<String, usize>>,
}

impl Telemetry {
    /// Counts a stream for `user_id` unless they already hold `limit`.
    pub(crate) fn claim_event_stream(&self, user_id: &str, limit: usize) -> bool {
        let Ok(mut streams) = self.streams_by_user.lock() else {
            return true;
        };
        let count = streams.entry(user_id.to_owned()).or_insert(0);
        if *count >= limit {
            return false;
        }
        *count += 1;
        self.open_event_streams.fetch_add(1, Ordering::Relaxed);
        true
    }

    pub(crate) fn release_event_stream(&self, user_id: &str) {
        if let Ok(mut streams) = self.streams_by_user.lock() {
            if let Some(count) = streams.get_mut(user_id) {
                *count = count.saturating_sub(1);
                if *count == 0 {
                    streams.remove(user_id);
                }
            }
        }
        self.open_event_streams.fetch_sub(1, Ordering::Relaxed);
    }

    fn record(&self, status: StatusCode, sighting: Option<(String, Option<String>, Option<String>, String)>) {
        self.requests.fetch_add(1, Ordering::Relaxed);
        match status.as_u16() {
            401 => self.unauthorized.fetch_add(1, Ordering::Relaxed),
            403 => self.forbidden.fetch_add(1, Ordering::Relaxed),
            429 => self.rate_limited.fetch_add(1, Ordering::Relaxed),
            _ => 0,
        };
        if status.is_client_error() {
            self.client_errors.fetch_add(1, Ordering::Relaxed);
        } else if status.is_server_error() {
            self.server_errors.fetch_add(1, Ordering::Relaxed);
        }
        let minute = jsonwebtoken::get_current_timestamp() / 60;
        if let Ok(mut per_minute) = self.per_minute.lock() {
            match per_minute.back_mut() {
                Some((last, count)) if *last == minute => *count += 1,
                _ => per_minute.push_back((minute, 1)),
            }
            while per_minute
                .front()
                .is_some_and(|(first, _)| *first + TRAFFIC_MINUTES as u64 <= minute)
            {
                per_minute.pop_front();
            }
        }
        let Some((address, origin, client, agent)) = sighting else {
            return;
        };
        let key = format!(
            "{}|{}|{agent}",
            origin.as_deref().unwrap_or("-"),
            client.as_deref().unwrap_or("-")
        );
        let now = Utc::now().to_rfc3339();
        if let Ok(mut clients) = self.clients.lock() {
            if !clients.contains_key(&key) && clients.len() >= MAX_CLIENTS {
                return;
            }
            let entry = clients.entry(key).or_insert_with(|| ClientSighting {
                origin,
                client,
                agent,
                last_address: address.clone(),
                first_seen_at: now.clone(),
                last_seen_at: now.clone(),
                requests: 0,
                last_seen: Instant::now(),
            });
            entry.requests += 1;
            entry.last_address = address;
            entry.last_seen_at = now;
            entry.last_seen = Instant::now();
        }
    }

    /// Forgets clients not seen for a day.
    pub(crate) fn prune(&self) -> usize {
        let Ok(mut clients) = self.clients.lock() else { return 0 };
        let before = clients.len();
        clients.retain(|_, sighting| sighting.last_seen.elapsed() < Duration::from_secs(24 * 3600));
        before - clients.len()
    }

    fn clients(&self) -> Vec<ClientSighting> {
        let mut clients = self
            .clients
            .lock()
            .map(|clients| clients.values().cloned().collect::<Vec<_>>())
            .unwrap_or_default();
        clients.sort_by_key(|client| std::cmp::Reverse(client.last_seen));
        clients
    }

    fn traffic(&self) -> TrafficView {
        let minute = jsonwebtoken::get_current_timestamp() / 60;
        let recent = self
            .per_minute
            .lock()
            .map(|per_minute| per_minute.iter().copied().collect::<Vec<_>>())
            .unwrap_or_default();
        let last_hour = (0..TRAFFIC_MINUTES as u64)
            .rev()
            .map(|ago| {
                let at = minute.saturating_sub(ago);
                recent
                    .iter()
                    .find(|(bucket, _)| *bucket == at)
                    .map_or(0, |(_, count)| *count)
            })
            .collect::<Vec<_>>();
        TrafficView {
            requests: self.requests.load(Ordering::Relaxed),
            client_errors: self.client_errors.load(Ordering::Relaxed),
            server_errors: self.server_errors.load(Ordering::Relaxed),
            unauthorized: self.unauthorized.load(Ordering::Relaxed),
            forbidden: self.forbidden.load(Ordering::Relaxed),
            rate_limited: self.rate_limited.load(Ordering::Relaxed),
            requests_last_hour: last_hour.iter().sum(),
            requests_per_minute_last_hour: last_hour,
        }
    }
}

#[derive(Debug, Serialize)]
struct TrafficView {
    requests: u64,
    client_errors: u64,
    server_errors: u64,
    unauthorized: u64,
    forbidden: u64,
    rate_limited: u64,
    requests_last_hour: u64,
    /// Oldest first; the last entry is the current minute.
    requests_per_minute_last_hour: Vec<u64>,
}

/// Counts every request and notes which clients call the API. Health checks
/// from load balancers are counted but not listed as clients.
pub(crate) async fn track_requests(State(state): State<AppState>, request: Request, next: Next) -> Response {
    let sighting = sighting(&state, &request);
    let response = next.run(request).await;
    state.telemetry.record(response.status(), sighting);
    response
}

/// Who sent a request: address, origin, client header and user agent.
fn sighting(state: &AppState, request: &Request) -> Option<(String, Option<String>, Option<String>, String)> {
    if request.uri().path().starts_with("/health") {
        return None;
    }
    let header = |name: &str| {
        request
            .headers()
            .get(name)
            .and_then(|value| value.to_str().ok())
            .map(|value| value.chars().take(200).collect::<String>())
    };
    let peer = request
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|info| info.0.ip());
    Some((
        client_ip(request.headers(), peer, &state.settings().proxy),
        header("origin"),
        header("x-repomemo-client"),
        describe_agent(header("user-agent").as_deref().unwrap_or("")),
    ))
}

/// A short "Browser on OS" description of a user agent.
fn describe_agent(agent: &str) -> String {
    let browser = [
        ("Edg/", "Edge"),
        ("OPR/", "Opera"),
        ("Firefox/", "Firefox"),
        ("Chrome/", "Chrome"),
        ("Safari/", "Safari"),
        ("PostmanRuntime", "Postman"),
        ("curl/", "curl"),
        ("Microsoft Office", "Microsoft Office"),
    ]
    .iter()
    .find(|(marker, _)| agent.contains(marker))
    .map(|(_, name)| (*name).to_owned())
    .or_else(|| {
        agent
            .split(['/', ' '])
            .next()
            .filter(|name| !name.is_empty())
            .map(str::to_owned)
    })
    .unwrap_or_else(|| "Unknown client".to_owned());
    let system = [
        ("Windows", "Windows"),
        ("Android", "Android"),
        ("iPhone", "iOS"),
        ("iPad", "iPadOS"),
        ("Mac OS X", "macOS"),
        ("Linux", "Linux"),
    ]
    .iter()
    .find(|(marker, _)| agent.contains(marker))
    .map(|(_, name)| *name);
    match system {
        Some(system) => format!("{browser} on {system}"),
        None => browser,
    }
}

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

/// The system pages and API: open to system administrators and app administrators.
pub(crate) fn require_system_admin(subject: &AuthenticatedSubject) -> Result<(), ApiError> {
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

#[derive(Debug, Serialize)]
pub(crate) struct OverviewResponse {
    instance: InstanceView,
    statistics: SystemStatistics,
    storage: StorageView,
    background: BackgroundView,
    protection: ProtectionView,
    traffic: TrafficView,
    clients: Vec<ClientSighting>,
    logs: LogsView,
    /// The operator's folder of templates, and what became of its files (V0.2.189).
    template_files: crate::templates::TemplateFiles,
}

#[derive(Debug, Serialize)]
struct InstanceView {
    #[serde(flatten)]
    info: InstanceInfo,
    uptime_seconds: u64,
    system_admin_count: i64,
}

#[derive(Debug, Serialize)]
struct StorageView {
    database_bytes: u64,
    write_ahead_log_bytes: u64,
    blob_bytes: i64,
    preview_bytes: u64,
    preview_count: u64,
    /// Free space on the disk of the data folder, when the platform tells.
    disk_free_bytes: Option<u64>,
    /// Uploads are refused below this (a run-time setting); 0 is off.
    disk_floor_bytes: u64,
    /// Storage one workspace may hold; 0 is unlimited.
    workspace_storage_bytes: u64,
    /// What the server's copies of remote repositories take (V0.2.22).
    remote_clone_bytes: u64,
    /// The copies, largest first.
    remote_clones: Vec<CloneView>,
    /// The most one copy may grow to (a run-time setting); 0 is no cap.
    remote_clone_limit_bytes: u64,
}

#[derive(Debug, Serialize)]
struct CloneView {
    source_id: String,
    workspace_id: String,
    name: String,
    bytes: u64,
}

/// What System › Overview says about the Office previews: working, off, refused or absent.
fn office_previews_text(converter: &crate::conversion::Converter) -> String {
    use crate::conversion::ConverterStatus;
    match converter.status() {
        ConverterStatus::Ready => "available".to_owned(),
        ConverterStatus::Checking => "turned on, release being checked".to_owned(),
        ConverterStatus::Refused(problem) => format!("refused: {problem}"),
        ConverterStatus::Off => "installed, off (REPOMEMO_OFFICE_PREVIEWS)".to_owned(),
        ConverterStatus::NotInstalled if converter.requested() => "turned on, but LibreOffice was not found".to_owned(),
        ConverterStatus::NotInstalled => "not installed".to_owned(),
    }
}

#[derive(Debug, Serialize)]
struct OfficePreviewsView {
    /// Files are being converted: previews are on, LibreOffice is installed and its release accepted.
    available: bool,
    /// LibreOffice was found on this machine.
    installed: bool,
    /// `REPOMEMO_OFFICE_PREVIEWS` is on.
    requested: bool,
    /// Why previews are not available although they were asked for (a release that is too old, or not readable).
    refused: Option<String>,
    /// What `soffice --version` reported, once it has answered.
    version: Option<String>,
    /// LibreOffice is started inside `REPOMEMO_SOFFICE_WRAPPER`.
    sandboxed: bool,
}

#[derive(Debug, Serialize)]
struct BackgroundView {
    indexing_queued: usize,
    indexing_oldest_queue_seconds: Option<u64>,
    indexing_retries_waiting: usize,
    indexing_retries_scheduled: u64,
    embedding_workspaces_waiting: usize,
    embedding_oldest_queue_seconds: Option<u64>,
    repository_syncs_running: usize,
    preview_conversions_running: usize,
    /// Office previews through LibreOffice (review M10).
    office_previews: OfficePreviewsView,
    event_channels: usize,
    event_subscribers: usize,
    open_event_streams: usize,
    maintenance: MaintenanceStatus,
}

#[derive(Debug, Serialize)]
struct ProtectionView {
    tracked_rate_limit_keys: usize,
    locked_sign_in_keys: usize,
}

#[derive(Debug, Serialize)]
struct LogsView {
    capturing: bool,
    buffered: usize,
}

pub(crate) async fn overview(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
) -> Result<Json<OverviewResponse>, ApiError> {
    require_system_admin(&subject)?;
    let statistics = state.storage.system_statistics().await.map_err(map_storage_error)?;
    let data_dir = PathBuf::from(&state.instance.data_dir);
    let db_dir = state.storage.db_dir().to_path_buf();
    let file_size = |name: &str| std::fs::metadata(db_dir.join(name)).map_or(0, |metadata| metadata.len());
    let (preview_count, preview_bytes) = std::fs::read_dir(state.converter.cache_dir())
        .map(|entries| {
            entries
                .flatten()
                .filter_map(|entry| entry.metadata().ok().filter(|metadata| metadata.is_file()))
                .fold((0, 0), |(count, bytes), metadata| (count + 1, bytes + metadata.len()))
        })
        .unwrap_or((0, 0));
    let remote_clones = state.core.remote_clone_sizes(None).await.map_err(map_storage_error)?;
    let (event_channels, event_subscribers) = state.event_bus.stats();
    let (tracked_rate_limit_keys, locked_sign_in_keys) = state.guards.stats();
    let (indexing_oldest_queue_seconds, indexing_retries_waiting, indexing_retries_scheduled) =
        state.index_queue.queue_metrics();
    Ok(Json(OverviewResponse {
        instance: InstanceView {
            info: (*state.instance).clone(),
            uptime_seconds: state.instance.started.elapsed().as_secs(),
            system_admin_count: statistics.system_admin_count,
        },
        storage: StorageView {
            database_bytes: file_size("repomemo.sqlite"),
            write_ahead_log_bytes: file_size("repomemo.sqlite-wal"),
            blob_bytes: statistics.blob_bytes,
            preview_bytes,
            preview_count,
            disk_free_bytes: crate::quotas::free_disk_bytes(&data_dir),
            disk_floor_bytes: state.settings().disk_floor_mb * 1024 * 1024,
            workspace_storage_bytes: state.settings().workspace_storage_mb * 1024 * 1024,
            remote_clone_bytes: remote_clones.iter().map(|clone| clone.bytes).sum(),
            remote_clone_limit_bytes: state.settings().repo_clone_max_mb * 1024 * 1024,
            remote_clones: remote_clones
                .into_iter()
                .map(|clone| CloneView {
                    source_id: clone.source_id,
                    workspace_id: clone.workspace_id,
                    name: clone.name,
                    bytes: clone.bytes,
                })
                .collect(),
        },
        statistics,
        background: BackgroundView {
            indexing_queued: state.index_queue.queued_count(),
            indexing_oldest_queue_seconds,
            indexing_retries_waiting,
            indexing_retries_scheduled,
            embedding_workspaces_waiting: state.embedding_queue.waiting_count(),
            embedding_oldest_queue_seconds: state.embedding_queue.oldest_waiting_seconds(),
            repository_syncs_running: state.repo_sync.running_count(),
            preview_conversions_running: state.converter.running_count(),
            office_previews: OfficePreviewsView {
                available: state.converter.enabled(),
                installed: state.converter.installed(),
                requested: state.converter.requested(),
                refused: match state.converter.status() {
                    crate::conversion::ConverterStatus::Refused(problem) => Some(problem),
                    _ => None,
                },
                version: state.converter.version(),
                sandboxed: state.converter.sandboxed(),
            },
            event_channels,
            event_subscribers,
            open_event_streams: state.telemetry.open_event_streams.load(Ordering::Relaxed),
            maintenance: maintenance_status(&state),
        },
        protection: ProtectionView {
            tracked_rate_limit_keys,
            locked_sign_in_keys,
        },
        traffic: state.telemetry.traffic(),
        clients: state.telemetry.clients(),
        logs: LogsView {
            capturing: logs::buffer().is_some(),
            buffered: logs::buffer().map_or(0, |buffer| buffer.len()),
        },
        template_files: (*state.template_files).clone(),
    }))
}

fn maintenance_status(state: &AppState) -> MaintenanceStatus {
    state
        .maintenance_status
        .lock()
        .map(|status| status.clone())
        .unwrap_or_default()
}

#[derive(Debug, Deserialize)]
pub(crate) struct UsageQuery {
    days: Option<i64>,
}

#[derive(Debug, Serialize)]
pub(crate) struct UsageResponse {
    days: i64,
    activity_by_day: Vec<CountByLabel>,
    activity_by_action: Vec<CountByLabel>,
    top_users: Vec<CountByLabel>,
    workspaces: Vec<WorkspaceUsage>,
}

pub(crate) async fn usage(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Query(query): Query<UsageQuery>,
) -> Result<Json<UsageResponse>, ApiError> {
    require_system_admin(&subject)?;
    let days = query.days.unwrap_or(30).clamp(1, 365);
    let since = (Utc::now() - chrono::Duration::days(days - 1)).date_naive();
    let since_text = format!("{since}T00:00:00Z");
    let counts = state
        .storage
        .system_activity_by_day(&since_text)
        .await
        .map_err(map_storage_error)?
        .into_iter()
        .map(|entry| (entry.label, entry.count))
        .collect::<HashMap<_, _>>();
    let activity_by_day = (0..days)
        .map(|offset| {
            let day = (since + chrono::Duration::days(offset)).to_string();
            CountByLabel {
                count: counts.get(&day).copied().unwrap_or(0),
                label: day,
            }
        })
        .collect();
    Ok(Json(UsageResponse {
        days,
        activity_by_day,
        activity_by_action: state
            .storage
            .system_activity_by_action(&since_text)
            .await
            .map_err(map_storage_error)?,
        top_users: state
            .storage
            .system_top_users(&since_text, 10)
            .await
            .map_err(map_storage_error)?,
        workspaces: state
            .storage
            .system_workspace_usage(&since_text)
            .await
            .map_err(map_storage_error)?,
    }))
}

pub(crate) async fn list_users(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
) -> Result<Json<Vec<SystemUser>>, ApiError> {
    require_system_admin(&subject)?;
    state
        .storage
        .list_system_users()
        .await
        .map(Json)
        .map_err(map_storage_error)
}

#[derive(Debug, Deserialize)]
pub(crate) struct SystemAdminRequest {
    enabled: bool,
}

pub(crate) async fn set_system_admin(
    SessionSubject(subject): SessionSubject,
    State(state): State<AppState>,
    Path(user_id): Path<String>,
    Json(request): Json<SystemAdminRequest>,
) -> Result<StatusCode, ApiError> {
    require_full_system_admin(&subject)?;
    let user = state
        .storage
        .find_user(&user_id)
        .await
        .map_err(ApiError::internal)?
        .ok_or_else(|| ApiError::not_found("User was not found."))?;
    state
        .storage
        .set_system_admin(&user_id, request.enabled)
        .await
        .map_err(map_storage_error)?;
    let who = user.email.unwrap_or(user.display_name);
    if request.enabled {
        audit(
            &state,
            &subject,
            "system_admin_granted",
            format!("Made {who} a system administrator."),
        )
        .await;
    } else {
        audit(
            &state,
            &subject,
            "system_admin_revoked",
            format!("Removed {who} from the system administrators."),
        )
        .await;
    }
    Ok(StatusCode::NO_CONTENT)
}

pub(crate) async fn set_app_admin(
    SessionSubject(subject): SessionSubject,
    State(state): State<AppState>,
    Path(user_id): Path<String>,
    Json(request): Json<SystemAdminRequest>,
) -> Result<StatusCode, ApiError> {
    require_full_system_admin(&subject)?;
    let user = state
        .storage
        .find_user(&user_id)
        .await
        .map_err(ApiError::internal)?
        .ok_or_else(|| ApiError::not_found("User was not found."))?;
    state
        .storage
        .set_app_admin(&user_id, request.enabled)
        .await
        .map_err(map_storage_error)?;
    let who = user.email.unwrap_or(user.display_name);
    if request.enabled {
        audit(
            &state,
            &subject,
            "app_admin_granted",
            format!("Made {who} an app administrator."),
        )
        .await;
    } else {
        audit(
            &state,
            &subject,
            "app_admin_revoked",
            format!("Removed {who} from the app administrators."),
        )
        .await;
    }
    Ok(StatusCode::NO_CONTENT)
}

/// Makes a person a CAIRN administrator, or removes the role. System administrators are CAIRN administrators by right and
/// keep that whatever this flag says.
pub(crate) async fn set_cairn_admin(
    SessionSubject(subject): SessionSubject,
    State(state): State<AppState>,
    Path(user_id): Path<String>,
    Json(request): Json<SystemAdminRequest>,
) -> Result<StatusCode, ApiError> {
    require_full_system_admin(&subject)?;
    let user = state
        .storage
        .find_user(&user_id)
        .await
        .map_err(ApiError::internal)?
        .ok_or_else(|| ApiError::not_found("User was not found."))?;
    state
        .storage
        .set_cairn_admin(&user_id, request.enabled)
        .await
        .map_err(map_storage_error)?;
    let who = user.email.unwrap_or(user.display_name);
    if request.enabled {
        audit(
            &state,
            &subject,
            "cairn_admin_granted",
            format!("Made {who} a CAIRN administrator."),
        )
        .await;
    } else {
        audit(
            &state,
            &subject,
            "cairn_admin_revoked",
            format!("Removed {who} from the CAIRN administrators."),
        )
        .await;
    }
    Ok(StatusCode::NO_CONTENT)
}

/// Signs a user out of every device.
pub(crate) async fn end_user_sessions(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(user_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    require_full_system_admin(&subject)?;
    require_system_change(&subject)?;
    let user = state
        .storage
        .find_user(&user_id)
        .await
        .map_err(ApiError::internal)?
        .ok_or_else(|| ApiError::not_found("User was not found."))?;
    state
        .storage
        .end_user_sessions(&user_id)
        .await
        .map_err(map_storage_error)?;
    // The administrator's way to cut an account off: its scripts too.
    let tokens = state
        .storage
        .revoke_user_personal_tokens(&user_id)
        .await
        .map_err(map_storage_error)?;
    let who = user.email.unwrap_or(user.display_name);
    let detail = if tokens > 0 {
        format!("Signed {who} out of every device and revoked {tokens} personal access token(s).")
    } else {
        format!("Signed {who} out of every device.")
    };
    audit(&state, &subject, "user_sessions_ended", detail).await;
    Ok(StatusCode::NO_CONTENT)
}

/// Lifts a sign-in lockout of a user's account, from every address.
pub(crate) async fn unlock_user(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(user_id): Path<String>,
) -> Result<Json<Value>, ApiError> {
    require_full_system_admin(&subject)?;
    require_system_change(&subject)?;
    let user = state
        .storage
        .find_user(&user_id)
        .await
        .map_err(ApiError::internal)?
        .ok_or_else(|| ApiError::not_found("User was not found."))?;
    let email = user.email.clone().unwrap_or_default().to_lowercase();
    let cleared = state.guards.logins.clear_account(&email);
    audit(
        &state,
        &subject,
        "user_unlocked",
        format!("Lifted sign-in lockouts of {email}."),
    )
    .await;
    Ok(Json(json!({ "cleared": cleared })))
}

/// Lists the organizations and workspaces that must change hands before an
/// account can be deactivated, as a sentence.
fn owned_places_text(places: &[repomemo_storage::OwnedPlace]) -> String {
    let shown: Vec<String> = places
        .iter()
        .take(5)
        .map(|place| format!("{} “{}”", place.kind, place.name))
        .collect();
    let more = places.len().saturating_sub(shown.len());
    if more > 0 {
        format!("{} and {more} more", shown.join(", "))
    } else {
        shown.join(", ")
    }
}

/// Deactivates an account: it cannot sign in or use a token, its sessions,
/// tokens and the invitations it sent end, and what it wrote stays. Owners
/// transfer what they own first, and the last system administrator and the
/// caller's own account are refused.
pub(crate) async fn deactivate_user(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(user_id): Path<String>,
) -> Result<Json<Value>, ApiError> {
    require_full_system_admin(&subject)?;
    require_system_change(&subject)?;
    let user = state
        .storage
        .find_user(&user_id)
        .await
        .map_err(ApiError::internal)?
        .ok_or_else(|| ApiError::not_found("User was not found."))?;
    if user.id == subject.user_id {
        return Err(ApiError::conflict(
            "You cannot deactivate your own account. Ask another system administrator.",
        ));
    }
    let owned = state.storage.owned_places(&user_id).await.map_err(map_storage_error)?;
    if !owned.is_empty() {
        return Err(ApiError::conflict(format!(
            "This account owns {}. Transfer the ownership first, then deactivate it.",
            owned_places_text(&owned)
        )));
    }
    let who = user.email.unwrap_or(user.display_name);
    let Some(ended) = state
        .storage
        .deactivate_user(&user_id)
        .await
        .map_err(map_storage_error)?
    else {
        return Err(ApiError::conflict(format!("{who} is already deactivated.")));
    };
    audit(
        &state,
        &subject,
        "user_deactivated",
        format!(
            "Deactivated {who}: ended their sessions, revoked {} personal access token(s) and withdrew {} invitation(s) they sent.",
            ended.personal_tokens, ended.invitations
        ),
    )
    .await;
    Ok(Json(json!({
        "personal_tokens_revoked": ended.personal_tokens,
        "invitations_withdrawn": ended.invitations,
    })))
}

/// What offboarding an account involves, before anything is done: what it owns, its open tasks and reviews, and what
/// deactivating ends.
pub(crate) async fn offboarding_preview(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(user_id): Path<String>,
) -> Result<Json<Value>, ApiError> {
    require_full_system_admin(&subject)?;
    state
        .storage
        .find_user(&user_id)
        .await
        .map_err(ApiError::internal)?
        .ok_or_else(|| ApiError::not_found("User was not found."))?;
    let mut preview = state
        .storage
        .offboarding_preview(&user_id)
        .await
        .map_err(map_storage_error)?;
    preview["last_system_administrator"] = json!(
        state
            .storage
            .user_access(&user_id)
            .await
            .map_err(ApiError::internal)?
            .is_some_and(|a| a.is_system_admin)
            && state
                .storage
                .other_active_system_admins(&user_id)
                .await
                .map_err(ApiError::internal)?
                == 0
    );
    Ok(Json(preview))
}

#[derive(Debug, Deserialize)]
pub(crate) struct OffboardRequest {
    /// Who receives what the account owns and its open tasks and reviews. Required when there is any.
    #[serde(default)]
    transfer_to: Option<String>,
}

/// Offboards an account in one guarded step: everything it owns and every open task and review goes to the person
/// chosen, then the account is deactivated and the result is checked. Everything that can refuse is checked before
/// anything changes: the last system administrator, the caller's own account, and a recipient who cannot take over.
pub(crate) async fn offboard_user(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(user_id): Path<String>,
    Json(request): Json<OffboardRequest>,
) -> Result<Json<Value>, ApiError> {
    require_full_system_admin(&subject)?;
    require_system_change(&subject)?;
    let user = state
        .storage
        .find_user(&user_id)
        .await
        .map_err(ApiError::internal)?
        .ok_or_else(|| ApiError::not_found("User was not found."))?;
    if user.id == subject.user_id {
        return Err(ApiError::conflict(
            "You cannot offboard your own account. Ask another system administrator.",
        ));
    }
    if state
        .storage
        .is_deactivated(&user_id)
        .await
        .map_err(ApiError::internal)?
    {
        return Err(ApiError::conflict("This account is already deactivated."));
    }
    let admin = state
        .storage
        .user_access(&user_id)
        .await
        .map_err(ApiError::internal)?
        .is_some_and(|a| a.is_system_admin);
    if admin
        && state
            .storage
            .other_active_system_admins(&user_id)
            .await
            .map_err(ApiError::internal)?
            == 0
    {
        return Err(ApiError::conflict(
            "This is the last system administrator. Grant the role to someone else first.",
        ));
    }
    let preview = state
        .storage
        .offboarding_preview(&user_id)
        .await
        .map_err(map_storage_error)?;
    let owned = state.storage.owned_places(&user_id).await.map_err(map_storage_error)?;
    let has_work = !owned.is_empty() || preview["open_tasks"].as_i64().unwrap_or(0) > 0;
    let recipient = match request.transfer_to.as_deref().filter(|id| !id.is_empty()) {
        Some(id) => Some(id.to_owned()),
        None if has_work => {
            return Err(ApiError::bad_request(
                "Choose who receives what this account owns and its open tasks and reviews.",
            ))
        }
        None => None,
    };
    if let Some(recipient) = &recipient {
        if *recipient == user_id {
            return Err(ApiError::bad_request("Choose someone else to receive the work."));
        }
        if state
            .storage
            .user_access(recipient)
            .await
            .map_err(ApiError::internal)?
            .is_none()
        {
            return Err(ApiError::bad_request("The person chosen is not an active account."));
        }
        // Everything that could refuse is asked before anything is changed.
        for place in &owned {
            let can_take = if place.kind == "organization" {
                state.storage.user_belongs_to_organization(recipient, &place.id).await
            } else {
                can_take_workspace(&state, recipient, &place.id).await
            }
            .map_err(map_storage_error)?;
            if !can_take {
                return Err(ApiError::conflict(format!(
                    "The person chosen is not a member of {} “{}”. Choose someone who is.",
                    place.kind, place.name
                )));
            }
        }
        let blockers = state
            .storage
            .task_handover_blockers(&user_id, recipient)
            .await
            .map_err(map_storage_error)?;
        if !blockers.is_empty() {
            return Err(ApiError::conflict(format!(
                "The person chosen cannot open {}, where open tasks wait. Choose someone who can, or add them first.",
                blockers.join(", ")
            )));
        }
    }
    let who = user.email.clone().unwrap_or(user.display_name.clone());
    let mut transferred = 0;
    if let Some(recipient) = &recipient {
        for place in &owned {
            if place.kind == "organization" {
                state
                    .storage
                    .transfer_organization_ownership(&place.id, recipient)
                    .await
                    .map_err(map_storage_error)?;
            } else {
                state
                    .storage
                    .transfer_workspace_ownership(&place.id, recipient)
                    .await
                    .map_err(map_storage_error)?;
            }
            transferred += 1;
        }
    }
    let tasks_moved = match &recipient {
        Some(recipient) => state
            .storage
            .reassign_open_tasks(&user_id, recipient)
            .await
            .map_err(map_storage_error)?,
        None => 0,
    };
    let Some(ended) = state
        .storage
        .deactivate_user(&user_id)
        .await
        .map_err(map_storage_error)?
    else {
        return Err(ApiError::conflict(format!("{who} is already deactivated.")));
    };
    let remaining = state
        .storage
        .offboarding_remaining(&user_id, &chrono::Utc::now().to_rfc3339())
        .await
        .map_err(map_storage_error)?;
    let verified = ["sessions", "personal_tokens", "invitations", "open_tasks"]
        .iter()
        .all(|key| remaining[*key].as_i64() == Some(0));
    audit(
        &state,
        &subject,
        "user_offboarded",
        format!(
            "Offboarded {who}: handed over {transferred} owned place(s) and {tasks_moved} open task(s) or review(s), ended their sessions, revoked {} token(s) and withdrew {} invitation(s). Revocation {}.",
            ended.personal_tokens,
            ended.invitations,
            if verified { "verified" } else { "NOT verified" }
        ),
    )
    .await;
    Ok(Json(json!({
        "ownership_transferred": transferred,
        "tasks_reassigned": tasks_moved,
        "personal_tokens_revoked": ended.personal_tokens,
        "invitations_withdrawn": ended.invitations,
        "verified": verified,
        "remaining": remaining,
    })))
}

async fn can_take_workspace(state: &AppState, recipient: &str, workspace_id: &str) -> anyhow::Result<bool> {
    Ok(state
        .storage
        .workspace_role_for_user(recipient, workspace_id)
        .await?
        .is_some()
        || state
            .storage
            .user_in_workspace_organization(recipient, workspace_id)
            .await?)
}

#[derive(Debug, Deserialize)]
pub(crate) struct AnonymizeRequest {
    /// The account's email address, typed to confirm: this cannot be undone.
    confirm: String,
}

/// Removes the personal data of a deactivated account for good: its address,
/// name, password, picture, memberships, notices and conversations. What it
/// wrote stays, credited to "Former member". It cannot be undone.
pub(crate) async fn anonymize_user(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(user_id): Path<String>,
    Json(request): Json<AnonymizeRequest>,
) -> Result<Json<Value>, ApiError> {
    require_full_system_admin(&subject)?;
    require_system_change(&subject)?;
    let user = state
        .storage
        .find_user(&user_id)
        .await
        .map_err(ApiError::internal)?
        .ok_or_else(|| ApiError::not_found("User was not found."))?;
    if state
        .storage
        .is_anonymized(&user_id)
        .await
        .map_err(ApiError::internal)?
    {
        return Err(ApiError::conflict("This account is already anonymized."));
    }
    if !state
        .storage
        .is_deactivated(&user_id)
        .await
        .map_err(ApiError::internal)?
    {
        return Err(ApiError::conflict("Deactivate the account before anonymizing it."));
    }
    let email = user.email.clone().unwrap_or_default();
    if request.confirm.trim().to_lowercase() != email.to_lowercase() {
        return Err(ApiError::bad_request(
            "Type the account's email address to confirm: anonymizing cannot be undone.",
        ));
    }
    let removed = state
        .storage
        .anonymize_user(&user_id)
        .await
        .map_err(map_storage_error)?;
    // The record names the account by its id: its address is gone.
    audit(
        &state,
        &subject,
        "user_anonymized",
        format!(
            "Anonymized the account {user_id}: removed {} membership(s), {} notice(s) and {} conversation(s), and rewrote {} summary line(s).",
            removed.memberships, removed.notifications, removed.conversations, removed.summaries_rewritten
        ),
    )
    .await;
    Ok(Json(json!({
        "memberships_removed": removed.memberships,
        "notices_removed": removed.notifications,
        "conversations_removed": removed.conversations,
        "summaries_rewritten": removed.summaries_rewritten,
    })))
}

/// Lets a deactivated account sign in again, with the password it had.
pub(crate) async fn reactivate_user(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(user_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    require_full_system_admin(&subject)?;
    require_system_change(&subject)?;
    let user = state
        .storage
        .find_user(&user_id)
        .await
        .map_err(ApiError::internal)?
        .ok_or_else(|| ApiError::not_found("User was not found."))?;
    if state
        .storage
        .is_anonymized(&user_id)
        .await
        .map_err(ApiError::internal)?
    {
        return Err(ApiError::conflict(
            "An anonymized account cannot be reactivated: its password and address are gone.",
        ));
    }
    let who = user.email.unwrap_or(user.display_name);
    if !state
        .storage
        .reactivate_user(&user_id)
        .await
        .map_err(map_storage_error)?
    {
        return Err(ApiError::conflict(format!("{who} is not deactivated.")));
    }
    audit(
        &state,
        &subject,
        "user_reactivated",
        format!("Reactivated {who}. They sign in again with their password."),
    )
    .await;
    Ok(StatusCode::NO_CONTENT)
}

pub(crate) async fn get_settings(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
) -> Result<Json<SettingsResponse>, ApiError> {
    require_system_admin(&subject)?;
    settings_response(&state).await.map(Json)
}

async fn settings_response(state: &AppState) -> Result<SettingsResponse, ApiError> {
    let stored = state
        .storage
        .list_system_settings()
        .await
        .map_err(map_storage_error)?
        .into_iter()
        .map(|setting| (setting.key.clone(), setting))
        .collect::<HashMap<_, _>>();
    let current = state.settings();
    let defaults = &state.runtime.defaults;
    let settings = SETTINGS
        .iter()
        .map(|spec| {
            let stored = stored.get(spec.key);
            SettingView {
                key: spec.key,
                group: spec.group,
                label: spec.label,
                description: spec.description,
                kind: spec.kind,
                min: spec.min,
                max: spec.max,
                unit: spec.unit,
                options: spec
                    .options
                    .iter()
                    .map(|(value, label)| SettingOption { value, label })
                    .collect(),
                value: read_setting(&current, spec.key),
                default_value: read_setting(defaults, spec.key),
                overridden: stored.is_some(),
                updated_at: stored.map(|setting| setting.updated_at.clone()),
                updated_by: stored
                    .and_then(|setting| setting.updated_by.as_ref())
                    .map(|user| user.display_name.clone()),
            }
        })
        .collect();
    Ok(SettingsResponse {
        settings,
        environment: state
            .instance
            .environment
            .iter()
            .map(|(label, value)| EnvironmentFact {
                label,
                value: value.clone(),
            })
            .collect(),
    })
}

/// Changes one or more settings. All values are checked before any is
/// saved, so a request either applies completely or not at all.
/// Run-time settings include what protects every account (registration,
/// lockouts, token lifetimes), so changing them needs a signed-in session:
/// a leaked personal access token of an administrator cannot weaken them.
pub(crate) async fn update_settings(
    SessionSubject(subject): SessionSubject,
    State(state): State<AppState>,
    Json(request): Json<UpdateSettingsRequest>,
) -> Result<Json<SettingsResponse>, ApiError> {
    require_full_system_admin(&subject)?;
    if request.values.is_empty() {
        return Err(ApiError::bad_request("No settings were given."));
    }
    let mut updated = (*state.settings()).clone();
    for (key, value) in &request.values {
        apply_setting(&mut updated, key, value).map_err(ApiError::bad_request)?;
    }
    for (key, value) in &request.values {
        state
            .storage
            .set_system_setting(key, value, Some(&subject.user_id))
            .await
            .map_err(map_storage_error)?;
    }
    state.runtime.replace(updated);
    let changes = request
        .values
        .iter()
        .map(|(key, value)| format!("{} = {value}", spec(key).map_or(key.as_str(), |spec| spec.label)))
        .collect::<Vec<_>>()
        .join("; ");
    audit(
        &state,
        &subject,
        "system_settings_changed",
        format!("Changed {changes}."),
    )
    .await;
    settings_response(&state).await.map(Json)
}

/// The CAIRN run budgets a CAIRN administrator edits (V0.9.74). They are run-time system settings, so a change applies to the next
/// run, and each has a fixed maximum that the setting's range holds.
pub(crate) const CAIRN_BUDGET_KEYS: &[&str] = &[
    "cairn_max_steps",
    "cairn_max_run_seconds",
    "cairn_max_run_tokens",
    "cairn_background_max_files",
    "cairn_trace_days",
];

/// One CAIRN run budget as the administration page shows it.
#[derive(Debug, Serialize)]
pub(crate) struct CairnBudget {
    key: &'static str,
    label: &'static str,
    description: &'static str,
    unit: &'static str,
    min: i64,
    max: i64,
    value: Value,
    default_value: Value,
    /// Changed on the page, overriding the environment's value.
    overridden: bool,
    updated_at: Option<String>,
    updated_by: Option<String>,
}

pub(crate) async fn cairn_budgets(state: &AppState) -> Result<Vec<CairnBudget>, ApiError> {
    let stored = state
        .storage
        .list_system_settings()
        .await
        .map_err(map_storage_error)?
        .into_iter()
        .map(|setting| (setting.key.clone(), setting))
        .collect::<HashMap<_, _>>();
    let current = state.settings();
    Ok(CAIRN_BUDGET_KEYS
        .iter()
        .filter_map(|key| spec(key))
        .map(|spec| {
            let stored = stored.get(spec.key);
            CairnBudget {
                key: spec.key,
                label: spec.label,
                description: spec.description,
                unit: spec.unit,
                min: spec.min,
                max: spec.max,
                value: read_setting(&current, spec.key),
                default_value: read_setting(&state.runtime.defaults, spec.key),
                overridden: stored.is_some(),
                updated_at: stored.map(|setting| setting.updated_at.clone()),
                updated_by: stored
                    .and_then(|setting| setting.updated_by.as_ref())
                    .map(|user| user.display_name.clone()),
            }
        })
        .collect())
}

/// Changes and restores CAIRN run budgets. Every value is checked before any is saved, so a request applies completely or not at
/// all, and the audit event keeps each setting's value before and after.
pub(crate) async fn change_cairn_budgets(
    state: &AppState,
    subject: &AuthenticatedSubject,
    values: &BTreeMap<String, Value>,
    reset: &[String],
) -> Result<(), ApiError> {
    if values.is_empty() && reset.is_empty() {
        return Err(ApiError::bad_request("No budgets were given."));
    }
    for key in values.keys().chain(reset.iter()) {
        if !CAIRN_BUDGET_KEYS.contains(&key.as_str()) {
            return Err(ApiError::bad_request(format!("{key} is not a CAIRN budget.")));
        }
    }
    let before = state.settings();
    let mut checked = (*before).clone();
    for (key, value) in values {
        apply_setting(&mut checked, key, value).map_err(ApiError::bad_request)?;
    }
    for (key, value) in values {
        state
            .storage
            .set_system_setting(key, value, Some(&subject.user_id))
            .await
            .map_err(map_storage_error)?;
    }
    for key in reset {
        state
            .storage
            .delete_system_setting(key)
            .await
            .map_err(map_storage_error)?;
    }
    // Rebuilt from the defaults and every stored change, as a reset does, so a restored budget returns to the environment's value.
    let remaining = state
        .storage
        .list_system_settings()
        .await
        .map_err(map_storage_error)?
        .into_iter()
        .map(|setting| (setting.key, setting.value))
        .collect::<Vec<_>>();
    state.runtime.load_overrides(&remaining);
    let after = state.settings();
    let changes = values
        .keys()
        .chain(reset.iter())
        .filter_map(|key| spec(key))
        .map(|spec| {
            format!(
                "{} from {} to {}",
                spec.label,
                read_setting(&before, spec.key),
                read_setting(&after, spec.key)
            )
        })
        .collect::<Vec<_>>()
        .join("; ");
    audit(
        state,
        subject,
        "cairn_budgets_changed",
        format!("Changed CAIRN run budgets: {changes}."),
    )
    .await;
    Ok(())
}

/// Restores a setting's server default.
pub(crate) async fn reset_setting(
    SessionSubject(subject): SessionSubject,
    State(state): State<AppState>,
    Path(key): Path<String>,
) -> Result<Json<SettingsResponse>, ApiError> {
    require_full_system_admin(&subject)?;
    let spec = spec(&key).ok_or_else(|| ApiError::not_found(format!("{key} is not a setting.")))?;
    state
        .storage
        .delete_system_setting(&key)
        .await
        .map_err(map_storage_error)?;
    // Rebuild from the defaults and the remaining changes, so a reset can
    // also bring back what the environment chose (such as a RUST_LOG filter).
    let remaining = state
        .storage
        .list_system_settings()
        .await
        .map_err(map_storage_error)?
        .into_iter()
        .map(|setting| (setting.key, setting.value))
        .collect::<Vec<_>>();
    state.runtime.load_overrides(&remaining);
    let default = read_setting(&state.runtime.defaults, &key);
    audit(
        &state,
        &subject,
        "system_setting_reset",
        format!("Restored the default of {} ({default}).", spec.label),
    )
    .await;
    settings_response(&state).await.map(Json)
}

/// Detaches the environment: every session ends, background work stops, the
/// database closes and the server waits for an environment to be chosen again.
pub(crate) async fn detach_environment(
    SessionSubject(subject): SessionSubject,
    State(state): State<AppState>,
) -> Result<axum::http::StatusCode, ApiError> {
    require_full_system_admin(&subject)?;
    let host = state
        .host
        .upgrade()
        .ok_or_else(|| ApiError::not_found("This server has no environment host."))?;
    audit(
        &state,
        &subject,
        "environment_detached",
        "Detached the environment; every session was ended.".to_owned(),
    )
    .await;
    host.detach().await?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}

#[derive(Debug, Deserialize)]
pub(crate) struct LogsQuery {
    level: Option<String>,
    /// Kept for older clients: the same as `category=security`.
    #[serde(default)]
    audit: bool,
    category: Option<String>,
    workspace: Option<String>,
    q: Option<String>,
    after: Option<u64>,
    limit: Option<usize>,
    /// Read this day's file (`YYYY-MM-DD`) instead of the recent events in
    /// memory.
    day: Option<String>,
}

#[derive(Debug, Serialize)]
pub(crate) struct LogsResponse {
    /// False when the server runs without log capture (only in tests).
    capturing: bool,
    /// `memory` (recent events) or `file` (a day's file).
    source: &'static str,
    records: Vec<LogRecord>,
}

pub(crate) async fn logs(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Query(query): Query<LogsQuery>,
) -> Result<Json<LogsResponse>, ApiError> {
    require_system_admin(&subject)?;
    let filter = LogQuery {
        min_level: query.level,
        category: query.category.or_else(|| query.audit.then(|| "security".to_owned())),
        workspace_id: query.workspace,
        contains: query.q,
        after: query.after,
        limit: query.limit.unwrap_or(300),
    };
    if let Some(day) = query.day.filter(|day| !day.is_empty()) {
        let data_dir = PathBuf::from(&state.instance.data_dir);
        let records = tokio::task::spawn_blocking(move || logs::read_log_file(&data_dir, &day, &filter))
            .await
            .map_err(ApiError::internal)?
            .map_err(|error| ApiError::not_found(format!("{error:#}")))?;
        return Ok(Json(LogsResponse {
            capturing: logs::buffer().is_some(),
            source: "file",
            records: visible_records(&subject, records),
        }));
    }
    let Some(buffer) = logs::buffer() else {
        return Ok(Json(LogsResponse {
            capturing: false,
            source: "memory",
            records: Vec::new(),
        }));
    };
    Ok(Json(LogsResponse {
        capturing: true,
        source: "memory",
        records: visible_records(&subject, buffer.query(&filter)),
    }))
}

#[derive(Debug, Serialize)]
struct LogCategoryView {
    key: &'static str,
    label: &'static str,
    level: String,
}

#[derive(Debug, Serialize)]
pub(crate) struct LogFilesResponse {
    files: Vec<LogFileInfo>,
    writing_files: bool,
    retention_days: i64,
    console_format: &'static str,
    /// The filter in force, in tracing's directive syntax.
    effective_filter: Option<String>,
    /// A `RUST_LOG` filter from the environment is in force instead of the
    /// levels below.
    environment_filter: bool,
    default_level: String,
    categories: Vec<LogCategoryView>,
}

/// Workspace activity names people's evidence and actions; app
/// administrators have no access to workspaces, so they do not see it in the
/// logs either (review M8).
fn visible_records(subject: &AuthenticatedSubject, mut records: Vec<LogRecord>) -> Vec<LogRecord> {
    if !subject.is_system_admin {
        records.retain(|record| record.category != "activity");
    }
    records
}

/// The day files kept, and how logging is set up now.
pub(crate) async fn log_files(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
) -> Result<Json<LogFilesResponse>, ApiError> {
    require_system_admin(&subject)?;
    let settings = state.settings();
    let data_dir = PathBuf::from(&state.instance.data_dir);
    let files = tokio::task::spawn_blocking(move || logs::list_log_files(&data_dir))
        .await
        .map_err(ApiError::internal)?;
    let logging = &settings.logging;
    Ok(Json(LogFilesResponse {
        files,
        writing_files: logs::writing_files(),
        retention_days: logging.retention_days,
        console_format: logging.console_format.as_str(),
        effective_filter: logs::effective_filter(),
        environment_filter: logging.env_filter.is_some(),
        default_level: logging.level.clone(),
        categories: CATEGORIES
            .iter()
            .filter(|category| subject.is_system_admin || category.key != "activity")
            .map(|category| LogCategoryView {
                key: category.key,
                label: category.label,
                level: logging
                    .categories
                    .get(category.key)
                    .cloned()
                    .unwrap_or_else(|| category.default_level.to_owned()),
            })
            .collect(),
    }))
}

/// A day's log file as a download.
pub(crate) async fn download_log_file(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(day): Path<String>,
) -> Result<Response, ApiError> {
    require_full_system_admin(&subject)?;
    let path = logs::log_file_path(&PathBuf::from(&state.instance.data_dir), &day)
        .map_err(|error| ApiError::bad_request(error.to_string()))?;
    let bytes = tokio::fs::read(&path)
        .await
        .map_err(|_| ApiError::not_found(format!("There is no log file for {day}.")))?;
    audit(
        &state,
        &subject,
        "log_file_downloaded",
        format!("Downloaded the log file of {day}."),
    )
    .await;
    let filename = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("repomemo.jsonl")
        .to_owned();
    let mut response = Response::new(axum::body::Body::from(bytes));
    let headers = response.headers_mut();
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static("application/x-ndjson"));
    if let Ok(value) = HeaderValue::from_str(&format!("attachment; filename=\"{filename}\"")) {
        headers.insert(header::CONTENT_DISPOSITION, value);
    }
    Ok(response)
}

#[derive(Debug, Deserialize)]
pub(crate) struct LimitQuery {
    limit: Option<i64>,
}

pub(crate) async fn audit_events(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Query(query): Query<LimitQuery>,
) -> Result<Json<Vec<SystemAuditEvent>>, ApiError> {
    require_system_admin(&subject)?;
    state
        .storage
        .list_system_events(query.limit.unwrap_or(200))
        .await
        .map(Json)
        .map_err(map_storage_error)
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

// ---------------------------------------------------------------------------
// OpenMetrics

/// The OpenMetrics text format (what Prometheus reads), built a metric at a
/// time. Names are fixed in code, so only label values need escaping.
#[derive(Default)]
struct Exposition {
    text: String,
}

impl Exposition {
    fn family(&mut self, name: &str, kind: &str, help: &str) {
        self.text
            .push_str(&format!("# TYPE {name} {kind}\n# HELP {name} {help}\n"));
    }

    fn escape(value: &str) -> String {
        value.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
    }

    fn gauge(&mut self, name: &str, help: &str, value: impl std::fmt::Display) {
        self.family(name, "gauge", help);
        self.text.push_str(&format!("{name} {value}\n"));
    }

    fn counter(&mut self, name: &str, help: &str, value: impl std::fmt::Display) {
        self.family(name, "counter", help);
        self.text.push_str(&format!("{name}_total {value}\n"));
    }

    /// One gauge sample per label value.
    fn labelled_gauge(&mut self, name: &str, help: &str, label: &str, samples: &[(String, i64)]) {
        self.family(name, "gauge", help);
        for (value, count) in samples {
            self.text
                .push_str(&format!("{name}{{{label}=\"{}\"}} {count}\n", Self::escape(value)));
        }
    }

    fn finish(mut self) -> String {
        self.text.push_str("# EOF\n");
        self.text
    }
}

/// The System counters in OpenMetrics text, for a monitoring system to
/// scrape. Needs a system administrator's session or a personal access token
/// with the `system` scope (see the production guide).
pub(crate) async fn metrics(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
) -> Result<Response, ApiError> {
    require_full_system_admin(&subject)?;
    if subject.token.as_ref().is_some_and(|token| !token.system) {
        return Err(ApiError::forbidden_because(
            "Reading metrics with a personal access token needs the system scope.",
        ));
    }
    let statistics = state.storage.system_statistics().await.map_err(map_storage_error)?;
    let data_dir = PathBuf::from(state.storage.data_dir());
    let file_size =
        |name: &str| std::fs::metadata(state.storage.db_dir().join(name)).map_or(0, |metadata| metadata.len());
    let traffic = state.telemetry.traffic();
    let (tracked_keys, locked_sign_ins) = state.guards.stats();
    let (vector_bytes, vector_workspaces) = state.storage.vector_index_usage();
    let backups = crate::backup::overview(&state);
    let maintenance = maintenance_status(&state);

    let mut out = Exposition::default();
    out.family("repomemo_build", "info", "The RepoMemo version that is running.");
    out.text.push_str(&format!(
        "repomemo_build_info{{version=\"{}\"}} 1\n",
        Exposition::escape(state.instance.version)
    ));
    out.gauge(
        "repomemo_uptime_seconds",
        "Seconds since the server started.",
        state.instance.started.elapsed().as_secs(),
    );
    out.counter(
        "repomemo_http_requests",
        "Requests served since the server started.",
        traffic.requests,
    );
    out.counter(
        "repomemo_http_client_errors",
        "Responses with a 4xx status.",
        traffic.client_errors,
    );
    out.counter(
        "repomemo_http_server_errors",
        "Responses with a 5xx status.",
        traffic.server_errors,
    );
    out.counter(
        "repomemo_http_unauthorized",
        "Responses with status 401.",
        traffic.unauthorized,
    );
    out.counter(
        "repomemo_http_forbidden",
        "Responses with status 403.",
        traffic.forbidden,
    );
    out.counter(
        "repomemo_http_rate_limited",
        "Responses with status 429.",
        traffic.rate_limited,
    );

    out.gauge("repomemo_users", "Accounts.", statistics.user_count);
    out.gauge(
        "repomemo_active_sessions",
        "Sessions that can still be renewed.",
        statistics.active_session_count,
    );
    out.gauge(
        "repomemo_organizations",
        "Organizations.",
        statistics.organization_count,
    );
    out.gauge("repomemo_workspaces", "Workspaces.", statistics.workspace_count);
    out.gauge("repomemo_artifacts", "Evidence items.", statistics.artifact_count);
    out.gauge(
        "repomemo_indexed_artifacts",
        "Evidence items that are indexed.",
        statistics.indexed_artifact_count,
    );
    out.gauge(
        "repomemo_artifact_bytes",
        "Size of all evidence items.",
        statistics.artifact_bytes,
    );
    out.gauge("repomemo_blobs", "Stored files.", statistics.blob_count);
    out.gauge(
        "repomemo_blob_bytes",
        "Size of the stored files.",
        statistics.blob_bytes,
    );
    out.gauge("repomemo_passages", "Searchable passages.", statistics.chunk_count);
    out.gauge(
        "repomemo_vectors",
        "Passages with a search vector.",
        statistics.embedding_count,
    );
    out.gauge("repomemo_memory_cards", "Memory cards.", statistics.memory_card_count);
    out.gauge("repomemo_tasks", "Tasks.", statistics.task_count);
    out.gauge(
        "repomemo_repositories",
        "Linked repositories.",
        statistics.repository_count,
    );
    out.labelled_gauge(
        "repomemo_jobs",
        "Background jobs by status.",
        "status",
        &statistics
            .jobs_by_status
            .iter()
            .map(|entry| (entry.label.clone(), entry.count))
            .collect::<Vec<_>>(),
    );

    out.gauge(
        "repomemo_database_bytes",
        "Size of the database file.",
        file_size("repomemo.sqlite"),
    );
    out.gauge(
        "repomemo_wal_bytes",
        "Size of the write-ahead log.",
        file_size("repomemo.sqlite-wal"),
    );
    if let Some(free) = crate::quotas::free_disk_bytes(&data_dir) {
        out.gauge(
            "repomemo_disk_free_bytes",
            "Free space on the disk of the data folder.",
            free,
        );
    }
    out.gauge(
        "repomemo_indexing_queued",
        "Files waiting to be indexed.",
        state.index_queue.queued_count(),
    );
    out.gauge(
        "repomemo_embedding_workspaces_waiting",
        "Workspaces waiting for search vectors.",
        state.embedding_queue.waiting_count(),
    );
    out.gauge(
        "repomemo_repository_syncs_running",
        "Repository syncs running now.",
        state.repo_sync.running_count(),
    );
    out.gauge(
        "repomemo_open_event_streams",
        "Live event streams that are open.",
        state.telemetry.open_event_streams.load(Ordering::Relaxed),
    );
    out.gauge(
        "repomemo_rate_limit_keys",
        "Rate limit counters in memory.",
        tracked_keys,
    );
    out.gauge(
        "repomemo_locked_sign_ins",
        "Sign-in keys that are locked out.",
        locked_sign_ins,
    );
    out.gauge(
        "repomemo_vector_index_bytes",
        "Memory held by vector indexes.",
        vector_bytes,
    );
    out.gauge(
        "repomemo_vector_index_workspaces",
        "Workspaces with a vector index.",
        vector_workspaces,
    );
    out.gauge(
        "repomemo_requests_in_flight",
        "Requests being served now (health checks, sign-in and event streams are not counted).",
        state.load.in_flight(),
    );
    let (shed_server, shed_account) = state.load.shed();
    out.counter(
        "repomemo_requests_shed_server",
        "Requests refused with 503 because the server was serving as many as REPOMEMO_MAX_IN_FLIGHT allows.",
        shed_server,
    );
    out.counter(
        "repomemo_requests_shed_account",
        "Requests refused with 429 because one account was already serving as many as REPOMEMO_MAX_IN_FLIGHT_PER_ACCOUNT allows.",
        shed_account,
    );
    out.gauge(
        "repomemo_abandoned_document_readings",
        "Document readings that overran their time and are still running.",
        repomemo_api::abandoned_readings(),
    );
    out.counter(
        "repomemo_document_readings_killed",
        "Document readings stopped for running over their time or memory limit.",
        repomemo_api::killed_readings(),
    );
    out.gauge(
        "repomemo_maintenance_failed_steps",
        "Steps that failed in the last maintenance pass.",
        maintenance.last_report.as_ref().map_or(0, |report| report.failures),
    );
    out.gauge("repomemo_backups", "Backups kept.", backups.backups.len());
    let last_backup = backups
        .backups
        .first()
        .and_then(|backup| chrono::DateTime::parse_from_rfc3339(&backup.created_at).ok())
        .map_or(0, |created| created.timestamp());
    out.gauge(
        "repomemo_backup_last_timestamp_seconds",
        "When the newest backup was made (0 when there is none).",
        last_backup,
    );
    let last_copy = backups
        .backups
        .iter()
        .filter_map(|backup| backup.copy.as_ref())
        .filter_map(|copy| chrono::DateTime::parse_from_rfc3339(&copy.copied_at).ok())
        .map(|copied| copied.timestamp())
        .max()
        .unwrap_or(0);
    out.gauge(
        "repomemo_backup_copy_last_timestamp_seconds",
        "When a backup was last copied to the second location and checked (0 when never; only meaningful when REPOMEMO_BACKUP_COPY_DIR is set).",
        last_copy,
    );

    Ok((
        [(
            axum::http::header::CONTENT_TYPE,
            "application/openmetrics-text; version=1.0.0; charset=utf-8",
        )],
        out.finish(),
    )
        .into_response())
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let text = out.finish();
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
