//! Due reminders (V0.7.15): the person a task is assigned to is told once when it falls due and once when it is overdue, through
//! the channels they chose for `task_due` (the inbox, mail, both or neither) and the daily digest, which already carries
//! unread inbox notices.
//!
//! A due date without a time is due from 00:00 on that day in the person's time zone and overdue from 00:00 the next day; a
//! person with no zone is in UTC (V0.11.424). A due time is due from 24 hours before it and overdue once it has passed. A task that is done, has no assignee or whose assignee left,
//! was deactivated or lost access gets none. A reminder is claimed before it is sent, so a retry or a restart sends nothing
//! twice; moving the due date allows a new one. When nothing could be delivered the claim is given back and the next pass
//! tries again.

use chrono::{DateTime, Duration, NaiveDate, Utc};
use repomemo_storage::NewSharedNotification;

use crate::AppState;

fn zone_of(time_zone: Option<&str>) -> jiff::tz::TimeZone {
    time_zone
        .and_then(|name| jiff::tz::TimeZone::get(name).ok())
        .unwrap_or(jiff::tz::TimeZone::UTC)
}

fn zoned(at: DateTime<Utc>, time_zone: Option<&str>) -> Option<jiff::Zoned> {
    Some(
        jiff::Timestamp::from_second(at.timestamp())
            .ok()?
            .to_zoned(zone_of(time_zone)),
    )
}

/// "Today" for a person (V0.11.424): the day `now` falls on in their IANA time zone, or in UTC when they have none.
pub(crate) fn today_in(time_zone: Option<&str>, now: DateTime<Utc>) -> String {
    zoned(now, time_zone).map_or_else(|| now.format("%Y-%m-%d").to_string(), |at| at.date().to_string())
}

/// What a task's due date says about it at a moment, for a person in `time_zone`: `due`, `overdue` or nothing yet.
pub(crate) fn reminder_kind(due_at: &str, now: DateTime<Utc>, time_zone: Option<&str>) -> Option<&'static str> {
    if due_at.len() == 10 {
        NaiveDate::parse_from_str(due_at, "%Y-%m-%d").ok()?;
        match due_at.cmp(today_in(time_zone, now).as_str()) {
            std::cmp::Ordering::Less => Some("overdue"),
            std::cmp::Ordering::Equal => Some("due"),
            std::cmp::Ordering::Greater => None,
        }
    } else {
        let due = DateTime::parse_from_rfc3339(due_at).ok()?.with_timezone(&Utc);
        if now > due {
            Some("overdue")
        } else if now >= due - Duration::hours(24) {
            Some("due")
        } else {
            None
        }
    }
}

/// The words of the reminder, made from the task and its due date only; a due time is told in the person's zone.
pub(crate) fn reminder_text(
    kind: &str,
    key: &str,
    title: &str,
    due_at: &str,
    time_zone: Option<&str>,
) -> (String, String) {
    let local = DateTime::parse_from_rfc3339(due_at)
        .ok()
        .and_then(|at| zoned(at.with_timezone(&Utc), time_zone));
    let when = match local {
        _ if due_at.len() == 10 => due_at.to_owned(),
        Some(at) => format!("{} {}", at.strftime("%Y-%m-%d %H:%M"), time_zone.unwrap_or("UTC")),
        None => format!("{} UTC", due_at.get(..16).unwrap_or(due_at).replace('T', " ")),
    };
    if kind == "overdue" {
        (
            "A task is overdue".to_owned(),
            format!("{key} {title} was due on {when} and is not done."),
        )
    } else if due_at.len() == 10 {
        (
            "A task is due today".to_owned(),
            format!("{key} {title} is due today ({when})."),
        )
    } else {
        (
            "A task is due soon".to_owned(),
            format!("{key} {title} is due on {when}."),
        )
    }
}

