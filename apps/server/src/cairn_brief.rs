//! A workspace's CAIRN brief (V0.9.156): its state for everyone who can open the workspace, and, for the workspace's owners and admins, its
//! sections and the actions that move it: prepare, edit a section, approve and reject. Only an approved brief opens CAIRN in the
//! workspace. A person who cannot sign off sees the state and nothing of what is written. Each change is a workspace activity event.

use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use repomemo_domain::WorkspaceRole;
use repomemo_storage::{BriefState, CairnBrief, BRIEF_SECTIONS, BRIEF_SECTION_CHARS};
use serde::{Deserialize, Serialize};

use crate::{
    agent::text_provider, cairn_init, map_storage_error, require_workspace_admin, require_workspace_read, ApiError,
    AppState, AuthenticatedSubject,
};

#[derive(Debug, Serialize)]
pub(crate) struct BriefStatus {
    /// `none`, `preparing`, `ready`, `failed`, `rejected` or `approved`: the brief in force when there is one, else the latest draft.
    state: &'static str,
    /// CAIRN waits for a brief here: the workspace has a text model and no approved brief.
    required: bool,
    /// The person may read the sections and sign off.
    can_sign: bool,
    /// The brief in force. Only for people who can sign off.
    approved: Option<CairnBrief>,
    /// The draft after it, if any. Only for people who can sign off.
    draft: Option<CairnBrief>,
    /// Why the latest draft failed. Only for people who can sign off.
    error: Option<String>,
    /// How much of the workspace changed since the brief in force was approved. Only for people who can sign off.
    changes_since: Option<i64>,
    /// How far the files moved on since it was approved. Only for people who can sign off.
    drift: Option<BriefDrift>,
}

/// The share of a workspace's files, added or retired since the brief was approved, from which the brief may be out of date.
const DRIFT_SHARE: f64 = 0.2;

/// How far a workspace moved on from its approved brief (V0.11.295).
#[derive(Debug, Serialize, PartialEq)]
pub(crate) struct BriefDrift {
    added: i64,
    retired: i64,
    files: i64,
    drifted: bool,
}

/// Whether the files added and retired are a fifth or more of the workspace's files. A workspace with no file has not drifted.
pub(crate) fn drift_of(added: i64, retired: i64, files: i64) -> BriefDrift {
    BriefDrift {
        added,
        retired,
        files,
        drifted: files > 0 && (added + retired) as f64 >= DRIFT_SHARE * files as f64,
    }
}

fn state_name(state: BriefState) -> &'static str {
    state.as_str()
}

fn can_sign(role: &WorkspaceRole) -> bool {
    matches!(role, WorkspaceRole::Owner | WorkspaceRole::Admin)
}

/// The status of a workspace's brief as a person who can or cannot sign off sees it.
pub(crate) async fn status_for(state: &AppState, workspace_id: &str, signer: bool) -> Result<BriefStatus, ApiError> {
    let approved = state
        .storage
        .current_cairn_brief(workspace_id)
        .await
        .map_err(map_storage_error)?;
    let draft = state
        .storage
        .draft_cairn_brief(workspace_id)
        .await
        .map_err(map_storage_error)?;
    let overall = match (&approved, &draft) {
        (Some(_), _) => "approved",
        (None, Some(draft)) => state_name(draft.state),
        (None, None) => "none",
    };
    let required = is_held(state, workspace_id).await?;
    let error = draft.as_ref().and_then(|draft| draft.error.clone());
    let changes_since = match (&approved, signer) {
        (Some(approved), true) => Some(
            state
                .storage
                .brief_changes_since(
                    workspace_id,
                    approved.approved_at.as_deref().unwrap_or(&approved.created_at),
                )
                .await
                .map_err(map_storage_error)?,
        ),
        _ => None,
    };
    let drift = match (&approved, signer) {
        (Some(approved), true) => {
            let (added, retired, files) = state
                .storage
                .brief_drift_counts(
                    workspace_id,
                    approved.approved_at.as_deref().unwrap_or(&approved.created_at),
                )
                .await
                .map_err(map_storage_error)?;
            Some(drift_of(added, retired, files))
        }
        _ => None,
    };
    Ok(BriefStatus {
        state: overall,
        required,
        can_sign: signer,
        approved: approved.filter(|_| signer),
        draft: draft.filter(|_| signer),
        error: error.filter(|_| signer),
        changes_since,
        drift,
    })
}

