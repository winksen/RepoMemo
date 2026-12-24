//! `Idempotency-Key` (V0.12.160): a script that sent a request and lost the answer sends it again with the same key and gets the
//! first answer, instead of making the thing twice.

use axum::{
    body::{to_bytes, Body},
    extract::{MatchedPath, Request},
    http::Method,
    middleware::Next,
    response::Response,
};
use repomemo_storage::IdempotencyClaim;
use sha2::{Digest, Sha256};
use tracing::Instrument;

use crate::{access_control::authenticate, *};

const KEY: &str = "idempotency-key";
/// Says that an answer is the one the first request got.
const REPLAYED: &str = "idempotency-replayed";
const KEY_MAX: usize = 200;
/// The longest answer that is kept. What these routes make is far smaller.
const ANSWER_MAX: usize = 4 * 1024 * 1024;

/// The routes that make something and whose answer may be kept for a day: none answers a secret shown once (a token, an
/// invitation or a webhook's secret), which is stored only as a hash. `scripts/build-openapi.mjs` reads this list.
pub(crate) const CREATING: &[&str] = &[
    "/v1/organizations",
    "/v1/workspaces",
    "/v1/workspaces/{workspace_id}/artifacts/text",
    "/v1/workspaces/{workspace_id}/artifacts/upload",
    "/v1/workspaces/{workspace_id}/uploads",
    "/v1/workspaces/{workspace_id}/uploads/{upload_id}/finish",
    "/v1/artifacts/{artifact_id}/versions",
    "/v1/artifacts/{artifact_id}/comments",
    "/v1/artifacts/{artifact_id}/follow-up",
    "/v1/artifacts/{artifact_id}/review-requests",
    "/v1/workspaces/{workspace_id}/folders",
    "/v1/workspaces/{workspace_id}/memory-cards",
    "/v1/workspaces/{workspace_id}/glossary",
    "/v1/workspaces/{workspace_id}/typed-links",
    "/v1/workspaces/{workspace_id}/saved-searches",
    "/v1/workspaces/{workspace_id}/projects",
    "/v1/projects/{project_id}/references",
    "/v1/projects/{project_id}/updates",
    "/v1/projects/{project_id}/milestones",
    "/v1/workspaces/{workspace_id}/tasks",
    "/v1/workspaces/{workspace_id}/recurring-tasks",
    "/v1/workspaces/{workspace_id}/task-views",
    "/v1/workspaces/{workspace_id}/task-labels",
    "/v1/workspaces/{workspace_id}/workflow/states",
    "/v1/tasks/{task_id}/comments",
    "/v1/tasks/{task_id}/references",
    "/v1/tasks/{task_id}/dependencies",
    "/v1/tasks/{task_id}/checklist",
];

fn hash(parts: &[&[u8]]) -> String {
    let mut hasher = Sha256::new();
    for part in parts {
        hasher.update((part.len() as u64).to_le_bytes());
        hasher.update(part);
    }
    hasher.finalize().iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The middleware. A request without a key, or to a route that does not take one, goes through untouched.
pub(crate) async fn answer_repeats(State(state): State<AppState>, request: Request, next: Next) -> Response {
    let creates = *request.method() == Method::POST
        && request
            .extensions()
            .get::<MatchedPath>()
            .is_some_and(|route| CREATING.contains(&route.as_str()));
    let Some(key) = request.headers().get(KEY).filter(|_| creates).cloned() else {
        return next.run(request).await;
    };
    match with_key(state, request, next, key.as_bytes()).await {
        Ok(response) => response,
        Err(error) => error.into_response(),
    }
}

async fn with_key(state: AppState, request: Request, next: Next, key: &[u8]) -> Result<Response, ApiError> {
    if key.is_empty() || key.len() > KEY_MAX {
        return Err(ApiError::bad_request(format!(
            "An Idempotency-Key is 1 to {KEY_MAX} characters."
        )));
    }
    let (parts, mut body) = request.into_parts();
    let subject = authenticate(&parts, &state).await?;
    let token = subject.token.as_ref().map_or("", |token| token.token_id.as_str());
    let key_hash = hash(&[subject.user_id.as_bytes(), token.as_bytes(), key]);
    let header = |name: &str| parts.headers.get(name).map_or(&b""[..], HeaderValue::as_bytes);
    // A JSON body is read here to tell a repeat from another request. A file is not: its name, folder and length stand for it.
    let mut sent = Vec::new();
    if header("content-type").starts_with(b"application/json") {
        let read = to_bytes(body, JSON_BODY_BYTES).await.map_err(|_| {
            ApiError::new(
                StatusCode::PAYLOAD_TOO_LARGE,
                "payload_too_large",
                "The request is larger than this route accepts.",
            )
        })?;
        sent = read.to_vec();
        body = Body::from(read);
    }
    let request_hash = hash(&[
        parts.uri.to_string().as_bytes(),
        &sent,
        header("content-length"),
        header("x-repomemo-filename"),
        header("x-repomemo-folder-id"),
    ]);
    let claim = state
        .storage
        .claim_idempotency_key(&key_hash, &subject.user_id, &request_hash)
        .await
        .map_err(map_storage_error)?;
    match claim {
        IdempotencyClaim::New => {}
        IdempotencyClaim::Running => {
            let mut error = ApiError::new(
                StatusCode::CONFLICT,
                "idempotency_in_progress",
                "The first request with this Idempotency-Key is still running. Ask again in a moment.",
            );
            error.retry_after = Some(1);
            return Err(error);
        }
        IdempotencyClaim::OtherRequest => {
            return Err(ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "idempotency_key_reused",
                "This Idempotency-Key was used for another request. Use a new one for each thing you make.",
            ));
        }
        IdempotencyClaim::Done { status, answer } => {
            let status = StatusCode::from_u16(status).map_err(ApiError::internal)?;
            let headers = [
                (header::CONTENT_TYPE, "application/json"),
                (HeaderName::from_static(REPLAYED), "true"),
            ];
            return Ok((status, headers, answer).into_response());
        }
    }
    // In a task of its own, so a caller who goes away does not stop it half done: the repeat then finds its answer.
    let running = repomemo_storage::for_request(async move {
        let response = next.run(Request::from_parts(parts, body)).await;
        keep(&state, &key_hash, response).await
    });
    tokio::spawn(running.in_current_span())
        .await
        .map_err(ApiError::internal)?
}

/// Keeps the answer of a request that made something; frees the key of one that did not.
async fn keep(state: &AppState, key_hash: &str, response: Response) -> Result<Response, ApiError> {
    if !response.status().is_success() {
        if let Err(error) = state.storage.release_idempotent(key_hash).await {
            tracing::warn!(error = %format!("{error:#}"), "An Idempotency-Key could not be freed");
        }
        return Ok(response);
    }
    let (parts, body) = response.into_parts();
    let answer = to_bytes(body, ANSWER_MAX).await.map_err(ApiError::internal)?;
    let text = String::from_utf8_lossy(&answer);
    // What was asked for is made: a key that cannot be kept is no reason to say it was not.
    if let Err(error) = state
        .storage
        .finish_idempotent(key_hash, parts.status.as_u16(), &text)
        .await
    {
        tracing::warn!(error = %format!("{error:#}"), "The answer of an Idempotency-Key could not be kept");
    }
    Ok(Response::from_parts(parts, Body::from(answer)))
}
