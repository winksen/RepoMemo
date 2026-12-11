//! CAIRN's brief of a workspace (V0.9.153): what CAIRN learned about a workspace before it answers there. A background job writes a
//! draft in sections, an administrator reads, edits and approves it, and only an approved brief opens CAIRN in the workspace and goes into
//! its prompt. A workspace has at most one approved brief and at most one draft being prepared or waiting for review; a refresh is a new
//! draft and the approved brief stays in force until the new one is signed. Nothing here reads a file: the job gives it the text.

use serde::Serialize;

use super::*;

/// The sections of a brief, in order, with their titles. An administrator may edit or remove a section, never add another kind.
pub const BRIEF_SECTIONS: [(&str, &str); 5] = [
    ("purpose", "Purpose"),
    ("structure", "Structure"),
    ("artifacts", "Artifacts"),
    ("recent_work", "Recent work"),
    ("vocabulary", "Vocabulary"),
];
/// The most characters of one section's text.
pub const BRIEF_SECTION_CHARS: usize = 900;
/// The most sources one section names.
pub const BRIEF_SOURCES_MAX: usize = 12;

/// Where a brief is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BriefState {
    /// The job is writing it.
    Preparing,
    /// Written, waiting for an administrator.
    Ready,
    /// The job could not write it.
    Failed,
    /// Signed off: the brief in force.
    Approved,
    /// An administrator refused it.
    Rejected,
    /// Replaced by a newer approved brief.
    Superseded,
}

impl BriefState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Preparing => "preparing",
            Self::Ready => "ready",
            Self::Failed => "failed",
            Self::Approved => "approved",
            Self::Rejected => "rejected",
            Self::Superseded => "superseded",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Some(match value {
            "preparing" => Self::Preparing,
            "ready" => Self::Ready,
            "failed" => Self::Failed,
            "approved" => Self::Approved,
            "rejected" => Self::Rejected,
            "superseded" => Self::Superseded,
            _ => return None,
        })
    }
}

/// One section as the job writes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewBriefSection {
    pub key: String,
    pub body: String,
    /// Handles or paths the section rests on; never passage text.
    pub sources: Vec<String>,
}

/// One section of a stored brief.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BriefSection {
    pub key: String,
    pub title: String,
    pub body: String,
    pub sources: Vec<String>,
    /// An administrator changed what the job wrote.
    pub edited: bool,
}

/// A brief with its sections.
#[derive(Debug, Clone, Serialize)]
pub struct CairnBrief {
    pub id: String,
    pub workspace_id: String,
    pub version: i64,
    pub state: BriefState,
    pub model: Option<String>,
    pub error: Option<String>,
    pub job_id: Option<String>,
    pub created_at: String,
    pub finished_at: Option<String>,
    pub approved_by_name: Option<String>,
    pub approved_at: Option<String>,
    pub sections: Vec<BriefSection>,
}

fn title_of(key: &str) -> Option<&'static str> {
    BRIEF_SECTIONS
        .iter()
        .find(|(known, _)| *known == key)
        .map(|(_, title)| *title)
}

impl StorageEngine {
    /// Starts a draft for a workspace, or returns none when one is already being prepared or waits for review (the guard that keeps two
    /// people opening CAIRN together from starting two jobs).
    pub async fn begin_cairn_brief(&self, workspace_id: &str, job_id: Option<&str>) -> Result<Option<CairnBrief>> {
        let id = Uuid::new_v4().to_string();
        let started = sqlx::query(
            "INSERT OR IGNORE INTO cairn_briefs (id, workspace_id, version, state, job_id, created_at)
             VALUES (?1, ?2, (SELECT COALESCE(MAX(version), 0) + 1 FROM cairn_briefs WHERE workspace_id = ?2), 'preparing', ?3, ?4)",
        )
        .bind(&id)
        .bind(workspace_id)
        .bind(job_id)
        .bind(Utc::now().to_rfc3339())
        .execute(self.db.writer())
        .await?;
        if started.rows_affected() == 0 {
            return Ok(None);
        }
        self.get_cairn_brief(&id).await
    }

