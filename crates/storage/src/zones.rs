//! The day it is for a person (V0.12.145). Schedules go by dates, so they need no hour: the day begins at midnight in the person's
//! time zone, on the days the clocks change too, and in UTC while they have none.

use chrono::{DateTime, NaiveDate, Utc};

use super::*;

/// The day `now` falls on in an IANA time zone, or in UTC when there is none or its name is not known.
pub fn day_in(time_zone: Option<&str>, now: DateTime<Utc>) -> NaiveDate {
    time_zone
        .and_then(|name| jiff::tz::TimeZone::get(name).ok())
        .zip(jiff::Timestamp::from_second(now.timestamp()).ok())
        .map(|(zone, at)| at.to_zoned(zone).date())
        .and_then(|date| NaiveDate::from_ymd_opt(date.year().into(), date.month() as u32, date.day() as u32))
        .unwrap_or_else(|| now.date_naive())
}

/// No place on earth is further ahead than fourteen hours, so nothing is due anywhere after this day.
pub(crate) fn latest_day(now: DateTime<Utc>) -> NaiveDate {
    (now + chrono::Duration::hours(14)).date_naive()
}

impl StorageEngine {
    /// The day it is now for a person.
    pub async fn person_today(&self, user_id: &str) -> Result<NaiveDate> {
        Ok(day_in(self.user_time_zone(user_id).await?.as_deref(), Utc::now()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_begins_at_midnight_where_the_person_is_when_the_clocks_change_too() {
        let day = |zone, at: &str| day_in(zone, at.parse().unwrap()).to_string();
        for (at, paris) in [
            // Clocks go forward in the night to 29 March and back in the night to 25 October.
            ("2026-03-28T22:59:00Z", "2026-03-28"),
            ("2026-03-28T23:00:00Z", "2026-03-29"),
            ("2026-03-29T21:59:00Z", "2026-03-29"),
            ("2026-03-29T22:00:00Z", "2026-03-30"),
            ("2026-10-24T22:00:00Z", "2026-10-25"),
            ("2026-10-25T22:59:00Z", "2026-10-25"),
            ("2026-10-25T23:00:00Z", "2026-10-26"),
        ] {
            assert_eq!(day(Some("Europe/Paris"), at), paris, "{at}");
        }
        assert_eq!(day(None, "2026-03-28T23:00:00Z"), "2026-03-28");
        assert_eq!(day(Some("Nowhere/Known"), "2026-03-28T23:00:00Z"), "2026-03-28");
    }

    crate::tests_postgres::on_both! {
        async fn a_schedule_runs_on_the_day_of_whoever_made_it(storage) {
            let (user, workspace, _) = crate::tests_postgres::person_workspace_file(storage, "guide.md").await;
            let schedule = repomemo_domain::RecurringSchedule {
                kind: "daily".into(), interval: 1, weekday: None, day_of_month: None, start_date: "2026-12-08".into(),
            };
            let task = NewRecurringTask {
                title: "Look".into(), priority: "low".into(), missed_policy: "latest".into(), schedule: Some(schedule), ..Default::default()
            };
            storage.create_recurring_task(&workspace, &user, task).await.unwrap();
            // Noon UTC on the 7th is the 8th on Kiritimati, and still the 7th for someone without a zone.
            let noon: DateTime<Utc> = "2026-12-07T12:00:00Z".parse().unwrap();
            assert!(storage.make_due_recurring_tasks(noon).await.unwrap().is_empty());
            storage.set_user_time_zone(&user, "Pacific/Kiritimati", false).await.unwrap();
            assert_eq!(storage.make_due_recurring_tasks(noon).await.unwrap().len(), 1);
            assert!(storage.make_due_recurring_tasks(noon).await.unwrap().is_empty(), "once");
        }
    }
}
