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
mod ai_setup;
mod approvals;
mod archive_view;
mod artifacts;
mod attention;
mod audit_export;
mod auth;
mod avatars;
mod backup;
mod backup_copy;
mod backup_crypto;
mod build_info;
mod built_in_model;
mod bulk_read;
mod cairn_abilities;
mod cairn_admin;
mod cairn_brief;
mod cairn_connections;
mod cairn_init;
mod cairn_models;
mod cairn_preferences;
mod cairn_tools;
mod catalog_migration;
mod changes;
mod chat;
mod check_config;
mod clock;
mod collaboration;
mod compression;
mod conditional;
mod config;
mod confluence_import;
mod connectors;
mod conversion;
mod data_lock;
mod deprecations;
mod derived;
mod digests;
mod directory_import;
mod disk_days;
mod embedding;
mod embedding_progress;
mod environment;
mod errors;
mod events;
mod file_move;
mod follow_ups;
mod health;
mod health_probe;
mod idempotency;
mod identity;
mod indexing;
mod instance;
mod load;
mod logs;
mod mail;
mod maintenance;
mod mcp;
mod memory_history;
mod mfa;
mod migrate_db;
mod milestones;
mod model_watch;
mod my_work;
mod newer_version;
mod onboarding;
mod organization_cairn;
mod organization_templates;
mod organizations;
mod outbound;
mod own_ai_keys;
mod paging;
mod personal;
mod personal_export;
mod profile;
mod project_updates;
mod projects;
mod public_site;
mod publications;
mod query_language;
mod quotas;
pub mod read_only;
mod recurring;
mod related;
mod repositories;
mod request_id;
mod requests;
mod retrieval;
mod review;
mod review_ownership;
mod review_reminders;
mod routes;
mod run_reservation;
mod runner;
mod scheduled;
mod search_checks;
mod search_feedback;
mod index_exclusions;
mod search_language;
mod search_pins;
mod security;
mod serve;
mod setup;
mod streams;
mod system;
mod table_view;
mod task_bulk;
mod task_csv;
mod task_dependencies;
mod task_discussion;
mod task_hierarchy;
mod task_labels;
mod task_list;
mod task_references;
mod search_alerts;
mod task_reminders;
mod templates;
mod text_recognition;
mod traces;
mod trash;
mod turns;
mod two_step;
mod upgrade;
mod upload_parts;
mod verification;
mod web_files;
mod web_session;
mod webhooks;
mod winservice;
mod work_gate;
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
pub use migrate_db::migrate_db_command;
use organizations::*;
use profile::*;
use requests::*;
use retrieval::*;
use streams::*;
use workspaces::*;

pub use logs::{init_logging, log_capture_layer, stderr_line, LogSettings};

pub use maintenance::MaintenanceSettings;
pub use personal::{apply_arguments, restore_command};
pub use runner::{run_server, shutdown_signal};
pub use security::Quota;
pub use serve::{serve, ConnectionLimits};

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
use crate::paging::ListPage;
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
    /// The personal edition: one account, on this computer.
    personal: bool,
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
    template_files: templates::HeldTemplateFiles,
    newer_version: newer_version::Newer,
    event_bus: WorkspaceEventBus,
    index_queue: IndexQueue,
    work_gate: work_gate::WorkGate,
    embedding_queue: EmbeddingQueue,
    converter: Converter,
    repo_sync: RepoSyncRunner,
    connector_sync: ConnectorRunner,
    /// Signed outbound webhooks (V0.8.4).
    outbound: outbound::OutboundService,
    deprecated_calls: Arc<deprecations::DeprecatedCalls>,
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
    pub(crate) fn template_files(&self) -> Arc<templates::TemplateFiles> {
        self.template_files
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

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
    /// Why nothing can be changed now and until when, while the server is read-only (V0.12.154).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub read_only: Option<read_only::ReadOnly>,
    /// The version, commit, date and image tag this server was built as (V0.4.3).
    #[serde(flatten)]
    pub build: BuildInfo,
}