    /// Names the job that writes a draft, once the job exists.
    pub async fn set_cairn_brief_job(&self, brief_id: &str, job_id: &str) -> Result<()> {
        sqlx::query("UPDATE cairn_briefs SET job_id = ?2 WHERE id = ?1")
            .bind(brief_id)
            .bind(job_id)
            .execute(self.db.writer())
            .await?;
        Ok(())
    }

    /// Stores what the job wrote and makes the draft ready for review. Sections with an unknown key, or too long, are refused.
    pub async fn finish_cairn_brief(&self, brief_id: &str, model: &str, sections: &[NewBriefSection]) -> Result<()> {
        for section in sections {
            if title_of(&section.key).is_none() {
                bail!("A brief has no section named {}.", section.key);
            }
            if section.body.chars().count() > BRIEF_SECTION_CHARS {
                bail!(
                    "The {} section is longer than {BRIEF_SECTION_CHARS} characters.",
                    section.key
                );
            }
        }
        let mut tx = self.db.writer().begin().await?;
        let moved = sqlx::query(
            "UPDATE cairn_briefs SET state = 'ready', model = ?2, finished_at = ?3, error = NULL WHERE id = ?1 AND state = 'preparing'",
        )
        .bind(brief_id)
        .bind(model)
        .bind(Utc::now().to_rfc3339())
        .execute(&mut *tx)
        .await?;
        if moved.rows_affected() == 0 {
            bail!("The brief is not being prepared.");
        }
        for (position, section) in sections.iter().enumerate() {
            let sources: Vec<&String> = section.sources.iter().take(BRIEF_SOURCES_MAX).collect();
            sqlx::query(
                "INSERT INTO cairn_brief_sections (brief_id, key, position, title, body, sources_json, edited)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0)",
            )
            .bind(brief_id)
            .bind(&section.key)
            .bind(position as i64)
            .bind(title_of(&section.key).unwrap_or_default())
            .bind(section.body.trim())
            .bind(serde_json::to_string(&sources)?)
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await?;
        Ok(())
    }

    /// Records that the job could not write a draft. It never opens CAIRN, and a new draft may be started.
    pub async fn fail_cairn_brief(&self, brief_id: &str, error: &str) -> Result<()> {
        sqlx::query(
            "UPDATE cairn_briefs SET state = 'failed', error = ?2, finished_at = ?3 WHERE id = ?1 AND state = 'preparing'",
        )
        .bind(brief_id)
        .bind(error)
        .bind(Utc::now().to_rfc3339())
        .execute(self.db.writer())
        .await?;
        Ok(())
    }

    /// Marks every draft a restart interrupted as failed, so it does not stay "preparing" for good.
    pub async fn fail_interrupted_cairn_briefs(&self, message: &str) -> Result<u64> {
        Ok(sqlx::query(
            "UPDATE cairn_briefs SET state = 'failed', error = ?1, finished_at = ?2 WHERE state = 'preparing'",
        )
        .bind(message)
        .bind(Utc::now().to_rfc3339())
        .execute(self.db.writer())
        .await?
        .rows_affected())
    }

    /// One brief by id.
    pub async fn get_cairn_brief(&self, brief_id: &str) -> Result<Option<CairnBrief>> {
        let row = sqlx::query(sqlx::AssertSqlSafe(brief_select("WHERE b.id = ?1")))
            .bind(brief_id)
            .fetch_optional(self.reader())
            .await?;
        match row {
            Some(row) => Ok(Some(self.brief_from(row).await?)),
            None => Ok(None),
        }
    }

    /// The brief in force in a workspace: the approved one.
    pub async fn current_cairn_brief(&self, workspace_id: &str) -> Result<Option<CairnBrief>> {
        let row = sqlx::query(sqlx::AssertSqlSafe(brief_select(
            "WHERE b.workspace_id = ?1 AND b.state = 'approved'",
        )))
        .bind(workspace_id)
        .fetch_optional(self.reader())
        .await?;
        match row {
            Some(row) => Ok(Some(self.brief_from(row).await?)),
            None => Ok(None),
        }
    }

    /// The newest draft that came after the brief in force: being prepared, waiting for review, failed or rejected.
    pub async fn draft_cairn_brief(&self, workspace_id: &str) -> Result<Option<CairnBrief>> {
        let row = sqlx::query(sqlx::AssertSqlSafe(brief_select(
            "WHERE b.workspace_id = ?1 AND b.state IN ('preparing', 'ready', 'failed', 'rejected')
               AND b.version > COALESCE((SELECT MAX(version) FROM cairn_briefs
                                         WHERE workspace_id = ?1 AND state IN ('approved', 'superseded')), 0)
             ORDER BY b.version DESC LIMIT 1",
        )))
        .bind(workspace_id)
        .fetch_optional(self.reader())
        .await?;
        match row {
            Some(row) => Ok(Some(self.brief_from(row).await?)),
            None => Ok(None),
        }
    }

    /// How much of the workspace changed since a time, as the administrator sees it when deciding to refresh a brief: the files added or
    /// changed, plus the work events on tasks, projects, memory cards, folders and repositories. Figures only; a file's own events are not
    /// counted twice.
    pub async fn brief_changes_since(&self, workspace_id: &str, since: &str) -> Result<i64> {
        Ok(sqlx::query_scalar::<_, i64>(
            "SELECT (SELECT COUNT(*) FROM artifacts WHERE workspace_id = ?1 AND updated_at > ?2)
                  + (SELECT COUNT(*) FROM workspace_activity WHERE workspace_id = ?1 AND created_at > ?2
                       AND subject_type IN ('task', 'project', 'memory_card', 'folder', 'repository'))",
        )
        .bind(workspace_id)
        .bind(since)
        .fetch_one(self.reader())
        .await?)
    }

    /// The files added and the files retired (marked outdated or superseded) since a time, and how many files the workspace has
    /// now (V0.11.295).
    pub async fn brief_drift_counts(&self, workspace_id: &str, since: &str) -> Result<(i64, i64, i64)> {
        Ok(sqlx::query_as::<_, (i64, i64, i64)>(
            "SELECT (SELECT COUNT(*) FROM artifacts WHERE workspace_id = ?1 AND created_at > ?2),
                    (SELECT COUNT(*) FROM artifact_lifecycle WHERE workspace_id = ?1 AND updated_at > ?2
                       AND status IN ('outdated', 'superseded')),
                    (SELECT COUNT(*) FROM artifacts WHERE workspace_id = ?1)",
        )
        .bind(workspace_id)
        .bind(since)
        .fetch_one(self.reader())
        .await?)
    }

    /// Whether a workspace has an approved brief, which is what opens CAIRN there.
    pub async fn cairn_ready(&self, workspace_id: &str) -> Result<bool> {
        Ok(sqlx::query_scalar::<_, i64>(
            "SELECT EXISTS (SELECT 1 FROM cairn_briefs WHERE workspace_id = ?1 AND state = 'approved')",
        )
        .bind(workspace_id)
        .fetch_one(self.reader())
        .await?
            != 0)
    }

    /// Changes the text of a section of a draft that waits for review, or removes it with `None`. Returns whether the section was there.
    pub async fn edit_brief_section(&self, brief_id: &str, key: &str, body: Option<&str>) -> Result<bool> {
        if let Some(body) = body {
            if body.chars().count() > BRIEF_SECTION_CHARS {
                bail!("A section is at most {BRIEF_SECTION_CHARS} characters.");
            }
        }
        let waiting: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM cairn_briefs WHERE id = ?1 AND state = 'ready'")
            .bind(brief_id)
            .fetch_one(self.reader())
            .await?;
        if waiting == 0 {
            bail!("Only a brief that waits for review can be edited.");
        }
        let changed = match body {
            Some(body) => {
                sqlx::query("UPDATE cairn_brief_sections SET body = ?3, edited = 1 WHERE brief_id = ?1 AND key = ?2")
                    .bind(brief_id)
                    .bind(key)
                    .bind(body.trim())
                    .execute(self.db.writer())
                    .await?
            }
            None => {
                sqlx::query("DELETE FROM cairn_brief_sections WHERE brief_id = ?1 AND key = ?2")
                    .bind(brief_id)
                    .bind(key)
                    .execute(self.db.writer())
                    .await?
            }
        };
        Ok(changed.rows_affected() > 0)
    }

    /// Signs off a draft that waits for review: it becomes the brief in force and the one it replaces is kept as superseded. Returns none
    /// when the draft is not waiting for review.
    pub async fn approve_cairn_brief(&self, brief_id: &str, actor: &str) -> Result<Option<CairnBrief>> {
        let mut tx = self.db.writer().begin().await?;
        let workspace_id: Option<String> =
            sqlx::query_scalar("SELECT workspace_id FROM cairn_briefs WHERE id = ?1 AND state = 'ready'")
                .bind(brief_id)
                .fetch_optional(&mut *tx)
                .await?;
        let Some(workspace_id) = workspace_id else {
            return Ok(None);
        };
        sqlx::query("UPDATE cairn_briefs SET state = 'superseded' WHERE workspace_id = ?1 AND state = 'approved'")
            .bind(&workspace_id)
            .execute(&mut *tx)
            .await?;
        sqlx::query("UPDATE cairn_briefs SET state = 'approved', approved_by = ?2, approved_at = ?3 WHERE id = ?1")
            .bind(brief_id)
            .bind(actor)
            .bind(Utc::now().to_rfc3339())
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        self.get_cairn_brief(brief_id).await
    }

    /// Refuses a draft that waits for review. The brief in force, if any, stays. Returns whether it was waiting.
    pub async fn reject_cairn_brief(&self, brief_id: &str) -> Result<bool> {
        Ok(sqlx::query(
            "UPDATE cairn_briefs SET state = 'rejected', finished_at = ?2 WHERE id = ?1 AND state = 'ready'",
        )
        .bind(brief_id)
        .bind(Utc::now().to_rfc3339())
        .execute(self.db.writer())
        .await?
        .rows_affected()
            > 0)
    }

    async fn brief_from(&self, row: SqliteRow) -> Result<CairnBrief> {
        let id: String = row.get("id");
        let sections = sqlx::query(
            "SELECT key, title, body, sources_json, edited FROM cairn_brief_sections WHERE brief_id = ?1 ORDER BY position",
        )
        .bind(&id)
        .fetch_all(self.reader())
        .await?
        .into_iter()
        .map(|section| BriefSection {
            key: section.get("key"),
            title: section.get("title"),
            body: section.get("body"),
            sources: serde_json::from_str(&section.get::<String, _>("sources_json")).unwrap_or_default(),
            edited: section.get::<i64, _>("edited") != 0,
        })
        .collect();
        Ok(CairnBrief {
            workspace_id: row.get("workspace_id"),
            version: row.get("version"),
            state: BriefState::parse(&row.get::<String, _>("state")).unwrap_or(BriefState::Failed),
            model: row.get("model"),
            error: row.get("error"),
            job_id: row.get("job_id"),
            created_at: row.get("created_at"),
            finished_at: row.get("finished_at"),
            approved_by_name: row.get("approved_by_name"),
            approved_at: row.get("approved_at"),
            sections,
            id,
        })
    }
}

fn brief_select(tail: &str) -> String {
    format!(
        "SELECT b.id, b.workspace_id, b.version, b.state, b.model, b.error, b.job_id, b.created_at, b.finished_at, b.approved_at,
                u.display_name AS approved_by_name
         FROM cairn_briefs b LEFT JOIN users u ON u.id = b.approved_by {tail}"
    )
}

#[cfg(test)]
mod tests {
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;
    use crate::StorageConfig;