async fn record(
    state: &AppState,
    subject: &AuthenticatedSubject,
    workspace_id: &str,
    action: &str,
    brief: &CairnBrief,
) {
    let summary = match action {
        "cairn_brief_approved" => "Approved CAIRN's brief of the workspace",
        "cairn_brief_rejected" => "Rejected a draft of CAIRN's brief of the workspace",
        "cairn_brief_edited" => "Edited a section of CAIRN's brief draft",
        _ => "Asked CAIRN to prepare a brief of the workspace",
    };
    if let Err(error) = state
        .storage
        .record_workspace_activity(
            workspace_id,
            Some(&subject.user_id),
            action,
            "cairn_brief",
            Some(&brief.id),
            summary,
        )
        .await
    {
        tracing::warn!(error = %format!("{error:#}"), "A CAIRN brief change could not be recorded");
    }
}

/// Whether CAIRN is held in a workspace: it has a text model and no brief was approved there. Without a text model CAIRN cannot answer
/// anyway, so nothing is held.
pub(crate) async fn is_held(state: &AppState, workspace_id: &str) -> Result<bool, ApiError> {
    if !state.settings().cairn_brief_gate
        || state
            .storage
            .cairn_ready(workspace_id)
            .await
            .map_err(map_storage_error)?
    {
        return Ok(false);
    }
    Ok(text_provider(state, workspace_id).await?.is_some())
}

/// Refuses with `cairn_not_ready` while CAIRN is held in the workspace, saying where its brief is.
pub(crate) async fn require_ready(state: &AppState, workspace_id: &str) -> Result<(), ApiError> {
    if !is_held(state, workspace_id).await? {
        return Ok(());
    }
    let draft = state
        .storage
        .draft_cairn_brief(workspace_id)
        .await
        .map_err(map_storage_error)?;
    let message = match draft.map(|draft| draft.state) {
        Some(BriefState::Preparing) => "CAIRN is setting up in this workspace. Try again in a moment.",
        Some(BriefState::Ready) => "CAIRN waits for an administrator to review its brief of this workspace.",
        Some(BriefState::Failed) => {
            "CAIRN could not prepare its brief of this workspace. An administrator can try again."
        }
        Some(BriefState::Rejected) => {
            "An administrator rejected CAIRN's brief of this workspace. A new one has to be prepared."
        }
        _ => "CAIRN has not been set up in this workspace yet.",
    };
    Err(ApiError::new(StatusCode::CONFLICT, "cairn_not_ready", message))
}

/// The draft that waits for review, or the reason it cannot be acted on.
async fn waiting_draft(state: &AppState, workspace_id: &str) -> Result<CairnBrief, ApiError> {
    state
        .storage
        .draft_cairn_brief(workspace_id)
        .await
        .map_err(map_storage_error)?
        .filter(|draft| draft.state == BriefState::Ready)
        .ok_or_else(|| ApiError::conflict("There is no brief waiting for review."))
}

pub(crate) async fn get_brief(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
) -> Result<Json<BriefStatus>, ApiError> {
    let role = require_workspace_read(&state, &subject, &workspace_id).await?;
    Ok(Json(status_for(&state, &workspace_id, can_sign(&role)).await?))
}

