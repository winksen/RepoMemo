//! The settings that can be changed while the server runs: what each is, reading them and changing them.

use super::*;

/// The run-time settings in force, swapped as a whole when a system
/// administrator changes one, plus the defaults the environment gave.
pub(crate) struct SettingsCell {
    pub(crate) defaults: RuntimeSettings,
    pub(crate) current: RwLock<Arc<RuntimeSettings>>,
    /// Where log files go when file logging is on.
    pub(crate) data_dir: PathBuf,
    /// The daily allowance of background AI calls the core spends from.
    pub(crate) background_limit: std::sync::OnceLock<Arc<std::sync::atomic::AtomicU32>>,
    /// The clone size and time limits the core reads.
    pub(crate) clone_limits: std::sync::OnceLock<repomemo_api::CloneLimitHandles>,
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
    pub(crate) fn replace(&self, settings: RuntimeSettings) {
        repomemo_ai::set_cloud_off(settings.cloud_ai_off);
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
        // The instance's logo and name are kept in the same table but are no run-time setting.
        for (key, value) in overrides.iter().filter(|(key, _)| key != crate::instance::KEY) {
            if key == crate::read_only::KEY {
                settings.read_only = serde_json::from_value(value.clone()).unwrap_or_default();
            } else if let Err(message) = apply_setting(&mut settings, key, value) {
                tracing::warn!(setting = %key, error = %message, "Ignoring an invalid stored system setting");
            }
        }
        self.replace(settings);
    }
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum SettingKind {
    Boolean,
    Integer,
    /// One of `options`.
    Choice,
}

pub(crate) struct SettingSpec {
    pub(crate) key: &'static str,
    pub(crate) group: &'static str,
    pub(crate) label: &'static str,
    pub(crate) description: &'static str,
    pub(crate) kind: SettingKind,
    pub(crate) min: i64,
    pub(crate) max: i64,
    pub(crate) unit: &'static str,
    /// The allowed values of a choice, with their labels.
    pub(crate) options: &'static [(&'static str, &'static str)],
}

pub(crate) const LEVEL_OPTIONS: &[(&str, &str)] = &[
    ("off", "Off"),
    ("error", "Errors only"),
    ("warn", "Warnings and errors"),
    ("info", "Information and up"),
    ("debug", "Debug and up"),
    ("trace", "Everything (trace)"),
];

pub(crate) const FORMAT_OPTIONS: &[(&str, &str)] = &[
    ("text", "Readable text"),
    ("compact", "Compact text"),
    ("json", "JSON lines"),
];

/// The setting holding a log category's level.
pub(crate) fn category_setting(category: &str) -> String {
    format!("log_{category}_level")
}

pub(crate) const ORGANIZATION_CREATOR_OPTIONS: &[(&str, &str)] = &[
    ("administrators", "System administrators only"),
    ("everyone", "Every verified account"),
];

pub(crate) const TWO_STEP_OPTIONS: &[(&str, &str)] = &[
    ("nobody", "Nobody"),
    ("administrators", "Administrators"),
    ("everyone", "Everyone"),
];

pub(crate) const LOCAL_LINKER_OPTIONS: &[(&str, &str)] = &[
    ("system_admins", "System administrators only"),
    ("workspace_admins", "Workspace administrators"),
];

pub(crate) const SETTINGS: &[SettingSpec] = &[
    SettingSpec { key: "allow_registration", group: "Accounts", label: "Open registration", description: "Anyone who can reach the server can create an account. When off, people join with an invitation link from a workspace or organization administrator; the first account can always register. Email addresses are not verified, so leave it off on a server others can reach.", kind: SettingKind::Boolean, min: 0, max: 1, unit: "", options: &[] },
    SettingSpec { key: "organization_creators", group: "Accounts", label: "Who can create organizations", description: "An organization is a boundary of its own, and its creator becomes its owner. By default only system administrators create one and invite people into it; open it to every verified account only on a server where everyone is trusted to start teams.", kind: SettingKind::Choice, min: 0, max: 0, unit: "", options: ORGANIZATION_CREATOR_OPTIONS },
    SettingSpec { key: "local_repository_linkers", group: "Accounts", label: "Who can link a local repository", description: "A local link, of a repository or of a folder, makes the server read a folder of its own disk, under the folders the operator listed in REPOMEMO_REPO_ROOTS, which may belong to other teams. By default only system administrators link one; the other choice lets any workspace administrator. Remote repositories are not affected.", kind: SettingKind::Choice, min: 0, max: 0, unit: "", options: LOCAL_LINKER_OPTIONS },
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
    SettingSpec { key: "upload_image_mb", group: "Limits", label: "Largest image", description: "The largest image that may be uploaded. The server's own limit (REPOMEMO_MAX_UPLOAD_MB) holds in any case; 0 leaves it at that.", kind: SettingKind::Integer, min: 0, max: 4_096, unit: "MiB", options: &[] },
    SettingSpec { key: "upload_document_mb", group: "Limits", label: "Largest document", description: "The largest PDF, Office file or mail that may be uploaded. The server's own limit (REPOMEMO_MAX_UPLOAD_MB) holds in any case; 0 leaves it at that.", kind: SettingKind::Integer, min: 0, max: 4_096, unit: "MiB", options: &[] },
    SettingSpec { key: "upload_text_mb", group: "Limits", label: "Largest text file", description: "The largest text, note or source file that may be uploaded. The server's own limit (REPOMEMO_MAX_UPLOAD_MB) holds in any case; 0 leaves it at that.", kind: SettingKind::Integer, min: 0, max: 4_096, unit: "MiB", options: &[] },
    SettingSpec { key: "workspaces_per_person", group: "Limits", label: "Workspaces per person", description: "Workspaces one person may own at once. 0 is unlimited.", kind: SettingKind::Integer, min: 0, max: 100_000, unit: "workspaces", options: &[] },
    SettingSpec { key: "disk_floor_mb", group: "Limits", label: "Free disk floor", description: "Uploads are refused while less than this is free on the disk that holds the data folder. 0 turns the check off.", kind: SettingKind::Integer, min: 0, max: 100_000_000, unit: "MiB", options: &[] },
    SettingSpec { key: "backup_interval_hours", group: "Background", label: "Automatic backups", description: "How often the server backs up the environment by itself (see Maintenance). 0 turns automatic backups off.", kind: SettingKind::Integer, min: 0, max: 8_760, unit: "hours", options: &[] },
    SettingSpec { key: "backup_keep", group: "Background", label: "Backups kept", description: "How many backups are kept; older ones are deleted after a new one is made.", kind: SettingKind::Integer, min: 1, max: 1_000, unit: "backups", options: &[] },
    SettingSpec { key: "repo_poll_seconds", group: "Background", label: "Repository check interval", description: "How often linked repositories are checked for new commits and synced. 0 turns automatic syncing off; otherwise at least 30 seconds.", kind: SettingKind::Integer, min: 0, max: 86_400, unit: "seconds", options: &[] },
    SettingSpec { key: "repo_clone_max_mb", group: "Limits", label: "Repository clone size", description: "The most the server's copy of one remote repository may grow to. A clone or fetch that goes over is stopped. Files over 1 MiB are never copied. 0 is no cap.", kind: SettingKind::Integer, min: 0, max: 1_048_576, unit: "MiB", options: &[] },
    SettingSpec { key: "repo_clone_timeout_minutes", group: "Limits", label: "Repository clone time", description: "The longest one clone or fetch of a remote repository may take before it is stopped.", kind: SettingKind::Integer, min: 1, max: 1_440, unit: "minutes", options: &[] },
    SettingSpec { key: "maintenance_interval_minutes", group: "Background", label: "Maintenance interval", description: "How often background maintenance runs (cleanup, garbage collection, retries, database checkpoint). 0 turns it off.", kind: SettingKind::Integer, min: 0, max: 10_080, unit: "minutes", options: &[] },
    SettingSpec { key: "blob_gc", group: "Background", label: "Delete unused stored files", description: "Maintenance deletes stored files that no evidence references any more, and their cached previews.", kind: SettingKind::Boolean, min: 0, max: 1, unit: "", options: &[] },
    SettingSpec { key: "pause_indexing", group: "Background", label: "Pause indexing", description: "New and changed files wait and cannot be found by their text until this is off. A file that is being indexed is finished. Pause all three kinds before an upgrade: when the overview says nothing is running, the server can stop with nothing half done.", kind: SettingKind::Boolean, min: 0, max: 1, unit: "", options: &[] },
    SettingSpec { key: "pause_embeddings", group: "Background", label: "Pause search vectors", description: "No passages are sent to the embedding provider. Search still finds words.", kind: SettingKind::Boolean, min: 0, max: 1, unit: "", options: &[] },
    SettingSpec { key: "pause_syncs", group: "Background", label: "Pause syncs", description: "Linked repositories and trackers are not synced. A sync that is running is finished; one that is asked for waits.", kind: SettingKind::Boolean, min: 0, max: 1, unit: "", options: &[] },
    SettingSpec { key: "update_check", group: "Background", label: "Look for newer versions", description: "Once a day the server asks github.com for the newest release and shows it in System › Overview. It sends nothing about itself.", kind: SettingKind::Boolean, min: 0, max: 0, unit: "", options: &[] },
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
    SettingSpec { key: "cloud_ai_off", group: "AI", label: "Cut off all cloud AI", description: "No text, picture or question goes to a model outside your network, in any workspace, from the next request on. Models on your network go on, and search still finds words.", kind: SettingKind::Boolean, min: 0, max: 1, unit: "", options: &[] },
    SettingSpec { key: "cairn_trace_days", group: "AI", label: "CAIRN run history", description: "What CAIRN did for each answer (its steps, not their text) is kept this long, personal to the person who asked. 0 keeps it forever.", kind: SettingKind::Integer, min: 0, max: 3_650, unit: "days", options: &[] },
];

pub(crate) fn spec(key: &str) -> Option<&'static SettingSpec> {
    SETTINGS.iter().find(|spec| spec.key == key)
}