#[derive(Debug, Clone, Serialize)]
pub struct ReadinessResponse {
    pub status: &'static str,
    pub database: &'static str,
    /// What an administrator should see to; left out for everybody else.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub problems: Vec<String>,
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

/// How the storage of the environment in `data_dir` is opened.
fn storage_config(config: &ServerConfig, data_dir: std::path::PathBuf) -> StorageConfig {
    StorageConfig {
        data_dir,
        db_dir: config.db_dir.clone(),
        blob_dir: config.blob_dir.clone(),
        bucket: config.bucket.clone(),
        backup_dir: config.backup_dir.clone(),
        master_key: config.secret_key.clone(),
        read_connections: config.db_read_connections,
        vector_index_mb: config.vector_index_mb,
        vector_precision: config.vector_precision,
        read_cache_mb: config.db_read_cache_mb,
        read_mmap_mb: config.db_read_mmap_mb,
        database_url: config.database_url.clone(),
        postgres: config.postgres.clone(),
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
    upgrade::prepare(
        storage_config(config, data_dir.clone()),
        config.upgrade_backup,
        config.backup_key.as_deref(),
    )
    .await?;
    let storage = StorageEngine::open(storage_config(config, data_dir.clone())).await?;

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

    if let Some(file) = &config.ai_setup_file {
        ai_setup::apply_declared(&storage, file).await?;
    }
    cairn_models::refresh_agent_defaults(&storage).await;

    // Jobs a previous process left running will never finish; close them
    // before new work starts so no progress bar spins forever.
    let unfinished = storage.interrupted_index_jobs().await?;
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

    // Only an account that existed and was verified before its address was first listed is promoted, once (audit SA-2);
    // a listed address registered later is not.
    let promotion = storage.promote_system_admins(&config.system_admin_emails).await?;
    let promoted = promotion.promoted;
    for email in &promotion.left_out {
        tracing::warn!(target: "audit", email = ?email, "REPOMEMO_SYSTEM_ADMIN_EMAILS lists an address that was not promoted: it has no verified account from before it was listed. Grant the role from System › Users once the person has an account.");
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

    if let Some(file) = config.bootstrap_secret_file.as_deref().filter(|_| config.personal) {
        if personal::bootstrap_owner(&storage, file).await? {
            tracing::info!(target: "audit", "Made the owner of this personal install");
        }
    }

    // Computed once, off the async workers, before the first sign-in needs it.
    tokio::task::spawn_blocking(|| {
        dummy_password_hash();
    })
    .await
    .context("preparing password verification")?;

    // A list that only narrows the built-in one keeps its rules, so naming the providers in use never loosens them.
    let built_in_hosts = config.ai_allowed_hosts.as_deref().is_some_and(|hosts| {
        hosts
            .iter()
            .all(|host| repomemo_ai::default_allowed_hosts().contains(host))
    });
    if !repomemo_ai::set_endpoint_policy(repomemo_ai::EndpointPolicy {
        allowed_hosts: config.ai_allowed_hosts.clone(),
        // The built-in list stands for public cloud providers and a local Ollama; an operator's own list may name
        // internal services, other ports and gateways with paths of their own.
        public_hostnames_only: built_in_hosts,
        provider_paths_only: built_in_hosts,
        network: config.ai_network.clone(),
    }) {
        tracing::debug!("The AI endpoint policy was already set in this process");
    }
    repomemo_ai::set_agent_default_models(config.cairn_eval_passed_models.clone());
    repomemo_api::set_document_time_limit(config.document_time_limit);
    repomemo_api::set_document_memory_limit_mb(config.document_memory_mb);
    repomemo_api::set_reader_limit(config.document_readers);
    repomemo_api::set_preview_cache_mb(config.preview_cache_mb);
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
    let reranker = match &config.rerank {
        Some((url, model, budget)) => {
            Some(repomemo_api::Reranker::new(url, model, *budget).context("REPOMEMO_RERANK_URL")?)
        }
        None => None,
    };
    let core = RepoMemoCore::from_storage(storage.clone())
        .with_reranker(reranker)
        .with_template_catalogue(template_catalogue)
        .with_repo_link_policy(repo_policy)
        .with_remote_git_policy(remote_git_policy)
        .with_text_recognizer(text_recognition::find_recognizer(config.tesseract.clone()).await)
        .with_speech_program(config.transcribe.clone().map(std::path::PathBuf::from));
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

    let work_gate = work_gate::WorkGate::new(runtime.clone());
    built_in_model::load(core.storage().data_dir());
    let embedding_queue = EmbeddingQueue::start(core.clone(), config.embedding_concurrency, work_gate.clone());
    let index_queue = IndexQueue::start(
        core.clone(),
        embedding_queue.clone(),
        config.index_concurrency,
        work_gate.clone(),
    );
    index_queue.resume_interrupted(unfinished).await;
    index_queue.resume_pending().await;
    embedding_queue.resume_pending().await;
    let repo_sync = RepoSyncRunner::new(
        core.clone(),
        embedding_queue.clone(),
        runtime.clone(),
        work_gate.clone(),
    );
    repo_sync.resume_all().await;
    cairn_init::close_interrupted(&storage).await;
    let polling = runtime.clone();
    let polling_task = repo_sync.start_polling(move || polling.current().repo_poll_interval);
    let connector_sync = ConnectorRunner::new(
        core.clone(),
        embedding_queue.clone(),
        runtime.clone(),
        work_gate.clone(),
    );
    let connector_polling = runtime.clone();
    let connector_task = connector_sync.start_polling(move || connector_polling.current().repo_poll_interval);
    let outbound = outbound::OutboundService::new(core.clone(), config.outbound_allowed_hosts.clone())?;
    let outbound_task = outbound.start();
    let file_move_task = file_move::start(storage.clone());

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
    if matches!(converter.status(), ConverterStatus::Ready) && !converter.sandboxed() {
        tracing::warn!(
            "Office previews run LibreOffice with the server's own rights: set REPOMEMO_SOFFICE_WRAPPER to start it in a sandbox (the container install does)"
        );
    }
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
        personal: config.personal,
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
        template_files: Arc::new(std::sync::RwLock::new(Arc::new(template_files))),
        newer_version: Default::default(),
        event_bus,
        index_queue,
        embedding_queue,
        work_gate,
        converter,
        repo_sync,
        connector_sync,
        outbound,
        deprecated_calls: Arc::default(),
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
    workspace_import::resume(&state).await;
    let maintenance_task = maintenance::start(state.clone());
    let newer_version_task = newer_version::start(state.clone());
    let digest_task = digests::start(state.clone());
    let model_watch_task = model_watch::start(state.clone());
    let templates_task = templates::watch(state.clone(), config.templates_dir.clone());
    Ok((
        state,
        vec![
            polling_task,
            connector_task,
            outbound_task,
            file_move_task,
            maintenance_task,
            newer_version_task,
            digest_task,
            model_watch_task,
            templates_task,
            mail_task,
        ],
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
                HeaderName::from_static("x-repomemo-expected-updated-at"),
                HeaderName::from_static("idempotency-key"),
                header::IF_NONE_MATCH,
            ])
            .expose_headers([
                HeaderName::from_static("x-total-count"),
                HeaderName::from_static("x-next-cursor"),
                HeaderName::from_static("x-request-id"),
                HeaderName::from_static("idempotency-replayed"),
                header::ETAG,
                HeaderName::from_static("x-repomemo-truncated"),
                HeaderName::from_static("x-repomemo-semantic-search"),
                HeaderName::from_static("x-repomemo-query-state"),
                HeaderName::from_static("x-repomemo-searched-for"),
                header::RETRY_AFTER,
                HeaderName::from_static("ratelimit-limit"),
                HeaderName::from_static("ratelimit-remaining"),
                HeaderName::from_static("ratelimit-reset"),
                HeaderName::from_static("deprecation"),
                HeaderName::from_static("sunset"),
                header::LINK,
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
        .merge(routes::by_area(config.personal))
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
        .layer(middleware::from_fn_with_state(
            state.clone(),
            idempotency::answer_repeats,
        ))
        .layer(middleware::from_fn(conditional::tag))
        .layer(middleware::from_fn_with_state(state.clone(), deprecations::announce))
        .layer(middleware::from_fn_with_state(state.clone(), security::token_limits))
        .layer(middleware::from_fn_with_state(state.clone(), read_only::refuse_changes))
        .layer(middleware::from_fn_with_state(state.clone(), web_session::web_session))
        // On PostgreSQL a request's statements must end soon; what it leaves running in the background may take longer.
        .layer(middleware::from_fn(|request, next: middleware::Next| {
            repomemo_storage::for_request(next.run(request))
        }))
        // Past the cap on requests being served a request is refused at once (health checks, sign-in and
        // the event streams are outside the count).
        .layer(middleware::from_fn_with_state(state.clone(), load::shed_load))
        .layer(CatchPanicLayer::custom(panic_response))
        .layer(middleware::from_fn(errors::one_shape))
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
        read_only: state.settings().read_only.clone(),
        build: BUILD,
    })
}

/// The description of this API (V0.12.157), as `scripts/build-openapi.mjs` wrote it when the server was built.
async fn openapi(_subject: AuthenticatedSubject) -> impl IntoResponse {
    let described = include_str!("../../../docs/api/openapi.json");
    ([(header::CONTENT_TYPE, "application/json")], described)
}

/// Readiness for load balancers and orchestrators: the database answers.
async fn readiness(
    subject: Result<AuthenticatedSubject, ApiError>,
    State(state): State<AppState>,
) -> (StatusCode, Json<ReadinessResponse>) {
    let problems = match subject {
        Ok(subject) if system::require_full_system_admin(&subject).is_ok() => attention::problems(&state),
        _ => Vec::new(),
    };
    match state.storage.ping().await {
        Ok(()) => (
            StatusCode::OK,
            Json(ReadinessResponse {
                status: "ready",
                database: "ok",
                problems,
            }),
        ),
        Err(error) => {
            tracing::error!(error = %error, "Readiness check failed: the database does not answer");
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(ReadinessResponse {
                    status: "unavailable",
                    database: "unavailable",
                    problems,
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
