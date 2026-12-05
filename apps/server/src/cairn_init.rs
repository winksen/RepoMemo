//! Preparing a workspace's brief (V0.9.155): the background job that gathers the workspace's digest, asks its text model for the brief's
//! sections and stores them as a draft that waits for an administrator. It never opens CAIRN: only approval does. A person who opens
//! CAIRN in a workspace with no brief starts it; a second start while one is running or waiting returns that draft instead of a second
//! job. A failure, or a restart, leaves the draft failed with its reason, and a new one may be started.

use repomemo_domain::ProviderSettings;
use repomemo_storage::{BriefState, CairnBrief};

use crate::{agent::text_provider, ai_access, map_storage_error, ApiError, AppState, AuthenticatedSubject};

/// The kind of job that writes a brief.
pub(crate) const BRIEF_JOB_KIND: &str = "cairn_init";
/// What an interrupted job says.
pub(crate) const INTERRUPTED: &str = "Interrupted by a server restart.";
/// The kind of AI call counted against the workspace's daily allowance.
const AI_KIND: &str = "cairn_init";
/// The most characters of a failure's reason kept for the administrator.
const REASON_CHARS: usize = 300;

/// Starts preparing a brief for a workspace, or returns the draft that is already being prepared or waits for review. Starting needs a
/// text model for the workspace, one of the person's AI requests and a call of the workspace's daily allowance. The flag says whether
/// this call started it.
pub(crate) async fn start(
    state: &AppState,
    subject: &AuthenticatedSubject,
    workspace_id: &str,
) -> Result<(CairnBrief, bool), ApiError> {
    if let Some(open) = open_draft(state, workspace_id).await? {
        return Ok((open, false));
    }
    let provider = text_provider(state, workspace_id)
        .await?
        .ok_or_else(|| ApiError::bad_request("This workspace has no text model, so CAIRN has nothing to prepare."))?;
    ai_access::consume_ai_quota(state, subject)?;
    let spend = state
        .storage
        .spend_ai_calls(workspace_id, AI_KIND, 1, state.settings().background_ai_per_day)
        .await
        .map_err(map_storage_error)?;
    if !spend.allowed {
        return Err(ApiError::bad_request(
            "The workspace has used its AI allowance for today. Try again tomorrow.",
        ));
    }
    let Some(brief) = state
        .storage
        .begin_cairn_brief(workspace_id, None)
        .await
        .map_err(map_storage_error)?
    else {
        // Someone else started it between the check and now: theirs is the draft.
        return open_draft(state, workspace_id)
            .await?
            .map(|draft| (draft, false))
            .ok_or_else(|| ApiError::conflict("A brief is already being prepared."));
    };
    let job = state
        .storage
        .create_job(workspace_id, None, BRIEF_JOB_KIND, "writing", None)
        .await
        .map_err(map_storage_error)?;
    state
        .storage
        .set_cairn_brief_job(&brief.id, &job.id)
        .await
        .map_err(map_storage_error)?;
    let task_state = state.clone();
    let (workspace, brief_id, job_id) = (workspace_id.to_owned(), brief.id.clone(), job.id);
    tokio::spawn(async move { run(task_state, workspace, brief_id, job_id, provider).await });
    Ok((brief, true))
}

/// The draft being prepared or waiting for review, if there is one.
async fn open_draft(state: &AppState, workspace_id: &str) -> Result<Option<CairnBrief>, ApiError> {
    Ok(state
        .storage
        .draft_cairn_brief(workspace_id)
        .await
        .map_err(map_storage_error)?
        .filter(|draft| matches!(draft.state, BriefState::Preparing | BriefState::Ready)))
}

/// The job itself: digest, one model call, then the draft is ready or failed. Whatever happens, the job ends.
async fn run(state: AppState, workspace_id: String, brief_id: String, job_id: String, provider: ProviderSettings) {
    let written = async {
        let digest = state.core.init_digest(&workspace_id).await?;
        state.core.write_brief(provider, &digest).await
    }
    .await;
    let outcome = match written {
        Ok((model, sections)) => state
            .storage
            .finish_cairn_brief(&brief_id, &model, &sections)
            .await
            .map_err(|error| format!("{error:#}")),
        Err(error) => Err(format!("{error:#}")),
    };
    match outcome {
        Ok(()) => {
            if let Err(error) = state
                .storage
                .update_indexing_job(&job_id, "completed", "written", 1, None)
                .await
            {
                tracing::warn!(error = %format!("{error:#}"), "A CAIRN brief job could not be closed");
            }
        }
        Err(reason) => {
            let reason: String = reason.chars().take(REASON_CHARS).collect();
            tracing::warn!(workspace = %workspace_id, reason = %reason, "A CAIRN brief could not be written");
            if let Err(error) = state.storage.fail_cairn_brief(&brief_id, &reason).await {
                tracing::warn!(error = %format!("{error:#}"), "A failed CAIRN brief could not be recorded");
            }
            if let Err(error) = state
                .storage
                .update_indexing_job(&job_id, "failed", "failed", 0, Some(&reason))
                .await
            {
                tracing::warn!(error = %format!("{error:#}"), "A CAIRN brief job could not be closed");
            }
        }
    }
}

/// After a restart: drafts and jobs the previous process left running are failed, so nothing stays "setting up" for good.
pub(crate) async fn close_interrupted(storage: &repomemo_storage::StorageEngine) {
    if let Err(error) = storage.fail_interrupted_cairn_briefs(INTERRUPTED).await {
        tracing::error!(error = %format!("{error:#}"), "Failed to close interrupted CAIRN briefs");
    }
    if let Err(error) = storage.fail_interrupted_jobs(BRIEF_JOB_KIND, INTERRUPTED).await {
        tracing::error!(error = %format!("{error:#}"), "Failed to close interrupted CAIRN brief jobs");
    }
}
