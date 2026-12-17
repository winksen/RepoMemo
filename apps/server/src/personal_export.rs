//! `GET /v1/me/export`: everything the server holds about the signed-in person, as one JSON file (V0.11.463).

use axum::{
    extract::State,
    http::{header, HeaderMap, HeaderValue},
    response::IntoResponse,
    Json,
};

use crate::{consume_heavy_quota, map_storage_error, ApiError, AppState, SessionSubject};

/// Browser session only (a token cannot take the whole account out); the person's own records, by their user id.
pub(crate) async fn export_my_data(
    SessionSubject(subject): SessionSubject,
    State(state): State<AppState>,
) -> Result<impl IntoResponse, ApiError> {
    consume_heavy_quota(&state, &subject)?;
    let workspaces = crate::agent::readable_workspace_ids(&state, &subject).await?;
    let data = state
        .storage
        .personal_data(&subject.user_id, &workspaces)
        .await
        .map_err(map_storage_error)?;
    tracing::info!(target: "audit", user_id = %subject.user_id, "Personal data exported");
    let mut headers = HeaderMap::new();
    headers.insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_static("attachment; filename=\"repomemo-my-data.json\""),
    );
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    Ok((headers, Json(data)))
}
