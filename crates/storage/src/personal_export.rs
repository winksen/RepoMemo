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
        let account = sqlx::query("SELECT id, email, display_name, created_at FROM users WHERE id = ?1")
            .bind(user_id)
            .fetch_optional(self.reader())
            .await?
            .map(|row| {
                json!({ "id": row.get::<String, _>(0), "email": row.get::<String, _>(1), "display_name": row.get::<String, _>(2), "created_at": row.get::<String, _>(3) })
            })
            .ok_or_else(|| repomemo_domain::not_found!("The account was not found."))?;
        let sessions = self
            .list_refresh_sessions(user_id, None)
            .await?
            .into_iter()
            .map(|(_, renewed_at, expires_at, _)| json!({ "renewed_at": renewed_at, "expires_at": expires_at }))
            .collect::<Vec<_>>();
        let tokens = self
            .rows(
                "SELECT name, prefix, CASE WHEN mcp = 1 THEN 'mcp' ELSE scope END, created_at, expires_at, last_used_at, revoked_at FROM personal_access_tokens WHERE user_id = ?1 ORDER BY created_at DESC",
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
                "SELECT id, workspace_id, title, CASE WHEN created_by_user_id = ?1 THEN description END, status, priority, due_at, created_at, \
                 CASE WHEN created_by_user_id = ?1 THEN 'made' ELSE 'held' END FROM workspace_tasks \
                 WHERE (created_by_user_id = ?1 OR assignee_user_id = ?1) AND workspace_id IN (SELECT value FROM json_each(?2)) ORDER BY created_at",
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
                "SELECT id, workspace_id, artifact_id, body, created_at FROM artifact_comments WHERE author_user_id = ?1 AND workspace_id IN (SELECT value FROM json_each(?2)) ORDER BY created_at",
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
                "SELECT id, workspace_id, task_id, body, created_at FROM task_comments WHERE author_user_id = ?1 AND workspace_id IN (SELECT value FROM json_each(?2)) ORDER BY created_at",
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
            "account": account,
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
        let query = sqlx::query(sqlx::AssertSqlSafe(sql.to_owned())).bind(user_id.to_owned());
        let rows = if scoped {
            query.bind(workspace_ids.to_owned())
        } else {
            query
        }
        .fetch_all(self.reader())
        .await?;
        Ok(rows
            .iter()
            .map(|row| {
                (0..row.len())
                    .map(|index| row.get::<Option<String>, _>(index))
                    .collect()
            })
            .collect())
    }
}
