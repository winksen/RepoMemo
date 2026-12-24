//! CAIRN routines (V0.9.63): saved prompts CAIRN runs on a schedule as their owner. The storage keeps the routine, its next date and
//! how many runs failed in a row; the server runs it.

use chrono::NaiveDate;
use repomemo_domain::{AgentRoutine, RecurringSchedule};

use super::*;
use crate::recurring::{check_schedule, occurrence_dates};

/// The most routines a workspace has, the characters of a title and of a prompt, and the failures in a row that pause a routine.
pub const ROUTINES_MAX: i64 = 10;
pub const ROUTINE_TITLE_CHARS: usize = repomemo_domain::limits::SHORT_NAME_CHARS;
pub const ROUTINE_PROMPT_CHARS: usize = repomemo_domain::limits::ROUTINE_PROMPT_CHARS;
pub const ROUTINE_FAILURES_MAX: i64 = 3;

/// A routine to make.
pub struct NewRoutine {
    pub workspace_id: String,
    pub owner_id: String,
    pub title: String,
    pub prompt: String,
    pub schedule: RecurringSchedule,
    /// Run on an event instead of a date (V0.9.64): `files_indexed` or `file_outdated`.
    pub event_kind: Option<String>,
    pub event_folder_id: Option<String>,
    /// The workspaces of the token that made the routine, when it was limited to chosen ones (V0.11.237): every run keeps to them.
    pub token_workspaces: Option<Vec<String>>,
}

/// An event routine runs at most once in this many minutes.
pub const EVENT_DEBOUNCE_MINUTES: i64 = 15;
/// The most files one event run is told about.
pub const EVENT_ITEMS_MAX: i64 = 20;

/// The first date on or after `from` that a schedule falls on, as `YYYY-MM-DD`.
pub fn next_run_on_or_after(schedule: &RecurringSchedule, from: NaiveDate) -> Option<String> {
    let before = from.pred_opt()?;
    let until = from.checked_add_signed(chrono::Duration::days(800))?;
    occurrence_dates(schedule, Some(before), until, 1)
        .first()
        .map(|date| date.format("%Y-%m-%d").to_string())
}

fn routine_from(row: &db::DbRow) -> Result<AgentRoutine, sqlx::Error> {
    Ok(AgentRoutine {
        id: row.get("id")?,
        workspace_id: row.get("workspace_id")?,
        owner_id: row.get("owner_id")?,
        owner_name: row.get("owner_name")?,
        title: row.get("title")?,
        prompt: row.get("prompt")?,
        schedule: serde_json::from_str(&row.get::<String>("schedule_json")?).unwrap_or(RecurringSchedule {
            kind: "weekly".to_owned(),
            interval: 1,
            weekday: Some(0),
            day_of_month: None,
            start_date: "2026-01-01".to_owned(),
        }),
        next_run_date: row.get("next_run_date")?,
        state: row.get("state")?,
        pause_reason: row.get("pause_reason")?,
        failures: row.get("failures")?,
        last_run_at: row.get("last_run_at")?,
        conversation_id: row.get("conversation_id")?,
        event_kind: row.get("event_kind")?,
        event_folder_id: row.get("event_folder_id")?,
    })
}

const SELECT: &str = "SELECT routine.*, owner.display_name AS owner_name FROM agent_routines routine JOIN users owner ON owner.id = routine.owner_id";