    async fn storage_with_workspace() -> (StorageEngine, String, String) {
        let data_dir = std::env::temp_dir().join(format!(
            "repomemo-brief-test-{}",
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
        ));
        let storage = StorageEngine::open(StorageConfig::new(data_dir)).await.unwrap();
        let workspace = storage.create_workspace("Brief test").await.unwrap();
        let user = storage.create_user("admin@example.com", "Admin", "hash").await.unwrap();
        (storage, workspace.id, user.id)
    }

    fn sections() -> Vec<NewBriefSection> {
        BRIEF_SECTIONS
            .iter()
            .map(|(key, _)| NewBriefSection {
                key: (*key).to_owned(),
                body: format!("About {key}."),
                sources: vec!["README.md".to_owned()],
            })
            .collect()
    }

    #[tokio::test]
    async fn second_begin_returns_none_while_a_draft_exists() {
        let (storage, workspace, _) = storage_with_workspace().await;
        let first = storage.begin_cairn_brief(&workspace, None).await.unwrap();
        assert!(first.is_some());
        assert!(storage.begin_cairn_brief(&workspace, None).await.unwrap().is_none());
        let first = first.unwrap();
        storage
            .finish_cairn_brief(&first.id, "model", &sections())
            .await
            .unwrap();
        // A draft waiting for review still blocks another.
        assert!(storage.begin_cairn_brief(&workspace, None).await.unwrap().is_none());
        // A rejected one does not.
        assert!(storage.reject_cairn_brief(&first.id).await.unwrap());
        assert!(storage.begin_cairn_brief(&workspace, None).await.unwrap().is_some());
    }

