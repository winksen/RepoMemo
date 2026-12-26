//! Search over a person's own CAIRN chats (V0.9.52). Only the caller's conversations are searched, in one workspace, and a chat
//! that was deleted is gone from the results because the search joins back to the turns and the conversation.

use super::*;

/// One earlier exchange that matched.
#[derive(Debug, Clone)]
pub struct ChatHit {
    pub turn_id: String,
    pub conversation_id: String,
    pub conversation_title: String,
    pub workspace_id: String,
    /// What the person asked.
    pub label: String,
    /// The part of CAIRN's reply that matched.
    pub snippet: String,
    pub created_at: String,
}

impl StorageEngine {
    /// The caller's exchanges in one workspace that match an FTS query, best first, and those of chats shared with the workspace
    /// (V0.9.57). Another person's chat that is not shared never matches.
    pub async fn search_agent_chats(
        &self,
        user_id: &str,
        workspace_id: &str,
        fts_query: &str,
        limit: i64,
    ) -> Result<Vec<ChatHit>> {
        // shortcut: PostgreSQL reads the words of every chat the person may see in the workspace; store a `tsvector` with each
        // turn when that is slow.
        let backend = self.db.backend();
        let reply = format!(
            "COALESCE({}, '')",
            dialect::json_text(backend, "turn.reply_json", "$.reply_markdown")
        );
        let (snippet, from, holds, best_first) = match backend {
            dialect::Backend::Sqlite => (
                "snippet(agent_chat_fts, 1, '', '', ' … ', 28)".to_owned(),
                "agent_chat_fts JOIN assistant_turns turn ON turn.rowid = agent_chat_fts.rowid".to_owned(),
                "agent_chat_fts MATCH ?1",
                "agent_chat_fts.rank",
            ),
            dialect::Backend::Postgres => (
                format!(
                    "ts_headline('repomemo', {reply}, to_tsquery('repomemo', ?1), \
                     'StartSel=\"\", StopSel=\"\", MaxWords=28, MinWords=14, MaxFragments=1, ShortWord=0')"
                ),
                format!(
                    "assistant_turns turn CROSS JOIN LATERAL (SELECT to_tsvector('repomemo', \
                     repomemo_spaced(turn.label || ' ' || {reply})) AS words) AS said"
                ),
                "said.words @@ to_tsquery('repomemo', ?1)",
                "ts_rank(said.words, to_tsquery('repomemo', ?1), 1) DESC",
            ),
        };
        let rows = self
            .db
            .read(format!(
                "SELECT turn.id AS turn_id, turn.conversation_id, conversation.title, conversation.workspace_id, turn.label, \
                        {snippet} AS snippet, turn.created_at \
                 FROM {from} \
                 JOIN assistant_conversations conversation ON conversation.id = turn.conversation_id \
                 WHERE {holds} AND conversation.workspace_id = ?3 \
                   AND (conversation.user_id = ?2 OR EXISTS (SELECT 1 FROM agent_conversation_shares share WHERE share.conversation_id = conversation.id)) \
                 ORDER BY {best_first}, turn.created_at DESC, turn.id LIMIT ?4"
            ))
            .bind(self.db.words(fts_query))
            .bind(user_id)
            .bind(workspace_id)
            .bind(limit)
            .fetch_all()
            .await?;
        Ok(rows
            .iter()
            .map(|row| {
                Ok(ChatHit {
                    turn_id: row.get("turn_id")?,
                    conversation_id: row.get("conversation_id")?,
                    conversation_title: row.get("title")?,
                    workspace_id: row.get("workspace_id")?,
                    label: row.get("label")?,
                    snippet: row.get("snippet")?,
                    created_at: row.get("created_at")?,
                })
            })
            .collect::<Result<_, sqlx::Error>>()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    crate::tests_postgres::on_both! {
        async fn a_chat_is_found_by_its_reply_and_only_by_its_owner(storage) {
            let (user, workspace, _) = crate::tests_postgres::person_workspace_file(storage, "guide.md").await;
            let other = storage.create_user("you@example.com", "You", "hash").await.unwrap().id;
            let chat = storage.create_agent_conversation(&workspace, &user, "Retries").await.unwrap().id;
            let reply: AgentReply = serde_json::from_value(serde_json::json!({
                "capability": null, "routing": "unmatched", "subject": "", "reply_markdown": "We retry with backoff.",
                "generated": false, "files": [], "matches": [], "citations": [], "warnings": []
            })).unwrap();
            storage.append_agent_turn(&chat, "What about errors?", &AgentMessage::default(), &reply).await.unwrap();
            for typed in ["\"backoff\"*", "\"errors\"*"] {
                let found = storage.search_agent_chats(&user, &workspace, typed, 5).await.unwrap();
                // PostgreSQL leaves out the full stop at the end.
                assert_eq!(found[0].snippet.trim_end_matches('.'), "We retry with backoff", "{typed}");
                assert!(storage.search_agent_chats(&other, &workspace, typed, 5).await.unwrap().is_empty());
            }
        }
    }
}