/// The variable that gives a setting its server default, when there is one (V0.12.197).
fn variable(key: &str) -> Option<&'static str> {
    Some(match key {
        "allow_registration" => "REPOMEMO_ALLOW_REGISTRATION",
        "access_token_ttl_minutes" => "REPOMEMO_ACCESS_TOKEN_TTL_MINUTES",
        "refresh_token_ttl_days" => "REPOMEMO_REFRESH_TOKEN_TTL_DAYS",
        "auth_requests_per_minute" => "REPOMEMO_AUTH_REQUESTS_PER_MINUTE",
        "login_max_failures" => "REPOMEMO_LOGIN_MAX_FAILURES",
        "login_lockout_minutes" => "REPOMEMO_LOGIN_LOCKOUT_MINUTES",
        "ai_requests_per_hour" => "REPOMEMO_AI_REQUESTS_PER_HOUR",
        "heavy_requests_per_minute" => "REPOMEMO_HEAVY_REQUESTS_PER_MINUTE",
        "background_ai_per_day" => "REPOMEMO_BACKGROUND_AI_PER_DAY",
        "workspace_storage_mb" => "REPOMEMO_WORKSPACE_STORAGE_MB",
        "uploads_per_hour" => "REPOMEMO_UPLOADS_PER_HOUR",
        "workspaces_per_person" => "REPOMEMO_WORKSPACES_PER_PERSON",
        "disk_floor_mb" => "REPOMEMO_DISK_FLOOR_MB",
        "backup_interval_hours" => "REPOMEMO_BACKUP_INTERVAL_HOURS",
        "backup_keep" => "REPOMEMO_BACKUP_KEEP",
        "repo_poll_seconds" => "REPOMEMO_REPO_POLL_SECONDS",
        "repo_clone_max_mb" => "REPOMEMO_REPO_CLONE_MAX_MB",
        "repo_clone_timeout_minutes" => "REPOMEMO_REPO_CLONE_TIMEOUT_MINUTES",
        "maintenance_interval_minutes" => "REPOMEMO_MAINTENANCE_INTERVAL_MINUTES",
        "blob_gc" => "REPOMEMO_BLOB_GC",
        "job_retention_days" => "REPOMEMO_JOB_RETENTION_DAYS",
        "index_retry_hours" => "REPOMEMO_INDEX_RETRY_HOURS",
        "system_audit_retention_days" => "REPOMEMO_SYSTEM_AUDIT_RETENTION_DAYS",
        "cairn_trace_days" => "REPOMEMO_CAIRN_TRACE_DAYS",
        "cairn_max_steps" => "REPOMEMO_CAIRN_MAX_STEPS",
        "cairn_max_run_seconds" => "REPOMEMO_CAIRN_MAX_RUN_SECONDS",
        "cairn_max_run_tokens" => "REPOMEMO_CAIRN_MAX_RUN_TOKENS",
        "cairn_background_max_files" => "REPOMEMO_CAIRN_BACKGROUND_MAX_FILES",
        "log_console_format" => "REPOMEMO_LOG_FORMAT",
        "log_to_file" => "REPOMEMO_LOG_TO_FILE",
        "log_retention_days" => "REPOMEMO_LOG_RETENTION_DAYS",
        key if key.starts_with("log_") => "RUST_LOG",
        _ => return None,
    })
}

