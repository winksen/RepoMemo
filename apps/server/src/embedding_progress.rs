//! How far the vectors of a workspace are, and stopping them (V0.14.108).

use axum::extract::{Path, State};
use axum::Json;
use repomemo_domain::EmbeddingProgress;
use serde::Deserialize;

use crate::{map_core_error, require_workspace_admin, ApiError, AppState, AuthenticatedSubject, ManagingSubject};

#[derive(Debug, Deserialize)]
pub(crate) struct StopEmbeddingRequest {
    stopped: bool,
}

pub(crate) async fn get_embedding_progress(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
) -> Result<Json<EmbeddingProgress>, ApiError> {
    require_workspace_admin(&state, &subject, &workspace_id).await?;
    let progress = state.core.embedding_progress(&workspace_id).await;
    progress.map(Json).map_err(map_core_error)
}

pub(crate) async fn stop_embedding(
    ManagingSubject(subject): ManagingSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    Json(request): Json<StopEmbeddingRequest>,
) -> Result<Json<EmbeddingProgress>, ApiError> {
    require_workspace_admin(&state, &subject, &workspace_id).await?;
    let changed = state.core.stop_embedding(&workspace_id, request.stopped).await;
    changed.map_err(map_core_error)?;
    if !request.stopped {
        state.embedding_queue.request(&workspace_id);
    }
    let progress = state.core.embedding_progress(&workspace_id).await;
    progress.map(Json).map_err(map_core_error)
}
