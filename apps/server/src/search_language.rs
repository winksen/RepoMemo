//! The language a workspace writes in (V0.14.75): a search finds a word of it by its other endings.

use axum::extract::{Path, State};
use axum::Json;
use repomemo_retrieval::words::LANGUAGES;
use repomemo_storage::WORKSPACE_LANGUAGE;
use serde::{Deserialize, Serialize};

use crate::{
    map_storage_error, require_workspace_admin, require_workspace_read, ApiError, AppState, AuthenticatedSubject,
    ManagingSubject,
};

#[derive(Debug, Serialize)]
pub(crate) struct SearchLanguageView {
    /// The languages whose word endings are known, by their two letters.
    available: Vec<String>,
    language: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct UpdateSearchLanguageRequest {
    language: String,
}

fn view(language: String) -> Json<SearchLanguageView> {
    let available = LANGUAGES.iter().map(|(code, ..)| (*code).to_owned()).collect();
    Json(SearchLanguageView { available, language })
}

pub(crate) async fn get_search_language(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
) -> Result<Json<SearchLanguageView>, ApiError> {
    require_workspace_read(&state, &subject, &workspace_id).await?;
    let languages = state.storage.word_languages(&workspace_id).await;
    Ok(view(languages.map_err(map_storage_error)?.remove(0)))
}

pub(crate) async fn update_search_language(
    ManagingSubject(subject): ManagingSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    Json(request): Json<UpdateSearchLanguageRequest>,
) -> Result<Json<SearchLanguageView>, ApiError> {
    require_workspace_admin(&state, &subject, &workspace_id).await?;
    if !LANGUAGES.iter().any(|(code, ..)| *code == request.language) {
        return Err(ApiError::bad_request(
            "The word endings of this language are not known.",
        ));
    }
    let chosen = serde_json::json!(request.language);
    let saved = state
        .storage
        .set_workspace_setting(&workspace_id, WORKSPACE_LANGUAGE, chosen);
    saved.await.map_err(map_storage_error)?;
    Ok(view(request.language))
}