impl StorageEngine {
    pub async fn create_agent_routine(&self, routine: NewRoutine) -> Result<AgentRoutine> {
        let title = routine.title.split_whitespace().collect::<Vec<_>>().join(" ");
        let prompt = routine.prompt.trim().to_owned();
        if title.is_empty() || title.chars().count() > ROUTINE_TITLE_CHARS {
            repomemo_domain::bail_invalid!("A routine's title is 1 to {ROUTINE_TITLE_CHARS} characters.");
        }
        if prompt.is_empty() || prompt.chars().count() > ROUTINE_PROMPT_CHARS {
            repomemo_domain::bail_invalid!("A routine's prompt is 1 to {ROUTINE_PROMPT_CHARS} characters.");
        }
        if let Err(problem) = check_schedule(&routine.schedule) {
            repomemo_domain::bail_invalid!("{problem}");
        }
        let count: i64 = self
            .db
            .read("SELECT COUNT(*) FROM agent_routines WHERE workspace_id = ?1")
            .bind(&routine.workspace_id)
            .scalar()
            .await?;
        if count >= ROUTINES_MAX {
            repomemo_domain::bail_conflict!("A workspace has at most {ROUTINES_MAX} routines. Delete one first.");
        }
        if let Some(kind) = routine.event_kind.as_deref() {
            if !["files_indexed", "file_outdated"].contains(&kind) {
                repomemo_domain::bail_invalid!("An event is files_indexed or file_outdated.");
            }
        } else if routine.event_folder_id.is_some() {
            repomemo_domain::bail_invalid!("A folder only goes with an event.");
        }
        let today = self.person_today(&routine.owner_id).await?;
        let next = if routine.event_kind.is_some() {
            Some(today.to_string())
        } else {
            next_run_on_or_after(&routine.schedule, today)
        };
        let Some(next) = next else {
            repomemo_domain::bail_invalid!("That schedule never runs.");
        };
        let id = Uuid::new_v4().to_string();
        self.db.write(
            "INSERT INTO agent_routines (id, workspace_id, owner_id, title, prompt, schedule_json, next_run_date, state, failures, created_at, event_kind, event_folder_id, event_checked_at, token_workspaces_json) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'active', 0, ?8, ?9, ?10, ?8, ?11)",
        )
        .bind(&id)
        .bind(&routine.workspace_id)
        .bind(&routine.owner_id)
        .bind(&title)
        .bind(&prompt)
        .bind(serde_json::to_string(&routine.schedule)?)
        .bind(&next)
        .bind(Utc::now().to_rfc3339())
        .bind(&routine.event_kind)
        .bind(&routine.event_folder_id)
        .bind(routine.token_workspaces.as_ref().map(serde_json::to_string).transpose()?)
        .execute()
        .await?;
        self.get_agent_routine(&id).await
    }

    /// The workspaces a routine's runs are limited to because a limited token made it (V0.11.237); none when it has no limit.
    pub async fn routine_token_workspaces(&self, routine_id: &str) -> Result<Option<Vec<String>>> {
        let stored: Option<String> = self
            .db
            .read("SELECT token_workspaces_json FROM agent_routines WHERE id = ?1")
            .bind(routine_id)
            .scalar_optional()
            .await?
            .flatten();
        Ok(stored.and_then(|json| serde_json::from_str(&json).ok()))
    }

    pub async fn get_agent_routine(&self, routine_id: &str) -> Result<AgentRoutine> {
        let row = self
            .db
            .read(format!("{SELECT} WHERE routine.id = ?1"))
            .bind(routine_id)
            .fetch_optional()
            .await?
            .ok_or_else(|| repomemo_domain::not_found!("That routine was not found."))?;
        Ok(routine_from(&row)?)
    }

    pub async fn list_agent_routines(&self, workspace_id: &str) -> Result<Vec<AgentRoutine>> {
        let rows = self
            .db
            .read(format!(
                "{SELECT} WHERE routine.workspace_id = ?1 ORDER BY routine.created_at, routine.id"
            ))
            .bind(workspace_id)
            .fetch_all()
            .await?;
        Ok(rows.iter().map(routine_from).collect::<Result<_, _>>()?)
    }

    pub async fn delete_agent_routine(&self, routine_id: &str) -> Result<()> {
        self.db
            .write("DELETE FROM agent_routines WHERE id = ?1")
            .bind(routine_id)
            .execute()
            .await?;
        Ok(())
    }

    /// The active routines whose date has come where their owner is, oldest first.
    pub async fn due_agent_routines(&self, now: chrono::DateTime<Utc>) -> Result<Vec<AgentRoutine>> {
        let archived = dialect::json_text(self.db.backend(), "settings_json", "$.archived_at");
        let rows = self.db.read(format!(
            "{SELECT} WHERE routine.state = 'active' AND routine.event_kind IS NULL AND routine.next_run_date <= ?1 AND routine.workspace_id NOT IN (SELECT id FROM workspaces WHERE {archived} IS NOT NULL) ORDER BY routine.next_run_date, routine.created_at, routine.id LIMIT 50"
        ))
        .bind(crate::zones::latest_day(now).to_string())
        .fetch_all()
        .await?;
        let mut due = Vec::new();
        for routine in rows.iter().map(routine_from) {
            let routine = routine?;
            let zone = self.user_time_zone(&routine.owner_id).await?;
            if routine.next_run_date <= day_in(zone.as_deref(), now).to_string() {
                due.push(routine);
            }
        }
        Ok(due)
    }

