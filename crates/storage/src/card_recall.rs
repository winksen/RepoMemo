//! Finding the memory cards for a question (V0.11.291): by their words, and by meaning where the workspace has an
//! embedding provider.

use super::*;

impl StorageEngine {
    /// The ids of the cards that hold any of the words, the best match first. A word in the title counts most.
    pub async fn memory_card_ids_by_words(
        &self,
        workspace_id: &str,
        words: &[String],
        limit: i64,
    ) -> Result<Vec<String>> {
        let query = words
            .iter()
            .flat_map(|word| word.split(|character: char| !character.is_alphanumeric()))
            .filter(|word| !word.is_empty())
            .map(|word| format!("\"{word}\"*"))
            .collect::<Vec<_>>()
            .join(" OR ");
        if query.is_empty() {
            return Ok(Vec::new());
        }
        Ok(sqlx::query_scalar::<_, String>(
            "SELECT card_id FROM memory_cards_fts WHERE memory_cards_fts MATCH ?2 AND workspace_id = ?1 \
             ORDER BY bm25(memory_cards_fts, 4.0, 1.0, 1.0) LIMIT ?3",
        )
        .bind(workspace_id)
        .bind(query)
        .bind(limit)
        .fetch_all(self.reader())
        .await?)
    }

    /// The cards with no vector from `model`, or changed since they got one: the id, when it last changed and the text
    /// to embed.
    pub async fn memory_cards_missing_embeddings(
        &self,
        workspace_id: &str,
        model: &str,
        limit: i64,
    ) -> Result<Vec<(String, String, String)>> {
        Ok(sqlx::query_as::<_, (String, String, String)>(
            "SELECT memory_cards.id, memory_cards.updated_at, \
                    memory_cards.title || char(10) || char(10) || memory_cards.body_markdown \
             FROM memory_cards \
             LEFT JOIN memory_card_embeddings AS stored ON stored.card_id = memory_cards.id \
             WHERE memory_cards.workspace_id = ?1 AND (stored.card_id IS NULL OR stored.model <> ?2 \
                   OR stored.card_updated_at <> memory_cards.updated_at) \
             ORDER BY memory_cards.updated_at DESC LIMIT ?3",
        )
        .bind(workspace_id)
        .bind(model)
        .bind(limit)
        .fetch_all(self.reader())
        .await?)
    }

    /// Stores the vector of a card as it was at `card_updated_at`. A card deleted in the meantime is left alone.
    pub async fn upsert_memory_card_embedding(
        &self,
        workspace_id: &str,
        model: &str,
        card_id: &str,
        card_updated_at: &str,
        vector: &[f32],
    ) -> Result<()> {
        sqlx::query(
            "INSERT INTO memory_card_embeddings (card_id, workspace_id, model, card_updated_at, vector_blob) \
             SELECT id, ?2, ?3, ?4, ?5 FROM memory_cards WHERE id = ?1 \
             ON CONFLICT(card_id) DO UPDATE SET model = excluded.model, \
                 card_updated_at = excluded.card_updated_at, vector_blob = excluded.vector_blob",
        )
        .bind(card_id)
        .bind(workspace_id)
        .bind(model)
        .bind(card_updated_at)
        .bind(encode_embedding(vector))
        .execute(self.db.writer())
        .await?;
        Ok(())
    }

    /// The ids of the cards closest in meaning to a query's vector, the closest first. A workspace has few enough cards
    /// to compare them all.
    pub async fn memory_card_ids_by_meaning(
        &self,
        workspace_id: &str,
        model: &str,
        query: &[f32],
        limit: usize,
    ) -> Result<Vec<String>> {
        let rows = sqlx::query_as::<_, (String, Vec<u8>)>(
            "SELECT card_id, vector_blob FROM memory_card_embeddings WHERE workspace_id = ?1 AND model = ?2",
        )
        .bind(workspace_id)
        .bind(model)
        .fetch_all(self.reader())
        .await?;
        let mut scored = rows
            .into_iter()
            .filter_map(|(id, blob)| {
                Some((
                    crate::embeddings::cosine_similarity(query, &decode_embedding(&blob)?)?,
                    id,
                ))
            })
            .collect::<Vec<_>>();
        scored.sort_by(|left, right| right.0.total_cmp(&left.0));
        Ok(scored.into_iter().take(limit).map(|(_, id)| id).collect())
    }
}
