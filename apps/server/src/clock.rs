//! Whether this machine's clock agrees with the others it works with (V0.12.195): the database's and the identity provider's. A token is
//! refused when the clocks are more than half a minute apart, and nothing in that refusal says why.

use std::{
    collections::BTreeMap,
    sync::{Mutex, PoisonError},
};

use chrono::{DateTime, Utc};

/// More than an answer takes, less than what makes sign-in fail.
const TOLD_FROM_SECONDS: i64 = 20;

/// How far ahead each of the others is, in seconds.
static AHEAD: Mutex<BTreeMap<&'static str, i64>> = Mutex::new(BTreeMap::new());

/// Notes the time another machine just gave.
pub(crate) fn heard(who: &'static str, theirs: DateTime<Utc>) {
    let ahead = (theirs - Utc::now()).num_seconds();
    AHEAD.lock().unwrap_or_else(PoisonError::into_inner).insert(who, ahead);
}

/// Notes the `Date` header of an answer.
pub(crate) fn heard_in(who: &'static str, headers: &axum::http::HeaderMap) {
    let date = headers.get("date").and_then(|date| date.to_str().ok());
    // An answer kept by a cache on the way has the time it was made.
    let kept = headers.contains_key("age");
    if let Some(date) = date
        .and_then(|date| DateTime::parse_from_rfc2822(date).ok())
        .filter(|_| !kept)
    {
        heard(who, date.to_utc());
    }
}

fn problem(who: &str, ahead: i64) -> Option<String> {
    (ahead.abs() >= TOLD_FROM_SECONDS).then(|| {
        let way = if ahead > 0 { "behind" } else { "ahead of" };
        format!(
            "This server's clock is {} seconds {way} the clock of the {who}, and sign-in fails when they are far apart. Turn on time synchronization (NTP).",
            ahead.abs()
        )
    })
}

pub(crate) fn problems() -> Vec<String> {
    let ahead = AHEAD.lock().unwrap_or_else(PoisonError::into_inner);
    ahead.iter().filter_map(|(who, ahead)| problem(who, *ahead)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_clock_five_minutes_off_is_named_and_an_answer_on_its_way_is_not() {
        assert!(problem("database", 300)
            .unwrap()
            .contains("300 seconds behind the clock of the database"));
        assert!(problem("database", -300).unwrap().contains("300 seconds ahead of"));
        assert_eq!(problem("database", 3), None);
        let mut headers = axum::http::HeaderMap::new();
        headers.insert("date", "Tue, 01 Jan 2030 00:00:00 GMT".parse().unwrap());
        headers.insert("age", "5".parse().unwrap());
        heard_in("clock test", &headers);
        assert!(!problems().iter().any(|problem| problem.contains("clock test")));
        headers.remove("age");
        heard_in("clock test", &headers);
        assert!(problems().iter().any(|problem| problem.contains("clock test")));
        AHEAD.lock().unwrap().remove("clock test");
    }
}
