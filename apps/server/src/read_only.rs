//! Read-only mode (V0.12.154): while the environment is moved or repaired, reading and searching work and everything that would
//! change it is refused with the reason and the time given. It ends when an administrator turns it off, never by itself.

use axum::{extract::Request, http::Method, middleware::Next, response::Response};

use crate::{
    system::{audit, require_full_system_admin},
    *,
};

/// Where the mode is kept among the system settings, so it lasts over a restart.
pub(crate) const KEY: &str = "read_only";
const REASON_MAX: usize = 300;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReadOnly {
    pub reason: String,
    /// When the administrator expects it to end.
    #[serde(default)]
    pub until: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct ReadOnlyRequest {
    on: bool,
    #[serde(default)]
    reason: String,
    #[serde(default)]
    until: Option<String>,
}

/// The mode in force after the change; `null` when it is off.
#[derive(Debug, Serialize)]
pub(crate) struct ReadOnlyState {
    read_only: Option<ReadOnly>,
}

/// Turns the mode on or off. What runs in the background waits with it: indexing, search vectors, syncs and maintenance.
pub(crate) async fn set_read_only(
    SessionSubject(subject): SessionSubject,
    State(state): State<AppState>,
    Json(request): Json<ReadOnlyRequest>,
) -> Result<Json<ReadOnlyState>, ApiError> {
    require_full_system_admin(&subject)?;
    let reason = request.reason.trim().to_owned();
    let until = request.until.filter(|until| !until.trim().is_empty());
    if request.on && (reason.is_empty() || reason.chars().count() > REASON_MAX) {
        return Err(ApiError::bad_request(format!(
            "Give the reason people will read, in at most {REASON_MAX} characters."
        )));
    }
    if until
        .as_deref()
        .is_some_and(|until| chrono::DateTime::parse_from_rfc3339(until).is_err())
    {
        return Err(ApiError::bad_request("The expected end must be a date and time."));
    }
    let read_only = request.on.then_some(ReadOnly { reason, until });
    let value = serde_json::to_value(&read_only).map_err(ApiError::internal)?;
    state
        .storage
        .set_system_setting(KEY, &value, Some(&subject.user_id))
        .await
        .map_err(map_storage_error)?;
    let mut settings = (*state.settings()).clone();
    settings.read_only.clone_from(&read_only);
    state.runtime.replace(settings);
    let said = match &read_only {
        Some(mode) => format!("Turned read-only mode on: {}", mode.reason),
        None => "Turned read-only mode off.".to_owned(),
    };
    audit(&state, &subject, "system_settings_changed", said).await;
    Ok(Json(ReadOnlyState { read_only }))
}

/// Requests that go through in read-only mode: every read, the reads that are sent as a `POST`, signing in and out, and the
/// administration of the server, which is what ends it.
fn goes_through(method: &Method, path: &str) -> bool {
    const READS: &[&str] = &[
        "/search",
        "/artifacts/query",
        "/artifacts/text",
        "/bulk-read",
        "/ask",
        "/open-link",
        "/preview",
        "-preview",
        "/mcp",
    ];
    const SIGN_IN: &[&str] = &["login", "refresh", "logout", "logout-all", "identity/"];
    matches!(*method, Method::GET | Method::HEAD | Method::OPTIONS)
        || path.starts_with("/v1/system/")
        || path.starts_with("/v1/local/")
        || path
            .strip_prefix("/v1/auth/")
            .is_some_and(|rest| SIGN_IN.iter().any(|allowed| rest.starts_with(allowed)))
        || (*method == Method::POST && READS.iter().any(|read| path.ends_with(read)))
}

/// The middleware: refuses what would change the environment.
pub(crate) async fn refuse_changes(State(state): State<AppState>, request: Request, next: Next) -> Response {
    let mode = state.settings().read_only.clone();
    match mode {
        Some(mode) if !goes_through(request.method(), request.uri().path()) => refusal(&mode).into_response(),
        _ => next.run(request).await,
    }
}

pub(crate) fn refusal(mode: &ReadOnly) -> ApiError {
    let end = mode.until.as_deref().and_then(|until| {
        let until = chrono::DateTime::parse_from_rfc3339(until).ok()?.with_timezone(&Utc);
        Some((until, u64::try_from((until - Utc::now()).num_seconds()).ok()?))
    });
    let expected = end.map_or_else(String::new, |(until, _)| {
        format!(" It is expected to end at {} UTC.", until.format("%Y-%m-%d %H:%M"))
    });
    let reason = mode.reason.trim_end_matches('.');
    let mut error = ApiError::new(
        StatusCode::SERVICE_UNAVAILABLE,
        "read_only",
        format!("Nothing can be changed at the moment: {reason}.{expected}"),
    );
    error.retry_after = end.map(|(_, seconds)| seconds.max(1));
    error
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_and_the_way_out_go_through() {
        for path in [
            "/v1/search",
            "/v1/workspaces/w/memory-cards/search",
            "/v1/auth/refresh",
            "/v1/system/read-only",
        ] {
            assert!(goes_through(&Method::POST, path), "{path}");
        }
        assert!(goes_through(&Method::GET, "/v1/workspaces"));
        for path in [
            "/v1/workspaces/w/tasks",
            "/v1/workspaces/w/saved-searches",
            "/v1/auth/register",
            "/v1/auth/password-reset",
            "/v1/profile/password",
        ] {
            assert!(!goes_through(&Method::POST, path), "{path}");
        }
        assert!(!goes_through(&Method::DELETE, "/v1/artifacts/search"));
    }
}
