//! The questions a workspace checks its search with (V0.14.7): administrators keep them, each with the file it should find, and
//! run them to see whether a change of files, of settings or of version made search better or worse.

use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use repomemo_domain::SearchCheck;
use serde::Deserialize;

use crate::{
    map_core_error, map_storage_error, require_workspace_admin, security::consume_heavy_quota, ApiError, AppState,
    AuthenticatedSubject, ManagingSubject,
};

const MAX_QUERY_CHARS: usize = 512;
/// Every question is a search, a few at a time.
const RUN_BUDGET: std::time::Duration = std::time::Duration::from_secs(60);

#[derive(Debug, Deserialize)]
pub(crate) struct NewSearchCheck {
    query: String,
    /// The file the question should find.
    artifact_id: String,
}

async fn kept(state: &AppState, workspace_id: &str) -> Result<Json<Vec<SearchCheck>>, ApiError> {
    let checks = state.storage.list_search_checks(workspace_id).await;
    checks.map(Json).map_err(map_storage_error)
}

pub(crate) async fn list_search_checks(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
) -> Result<Json<Vec<SearchCheck>>, ApiError> {
    require_workspace_admin(&state, &subject, &workspace_id).await?;
    kept(&state, &workspace_id).await
}

/// Keeps a question, and answers with all of them.
pub(crate) async fn add_search_check(
    ManagingSubject(subject): ManagingSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    Json(request): Json<NewSearchCheck>,
) -> Result<(StatusCode, Json<Vec<SearchCheck>>), ApiError> {
    require_workspace_admin(&state, &subject, &workspace_id).await?;
    let query = request.query.trim();
    if query.is_empty() || query.chars().count() > MAX_QUERY_CHARS {
        return Err(ApiError::bad_request(format!(
            "Write the question, in at most {MAX_QUERY_CHARS} characters."
        )));
    }
    state
        .storage
        .add_search_check(&workspace_id, query, &request.artifact_id)
        .await
        .map_err(map_storage_error)?;
    Ok((StatusCode::CREATED, kept(&state, &workspace_id).await?))
}

pub(crate) async fn delete_search_check(
    ManagingSubject(subject): ManagingSubject,
    State(state): State<AppState>,
    Path((workspace_id, check_id)): Path<(String, String)>,
) -> Result<StatusCode, ApiError> {
    require_workspace_admin(&state, &subject, &workspace_id).await?;
    state
        .storage
        .delete_search_check(&workspace_id, &check_id)
        .await
        .map_err(map_storage_error)?;
    Ok(StatusCode::NO_CONTENT)
}

/// Searches every question as the search page would and keeps the place of its file.
pub(crate) async fn run_search_checks(
    ManagingSubject(subject): ManagingSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
) -> Result<Json<Vec<SearchCheck>>, ApiError> {
    require_workspace_admin(&state, &subject, &workspace_id).await?;
    consume_heavy_quota(&state, &subject)?;
    tokio::time::timeout(RUN_BUDGET, state.core.run_search_checks(&workspace_id))
        .await
        .map_err(|_| {
            ApiError::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "search_checks_slow",
                "The questions took longer than a minute. The last places are kept.",
            )
        })?
        .map_err(map_core_error)?;
    kept(&state, &workspace_id).await
}
