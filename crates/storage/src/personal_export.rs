//! What the server holds about one person, to hand to them (V0.11.463). Their own records only: of a task they merely hold,
//! the title and dates, never the description a colleague wrote; no password, token or session secret.

use serde_json::{json, Value};

use super::*;

type Cells = Vec<Option<String>>;

/// The exchanges with CAIRN one export holds, newest chats first (V0.11.475).
const EXPORT_TURNS: usize = 5_000;

impl StorageEngine {
    /// The account, sessions, tokens, tasks they made or hold, comments, chats and personal memory of `user_id`. What lives in a
    /// workspace is read for `workspace_ids` only (the ones they still belong to).
    pub async fn personal_data(&self, user_id: &str, workspace_ids: &[String]) -> Result<Value> {
        let ids = serde_json::to_string(workspace_ids)?;
        let within = format!(
            "workspace_id IN (SELECT value FROM {})",
            dialect::json_items(self.db.backend(), "?2", "$")
        );
        let (id, email, display_name, created_at) = self
            .db
            .read("SELECT id, email, display_name, created_at FROM users WHERE id = ?1")
            .bind(user_id)
            .fetch_optional_as::<(String, String, String, String)>()
            .await?
            .ok_or_else(|| repomemo_domain::not_found!("The account was not found."))?;
        let sessions = self
            .list_refresh_sessions(user_id, None)
            .await?
            .into_iter()
            .map(|(_, renewed_at, expires_at, _)| json!({ "renewed_at": renewed_at, "expires_at": expires_at }))
            .collect::<Vec<_>>();
        let tokens = self
            .rows(
                "SELECT name, prefix, CASE WHEN mcp = 1 THEN 'mcp' ELSE scope END, created_at, expires_at, last_used_at, revoked_at FROM personal_access_tokens WHERE user_id = ?1 ORDER BY created_at DESC, id",
                user_id,
                &ids,
                false,
            )
            .await?
            .into_iter()
            .map(|r| json!({ "name": r[0], "prefix": r[1], "scope": r[2], "created_at": r[3], "expires_at": r[4], "last_used_at": r[5], "revoked_at": r[6] }))
            .collect::<Vec<_>>();
        let tasks = self
            .rows(
                &format!("SELECT id, workspace_id, title, CASE WHEN created_by_user_id = ?1 THEN description END, status, priority, due_at, created_at, \
                 CASE WHEN created_by_user_id = ?1 THEN 'made' ELSE 'held' END FROM workspace_tasks \
                 WHERE (created_by_user_id = ?1 OR assignee_user_id = ?1) AND {within} ORDER BY created_at, id"),
                user_id,
                &ids,
                true,
            )
            .await?
            .into_iter()
            .map(|r| json!({ "id": r[0], "workspace_id": r[1], "title": r[2], "description": r[3], "status": r[4], "priority": r[5], "due_at": r[6], "created_at": r[7], "role": r[8] }))
            .collect::<Vec<_>>();
        let on_files = self
            .rows(
                &format!("SELECT id, workspace_id, artifact_id, body, created_at FROM artifact_comments WHERE author_user_id = ?1 AND {within} ORDER BY created_at, id"),
                user_id,
                &ids,
                true,
            )
            .await?
            .into_iter()
            .map(|r| json!({ "id": r[0], "workspace_id": r[1], "file_id": r[2], "body": r[3], "created_at": r[4] }))
            .collect::<Vec<_>>();
        let on_tasks = self
            .rows(
                &format!("SELECT id, workspace_id, task_id, body, created_at FROM task_comments WHERE author_user_id = ?1 AND {within} ORDER BY created_at, id"),
                user_id,
                &ids,
                true,
            )
            .await?
            .into_iter()
            .map(|r| json!({ "id": r[0], "workspace_id": r[1], "task_id": r[2], "body": r[3], "created_at": r[4] }))
            .collect::<Vec<_>>();
        let mut chats = Vec::new();
        let (mut room, mut left_out) = (EXPORT_TURNS, false);
        for chat in self
            .list_agent_conversations_across(user_id, workspace_ids, i64::MAX, 0)
            .await?
        {
            // One more than fits tells whether the chat was cut.
            let mut turns = self.latest_agent_turns(&chat.id, room as i64 + 1).await?;
            if turns.len() > room {
                left_out = true;
                turns.drain(..turns.len() - room);
                if turns.is_empty() {
                    break;
                }
            }
            room -= turns.len();
            let turns = turns
                .into_iter()
                .map(|turn| json!({ "asked": turn.request.message, "answered": turn.reply.reply_markdown, "at": turn.created_at }))
                .collect::<Vec<_>>();
            chats.push(json!({ "id": chat.id, "workspace_id": chat.workspace_id, "title": chat.title, "created_at": chat.created_at, "turns": turns }));
        }
        let memory = self.personal_memory(user_id).await?;
        let mut data = json!({
            "exported_at": Utc::now().to_rfc3339(),
            "account": { "id": id, "email": email, "display_name": display_name, "created_at": created_at },
            "sessions": sessions,
            "tokens": tokens,
            "tasks": tasks,
            "comments": { "on_files": on_files, "on_tasks": on_tasks },
            "chats": chats,
            "personal_memory": { "enabled": memory.enabled, "entries": memory.entries },
        });
        if left_out {
            data["chats_note"] = json!(format!(
                "Only your newest {EXPORT_TURNS} exchanges with CAIRN are in this file; older ones stay in RepoMemo."
            ));
        }
        Ok(data)
    }

