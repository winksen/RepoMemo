//! Text recognition of scans (V0.14.22): finding Tesseract, and the languages a workspace reads its scans in.

use axum::extract::{Path, State};
use axum::Json;
use repomemo_api::{TextRecognizer, RECOGNITION_LANGUAGES};
use serde::{Deserialize, Serialize};

use crate::{
    map_storage_error, require_workspace_admin, require_workspace_read, ApiError, AppState, AuthenticatedSubject,
    ManagingSubject,
};

/// `REPOMEMO_TESSERACT`: a path, or `auto` to look for the program. Nothing reads uploaded pictures until the operator says so, as for
/// LibreOffice.
pub(crate) async fn find_recognizer(setting: Option<String>) -> Option<TextRecognizer> {
    let setting = setting?;
    let looked_for = setting.clone();
    let found = tokio::task::spawn_blocking(move || match looked_for.as_str() {
        "auto" => TextRecognizer::find(),
        path => TextRecognizer::at(std::path::Path::new(path)),
    });
    let found = found.await.ok().flatten();
    match &found {
        Some(recognizer) => {
            tracing::info!(languages = ?recognizer.languages(), "Text recognition is on: scans are read with Tesseract")
        }
        None => {
            tracing::warn!(%setting, "REPOMEMO_TESSERACT is set but Tesseract does not answer: scans stay without text")
        }
    }
    found
}

#[derive(Debug, Serialize)]
pub(crate) struct TextRecognitionView {
    /// What this server can read; empty when it reads no scans.
    available: Vec<String>,
    /// What the workspace chose; empty for the server's own choice.
    languages: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct UpdateTextRecognitionRequest {
    languages: Vec<String>,
}

fn available(state: &AppState) -> Vec<String> {
    state
        .core
        .text_recognizer()
        .map(|one| one.languages().to_vec())
        .unwrap_or_default()
}

pub(crate) async fn get_text_recognition(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
) -> Result<Json<TextRecognitionView>, ApiError> {
    require_workspace_read(&state, &subject, &workspace_id).await?;
    let languages = state
        .core
        .recognition_languages(&workspace_id)
        .await
        .map_err(map_storage_error)?;
    Ok(Json(TextRecognitionView {
        available: available(&state),
        languages,
    }))
}

pub(crate) async fn update_text_recognition(
    ManagingSubject(subject): ManagingSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    Json(request): Json<UpdateTextRecognitionRequest>,
) -> Result<Json<TextRecognitionView>, ApiError> {
    require_workspace_admin(&state, &subject, &workspace_id).await?;
    let available = available(&state);
    if let Some(unknown) = request.languages.iter().find(|language| !available.contains(language)) {
        return Err(ApiError::bad_request(format!(
            "This server cannot read scans in \"{unknown}\"."
        )));
    }
    state
        .storage
        .set_workspace_setting(
            &workspace_id,
            RECOGNITION_LANGUAGES,
            serde_json::json!(request.languages),
        )
        .await
        .map_err(map_storage_error)?;
    Ok(Json(TextRecognitionView {
        available,
        languages: request.languages,
    }))
}
