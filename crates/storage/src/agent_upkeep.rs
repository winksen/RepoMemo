//! Memory upkeep (V0.9.56): the switch, the findings of the weekly pass and the few facts the pass reads that only the database holds.

use repomemo_domain::{UpkeepFinding, UpkeepSettings};

use super::*;

/// The most open findings a workspace keeps; a pass adds none past it.
pub const UPKEEP_OPEN_MAX: i64 = 100;
/// The most findings one pass adds.
pub const UPKEEP_PER_PASS_MAX: usize = 20;

/// A finding the pass adds.
#[derive(Debug, Clone)]
pub struct NewUpkeepFinding {
    /// `possible_contradiction`, `unanswered_question` or `unused_playbook`.
    pub kind: &'static str,
    /// Stable for the same facts, so a resolved finding is not raised again.
    pub fingerprint: String,
    pub title: String,
    pub detail: String,
    pub evidence: String,
    pub artifact_id: Option<String>,
}

/// One question that was asked, what was answered and by whom, as the pass reads it.
#[derive(Debug, Clone)]
pub struct AskedQuestion {
    pub label: String,
    pub answer: String,
    pub user_id: String,
}

fn finding_from(row: &db::DbRow) -> Result<UpkeepFinding, sqlx::Error> {
    Ok(UpkeepFinding {
        id: row.get("id")?,
        workspace_id: row.get("workspace_id")?,
        kind: row.get("kind")?,
        title: row.get("title")?,
        detail: row.get("detail")?,
        evidence: row.get("evidence")?,
        artifact_id: row.get("artifact_id")?,
        created_at: row.get("created_at")?,
    })
}

impl StorageEngine {
    pub async fn upkeep_settings(&self, workspace_id: &str) -> Result<UpkeepSettings> {
        let row = self
            .db
            .read("SELECT enabled, last_run_at FROM agent_upkeep_settings WHERE workspace_id = ?1")
            .bind(workspace_id)
            .fetch_optional()
            .await?;
        Ok(match row {
            Some(row) => UpkeepSettings {
                enabled: row.get::<i64>("enabled")? != 0,
                last_run_at: row.get("last_run_at")?,
            },
            None => UpkeepSettings {
                enabled: false,
                last_run_at: None,
            },
        })
    }

    pub async fn set_upkeep_enabled(&self, workspace_id: &str, enabled: bool) -> Result<()> {
        self.db.write(
            "INSERT INTO agent_upkeep_settings (workspace_id, enabled) VALUES (?1, ?2) ON CONFLICT(workspace_id) DO UPDATE SET enabled = excluded.enabled",
        )
        .bind(workspace_id)
        .bind(i64::from(enabled))
        .execute()
        .await?;
        Ok(())
    }

    /// The workspaces whose upkeep is on and that were not run since `cutoff`.
    pub async fn workspaces_due_for_upkeep(&self, cutoff: &str) -> Result<Vec<String>> {
        let archived = dialect::json_text(self.db.backend(), "settings_json", "$.archived_at");
        Ok(self.db.read(
            format!("SELECT workspace_id FROM agent_upkeep_settings WHERE enabled = 1 AND (last_run_at IS NULL OR last_run_at < ?1) AND workspace_id NOT IN (SELECT id FROM workspaces WHERE {archived} IS NOT NULL) ORDER BY workspace_id"),
        )
        .bind(cutoff)
        .scalar_all()
        .await?)
    }

    pub async fn mark_upkeep_run(&self, workspace_id: &str) -> Result<()> {
        self.db
            .write("UPDATE agent_upkeep_settings SET last_run_at = ?2 WHERE workspace_id = ?1")
            .bind(workspace_id)
            .bind(Utc::now().to_rfc3339())
            .execute()
            .await?;
        Ok(())
    }

