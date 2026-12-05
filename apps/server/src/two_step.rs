//! Requiring two-step sign-in (V0.11.33).
//!
//! The system setting `two_step_requirement` covers `nobody` (the default), `administrators` or `everyone`. A covered person who
//! has not enrolled has [`GRACE_DAYS`] days, counted from the later of when the requirement was set and when their account was
//! made; after that every route but signing in, their profile and enrolling is refused with `mfa_enrolment_required`. Personal
//! access tokens are separate credentials with their own scopes and are not affected.

use crate::*;
use chrono::{DateTime, Duration as ChronoDuration, Utc};

/// How long a covered person has to enrol.
pub(crate) const GRACE_DAYS: i64 = 7;

/// The setting that names who must use two-step sign-in.
pub(crate) const SETTING: &str = "two_step_requirement";

/// Whether the requirement covers this account: `administrators` means any server, application or CAIRN administrator.
pub(crate) fn covers(requirement: &str, is_administrator: bool) -> bool {
    match requirement {
        "everyone" => true,
        "administrators" => is_administrator,
        _ => false,
    }
}

/// The moment enrolling stops being optional: the grace period from the later of the two starts.
pub(crate) fn deadline(required_since: DateTime<Utc>, account_created: DateTime<Utc>) -> DateTime<Utc> {
    required_since.max(account_created) + ChronoDuration::days(GRACE_DAYS)
}

/// What stays open to a person past the deadline: signing in and out, reading their own profile and enrolling.
pub(crate) fn open_while_enforced(path: &str) -> bool {
    path.starts_with("/v1/auth/")
        || path == "/v1/profile"
        || path == "/v1/profile/mfa"
        || path.starts_with("/v1/profile/mfa/")
        || path.starts_with("/health")
}

/// What the requirement means for one account that has not enrolled.
pub(crate) struct Requirement {
    pub(crate) deadline: DateTime<Utc>,
}

/// The requirement on an account, or `None` when it is not covered or has already enrolled.
pub(crate) async fn requirement_for(
    state: &AppState,
    user_id: &str,
    is_administrator: bool,
) -> Result<Option<Requirement>, ApiError> {
    let setting = state.settings().two_step_requirement.clone();
    if !covers(&setting, is_administrator) {
        return Ok(None);
    }
    let Some((account_created, enrolled)) = state
        .storage
        .two_step_state(user_id)
        .await
        .map_err(ApiError::internal)?
    else {
        return Ok(None);
    };
    if enrolled {
        return Ok(None);
    }
    let required_since = state
        .storage
        .list_system_settings()
        .await
        .map_err(ApiError::internal)?
        .into_iter()
        .find(|stored| stored.key == SETTING)
        .and_then(|stored| parse(&stored.updated_at));
    let created = parse(&account_created).unwrap_or_else(Utc::now);
    Ok(Some(Requirement {
        deadline: deadline(required_since.unwrap_or(created), created),
    }))
}

fn parse(text: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(text)
        .ok()
        .map(|moment| moment.with_timezone(&Utc))
}

/// Refuses a request of a covered person who is past the deadline, except for the routes that let them enrol.
pub(crate) async fn enforce(
    state: &AppState,
    user_id: &str,
    is_administrator: bool,
    path: &str,
) -> Result<(), ApiError> {
    if open_while_enforced(path) {
        return Ok(());
    }
    match requirement_for(state, user_id, is_administrator).await? {
        Some(requirement) if Utc::now() > requirement.deadline => Err(ApiError::new(
            StatusCode::FORBIDDEN,
            "mfa_enrolment_required",
            "Your administrator requires two-step sign-in and the time to set it up is over. Set it up to continue.",
        )),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(text: &str) -> DateTime<Utc> {
        parse(text).unwrap()
    }

    #[test]
    fn the_requirement_covers_administrators_or_everyone_and_otherwise_nobody() {
        assert!(!covers("nobody", true));
        assert!(covers("administrators", true));
        assert!(!covers("administrators", false));
        assert!(covers("everyone", false));
    }

    #[test]
    fn the_grace_period_starts_at_the_later_of_the_requirement_and_the_account() {
        let set = at("2026-12-01T00:00:00Z");
        assert_eq!(deadline(set, at("2026-01-01T00:00:00Z")), at("2026-12-08T00:00:00Z"));
        assert_eq!(deadline(set, at("2026-12-20T00:00:00Z")), at("2026-12-27T00:00:00Z"));
    }

    #[test]
    fn only_signing_in_the_profile_and_enrolling_stay_open() {
        for open in [
            "/v1/auth/me",
            "/v1/auth/logout",
            "/v1/profile",
            "/v1/profile/mfa",
            "/v1/profile/mfa/start",
            "/health",
        ] {
            assert!(open_while_enforced(open), "{open}");
        }
        for closed in [
            "/v1/system/users",
            "/v1/workspaces",
            "/v1/profile/tasks",
            "/v1/organizations",
        ] {
            assert!(!open_while_enforced(closed), "{closed}");
        }
    }
}
