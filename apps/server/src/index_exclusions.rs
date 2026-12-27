//! Folders and patterns left out of a workspace's index (V0.14.141): the files stay, and are not searched.

use axum::extract::{Path, State};
use axum::Json;
use repomemo_storage::INDEX_EXCLUSIONS;
use serde::{Deserialize, Serialize};

use crate::{
    map_core_error, map_storage_error, require_workspace_admin, require_workspace_read, ApiError, AppState,
    AuthenticatedSubject, ManagingSubject,
};

const MAX_PATTERNS: usize = 100;
const MAX_PATTERN_LENGTH: usize = 300;

#[derive(Debug, Serialize)]
pub(crate) struct IndexExclusionsView {
    patterns: Vec<String>,
    /// The files a change just brought in or left out.
    changed: usize,
}

#[derive(Debug, Deserialize)]
pub(crate) struct UpdateIndexExclusionsRequest {
    patterns: Vec<String>,
}

pub(crate) async fn get_index_exclusions(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
) -> Result<Json<IndexExclusionsView>, ApiError> {
    require_workspace_read(&state, &subject, &workspace_id).await?;
    let patterns = state.storage.index_exclusions(&workspace_id).await;
    Ok(Json(IndexExclusionsView {
        patterns: patterns.map_err(map_storage_error)?,
        changed: 0,
    }))
}

pub(crate) async fn update_index_exclusions(
    ManagingSubject(subject): ManagingSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    Json(request): Json<UpdateIndexExclusionsRequest>,
) -> Result<Json<IndexExclusionsView>, ApiError> {
    require_workspace_admin(&state, &subject, &workspace_id).await?;
    let patterns = request
        .patterns
        .iter()
        .map(|pattern| pattern.trim().replace('\\', "/"))
        .filter(|pattern| !pattern.is_empty())
        .collect::<Vec<_>>();
    if patterns.len() > MAX_PATTERNS || patterns.iter().any(|pattern| pattern.len() > MAX_PATTERN_LENGTH) {
        return Err(ApiError::bad_request(
            "Use at most 100 patterns of 300 characters each.",
        ));
    }
    let changed = state.core.requeue_for_exclusions(&workspace_id, &patterns).await;
    let changed = changed.map_err(map_core_error)?;
    let saved = state
        .storage
        .set_workspace_setting(&workspace_id, INDEX_EXCLUSIONS, serde_json::json!(patterns));
    saved.await.map_err(map_storage_error)?;
    if changed > 0 {
        // A re-index already running leaves them queued for the next one.
        if let Err(error) = crate::artifacts::start_workspace_index(&state, &subject.user_id, workspace_id).await {
            tracing::info!(reason = %error.message, "Excluded files wait for the next re-index");
        }
    }
    Ok(Json(IndexExclusionsView { patterns, changed }))
}
