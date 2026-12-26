use crate::*;

/// Every code an error of the API carries, with what it means (V0.12.159). A code is a promise as a route is: one may be added
/// under a status, none is renamed. `scripts/build-openapi.mjs` reads this table.
pub(crate) const CODES: &[(&str, &str)] = &[
    (
        "archive_too_large",
        "The workspace archive is larger than an import may be.",
    ),
    (
        "bad_request",
        "The request cannot be read, or a value in it is not allowed.",
    ),
    ("budget_used", "The person's allowance of AI use is spent."),
    ("cairn_not_ready", "CAIRN has no approved brief for the workspace yet."),
    ("chat_limit_used", "The chat has reached the AI use one chat may have."),
    (
        "conflict",
        "It changed since it was read, exists already, or is in a state that does not allow this.",
    ),
    (
        "database_busy",
        "Every database connection is in use; try again shortly.",
    ),
    ("database_timeout", "The database took too long to answer."),
    ("disk_full", "There is no room on the server for the import."),
    (
        "disk_low",
        "The server is nearly out of disk space and stores nothing now.",
    ),
    ("environment_required", "The server has no environment attached."),
    ("forbidden", "The account or token may not do this."),
    ("gone", "It existed and was removed or used up, such as an old link."),
    (
        "idempotency_in_progress",
        "The first request with this Idempotency-Key still runs; ask again shortly.",
    ),
    (
        "idempotency_key_reused",
        "The Idempotency-Key was used for another request.",
    ),
    ("imports_busy", "Another import is running; try again later."),
    (
        "internal_error",
        "The server failed; its log has the reason under the request's reference.",
    ),
    ("invalid_credentials", "The email or password is wrong."),
    ("invalid_mfa_code", "The two-step code is wrong or old."),
    ("invitation_required", "The person has to be invited."),
    ("method_not_allowed", "The route exists and does not take this method."),
    ("mfa_enrolment_required", "Two-step sign-in has to be set up first."),
    ("mfa_required", "A two-step code is needed."),
    (
        "mfa_required_by_server",
        "The server requires two-step sign-in, so it cannot be turned off.",
    ),
    ("not_found", "There is no such thing, or the caller may not know of it."),
    (
        "organization_budget_used",
        "The organization's allowance of AI use is spent.",
    ),
    (
        "overloaded",
        "The server serves as many requests as it can; try again shortly.",
    ),
    ("payload_too_large", "The body or file is larger than the limit."),
    ("rate_limited", "Too many requests; wait for `Retry-After`."),
    (
        "read_only",
        "The server is in read-only mode; the message says why and until when.",
    ),
    ("request_timeout", "The request took too long and was stopped."),
    ("review_already_requested", "A review of the file is already asked for."),
    ("run_in_progress", "CAIRN is still answering in this chat."),
    ("unauthorized", "There is no valid token or session."),
    (
        "unsupported_media_type",
        "The body is not of the type the route takes; send `Content-Type: application/json`.",
    ),
    (
        "search_checks_slow",
        "The test questions took longer than a minute; try again.",
    ),
    ("uploads_busy", "Too many uploads arrive at once; try again shortly."),
    (
        "version_required",
        "The request has to say which version it started from.",
    ),
    ("workspace_full", "The workspace has used its storage allowance."),
    (
        "workspace_limit",
        "The person owns as many workspaces as the server allows.",
    ),
];

#[derive(Debug, Serialize)]
pub(crate) struct ErrorBody {
    pub(crate) error: ErrorDetail,
}

#[derive(Debug, Serialize)]
pub(crate) struct ErrorDetail {
    pub(crate) code: &'static str,
    pub(crate) message: String,
}

#[derive(Debug)]
pub(crate) struct ApiError {
    pub(crate) status: StatusCode,
    pub(crate) code: &'static str,
    pub(crate) message: String,
    /// Seconds to wait before retrying, sent as `Retry-After`.
    pub(crate) retry_after: Option<u64>,
}

impl ApiError {
    pub(crate) fn new(status: StatusCode, code: &'static str, message: impl Into<String>) -> Self {
        debug_assert!(
            CODES.iter().any(|(known, _)| *known == code),
            "{code} is not in the list of error codes"
        );
        Self {
            status,
            code,
            message: message.into(),
            retry_after: None,
        }
    }

    pub(crate) fn bad_request(message: impl Into<String>) -> Self {
        Self::new(StatusCode::BAD_REQUEST, "bad_request", message)
    }

