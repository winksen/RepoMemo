//! Whether the records agree with each other and with the stored files (V0.12.127). What is written down by people is only
//! reported; what the product can work out again is put right.

use super::*;

/// Stored files looked at in one go.
const FILES_AT_ONCE: i64 = 1_000;

/// Records that name something gone: what they are called, and the rows. Most tables have a constraint; these name one of
/// several kinds, which no constraint can follow.
const REFERENCES_TO_NOTHING: &[(&str, &str)] = &[
    // A citation of a memory card may name a file that was deleted: the card says so itself.
    (
        "link(s) of files and memory cards",
        "links WHERE (from_type = 'memory_card' AND from_id NOT IN (SELECT id FROM memory_cards)) \
         OR (relation_type <> 'cites' AND (to_type = 'artifact' AND to_id NOT IN (SELECT id FROM artifacts) \
         OR to_type = 'memory_card' AND to_id NOT IN (SELECT id FROM memory_cards) \
         OR to_type = 'chunk' AND to_id NOT IN (SELECT id FROM chunks)))",
    ),
    (
        "reference(s) of tasks",
        "task_references WHERE CASE kind WHEN 'memory_card' THEN target_id NOT IN (SELECT id FROM memory_cards) \
         ELSE target_id NOT IN (SELECT id FROM artifacts) END",
    ),
    (
        "reference(s) of projects",
        "project_references WHERE CASE kind WHEN 'memory_card' THEN target_id NOT IN (SELECT id FROM memory_cards) \
         ELSE target_id NOT IN (SELECT id FROM artifacts) END",
    ),
];

impl StorageEngine {
    /// Looks through the data and answers a line for each thing that does not agree; none when everything does.
    pub async fn check_consistency(&self) -> Result<Vec<String>> {
        let mut found = Vec::new();
        for (what, rows) in REFERENCES_TO_NOTHING {
            let count = self
                .db
                .read(format!("SELECT COUNT(*) FROM {rows}"))
                .scalar::<i64>()
                .await?;
            if count > 0 {
                found.push(format!("{count} {what} name something that is gone"));
            }
        }

        let lost = self
            .db
            .write(
                "UPDATE artifacts SET folder_id = NULL \
                 WHERE folder_id IS NOT NULL AND folder_id NOT IN (SELECT id FROM folders)",
            )
            .execute()
            .await?;
        if lost > 0 {
            found.push(format!(
                "{lost} file(s) were in a folder that is gone; they are at the top now"
            ));
        }

        let behind = self
            .db
            .write(
                "UPDATE workspace_task_counters SET last_number = \
                   (SELECT MAX(number) FROM workspace_tasks WHERE workspace_tasks.workspace_id = workspace_task_counters.workspace_id) \
                 WHERE last_number < \
                   (SELECT MAX(number) FROM workspace_tasks WHERE workspace_tasks.workspace_id = workspace_task_counters.workspace_id)",
            )
            .execute()
            .await?;
        if behind > 0 {
            found.push(format!(
                "the task numbers of {behind} workspace(s) were behind and are right now"
            ));
        }

        let missing = self.missing_stored_files().await?;
        if missing > 0 {
            found.push(format!(
                "{missing} stored file(s) are not on the disk; restore them from a backup"
            ));
        }

        // A vector of a passage that is gone, or that no longer reads as a vector: both go, and the passage gets one again.
        let odd = self
            .db
            .write(
                "DELETE FROM chunk_embeddings WHERE chunk_id NOT IN (SELECT id FROM chunks) \
                 OR dimensions <= 0 OR length(vector_blob) <> dimensions * 4",
            )
            .execute()
            .await?;
        if odd > 0 {
            found.push(format!(
                "{odd} vector(s) belonged to no passage or could not be read; they are gone now"
            ));
        }
        // Only where search by meaning is used: a passage without a vector there is found by its words alone.
        let bare = self
            .db
            .write(
                "UPDATE chunks SET embedding_status = 'pending' WHERE embedding_status = 'ready' \
                 AND NOT EXISTS (SELECT 1 FROM chunk_embeddings WHERE chunk_embeddings.chunk_id = chunks.id)",
            )
            .execute()
            .await?;
        if bare > 0 {
            found.push(format!(
                "{bare} passage(s) had lost their vector and wait for a new one"
            ));
        }

        if self.db.backend() == dialect::Backend::Sqlite {
            // PostgreSQL searches the tables themselves.
            let outside = self
                .db
                .read(
                    "SELECT ABS((SELECT COUNT(*) FROM chunks) - (SELECT COUNT(*) FROM chunks_fts_docsize)) \
                       + ABS((SELECT COUNT(*) FROM memory_cards) - (SELECT COUNT(*) FROM memory_cards_fts_docsize)) \
                       + ABS((SELECT COUNT(*) FROM assistant_turns) - (SELECT COUNT(*) FROM agent_chat_fts_docsize)) \
                       + ABS((SELECT COUNT(*) FROM artifacts) + (SELECT COUNT(*) FROM artifacts WHERE path <> title) \
                             + (SELECT COUNT(*) FROM symbols) - (SELECT COUNT(*) FROM search_names)) \
                       + ABS((SELECT COUNT(*) FROM search_names) - (SELECT COUNT(*) FROM search_names_fts_docsize))",
                )
                .scalar::<i64>()
                .await?;
            if outside > 0 {
                self.rebuild_search_tables().await?;
                found.push(format!(
                    "the search tables were {outside} row(s) away from the data and were built again"
                ));
            }
        }
        Ok(found)
    }

