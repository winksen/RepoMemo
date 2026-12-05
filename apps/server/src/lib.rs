//! Server-authoritative HTTP API for shared RepoMemo workspaces.

mod access;
mod access_control;
mod agent;
mod agent_live;
mod agent_memory;
mod agent_proposals;
mod agent_routines;
mod agent_shares;
mod agent_upkeep;
mod ai;
mod ai_access;
mod ai_admin;
mod approvals;
mod artifacts;
mod audit_export;
mod auth;
mod avatars;
mod backup;
mod backup_copy;
mod backup_crypto;
mod build_info;
mod cairn_abilities;
mod cairn_admin;
mod cairn_brief;
mod cairn_connections;
mod cairn_init;
mod cairn_models;
mod cairn_preferences;
mod cairn_tools;
mod catalog_migration;
mod chat;
mod check_config;
mod collaboration;
mod compression;
mod config;
mod confluence_import;
mod connectors;
mod conversion;
mod derived;
mod directory_import;
mod embedding;
mod environment;
mod errors;
mod events;
mod follow_ups;
mod health;
mod health_probe;
mod identity;
mod indexing;
mod load;
mod logs;
mod mail;
mod maintenance;
mod mcp;
mod memory_history;
mod mfa;
mod milestones;
mod my_work;
mod onboarding;
mod organization_cairn;
mod organization_templates;
mod organizations;
mod outbound;
mod profile;
mod project_updates;
mod projects;
mod public_site;
mod publications;
mod quotas;
mod recurring;
mod repositories;
mod request_id;
mod requests;
mod retrieval;
mod review;
mod review_ownership;
mod review_reminders;
mod runner;
mod search_feedback;
mod security;
mod serve;
mod setup;
mod streams;
mod system;
mod task_bulk;
mod task_csv;
mod task_dependencies;
mod task_discussion;
mod task_hierarchy;
mod task_labels;
mod task_list;
mod task_references;
mod task_reminders;
mod templates;
mod trash;
mod two_step;
mod verification;
mod web_files;
mod web_session;
mod webhooks;
mod winservice;
mod workflow;
mod workspace_cairn;
mod workspace_export;
mod workspace_import;
mod workspaces;

use access_control::*;
use ai::*;
use artifacts::*;
use auth::*;
pub use build_info::{BuildInfo, BUILD};
pub use check_config::{check_config, startup_report};
use collaboration::*;
pub use config::*;
use errors::*;
pub use health_probe::health_probe;
use organizations::*;
use profile::*;
use requests::*;
use retrieval::*;
use streams::*;
use workspaces::*;

pub use logs::{init_logging, log_capture_layer, stderr_line, LogSettings};

pub use maintenance::MaintenanceSettings;
pub use runner::{run_server, shutdown_signal};
pub use security::Quota;
pub use serve::serve;

/// `repomemo-server service ...`: the Windows service (V0.4.33). Returns the exit code.
pub fn service_command(words: &[String]) -> i32 {
    winservice::run(words)
}

use std::{
    collections::{BTreeMap, BTreeSet},
    convert::Infallible,
    net::{IpAddr, SocketAddr},
    path::PathBuf,
    sync::Arc,
    time::Duration,
};