pub(crate) fn read_setting(settings: &RuntimeSettings, key: &str) -> Value {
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
        "upload_image_mb" => json!(settings.upload_image_mb),
        "upload_document_mb" => json!(settings.upload_document_mb),
        "upload_text_mb" => json!(settings.upload_text_mb),
        "workspaces_per_person" => json!(settings.workspaces_per_person),
        "disk_floor_mb" => json!(settings.disk_floor_mb),
        "backup_interval_hours" => json!(settings.backup_interval_hours),
        "backup_keep" => json!(settings.backup_keep),
        "repo_poll_seconds" => json!(settings.repo_poll_interval.map_or(0, |interval| interval.as_secs())),
        "repo_clone_max_mb" => json!(settings.repo_clone_max_mb),
        "repo_clone_timeout_minutes" => json!(settings.repo_clone_timeout_minutes),
        "maintenance_interval_minutes" => json!(maintenance.interval.as_secs() / 60),
        "blob_gc" => json!(maintenance.blob_gc),
        "pause_indexing" => json!(settings.pause_indexing),
        "pause_embeddings" => json!(settings.pause_embeddings),
        "pause_syncs" => json!(settings.pause_syncs),
        "update_check" => json!(settings.update_check),
        "cloud_ai_off" => json!(settings.cloud_ai_off),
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
pub(crate) fn apply_setting(settings: &mut RuntimeSettings, key: &str, value: &Value) -> Result<(), String> {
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
                "pause_indexing" => settings.pause_indexing = flag,
                "pause_embeddings" => settings.pause_embeddings = flag,
                "pause_syncs" => settings.pause_syncs = flag,
                "update_check" => settings.update_check = flag,
                "cloud_ai_off" => settings.cloud_ai_off = flag,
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
                "upload_image_mb" => settings.upload_image_mb = seconds,
                "upload_document_mb" => settings.upload_document_mb = seconds,
                "upload_text_mb" => settings.upload_text_mb = seconds,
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
pub(crate) struct SettingView {
    pub(crate) key: &'static str,
    pub(crate) group: &'static str,
    pub(crate) label: &'static str,
    pub(crate) description: &'static str,
    pub(crate) kind: SettingKind,
    pub(crate) min: i64,
    pub(crate) max: i64,
    pub(crate) unit: &'static str,
    pub(crate) options: Vec<SettingOption>,
    pub(crate) value: Value,
    pub(crate) default_value: Value,
    /// Changed by a system administrator, overriding the server default.
    pub(crate) overridden: bool,
    /// What gives the setting its value: `page` (changed here), `environment` or `default`.
    pub(crate) source: &'static str,
    /// The variable of the environment that sets the server default, when the setting has one.
    pub(crate) variable: Option<&'static str>,
    /// Whether that variable is set on this server.
    pub(crate) variable_set: bool,
    pub(crate) updated_at: Option<String>,
    pub(crate) updated_by: Option<String>,
}

#[derive(Debug, Serialize)]
pub(crate) struct SettingOption {
    pub(crate) value: &'static str,
    pub(crate) label: &'static str,
}

#[derive(Debug, Serialize)]
pub(crate) struct SettingsResponse {
    pub(crate) settings: Vec<SettingView>,
    /// Settings only the server's environment can change, shown for reference.
    pub(crate) environment: Vec<EnvironmentFact>,
}

#[derive(Debug, Serialize)]
pub(crate) struct EnvironmentFact {
    pub(crate) label: &'static str,
    pub(crate) value: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct UpdateSettingsRequest {
    pub(crate) values: BTreeMap<String, Value>,
}

pub(crate) async fn get_settings(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
) -> Result<Json<SettingsResponse>, ApiError> {
    require_system_admin(&subject)?;
    settings_response(&state).await.map(Json)
}

pub(crate) async fn settings_response(state: &AppState) -> Result<SettingsResponse, ApiError> {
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
            let variable = variable(spec.key);
            let variable_set = variable.is_some_and(|name| crate::env_text(name).is_some());
            SettingView {
                source: match (stored.is_some(), variable_set) {
                    (true, _) => "page",
                    (false, true) => "environment",
                    (false, false) => "default",
                },
                variable,
                variable_set,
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
            .chain(std::iter::once(vector_memory(state)))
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

/// The AI limits and budgets a CAIRN administrator edits (V0.9.74; every AI setting since V0.11.80). They are run-time system
/// settings, so a change applies to the next run, and each has a fixed maximum that the setting's range holds.
pub(crate) const CAIRN_BUDGET_KEYS: &[&str] = &[
    "ai_requests_per_hour",
    "background_ai_per_day",
    "cairn_max_steps",
    "cairn_max_run_seconds",
    "cairn_max_run_tokens",
    "cairn_background_max_files",
    "cairn_trace_days",
];

/// One CAIRN run budget as the administration page shows it.
#[derive(Debug, Serialize)]
pub(crate) struct CairnBudget {
    pub(crate) key: &'static str,
    pub(crate) label: &'static str,
    pub(crate) description: &'static str,
    pub(crate) unit: &'static str,
    pub(crate) min: i64,
    pub(crate) max: i64,
    pub(crate) value: Value,
    pub(crate) default_value: Value,
    /// Changed on the page, overriding the environment's value.
    pub(crate) overridden: bool,
    pub(crate) updated_at: Option<String>,
    pub(crate) updated_by: Option<String>,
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
        format!("Changed CAIRN limits and budgets: {changes}."),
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

/// The vector indexes in memory now (V0.14.104).
fn vector_memory(state: &AppState) -> EnvironmentFact {
    let (bytes, workspaces) = state.storage.vector_index_usage();
    let unloaded = state.storage.vector_indexes_unloaded();
    EnvironmentFact {
        label: "Vector indexes in memory",
        value: format!(
            "{} MiB for {workspaces} workspaces; {unloaded} unloaded for others since the start",
            bytes / (1024 * 1024)
        ),
    }
}

#[cfg(test)]
mod variable_tests {
    use super::*;

    #[test]
    fn every_variable_named_is_one_the_server_reads() {
        let read = concat!(include_str!("../config.rs"), include_str!("../logs.rs"));
        for spec in SETTINGS {
            if let Some(name) = variable(spec.key) {
                assert!(read.contains(&format!("\"{name}\"")), "{name} of {}", spec.key);
            }
        }
    }
}
