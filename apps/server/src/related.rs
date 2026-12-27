//! What else is on the subject of a file (V0.14.116).

use axum::extract::{Path, State};
use axum::Json;
use repomemo_domain::RelatedItem;

use crate::{map_core_error, map_storage_error, require_workspace_read, ApiError, AppState, AuthenticatedSubject};

pub(crate) async fn list_related_items(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(artifact_id): Path<String>,
) -> Result<Json<Vec<RelatedItem>>, ApiError> {
    let file = state.storage.get_artifact_summary(&artifact_id).await;
    let file = file.map_err(map_storage_error)?;
    require_workspace_read(&state, &subject, &file.workspace_id).await?;
    let related = state.core.related_items(&file).await;
    related.map(Json).map_err(map_core_error)
}
