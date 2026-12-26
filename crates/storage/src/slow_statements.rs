//! The slowest statements of the day (V0.12.189), so that an administrator can name one in a report: their text, which is ours, and never
//! the values they ran with.

use std::{
    collections::HashMap,
    sync::{Mutex, PoisonError},
    time::Duration,
};

use crate::*;

/// What counts as slow. It includes the wait for a connection, which is most of it when one writer holds the others up.
const SLOW: Duration = Duration::from_millis(100);
/// The most different statements kept.
const KEPT: usize = 200;
const SHOWN: usize = 20;

#[derive(Default)]
struct Slow {
    count: u64,
    total: Duration,
    longest: Duration,
    /// One text of it as it ran, to ask the database for its plan.
    ran: String,
}

/// shortcut: since the start of this server or midnight UTC, and for this server only; store them when a longer history is asked for.
static TODAY: Mutex<Option<(chrono::NaiveDate, HashMap<String, Slow>)>> = Mutex::new(None);

/// One slow statement, without its values.
#[derive(Debug, Clone, serde::Serialize)]
pub struct SlowStatement {
    pub sql: String,
    /// How often it was slow today, not how often it ran.
    pub count: u64,
    pub total_ms: u64,
    pub longest_ms: u64,
    /// The database's plan, a line each; empty when it gives none (PostgreSQL before 16).
    pub plan: Vec<String>,
}

/// The same text for every number of values: `?3` and `$3` are `?`, a list of them is one.
fn shape(sql: &str) -> String {
    let mut text = String::with_capacity(sql.len());
    let words = sql.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut characters = words.chars().peekable();
    while let Some(character) = characters.next() {
        let numbered = characters.peek().is_some_and(char::is_ascii_digit);
        if character == '?' || (character == '$' && numbered) {
            while characters.next_if(char::is_ascii_digit).is_some() {}
            text.push('?');
        } else {
            text.push(character);
        }
    }
    for list in ["?, ?", "(?), (?)"] {
        let one = &list[..list.find(", ").unwrap_or(0)];
        while text.contains(list) {
            text = text.replace(list, one);
        }
    }
    text
}

/// Notes a statement that took `took`.
pub(crate) fn note(sql: &str, took: Duration) {
    if took < SLOW {
        return;
    }
    let today = Utc::now().date_naive();
    let mut held = TODAY.lock().unwrap_or_else(PoisonError::into_inner);
    let (day, statements) = held.get_or_insert_with(|| (today, HashMap::new()));
    if *day != today {
        *day = today;
        statements.clear();
    }
    let shape = shape(sql);
    if statements.len() >= KEPT && !statements.contains_key(&shape) {
        let least = statements
            .iter()
            .min_by_key(|(_, slow)| slow.total)
            .map(|(text, _)| text.clone());
        if let Some(least) = least {
            statements.remove(&least);
        }
    }
    let slow = statements.entry(shape).or_default();
    slow.count += 1;
    slow.total += took;
    slow.longest = slow.longest.max(took);
    if slow.ran.is_empty() {
        sql.clone_into(&mut slow.ran);
    }
}

impl StorageEngine {
    /// The statements that took the most time today, each with the plan the database would use for it now.
    pub async fn slow_statements(&self) -> Vec<SlowStatement> {
        let today = Utc::now().date_naive();
        let mut slowest: Vec<(SlowStatement, String)> = {
            let held = TODAY.lock().unwrap_or_else(PoisonError::into_inner);
            let statements = held
                .iter()
                .filter(|(day, _)| *day == today)
                .flat_map(|(_, statements)| statements);
            statements
                .map(|(sql, slow)| {
                    let statement = SlowStatement {
                        sql: sql.clone(),
                        count: slow.count,
                        total_ms: slow.total.as_millis() as u64,
                        longest_ms: slow.longest.as_millis() as u64,
                        plan: Vec::new(),
                    };
                    (statement, slow.ran.clone())
                })
                .collect()
        };
        slowest.sort_by_key(|(statement, _)| std::cmp::Reverse(statement.total_ms));
        slowest.truncate(SHOWN);
        let mut answer = Vec::with_capacity(slowest.len());
        for (mut statement, ran) in slowest {
            statement.plan = self.db.plan(&ran).await.unwrap_or_default();
            answer.push(statement);
        }
        answer
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_statement_has_one_shape_whatever_the_number_of_values() {
        let expected = "SELECT id FROM t WHERE id IN (?) AND name = ?";
        assert_eq!(
            shape("SELECT id\n   FROM t WHERE id IN (?1, ?2, ?3) AND name = ?4"),
            expected
        );
        assert_eq!(shape("SELECT id FROM t WHERE id IN ($1) AND name = $2"), expected);
        assert_eq!(
            shape("INSERT INTO t VALUES (?1, ?2), (?3, ?4), (?5, ?6)"),
            "INSERT INTO t VALUES (?)"
        );
        assert_eq!(shape("SELECT '$' || price"), "SELECT '$' || price");
    }

    crate::tests_postgres::on_both! {
        async fn a_slow_statement_is_listed_with_its_plan_and_without_its_values(storage) {
            let run = "SELECT display_name FROM users WHERE email = ?1 AND 7 = 7";
            note(run, Duration::from_millis(5));
            note(run, Duration::from_millis(150));
            // An hour, so that it stays among the slowest beside the other tests.
            note(run, Duration::from_secs(3600));
            let slow = storage.slow_statements().await;
            let found = slow.iter().find(|slow| slow.sql.contains("7 = 7")).unwrap();
            // The two databases may both have run this test.
            assert!(found.count >= 2 && found.longest_ms == 3_600_000, "{found:?}");
            assert_eq!(found.sql, "SELECT display_name FROM users WHERE email = ? AND 7 = 7");
            if !storage.on_postgres() {
                assert!(found.plan.iter().any(|line| line.contains("users")), "{found:?}");
            }
        }
    }
}