    /// The active routines that run on an event.
    pub async fn event_agent_routines(&self) -> Result<Vec<AgentRoutine>> {
        let archived = dialect::json_text(self.db.backend(), "settings_json", "$.archived_at");
        let rows = self.db.read(format!(
            "{SELECT} WHERE routine.state = 'active' AND routine.event_kind IS NOT NULL AND routine.workspace_id NOT IN (SELECT id FROM workspaces WHERE {archived} IS NOT NULL) ORDER BY routine.created_at, routine.id LIMIT 200"
        ))
        .fetch_all()
        .await?;
        Ok(rows.iter().map(routine_from).collect::<Result<_, _>>()?)
    }

    /// When an event routine last looked, so the next run is told only what came after.
    /// How many times an event routine ran on `day` (a UTC date), and whether its chat was already told the cap was reached (V0.11.42).
    pub async fn agent_routine_event_runs(&self, routine_id: &str, day: &str) -> Result<(i64, bool)> {
        let row: Option<(Option<String>, i64, Option<String>)> = self
            .db
            .read("SELECT event_runs_day, event_runs, event_capped_day FROM agent_routines WHERE id = ?1")
            .bind(routine_id)
            .fetch_optional_as()
            .await?;
        Ok(row.map_or((0, false), |(runs_day, runs, capped_day)| {
            let runs = if runs_day.as_deref() == Some(day) { runs } else { 0 };
            (runs, capped_day.as_deref() == Some(day))
        }))
    }

    /// Counts one run of an event routine on `day`.
    pub async fn count_agent_routine_event_run(&self, routine_id: &str, day: &str) -> Result<()> {
        self.db.write(
            "UPDATE agent_routines SET event_runs = CASE WHEN event_runs_day = ?2 THEN event_runs + 1 ELSE 1 END, event_runs_day = ?2 WHERE id = ?1",
        )
        .bind(routine_id)
        .bind(day)
        .execute()
        .await?;
        Ok(())
    }

    pub async fn note_agent_routine_capped(&self, routine_id: &str, day: &str) -> Result<()> {
        self.db
            .write("UPDATE agent_routines SET event_capped_day = ?2 WHERE id = ?1")
            .bind(routine_id)
            .bind(day)
            .execute()
            .await?;
        Ok(())
    }

    pub async fn agent_routine_event_checked_at(&self, routine_id: &str) -> Result<String> {
        Ok(self
            .db
            .read("SELECT event_checked_at FROM agent_routines WHERE id = ?1")
            .bind(routine_id)
            .scalar_optional::<Option<String>>()
            .await?
            .flatten()
            .unwrap_or_default())
    }

    pub async fn set_agent_routine_event_checked_at(&self, routine_id: &str, at: &str) -> Result<()> {
        self.db
            .write("UPDATE agent_routines SET event_checked_at = ?2 WHERE id = ?1")
            .bind(routine_id)
            .bind(at)
            .execute()
            .await?;
        Ok(())
    }

    /// The files an event routine is about: indexed since a time (in its folder, when it names one), or marked outdated since then.
    /// Newest first, at most `EVENT_ITEMS_MAX`, with how many there are in all.
    pub async fn routine_event_files(
        &self,
        workspace_id: &str,
        kind: &str,
        folder_id: Option<&str>,
        since: &str,
    ) -> Result<(Vec<(String, String, String)>, i64)> {
        let (from, time) = if kind == "file_outdated" {
            (
                "artifacts a JOIN artifact_lifecycle l ON l.artifact_id = a.id AND l.status = 'outdated'",
                "l.updated_at",
            )
        } else {
            ("artifacts a", "a.indexed_at")
        };
        let filter = format!(
            "FROM {from} WHERE a.workspace_id = ?1 AND {time} > ?2 AND (CAST(?3 AS TEXT) IS NULL OR a.folder_id = ?3)"
        );
        let total: i64 = self
            .db
            .read(format!("SELECT COUNT(*) {filter}"))
            .bind(workspace_id)
            .bind(since)
            .bind(folder_id)
            .scalar()
            .await?;
        let rows = self
            .db
            .read(format!(
                "SELECT a.id, a.title, a.path {filter} ORDER BY {time} DESC, a.id LIMIT ?4"
            ))
            .bind(workspace_id)
            .bind(since)
            .bind(folder_id)
            .bind(EVENT_ITEMS_MAX)
            .fetch_all_as()
            .await?;
        Ok((rows, total))
    }

