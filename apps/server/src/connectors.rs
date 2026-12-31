//! Connectors: trackers whose issues become evidence (roadmap F17, V0.2.27).
//!
//! The reading itself lives in `RepoMemoCore`; this layer decides who may
//! connect and sync what, runs syncs in the background so a request never
//! waits on a tracker, and follows the trackers on the same interval as
//! repository polling.

use std::{
    collections::HashSet,
    sync::{Arc, Mutex},
    time::Duration,
};

use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use repomemo_api::RepoMemoCore;
use repomemo_domain::{ConnectorAccessCheck, ConnectorSource, ConnectorSyncReport, IndexingJobStatus};
use serde::{Deserialize, Serialize};

use crate::{
    embedding::EmbeddingQueue,
    record_workspace_activity, require_workspace_admin, require_workspace_read, require_workspace_write,
    system::SettingsCell,
    work_gate::{Work, WorkGate},
    ApiError, AppState, AuthenticatedSubject, ManagingSubject,
};

/// Runs connector syncs in the background, one at a time across the server,
/// and never two for the same connector.
#[derive(Clone)]
pub(crate) struct ConnectorRunner {
    core: RepoMemoCore,
    embeddings: EmbeddingQueue,
    running: Arc<Mutex<HashSet<String>>>,
    turns: crate::turns::Turns,
    runtime: Arc<SettingsCell>,
    gate: WorkGate,
}

impl ConnectorRunner {
    pub(crate) fn new(
        core: RepoMemoCore,
        embeddings: EmbeddingQueue,
        runtime: Arc<SettingsCell>,
        gate: WorkGate,
    ) -> Self {
        Self {
            core,
            embeddings,
            running: Arc::new(Mutex::new(HashSet::new())),
            turns: Default::default(),
            runtime,
            gate,
        }
    }

    fn is_running(&self, source_id: &str) -> bool {
        self.running
            .lock()
            .map(|running| running.contains(source_id))
            .unwrap_or(true)
    }

    fn forget(&self, source_id: &str) {
        if let Ok(mut running) = self.running.lock() {
            running.remove(source_id);
        }
    }

    /// Queues a sync. Returns `None` when one is already running.
    pub(crate) async fn start(
        &self,
        source: &ConnectorSource,
        actor_user_id: Option<String>,
    ) -> anyhow::Result<Option<IndexingJobStatus>> {
        // An archived workspace is not synced by itself (a person cannot ask: the route refuses).
        if actor_user_id.is_none() && self.core.storage().workspace_is_archived(&source.workspace_id).await? {
            return Ok(None);
        }
        // Evidence held back for lost access is not refreshed until an
        // administrator has released it.
        if source.quarantine.is_some() {
            repomemo_domain::bail_conflict!(
                "{} is in quarantine: access to its source was lost. Release it once the access is back.",
                source.name
            );
        }
        // A tracker that asked to wait is not asked again before it is over.
        if let Some(until) = source.paused_until.as_deref() {
            if chrono::DateTime::parse_from_rfc3339(until).is_ok_and(|until| until > chrono::Utc::now()) {
                repomemo_domain::bail_conflict!(
                    "{} is paused until {until}: {}",
                    source.name,
                    source.paused_reason.as_deref().unwrap_or("the tracker's rate limit")
                );
            }
        }
        let newly_running = self
            .running
            .lock()
            .map(|mut running| running.insert(source.id.clone()))
            .unwrap_or(false);
        if !newly_running {
            return Ok(None);
        }
        if let Err(reason) =
            crate::quotas::room_for_sync(&self.core, &self.runtime.current(), &source.workspace_id).await
        {
            self.forget(&source.id);
            repomemo_domain::bail_conflict!("{reason}");
        }
        let job = match self.core.begin_connector_sync(&source.id).await {
            Ok(job) => job,
            Err(error) => {
                self.forget(&source.id);
                return Err(error);
            }
        };
        if let Some(actor) = actor_user_id.as_deref() {
            // A failure to record the starter only leaves the job to administrators.
            let _ = self.core.storage().set_job_started_by(&job.id, actor).await;
        }
        let runner = self.clone();
        let source = source.clone();
        let job_id = job.id.clone();
        tokio::spawn(async move {
            let mut job_id = job_id;
            loop {
                let turn = runner.turns.take(&source.workspace_id).await;
                let working = runner.gate.enter(Work::Sync).await;
                let about = format!(
                    "workspace_id={} source_id={} job_id={job_id}",
                    source.workspace_id, source.id
                );
                let result =
                    crate::request_id::work(about.clone(), runner.core.run_connector_sync(&source.id, &job_id)).await;
                drop((working, turn));
                // A sync stops at its allowance of pages and requests: the next one goes on from the cursor, while it
                // still brings something (V0.14.137). A rate limit pauses it and the next poll resumes.
                let goes_on = matches!(&result, Ok(report) if report.more_to_fetch && report.added + report.updated + report.removed > 0);
                // Its job has ended, so another sync may start while the activity is written, as for a repository (V0.15.42).
                if !goes_on {
                    runner.forget(&source.id);
                }
                crate::request_id::work(about, runner.finish(&source, actor_user_id.as_deref(), result)).await;
                if !goes_on {
                    break;
                }
                match runner.core.begin_connector_sync(&source.id).await {
                    Ok(next) => job_id = next.id,
                    Err(error) => {
                        tracing::warn!(connector = %source.name, error = %format!("{error:#}"), "A sync could not be continued");
                        runner.forget(&source.id);
                        break;
                    }
                }
            }
        });
        Ok(Some(job))
    }

