//! What a ZIP archive kept as evidence holds, and one of its files (V0.14.156).

use axum::extract::{Path, Query, State};
use axum::Json;
use repomemo_domain::DocumentPreview;
use serde::{Deserialize, Serialize};

use crate::{map_storage_error, require_workspace_read, ApiError, AppState, AuthenticatedSubject};

/// The most files listed.
const LISTED: usize = 2_000;

#[derive(Debug, Serialize)]
pub(crate) struct ArchiveEntryView {
    name: String,
    size_bytes: u64,
    opens: bool,
}

#[derive(Debug, Serialize)]
pub(crate) struct ArchiveView {
    entries: Vec<ArchiveEntryView>,
    total: usize,
}

#[derive(Debug, Deserialize)]
pub(crate) struct ArchiveEntryQuery {
    name: String,
}

async fn archive_bytes(
    state: &AppState,
    subject: &AuthenticatedSubject,
    artifact_id: &str,
) -> Result<Vec<u8>, ApiError> {
    let summary = state
        .storage
        .get_artifact_summary(artifact_id)
        .await
        .map_err(|_| ApiError::bad_request("Artifact was not found."))?;
    require_workspace_read(state, subject, &summary.workspace_id).await?;
    crate::consume_heavy_quota(state, subject)?;
    state
        .storage
        .read_artifact_blob(artifact_id)
        .await
        .map_err(map_storage_error)
}

fn unreadable(error: anyhow::Error) -> ApiError {
    ApiError::bad_request(format!("The archive could not be read: {error:#}."))
}

pub(crate) async fn list_archive(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(artifact_id): Path<String>,
) -> Result<Json<ArchiveView>, ApiError> {
    let bytes = archive_bytes(&state, &subject, &artifact_id).await?;
    let entries = repomemo_api::archive_entries(&bytes).map_err(unreadable)?;
    let total = entries.len();
    let entries = entries
        .into_iter()
        .take(LISTED)
        .map(|entry| ArchiveEntryView {
            name: entry.name,
            size_bytes: entry.size_bytes,
            opens: entry.opens,
        })
        .collect();
    Ok(Json(ArchiveView { entries, total }))
}

pub(crate) async fn preview_archive_entry(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(artifact_id): Path<String>,
    Query(query): Query<ArchiveEntryQuery>,
) -> Result<Json<DocumentPreview>, ApiError> {
    let bytes = archive_bytes(&state, &subject, &artifact_id).await?;
    let preview = tokio::task::spawn_blocking(move || repomemo_api::archive_entry_preview(&bytes, &query.name))
        .await
        .map_err(|error| unreadable(error.into()))?;
    preview.map(Json).map_err(unreadable)
}