    pub(crate) fn unauthorized() -> Self {
        Self::new(
            StatusCode::UNAUTHORIZED,
            "unauthorized",
            "A valid bearer token is required.",
        )
    }

    pub(crate) fn conflict(message: impl Into<String>) -> Self {
        Self::new(StatusCode::CONFLICT, "conflict", message)
    }

    pub(crate) fn not_found(message: impl Into<String>) -> Self {
        Self::new(StatusCode::NOT_FOUND, "not_found", message)
    }

    pub(crate) fn forbidden() -> Self {
        Self::forbidden_because("Your membership does not allow access to this workspace.")
    }

    /// A resource that existed and was removed on purpose.
    pub(crate) fn gone(message: impl Into<String>) -> Self {
        Self::new(StatusCode::GONE, "gone", message)
    }

    pub(crate) fn forbidden_because(message: impl Into<String>) -> Self {
        Self::new(StatusCode::FORBIDDEN, "forbidden", message)
    }

    pub(crate) fn internal(error: impl std::fmt::Display) -> Self {
        tracing::error!(error = %error, "Unhandled API error");
        Self::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "internal_error",
            "The server could not complete this request.",
        )
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let mut response = (
            self.status,
            Json(ErrorBody {
                error: ErrorDetail {
                    code: self.code,
                    message: self.message,
                },
            }),
        )
            .into_response();
        if let Some(seconds) = self.retry_after {
            response
                .headers_mut()
                .insert(header::RETRY_AFTER, HeaderValue::from(seconds));
        }
        response
    }
}

/// The middleware that gives every refusal of the API the same shape: what the framework answers by itself (a body that is not
/// JSON, an unknown route, a method a route does not take, a timeout) is plain text or empty.
pub(crate) async fn one_shape(request: axum::extract::Request, next: middleware::Next) -> Response {
    let of_the_api = request.uri().path().starts_with("/v1/");
    let response = next.run(request).await;
    let status = response.status();
    let is_json = response
        .headers()
        .get(header::CONTENT_TYPE)
        .is_some_and(|kind| kind.as_bytes().starts_with(b"application/json"));
    if !of_the_api || is_json || !(status.is_client_error() || status.is_server_error()) {
        return response;
    }
    let (mut parts, body) = response.into_parts();
    let (code, meaning) = match status {
        StatusCode::UNAUTHORIZED => ("unauthorized", "A valid bearer token is required."),
        StatusCode::FORBIDDEN => ("forbidden", "This is not allowed."),
        StatusCode::NOT_FOUND => ("not_found", "There is no such route."),
        StatusCode::METHOD_NOT_ALLOWED => ("method_not_allowed", "This route does not take that method."),
        StatusCode::REQUEST_TIMEOUT => ("request_timeout", "The request took too long and was stopped."),
        StatusCode::PAYLOAD_TOO_LARGE => ("payload_too_large", "The request is larger than this route accepts."),
        StatusCode::UNSUPPORTED_MEDIA_TYPE => ("unsupported_media_type", "Send the body as application/json."),
        _ if status.is_client_error() => ("bad_request", "The request could not be read."),
        _ => ("internal_error", "The server could not complete this request."),
    };
    // What the framework says of a body it could not read helps the caller; what a failure says stays here.
    let said = match axum::body::to_bytes(body, 4096).await {
        Ok(said) if status.is_client_error() => String::from_utf8(said.to_vec()).unwrap_or_default(),
        _ => String::new(),
    };
    let message = if said.trim().is_empty() { meaning } else { said.trim() };
    let mut shaped = ApiError::new(status, code, message).into_response();
    for name in [header::CONTENT_TYPE, header::CONTENT_LENGTH] {
        parts.headers.remove(name);
    }
    shaped.headers_mut().extend(parts.headers);
    shaped
}

/// A panic inside a handler becomes the usual JSON error instead of a dropped
/// connection, and is logged.
pub(crate) fn panic_response(panic: Box<dyn std::any::Any + Send + 'static>) -> Response {
    let detail = panic
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| panic.downcast_ref::<&str>().copied())
        .unwrap_or("unknown panic");
    ApiError::internal(format!("handler panicked: {detail}")).into_response()
}

pub(crate) fn invalid_credentials() -> ApiError {
    ApiError::new(
        StatusCode::UNAUTHORIZED,
        "invalid_credentials",
        "Email or password is incorrect.",
    )
}