    /// Rows of text columns for one person; `scoped` also binds the workspaces as `?2`.
    async fn rows(&self, sql: &str, user_id: &str, workspace_ids: &str, scoped: bool) -> Result<Vec<Cells>> {
        let query = self.db.read(sql).bind(user_id);
        let rows = if scoped { query.bind(workspace_ids) } else { query }
            .fetch_all()
            .await?;
        Ok(rows
            .iter()
            .map(|row| (0..row.len()).map(|index| row.get(index)).collect())
            .collect::<Result<_, _>>()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    crate::tests_postgres::on_both! {
        #[ignore = "needs chats and personal memory (V0.12.79)"]
        async fn an_export_holds_the_persons_own_records_of_their_workspaces_only(storage) {
            let me = storage.create_user("me@example.com", "Me", "hash").await.unwrap();
            let other = storage.create_user("other@example.com", "Other", "hash").await.unwrap();
            let mine = storage.create_workspace("Mine").await.unwrap().id;
            let left = storage.create_workspace("Left").await.unwrap().id;
            storage.create_personal_token(&me.id, "script", "read", 30).await.unwrap();
            for (id, workspace, creator, holder) in [
                ("made", &mine, &me.id, &other.id),
                ("held", &mine, &other.id, &me.id),
                ("gone", &left, &me.id, &me.id),
            ] {
                storage
                    .db
                    .write(
                        "INSERT INTO workspace_tasks (id, workspace_id, title, description, status, priority, created_by_user_id, assignee_user_id, created_at, updated_at) \
                         VALUES (?1, ?2, ?1, 'secret', 'open', 'medium', ?3, ?4, ?1, ?1)",
                    )
                    .bind(id)
                    .bind(workspace)
                    .bind(creator)
                    .bind(holder)
                    .execute()
                    .await
                    .unwrap();
            }
            let data = storage.personal_data(&me.id, std::slice::from_ref(&mine)).await.unwrap();
            assert_eq!(data["account"]["email"], "me@example.com");
            assert_eq!(data["tokens"][0]["scope"], "read");
            let tasks = data["tasks"].as_array().unwrap();
            assert_eq!(tasks.iter().map(|task| task["id"].as_str().unwrap()).collect::<Vec<_>>(), ["held", "made"]);
            // A colleague's description is theirs.
            assert_eq!((&tasks[0]["description"], &tasks[1]["description"]), (&Value::Null, &json!("secret")));
            assert!(storage.personal_data("nobody", &[]).await.is_err());
        }
    }
}