    /// Adds a finding unless the same facts were found before (open or resolved) or the workspace already holds the most it keeps.
    /// Returns whether one was added.
    pub async fn add_upkeep_finding(&self, workspace_id: &str, finding: &NewUpkeepFinding) -> Result<bool> {
        let open: i64 = self
            .db
            .read("SELECT COUNT(*) FROM agent_upkeep_findings WHERE workspace_id = ?1 AND state = 'open'")
            .bind(workspace_id)
            .scalar()
            .await?;
        if open >= UPKEEP_OPEN_MAX {
            return Ok(false);
        }
        let done = self.db.write(
            "INSERT INTO agent_upkeep_findings (id, workspace_id, kind, fingerprint, title, detail, evidence, artifact_id, state, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 'open', ?9) ON CONFLICT DO NOTHING",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(workspace_id)
        .bind(finding.kind)
        .bind(&finding.fingerprint)
        .bind(&finding.title)
        .bind(&finding.detail)
        .bind(&finding.evidence)
        .bind(&finding.artifact_id)
        .bind(Utc::now().to_rfc3339())
        .execute()
        .await?;
        Ok(done > 0)
    }

    pub async fn open_upkeep_findings(&self, workspace_id: &str) -> Result<Vec<UpkeepFinding>> {
        let rows = self.db.read(
            "SELECT id, workspace_id, kind, title, detail, evidence, artifact_id, created_at FROM agent_upkeep_findings WHERE workspace_id = ?1 AND state = 'open' ORDER BY created_at, id",
        )
        .bind(workspace_id)
        .fetch_all()
        .await?;
        Ok(rows.iter().map(finding_from).collect::<Result<_, _>>()?)
    }

    pub async fn resolve_upkeep_finding(&self, workspace_id: &str, finding_id: &str) -> Result<()> {
        let done = self.db.write(
            "UPDATE agent_upkeep_findings SET state = 'resolved' WHERE id = ?1 AND workspace_id = ?2 AND state = 'open'",
        )
        .bind(finding_id)
        .bind(workspace_id)
        .execute()
        .await?;
        if done == 0 {
            repomemo_domain::bail_not_found!("That finding was not found.");
        }
        Ok(())
    }

    /// The questions asked in a workspace's chats since a date and how each was answered, newest first, at most `limit`. Only the
    /// pass reads them, and only to count how many people met the same unanswered question.
    pub async fn asked_questions_since(
        &self,
        workspace_id: &str,
        since: &str,
        limit: i64,
    ) -> Result<Vec<AskedQuestion>> {
        let answer = dialect::json_text(self.db.backend(), "turn.reply_json", "$.reply_markdown");
        let rows = self.db.read(
            format!("SELECT turn.label AS label, COALESCE({answer}, '') AS answer, conversation.user_id AS user_id \
             FROM assistant_turns turn JOIN assistant_conversations conversation ON conversation.id = turn.conversation_id \
             WHERE conversation.workspace_id = ?1 AND turn.created_at >= ?2 ORDER BY turn.created_at DESC, turn.id LIMIT ?3"),
        )
        .bind(workspace_id)
        .bind(since)
        .bind(limit)
        .fetch_all()
        .await?;
        Ok(rows
            .iter()
            .map(|row| {
                Ok(AskedQuestion {
                    label: row.get("label")?,
                    answer: row.get("answer")?,
                    user_id: row.get("user_id")?,
                })
            })
            .collect::<Result<_, sqlx::Error>>()?)
    }

    /// Whether a run in the workspace read the playbook of exactly that name since a date. A step's summary is
    /// `<label>: <name>`; the text search only narrows, and the name after the label must match (V0.11.434), so reading
    /// `deploy-prod` does not count as reading `deploy`.
    pub async fn playbook_read_since(&self, workspace_id: &str, name: &str, since: &str) -> Result<bool> {
        let summaries: Vec<String> = self.db.read(
            "SELECT step.summary FROM agent_steps step JOIN agent_runs run ON run.id = step.run_id \
             WHERE run.workspace_id = ?1 AND step.tool = 'load_playbook' AND run.started_at >= ?3 AND lower(step.summary) LIKE '%' || lower(?2) || '%'",
        )
        .bind(workspace_id)
        .bind(name)
        .bind(since)
        .scalar_all()
        .await?;
        Ok(summaries.iter().any(|summary| reads_playbook(summary, name)))
    }
}

/// Whether a `load_playbook` step's summary (`<label>: <name>`) names exactly that playbook, ignoring case.
fn reads_playbook(summary: &str, name: &str) -> bool {
    summary
        .split_once(": ")
        .is_some_and(|(_, read)| read.trim().eq_ignore_ascii_case(name.trim()))
}

#[cfg(test)]
mod playbook_reads {
    use super::reads_playbook;

    #[test]
    fn reading_a_longer_name_is_not_reading_the_playbook_it_holds() {
        assert!(reads_playbook("Load playbook: deploy", "deploy"));
        assert!(reads_playbook("Load playbook: Deploy", "deploy"));
        assert!(!reads_playbook("Load playbook: deploy-prod", "deploy"));
        assert!(!reads_playbook("Load playbook: predeploy", "deploy"));
        assert!(!reads_playbook("Load playbook", "deploy"));
    }
}
