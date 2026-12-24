//! The platform host: which environment folder the server is attached to.
//!
//! All data of a server (database, blobs, logs, key file) lives in one
//! *environment* folder, and environments only exist directly inside
//! `workspace-data/` (git-ignored), so a new project can never end up tracked.
//! The server can start with no environment attached; it then answers only
//! the platform routes below, and an administrator with the **platform code**
//! (printed on the console, or `REPOMEMO_SETUP_CODE`) picks one in the web
//! app: create a new folder, or reroute to an existing one. Before anything
//! is attached the folder is verified: it must be empty, or already be a
//! RepoMemo environment this version can open.
//!
//! A system administrator can detach the environment from System settings:
//! every session is ended, background work stops, the database is closed and
//! the server goes back to waiting for the platform code.
//!
//! `REPOMEMO_SERVER_DATA_DIR` attaches at startup instead. It takes a folder
//! name (`main`) or `workspace-data/main`, and is verified the
//! same way; a value outside `workspace-data/` or a folder with the wrong
//! structure stops the server from starting.
//!
//! Two modes follow from that, so a choice never silently fails to stick:
//! - **Pinned** (the variable is set): every start attaches that environment.
//!   Detaching and choosing another one in the web app still works, but only
//!   until the next restart; the web app says so and names the fallback.
//! - **Managed** (the variable is not set): the environment chosen in the web
//!   app is written to `workspace-data/.last-environment` and attached again
//!   at the next start. Detaching forgets it, so the next start shows the menu.

use std::{
    net::{IpAddr, SocketAddr},
    path::{Path, PathBuf},
    sync::{Arc, Weak},
    time::Duration,
};

