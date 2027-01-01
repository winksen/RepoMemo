//! What the server is and how it is doing: the overview, usage, request figures and metrics.

use super::*;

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

pub(crate) fn yes_no(value: bool) -> String {
    if value { "yes" } else { "no" }.to_owned()
}

/// A browser or tool seen calling the API.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct ClientSighting {
    pub(crate) origin: Option<String>,
    /// The `X-RepoMemo-Client` header the web client sends, such as `web`.
    pub(crate) client: Option<String>,
    pub(crate) agent: String,
    pub(crate) last_address: String,
    pub(crate) first_seen_at: String,
    pub(crate) last_seen_at: String,
    pub(crate) requests: u64,
    #[serde(skip)]
    pub(crate) last_seen: Instant,
}

pub(crate) const MAX_CLIENTS: usize = 500;

pub(crate) const TRAFFIC_MINUTES: usize = 60;

/// Request counters and the clients seen, kept in memory since startup.
#[derive(Default)]
pub(crate) struct Telemetry {
    pub(crate) clients: Mutex<HashMap<String, ClientSighting>>,
    pub(crate) requests: AtomicU64,
    pub(crate) client_errors: AtomicU64,
    pub(crate) server_errors: AtomicU64,
    pub(crate) unauthorized: AtomicU64,
    pub(crate) forbidden: AtomicU64,
    pub(crate) rate_limited: AtomicU64,
    /// Requests per minute for the last hour: (minute since the epoch, count).
    pub(crate) per_minute: Mutex<VecDeque<(u64, u64)>>,
    pub(crate) open_event_streams: AtomicUsize,
    /// Open event streams per account (review N7, M11).
    pub(crate) streams_by_user: Mutex<HashMap<String, usize>>,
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

