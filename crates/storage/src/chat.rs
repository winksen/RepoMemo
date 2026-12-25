//! Chat destinations and their digest ledger (V0.8.9).

use super::*;
use repomemo_domain::ChatDestination;

/// The digests a destination may ask for.
pub const CHAT_DIGESTS: [&str; 2] = ["review", "projects"];
const MAX_DESTINATIONS_PER_WORKSPACE: i64 = 10;

fn url_context(id: &str) -> String {
    format!("chat_destinations:{id}:url")
}

type Row = (
    String,
    String,
    String,
    String,
    String,
    String,
    i64,
    String,
    String,
    Option<String>,
    Option<String>,
);

const COLUMNS: &str =
    "id, workspace_id, provider, name, host, digests_json, enabled, created_at, updated_at, last_sent_at, last_error";

fn destination_of(row: Row) -> ChatDestination {
    ChatDestination {
        id: row.0,
        workspace_id: row.1,
        provider: row.2,
        name: row.3,
        host: row.4,
        digests: serde_json::from_str(&row.5).unwrap_or_default(),
        enabled: row.6 != 0,
        created_at: row.7,
        last_sent_at: row.9,
        last_error: row.10,
    }
}

/// What a destination is made from.
pub struct NewChatDestination<'a> {
    pub provider: &'a str,
    pub name: &'a str,
    /// The address to post to: a secret.
    pub url: &'a str,
    /// Where it is, without the secret path.
    pub host: &'a str,
    pub digests: &'a [String],
}

