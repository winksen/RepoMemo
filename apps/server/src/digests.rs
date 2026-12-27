//! Digests of files (V0.14.109): the switch of a workspace, the digest of one file, and the task that has them written.

use std::time::Duration;

use axum::extract::{Path, State};
use axum::Json;
use repomemo_domain::{DigestSettings, FileDigest};
use serde::Deserialize;

use crate::{
    map_core_error, map_storage_error, require_workspace_admin, require_workspace_read, work_gate::Work, ApiError,
    AppState, AuthenticatedSubject, ManagingSubject,
};

/// How often the workspaces are looked at, and how many files of one are described before the next has its turn.
const EVERY: Duration = Duration::from_secs(60);
const AT_ONCE: usize = 5;

#[derive(Debug, Deserialize)]
pub(crate) struct DigestSettingsRequest {
    enabled: bool,
}

pub(crate) fn start(state: AppState) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(EVERY).await;
            let workspaces = state.core.list_workspaces().await.unwrap_or_default();
            for workspace in workspaces {
                let _working = state.work_gate.enter(Work::Embedding).await;
                if let Err(error) = state.core.make_digests(&workspace.id, AT_ONCE).await {
                    tracing::warn!(workspace = %workspace.id, error = %format!("{error:#}"), "Files could not be described");
                }
            }
        }
    })
}

pub(crate) async fn get_digest_settings(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
) -> Result<Json<DigestSettings>, ApiError> {
    require_workspace_admin(&state, &subject, &workspace_id).await?;
    let settings = state.core.digest_settings(&workspace_id).await;
    settings.map(Json).map_err(map_core_error)
}

pub(crate) async fn set_digest_settings(
    ManagingSubject(subject): ManagingSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    Json(request): Json<DigestSettingsRequest>,
) -> Result<Json<DigestSettings>, ApiError> {
    require_workspace_admin(&state, &subject, &workspace_id).await?;
    let saved = state.core.set_file_digests(&workspace_id, request.enabled).await;
    saved.map_err(map_core_error)?;
    let settings = state.core.digest_settings(&workspace_id).await;
    settings.map(Json).map_err(map_core_error)
}

pub(crate) async fn get_file_digest(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(artifact_id): Path<String>,
) -> Result<Json<Option<FileDigest>>, ApiError> {
    let file = state.storage.get_artifact_summary(&artifact_id).await;
    let file = file.map_err(map_storage_error)?;
    require_workspace_read(&state, &subject, &file.workspace_id).await?;
    let digest = state.storage.file_digest(&artifact_id).await;
    digest.map(Json).map_err(map_storage_error)
}

pub(crate) async fn get_folder_digest(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path((workspace_id, folder_id)): Path<(String, String)>,
) -> Result<Json<Option<FileDigest>>, ApiError> {
    require_workspace_read(&state, &subject, &workspace_id).await?;
    let digest = state.storage.folder_digest(&workspace_id, &folder_id).await;
    digest.map(Json).map_err(map_storage_error)
}

pub(crate) async fn list_names_in_files(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
) -> Result<Json<Vec<repomemo_domain::NameInFiles>>, ApiError> {
    require_workspace_read(&state, &subject, &workspace_id).await?;
    let names = state.storage.names_in_files(&workspace_id).await;
    names.map(Json).map_err(map_storage_error)
}
