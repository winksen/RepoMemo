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
        // shortcut: the card index is SQLite's alone; PostgreSQL gets it with the search rows (V0.12.88).
        Ok(self
            .db
            .read(
                "SELECT card_id FROM memory_cards_fts WHERE memory_cards_fts MATCH ?2 AND workspace_id = ?1 \
             ORDER BY bm25(memory_cards_fts, 4.0, 1.0, 1.0) LIMIT ?3",
            )
            .bind(workspace_id)
            .bind(query)
            .bind(limit)
            .scalar_all::<String>()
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
        Ok(self
            .db
            .read(
                "SELECT memory_cards.id, memory_cards.updated_at, \
                    memory_cards.title || '\n\n' || memory_cards.body_markdown \
             FROM memory_cards \
             LEFT JOIN memory_card_embeddings AS stored ON stored.card_id = memory_cards.id \
             WHERE memory_cards.workspace_id = ?1 AND (stored.card_id IS NULL OR stored.model <> ?2 \
                   OR stored.card_updated_at <> memory_cards.updated_at) \
             ORDER BY memory_cards.updated_at DESC LIMIT ?3",
            )
            .bind(workspace_id)
            .bind(model)
            .bind(limit)
            .fetch_all_as()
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
        self.db
            .write(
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
            .execute()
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
        let rows = self
            .db
            .read("SELECT card_id, vector_blob FROM memory_card_embeddings WHERE workspace_id = ?1 AND model = ?2 ORDER BY card_id")
            .bind(workspace_id)
            .bind(model)
            .fetch_all_as::<(String, Vec<u8>)>()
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

#[cfg(test)]
mod tests {
    crate::tests_postgres::on_both! {
        async fn a_card_is_embedded_and_found_by_meaning(storage) {
            let (_, workspace, _) = crate::tests_postgres::person_workspace_file(storage, "guide.md").await;
            let card = storage.create_memory_card(&workspace, "Retries", "Wait.", "user", None, &[]).await.unwrap();
            let missing = storage.memory_cards_missing_embeddings(&workspace, "m", 10).await.unwrap();
            assert_eq!(missing, [(card.id.clone(), card.updated_at.clone(), "Retries\n\nWait.".to_owned())]);
            storage
                .upsert_memory_card_embedding(&workspace, "m", &card.id, &card.updated_at, &[1.0, 0.0])
                .await
                .unwrap();
            assert!(storage.memory_cards_missing_embeddings(&workspace, "m", 10).await.unwrap().is_empty());
            let found = storage.memory_card_ids_by_meaning(&workspace, "m", &[1.0, 0.0], 5).await.unwrap();
            assert_eq!(found, [card.id]);
        }
    }
}