use anyhow::{bail, Context, Result};
use axum::{
    extract::{ConnectInfo, FromRequestParts, Request, State},
    http::{request::Parts, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use repomemo_storage::{
    check_database, database_name, inspect_environment, inspect_environment_split, remember_database,
    remembered_database, EnvironmentState,
};
use serde::{Deserialize, Serialize};
use tokio::sync::{Mutex, RwLock};
use tower::ServiceExt;

use crate::{
    build_state, cors_layer,
    security::{client_ip, security_headers, too_many_requests, wait_text, Guards},
    setup::{codes_match, display_code, generate_code, normalise_code},
    ApiError, AppState, ServerConfig,
};

/// The only folder environments may live in, relative to the working directory.
pub const ENVIRONMENTS_DIR: &str = "workspace-data";
/// In managed mode, the environment to attach again at startup. Its leading
/// dot keeps it out of the environment list (names cannot start with one).
const LAST_ENVIRONMENT_FILE: &str = ".last-environment";
const MAX_NAME_CHARS: usize = 48;
/// Wrong platform codes from one address before it must wait.
const MAX_CODE_FAILURES: u32 = 10;
const CODE_LOCKOUT: Duration = Duration::from_secs(15 * 60);

/// What running work gets at a stop at most, after the requests had theirs: service managers wait 45 seconds in all.
const WORK_GRACE: std::time::Duration = std::time::Duration::from_secs(10);

/// What a running attachment owns, so detaching can stop it.
struct Attachment {
    name: String,
    router: Router,
    state: AppState,
    tasks: Vec<tokio::task::JoinHandle<()>>,
    /// Keeps other servers from the folder until it is detached (V0.12.187).
    _lock: Option<std::fs::File>,
}

pub(crate) struct Host {
    config: ServerConfig,
    /// The web app's files when the server is also the web host, read once at start (V0.11.49).
    web: Option<crate::web_files::WebFiles>,
    /// `workspace-data` as an absolute path.
    root: PathBuf,
    /// The code that unlocks the platform menu, normalised.
    code: String,
    /// The environment `REPOMEMO_SERVER_DATA_DIR` names (pinned mode), or
    /// `None` when the web app's choice is remembered instead.
    pinned: Option<String>,
    guards: Guards,
    current: RwLock<Option<Attachment>>,
    /// One attach or detach at a time.
    switching: Mutex<()>,
}

/// The absolute `workspace-data` folder for the current working directory.
pub fn environments_root() -> Result<PathBuf> {
    // The personal edition's one environment is wherever the desktop app put it.
    if let Some(root) = crate::personal::environments_root() {
        return Ok(root);
    }
    Ok(std::env::current_dir()
        .context("the working directory cannot be read")?
        .join(ENVIRONMENTS_DIR))
}

/// Checks that `name` is a plain folder name that is safe on every platform.
pub fn validate_name(name: &str) -> Result<(), String> {
    let name_ok = !name.is_empty()
        && name.len() <= MAX_NAME_CHARS
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        && name.chars().next().is_some_and(|c| c.is_ascii_alphanumeric())
        && !name.ends_with('.');
    if !name_ok {
        return Err(format!(
            "An environment name uses letters, digits, '-', '_' and '.', starts with a letter or digit, and has at most {MAX_NAME_CHARS} characters."
        ));
    }
    let stem = name.split('.').next().unwrap_or(name).to_ascii_uppercase();
    let reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || ((stem.starts_with("COM") || stem.starts_with("LPT"))
            && stem.len() == 4
            && stem.ends_with(|c: char| c.is_ascii_digit()));
    if reserved {
        return Err("This name is reserved by the operating system.".to_owned());
    }
    Ok(())
}

/// Turns the value of `REPOMEMO_SERVER_DATA_DIR` into an environment folder,
/// refusing anything that is not directly inside `workspace-data/`.
pub fn resolve_setting(root: &Path, value: &str) -> Result<PathBuf> {
    let value = value.trim();
    let path = Path::new(value);
    let name = if path.is_absolute() {
        let parent = path.parent().context("REPOMEMO_SERVER_DATA_DIR has no parent folder")?;
        if !same_folder(parent, root) {
            bail!("REPOMEMO_SERVER_DATA_DIR must be a folder directly inside {}", root.display());
        }
        path.file_name().and_then(|n| n.to_str()).map(str::to_owned)
    } else {
        let relative = path.strip_prefix(ENVIRONMENTS_DIR).unwrap_or(path);
        let mut parts = relative.components();
        match (parts.next(), parts.next()) {
            (Some(std::path::Component::Normal(part)), None) => part.to_str().map(str::to_owned),
            _ => None,
        }
    }
    .with_context(|| {
        format!("REPOMEMO_SERVER_DATA_DIR must name one folder inside {ENVIRONMENTS_DIR}/ (for example `{ENVIRONMENTS_DIR}/main`), not `{value}`")
    })?;
    validate_name(&name)
        .map_err(anyhow::Error::msg)
        .context("REPOMEMO_SERVER_DATA_DIR")?;
    Ok(root.join(name))
}

fn same_folder(left: &Path, right: &Path) -> bool {
    match (std::fs::canonicalize(left), std::fs::canonicalize(right)) {
        (Ok(left), Ok(right)) => left == right,
        _ => left == right,
    }
}

/// Refuses a folder that is a link or whose real location is outside `root`.
fn ensure_inside(root: &Path, dir: &Path) -> Result<(), String> {
    match std::fs::symlink_metadata(dir) {
        Ok(metadata) if metadata.file_type().is_symlink() => {
            return Err("Links are not allowed as environment folders.".to_owned());
        }
        Ok(_) => {
            let real = std::fs::canonicalize(dir).map_err(|error| error.to_string())?;
            let root = std::fs::canonicalize(root).map_err(|error| error.to_string())?;
            if real.parent() != Some(root.as_path()) {
                return Err(format!("Environments must be directly inside {ENVIRONMENTS_DIR}/."));
            }
        }
        Err(_) => {}
    }
    Ok(())
}

impl Host {
    /// Builds the host and, when the configuration names an environment,
    /// verifies and attaches it (the server does not start otherwise).
    pub(crate) async fn start(config: ServerConfig) -> Result<Arc<Self>> {
        let code = normalise_code(config.setup_code.as_deref().unwrap_or(&generate_code()));
        let pinned = config
            .data_dir
            .as_ref()
            .and_then(|dir| dir.file_name())
            .and_then(|name| name.to_str())
            .map(str::to_owned);
        let web = config
            .web_dir
            .as_deref()
            .map(crate::web_files::WebFiles::load)
            .transpose()
            .context("REPOMEMO_WEB_DIR could not be read")?;
        let host = Arc::new(Self {
            web,
            root: environments_root()?,
            code,
            pinned,
            guards: Guards::default(),
            current: RwLock::new(None),
            switching: Mutex::new(()),
            config,
        });
        match host.config.data_dir.clone() {
            Some(dir) => {
                match host.inspect(&dir).await {
                    EnvironmentState::Invalid(reason) => {
                        bail!("{} is not a usable RepoMemo environment: {reason}", dir.display());
                    }
                    EnvironmentState::Empty | EnvironmentState::Valid => {}
                }
                host.attach_dir(&dir).await?;
                host.print_attached_code_banner(&dir);
            }
            None => {
                if !host.reattach_remembered().await {
                    host.print_code_banner();
                }
            }
        }
        Ok(host)
    }

    /// Managed mode: attaches the environment last chosen in the web app, if
    /// it is still a RepoMemo environment. Anything else is forgotten and the
    /// menu is shown. Returns whether an environment was attached.
    async fn reattach_remembered(self: &Arc<Self>) -> bool {
        let Some(name) = read_last_environment(&self.root) else {
            return false;
        };
        let problem = match self.folder(&name) {
            Err(_) => Some("its name is not valid".to_owned()),
            Ok(dir) => match inspect_environment(&dir).await {
                EnvironmentState::Valid => match self.attach_dir(&dir).await {
                    Ok(()) => None,
                    Err(error) => Some(format!("{error:#}")),
                },
                EnvironmentState::Empty => Some("the folder no longer holds an environment".to_owned()),
                EnvironmentState::Invalid(reason) => Some(reason),
            },
        };
        match problem {
            None => {
                tracing::info!(target: "audit", environment = %name, "Attached the environment last chosen in the web app");
                // The code still opens a first-run setup that was never
                // finished, and the menu after a detach; print it as usual.
                if let Ok(dir) = self.folder(&name) {
                    self.print_attached_code_banner(&dir);
                }
                true
            }
            Some(reason) => {
                tracing::warn!(target: "audit", environment = %name, %reason, "The environment last chosen in the web app cannot be attached; showing the environment menu");
                write_last_environment(&self.root, None);
                false
            }
        }
    }

    /// Managed mode only: remembers (or forgets) the web app's choice for the
    /// next start. A pinned server always starts with its variable.
    fn remember(&self, name: Option<&str>) {
        if self.pinned.is_none() {
            write_last_environment(&self.root, name);
        }
    }

    fn print_code_banner(&self) {
        if self.config.setup_code.is_some() {
            tracing::warn!(target: "audit", "No environment is attached: open the web app and enter the setup code from REPOMEMO_SETUP_CODE");
            return;
        }
        eprintln!(
            "\n================================================================\n  RepoMemo has no environment attached.\n  Open the web app, choose or create one in {ENVIRONMENTS_DIR}/\n  and enter this code when asked:\n\n      {}\n\n  It changes every time the server starts.\n================================================================\n",
            display_code(&self.code)
        );
        tracing::warn!(target: "audit", "No environment is attached: open the web app and enter the platform code printed on the console");
    }

    fn print_attached_code_banner(&self, dir: &Path) {
        if self.config.setup_code.is_some() {
            return;
        }
        eprintln!(
            "\n================================================================\n  RepoMemo attached {}.\n  Code for its first-run setup, or for the environment menu:\n\n      {}\n\n  It changes every time the server starts.\n================================================================\n",
            dir.display(),
            display_code(&self.code)
        );
    }

    /// Opens storage in `dir` and starts serving it. `dir` must already be
    /// verified.
    async fn attach_dir(self: &Arc<Self>, dir: &Path) -> Result<()> {
        let _switch = self.switching.lock().await;
        if self.current.read().await.is_some() {
            bail!("An environment is already attached; detach it first.");
        }
        let name = dir
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("environment")
            .to_owned();
        let lock = if self.config.lock_data_dir {
            crate::data_lock::take(dir)?
        } else {
            None
        };
        let mut scoped = self.config.clone();
        scoped.data_dir = Some(dir.to_path_buf());
        // Chosen when the environment was created (V0.12.110); the server's own setting comes first.
        if scoped.database_url.is_none() {
            scoped.database_url = remembered_database(dir, scoped.secret_key.as_deref())?;
        }
        // The platform code also opens the first-run onboarding of a new environment.
        scoped.setup_code.get_or_insert_with(|| self.code.clone());
        let (state, tasks) = build_state(&scoped, Arc::downgrade(self)).await?;
        let router = crate::routes(state.clone(), &scoped);
        tracing::info!(target: "audit", environment = %name, "Environment attached");
        *self.current.write().await = Some(Attachment {
            name,
            router,
            state,
            tasks,
            _lock: lock,
        });
        Ok(())
    }

    /// Ends every session, stops background work, closes the database and
    /// waits for the platform code again.
    pub(crate) async fn detach(&self) -> Result<(), ApiError> {
        let _switch = self.switching.lock().await;
        let state = {
            let current = self.current.read().await;
            let Some(attachment) = current.as_ref() else {
                return Err(ApiError::conflict("No environment is attached."));
            };
            attachment.state.clone()
        };
        state.storage.end_all_sessions().await.map_err(ApiError::internal)?;
        state.closing.store(true, std::sync::atomic::Ordering::SeqCst);
        let attachment = self.current.write().await.take();
        if let Some(attachment) = attachment {
            for task in &attachment.tasks {
                task.abort();
            }
            attachment.state.storage.close().await;
            tracing::info!(target: "audit", environment = %attachment.name, "Environment detached");
        }
        crate::logs::stop_file_output();
        self.remember(None);
        self.print_code_banner();
        Ok(())
    }

    /// Ends the open streams of the attached environment; the server is about to stop.
    pub(crate) async fn begin_closing(&self) {
        if let Some(attachment) = self.current.read().await.as_ref() {
            attachment
                .state
                .closing
                .store(true, std::sync::atomic::Ordering::SeqCst);
            attachment.state.closing_signal.notify_waiters();
            attachment.state.work_gate.close();
        }
    }

    /// The end of a clean stop: background work stops, jobs that were running are closed as interrupted
    /// (the next start would do the same), and the database is closed after the log is folded back.
    pub(crate) async fn shutdown(&self) {
        let _switch = self.switching.lock().await;
        let Some(attachment) = self.current.write().await.take() else {
            return;
        };
        // Files being indexed and syncs get the time running requests had; what is left then is handed back below.
        let left = attachment
            .state
            .work_gate
            .finished(self.config.shutdown_grace.min(WORK_GRACE))
            .await;
        if left > 0 {
            tracing::warn!(left, "Work that did not end in time is stopped");
        }
        for task in &attachment.tasks {
            task.abort();
        }
        for task in attachment.tasks {
            let _ = tokio::time::timeout(std::time::Duration::from_secs(5), task).await;
        }
        match attachment
            .state
            .storage
            .close_jobs_for_stop("Interrupted by a server stop; run it again.")
            .await
        {
            Ok((0, 0)) => {}
            Ok((returned, closed)) => tracing::info!(
                returned,
                closed,
                "Files whose indexing goes on at the next start were returned to the queue, and other running jobs closed as interrupted"
            ),
            Err(error) => tracing::warn!(error = %error, "Could not close the running jobs"),
        }
        attachment.state.storage.close().await;
        crate::logs::stop_file_output();
        tracing::info!(target: "audit", environment = %attachment.name, "Environment closed for a stop");
    }

    /// The full application: platform routes first, everything else goes to
    /// the attached environment's router.
    pub(crate) fn router(self: &Arc<Self>) -> Router {
        let platform = Router::new()
            .route("/v1/platform", get(status))
            .route("/v1/platform/environments/list", post(list))
            .route("/v1/platform/environments/create", post(create))
            .route("/v1/platform/environments/database", post(test_database))
            .route("/v1/platform/environments/attach", post(attach))
            .layer(axum::middleware::from_fn_with_state(
                crate::security::HeaderPolicy {
                    hsts: self
                        .config
                        .public_url
                        .as_deref()
                        .is_some_and(|url| url.starts_with("https://")),
                },
                security_headers,
            ))
            .layer(tower_http::trace::TraceLayer::new_for_http());
        Router::new()
            .merge(platform)
            .fallback(delegate)
            .layer(cors_layer(&self.config))
            .with_state(self.clone())
    }

    async fn name(&self) -> Option<String> {
        self.current
            .read()
            .await
            .as_ref()
            .map(|attachment| attachment.name.clone())
    }

    /// Counts a wrong code against the client address, or clears its record.
    fn check_code(&self, client: &str, code: &str) -> Result<(), ApiError> {
        let key = format!("platform:{client}");
        if let Some(wait) = self.guards.logins.locked_for(&key) {
            return Err(too_many_requests(
                format!(
                    "Too many wrong codes from this address. Try again in {}.",
                    wait_text(wait)
                ),
                wait,
            ));
        }
        if !codes_match(&self.code, code) {
            let locked = self.guards.logins.record_failure(&key, MAX_CODE_FAILURES, CODE_LOCKOUT);
            tracing::warn!(target: "audit", client, locked, "Wrong platform code");
            return Err(ApiError::forbidden_because(
                "The code is not correct. It is printed on the server console when the server starts.",
            ));
        }
        self.guards.logins.clear(&key);
        Ok(())
    }

    async fn require_detached(&self) -> Result<(), ApiError> {
        if self.current.read().await.is_some() {
            return Err(ApiError::conflict(
                "An environment is attached already. Detach it in System settings first.",
            ));
        }
        Ok(())
    }

    /// Whether a database can hold a new environment.
    async fn new_database(&self, url: &str) -> Result<DatabaseCheck, ApiError> {
        if self.config.database_url.is_some() {
            return Err(ApiError::conflict(
                "This server's database is set by REPOMEMO_DATABASE_URL, so it cannot be chosen here.",
            ));
        }
        let refused = |error: anyhow::Error| ApiError::bad_request(format!("{error:#}"));
        Ok(DatabaseCheck {
            database: database_name(url).map_err(refused)?,
            missing: check_database(url, self.config.postgres.allow_superuser, true)
                .await
                .map_err(refused)?,
        })
    }

    /// What the folder holds. With PostgreSQL the database is not in it, and opening it says what is wrong with it.
    async fn inspect(&self, dir: &Path) -> EnvironmentState {
        if self.config.database_url.is_some() {
            return EnvironmentState::Valid;
        }
        match &self.config.db_dir {
            Some(database_dir) if self.config.data_dir.as_deref() == Some(dir) => {
                inspect_environment_split(dir, database_dir).await
            }
            _ => inspect_environment(dir).await,
        }
    }

    /// The folder for `name`, after the name and location checks.
    fn folder(&self, name: &str) -> Result<PathBuf, ApiError> {
        validate_name(name).map_err(ApiError::bad_request)?;
        // One PostgreSQL database belongs to one environment: another folder would show its records without its files.
        if self.config.database_url.is_some() && self.pinned.as_deref() != Some(name) {
            return Err(ApiError::bad_request(
                "This server keeps its data in PostgreSQL, which belongs to the environment REPOMEMO_SERVER_DATA_DIR names. Start a server with another database for another environment.",
            ));
        }
        let dir = self.root.join(name);
        ensure_inside(&self.root, &dir).map_err(ApiError::bad_request)?;
        Ok(dir)
    }
}

/// The address a request came from, for lockouts.
struct Peer(String);

impl FromRequestParts<Arc<Host>> for Peer {
    type Rejection = std::convert::Infallible;

    async fn from_request_parts(parts: &mut Parts, host: &Arc<Host>) -> Result<Self, Self::Rejection> {
        let peer: Option<IpAddr> = parts
            .extensions
            .get::<ConnectInfo<SocketAddr>>()
            .map(|info| info.0.ip());
        let headers: &HeaderMap = &parts.headers;
        Ok(Self(client_ip(headers, peer, &host.config.proxy_trust())))
    }
}

#[derive(Serialize)]
struct PlatformStatus {
    attached: bool,
    environment: Option<String>,
    folder: &'static str,
    /// The environment every start attaches (`REPOMEMO_SERVER_DATA_DIR`).
    /// `None`: the choice made in the web app is remembered instead.
    pinned_environment: Option<String>,
    /// What an environment being attached waits for: the step of its database update (V0.12.129).
    progress: Option<String>,
}

async fn status(State(host): State<Arc<Host>>) -> Json<PlatformStatus> {
    let environment = host.name().await;
    Json(PlatformStatus {
        attached: environment.is_some(),
        environment,
        folder: ENVIRONMENTS_DIR,
        pinned_environment: host.pinned.clone(),
        progress: repomemo_storage::migration_progress(),
    })
}

/// The environment name remembered in managed mode, if any.
fn read_last_environment(root: &Path) -> Option<String> {
    let text = std::fs::read_to_string(root.join(LAST_ENVIRONMENT_FILE)).ok()?;
    let name = text.trim();
    (!name.is_empty()).then(|| name.to_owned())
}

/// Writes or removes the remembered environment. A failure only means the
/// next start shows the menu, so it is logged rather than returned.
fn write_last_environment(root: &Path, name: Option<&str>) {
    let path = root.join(LAST_ENVIRONMENT_FILE);
    let result = match name {
        Some(name) => std::fs::create_dir_all(root).and_then(|()| std::fs::write(&path, name)),
        None => match std::fs::remove_file(&path) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            other => other,
        },
    };
    if let Err(error) = result {
        tracing::warn!(target: "audit", path = %path.display(), %error, "The environment choice could not be saved for the next start");
    }
}

#[derive(Deserialize)]
struct CodeRequest {
    code: String,
}

#[derive(Serialize)]
struct EnvironmentEntry {
    name: String,
    /// `valid`, `empty` or `invalid`.
    status: &'static str,
    detail: String,
}

async fn describe(dir: &Path, name: String) -> EnvironmentEntry {
    let (status, detail) = match inspect_environment(dir).await {
        EnvironmentState::Valid => ("valid", "A RepoMemo environment that can be attached.".to_owned()),
        EnvironmentState::Empty => ("empty", "Empty: a new environment will be started here.".to_owned()),
        EnvironmentState::Invalid(reason) => ("invalid", reason),
    };
    EnvironmentEntry { name, status, detail }
}

/// Folders of `workspace-data/` with their verification, after the code.
async fn list(
    State(host): State<Arc<Host>>,
    Peer(client): Peer,
    Json(request): Json<CodeRequest>,
) -> Result<Json<Vec<EnvironmentEntry>>, ApiError> {
    host.check_code(&client, &request.code)?;
    host.require_detached().await?;
    let mut entries = Vec::new();
    if let Ok(mut folders) = tokio::fs::read_dir(&host.root).await {
        while let Ok(Some(folder)) = folders.next_entry().await {
            let Some(name) = folder.file_name().to_str().map(str::to_owned) else {
                continue;
            };
            let is_folder = folder.file_type().await.is_ok_and(|kind| kind.is_dir());
            if !is_folder || validate_name(&name).is_err() {
                continue;
            }
            entries.push(describe(&folder.path(), name).await);
        }
    }
    entries.sort_by_key(|a| a.name.to_lowercase());
    Ok(Json(entries))
}

#[derive(Deserialize)]
struct EnvironmentRequest {
    code: String,
    name: String,
}

#[derive(Deserialize)]
struct DatabaseRequest {
    code: String,
    database_url: String,
}

#[derive(Serialize)]
struct DatabaseCheck {
    /// The database as it may be shown: without its password.
    database: String,
    /// What it lacks for a new environment, one line each with its fix; empty when it can be used.
    missing: Vec<String>,
}

/// *Test connection* of the environment page: connects to a PostgreSQL database and changes nothing.
async fn test_database(
    State(host): State<Arc<Host>>,
    Peer(client): Peer,
    Json(request): Json<DatabaseRequest>,
) -> Result<Json<DatabaseCheck>, ApiError> {
    host.check_code(&client, &request.code)?;
    host.require_detached().await?;
    host.new_database(request.database_url.trim()).await.map(Json)
}

#[derive(Deserialize)]
struct CreateRequest {
    code: String,
    name: String,
    /// A PostgreSQL address; none keeps the database in the folder, on SQLite.
    #[serde(default)]
    database_url: Option<String>,
}

/// Creates `workspace-data/<name>` and attaches it.
async fn create(
    State(host): State<Arc<Host>>,
    Peer(client): Peer,
    Json(request): Json<CreateRequest>,
) -> Result<(StatusCode, Json<PlatformStatus>), ApiError> {
    host.check_code(&client, &request.code)?;
    host.require_detached().await?;
    let name = request.name.trim().to_owned();
    let dir = host.folder(&name)?;
    if dir.exists() {
        return Err(ApiError::conflict(
            "A folder with this name exists already. Choose it from the list instead.",
        ));
    }
    let database_url = request
        .database_url
        .as_deref()
        .map(str::trim)
        .filter(|url| !url.is_empty());
    if let Some(url) = database_url {
        let check = host.new_database(url).await?;
        if !check.missing.is_empty() {
            return Err(ApiError::bad_request(format!(
                "{} cannot be used: {}",
                check.database,
                check.missing.join("; ")
            )));
        }
    }
    tokio::fs::create_dir_all(&dir).await.map_err(ApiError::internal)?;
    if let Some(url) = database_url {
        remember_database(&dir, host.config.secret_key.as_deref(), url).map_err(ApiError::internal)?;
    }
    if let Err(error) = host.attach_dir(&dir).await {
        let _ = tokio::fs::remove_dir(&dir).await;
        return Err(ApiError::internal(format!("{error:#}")));
    }
    host.remember(Some(&name));
    Ok((StatusCode::CREATED, status(State(host)).await))
}

/// Verifies an existing folder of `workspace-data/` and attaches it.
async fn attach(
    State(host): State<Arc<Host>>,
    Peer(client): Peer,
    Json(request): Json<EnvironmentRequest>,
) -> Result<Json<PlatformStatus>, ApiError> {
    host.check_code(&client, &request.code)?;
    host.require_detached().await?;
    let name = request.name.trim().to_owned();
    let dir = host.folder(&name)?;
    match host.inspect(&dir).await {
        EnvironmentState::Invalid(reason) => {
            return Err(ApiError::bad_request(format!(
                "This folder cannot be attached: {reason}"
            )));
        }
        EnvironmentState::Empty if !dir.exists() => {
            return Err(ApiError::not_found(
                "This environment does not exist. Create it instead.",
            ));
        }
        EnvironmentState::Empty | EnvironmentState::Valid => {}
    }
    host.attach_dir(&dir)
        .await
        .map_err(|error| ApiError::internal(format!("{error:#}")))?;
    host.remember(Some(&name));
    Ok(status(State(host)).await)
}

/// Everything else: the attached environment answers, or none is attached.
async fn delegate(State(host): State<Arc<Host>>, request: Request) -> Response {
    // With a web folder (V0.4.20) the server is also the web host: what the API does not answer is the page.
    if let Some(web) = &host.web {
        if !crate::web_files::is_api_path(request.uri().path()) {
            return crate::web_files::respond(
                &host.config,
                web,
                request.method().clone(),
                request.uri().path(),
                request.headers(),
            );
        }
    }
    let router = host
        .current
        .read()
        .await
        .as_ref()
        .map(|attachment| attachment.router.clone());
    match router {
        Some(router) => match router.oneshot(request).await {
            Ok(response) => response,
            Err(never) => match never {},
        },
        None => unattached(&host, request.uri().path()),
    }
}

fn unattached(host: &Host, path: &str) -> Response {
    match path {
        "/health" => Json(serde_json::json!({
            "service": host.config.service_name,
            "status": "ok",
            "authentication": "jwt",
            "setup_required": false,
            "environment_required": true,
            "version": crate::BUILD.version,
            "commit": crate::BUILD.commit,
            "built_at": crate::BUILD.built_at,
            "image": crate::BUILD.image,
        }))
        .into_response(),
        "/health/ready" => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(serde_json::json!({ "status": "unavailable", "database": "detached" })),
        )
            .into_response(),
        _ => ApiError::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "environment_required",
            "No environment is attached. An administrator must choose one first.",
        )
        .into_response(),
    }
}

