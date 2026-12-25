//! A person's own keys for the cloud providers of the model catalog (V0.13.66), where the operator allows them. A key is written and
//! removed by its owner alone; nothing, an administrator's page included, shows it or says who has one.

use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};

use crate::{map_storage_error, ApiError, AppState, AuthenticatedSubject, ManagingSubject};

#[derive(Debug, Serialize)]
pub(crate) struct OwnKeys {
    allowed: bool,
    connections: Vec<OwnKeyConnection>,
}

#[derive(Debug, Serialize)]
pub(crate) struct OwnKeyConnection {
    id: String,
    name: String,
    has_own_key: bool,
}

#[derive(Debug, Deserialize)]
pub(crate) struct OwnKeyRequest {
    api_key: String,
}

/// `GET /v1/profile/ai-keys`: the cloud providers a key can be given for, and whether the caller gave one.
pub(crate) async fn list_own_ai_keys(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
) -> Result<Json<OwnKeys>, ApiError> {
    if !state.settings().personal_ai_keys {
        return Ok(Json(OwnKeys {
            allowed: false,
            connections: Vec::new(),
        }));
    }
    let own = state
        .storage
        .own_ai_key_connections(&subject.user_id)
        .await
        .map_err(map_storage_error)?;
    let connections = state
        .storage
        .list_cairn_connections()
        .await
        .map_err(map_storage_error)?;
    Ok(Json(OwnKeys {
        allowed: true,
        connections: connections
            .into_iter()
            .filter(|connection| connection.locality == "cloud" && connection.is_usable())
            .map(|connection| OwnKeyConnection {
                has_own_key: own.contains(&connection.id),
                id: connection.id,
                name: connection.name,
            })
            .collect(),
    }))
}

/// `PUT /v1/profile/ai-keys/{connection_id}`: tries the key at the provider and keeps it unless it is refused.
pub(crate) async fn save_own_ai_key(
    ManagingSubject(subject): ManagingSubject,
    State(state): State<AppState>,
    Path(connection_id): Path<String>,
    Json(request): Json<OwnKeyRequest>,
) -> Result<StatusCode, ApiError> {
    if !state.settings().personal_ai_keys {
        return Err(ApiError::forbidden_because(
            "This server does not take keys of people's own.",
        ));
    }
    let key = request.api_key.trim();
    // `file:` names a file of the operator's (V0.13.50), which is no key of a person's.
    if key.is_empty() || key.starts_with("file:") {
        return Err(ApiError::bad_request("Enter a key."));
    }
    let connection = state
        .storage
        .get_cairn_connection(&connection_id)
        .await
        .map_err(map_storage_error)?;
    if connection.locality != "cloud" || !connection.is_usable() {
        return Err(ApiError::bad_request("This provider is not in use."));
    }
    let report = repomemo_ai::probe_connection(&connection.kind, Some(&connection.base_url), Some(key), None)
        .await
        .map_err(|error| ApiError::bad_request(error.to_string()))?;
    if report.key_accepted == Some(false) {
        return Err(ApiError::bad_request("The provider refused this key."));
    }
    state
        .storage
        .save_own_ai_key(&subject.user_id, &connection_id, key)
        .await
        .map_err(map_storage_error)?;
    Ok(StatusCode::NO_CONTENT)
}

/// `DELETE /v1/profile/ai-keys/{connection_id}`: works while keys are not allowed too, so that one can always be taken back.
pub(crate) async fn remove_own_ai_key(
    ManagingSubject(subject): ManagingSubject,
    State(state): State<AppState>,
    Path(connection_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    state
        .storage
        .delete_own_ai_key(&subject.user_id, &connection_id)
        .await
        .map_err(map_storage_error)?;
    Ok(StatusCode::NO_CONTENT)
}