    async fn finish(
        &self,
        source: &ConnectorSource,
        actor_user_id: Option<&str>,
        result: anyhow::Result<ConnectorSyncReport>,
    ) {
        let (action, summary) = match result {
            Ok(report) => {
                if report.indexed > 0 {
                    self.embeddings.request(&source.workspace_id);
                }
                // A background sync that found nothing new is not news.
                if report.added + report.updated + report.removed == 0 && actor_user_id.is_none() {
                    return;
                }
                (
                    "connector_synced",
                    format!(
                        "Synced {}: {} added, {} updated, {} unchanged{}.",
                        source.name,
                        report.added,
                        report.updated,
                        report.unchanged,
                        if report.removed > 0 {
                            format!(", {} removed", report.removed)
                        } else {
                            String::new()
                        }
                    ),
                )
            }
            Err(error) => {
                tracing::warn!(connector = %source.name, error = %format!("{error:#}"), "Connector sync failed");
                ("connector_sync_failed", format!("Syncing {} failed.", source.name))
            }
        };
        self.emit_outcome(source, action).await;
        if let Err(error) = self
            .core
            .storage()
            .record_workspace_activity(
                &source.workspace_id,
                actor_user_id,
                action,
                "connector",
                Some(&source.id),
                &summary,
            )
            .await
        {
            tracing::error!(error = %error, "Failed to record connector activity");
        }
    }

    /// Queues the outbound events of a sync's outcome: identifiers and counts, no titles or text.
    async fn emit_outcome(&self, source: &ConnectorSource, action: &str) {
        let data = serde_json::json!({ "connector_id": source.id });
        if action == "connector_synced" {
            crate::outbound::emit(&self.core, &source.workspace_id, "connector.sync_completed", data).await;
            return;
        }
        crate::outbound::emit(&self.core, &source.workspace_id, "connector.sync_failed", data).await;
        if let Ok(held) = self.core.connector_source(&source.id).await {
            if let Some(held) = held.quarantine {
                let data = serde_json::json!({ "connector_id": source.id, "reason": held.reason, "items": held.items });
                crate::outbound::emit(&self.core, &source.workspace_id, "connector.quarantined", data).await;
            }
        }
    }