/// Sends the reminders that are owed now. Returns how many people were reached.
pub(crate) async fn send_due(state: &AppState) -> anyhow::Result<usize> {
    let now = Utc::now();
    let mut reached = 0;
    for candidate in state.storage.task_reminder_candidates().await? {
        let Some(kind) = reminder_kind(&candidate.due_at, now, candidate.time_zone.as_deref()) else {
            continue;
        };
        // Claimed first: a second pass, a retry or a restart finds it taken and sends nothing.
        if !state.storage.claim_task_reminder(&candidate, kind).await? {
            continue;
        }
        let (in_app, by_mail) = crate::profile::delivery(state, &candidate.user_id, "task_due").await;
        if !in_app && !by_mail {
            // The person chose not to be told; the claim stays so they are not asked again every pass.
            continue;
        }
        let (title, body) = reminder_text(
            kind,
            &candidate.key,
            &candidate.title,
            &candidate.due_at,
            candidate.time_zone.as_deref(),
        );
        let path = format!("/workspaces/{}/tasks/{}", candidate.workspace_id, candidate.key);
        let mut delivered = false;
        if in_app {
            delivered |= state
                .storage
                .create_shared_notification(NewSharedNotification {
                    user_id: candidate.user_id.clone(),
                    workspace_id: Some(candidate.workspace_id.clone()),
                    notification_type: if kind == "overdue" { "task_overdue" } else { "task_due" }.to_owned(),
                    title: title.clone(),
                    body: body.clone(),
                    href: path.clone(),
                })
                .await
                .is_ok();
        }
        if by_mail {
            if let (Some(link), Some(address)) = (state.mail.link(&path), candidate.email.as_deref()) {
                if state.mail.is_ready().await {
                    let message = format!(
                        "{body}\n\nOpen the task:\n\n{link}\n\nYou get at most one reminder when a task falls due and one when it is overdue. Choose how reminders reach you in your profile, under Notifications.\n"
                    );
                    delivered |= state
                        .mail
                        .send_to(address, &format!("{title}: {}", candidate.title), &message, "task_due")
                        .await
                        .is_ok();
                }
            }
        }
        if delivered {
            reached += 1;
        } else {
            state.storage.release_task_reminder(&candidate, kind).await?;
        }
    }
    Ok(reached)
}

#[cfg(test)]
mod tests {
    use super::{reminder_kind, reminder_text, today_in};
    use chrono::{TimeZone, Utc};

    #[test]
    fn a_date_is_due_from_its_first_moment_and_overdue_the_next_day() {
        let at = |day: u32, hour: u32, minute: u32| Utc.with_ymd_and_hms(2026, 12, day, hour, minute, 0).unwrap();
        assert_eq!(reminder_kind("2026-12-10", at(9, 23, 59), None), None);
        assert_eq!(reminder_kind("2026-12-10", at(10, 0, 0), None), Some("due"));
        assert_eq!(reminder_kind("2026-12-10", at(10, 23, 59), None), Some("due"));
        assert_eq!(reminder_kind("2026-12-10", at(11, 0, 0), None), Some("overdue"));
    }

    #[test]
    fn a_time_is_due_a_day_ahead_and_overdue_once_it_has_passed() {
        let at = |day: u32, hour: u32| Utc.with_ymd_and_hms(2026, 12, day, hour, 0, 0).unwrap();
        let due = "2026-12-10T15:00:00+00:00";
        assert_eq!(reminder_kind(due, at(9, 14), None), None);
        assert_eq!(reminder_kind(due, at(9, 15), None), Some("due"));
        assert_eq!(reminder_kind(due, at(10, 15), None), Some("due"));
        assert_eq!(reminder_kind(due, at(10, 16), None), Some("overdue"));
        assert_eq!(reminder_kind("not a date", at(10, 16), None), None);
    }

    #[test]
    fn a_day_starts_at_midnight_in_the_persons_time_zone() {
        let at = |day: u32, hour: u32| Utc.with_ymd_and_hms(2026, 12, day, hour, 0, 0).unwrap();
        let west = Some("America/Los_Angeles");
        // 05:00 UTC on the 10th is the evening of the 9th in Los Angeles: not due yet, as it would be in UTC.
        assert_eq!(today_in(west, at(10, 5)), "2026-12-09");
        assert_eq!(reminder_kind("2026-12-10", at(10, 5), west), None);
        assert_eq!(reminder_kind("2026-12-10", at(10, 5), None), Some("due"));
        assert_eq!(reminder_kind("2026-12-10", at(10, 8), west), Some("due"));
        assert_eq!(reminder_kind("2026-12-10", at(11, 7), west), Some("due"));
        assert_eq!(reminder_kind("2026-12-10", at(11, 8), west), Some("overdue"));
        // East of UTC the day starts before UTC's; an unknown name counts as UTC.
        assert_eq!(today_in(Some("Asia/Tokyo"), at(9, 16)), "2026-12-10");
        assert_eq!(today_in(Some("Mars/Olympus"), at(9, 16)), "2026-12-09");
        assert_eq!(
            reminder_text(
                "due",
                "T-4",
                "Backfill",
                "2026-12-10T15:00:00+00:00",
                Some("Europe/Paris")
            )
            .1,
            "T-4 Backfill is due on 2026-12-10 16:00 Europe/Paris."
        );
    }

    #[test]
    fn a_reminder_names_the_task_and_the_day() {
        assert_eq!(
            reminder_text("overdue", "T-4", "Backfill", "2026-12-10", None),
            (
                "A task is overdue".to_owned(),
                "T-4 Backfill was due on 2026-12-10 and is not done.".to_owned()
            )
        );
        assert_eq!(
            reminder_text("due", "T-4", "Backfill", "2026-12-10T15:00:00+00:00", None).1,
            "T-4 Backfill is due on 2026-12-10 15:00 UTC."
        );
    }
}
