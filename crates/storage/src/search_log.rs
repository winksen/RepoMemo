//! What people searched for (V0.14.124).

use super::*;
use std::collections::HashMap;

/// How long a search is kept.
pub const SEARCH_LOG_DAYS: i64 = 90;
/// The recent and the frequent searches offered to a person.
const OFFERED: usize = 5;

impl StorageEngine {
    /// Keeps a search someone made and how many results it had, and drops what is older than [`SEARCH_LOG_DAYS`].
    pub async fn log_search(&self, workspace_id: &str, user_id: &str, query: &str, results: i64) -> Result<()> {
        let query = query.split_whitespace().collect::<Vec<_>>().join(" ");
        if query.is_empty() {
            return Ok(());
        }
        let now = Utc::now();
        self.db
            .write("DELETE FROM search_log WHERE workspace_id = ?1 AND created_at < ?2")
            .bind(workspace_id)
            .bind((now - chrono::Duration::days(SEARCH_LOG_DAYS)).to_rfc3339())
            .execute()
            .await?;
        self.db
            .write(
                "INSERT INTO search_log (id, workspace_id, user_id, query, results, created_at) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            )
            .bind(Uuid::new_v4().to_string())
            .bind(workspace_id)
            .bind(user_id)
            .bind(query)
            .bind(results)
            .bind(now.to_rfc3339())
            .execute()
            .await?;
        Ok(())
    }

    /// A person's own searches: the last ones, and those made more than once.
    pub async fn search_history(&self, workspace_id: &str, user_id: &str) -> Result<repomemo_domain::SearchHistory> {
        let newest: Vec<String> = self
            .db
            .read(
                "SELECT query FROM search_log WHERE workspace_id = ?1 AND user_id = ?2 \
                 ORDER BY created_at DESC LIMIT 500",
            )
            .bind(workspace_id)
            .bind(user_id)
            .scalar_all()
            .await?;
        let mut order: Vec<(String, usize)> = Vec::new();
        for query in newest {
            match order.iter_mut().find(|(kept, _)| kept.eq_ignore_ascii_case(&query)) {
                Some((_, count)) => *count += 1,
                None => order.push((query, 1)),
            }
        }
        let recent: Vec<String> = order.iter().take(OFFERED).map(|(query, _)| query.clone()).collect();
        // A stable sort: of two as frequent, the newer comes first.
        order.sort_by_key(|entry| std::cmp::Reverse(entry.1));
        let frequent = order
            .into_iter()
            .filter(|(query, count)| *count > 1 && !recent.contains(query))
            .take(OFFERED)
            .map(|(query, _)| query)
            .collect();
        Ok(repomemo_domain::SearchHistory { recent, frequent })
    }

    /// What the workspace looked for and did not find, within [`SEARCH_LOG_DAYS`] (V0.14.143).
    pub async fn search_health(&self, workspace_id: &str) -> Result<repomemo_domain::SearchHealth> {
        let since = (Utc::now() - chrono::Duration::days(SEARCH_LOG_DAYS)).to_rfc3339();
        let rows = self
            .db
            .read(
                "SELECT query, user_id, results, created_at FROM search_log \
                 WHERE workspace_id = ?1 AND created_at >= ?2 ORDER BY created_at DESC LIMIT 20000",
            )
            .bind(workspace_id)
            .bind(since)
            .fetch_all_as::<(String, String, i64, String)>()
            .await?;
        Ok(health_of(&rows))
    }

    /// Forgets what a person searched for in a workspace.
    pub async fn clear_search_history(&self, workspace_id: &str, user_id: &str) -> Result<()> {
        self.db
            .write("DELETE FROM search_log WHERE workspace_id = ?1 AND user_id = ?2")
            .bind(workspace_id)
            .bind(user_id)
            .execute()
            .await?;
        Ok(())
    }
}

/// The most unanswered searches listed.
const GAPS_LISTED: usize = 20;

/// `rows` are `(query, user, results, created_at)`, newest first: a gap is written as it was last typed.
fn health_of(rows: &[(String, String, i64, String)]) -> repomemo_domain::SearchHealth {
    let mut gaps: HashMap<String, (String, i64, std::collections::HashSet<&str>)> = HashMap::new();
    for (query, user, results, _) in rows {
        if *results == 0 {
            let gap = gaps
                .entry(query.to_lowercase())
                .or_insert_with(|| (query.clone(), 0, Default::default()));
            gap.1 += 1;
            gap.2.insert(user);
        }
    }
    let mut gaps = gaps
        .into_values()
        .map(|(query, searches, people)| repomemo_domain::SearchGap {
            query,
            searches,
            people: people.len() as i64,
        })
        .collect::<Vec<_>>();
    gaps.sort_by(|a, b| (b.searches, b.people, &a.query).cmp(&(a.searches, a.people, &b.query)));
    gaps.truncate(GAPS_LISTED);
    let mut weeks: std::collections::BTreeMap<String, (i64, i64)> = Default::default();
    for (_, _, results, created_at) in rows {
        let Some(day) = created_at
            .get(..10)
            .and_then(|day| chrono::NaiveDate::parse_from_str(day, "%Y-%m-%d").ok())
        else {
            continue;
        };
        let monday = day - chrono::Duration::days(i64::from(chrono::Datelike::weekday(&day).num_days_from_monday()));
        let week = weeks.entry(monday.to_string()).or_default();
        week.0 += 1;
        week.1 += i64::from(*results == 0);
    }
    let weeks = weeks
        .into_iter()
        .map(|(week, (searches, empty))| repomemo_domain::SearchWeek { week, searches, empty })
        .collect();
    repomemo_domain::SearchHealth { gaps, weeks }
}

#[cfg(test)]
mod health_tests {
    use super::*;

    #[test]
    fn gaps_are_counted_without_names() {
        let row = |query: &str, user: &str, results| {
            (
                query.to_owned(),
                user.to_owned(),
                results,
                "2026-01-07T10:00:00Z".to_owned(),
            )
        };
        let found = health_of(&[
            row("Retry", "a", 0),
            row("retry", "b", 0),
            row("retry", "a", 3),
            row("auth", "a", 0),
        ]);
        assert_eq!(
            (
                found.gaps[0].query.as_str(),
                found.gaps[0].searches,
                found.gaps[0].people
            ),
            ("Retry", 2, 2)
        );
        assert_eq!(found.gaps.len(), 2);
        assert_eq!(
            (
                found.weeks[0].week.as_str(),
                found.weeks[0].searches,
                found.weeks[0].empty
            ),
            ("2026-01-05", 4, 3)
        );
    }
}