    /// Follows every connector on the repository polling interval (which a
    /// system administrator can change or turn off at run time).
    pub(crate) fn start_polling(
        &self,
        interval: impl Fn() -> Option<Duration> + Send + 'static,
    ) -> tokio::task::JoinHandle<()> {
        let runner = self.clone();
        tokio::spawn(async move {
            loop {
                let Some(wait) = interval() else {
                    tokio::time::sleep(Duration::from_secs(60)).await;
                    continue;
                };
                tokio::time::sleep(wait).await;
                if interval().is_none() {
                    continue;
                }
                let Ok(ids) = runner.core.list_all_connector_ids().await else {
                    continue;
                };
                crate::scheduled::ended(crate::scheduled::CONNECTORS, format!("{} looked at", ids.len()));
                for id in ids {
                    if runner.is_running(&id) {
                        continue;
                    }
                    let Ok(source) = runner.core.connector_source(&id).await else {
                        continue;
                    };
                    // One that failed is left for a person to look at, and
                    // one that was refused waits for a new token.
                    if source.status == "error" || source.last_synced_at.is_none() || source.quarantine.is_some() {
                        continue;
                    }
                    if source.status == "paused" && source.paused_until.is_none() {
                        continue;
                    }
                    if let Err(error) = runner.start(&source, None).await {
                        tracing::debug!(connector = %source.name, error = %format!("{error:#}"), "A connector was not synced");
                    }
                }
            }
        })
    }
}

#[derive(Debug, Serialize)]
pub(crate) struct ConnectorsResponse {
    connectors: Vec<ConnectorSource>,
}

/// A token as it arrives: it prints as nothing.
#[derive(Deserialize)]
#[serde(transparent)]
pub(crate) struct SecretText(String);

impl std::fmt::Debug for SecretText {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("<hidden>")
    }
}

#[derive(Debug, Deserialize)]
pub(crate) struct ConnectorLinkRequest {
    /// The tracker's address, such as `https://github.com/acme/app` or
    /// `https://gitlab.com/group/project`.
    link: String,
    /// `github` or `gitlab`; without it the address tells.
    #[serde(default)]
    provider: Option<String>,
    name: Option<String>,
    /// A read-only token, for a private repository or a higher rate limit.
    #[serde(default)]
    token: Option<SecretText>,
    /// The administrator's explicit approval to share what is copied with
    /// every member of the workspace (V0.8.1). Connecting is refused without it.
    #[serde(default)]
    approve_sharing: bool,
}

#[derive(Debug, Deserialize)]
pub(crate) struct ConnectorTokenRequest {
    token: SecretText,
}

#[derive(Debug, Serialize)]
pub(crate) struct ConnectorSyncResponse {
    connector: ConnectorSource,
    job: Option<IndexingJobStatus>,
}

fn map_error(error: anyhow::Error) -> ApiError {
    crate::map_storage_error(error)
}

async fn load(state: &AppState, source_id: &str) -> Result<ConnectorSource, ApiError> {
    state.core.connector_source(source_id).await.map_err(map_error)
}

pub(crate) async fn list_connectors(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
) -> Result<Json<ConnectorsResponse>, ApiError> {
    require_workspace_read(&state, &subject, &workspace_id).await?;
    let connectors = state.core.list_connectors(&workspace_id).await.map_err(map_error)?;
    Ok(Json(ConnectorsResponse { connectors }))
}

pub(crate) async fn check_connector(
    ManagingSubject(subject): ManagingSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    Json(request): Json<ConnectorLinkRequest>,
) -> Result<Json<ConnectorAccessCheck>, ApiError> {
    require_workspace_admin(&state, &subject, &workspace_id).await?;
    state
        .core
        .check_tracker_link(
            &workspace_id,
            &request.link,
            request.provider.as_deref(),
            request.token.as_ref().map(|token| token.0.as_str()),
        )
        .await
        .map(Json)
        .map_err(map_error)
}

pub(crate) async fn connect_connector(
    ManagingSubject(subject): ManagingSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    Json(request): Json<ConnectorLinkRequest>,
) -> Result<(StatusCode, Json<ConnectorSyncResponse>), ApiError> {
    require_workspace_admin(&state, &subject, &workspace_id).await?;
    let connector = state
        .core
        .connect_tracker(
            &workspace_id,
            &request.link,
            request.provider.as_deref(),
            request.name,
            request.token.map(|token| token.0),
            request.approve_sharing.then_some(subject.user_id.as_str()),
        )
        .await
        .map_err(map_error)?;
    record_workspace_activity(
        &state,
        &workspace_id,
        &subject.user_id,
        "connector_connected",
        "connector",
        Some(&connector.id),
        format!(
            "Connected {} and approved sharing it with the workspace.",
            connector.name
        ),
    )
    .await;
    let job = state
        .connector_sync
        .start(&connector, Some(subject.user_id.clone()))
        .await
        .map_err(map_error)?;
    let connector = load(&state, &connector.id).await?;
    Ok((StatusCode::CREATED, Json(ConnectorSyncResponse { connector, job })))
}