use anyhow::{bail, Context, Result};
use argon2::{
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use axum::{
    extract::{DefaultBodyLimit, FromRequestParts, Path, Query, State},
    http::{header, request::Parts, HeaderMap, HeaderName, HeaderValue, Method, StatusCode},
    middleware,
    response::{
        sse::{Event as SseEvent, KeepAlive, Sse},
        IntoResponse, Response,
    },
    routing::{delete, get, post, put},
    Json, Router,
};
use chrono::{Duration as ChronoDuration, Utc};
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use rand_core::OsRng;
use repomemo_api::{served_mime_type, RemoteGitPolicy, RepoLinkPolicy, RepoMemoCore};
use repomemo_domain::{
    ArtifactComment, ArtifactDetail, ArtifactIndexFailure, ArtifactLifecycle, ArtifactLifecycleEvent, ArtifactSummary,
    ArtifactType, AskAnswer, AskRequest, Chunk, Citation, CollaborationTask, CreateMemoryCardRequest, CrossMemoryCard,
    CrossSearchResponse, CrossSearchResult, CrossSearchWorkspace, DocumentPreview, ErrorKind, Folder,
    IndexingJobStatus, KnowledgeMap, MemoryCard, MemoryCardDetail, MemoryCardSummary, Organization, OrganizationMember,
    OrganizationRole, ProviderSettings, ProviderTestResult, SavedSearch, SearchRequest, SearchResult,
    SharedAiProviderSettings, SharedNotification, SharedSession, SharedUser, SharedWorkspace, TaskChecklistItem,
    UpdateMemoryCardRequest, Workspace, WorkspaceActivityEvent, WorkspaceAiOverview, WorkspaceCapabilities,
    WorkspaceMember, WorkspaceOverview, WorkspaceRole,
};
use repomemo_storage::{
    ArtifactQuery, KindFilter, NewCollaborationTask, NewSavedSearch, NewSharedNotification, NewTaskChecklistItem,
    SaveArtifactLifecycle, StorageConfig, StorageEngine,
};
use tokio_stream::{
    wrappers::{errors::BroadcastStreamRecvError, BroadcastStream, ReceiverStream},
    Stream, StreamExt,
};

use crate::connectors::ConnectorRunner;
use crate::conversion::{Converter, ConverterStatus, RenderState};
use crate::embedding::EmbeddingQueue;
use crate::events::{BusAccountObserver, BusActivityObserver, BusJobObserver, WorkspaceEventBus};
use crate::indexing::IndexQueue;
use crate::repositories::RepoSyncRunner;
use crate::security::{consume_heavy_quota, too_many_requests, wait_text, ClientIp, Guards};
use crate::system::{InstanceInfo, MaintenanceStatus, SettingsCell, Telemetry};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tower_http::{
    catch_panic::CatchPanicLayer,
    cors::{AllowOrigin, CorsLayer},
    timeout::TimeoutLayer,
    trace::TraceLayer,
};

const JWT_ISSUER: &str = "repomemo-server";
/// Longest file name accepted for an upload.
const MAX_UPLOAD_FILENAME_CHARS: usize = 255;

#[cfg(test)]
pub(crate) mod tests_support {
    pub(crate) fn runtime_settings() -> super::RuntimeSettings {
        super::RuntimeSettings::from_config(&super::ServerConfig::for_test(std::env::temp_dir()))
    }
}

#[derive(Clone)]
struct AppState {
    storage: StorageEngine,
    core: RepoMemoCore,
    jwt_secret: String,
    /// The largest workspace archive an import accepts.
    max_import_bytes: u64,
    /// Imports running or lately finished in the background (V0.3.20).
    import_jobs: workspace_import::ImportJobs,
    /// The requests being served now, and the cap on them (`REPOMEMO_MAX_IN_FLIGHT`).
    load: Arc<load::LoadGate>,
    /// The largest file an upload or a new version accepts.
    max_upload_bytes: u64,
    /// Room for uploads in flight, one permit for each KiB (`REPOMEMO_UPLOAD_INFLIGHT_MB`).
    upload_gate: Arc<tokio::sync::Semaphore>,
    upload_gate_bytes: u64,
    /// The passphrase backups are sealed with, when one is set.
    backup_key: Option<Arc<str>>,
    /// The passphrase backups were sealed with before the last change, when it is kept (V0.3.24).
    backup_previous_key: Option<Arc<str>>,
    /// Which passphrase opens a way of sealing (a salt and its check value), worked out once because deriving a
    /// key is slow: `current`, `previous` or `neither`.
    backup_key_use: Arc<std::sync::Mutex<std::collections::HashMap<String, &'static str>>>,
    /// Where each backup is copied to and checked, when set.
    backup_copy_dir: Option<PathBuf>,
    /// The templates the operator's folder added, and the files it left out (V0.2.189).
    template_files: Arc<templates::TemplateFiles>,
    event_bus: WorkspaceEventBus,
    index_queue: IndexQueue,
    embedding_queue: EmbeddingQueue,
    converter: Converter,
    repo_sync: RepoSyncRunner,
    connector_sync: ConnectorRunner,
    /// Signed outbound webhooks (V0.8.4).
    outbound: outbound::OutboundService,
    /// Public publishing exists (V0.8.16).
    public_publishing: bool,
    /// Counts anonymous requests per address (V0.8.18).
    public_limiter: Arc<security::RateLimiter>,
    /// Outgoing mail: the outbox and its sender.
    mail: mail::MailService,
    runtime: Arc<SettingsCell>,
    guards: Arc<Guards>,
    /// Knowledge maps and health reports, kept while a workspace is unchanged.
    derived: Arc<derived::DerivedCache>,
    instance: Arc<InstanceInfo>,
    telemetry: Arc<Telemetry>,
    maintenance_status: Arc<std::sync::Mutex<MaintenanceStatus>>,
    /// The backup or restore that is running, or what the last one did.
    backup_status: Arc<std::sync::Mutex<backup::BackupStatus>>,
    setup: Arc<setup::SetupGate>,
    /// The host this environment is attached to; used to detach it.
    host: environment::HostHandle,
    /// Set when the environment is being detached: open streams end.
    closing: Arc<std::sync::atomic::AtomicBool>,
    /// Wakes the open streams when `closing` is set, so a stop does not wait for their next check.
    closing_signal: Arc<tokio::sync::Notify>,
}

impl AppState {
    /// The run-time settings in force now.
    fn settings(&self) -> Arc<RuntimeSettings> {
        self.runtime.current()
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct HealthResponse {
    pub service: String,
    pub status: &'static str,
    pub authentication: &'static str,
    /// The server still has to be set up through the onboarding.
    pub setup_required: bool,
    /// The version, commit, date and image tag this server was built as (V0.4.3).
    #[serde(flatten)]
    pub build: BuildInfo,
}

#[derive(Debug, Clone, Serialize)]
pub struct ReadinessResponse {
    pub status: &'static str,
    pub database: &'static str,
}

/// The whole application. With `config.data_dir` set the environment is
/// verified and attached right away; otherwise the server waits for an
/// administrator to pick one (see [`environment`]).
pub async fn router(config: ServerConfig) -> Result<Router> {
    let host = environment::Host::start(config).await?;
    Ok(host.router())
}

/// A started server that can be stopped cleanly (V0.4.6): `begin_closing` ends the open streams, and once
/// the connections are done `finish` stops the background work, closes the interrupted jobs and folds the
/// write-ahead log into the database.
pub struct RunningServer {
    host: Arc<environment::Host>,
}

pub async fn start(config: ServerConfig) -> Result<RunningServer> {
    Ok(RunningServer {
        host: environment::Host::start(config).await?,
    })
}

impl RunningServer {
    pub fn router(&self) -> Router {
        self.host.router()
    }

    /// Ends the live event streams now instead of at their next check.
    pub async fn begin_closing(&self) {
        self.host.begin_closing().await;
    }

    /// Stops background work, marks the jobs that were running as interrupted (they can be run again) and
    /// closes the database after folding the write-ahead log back into it.
    pub async fn finish(self) {
        self.host.shutdown().await;
    }
}

/// Opens storage in `config.data_dir`, recovers from the previous shutdown
/// and starts the background queues and pollers. The returned tasks are the
/// ones that must be stopped when the environment is detached.
async fn build_state(
    config: &ServerConfig,
    host: environment::HostHandle,
) -> Result<(AppState, Vec<tokio::task::JoinHandle<()>>)> {
    let data_dir = config
        .data_dir
        .clone()
        .context("an environment folder is required to open storage")?;
    let storage = StorageEngine::open(StorageConfig {
        data_dir: data_dir.clone(),
        db_dir: config.db_dir.clone(),
        blob_dir: config.blob_dir.clone(),
        backup_dir: config.backup_dir.clone(),
        master_key: config.secret_key.clone(),
        read_connections: config.db_read_connections,
        vector_index_mb: config.vector_index_mb,
        vector_half_precision: config.vector_half_precision,
        read_cache_mb: config.db_read_cache_mb,
        read_mmap_mb: config.db_read_mmap_mb,
    })
    .await?;

    // Workspace providers join the model catalog (V0.9.78); a provider already linked is left alone.
    match catalog_migration::run(&storage).await {
        Ok(moved) if moved.providers_linked > 0 => tracing::info!(
            connections = moved.connections_made,
            models = moved.models_made,
            providers = moved.providers_linked,
            "Moved workspace AI providers into the model catalog"
        ),
        Ok(_) => {}
        Err(error) => {
            tracing::error!(error = %error, "Workspace AI providers could not be moved into the model catalog")
        }
    }

    cairn_models::refresh_agent_defaults(&storage).await;

    // Jobs a previous process left running will never finish; close them
    // before new work starts so no progress bar spins forever.
    let interrupted = storage
        .fail_all_interrupted_jobs("Interrupted by a server restart.")
        .await?;
    if interrupted > 0 {
        tracing::info!(count = interrupted, "Closed jobs interrupted by the previous shutdown");
    }

    // Settings changed by system administrators override the environment.
    let runtime = Arc::new(SettingsCell::new(
        RuntimeSettings::from_config(config),
        data_dir.clone(),
    ));
    let overrides = storage
        .list_system_settings()
        .await?
        .into_iter()
        .map(|setting| (setting.key, setting.value))
        .collect::<Vec<_>>();
    runtime.load_overrides(&overrides);

    // Only accounts that exist now are promoted; a listed address registered
    // later is not (see `register`).
    let promoted = storage.promote_system_admins(&config.system_admin_emails).await?;
    for email in &config.system_admin_emails {
        if matches!(storage.find_user_by_email(email).await, Ok(None)) {
            tracing::warn!(target: "audit", email = ?email, "REPOMEMO_SYSTEM_ADMIN_EMAILS lists an address with no account. Registering it will not make it a system administrator; grant the role in System › Users once the person has an account.");
        }
    }
    if promoted > 0 {
        tracing::info!(target: "audit", count = promoted, "Promoted accounts listed in REPOMEMO_SYSTEM_ADMIN_EMAILS to system administrators");
        storage
            .record_system_event(
                None,
                "system_admin_granted",
                &format!("Made {promoted} account(s) listed in REPOMEMO_SYSTEM_ADMIN_EMAILS system administrators."),
            )
            .await?;
    }
    if storage.system_admin_count().await? == 0 && storage.count_users().await? > 0 {
        tracing::warn!("This server has no system administrator. List one or more account emails in REPOMEMO_SYSTEM_ADMIN_EMAILS and restart.");
    }

    // Computed once, off the async workers, before the first sign-in needs it.
    tokio::task::spawn_blocking(|| {
        dummy_password_hash();
    })
    .await
    .context("preparing password verification")?;

    let built_in_hosts = config.ai_allowed_hosts.as_deref().is_some_and(|hosts| {
        hosts.len() == repomemo_ai::DEFAULT_ALLOWED_HOSTS.len()
            && repomemo_ai::DEFAULT_ALLOWED_HOSTS
                .iter()
                .all(|host| hosts.iter().any(|listed| listed == host))
    });
    if !repomemo_ai::set_endpoint_policy(repomemo_ai::EndpointPolicy {
        allowed_hosts: config.ai_allowed_hosts.clone(),
        // The built-in list stands for the public OpenRouter and a local Ollama; an operator's own list may name
        // internal services, other ports and gateways with paths of their own.
        public_hostnames_only: built_in_hosts,
        provider_paths_only: built_in_hosts,
    }) {
        tracing::debug!("The AI endpoint policy was already set in this process");
    }
    repomemo_ai::set_agent_default_models(config.cairn_eval_passed_models.clone());
    repomemo_api::set_document_time_limit(config.document_time_limit);
    repomemo_api::set_document_memory_limit_mb(config.document_memory_mb);
    // Readings run in a child process (this program started as a reader), so
    // a parser that hangs, eats memory or crashes costs only that child.
    let reader = if config.document_reader_process {
        match repomemo_api::ReaderProcess::this_program() {
            Ok(process) => Some(process),
            Err(error) => {
                tracing::warn!(error = %error, "Documents are read on a thread: this program could not be found to start as a reader");
                None
            }
        }
    } else {
        None
    };
    repomemo_api::set_reader_process(reader);
    // Git runs on folders other people chose: isolate it from the service
    // account's own configuration (review L8). The configured repository
    // folders, and the ones the operator lists, are the trusted ones.
    if !repomemo_git::harden(repomemo_git::Hardening {
        safe_directories: config
            .repo_roots
            .iter()
            .chain(config.git_safe_directories.iter())
            .map(|folder| folder.to_string_lossy().replace('\\', "/"))
            .collect(),
    }) {
        tracing::debug!("Git was already hardened in this process");
    }
    let repo_policy = if config.repo_roots.is_empty() {
        tracing::info!("Repository links are turned off: set REPOMEMO_REPO_ROOTS to the folders that hold repositories to turn them on");
        RepoLinkPolicy::disabled()
    } else {
        let policy = RepoLinkPolicy::with_allowed_roots(config.repo_roots.clone()).context("REPOMEMO_REPO_ROOTS")?;
        tracing::info!(roots = ?policy.allowed_roots(), "Repository links are restricted to these folders");
        policy
    };

    let remote_git_policy = RemoteGitPolicy::with_allowed_hosts(config.git_allowed_hosts.clone());
    if remote_git_policy.is_enabled() {
        tracing::info!(hosts = ?remote_git_policy.allowed_hosts(), "Remote repository links are restricted to these hosts");
    } else {
        tracing::info!("Remote repository links are turned off: set REPOMEMO_GIT_ALLOWED_HOSTS to the hosts they may use to turn them on");
    }

    // Share the same storage handle with the API core so job and activity
    // observers registered here also fire for writes that happen inside
    // `RepoMemoCore`. Without this the two halves would each hold their own
    // pool and SSE would only see writes the server layer performed directly.
    let (template_catalogue, template_files) = templates::load_catalogue(config.templates_dir.as_deref());
    let core = RepoMemoCore::from_storage(storage.clone())
        .with_template_catalogue(template_catalogue)
        .with_repo_link_policy(repo_policy)
        .with_remote_git_policy(remote_git_policy);
    // The templates the organizations saved are offered from the first request (V0.6.23). One that no longer passes
    // the rules is left out and named in the log; it never stops the server.
    match core.reload_organization_templates().await {
        Ok(problems) => {
            for problem in problems {
                tracing::warn!(source = %problem.source, "An organization template was left out of the catalogue");
            }
        }
        Err(error) => tracing::warn!(error = %error, "Organization templates could not be read at start"),
    }
    runtime.share_background_limit(core.background_ai_budget().limit_handle());
    runtime.share_clone_limits(core.clone_limit_handles());

    let event_bus = WorkspaceEventBus::new();
    storage.set_job_observer(Arc::new(BusJobObserver::new(event_bus.clone())));
    storage.set_activity_observer(Arc::new(BusActivityObserver::new(event_bus.clone())));
    storage.set_account_observer(Arc::new(BusAccountObserver::new(event_bus.clone())));

    let embedding_queue = EmbeddingQueue::start(core.clone(), config.embedding_concurrency);
    let index_queue = IndexQueue::start(core.clone(), embedding_queue.clone(), config.index_concurrency);
    index_queue.resume_pending().await;
    embedding_queue.resume_pending().await;
    let repo_sync = RepoSyncRunner::new(core.clone(), embedding_queue.clone(), runtime.clone());
    repo_sync.resume_all().await;
    cairn_init::close_interrupted(&storage).await;
    let polling = runtime.clone();
    let polling_task = repo_sync.start_polling(move || polling.current().repo_poll_interval);
    let connector_sync = ConnectorRunner::new(core.clone(), embedding_queue.clone(), runtime.clone());
    let connector_polling = runtime.clone();
    let connector_task = connector_sync.start_polling(move || connector_polling.current().repo_poll_interval);
    let outbound = outbound::OutboundService::new(core.clone(), config.outbound_allowed_hosts.clone())?;
    let outbound_task = outbound.start();

    // The previews live under the data folder unless the operator put them on a volume of their own.
    let preview_base = config.preview_root.clone().unwrap_or_else(|| data_dir.clone());
    let converter = match config.soffice.clone() {
        Some(path) => Converter::with_options(
            &preview_base,
            Some(path),
            config.soffice_wrapper.clone(),
            config.office_previews,
        ),
        None => Converter::detect(&preview_base, config.soffice_wrapper.clone(), config.office_previews),
    };
    // Asks LibreOffice for its release when previews are on (and only then); nothing is converted before it answers.
    converter.probe_version().await;
    match converter.status() {
        ConverterStatus::Ready => tracing::info!(
            sandboxed = converter.sandboxed(),
            version = converter.version().unwrap_or_default(),
            "Office previews are on: Office files get layout-accurate previews"
        ),
        ConverterStatus::Refused(problem) => {
            tracing::warn!(%problem, "Office previews are on but LibreOffice is refused: Office files show extracted text and tables")
        }
        ConverterStatus::Off => tracing::info!(
            "LibreOffice found, Office previews are off: set REPOMEMO_OFFICE_PREVIEWS=true to turn them on"
        ),
        ConverterStatus::NotInstalled if converter.requested() => {
            tracing::warn!(
                "Office previews are on but LibreOffice was not found: Office files show extracted text and tables"
            )
        }
        ConverterStatus::NotInstalled | ConverterStatus::Checking => {
            tracing::info!("LibreOffice not found: Office previews show extracted text and tables")
        }
    }
    let instance = Arc::new(InstanceInfo::new(config, &converter));
    let setup = Arc::new(setup::SetupGate::prepare(
        config.setup_wizard,
        config.setup_code.as_deref(),
        &storage.setup_state().await?,
        setup::SetupFacts {
            secret_key_from_env: config.secret_key.is_some(),
            allowed_origins: config
                .allowed_origins
                .iter()
                .filter_map(|origin| origin.to_str().ok().map(str::to_owned))
                .collect(),
            repo_roots: config
                .repo_roots
                .iter()
                .map(|root| root.to_string_lossy().into_owned())
                .collect(),
            git_hosts: config.git_allowed_hosts.clone(),
            ai_hosts_restricted: config.ai_allowed_hosts.is_some(),
            trust_proxy: config.trust_proxy,
            public_url: config.public_url.clone(),
            data_dir: data_dir.clone(),
        },
    ));
    let (mail, mail_task) = mail::MailService::start(
        storage.clone(),
        repomemo_mail::OutboundPolicy {
            allowed_hosts: config.smtp_allowed_hosts.clone(),
            extra_roots: config.smtp_extra_roots.clone(),
        },
        config.public_url.clone(),
    );
    let state = AppState {
        storage,
        core,
        jwt_secret: config.jwt_secret.clone(),
        max_import_bytes: config.max_import_bytes,
        import_jobs: Default::default(),
        load: Arc::new(load::LoadGate::new(
            config.max_in_flight,
            config.max_in_flight_per_account,
        )),
        max_upload_bytes: config.max_upload_bytes as u64,
        upload_gate: Arc::new(tokio::sync::Semaphore::new(
            (config.upload_inflight_bytes / 1024).clamp(1, u32::MAX as u64) as usize,
        )),
        upload_gate_bytes: config.upload_inflight_bytes,
        backup_key: config.backup_key.as_deref().map(Arc::from),
        backup_previous_key: config.backup_previous_key.as_deref().map(Arc::from),
        backup_key_use: Default::default(),
        backup_copy_dir: config.backup_copy_dir.clone(),
        template_files: Arc::new(template_files),
        event_bus,
        index_queue,
        embedding_queue,
        converter,
        repo_sync,
        connector_sync,
        outbound,
        public_publishing: config.public_publishing,
        public_limiter: Arc::new(security::RateLimiter::default()),
        mail,
        runtime,
        guards: Arc::new(Guards::default()),
        derived: Arc::new(derived::DerivedCache::default()),
        instance,
        telemetry: Arc::new(Telemetry::default()),
        maintenance_status: Arc::new(std::sync::Mutex::new(MaintenanceStatus::default())),
        backup_status: Arc::new(std::sync::Mutex::new(backup::BackupStatus::default())),
        setup,
        host,
        closing: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        closing_signal: Arc::new(tokio::sync::Notify::new()),
    };
    let maintenance_task = maintenance::start(state.clone());
    Ok((
        state,
        vec![polling_task, connector_task, outbound_task, maintenance_task, mail_task],
    ))
}

/// Cross-origin rules for the whole application, platform routes included.
fn cors_layer(config: &ServerConfig) -> CorsLayer {
    if config.allowed_origins.is_empty() {
        CorsLayer::new()
    } else {
        CorsLayer::new()
            .allow_origin(AllowOrigin::list(config.allowed_origins.clone()))
            .allow_methods([Method::GET, Method::POST, Method::PUT, Method::PATCH, Method::DELETE])
            .allow_headers([
                header::AUTHORIZATION,
                header::CONTENT_TYPE,
                HeaderName::from_static("x-repomemo-filename"),
                HeaderName::from_static("x-repomemo-folder-id"),
                HeaderName::from_static("x-repomemo-client"),
            ])
            .expose_headers([
                HeaderName::from_static("x-total-count"),
                HeaderName::from_static("x-request-id"),
                HeaderName::from_static("x-repomemo-truncated"),
                HeaderName::from_static("x-repomemo-semantic-search"),
                header::RETRY_AFTER,
            ])
            // The web app's refresh cookie crosses ports of the same site.
            .allow_credentials(true)
    }
}

/// The routes of one attached environment. Cross-origin handling is done by
/// the host in front of it.
/// The body an anonymous caller may send to the sign-in, registration, reset, invitation and setup
/// endpoints (small JSON documents). The upload limit (`REPOMEMO_MAX_UPLOAD_MB`, up to 1 GiB) is
/// for signed-in callers: without this, anyone could make the server hold that much per request.
const PUBLIC_BODY_BYTES: usize = 64 * 1024;
/// The body of every other route, JSON documents. Files are not bound by it: an upload and a new
/// version are streamed to disk and stopped at `REPOMEMO_MAX_UPLOAD_MB` as they arrive, and an
/// import at `REPOMEMO_MAX_IMPORT_MB`; a comment or a search is never that large.
const JSON_BODY_BYTES: usize = 1024 * 1024;

fn routes(state: AppState, config: &ServerConfig) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/health/ready", get(readiness))
        .route("/v1/setup", get(setup::get_status))
        .route(
            "/v1/setup/verify-code",
            post(setup::verify_code).layer(DefaultBodyLimit::max(PUBLIC_BODY_BYTES)),
        )
        .route(
            "/v1/setup/admin",
            post(setup::create_admin).layer(DefaultBodyLimit::max(PUBLIC_BODY_BYTES)),
        )
        .route("/v1/setup/checks", get(setup::checks))
        .route("/v1/setup/complete", post(setup::complete))
        .route(
            "/v1/auth/register",
            post(register).layer(DefaultBodyLimit::max(PUBLIC_BODY_BYTES)),
        )
        .route(
            "/v1/auth/login",
            post(login).layer(DefaultBodyLimit::max(PUBLIC_BODY_BYTES)),
        )
        .route(
            "/v1/auth/refresh",
            post(refresh_session).layer(DefaultBodyLimit::max(PUBLIC_BODY_BYTES)),
        )
        .route(
            "/v1/auth/logout",
            post(logout).layer(DefaultBodyLimit::max(PUBLIC_BODY_BYTES)),
        )
        .route("/v1/auth/logout-all", post(logout_everywhere))
        .route("/v1/auth/sessions", get(auth::list_sessions))
        .route("/v1/auth/sessions/{session_id}/end", post(auth::end_session))
        .route("/v1/auth/identity", get(identity::public_provider))
        .route("/v1/auth/identity/start", post(identity::start))
        .route("/v1/profile/mfa", get(mfa::status))
        .route("/v1/profile/mfa/start", post(mfa::start))
        .route("/v1/profile/mfa/confirm", post(mfa::confirm))
        .route("/v1/profile/mfa/disable", post(mfa::disable))
        .route("/v1/profile/mfa/recovery-codes", post(mfa::regenerate_codes))
        .route("/v1/system/users/{user_id}/mfa-reset", post(mfa::admin_reset))
        .route("/v1/auth/identity/callback", get(identity::callback))
        .route(
            "/v1/auth/identity/backchannel-logout",
            post(identity::backchannel_logout).layer(DefaultBodyLimit::max(PUBLIC_BODY_BYTES)),
        )
        .route("/v1/auth/identity/complete", post(identity::complete))
        .route("/v1/profile/identity", get(identity::links).post(identity::start_link))
        .route("/v1/system/identity/groups/preview", post(identity::preview_groups))
        .route(
            "/v1/system/identity",
            get(identity::get_provider).put(identity::save_provider),
        )
        .route("/v1/system/identity/check", post(identity::check_provider))
        .route(
            "/v1/auth/forgot-password",
            post(access::forgot_password).layer(DefaultBodyLimit::max(PUBLIC_BODY_BYTES)),
        )
        .route(
            "/v1/auth/verify-email",
            post(verification::verify_email).layer(DefaultBodyLimit::max(PUBLIC_BODY_BYTES)),
        )
        .route("/v1/profile/email/verify", post(verification::resend))
        .route("/v1/profile/email", put(verification::change_email))
        .route(
            "/v1/auth/password-reset/preview",
            post(access::preview_password_reset).layer(DefaultBodyLimit::max(PUBLIC_BODY_BYTES)),
        )
        .route(
            "/v1/auth/password-reset",
            post(access::complete_password_reset).layer(DefaultBodyLimit::max(PUBLIC_BODY_BYTES)),
        )
        .route(
            "/v1/invitations/preview",
            post(access::preview_invitation).layer(DefaultBodyLimit::max(PUBLIC_BODY_BYTES)),
        )
        .route(
            "/v1/invitations/accept",
            post(access::accept_invitation).layer(DefaultBodyLimit::max(PUBLIC_BODY_BYTES)),
        )
        .route("/v1/invitations/{invitation_id}", delete(access::revoke_invitation))
        .route(
            "/v1/profile/tokens",
            get(access::list_tokens).post(access::create_token),
        )
        .route("/v1/profile/tokens/{token_id}", delete(access::revoke_token))
        .route(
            "/v1/profile/tokens/{token_id}/workspaces",
            put(access::set_token_workspaces),
        )
        .route("/v1/system/tokens", get(access::token_inventory))
        .route("/v1/system/tokens/{token_id}", delete(access::admin_revoke_token))
        .route("/v1/system/overview", get(system::overview))
        .route("/v1/system/usage", get(system::usage))
        .route("/v1/system/users", get(system::list_users))
        .route("/v1/system/users/{user_id}/system-admin", put(system::set_system_admin))
        .route("/v1/system/users/{user_id}/app-admin", put(system::set_app_admin))
        .route("/v1/system/users/{user_id}/cairn-admin", put(system::set_cairn_admin))
        .route("/v1/cairn/admin", get(cairn_admin::admin_view))
        .route("/v1/cairn/admin/budgets", put(cairn_admin::update_budgets))
        .route("/v1/cairn/tools", get(cairn_tools::list_tools))
        .route("/v1/cairn/inbox", get(agent_proposals::inbox_summary))
        .route("/v1/cairn/chats", get(agent::list_my_chats))
        .route(
            "/v1/workspaces/{workspace_id}/cairn/brief",
            get(cairn_brief::get_brief),
        )
        .route(
            "/v1/workspaces/{workspace_id}/cairn/brief/prepare",
            post(cairn_brief::prepare_brief),
        )
        .route(
            "/v1/workspaces/{workspace_id}/cairn/brief/sections/{key}",
            put(cairn_brief::edit_section),
        )
        .route(
            "/v1/workspaces/{workspace_id}/cairn/brief/approve",
            post(cairn_brief::approve_brief),
        )
        .route(
            "/v1/workspaces/{workspace_id}/cairn/brief/reject",
            post(cairn_brief::reject_brief),
        )
        .route(
            "/v1/profile/cairn",
            get(cairn_preferences::get_preferences).put(cairn_preferences::save_preferences),
        )
        .route("/v1/cairn/admin/usage", get(cairn_admin::usage))
        .route("/v1/cairn/admin/history", get(cairn_admin::history))
        .route("/v1/cairn/admin/memory", get(cairn_admin::memory_overview))
        .route("/v1/cairn/admin/setup", get(cairn_admin::setup_overview))
        .route("/v1/cairn/admin/routines", get(cairn_admin::routines_overview))
        .route(
            "/v1/cairn/admin/routines/{routine_id}/pause",
            post(cairn_admin::pause_routine),
        )
        .route(
            "/v1/cairn/admin/routines/{routine_id}/resume",
            post(cairn_admin::resume_routine),
        )
        .route(
            "/v1/cairn/connections",
            get(cairn_connections::list_connections).post(cairn_connections::create_connection),
        )
        .route(
            "/v1/cairn/connections/{connection_id}",
            put(cairn_connections::update_connection).delete(cairn_connections::delete_connection),
        )
        .route(
            "/v1/cairn/connections/{connection_id}/test",
            post(cairn_connections::test_connection),
        )
        .route(
            "/v1/cairn/connections/{connection_id}/acknowledgement",
            put(cairn_connections::set_acknowledgement),
        )
        .route(
            "/v1/cairn/connections/{connection_id}/available-models",
            get(cairn_models::available_models),
        )
        .route(
            "/v1/cairn/models",
            get(cairn_models::list_models).post(cairn_models::add_model),
        )
        .route(
            "/v1/cairn/models/{model_id}",
            put(cairn_models::change_model).delete(cairn_models::delete_model),
        )
        .route("/v1/cairn/models/{model_id}/test", post(cairn_models::test_model))
        .route(
            "/v1/cairn/models/{model_id}/evaluation",
            put(cairn_models::attach_evaluation),
        )
        .route(
            "/v1/system/users/{user_id}/sessions/end",
            post(system::end_user_sessions),
        )
        .route("/v1/system/users/{user_id}/unlock", post(system::unlock_user))
        .route("/v1/system/users/{user_id}/deactivate", post(system::deactivate_user))
        .route(
            "/v1/system/users/{user_id}/offboarding",
            get(system::offboarding_preview),
        )
        .route("/v1/system/users/{user_id}/offboard", post(system::offboard_user))
        .route("/v1/system/users/{user_id}/reactivate", post(system::reactivate_user))
        .route("/v1/system/users/{user_id}/anonymize", post(system::anonymize_user))
        .route(
            "/v1/system/users/{user_id}/password-reset",
            post(access::issue_password_reset),
        )
        .route(
            "/v1/system/settings",
            get(system::get_settings).put(system::update_settings),
        )
        .route("/v1/system/settings/{key}", delete(system::reset_setting))
        .route("/v1/system/environment/detach", post(system::detach_environment))
        .route("/v1/system/logs", get(system::logs))
        .route("/v1/system/logs/files", get(system::log_files))
        .route("/v1/system/logs/files/{day}", get(system::download_log_file))
        .route("/v1/system/audit", get(system::audit_events))
        .route("/v1/system/audit/export", get(audit_export::export_audit))
        .route("/v1/system/audit/verify", get(audit_export::verify_audit))
        .route("/v1/system/jobs", get(system::jobs))
        .route("/v1/system/maintenance", get(system::get_maintenance))
        .route("/v1/system/maintenance/run", post(system::run_maintenance))
        .route("/v1/system/backups", get(backup::list).post(backup::create))
        .route("/v1/system/backups/copy", post(backup::copy_now))
        .route("/v1/system/backups/{name}", delete(backup::delete))
        .route("/v1/system/backups/{name}/restore", post(backup::restore))
        .route("/v1/system/backups/{name}/reseal", post(backup::reseal))
        .route("/v1/system/metrics", get(system::metrics))
        .route("/v1/system/mail", get(mail::get_mail).put(mail::put_mail))
        .route("/v1/system/mail/outbox", get(mail::list_outbox))
        .route("/v1/system/mail/test", post(mail::test_mail))
        .route(
            "/v1/system/console",
            get(system::console::welcome).post(system::console::run),
        )
        .route("/v1/session", get(session))
        .route("/v1/profile", get(get_profile).put(update_profile))
        .route("/v1/profile/password", post(change_profile_password))
        .route(
            "/v1/profile/notification-preferences",
            get(profile::get_notification_preferences).put(profile::set_notification_preference),
        )
        .route("/v1/profile/tasks", get(list_profile_tasks))
        .route("/v1/profile/work", get(my_work::my_work))
        .merge(avatars::routes())
        .route("/v1/notifications", get(list_notifications))
        .route("/v1/notifications/read-all", post(mark_all_notifications_read))
        .route("/v1/notifications/{notification_id}/read", post(mark_notification_read))
        .route("/v1/organizations", get(list_organizations).post(create_organization))
        .route("/v1/organizations/{organization_id}", put(update_organization))
        .route(
            "/v1/organizations/{organization_id}/cairn",
            get(organization_cairn::get_settings).put(organization_cairn::update_settings),
        )
        .route(
            "/v1/organizations/{organization_id}/cairn/retention-preview",
            post(organization_cairn::retention_preview),
        )
        .route(
            "/v1/organizations/{organization_id}/cairn/models",
            get(organization_cairn::list_models),
        )
        .route(
            "/v1/organizations/{organization_id}/cairn/abilities",
            get(cairn_abilities::list_organization).post(cairn_abilities::create_organization),
        )
        .route(
            "/v1/workspaces/{workspace_id}/cairn/abilities",
            get(cairn_abilities::list_workspace).post(cairn_abilities::create_workspace),
        )
        .route(
            "/v1/workspaces/{workspace_id}/cairn/abilities/organization",
            get(cairn_abilities::list_for_workspace),
        )
        .route(
            "/v1/workspaces/{workspace_id}/cairn/abilities/organization/{ability_id}",
            put(cairn_abilities::set_for_workspace),
        )
        .route(
            "/v1/workspaces/{workspace_id}/cairn/playbooks",
            get(cairn_abilities::list_playbooks),
        )
        .route(
            "/v1/workspaces/{workspace_id}/cairn/playbooks/{artifact_id}/ability",
            post(cairn_abilities::ability_from_playbook),
        )
        .route(
            "/v1/cairn/abilities/{ability_id}",
            put(cairn_abilities::publish).delete(cairn_abilities::remove),
        )
        .route(
            "/v1/cairn/abilities/{ability_id}/enabled",
            put(cairn_abilities::set_enabled),
        )
        .route(
            "/v1/cairn/abilities/{ability_id}/versions",
            get(cairn_abilities::versions),
        )
        .route(
            "/v1/workspaces/{workspace_id}/cairn",
            get(workspace_cairn::get_settings).put(workspace_cairn::update_settings),
        )
        .route(
            "/v1/workspaces/{workspace_id}/cairn/models/{purpose}",
            put(workspace_cairn::choose_model),
        )
        .route(
            "/v1/organizations/{organization_id}/overview",
            get(organization_overview),
        )
        .route(
            "/v1/organizations/{organization_id}/members",
            get(list_organization_members).put(upsert_organization_member),
        )
        .route(
            "/v1/organizations/{organization_id}/invitations",
            get(access::list_organization_invitations).post(access::create_organization_invitation),
        )
        .route(
            "/v1/organizations/{organization_id}/members/{user_id}",
            delete(remove_organization_member),
        )
        .route("/v1/dashboard", get(dashboard))
        .route("/v1/workspaces", get(list_workspaces).post(create_workspace))
        .route(
            "/v1/workspaces/{workspace_id}",
            put(update_workspace).delete(delete_workspace),
        )
        .route("/v1/workspaces/{workspace_id}/icon", put(update_workspace_icon))
        .route("/v1/workspaces/{workspace_id}/color", put(update_workspace_color))
        .route(
            "/v1/organizations/{organization_id}/templates",
            get(organization_templates::list_organization_templates)
                .put(organization_templates::save_organization_template),
        )
        .route(
            "/v1/organizations/{organization_id}/templates/{template_id}/versions",
            get(organization_templates::organization_template_versions),
        )
        .route("/v1/templates", get(templates::list_templates))
        .route("/v1/templates/{template_id}", get(templates::template_detail))
        .route(
            "/v1/workspaces/{workspace_id}/template",
            get(templates::workspace_template).put(templates::update_workspace_template),
        )
        .route(
            "/v1/workspaces/{workspace_id}/template/file",
            get(templates::export_workspace_template),
        )
        .route("/v1/workspaces/{workspace_id}/overview", get(workspace_overview))
        .route("/v1/workspaces/{workspace_id}/metrics", get(workspace_metrics))
        .route(
            "/v1/workspaces/{workspace_id}/capabilities",
            get(workspace_capabilities),
        )
        .route(
            "/v1/workspaces/{workspace_id}/ai-overview",
            post(generate_workspace_ai_overview),
        )
        .route("/v1/workspaces/{workspace_id}/ask", post(ask_workspace))
        .route(
            "/v1/workspaces/{workspace_id}/knowledge-map",
            get(workspace_knowledge_map),
        )
        .route(
            "/v1/workspaces/{workspace_id}/mention-suggestions",
            get(suggest_mentions),
        )
        .route("/v1/workspaces/{workspace_id}/review", get(review::review_queue))
        .route(
            "/v1/workspaces/{workspace_id}/onboarding",
            get(onboarding::get_onboarding).put(onboarding::set_onboarding_dismissed),
        )
        .route(
            "/v1/workspaces/{workspace_id}/search-feedback",
            get(search_feedback::list_search_feedback).post(search_feedback::submit_search_feedback),
        )
        .route(
            "/v1/workspaces/{workspace_id}/search-feedback/{feedback_id}/resolve",
            post(search_feedback::resolve_search_feedback),
        )
        .route("/v1/workspaces/{workspace_id}/trash", get(trash::list_trash))
        .route(
            "/v1/workspaces/{workspace_id}/trash/{trash_id}",
            delete(trash::purge_trash_item),
        )
        .route(
            "/v1/workspaces/{workspace_id}/trash/{trash_id}/restore",
            post(trash::restore_trash_item),
        )
        .route(
            "/v1/workspaces/{workspace_id}/review-assignment",
            get(review_ownership::get_assignment).put(review_ownership::assign),
        )
        .route(
            "/v1/workspaces/{workspace_id}/review-assignment/complete",
            post(review_ownership::complete),
        )
        .route(
            "/v1/workspaces/{workspace_id}/review/snoozes",
            put(review::snooze_review_item).delete(review::bring_back_review_item),
        )
        .route(
            "/v1/workspaces/{workspace_id}/export",
            get(workspace_export::export_workspace),
        )
        .route("/v1/workspaces/{workspace_id}/health", get(health::workspace_health))
        .route(
            "/v1/workspaces/{workspace_id}/health/actions",
            post(health::apply_health_action),
        )
        .route(
            "/v1/workspaces/{workspace_id}/agent/capabilities",
            get(agent::list_agent_capabilities),
        )
        .route(
            "/v1/workspaces/{workspace_id}/agent/messages",
            post(agent::send_agent_message),
        )
        .route(
            "/v1/workspaces/{workspace_id}/agent/attachments",
            post(agent::attach_agent_file),
        )
        .route(
            "/v1/workspaces/{workspace_id}/agent/conversations",
            get(agent::list_agent_conversations),
        )
        .route(
            "/v1/workspaces/{workspace_id}/agent/runs",
            post(agent_live::start_agent_run),
        )
        .route(
            "/v1/workspaces/{workspace_id}/agent/upkeep",
            get(agent_upkeep::get_upkeep).put(agent_upkeep::set_upkeep),
        )
        .route(
            "/v1/workspaces/{workspace_id}/agent/upkeep/findings/{finding_id}/resolve",
            post(agent_upkeep::resolve_upkeep_finding),
        )
        .route(
            "/v1/agent/conversations/{conversation_id}/share",
            post(agent_shares::share_agent_conversation).delete(agent_shares::unshare_agent_conversation),
        )
        .route(
            "/v1/workspaces/{workspace_id}/agent/shared-conversations",
            get(agent_shares::list_shared_agent_conversations),
        )
        .route(
            "/v1/workspaces/{workspace_id}/agent/shared-conversations/{conversation_id}",
            get(agent_shares::get_shared_agent_conversation),
        )
        .route(
            "/v1/workspaces/{workspace_id}/agent/shared-conversations/{conversation_id}/continue",
            post(agent_shares::continue_shared_agent_conversation),
        )
        .route(
            "/v1/workspaces/{workspace_id}/agent/routines",
            get(agent_routines::list_routines).post(agent_routines::create_routine),
        )
        .route(
            "/v1/workspaces/{workspace_id}/agent/routines/{routine_id}",
            delete(agent_routines::delete_routine),
        )
        .route(
            "/v1/workspaces/{workspace_id}/agent/routines/{routine_id}/pause",
            post(agent_routines::pause_routine),
        )
        .route(
            "/v1/workspaces/{workspace_id}/agent/routines/{routine_id}/resume",
            post(agent_routines::resume_routine),
        )
        .route(
            "/v1/workspaces/{workspace_id}/agent/routines/{routine_id}/run",
            post(agent_routines::run_routine_now),
        )
        .route(
            "/v1/agent/personal-memory",
            get(agent_memory::get_personal_memory)
                .post(agent_memory::add_personal_memory)
                .delete(agent_memory::delete_all_personal_memory),
        )
        .route(
            "/v1/agent/personal-memory/export",
            get(agent_memory::export_personal_memory),
        )
        .route(
            "/v1/agent/personal-memory/settings",
            put(agent_memory::set_personal_memory_enabled),
        )
        .route(
            "/v1/agent/personal-memory/{entry_id}",
            put(agent_memory::update_personal_memory).delete(agent_memory::delete_personal_memory),
        )
        .route("/v1/agent/runs/{run_id}/events", get(agent_live::agent_run_events))
        .route("/v1/agent/runs/{run_id}/cancel", post(agent_live::cancel_agent_run))
        .route("/v1/agent/turns/{turn_id}/run", get(agent::get_agent_turn_run))
        .route(
            "/v1/agent/turns/{turn_id}/playbook",
            post(agent_proposals::offer_agent_playbook),
        )
        .route(
            "/v1/agent/turns/{turn_id}/changeset/confirm",
            post(agent_proposals::confirm_agent_changeset),
        )
        .route(
            "/v1/agent/turns/{turn_id}/changeset/dismiss",
            post(agent_proposals::dismiss_agent_changeset),
        )
        .route(
            "/v1/agent/turns/{turn_id}/proposals/{proposal_id}/confirm",
            post(agent_proposals::confirm_agent_proposal),
        )
        .route(
            "/v1/agent/turns/{turn_id}/proposals/{proposal_id}/dismiss",
            post(agent_proposals::dismiss_agent_proposal),
        )
        .route(
            "/v1/agent/conversations/{conversation_id}",
            get(agent::get_agent_conversation)
                .put(agent::rename_agent_conversation)
                .delete(agent::delete_agent_conversation),
        )
        .route(
            "/v1/workspaces/{workspace_id}/ai-providers",
            get(list_workspace_ai_providers).put(save_workspace_ai_provider),
        )
        .route(
            "/v1/workspaces/{workspace_id}/ai-policy",
            get(ai_access::get_ai_policy).put(ai_access::update_ai_policy),
        )
        .route(
            "/v1/workspaces/{workspace_id}/ai-providers/{provider_id}/test",
            post(test_workspace_ai_provider),
        )
        .route("/v1/workspaces/{workspace_id}/activity", get(list_workspace_activity))
        .route(
            "/v1/workspaces/{workspace_id}/activity/calendar",
            get(workspace_activity_calendar),
        )
        .route(
            "/v1/workspaces/{workspace_id}/tasks",
            get(list_collaboration_tasks).post(create_collaboration_task),
        )
        .route(
            "/v1/workspaces/{workspace_id}/projects",
            get(projects::list_projects).post(projects::create_project),
        )
        .route(
            "/v1/projects/{project_id}",
            get(projects::get_project).put(projects::update_project),
        )
        .route("/v1/projects/{project_id}/brief", get(projects::get_project_brief))
        .route(
            "/v1/projects/{project_id}/references",
            post(projects::add_project_reference),
        )
        .route(
            "/v1/projects/{project_id}/references/{reference_id}",
            delete(projects::remove_project_reference),
        )
        .route(
            "/v1/workspaces/{workspace_id}/projects/citing",
            get(projects::list_projects_citing),
        )
        .route("/v1/projects/{project_id}/archive", post(projects::archive_project))
        .route("/v1/projects/{project_id}/restore", post(projects::restore_project))
        .route(
            "/v1/projects/{project_id}/updates",
            get(project_updates::list_project_updates).post(project_updates::publish_project_update),
        )
        .route(
            "/v1/projects/{project_id}/update-draft",
            get(project_updates::get_project_update_draft),
        )
        .route(
            "/v1/project-updates/{update_id}",
            get(project_updates::get_project_update),
        )
        .route(
            "/v1/project-updates/{update_id}/retract",
            post(project_updates::retract_project_update),
        )
        .route(
            "/v1/projects/{project_id}/milestones",
            get(milestones::list_milestones).post(milestones::create_milestone),
        )
        .route(
            "/v1/milestones/{milestone_id}",
            get(milestones::get_milestone)
                .put(milestones::update_milestone)
                .delete(milestones::delete_milestone),
        )
        .route(
            "/v1/milestones/{milestone_id}/complete",
            post(milestones::complete_milestone),
        )
        .route(
            "/v1/milestones/{milestone_id}/reopen",
            post(milestones::reopen_milestone),
        )
        .route(
            "/v1/tasks/{task_id}/comments",
            get(task_discussion::list_task_comments).post(task_discussion::add_task_comment),
        )
        .route(
            "/v1/task-comments/{comment_id}",
            put(task_discussion::update_task_comment).delete(task_discussion::delete_task_comment),
        )
        .route(
            "/v1/tasks/{task_id}/references",
            get(task_references::list_task_references).post(task_references::add_task_reference),
        )
        .route(
            "/v1/tasks/{task_id}/references/{reference_id}",
            delete(task_references::remove_task_reference),
        )
        .route("/v1/tasks/{task_id}/children", get(task_hierarchy::list_child_tasks))
        .route(
            "/v1/workspaces/{workspace_id}/task-list",
            get(task_list::list_task_page),
        )
        .route(
            "/v1/workspaces/{workspace_id}/task-board",
            get(task_list::get_task_board),
        )
        .route("/v1/tasks/{task_id}/move", post(task_list::move_task))
        .route(
            "/v1/workspaces/{workspace_id}/tasks/export.csv",
            get(task_csv::export_tasks_csv),
        )
        .route(
            "/v1/workspaces/{workspace_id}/tasks/import",
            post(task_csv::import_tasks_csv),
        )
        .route(
            "/v1/workspaces/{workspace_id}/recurring-tasks",
            get(recurring::list_recurring_tasks).post(recurring::create_recurring_task),
        )
        .route(
            "/v1/recurring-tasks/{recurring_id}",
            get(recurring::get_recurring_task).put(recurring::update_recurring_task),
        )
        .route(
            "/v1/recurring-tasks/{recurring_id}/pause",
            post(recurring::pause_recurring_task),
        )
        .route(
            "/v1/recurring-tasks/{recurring_id}/resume",
            post(recurring::resume_recurring_task),
        )
        .route(
            "/v1/recurring-tasks/{recurring_id}/stop",
            post(recurring::stop_recurring_task),
        )
        .route(
            "/v1/workspaces/{workspace_id}/tasks/bulk",
            post(task_bulk::bulk_update_tasks),
        )
        .route(
            "/v1/workspaces/{workspace_id}/tasks/citing",
            get(task_references::list_tasks_citing),
        )
        .route(
            "/v1/workspaces/{workspace_id}/task-views",
            get(task_list::list_task_views).post(task_list::create_task_view),
        )
        .route(
            "/v1/task-views/{view_id}",
            put(task_list::update_task_view).delete(task_list::delete_task_view),
        )
        .route(
            "/v1/task-views/{view_id}/sharing",
            put(task_list::set_task_view_sharing),
        )
        .route("/v1/workspaces/{workspace_id}/workflow", get(workflow::get_workflow))
        .route(
            "/v1/workspaces/{workspace_id}/workflow/states",
            post(workflow::create_workflow_state),
        )
        .route(
            "/v1/workflow-states/{state_id}",
            put(workflow::update_workflow_state).delete(workflow::delete_workflow_state),
        )
        .route(
            "/v1/workspaces/{workspace_id}/task-labels",
            get(task_labels::list_task_labels).post(task_labels::create_task_label),
        )
        .route(
            "/v1/task-labels/{label_id}",
            put(task_labels::update_task_label).delete(task_labels::delete_task_label),
        )
        .route("/v1/task-labels/{label_id}/merge", post(task_labels::merge_task_labels))
        .route("/v1/tasks/{task_id}/labels", put(task_labels::set_task_labels))
        .route(
            "/v1/tasks/{task_id}/dependencies",
            get(task_dependencies::list_task_dependencies).post(task_dependencies::add_task_dependency),
        )
        .route(
            "/v1/task-dependencies/{dependency_id}",
            delete(task_dependencies::remove_task_dependency),
        )
        .route(
            "/v1/tasks/{task_id}/watch",
            get(task_discussion::get_task_watch).put(task_discussion::set_task_watch),
        )
        .route("/v1/workspaces/{workspace_id}/tasks/{task_ref}", get(get_task_detail))
        .route(
            "/v1/workspaces/{workspace_id}/saved-searches",
            get(list_saved_searches).post(create_saved_search),
        )
        .route(
            "/v1/tasks/{task_id}",
            get(get_collaboration_task)
                .put(update_collaboration_task)
                .delete(delete_collaboration_task),
        )
        .route(
            "/v1/tasks/{task_id}/checklist",
            get(list_task_checklist).post(create_task_checklist_item),
        )
        .route(
            "/v1/task-checklist/{item_id}",
            put(toggle_task_checklist_item).delete(delete_task_checklist_item),
        )
        .route("/v1/saved-searches/{search_id}", delete(delete_saved_search))
        .route("/v1/saved-searches/{search_id}/sharing", put(set_saved_search_sharing))
        .route(
            "/v1/workspaces/{workspace_id}/members",
            get(list_workspace_members).put(upsert_workspace_member),
        )
        .route(
            "/v1/workspaces/{workspace_id}/invitations",
            get(access::list_workspace_invitations).post(access::create_workspace_invitation),
        )
        .route(
            "/v1/workspaces/{workspace_id}/members/{user_id}",
            delete(remove_workspace_member),
        )
        .route("/v1/workspaces/{workspace_id}/artifacts", get(list_artifacts))
        .route(
            "/v1/workspaces/{workspace_id}/folders",
            get(list_folders).post(create_folder),
        )
        .route(
            "/v1/workspaces/{workspace_id}/folders/{folder_id}",
            axum::routing::patch(rename_folder).delete(delete_folder),
        )
        .route("/v1/artifacts/{artifact_id}/folder", put(move_artifact))
        .route("/v1/artifacts/{artifact_id}/at/{commit}", get(get_artifact_at_commit))
        .route("/v1/artifacts/{artifact_id}/mentions", get(get_artifact_mentions))
        .route("/v1/artifacts/{artifact_id}/file", get(download_artifact_file))
        .route(
            "/v1/artifacts/{artifact_id}/document-preview",
            get(artifact_document_preview),
        )
        .route(
            "/v1/artifacts/{artifact_id}/rendered-preview/status",
            get(rendered_preview_status),
        )
        .route(
            "/v1/artifacts/{artifact_id}/rendered-preview",
            get(rendered_preview_pdf),
        )
        .route("/v1/artifacts/{artifact_id}/open-link", post(create_file_link))
        .route("/v1/shared-files/{token}/{filename}", get(shared_file_by_link))
        .route(
            "/v1/workspaces/{workspace_id}/artifacts/index-failures",
            get(list_artifact_index_failures),
        )
        .route("/v1/workspaces/{workspace_id}/artifacts/query", post(query_artifacts))
        .route(
            "/v1/workspaces/{workspace_id}/artifacts/text",
            post(create_text_artifact),
        )
        .route("/v1/workspaces/{workspace_id}/artifacts/upload", post(upload_artifact))
        .route(
            "/v1/artifacts/{artifact_id}",
            get(get_artifact).put(update_artifact).delete(delete_artifact),
        )
        .route("/v1/artifacts/{artifact_id}/chunks", get(list_artifact_chunks))
        .route(
            "/v1/artifacts/{artifact_id}/comments",
            get(list_artifact_comments).post(create_artifact_comment),
        )
        .route(
            "/v1/artifacts/{artifact_id}/lifecycle",
            get(get_artifact_lifecycle).put(update_artifact_lifecycle),
        )
        .route(
            "/v1/artifacts/{artifact_id}/lifecycle/history",
            get(list_artifact_lifecycle_events),
        )
        .route(
            "/v1/comments/{comment_id}",
            put(update_artifact_comment).delete(delete_artifact_comment),
        )
        .route("/v1/artifacts/{artifact_id}/index", post(index_artifact))
        .route(
            "/v1/workspaces/{workspace_id}/repositories",
            get(repositories::list_repositories).post(repositories::connect_repository),
        )
        .route(
            "/v1/workspaces/{workspace_id}/repositories/check",
            post(repositories::check_repository),
        )
        .route(
            "/v1/repositories/{source_id}",
            get(repositories::get_repository)
                .put(repositories::update_repository)
                .delete(repositories::delete_repository),
        )
        .route(
            "/v1/workspaces/{workspace_id}/connectors",
            get(connectors::list_connectors).post(connectors::connect_connector),
        )
        .route(
            "/v1/workspaces/{workspace_id}/connectors/check",
            post(connectors::check_connector),
        )
        .route(
            "/v1/connectors/{source_id}",
            get(connectors::get_connector).delete(connectors::delete_connector),
        )
        .route("/v1/connectors/{source_id}/sync", post(connectors::sync_connector))
        .route("/v1/connectors/{source_id}/token", put(connectors::set_connector_token))
        .route(
            "/v1/connectors/{source_id}/release",
            post(connectors::release_connector),
        )
        .route(
            "/v1/workspaces/{workspace_id}/outbound-endpoints",
            get(outbound::list_endpoints).post(outbound::create_endpoint),
        )
        .route(
            "/v1/outbound-endpoints/{endpoint_id}",
            put(outbound::update_endpoint).delete(outbound::delete_endpoint),
        )
        .route(
            "/v1/outbound-endpoints/{endpoint_id}/secret",
            post(outbound::rotate_secret),
        )
        .route(
            "/v1/outbound-endpoints/{endpoint_id}/deliveries",
            get(outbound::list_deliveries),
        )
        .route(
            "/v1/outbound-endpoints/{endpoint_id}/test",
            post(outbound::test_endpoint),
        )
        .route(
            "/v1/workspaces/{workspace_id}/chat-destinations",
            get(chat::list_destinations).post(chat::create_destination),
        )
        .route(
            "/v1/chat-destinations/{id}",
            put(chat::update_destination).delete(chat::delete_destination),
        )
        .route("/v1/chat-destinations/{id}/test", post(chat::test_destination))
        .route("/v1/chat-destinations/{id}/digest", post(chat::send_digest_now))
        .route(
            "/v1/workspaces/{workspace_id}/imports/confluence",
            post(confluence_import::import_confluence).layer(DefaultBodyLimit::max(directory_import::body_limit())),
        )
        .route(
            "/v1/workspaces/{workspace_id}/imports/directory",
            post(directory_import::import_directory).layer(DefaultBodyLimit::max(directory_import::body_limit())),
        )
        .route("/v1/workspaces/{workspace_id}/ai-usage", get(ai_admin::get_ai_usage))
        .route("/v1/workspaces/{workspace_id}/ai-limit", put(ai_admin::set_ai_limit))
        .route(
            "/v1/artifacts/{artifact_id}/publication-preview",
            post(publications::preview),
        )
        .route("/v1/artifacts/{artifact_id}/publication", post(publications::publish))
        .route(
            "/v1/publications/{id}/public-preview",
            get(publications::public_preview),
        )
        .route("/v1/publications/{id}/withdraw", post(publications::withdraw))
        .route("/v1/publications/{id}/republish", post(publications::republish))
        .route("/public", get(public_site::index))
        .route("/public/p/{slug}", get(public_site::read))
        .route("/public/search", get(public_site::search))
        .route("/v1/workspaces/{workspace_id}/publications", get(publications::list))
        .route(
            "/v1/artifacts/{artifact_id}/follow-ups",
            get(follow_ups::list_follow_ups),
        )
        .route(
            "/v1/artifacts/{artifact_id}/follow-up",
            post(follow_ups::create_follow_up),
        )
        .route("/v1/repositories/{source_id}/sync", post(repositories::sync_repository))
        .route(
            "/v1/repositories/{source_id}/token",
            put(repositories::set_repository_token).delete(repositories::clear_repository_token),
        )
        .route(
            "/v1/repositories/{source_id}/deploy-key",
            put(repositories::set_repository_deploy_key),
        )
        .route(
            "/v1/repositories/{source_id}/webhook",
            post(webhooks::create_repository_webhook).delete(webhooks::delete_repository_webhook),
        )
        .route(
            "/v1/repositories/{source_id}/webhook/deliveries",
            get(webhooks::list_repository_webhook_deliveries),
        )
        .route(
            "/v1/repositories/{source_id}/webhook/deliveries/{delivery_id}/resend",
            post(webhooks::resend_repository_webhook_delivery),
        )
        .route(
            "/v1/connectors/{source_id}/webhook/deliveries",
            get(webhooks::list_connector_webhook_deliveries),
        )
        .route(
            "/v1/connectors/{source_id}/webhook/deliveries/{delivery_id}/resend",
            post(webhooks::resend_connector_webhook_delivery),
        )
        .route(
            "/v1/webhooks/repositories/{source_id}",
            post(webhooks::receive_repository_webhook).layer(DefaultBodyLimit::max(webhooks::MAX_BODY_BYTES)),
        )
        .route(
            "/v1/connectors/{source_id}/webhook",
            post(webhooks::create_connector_webhook).delete(webhooks::delete_connector_webhook),
        )
        .route(
            "/v1/webhooks/connectors/{source_id}",
            post(webhooks::receive_connector_webhook).layer(DefaultBodyLimit::max(webhooks::MAX_BODY_BYTES)),
        )
        .route(
            "/v1/repositories/{source_id}/files",
            get(repositories::list_repository_files),
        )
        .route(
            "/v1/repositories/{source_id}/detail",
            get(repositories::get_repository_detail),
        )
        .route(
            "/v1/repositories/{source_id}/summary",
            post(repositories::summarize_repository),
        )
        .route("/v1/workspaces/{workspace_id}/index", post(index_workspace))
        .route("/v1/workspaces/{workspace_id}/jobs", get(list_workspace_jobs))
        .route("/v1/jobs/{job_id}", get(get_job))
        .route("/v1/jobs/{job_id}/cancel", post(cancel_job))
        .route(
            "/v1/workspaces/{workspace_id}/retrieval-facets",
            get(get_retrieval_facets),
        )
        .route("/v1/search", post(search_all_workspaces))
        .route("/v1/mcp", post(mcp::mcp))
        .route("/v1/workspaces/{workspace_id}/search", post(search_workspace))
        .route("/v1/workspaces/{workspace_id}/artifacts/bulk", post(bulk_artifacts))
        .route(
            "/v1/workspaces/{workspace_id}/folders/{folder_id}/move-preview",
            get(preview_folder_move),
        )
        .route(
            "/v1/workspaces/{workspace_id}/folders/{folder_id}/move",
            post(move_folder),
        )
        .route(
            "/v1/artifacts/{artifact_id}/versions",
            get(list_artifact_versions).post(upload_artifact_version),
        )
        .route(
            "/v1/artifacts/{artifact_id}/versions/{version}",
            get(get_artifact_version_text),
        )
        .route(
            "/v1/artifacts/{artifact_id}/versions/{version}/restore",
            post(restore_artifact_version),
        )
        .route("/v1/artifacts/{artifact_id}/code-owners", get(get_artifact_code_owners))
        .route(
            "/v1/artifacts/{artifact_id}/review-requests",
            post(request_artifact_review),
        )
        .route("/v1/artifacts/{artifact_id}/compare", get(compare_artifact_versions))
        .route("/v1/workspaces/{workspace_id}/effective-access", get(effective_access))
        .route("/v1/workspaces/{workspace_id}/guests", get(list_guests))
        .route(
            "/v1/workspaces/{workspace_id}/guests/{user_id}/expiry",
            put(set_guest_expiry),
        )
        .route(
            "/v1/workspaces/{workspace_id}/access-policy/preview",
            post(preview_access_policy),
        )
        .route(
            "/v1/workspaces/{workspace_id}/access-policy",
            get(get_access_policy).put(set_access_policy),
        )
        .route(
            "/v1/workspaces/{workspace_id}/transfer-ownership",
            post(transfer_workspace_ownership),
        )
        .route(
            "/v1/organizations/{organization_id}/transfer-ownership",
            post(transfer_organization_ownership),
        )
        .route("/v1/workspaces/{workspace_id}/symbols", get(search_symbols))
        .route(
            "/v1/workspaces/{workspace_id}/memory-cards",
            get(list_memory_cards).post(create_memory_card),
        )
        .route(
            "/v1/workspaces/{workspace_id}/memory-cards/search",
            post(search_memory_cards),
        )
        .route(
            "/v1/memory-cards/{card_id}",
            get(get_memory_card).put(update_memory_card).delete(delete_memory_card),
        )
        .route("/v1/memory-cards/{card_id}/export", get(export_memory_card))
        .route(
            "/v1/memory-cards/{card_id}/approval",
            get(approvals::status)
                .post(approvals::approve)
                .delete(approvals::withdraw),
        )
        .route(
            "/v1/workspaces/{workspace_id}/approval-policy",
            get(approvals::get_policy).put(approvals::set_policy),
        )
        .route("/v1/memory-cards/{card_id}/changes", get(memory_history::card_changes))
        .route(
            "/v1/memory-cards/{card_id}/revisions/{revision}/source",
            get(memory_history::cited_source),
        )
        .route(
            "/v1/memory-cards/{card_id}/revisions",
            get(memory_history::list_revisions),
        )
        .route(
            "/v1/memory-cards/{card_id}/revisions/compare",
            get(memory_history::compare_revisions),
        )
        .route(
            "/v1/memory-cards/{card_id}/revisions/{revision}/restore",
            post(memory_history::restore_revision),
        )
        // Every route above answers within the request timeout (review N7).
        // Event streams are added below it: they are meant to stay open.
        .route_layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            if config.request_timeout.is_zero() {
                Duration::from_secs(24 * 60 * 60)
            } else {
                config.request_timeout
            },
        ))
        .route("/v1/workspaces/import", post(workspace_import::import_workspace))
        .route("/v1/workspaces/import/jobs/{job_id}", get(workspace_import::import_job))
        .route("/v1/workspaces/{workspace_id}/events", get(workspace_events))
        .route("/v1/system/events", get(system_events))
        .route("/v1/profile/events", get(account_events))
        .layer(middleware::from_fn_with_state(state.clone(), web_session::web_session))
        // Past the cap on requests being served a request is refused at once (health checks, sign-in and
        // the event streams are outside the count).
        .layer(middleware::from_fn_with_state(state.clone(), load::shed_load))
        .layer(CatchPanicLayer::custom(panic_response))
        .layer(middleware::from_fn_with_state(
            security::HeaderPolicy {
                hsts: config
                    .public_url
                    .as_deref()
                    .is_some_and(|url| url.starts_with("https://")),
            },
            security::security_headers,
        ))
        .layer(middleware::from_fn_with_state(state.clone(), system::track_requests))
        .layer(TraceLayer::new_for_http().make_span_with(security::redacted_span))
        // Outside the trace, so the span can name the request (V0.11.6).
        .layer(middleware::from_fn_with_state(state.clone(), request_id::assign))
        // JSON and text are compressed for a client that asks; streams and downloads are left alone.
        .layer(compression::layer())
        .layer(DefaultBodyLimit::max(JSON_BODY_BYTES))
        .with_state(state)
}

