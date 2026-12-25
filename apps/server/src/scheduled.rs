//! What the server does by itself and when (V0.12.205): one list with the last run, the next and the result, so that a backup that has not
//! run for two days stands out.

use std::{
    collections::BTreeMap,
    sync::{Mutex, PoisonError},
};

use chrono::{DateTime, Duration, Utc};
use serde::Serialize;

use crate::AppState;

/// The last run of each piece of work that keeps no record of its own, since the server started.
static RUNS: Mutex<BTreeMap<&'static str, (DateTime<Utc>, String)>> = Mutex::new(BTreeMap::new());

pub(crate) const REPOSITORIES: &str = "Look for new commits";
pub(crate) const CONNECTORS: &str = "Sync trackers";
pub(crate) const NEWER_VERSION: &str = "Look for a newer version";
pub(crate) const MODELS: &str = "Compare the models in use with what is offered";

/// Notes that a piece of scheduled work ended, and how.
pub(crate) fn ended(name: &'static str, result: impl Into<String>) {
    let mut runs = RUNS.lock().unwrap_or_else(PoisonError::into_inner);
    runs.insert(name, (Utc::now(), result.into()));
}

#[derive(Debug, Serialize)]
pub(crate) struct ScheduledWork {
    pub(crate) name: &'static str,
    /// None while it is turned off.
    pub(crate) every_seconds: Option<i64>,
    pub(crate) last_run_at: Option<DateTime<Utc>>,
    pub(crate) next_run_at: Option<DateTime<Utc>>,
    /// How the last run ended, in words.
    pub(crate) result: String,
    /// It should have run by now, twice over, or its last run failed.
    pub(crate) needs_a_look: bool,
}

impl ScheduledWork {
    /// `since` is when the server started: work that never ran is late only when it had the time.
    fn new(
        name: &'static str,
        every: Option<Duration>,
        last: Option<DateTime<Utc>>,
        result: String,
        failed: bool,
        since: DateTime<Utc>,
    ) -> Self {
        let from = last.unwrap_or(since);
        let late = every.is_some_and(|every| Utc::now() - from > every * 2);
        Self {
            name,
            every_seconds: every.map(|every| every.num_seconds()),
            last_run_at: last,
            next_run_at: every.map(|every| from + every),
            result,
            needs_a_look: every.is_some() && (late || failed),
        }
    }
}

pub(crate) fn list(state: &AppState) -> Vec<ScheduledWork> {
    let settings = state.settings();
    let started = Utc::now() - Duration::seconds(state.instance.started.elapsed().as_secs() as i64);
    let time = |text: &str| DateTime::parse_from_rfc3339(text).ok().map(|time| time.to_utc());
    let on = |seconds: u64| (seconds > 0).then(|| Duration::seconds(seconds as i64));
    let mut works = Vec::new();

    let maintenance = crate::system::maintenance_status(state);
    let (result, failed) = match &maintenance.last_report {
        Some(report) if report.failures > 0 => (
            format!("{} step(s) failed: {}", report.failures, report.failed_steps.join(", ")),
            true,
        ),
        Some(_) => ("done".to_owned(), false),
        None => ("not yet since the server started".to_owned(), false),
    };
    let every = on(settings.maintenance.interval.as_secs());
    let last = maintenance.last_finished_at.as_deref().and_then(time);
    let name = "Maintenance, with reminders, digests, routines and recurring tasks";
    let mut work = ScheduledWork::new(name, every, last, result, failed, started);
    work.next_run_at = maintenance.next_run_at.as_deref().and_then(time);
    works.push(work);

    // The backups are a folder on the disk, so the last one is known after a restart too.
    let backups = crate::backup::overview(state);
    let status = &backups.status;
    let failed = !status.running && status.operation == Some("backup") && status.succeeded == Some(false);
    let result = match (failed, backups.backups.first()) {
        (true, _) => status.message.clone().unwrap_or_else(|| "failed".to_owned()),
        (false, Some(backup)) => backup.name.clone(),
        (false, None) => "no backup is kept".to_owned(),
    };
    let last = backups.backups.first().and_then(|backup| time(&backup.created_at));
    let every = on(settings.backup_interval_hours * 3600);
    works.push(ScheduledWork::new("Backup", every, last, result, failed, started));

    let runs = RUNS.lock().unwrap_or_else(PoisonError::into_inner);
    let polling = settings.repo_poll_interval.and_then(|wait| on(wait.as_secs()));
    let day = settings.update_check.then(|| Duration::days(1));
    for (name, every) in [
        (REPOSITORIES, polling),
        (CONNECTORS, polling),
        (NEWER_VERSION, day),
        (MODELS, on(crate::model_watch::WEEK.as_secs())),
    ] {
        let run = runs.get(name);
        let result = run.map_or_else(
            || "not yet since the server started".to_owned(),
            |(_, result)| result.clone(),
        );
        works.push(ScheduledWork::new(
            name,
            every,
            run.map(|(at, _)| *at),
            result,
            false,
            started,
        ));
    }
    works
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_backup_that_has_not_run_for_two_days_stands_out() {
        let ago = |hours| Utc::now() - Duration::hours(hours);
        let work =
            |every, last, failed| ScheduledWork::new("Backup", every, last, String::new(), failed, ago(1)).needs_a_look;
        let daily = Some(Duration::hours(24));
        assert!(work(daily, Some(ago(49)), false));
        assert!(!work(daily, Some(ago(30)), false));
        assert!(!work(daily, None, false), "the server has only just started");
        assert!(work(daily, Some(ago(1)), true));
        assert!(!work(None, Some(ago(900)), true), "turned off");
    }
}