pub(crate) async fn get_connector(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(source_id): Path<String>,
) -> Result<Json<ConnectorSource>, ApiError> {
    let connector = load(&state, &source_id).await?;
    require_workspace_read(&state, &subject, &connector.workspace_id).await?;
    Ok(Json(connector))
}

pub(crate) async fn sync_connector(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(source_id): Path<String>,
) -> Result<Json<ConnectorSyncResponse>, ApiError> {
    let connector = load(&state, &source_id).await?;
    require_workspace_write(&state, &subject, &connector.workspace_id).await?;
    let job = state
        .connector_sync
        .start(&connector, Some(subject.user_id.clone()))
        .await
        .map_err(map_error)?
        .ok_or_else(|| ApiError::conflict("This connector is already syncing."))?;
    let connector = load(&state, &source_id).await?;
    Ok(Json(ConnectorSyncResponse {
        connector,
        job: Some(job),
    }))
}

/// Lets a quarantined connector's evidence be served again, after the source
/// answers for the partition with the stored token (V0.8.2).
pub(crate) async fn release_connector(
    ManagingSubject(subject): ManagingSubject,
    State(state): State<AppState>,
    Path(source_id): Path<String>,
) -> Result<Json<ConnectorSource>, ApiError> {
    let connector = load(&state, &source_id).await?;
    require_workspace_admin(&state, &subject, &connector.workspace_id).await?;
    let released = state
        .core
        .release_connector_quarantine(&source_id)
        .await
        .map_err(map_error)?;
    record_workspace_activity(
        &state,
        &connector.workspace_id,
        &subject.user_id,
        "connector_released",
        "connector",
        Some(&source_id),
        format!("Released the quarantine of {}.", connector.name),
    )
    .await;
    crate::outbound::emit(
        &state.core,
        &connector.workspace_id,
        "connector.released",
        serde_json::json!({ "connector_id": source_id }),
    )
    .await;
    Ok(Json(released))
}

/// Replaces the token. The new one is tried against the tracker first.
pub(crate) async fn set_connector_token(
    ManagingSubject(subject): ManagingSubject,
    State(state): State<AppState>,
    Path(source_id): Path<String>,
    Json(request): Json<ConnectorTokenRequest>,
) -> Result<Json<ConnectorSource>, ApiError> {
    let connector = load(&state, &source_id).await?;
    require_workspace_admin(&state, &subject, &connector.workspace_id).await?;
    if request.token.0.trim().is_empty() {
        return Err(ApiError::bad_request("Enter the token."));
    }
    state
        .core
        .set_connector_token(&source_id, &request.token.0, Some(&subject.user_id))
        .await
        .map_err(map_error)?;
    record_workspace_activity(
        &state,
        &connector.workspace_id,
        &subject.user_id,
        "connector_token_changed",
        "connector",
        Some(&source_id),
        format!("Replaced the access token of {}.", connector.name),
    )
    .await;
    load(&state, &source_id).await.map(Json)
}

pub(crate) async fn delete_connector(
    ManagingSubject(subject): ManagingSubject,
    State(state): State<AppState>,
    Path(source_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let connector = load(&state, &source_id).await?;
    require_workspace_admin(&state, &subject, &connector.workspace_id).await?;
    if connector.active_job.is_some() || state.connector_sync.is_running(&source_id) {
        return Err(ApiError::conflict(
            "This connector is syncing. Wait for it to finish before removing it.",
        ));
    }
    state.core.remove_connector(&source_id).await.map_err(map_error)?;
    record_workspace_activity(
        &state,
        &connector.workspace_id,
        &subject.user_id,
        "connector_removed",
        "connector",
        Some(&source_id),
        format!(
            "Removed {} and its {} items.",
            connector.name,
            connector.open_items + connector.closed_items
        ),
    )
    .await;
    Ok(StatusCode::NO_CONTENT)
}
