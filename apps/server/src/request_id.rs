//! A reference for every request (V0.11.6).
//!
//! Each request gets an id, answered in the `X-Request-Id` header and written on every log line made while the request is served,
//! so a person who copies the reference from an error toast can find the matching line in System › Logs. An id sent by the caller
//! is kept only when it comes through a trusted proxy (`REPOMEMO_TRUST_PROXY` and the proxy's address) and is short and plain;
//! anything else is replaced, so a client cannot write what it likes into the log.

use crate::*;
use axum::{
    extract::{ConnectInfo, Request},
    http::{HeaderName, HeaderValue},
    middleware::Next,
    response::Response,
};
use std::net::SocketAddr;

/// The header that carries the id, on the request (set here) and on the response.
pub(crate) const REQUEST_ID_HEADER: &str = "x-request-id";

/// The longest id kept from a proxy.
const MAX_SENT_LEN: usize = 64;

tokio::task_local! {
    /// The id of the request being served, read by the log to write it on each line.
    static CURRENT: String;
}

/// The id of the request this task is serving, if it is serving one.
pub(crate) fn current() -> Option<String> {
    CURRENT.try_with(Clone::clone).ok()
}

/// A new id: twelve hex characters, short enough to read out.
fn new_id() -> String {
    uuid::Uuid::new_v4().simple().to_string()[..12].to_owned()
}

/// An id from a proxy is kept when it is one to sixty-four letters, digits, `-`, `_` or `.`: nothing that could break a log line.
pub(crate) fn acceptable(value: &str) -> bool {
    (1..=MAX_SENT_LEN).contains(&value.len())
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
}

/// Gives the request its id, serves it with the id on its log lines, answers with it, and logs a request that failed on the
/// server's side, so every `5xx` has a line to find.
pub(crate) async fn assign(State(state): State<AppState>, mut request: Request, next: Next) -> Response {
    let proxy = &state.settings().proxy;
    let peer = request
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|info| info.0.ip());
    let from_proxy = proxy.enabled && peer.is_some_and(|address| proxy.trusts(address));
    let sent = if from_proxy {
        request
            .headers()
            .get(REQUEST_ID_HEADER)
            .and_then(|value| value.to_str().ok())
            .filter(|value| acceptable(value))
            .map(str::to_owned)
    } else {
        None
    };
    let id = sent.unwrap_or_else(new_id);
    // Both ids are plain ASCII, so this cannot fail.
    let value = HeaderValue::from_str(&id).unwrap_or_else(|_| HeaderValue::from_static("unknown"));
    request
        .headers_mut()
        .insert(HeaderName::from_static(REQUEST_ID_HEADER), value.clone());
    let method = request.method().clone();
    let path = security::loggable_path(request.uri().path());
    let mut response = CURRENT
        .scope(id, async move {
            let response = next.run(request).await;
            if response.status().is_server_error() {
                tracing::warn!(
                    status = response.status().as_u16(),
                    method = %method,
                    path = %path,
                    "A request failed with a server error"
                );
            }
            response
        })
        .await;
    response
        .headers_mut()
        .insert(HeaderName::from_static(REQUEST_ID_HEADER), value);
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_id_is_twelve_hex_characters_and_not_repeated() {
        let first = new_id();
        assert_eq!(first.len(), 12);
        assert!(first.bytes().all(|byte| byte.is_ascii_hexdigit()));
        assert!(acceptable(&first));
        assert_ne!(first, new_id());
    }

    #[test]
    fn an_id_from_a_proxy_is_short_and_plain() {
        assert!(acceptable("7f3a-91_B.c"));
        assert!(acceptable(&"a".repeat(64)));
        assert!(!acceptable(""));
        assert!(!acceptable(&"a".repeat(65)));
        assert!(!acceptable("two words"));
        assert!(!acceptable("line\nbreak"));
        assert!(!acceptable("a=b"));
        assert!(!acceptable("é"));
    }

    #[tokio::test]
    async fn the_current_id_is_there_only_while_a_request_is_served() {
        assert_eq!(current(), None);
        let seen = CURRENT.scope("abc123".to_owned(), async { current() }).await;
        assert_eq!(seen.as_deref(), Some("abc123"));
    }
}
