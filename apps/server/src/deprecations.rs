//! Routes that will go (V0.12.184). An entry here puts the `Deprecation` and `Sunset` headers on every answer of the route, marks it in
//! the OpenAPI file and shows in System which tokens still call it.

use std::{
    collections::{BTreeSet, HashMap},
    sync::Mutex,
};

use axum::{
    extract::{MatchedPath, Request},
    middleware::Next,
    response::Response,
};

use crate::{security::TokenOwner, *};

pub(crate) struct Deprecated {
    pub(crate) method: &'static str,
    pub(crate) path: &'static str,
    /// The days, as `YYYY-MM-DD`, it was announced and it goes at the earliest.
    pub(crate) since: &'static str,
    pub(crate) sunset: &'static str,
    /// The route to call instead.
    pub(crate) instead: &'static str,
}

/// `scripts/build-openapi.mjs` reads this list. Each entry is announced in the changelog too.
pub(crate) const DEPRECATED: &[Deprecated] = &[];

/// What the tests announce, in place of a list that is empty.
#[cfg(test)]
const TRIED: &[Deprecated] = &[Deprecated {
    method: "GET",
    path: "/v1/profile/tasks",
    since: "2027-01-01",
    sunset: "2027-07-01",
    instead: "/v1/my-work",
}];
#[cfg(not(test))]
const TRIED: &[Deprecated] = &[];

/// The deprecated routes each token called, by the token's id.
// shortcut: kept in memory, so since this server started and for this server only; store it when an installation has several.
#[derive(Default)]
pub(crate) struct DeprecatedCalls(Mutex<HashMap<String, BTreeSet<String>>>);

impl DeprecatedCalls {
    pub(crate) fn of(&self, token_id: &str) -> Vec<String> {
        let calls = self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        calls
            .get(token_id)
            .map(|routes| routes.iter().cloned().collect())
            .unwrap_or_default()
    }

    fn note(&self, token_id: &str, route: String) {
        let mut calls = self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        calls.entry(token_id.to_owned()).or_default().insert(route);
    }
}

/// Midnight UTC of a day of the list.
fn midnight(day: &str) -> Option<chrono::DateTime<Utc>> {
    let day = day.parse::<chrono::NaiveDate>().ok()?;
    Some(day.and_hms_opt(0, 0, 0)?.and_utc())
}

/// The middleware.
pub(crate) async fn announce(State(state): State<AppState>, request: Request, next: Next) -> Response {
    let method = request.method().clone();
    let route = request.extensions().get::<MatchedPath>().map(MatchedPath::as_str);
    let entry = DEPRECATED
        .iter()
        .chain(TRIED)
        .find(|entry| entry.method == method.as_str() && Some(entry.path) == route);
    let Some(entry) = entry else {
        return next.run(request).await;
    };
    let owner = request.extensions().get::<TokenOwner>().cloned();
    let mut response = next.run(request).await;
    if let Some((_, token_id)) = owner.as_ref().and_then(|owner| owner.0.get()) {
        state
            .deprecated_calls
            .note(token_id, format!("{} {}", entry.method, entry.path));
    }
    let headers = response.headers_mut();
    for (name, value) in [
        // RFC 9745, RFC 8594 and RFC 8288.
        (
            "deprecation",
            midnight(entry.since).map(|at| format!("@{}", at.timestamp())),
        ),
        (
            "sunset",
            midnight(entry.sunset).map(|at| at.format("%a, %d %b %Y %H:%M:%S GMT").to_string()),
        ),
        ("link", Some(format!("<{}>; rel=\"successor-version\"", entry.instead))),
    ] {
        if let Some(value) = value.and_then(|value| HeaderValue::from_str(&value).ok()) {
            headers.insert(HeaderName::from_static(name), value);
        }
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_deprecated_route_has_its_days_in_order() {
        for entry in DEPRECATED.iter().chain(TRIED) {
            assert!(
                midnight(entry.since) < midnight(entry.sunset),
                "{} {}",
                entry.method,
                entry.path
            );
        }
    }
}
