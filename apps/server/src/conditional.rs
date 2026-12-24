//! `ETag` and `304 Not Modified` on the reads a script repeats (V0.12.161): asked again with `If-None-Match`, something that has not
//! changed is answered without its body. The tag is made from the answer itself, so it changes exactly when the answer does.

use axum::{
    body::{to_bytes, Body},
    extract::{MatchedPath, Request},
    http::Method,
    middleware::Next,
    response::Response,
};
use sha2::{Digest, Sha256};

use crate::*;

/// The reads that carry a tag. `scripts/build-openapi.mjs` reads this list.
pub(crate) const TAGGED: &[&str] = &[
    "/v1/artifacts/{artifact_id}",
    "/v1/artifacts/{artifact_id}/file",
    "/v1/memory-cards/{card_id}",
    "/v1/tasks/{task_id}",
    "/v1/projects/{project_id}",
];

/// Whether `If-None-Match` names this tag.
pub(crate) fn names_tag(headers: &HeaderMap, tag: &str) -> bool {
    let bare = |tag: &str| tag.trim_start_matches("W/").to_owned();
    headers
        .get_all(header::IF_NONE_MATCH)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(','))
        .map(str::trim)
        .any(|offer| offer == "*" || bare(offer) == bare(tag))
}

/// The middleware. The answer is made as always, access checks included; only its body is left out when the caller has it.
pub(crate) async fn tag(request: Request, next: Next) -> Response {
    let tagged = *request.method() == Method::GET
        && request
            .extensions()
            .get::<MatchedPath>()
            .is_some_and(|route| TAGGED.contains(&route.as_str()));
    if !tagged {
        return next.run(request).await;
    }
    let asked = request.headers().clone();
    let response = next.run(request).await;
    if response.status() != StatusCode::OK {
        return response;
    }
    let (mut parts, body) = response.into_parts();
    let body = match to_bytes(body, usize::MAX).await {
        Ok(body) => body,
        Err(error) => return ApiError::internal(error).into_response(),
    };
    let hash = Sha256::digest(&body);
    let hash: String = hash.iter().take(16).map(|byte| format!("{byte:02x}")).collect();
    // Weak: the same answer may be sent compressed or not.
    let tag = format!("W/\"{hash}\"");
    let known = names_tag(&asked, &tag);
    if let Ok(tag) = HeaderValue::from_str(&tag) {
        parts.headers.insert(header::ETAG, tag);
    }
    if known {
        parts.status = StatusCode::NOT_MODIFIED;
        parts.headers.remove(header::CONTENT_LENGTH);
        return Response::from_parts(parts, Body::empty());
    }
    Response::from_parts(parts, Body::from(body))
}