    /// Pauses a routine and says why; a person resumes it.
    pub async fn pause_agent_routine(&self, routine_id: &str, reason: &str) -> Result<()> {
        self.db
            .write("UPDATE agent_routines SET state = 'paused', pause_reason = ?2 WHERE id = ?1")
            .bind(routine_id)
            .bind(reason)
            .execute()
            .await?;
        Ok(())
    }

    /// Resumes a routine from its next date, with its failures forgotten.
    pub async fn resume_agent_routine(&self, routine_id: &str) -> Result<AgentRoutine> {
        let routine = self.get_agent_routine(routine_id).await?;
        let next = next_run_on_or_after(&routine.schedule, self.person_today(&routine.owner_id).await?)
            .unwrap_or(routine.next_run_date);
        self.db.write(
            "UPDATE agent_routines SET state = 'active', pause_reason = NULL, failures = 0, next_run_date = ?2 WHERE id = ?1",
        )
        .bind(routine_id)
        .bind(next)
        .execute()
        .await?;
        self.get_agent_routine(routine_id).await
    }

    /// Records how a run went: a success clears the failures and moves to the next date, and the third failure in a row pauses the
    /// routine. A failed run is not tried again before its next date.
    pub async fn record_agent_routine_run(
        &self,
        routine_id: &str,
        succeeded: bool,
        conversation_id: Option<&str>,
        failure: &str,
    ) -> Result<AgentRoutine> {
        let routine = self.get_agent_routine(routine_id).await?;
        let today = self.person_today(&routine.owner_id).await?;
        let tomorrow = today.succ_opt().unwrap_or(today);
        let next = next_run_on_or_after(&routine.schedule, tomorrow).unwrap_or(routine.next_run_date.clone());
        let failures = if succeeded { 0 } else { routine.failures + 1 };
        let pause = !succeeded && failures >= ROUTINE_FAILURES_MAX;
        self.db.write(
            "UPDATE agent_routines SET failures = ?2, next_run_date = ?3, last_run_at = ?4, conversation_id = COALESCE(?5, conversation_id), state = CASE WHEN ?6 = 1 THEN 'paused' ELSE state END, pause_reason = CASE WHEN ?6 = 1 THEN ?7 ELSE pause_reason END WHERE id = ?1",
        )
        .bind(routine_id)
        .bind(failures)
        .bind(next)
        .bind(Utc::now().to_rfc3339())
        .bind(conversation_id)
        .bind(pause)
        .bind(format!("It failed {ROUTINE_FAILURES_MAX} times in a row: {failure}"))
        .execute()
        .await?;
        self.get_agent_routine(routine_id).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn weekly_monday() -> RecurringSchedule {
        RecurringSchedule {
            kind: "weekly".to_owned(),
            interval: 1,
            weekday: Some(0),
            day_of_month: None,
            start_date: "2026-01-01".to_owned(),
        }
    }

    #[test]
    fn the_next_run_is_the_first_matching_day_on_or_after_a_date() {
        // 2026-11-24 is a Tuesday; the next Monday is 2026-11-30, and a Monday itself counts.
        let tuesday = NaiveDate::from_ymd_opt(2026, 11, 24).unwrap();
        assert_eq!(
            next_run_on_or_after(&weekly_monday(), tuesday).as_deref(),
            Some("2026-11-30")
        );
        let monday = NaiveDate::from_ymd_opt(2026, 11, 30).unwrap();
        assert_eq!(
            next_run_on_or_after(&weekly_monday(), monday).as_deref(),
            Some("2026-11-30")
        );
    }
}