    #[tokio::test]
    async fn approve_supersedes_the_old_brief_and_keeps_one_current() {
        let (storage, workspace, user) = storage_with_workspace().await;
        assert!(!storage.cairn_ready(&workspace).await.unwrap());
        let one = storage.begin_cairn_brief(&workspace, None).await.unwrap().unwrap();
        storage.finish_cairn_brief(&one.id, "model", &sections()).await.unwrap();
        let approved = storage.approve_cairn_brief(&one.id, &user).await.unwrap().unwrap();
        assert_eq!(approved.state, BriefState::Approved);
        assert_eq!(approved.approved_by_name.as_deref(), Some("Admin"));
        assert!(storage.cairn_ready(&workspace).await.unwrap());

        let two = storage.begin_cairn_brief(&workspace, None).await.unwrap().unwrap();
        assert_eq!(two.version, 2);
        // While the refresh is prepared, the first stays in force.
        assert!(storage.cairn_ready(&workspace).await.unwrap());
        storage.finish_cairn_brief(&two.id, "model", &sections()).await.unwrap();
        storage.approve_cairn_brief(&two.id, &user).await.unwrap().unwrap();
        let current = storage.current_cairn_brief(&workspace).await.unwrap().unwrap();
        assert_eq!(current.id, two.id);
        assert_eq!(
            storage.get_cairn_brief(&one.id).await.unwrap().unwrap().state,
            BriefState::Superseded
        );
        assert!(storage.draft_cairn_brief(&workspace).await.unwrap().is_none());
    }