async fn health(State(state): State<AppState>) -> Json<HealthResponse> {
    Json(HealthResponse {
        service: state.settings().service_name.clone(),
        status: "ok",
        authentication: "jwt",
        setup_required: setup::setup_pending(&state).await.unwrap_or(false),
        build: BUILD,
    })
}

/// Readiness for load balancers and orchestrators: the database answers.
async fn readiness(State(state): State<AppState>) -> (StatusCode, Json<ReadinessResponse>) {
    match state.storage.ping().await {
        Ok(()) => (
            StatusCode::OK,
            Json(ReadinessResponse {
                status: "ready",
                database: "ok",
            }),
        ),
        Err(error) => {
            tracing::error!(error = %error, "Readiness check failed: the database does not answer");
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(ReadinessResponse {
                    status: "unavailable",
                    database: "unavailable",
                }),
            )
        }
    }
}

/// Whether an error says that what was asked for does not exist.
/// Records how long a workspace operation took and how much it handled,
/// under the `timing` target: System › Settings › Logging › Performance, at
/// debug. These numbers decide the performance work (roadmap P1–P5).
pub(crate) fn record_timing(operation: &'static str, workspace_id: &str, started: std::time::Instant, items: usize) {
    let elapsed_ms = started.elapsed().as_millis() as u64;
    tracing::debug!(target: "timing", operation, workspace_id = %workspace_id, elapsed_ms, items, "{operation} took {elapsed_ms} ms");
}

#[cfg(test)]
mod tests;
