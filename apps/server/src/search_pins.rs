//! Pinned results (V0.14.99): administrators put a file or a memory card first for a search, and see how often it is opened.

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use repomemo_domain::SearchPin;
use serde::Deserialize;

use crate::{
    map_storage_error, require_workspace_admin, require_workspace_read, ApiError, AppState, AuthenticatedSubject,
    ManagingSubject, ReadingSubject,
};

const MAX_QUERY_CHARS: usize = 512;

#[derive(Debug, Deserialize)]
pub(crate) struct SearchPinQuery {
    /// The search; every pinned result of the workspace without it, for administrators.
    q: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct NewSearchPin {
    query: String,
    /// The file to put first, or
    artifact_id: Option<String>,
    /// the memory card.
    memory_card_id: Option<String>,
}

pub(crate) async fn list_search_pins(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    Query(asked): Query<SearchPinQuery>,
) -> Result<Json<Vec<SearchPin>>, ApiError> {
    let query = asked.q.as_deref().filter(|query| !query.trim().is_empty());
    match query {
        Some(_) => require_workspace_read(&state, &subject, &workspace_id).await?,
        None => require_workspace_admin(&state, &subject, &workspace_id).await?,
    };
    let pins = state.storage.list_search_pins(&workspace_id, query).await;
    pins.map(Json).map_err(map_storage_error)
}

pub(crate) async fn add_search_pin(
    ManagingSubject(subject): ManagingSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    Json(request): Json<NewSearchPin>,
) -> Result<StatusCode, ApiError> {
    require_workspace_admin(&state, &subject, &workspace_id).await?;
    if request.query.trim().is_empty() || request.query.chars().count() > MAX_QUERY_CHARS {
        return Err(ApiError::bad_request(format!(
            "Give the search, in at most {MAX_QUERY_CHARS} characters."
        )));
    }
    let (target, is_card) = match (&request.artifact_id, &request.memory_card_id) {
        (Some(file), None) => (file, false),
        (None, Some(card)) => (card, true),
        _ => return Err(ApiError::bad_request("Give a file or a memory card.")),
    };
    let added = state
        .storage
        .add_search_pin(&workspace_id, &request.query, target, is_card);
    added.await.map_err(map_storage_error)?;
    Ok(StatusCode::CREATED)
}

pub(crate) async fn delete_search_pin(
    ManagingSubject(subject): ManagingSubject,
    State(state): State<AppState>,
    Path((workspace_id, pin_id)): Path<(String, String)>,
) -> Result<StatusCode, ApiError> {
    require_workspace_admin(&state, &subject, &workspace_id).await?;
    let removed = state.storage.delete_search_pin(&workspace_id, &pin_id).await;
    removed.map_err(map_storage_error)?;
    Ok(StatusCode::NO_CONTENT)
}

/// Counts that a reader opened a pinned result.
pub(crate) async fn open_search_pin(
    ReadingSubject(subject): ReadingSubject,
    State(state): State<AppState>,
    Path((workspace_id, pin_id)): Path<(String, String)>,
) -> Result<StatusCode, ApiError> {
    require_workspace_read(&state, &subject, &workspace_id).await?;
    let counted = state.storage.count_search_pin(&workspace_id, &pin_id).await;
    counted.map_err(map_storage_error)?;
    Ok(StatusCode::NO_CONTENT)
}