    #[tokio::test]
    async fn a_brief_that_is_not_ready_cannot_be_approved() {
        let (storage, workspace, user) = storage_with_workspace().await;
        let draft = storage.begin_cairn_brief(&workspace, None).await.unwrap().unwrap();
        assert!(storage.approve_cairn_brief(&draft.id, &user).await.unwrap().is_none());
        assert!(!storage.cairn_ready(&workspace).await.unwrap());
    }

    #[tokio::test]
    async fn changes_since_counts_work_events_after_the_time_and_not_a_files_own_events() {
        let (storage, workspace, _) = storage_with_workspace().await;
        storage
            .record_workspace_activity(&workspace, None, "task_created", "task", None, "Created task A")
            .await
            .unwrap();
        storage
            .record_workspace_activity(
                &workspace,
                None,
                "memory_card_created",
                "memory_card",
                None,
                "Saved a card",
            )
            .await
            .unwrap();
        storage
            .record_workspace_activity(&workspace, None, "artifact_updated", "artifact", None, "Edited a file")
            .await
            .unwrap();
        storage
            .record_workspace_activity(&workspace, None, "member_added", "user", None, "Someone joined")
            .await
            .unwrap();
        assert_eq!(
            storage
                .brief_changes_since(&workspace, "2000-01-01T00:00:00Z")
                .await
                .unwrap(),
            2
        );
        assert_eq!(
            storage
                .brief_changes_since(&workspace, "2999-01-01T00:00:00Z")
                .await
                .unwrap(),
            0
        );
    }