/// Answers for an error from the storage or core layer: what a person caused
/// carries its kind (see `repomemo_domain::DomainError`) and its message is
/// shown; everything else is the server's problem and reaches the client as a
/// generic failure, with the detail in the log (review L6).
pub(crate) fn map_storage_error(error: anyhow::Error) -> ApiError {
    match repomemo_domain::classify(&error) {
        Some((ErrorKind::NotFound, message)) => ApiError::not_found(message),
        Some((ErrorKind::Invalid, message)) => ApiError::bad_request(message),
        Some((ErrorKind::Conflict, message)) => ApiError::conflict(message),
        Some((ErrorKind::Forbidden, message)) => ApiError::forbidden_because(message),
        None if repomemo_storage::is_unique_violation(&error) => ApiError::conflict("This record already exists."),
        None if repomemo_storage::is_write_conflict(&error) => {
            ApiError::conflict("Someone else was changing the same thing at that moment. Try again.")
        }
        None if repomemo_storage::is_database_busy(&error) => {
            tracing::warn!("Every database connection was busy, so a request was refused");
            let mut busy = ApiError::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "database_busy",
                "The server is busy: every database connection is in use. Try again in a moment.",
            );
            busy.retry_after = Some(2);
            busy
        }
        None if repomemo_storage::is_statement_timeout(&error) => {
            tracing::warn!(error = %format!("{error:#}"), "A database statement ran too long and was ended");
            ApiError::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "database_timeout",
                "The database took too long to answer, so the request was stopped. Narrow it, or try again later.",
            )
        }
        None if repomemo_storage::is_row_not_found(&error) => ApiError::not_found("It was not found."),
        None => ApiError::internal(error),
    }
}

pub(crate) fn map_core_error(error: anyhow::Error) -> ApiError {
    map_storage_error(error)
}

#[cfg(test)]
mod tests {
    use super::*;
    use repomemo_domain::{conflict, invalid, not_found};

    #[tokio::test]
    async fn what_the_framework_refuses_has_a_code_too() {
        let app = Router::new()
            .route(
                "/v1/made",
                post(|Json(_): Json<serde_json::Value>| async { StatusCode::CREATED }),
            )
            .layer(middleware::from_fn(one_shape));
        let ask = |method: &str, path: &str, body: &str| {
            let request = axum::extract::Request::builder().method(method).uri(path);
            let request = request.header(header::CONTENT_TYPE, "application/json");
            tower::ServiceExt::oneshot(
                app.clone(),
                request.body(axum::body::Body::from(body.to_owned())).unwrap(),
            )
        };
        for (method, path, status, code) in [
            ("POST", "/v1/made", StatusCode::BAD_REQUEST, "bad_request"),
            ("GET", "/v1/made", StatusCode::METHOD_NOT_ALLOWED, "method_not_allowed"),
            ("GET", "/v1/none", StatusCode::NOT_FOUND, "not_found"),
        ] {
            let refused = ask(method, path, "{").await.unwrap();
            assert_eq!(refused.status(), status);
            assert_eq!(
                refused.headers().contains_key(header::ALLOW),
                code == "method_not_allowed"
            );
            let body = axum::body::to_bytes(refused.into_body(), 4096).await.unwrap();
            let body: serde_json::Value = serde_json::from_slice(&body).unwrap();
            assert_eq!(body["error"]["code"], code);
            assert!(!body["error"]["message"].as_str().unwrap().is_empty());
        }
    }

    #[test]
    fn what_a_person_caused_keeps_its_kind_and_server_failures_stay_generic() {
        let missing = map_storage_error(not_found!("Folder was not found."));
        assert_eq!(
            (missing.status, missing.message.as_str()),
            (StatusCode::NOT_FOUND, "Folder was not found.")
        );
        assert_eq!(
            map_storage_error(invalid!("Name is required.")).status,
            StatusCode::BAD_REQUEST
        );
        assert_eq!(map_storage_error(conflict!("Taken.")).status, StatusCode::CONFLICT);

        // Even a message that says "was not found" is the server's problem when nobody typed it.
        let internal = map_storage_error(anyhow::anyhow!("disk error: C:/secret/place was not found"));
        assert_eq!(internal.status, StatusCode::INTERNAL_SERVER_ERROR);
        assert!(!internal.message.contains("secret"));
        // …and a typed error survives the context layers storage code adds.
        let wrapped = Err::<(), _>(not_found!("Note was not found."))
            .map_err(|error| error.context("while opening the page"))
            .unwrap_err();
        assert_eq!(map_storage_error(wrapped).status, StatusCode::NOT_FOUND);
    }
}