/// `Weak` handle the attached application keeps to ask for its own detaching.
pub(crate) type HostHandle = Weak<Host>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_plain_and_safe() {
        for good in ["main", "onboarding", "client-a_2", "v1.2"] {
            assert!(validate_name(good).is_ok(), "{good}");
        }
        for bad in [
            "",
            ".hidden",
            "-x",
            "a/b",
            "a\\b",
            "..",
            "con",
            "COM1",
            "nul.txt",
            "trailing.",
            "sp ace",
            &"x".repeat(49),
        ] {
            assert!(validate_name(bad).is_err(), "{bad}");
        }
    }

    async fn call(app: &Router, method: &str, path: &str, body: Option<&str>) -> (StatusCode, serde_json::Value) {
        let request = axum::http::Request::builder()
            .method(method)
            .uri(path)
            .header("content-type", "application/json")
            .body(axum::body::Body::from(body.unwrap_or("").to_owned()))
            .unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), 1 << 20).await.unwrap();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null),
        )
    }

    #[tokio::test]
    async fn a_detached_server_only_offers_the_platform_menu_behind_its_code() {
        let mut config = ServerConfig::for_test(std::env::temp_dir()).on_sqlite();
        config.data_dir = None;
        config.setup_code = Some("ABCD-EFGH-JKLM".to_owned());
        let app = crate::router(config).await.unwrap();

        let (status, body) = call(&app, "GET", "/v1/platform", None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["attached"], false);
        let (status, body) = call(&app, "GET", "/health", None).await;
        assert_eq!(
            (status, body["environment_required"].clone()),
            (StatusCode::OK, serde_json::json!(true))
        );
        let (status, body) = call(&app, "GET", "/v1/workspaces", None).await;
        assert_eq!(
            (status, body["error"]["code"].clone()),
            (
                StatusCode::SERVICE_UNAVAILABLE,
                serde_json::json!("environment_required")
            )
        );

        let (status, _) = call(
            &app,
            "POST",
            "/v1/platform/environments/list",
            Some(r#"{"code":"WRONG-CODE-0000"}"#),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        let (status, _) = call(
            &app,
            "POST",
            "/v1/platform/environments/list",
            Some(r#"{"code":"abcd-efgh-jklm"}"#),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        for name in ["../escape", "a/b", ".hidden"] {
            let body = serde_json::json!({ "code": "ABCD-EFGH-JKLM", "name": name }).to_string();
            let (status, _) = call(&app, "POST", "/v1/platform/environments/create", Some(&body)).await;
            assert_eq!(status, StatusCode::BAD_REQUEST, "{name}");
        }
    }

    #[tokio::test]
    async fn a_database_is_tested_behind_the_code_and_a_wrong_one_makes_no_folder() {
        let mut config = ServerConfig::for_test(std::env::temp_dir()).on_sqlite();
        config.data_dir = None;
        config.setup_code = Some("ABCD-EFGH-JKLM".to_owned());
        let app = crate::router(config).await.unwrap();
        let ask = |code: &str| format!(r#"{{"code":"{code}","database_url":"mysql://repomemo:s3cret@db/team"}}"#);
        let path = "/v1/platform/environments/database";
        let (status, _) = call(&app, "POST", path, Some(&ask("WRNG-WRNG-WRNG"))).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        let (status, body) = call(&app, "POST", path, Some(&ask("ABCD-EFGH-JKLM"))).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert!(!body.to_string().contains("s3cret"), "{body}");

        let name = format!("no-database-{}", uuid::Uuid::new_v4().simple());
        let body = format!(r#"{{"code":"ABCD-EFGH-JKLM","name":"{name}","database_url":"mysql://db/team"}}"#);
        let (status, _) = call(&app, "POST", "/v1/platform/environments/create", Some(&body)).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert!(!environments_root().unwrap().join(name).exists());
    }

    #[tokio::test]
    async fn an_attached_server_reports_its_environment_and_refuses_to_attach_again() {
        let dir = std::env::temp_dir().join(format!("repomemo-host-{}", uuid::Uuid::new_v4()));
        let mut config = ServerConfig::for_test(dir.clone()).on_sqlite();
        config.setup_code = Some("ABCD-EFGH-JKLM".to_owned());
        let app = crate::router(config).await.unwrap();
        let (_, body) = call(&app, "GET", "/v1/platform", None).await;
        assert_eq!(body["attached"], true);
        let (status, _) = call(&app, "GET", "/health", None).await;
        assert_eq!(status, StatusCode::OK);
        let (status, _) = call(
            &app,
            "POST",
            "/v1/platform/environments/attach",
            Some(r#"{"code":"ABCD-EFGH-JKLM","name":"other"}"#),
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_web_app_choice_is_remembered_and_forgotten() {
        let base = std::env::temp_dir().join(format!("repomemo-last-{}", uuid::Uuid::new_v4()));
        let root = base.join(ENVIRONMENTS_DIR);
        assert_eq!(read_last_environment(&root), None, "nothing remembered yet");
        write_last_environment(&root, Some("server"));
        assert_eq!(read_last_environment(&root).as_deref(), Some("server"));
        write_last_environment(&root, None);
        assert_eq!(read_last_environment(&root), None);
        write_last_environment(&root, None);
        assert!(
            validate_name(LAST_ENVIRONMENT_FILE).is_err(),
            "the file is never listed as an environment"
        );
        let _ = std::fs::remove_dir_all(base);
    }

    #[tokio::test]
    async fn a_pinned_server_reports_the_environment_it_starts_with() {
        let dir = std::env::temp_dir().join(format!("repomemo-pinned-{}", uuid::Uuid::new_v4()));
        let app = crate::router(ServerConfig::for_test(dir.clone())).await.unwrap();
        let (_, body) = call(&app, "GET", "/v1/platform", None).await;
        assert_eq!(
            body["pinned_environment"],
            serde_json::json!(dir.file_name().unwrap().to_str().unwrap())
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_setting_must_name_one_folder_inside_the_root() {
        let root = std::env::temp_dir().join("repomemo-root-test").join(ENVIRONMENTS_DIR);
        assert_eq!(resolve_setting(&root, "main").unwrap(), root.join("main"));
        assert_eq!(
            resolve_setting(&root, "workspace-data/main").unwrap(),
            root.join("main")
        );
        for bad in [
            "..",
            "../main",
            "workspace-data/a/b",
            ".repomemo-server",
            "/etc",
            "workspace-data",
            "",
        ] {
            assert!(resolve_setting(&root, bad).is_err(), "{bad}");
        }
    }
}