/// Starts preparing a brief. Anyone who opens the workspace may start the first one; once a brief is in force only an administrator may
/// ask for a refresh. A draft already being prepared or waiting for review is returned instead of a second one.
pub(crate) async fn prepare_brief(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
) -> Result<Json<BriefStatus>, ApiError> {
    let role = require_workspace_read(&state, &subject, &workspace_id).await?;
    let signer = can_sign(&role);
    if !signer
        && state
            .storage
            .cairn_ready(&workspace_id)
            .await
            .map_err(map_storage_error)?
    {
        return Err(ApiError::forbidden_because(
            "Only an administrator can ask CAIRN to refresh its brief.",
        ));
    }
    let (brief, started) = cairn_init::start(&state, &subject, &workspace_id).await?;
    if started {
        record(&state, &subject, &workspace_id, "cairn_brief_prepared", &brief).await;
    }
    Ok(Json(status_for(&state, &workspace_id, signer).await?))
}

#[derive(Debug, Deserialize)]
pub(crate) struct EditSection {
    /// The new text, or none to remove the section.
    body: Option<String>,
}

pub(crate) async fn edit_section(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path((workspace_id, key)): Path<(String, String)>,
    Json(change): Json<EditSection>,
) -> Result<Json<BriefStatus>, ApiError> {
    require_workspace_admin(&state, &subject, &workspace_id).await?;
    if !BRIEF_SECTIONS.iter().any(|(known, _)| *known == key) {
        return Err(ApiError::not_found("A brief has no such section."));
    }
    if let Some(body) = &change.body {
        if body.trim().is_empty() {
            return Err(ApiError::bad_request("A section needs text; remove it instead."));
        }
        if body.chars().count() > BRIEF_SECTION_CHARS {
            return Err(ApiError::bad_request(format!(
                "A section is at most {BRIEF_SECTION_CHARS} characters."
            )));
        }
    }
    let draft = waiting_draft(&state, &workspace_id).await?;
    let found = state
        .storage
        .edit_brief_section(&draft.id, &key, change.body.as_deref())
        .await
        .map_err(map_storage_error)?;
    if !found {
        return Err(ApiError::not_found("The draft has no such section."));
    }
    record(&state, &subject, &workspace_id, "cairn_brief_edited", &draft).await;
    Ok(Json(status_for(&state, &workspace_id, true).await?))
}

pub(crate) async fn approve_brief(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
) -> Result<Json<BriefStatus>, ApiError> {
    require_workspace_admin(&state, &subject, &workspace_id).await?;
    let draft = waiting_draft(&state, &workspace_id).await?;
    if draft.sections.is_empty() {
        return Err(ApiError::conflict("A brief with no sections cannot be approved."));
    }
    let approved = state
        .storage
        .approve_cairn_brief(&draft.id, &subject.user_id)
        .await
        .map_err(map_storage_error)?
        .ok_or_else(|| ApiError::conflict("There is no brief waiting for review."))?;
    record(&state, &subject, &workspace_id, "cairn_brief_approved", &approved).await;
    Ok(Json(status_for(&state, &workspace_id, true).await?))
}

pub(crate) async fn reject_brief(
    subject: AuthenticatedSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
) -> Result<Json<BriefStatus>, ApiError> {
    require_workspace_admin(&state, &subject, &workspace_id).await?;
    let draft = waiting_draft(&state, &workspace_id).await?;
    if !state
        .storage
        .reject_cairn_brief(&draft.id)
        .await
        .map_err(map_storage_error)?
    {
        return Err(ApiError::conflict("There is no brief waiting for review."));
    }
    record(&state, &subject, &workspace_id, "cairn_brief_rejected", &draft).await;
    Ok(Json(status_for(&state, &workspace_id, true).await?))
}

#[cfg(test)]
mod drift_tests {
    use super::drift_of;

    #[test]
    fn a_fifth_of_the_files_added_or_retired_makes_the_brief_drift() {
        assert!(!drift_of(5, 4, 50).drifted, "9 of 50 is less than a fifth");
        assert!(drift_of(6, 4, 50).drifted, "10 of 50 is a fifth");
        assert!(drift_of(0, 3, 10).drifted);
        assert!(!drift_of(0, 0, 0).drifted, "a workspace with no file has not drifted");
    }
}