    async fn missing_stored_files(&self) -> Result<usize> {
        let mut missing = 0;
        let mut after = String::new();
        loop {
            let hashes = self
                .db
                .read("SELECT hash FROM blobs WHERE hash > ?1 ORDER BY hash LIMIT ?2")
                .bind(&after)
                .bind(FILES_AT_ONCE)
                .fetch_all_as::<(String,)>()
                .await?;
            let Some((last,)) = hashes.last() else {
                return Ok(missing);
            };
            after.clone_from(last);
            for (hash,) in &hashes {
                missing += usize::from(self.files.size(hash).await?.is_none());
            }
        }
    }

    /// Marks every file as never indexed, so the indexer makes its passages, symbols and links again from its content. What is
    /// there stays searchable until then. Returns how many.
    pub async fn forget_index(&self) -> Result<u64> {
        Ok(self
            .db
            .write("UPDATE artifacts SET index_version = 0 WHERE index_version <> 0")
            .execute()
            .await?)
    }

    /// Fills the search tables of SQLite again from what they are made of. PostgreSQL has none.
    pub async fn rebuild_search_tables(&self) -> Result<()> {
        if self.db.backend() == dialect::Backend::Postgres {
            return Ok(());
        }
        let mut tx = self.db.begin().await?;
        for statement in [
            "INSERT INTO chunks_fts(chunks_fts) VALUES ('rebuild')",
            // Its trigger would look each old name up in an index that may not hold it.
            "INSERT INTO search_names_fts(search_names_fts) VALUES ('rebuild')",
            "DELETE FROM search_names",
            "INSERT INTO search_names(workspace_id, artifact_id, name) SELECT workspace_id, id, title FROM artifacts",
            "INSERT INTO search_names(workspace_id, artifact_id, name) SELECT workspace_id, id, path FROM artifacts WHERE path <> title",
            "INSERT INTO search_names(workspace_id, artifact_id, symbol_id, name) SELECT workspace_id, artifact_id, id, name FROM symbols",
            "DELETE FROM agent_chat_fts",
            "INSERT INTO agent_chat_fts(rowid, label, reply) \
             SELECT rowid, label, COALESCE(json_extract(reply_json, '$.reply_markdown'), '') FROM assistant_turns",
            "DELETE FROM memory_cards_fts",
            "INSERT INTO memory_cards_fts(title, body, cited_titles, card_id, workspace_id) \
             SELECT memory_cards.title, memory_cards.body_markdown, \
                COALESCE((SELECT group_concat(artifacts.title, ' ') FROM links \
                  LEFT JOIN chunks ON links.to_type = 'chunk' AND chunks.id = links.to_id \
                  JOIN artifacts ON artifacts.id = CASE WHEN links.to_type = 'artifact' THEN links.to_id ELSE chunks.artifact_id END \
                  WHERE links.from_type = 'memory_card' AND links.from_id = memory_cards.id), ''), \
                memory_cards.id, memory_cards.workspace_id \
             FROM memory_cards",
        ] {
            tx.query(statement).execute().await?;
        }
        tx.commit().await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::tests_postgres::{add_passage, on_both, person_workspace_file};

    on_both! {
        async fn the_check_reports_what_people_wrote_and_repairs_what_is_derived(storage) {
            let (_, workspace, file) = person_workspace_file(storage, "guide.md").await;
            add_passage(storage, &workspace, &file, "Harbour", "The harbour closes at six").await;
            storage.create_memory_card(&workspace, "Harbour", "Closes at six", "user", None, &[]).await.unwrap();
            assert_eq!(storage.check_consistency().await.unwrap(), Vec::<String>::new());

            for statement in [
                "INSERT INTO links (id, workspace_id, from_id, from_type, to_id, to_type, relation_type, created_by, created_at) \
                 SELECT 'l', workspace_id, id, 'memory_card', 'gone', 'artifact', 'relates_to', 'user', '' FROM memory_cards",
                "UPDATE artifacts SET folder_id = 'gone'",
            ] {
                storage.db.write(statement).execute().await.unwrap();
            }
            tokio::fs::remove_file(storage.blob_path(&crate::StorageEngine::content_hash(b"guide.md"))).await.unwrap();
            let found = storage.check_consistency().await.unwrap();
            assert_eq!(found.len(), 3, "{found:?}");
            assert!(found[0].starts_with("1 link(s)") && found[1].contains("at the top now"), "{found:?}");
            assert!(found[2].contains("restore them from a backup"), "{found:?}");
            assert_eq!(storage.check_consistency().await.unwrap().len(), 2, "the folder was put right");
        }
    }

    on_both! {
        async fn vectors_and_passages_agree_again(storage) {
            let (_, workspace, file) = person_workspace_file(storage, "guide.md").await;
            add_passage(storage, &workspace, &file, "Harbour", "The harbour closes at six").await;
            let passage = storage.list_chunks_for_artifact(&file).await.unwrap().remove(0).id;
            let vector = || vec![(passage.clone(), vec![1.0, 0.0])];
            storage.upsert_embeddings(&workspace, "one", vector()).await.unwrap();
            assert!(storage.check_consistency().await.unwrap().iter().all(|line| !line.contains("vector")));
            storage.db.write("UPDATE chunk_embeddings SET dimensions = 3").execute().await.unwrap();
            let found = storage.check_consistency().await.unwrap().join(" ");
            assert!(found.contains("1 vector(s) belonged to no passage"), "{found}");
            assert!(found.contains("1 passage(s) had lost their vector"), "{found}");
            assert_eq!(storage.chunks_missing_embeddings(&workspace, "one", 9, &Default::default()).await.unwrap().len(), 1);
            assert!(storage.check_consistency().await.unwrap().iter().all(|line| !line.contains("vector")));
        }
    }

    #[tokio::test]
    async fn emptied_search_tables_are_filled_again() {
        let (storage, dir) = crate::tests_postgres::sqlite_engine().await;
        let (_, workspace, file) = person_workspace_file(&storage, "guide.md").await;
        add_passage(&storage, &workspace, &file, "Harbour", "The harbour closes at six").await;
        storage
            .create_memory_card(&workspace, "Harbour", "Closes at six", "user", None, &[])
            .await
            .unwrap();
        for statement in [
            "INSERT INTO chunks_fts(chunks_fts) VALUES ('delete-all')",
            "INSERT INTO search_names_fts(search_names_fts) VALUES ('delete-all')",
            "DELETE FROM memory_cards_fts",
        ] {
            storage.db.write(statement).execute().await.unwrap();
        }
        let hits = |table: &'static str| {
            storage
                .db
                .read(format!("SELECT COUNT(*) FROM {table} WHERE {table} MATCH ?1"))
                .bind(if table == "search_names_fts" {
                    "guide"
                } else {
                    "harbour"
                })
                .scalar::<i64>()
        };
        assert_eq!(hits("chunks_fts").await.unwrap(), 0);
        let found = storage.check_consistency().await.unwrap();
        assert!(found.len() == 1 && found[0].contains("built again"), "{found:?}");
        for table in ["chunks_fts", "search_names_fts", "memory_cards_fts"] {
            assert_eq!(hits(table).await.unwrap(), 1, "{table}");
        }
        assert!(storage.check_consistency().await.unwrap().is_empty());
        storage.close().await;
        let _ = std::fs::remove_dir_all(dir);
    }
}