    #[tokio::test]
    async fn restart_marks_preparing_failed() {
        let (storage, workspace, _) = storage_with_workspace().await;
        let draft = storage.begin_cairn_brief(&workspace, None).await.unwrap().unwrap();
        assert_eq!(
            storage
                .fail_interrupted_cairn_briefs("Interrupted by a server restart.")
                .await
                .unwrap(),
            1
        );
        let after = storage.get_cairn_brief(&draft.id).await.unwrap().unwrap();
        assert_eq!(after.state, BriefState::Failed);
        assert_eq!(after.error.as_deref(), Some("Interrupted by a server restart."));
        assert!(!storage.cairn_ready(&workspace).await.unwrap());
    }

    #[tokio::test]
    async fn edit_marks_section_edited_and_removal_drops_it() {
        let (storage, workspace, _) = storage_with_workspace().await;
        let draft = storage.begin_cairn_brief(&workspace, None).await.unwrap().unwrap();
        // Not editable before it is written.
        assert!(storage
            .edit_brief_section(&draft.id, "purpose", Some("x"))
            .await
            .is_err());
        storage
            .finish_cairn_brief(&draft.id, "model", &sections())
            .await
            .unwrap();
        assert!(storage
            .edit_brief_section(&draft.id, "purpose", Some("  A wiki for support.  "))
            .await
            .unwrap());
        assert!(storage.edit_brief_section(&draft.id, "vocabulary", None).await.unwrap());
        let long = "x".repeat(BRIEF_SECTION_CHARS + 1);
        assert!(storage
            .edit_brief_section(&draft.id, "purpose", Some(&long))
            .await
            .is_err());
        let brief = storage.get_cairn_brief(&draft.id).await.unwrap().unwrap();
        let purpose = brief.sections.iter().find(|s| s.key == "purpose").unwrap();
        assert_eq!(purpose.body, "A wiki for support.");
        assert!(purpose.edited);
        assert!(brief.sections.iter().all(|s| s.key != "vocabulary"));
        assert_eq!(brief.sections.len(), 4);
    }

    #[tokio::test]
    async fn the_writer_cannot_store_an_unknown_or_overlong_section() {
        let (storage, workspace, _) = storage_with_workspace().await;
        let draft = storage.begin_cairn_brief(&workspace, None).await.unwrap().unwrap();
        let unknown = vec![NewBriefSection {
            key: "secrets".to_owned(),
            body: "x".to_owned(),
            sources: vec![],
        }];
        assert!(storage.finish_cairn_brief(&draft.id, "model", &unknown).await.is_err());
        let long = vec![NewBriefSection {
            key: "purpose".to_owned(),
            body: "x".repeat(BRIEF_SECTION_CHARS + 1),
            sources: vec![],
        }];
        assert!(storage.finish_cairn_brief(&draft.id, "model", &long).await.is_err());
        assert_eq!(
            storage.get_cairn_brief(&draft.id).await.unwrap().unwrap().state,
            BriefState::Preparing
        );
    }
}