    pub(crate) fn record(
        &self,
        status: StatusCode,
        sighting: Option<(String, Option<String>, Option<String>, String)>,
    ) {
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

    pub(crate) fn clients(&self) -> Vec<ClientSighting> {
        let mut clients = self
            .clients
            .lock()
            .map(|clients| clients.values().cloned().collect::<Vec<_>>())
            .unwrap_or_default();
        clients.sort_by_key(|client| std::cmp::Reverse(client.last_seen));
        clients
    }

    pub(crate) fn traffic(&self) -> TrafficView {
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
pub(crate) struct TrafficView {
    pub(crate) requests: u64,
    pub(crate) client_errors: u64,
    pub(crate) server_errors: u64,
    pub(crate) unauthorized: u64,
    pub(crate) forbidden: u64,
    pub(crate) rate_limited: u64,
    pub(crate) requests_last_hour: u64,
    /// Oldest first; the last entry is the current minute.
    pub(crate) requests_per_minute_last_hour: Vec<u64>,
}

/// Counts every request and notes which clients call the API. Health checks
/// from load balancers are counted but not listed as clients.
pub(crate) async fn track_requests(State(state): State<AppState>, request: Request, next: Next) -> Response {
    let sighting = sighting(&state, &request);
    let route = request.extensions().get::<axum::extract::MatchedPath>();
    // What matches no route has one name, so that a scan cannot make a thousand.
    let route = route.map_or_else(
        || "none".to_owned(),
        |route| format!("{} {}", request.method(), route.as_str()),
    );
    let started = Instant::now();
    let failed = |response: &Response| response.status().is_server_error();
    let response = crate::traces::record(&route, next.run(request), failed).await;
    repomemo_domain::timings::observe("request", &route, started.elapsed());
    state.telemetry.record(response.status(), sighting);
    response
}

/// Who sent a request: address, origin, client header and user agent.
pub(crate) fn sighting(
    state: &AppState,
    request: &Request,
) -> Option<(String, Option<String>, Option<String>, String)> {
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
pub(crate) fn describe_agent(agent: &str) -> String {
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

#[derive(Debug, Serialize)]
pub(crate) struct OverviewResponse {
    /// What needs an administrator now, a sentence each (V0.12.193).
    pub(crate) problems: Vec<String>,
    pub(crate) instance: InstanceView,
    pub(crate) statistics: SystemStatistics,
    pub(crate) storage: StorageView,
    pub(crate) background: BackgroundView,
    pub(crate) protection: ProtectionView,
    pub(crate) traffic: TrafficView,
    pub(crate) clients: Vec<ClientSighting>,
    pub(crate) logs: LogsView,
    /// The operator's folder of templates, and what became of its files (V0.2.189).
    pub(crate) template_files: crate::templates::TemplateFiles,
    /// A release newer than this server, when an administrator asked to look for one (V0.12.186).
    pub(crate) newer_version: Option<String>,
}

#[derive(Debug, Serialize)]
pub(crate) struct InstanceView {
    #[serde(flatten)]
    pub(crate) info: InstanceInfo,
    pub(crate) uptime_seconds: u64,
    pub(crate) system_admin_count: i64,
}

#[derive(Debug, Serialize)]
pub(crate) struct BucketView {
    pub(crate) url: String,
    /// New files go to the disk again.
    pub(crate) leaving: bool,
    pub(crate) moving: repomemo_storage::FileMove,
}

#[derive(Debug, Serialize)]
pub(crate) struct StorageView {
    pub(crate) database: repomemo_storage::DatabaseState,
    pub(crate) database_bytes: u64,
    pub(crate) write_ahead_log_bytes: u64,
    pub(crate) blob_bytes: i64,
    /// The bucket that keeps files; none when all are on the disk.
    pub(crate) bucket: Option<BucketView>,
    pub(crate) preview_bytes: u64,
    pub(crate) preview_count: u64,
    /// Free space on the disk of the data folder, when the platform tells.
    pub(crate) disk_free_bytes: Option<u64>,
    /// Uploads are refused below this (a run-time setting); 0 is off.
    pub(crate) disk_floor_bytes: u64,
    /// Storage one workspace may hold; 0 is unlimited.
    pub(crate) workspace_storage_bytes: u64,
    /// What the server's copies of remote repositories take (V0.2.22).
    pub(crate) remote_clone_bytes: u64,
    /// The copies, largest first.
    pub(crate) remote_clones: Vec<CloneView>,
    /// The most one copy may grow to (a run-time setting); 0 is no cap.
    pub(crate) remote_clone_limit_bytes: u64,
}

#[derive(Debug, Serialize)]
pub(crate) struct CloneView {
    pub(crate) source_id: String,
    pub(crate) workspace_id: String,
    pub(crate) name: String,
    pub(crate) bytes: u64,
}

/// What System › Overview says about the Office previews: working, off, refused or absent.
pub(crate) fn office_previews_text(converter: &crate::conversion::Converter) -> String {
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
pub(crate) struct OfficePreviewsView {
    /// Files are being converted: previews are on, LibreOffice is installed and its release accepted.
    pub(crate) available: bool,
    /// LibreOffice was found on this machine.
    pub(crate) installed: bool,
    /// `REPOMEMO_OFFICE_PREVIEWS` is on.
    pub(crate) requested: bool,
    /// Why previews are not available although they were asked for (a release that is too old, or not readable).
    pub(crate) refused: Option<String>,
    /// What `soffice --version` reported, once it has answered.
    pub(crate) version: Option<String>,
    /// LibreOffice is started inside `REPOMEMO_SOFFICE_WRAPPER`.
    pub(crate) sandboxed: bool,
}

#[derive(Debug, Serialize)]
pub(crate) struct BackgroundView {
    /// What the server does by itself, with its last and next run (V0.12.205).
    pub(crate) scheduled: Vec<crate::scheduled::ScheduledWork>,
    /// The kinds of work an administrator paused, and how many pieces of any kind run now (V0.12.142).
    pub(crate) paused: Vec<&'static str>,
    /// How the jobs of each kind went over the last seven days (V0.12.143).
    pub(crate) job_kinds: Vec<repomemo_storage::JobKindHistory>,
    pub(crate) running: usize,
    pub(crate) indexing_queued: usize,
    pub(crate) indexing_oldest_queue_seconds: Option<u64>,
    pub(crate) indexing_retries_waiting: usize,
    pub(crate) indexing_retries_scheduled: u64,
    pub(crate) embedding_workspaces_waiting: usize,
    pub(crate) embedding_oldest_queue_seconds: Option<u64>,
    pub(crate) repository_syncs_running: usize,
    pub(crate) preview_conversions_running: usize,
    /// Office previews through LibreOffice (review M10).
    pub(crate) office_previews: OfficePreviewsView,
    pub(crate) event_channels: usize,
    pub(crate) event_subscribers: usize,
    pub(crate) open_event_streams: usize,
    pub(crate) maintenance: MaintenanceStatus,
}

#[derive(Debug, Serialize)]
pub(crate) struct ProtectionView {
    pub(crate) tracked_rate_limit_keys: usize,
    pub(crate) locked_sign_in_keys: usize,
}

#[derive(Debug, Serialize)]
pub(crate) struct LogsView {
    pub(crate) capturing: bool,
    pub(crate) buffered: usize,
}

pub(crate) async fn overview(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
) -> Result<Json<OverviewResponse>, ApiError> {
    require_system_admin(&subject)?;
    let statistics = state.storage.system_statistics().await.map_err(map_storage_error)?;
    let data_dir = PathBuf::from(&state.instance.data_dir);
    let database = state.storage.database_state().await.map_err(map_storage_error)?;
    let (preview_count, preview_bytes) = std::fs::read_dir(state.converter.cache_dir())
        .map(|entries| {
            entries
                .flatten()
                .filter_map(|entry| entry.metadata().ok().filter(|metadata| metadata.is_file()))
                .fold((0, 0), |(count, bytes), metadata| (count + 1, bytes + metadata.len()))
        })
        .unwrap_or((0, 0));
    let week_ago = (chrono::Utc::now() - chrono::Duration::days(7)).to_rfc3339();
    let job_kinds = state.storage.job_history(&week_ago).await.map_err(map_storage_error)?;
    let remote_clones = state.core.remote_clone_sizes(None).await.map_err(map_storage_error)?;
    let (event_channels, event_subscribers) = state.event_bus.stats();
    let (tracked_rate_limit_keys, locked_sign_in_keys) = state.guards.stats();
    let (indexing_oldest_queue_seconds, indexing_retries_waiting, indexing_retries_scheduled) =
        state.index_queue.queue_metrics();
    Ok(Json(OverviewResponse {
        problems: crate::attention::problems(&state),
        instance: InstanceView {
            info: (*state.instance).clone(),
            uptime_seconds: state.instance.started.elapsed().as_secs(),
            system_admin_count: statistics.system_admin_count,
        },
        storage: StorageView {
            database_bytes: database.bytes,
            write_ahead_log_bytes: database.log_bytes,
            database,
            blob_bytes: statistics.blob_bytes,
            bucket: state.storage.bucket_state().map(|(url, takes_new, moving)| BucketView {
                url: url.to_owned(),
                leaving: !takes_new,
                moving,
            }),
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
            scheduled: crate::scheduled::list(&state),
            paused: state.work_gate.paused(),
            job_kinds,
            running: state.work_gate.running(),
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
        template_files: (*state.template_files()).clone(),
        newer_version: state.newer_version.lock().ok().and_then(|version| version.clone()),
    }))
}

/// The statements that took the most time today, without their values (V0.12.189).
pub(crate) async fn slow_statements(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
) -> Result<Json<Vec<repomemo_storage::SlowStatement>>, ApiError> {
    require_system_admin(&subject)?;
    Ok(Json(state.storage.slow_statements().await))
}

pub(crate) fn maintenance_status(state: &AppState) -> MaintenanceStatus {
    state
        .maintenance_status
        .lock()
        .map(|status| status.clone())
        .unwrap_or_default()
}

#[derive(Debug, Deserialize)]
pub(crate) struct UsageQuery {
    pub(crate) days: Option<i64>,
}

#[derive(Debug, Serialize)]
pub(crate) struct UsageResponse {
    pub(crate) days: i64,
    pub(crate) activity_by_day: Vec<CountByLabel>,
    pub(crate) activity_by_action: Vec<CountByLabel>,
    pub(crate) top_users: Vec<CountByLabel>,
    pub(crate) workspaces: Vec<WorkspaceUsage>,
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

/// The OpenMetrics text format (what Prometheus reads), built a metric at a
/// time. Names are fixed in code, so only label values need escaping.
#[derive(Default)]
pub(crate) struct Exposition {
    pub(crate) text: String,
}

impl Exposition {
    pub(crate) fn family(&mut self, name: &str, kind: &str, help: &str) {
        self.text
            .push_str(&format!("# TYPE {name} {kind}\n# HELP {name} {help}\n"));
    }

    pub(crate) fn escape(value: &str) -> String {
        value.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
    }

    pub(crate) fn gauge(&mut self, name: &str, help: &str, value: impl std::fmt::Display) {
        self.family(name, "gauge", help);
        self.text.push_str(&format!("{name} {value}\n"));
    }

    pub(crate) fn counter(&mut self, name: &str, help: &str, value: impl std::fmt::Display) {
        self.family(name, "counter", help);
        self.text.push_str(&format!("{name}_total {value}\n"));
    }

    /// One gauge sample per label value.
    pub(crate) fn labelled_gauge(&mut self, name: &str, help: &str, label: &str, samples: &[(String, i64)]) {
        self.family(name, "gauge", help);
        for (value, count) in samples {
            self.text
                .push_str(&format!("{name}{{{label}=\"{}\"}} {count}\n", Self::escape(value)));
        }
    }

    /// The times of one kind of work, by its label.
    pub(crate) fn times(&mut self, name: &str, help: &str, label: &str, work: &str) {
        use repomemo_domain::timings::{read, BOUNDS};
        self.family(name, "histogram", help);
        for (value, histogram) in read(work) {
            let label = format!("{label}=\"{}\"", Self::escape(&value));
            let mut so_far = 0;
            for (bound, count) in BOUNDS.iter().zip(histogram.buckets) {
                so_far += count;
                self.text
                    .push_str(&format!("{name}_bucket{{{label},le=\"{bound:?}\"}} {so_far}\n"));
            }
            self.text.push_str(&format!(
                "{name}_bucket{{{label},le=\"+Inf\"}} {count}\n{name}_count{{{label}}} {count}\n{name}_sum{{{label}}} {}\n",
                histogram.seconds,
                count = histogram.count,
            ));
        }
    }

    pub(crate) fn finish(mut self) -> String {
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
    let database = state.storage.database_state().await.map_err(map_storage_error)?;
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

    for (name, help, label, work) in [
        (
            "repomemo_http_request_seconds",
            "How long requests took, until the answer began.",
            "route",
            "request",
        ),
        (
            "repomemo_database_seconds",
            "How long statements took, with the wait for a connection.",
            "kind",
            "database",
        ),
        (
            "repomemo_queue_wait_seconds",
            "How long work waited for its turn.",
            "queue",
            "queue",
        ),
        (
            "repomemo_job_seconds",
            "How long jobs took from when they were made to their end.",
            "kind",
            "job",
        ),
        (
            "repomemo_provider_seconds",
            "How long AI providers took to answer.",
            "provider",
            "provider",
        ),
    ] {
        out.times(name, help, label, work);
    }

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
    out.gauge(
        "repomemo_linked_folders",
        "Linked folders.",
        statistics.linked_folder_count,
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

    out.gauge("repomemo_database_bytes", "Size of the database.", database.bytes);
    out.gauge(
        "repomemo_wal_bytes",
        "Size of SQLite's write-ahead log.",
        database.log_bytes,
    );
    out.gauge(
        "repomemo_database_connections",
        "Database connections this server has open.",
        u64::from(database.connections),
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
    out.counter(
        "repomemo_vector_indexes_unloaded",
        "Vector indexes unloaded to make room for others.",
        state.storage.vector_indexes_unloaded(),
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