impl StorageEngine {
    pub async fn create_chat_destination(
        &self,
        workspace_id: &str,
        new: NewChatDestination<'_>,
        actor_user_id: &str,
    ) -> Result<ChatDestination> {
        let held: i64 = self
            .db
            .read("SELECT COUNT(*) FROM chat_destinations WHERE workspace_id = ?1")
            .bind(workspace_id)
            .scalar()
            .await?;
        if held >= MAX_DESTINATIONS_PER_WORKSPACE {
            repomemo_domain::bail_conflict!(
                "A workspace can have {MAX_DESTINATIONS_PER_WORKSPACE} chat destinations. Remove one first."
            );
        }
        let id = Uuid::new_v4().to_string();
        let sealed = self.secrets.seal(new.url, &url_context(&id))?;
        let now = Utc::now().to_rfc3339();
        self.db.write(
            r#"INSERT INTO chat_destinations
               (id, workspace_id, provider, name, host, sealed_url, digests_json, enabled, created_by_user_id, created_at, updated_at)
               VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 1, ?8, ?9, ?9)"#,
        )
        .bind(&id)
        .bind(workspace_id)
        .bind(new.provider)
        .bind(new.name)
        .bind(new.host)
        .bind(sealed)
        .bind(serde_json::to_string(new.digests)?)
        .bind(actor_user_id)
        .bind(now)
        .execute()
        .await?;
        self.chat_destination(&id).await
    }

    pub async fn chat_destination(&self, id: &str) -> Result<ChatDestination> {
        let row = self
            .db
            .read(format!("SELECT {COLUMNS} FROM chat_destinations WHERE id = ?1"))
            .bind(id)
            .fetch_optional_as::<Row>()
            .await?;
        match row {
            Some(row) => Ok(destination_of(row)),
            None => repomemo_domain::bail_not_found!("Destination was not found."),
        }
    }

    pub async fn list_chat_destinations(&self, workspace_id: &str) -> Result<Vec<ChatDestination>> {
        Ok(self
            .db
            .read(format!(
                "SELECT {COLUMNS} FROM chat_destinations WHERE workspace_id = ?1 ORDER BY created_at ASC, id"
            ))
            .bind(workspace_id)
            .fetch_all_as::<Row>()
            .await?
            .into_iter()
            .map(destination_of)
            .collect())
    }

    /// Every destination that is on, for the digest pass.
    pub async fn list_enabled_chat_destinations(&self) -> Result<Vec<ChatDestination>> {
        let archived = dialect::json_text(self.db.backend(), "settings_json", "$.archived_at");
        Ok(self.db.read(format!(
            "SELECT {COLUMNS} FROM chat_destinations WHERE enabled = 1 AND workspace_id NOT IN (SELECT id FROM workspaces WHERE {archived} IS NOT NULL) ORDER BY created_at ASC, id"
        ))
        .fetch_all_as::<Row>()
        .await?
        .into_iter()
        .map(destination_of)
        .collect())
    }

    pub async fn update_chat_destination(
        &self,
        id: &str,
        name: Option<&str>,
        digests: Option<&[String]>,
        enabled: Option<bool>,
    ) -> Result<ChatDestination> {
        let current = self.chat_destination(id).await?;
        self.db.write(
            "UPDATE chat_destinations SET name = ?2, digests_json = ?3, enabled = ?4, updated_at = ?5 WHERE id = ?1",
        )
        .bind(id)
        .bind(name.unwrap_or(&current.name))
        .bind(serde_json::to_string(digests.unwrap_or(&current.digests))?)
        .bind(i64::from(enabled.unwrap_or(current.enabled)))
        .bind(Utc::now().to_rfc3339())
        .execute()
        .await?;
        self.chat_destination(id).await
    }

    pub async fn delete_chat_destination(&self, id: &str) -> Result<()> {
        self.chat_destination(id).await?;
        self.db
            .write("DELETE FROM chat_destinations WHERE id = ?1")
            .bind(id)
            .execute()
            .await?;
        Ok(())
    }

    /// The address to post to, for the sender and nothing else.
    pub async fn open_chat_url(&self, id: &str) -> Result<Option<String>> {
        let sealed = self
            .db
            .read("SELECT sealed_url FROM chat_destinations WHERE id = ?1")
            .bind(id)
            .scalar_optional::<String>()
            .await?;
        Ok(sealed.and_then(|sealed| self.secrets.open(&sealed, &url_context(id)).ok()))
    }

    /// Takes the right to send one digest of a kind in a window. `false` when it was already taken, so it is not sent twice.
    pub async fn claim_chat_digest(&self, id: &str, kind: &str, window: &str) -> Result<bool> {
        let done = self.db.write(
            "INSERT INTO chat_digest_log (destination_id, digest_kind, window_key, claimed_at) VALUES (?1, ?2, ?3, ?4) ON CONFLICT DO NOTHING",
        )
        .bind(id)
        .bind(kind)
        .bind(window)
        .bind(Utc::now().to_rfc3339())
        .execute()
        .await?;
        Ok(done == 1)
    }

    /// Gives the right back after a failed send, so the next pass tries again.
    pub async fn release_chat_digest(&self, id: &str, kind: &str, window: &str) -> Result<()> {
        self.db
            .write("DELETE FROM chat_digest_log WHERE destination_id = ?1 AND digest_kind = ?2 AND window_key = ?3")
            .bind(id)
            .bind(kind)
            .bind(window)
            .execute()
            .await?;
        Ok(())
    }

    pub async fn record_chat_result(&self, id: &str, error: Option<&str>) -> Result<()> {
        self.db.write(
            "UPDATE chat_destinations SET last_error = ?2, last_sent_at = CASE WHEN CAST(?2 AS TEXT) IS NULL THEN ?3 ELSE last_sent_at END WHERE id = ?1",
        )
        .bind(id)
        .bind(error.map(|text| text.chars().take(300).collect::<String>()))
        .bind(Utc::now().to_rfc3339())
        .execute()
        .await?;
        Ok(())
    }

    /// Items past their review date in a workspace.
    pub async fn count_due_reviews(&self, workspace_id: &str) -> Result<i64> {
        Ok(self.db.read(
            "SELECT COUNT(*) FROM review_assignments WHERE workspace_id = ?1 AND next_review_at IS NOT NULL AND next_review_at <= ?2",
        )
        .bind(workspace_id)
        .bind(Utc::now().to_rfc3339())
        .scalar()
        .await?)
    }

    /// Tasks that are not done and past their due date in a workspace.
    pub async fn count_overdue_tasks(&self, workspace_id: &str) -> Result<i64> {
        Ok(self
            .db
            .read(format!(
                "SELECT COUNT(*) FROM workspace_tasks WHERE workspace_id = ?1 AND status != 'done' AND {}",
                crate::task_query::overdue_sql("due_at", Utc::now())
            ))
            .bind(workspace_id)
            .scalar()
            .await?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    crate::tests_postgres::on_both! {
        async fn cairn_works_from_its_catalog_to_its_figures(storage) {
            let (user, workspace, file) = crate::tests_postgres::person_workspace_file(storage, "guide.md").await;
            let connection = storage
                .create_cairn_connection(
                    crate::NewCairnConnection {
                        key_workspace: None,
                        kind: "ollama".into(), name: "Here".into(), base_url: "http://127.0.0.1:11434".into(),
                        api_key: Some("secret".into()), locality: "local".into(), enabled: true,
                    },
                    &user,
                )
                .await
                .unwrap();
            assert_eq!(storage.cairn_connection_key(&connection.id).await.unwrap().as_deref(), Some("secret"));
            assert_eq!(storage.list_cairn_models(None).await.unwrap().len(), 0);
            assert_eq!(storage.workspaces_using_cairn_model("none").await.unwrap(), 0);
            assert!(storage.closed_artifact_ids(&workspace).await.unwrap().is_empty());

            // A run is held while it waits, stored with its steps and counted once.
            let held = storage.reserve_agent_run(&user, &workspace, 50).await.unwrap().unwrap();
            assert!(storage.reserve_agent_run(&user, &workspace, 50).await.unwrap().is_none());
            assert!(storage.release_agent_run(&held).await.unwrap());
            let inbox = storage.inbox_conversation(&workspace, &user).await.unwrap();
            assert_eq!(storage.inbox_conversation(&workspace, &user).await.unwrap().id, inbox.id);
            assert_eq!(storage.pending_inbox_proposals(&user).await.unwrap(), 0);
            assert!(storage.pending_inbox_by_chat(&user).await.unwrap().is_empty());
            let chat = storage.create_agent_conversation(&workspace, &user, "Plans").await.unwrap();
            let now = Utc::now();
            let run = crate::NewAgentRun {
                turn_id: None, conversation_id: chat.id.clone(), user_id: user.clone(), workspace_id: workspace.clone(),
                origin: "chat".into(), provider_id: None, model: Some("m".into()), tool_mode: None, state: "partial".into(),
                input_tokens: 30, output_tokens: 12, cost_micros: Some(250), started_at: now.to_rfc3339(),
                ended_at: Some((now + chrono::Duration::seconds(2)).to_rfc3339()), steps: Vec::new(),
            };
            storage.record_agent_run(run).await.unwrap();
            assert_eq!(storage.chat_tokens_used(&chat.id).await.unwrap(), 42);
            let usage = &storage.cairn_usage(1, None).await.unwrap()[0];
            assert_eq!((usage.runs, usage.tokens, usage.failures), (1, 42, 1));
            assert!((usage.average_seconds - 2.0).abs() < 0.01);
            storage.share_agent_conversation(&chat.id, &user).await.unwrap();
            assert_eq!(storage.list_shared_agent_conversations(&workspace).await.unwrap()[0].title, "Plans");

            // A brief is written, approved and then the workspace is ready.
            let brief = storage.begin_cairn_brief(&workspace, None).await.unwrap().unwrap();
            let section = crate::cairn_brief::NewBriefSection {
                key: crate::cairn_brief::BRIEF_SECTIONS[0].0.into(), body: "What it is.".into(), sources: vec![file],
            };
            storage.finish_cairn_brief(&brief.id, "m", &[section]).await.unwrap();
            assert!(!storage.cairn_ready(&workspace).await.unwrap());
            assert_eq!(storage.approve_cairn_brief(&brief.id, &user).await.unwrap().unwrap().sections.len(), 1);
            assert!(storage.cairn_ready(&workspace).await.unwrap());

            assert!(storage.spend_ai_calls(&workspace, "vision", 2, 3).await.unwrap().allowed);
            assert!(!storage.spend_ai_calls(&workspace, "vision", 2, 3).await.unwrap().allowed);
            storage.record_ai_tokens(&workspace, "vision", 9).await.unwrap();
            assert_eq!(storage.background_ai_usage(1, None).await.unwrap()[0].tokens, 9);

            storage.set_upkeep_enabled(&workspace, true).await.unwrap();
            assert_eq!(storage.workspaces_due_for_upkeep("2026-12-01").await.unwrap(), std::slice::from_ref(&workspace));
            assert!(storage.asked_questions_since(&workspace, "2026-12-01", 5).await.unwrap().is_empty());
            assert!(storage.due_agent_routines(Utc::now()).await.unwrap().is_empty());
            assert_eq!(storage.routine_event_files(&workspace, "files_indexed", None, "2000").await.unwrap().1, 0);
            storage.add_agent_correction(&workspace, &user, Some(&chat.id), None, "No, it is blue.").await.unwrap();
            assert_eq!(storage.open_agent_corrections(&workspace, &user, 5).await.unwrap().len(), 1);

            let new = NewChatDestination { provider: "slack", name: "Team", url: "https://hooks.example.com/x", host: "hooks.example.com", digests: &[] };
            let team = storage.create_chat_destination(&workspace, new, &user).await.unwrap();
            assert_eq!(storage.list_enabled_chat_destinations().await.unwrap().len(), 1);
            assert!(storage.claim_chat_digest(&team.id, "tasks", "w1").await.unwrap());
            assert!(!storage.claim_chat_digest(&team.id, "tasks", "w1").await.unwrap());
            storage.record_chat_result(&team.id, Some("refused")).await.unwrap();
            assert_eq!(storage.chat_destination(&team.id).await.unwrap().last_error.as_deref(), Some("refused"));
        }
    }
}
