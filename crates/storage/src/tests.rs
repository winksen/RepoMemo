use super::{decode_embedding, encode_embedding, NewArtifact, StorageConfig, StorageEngine};
use repomemo_domain::{ArtifactType, Chunk, Citation, SearchRequest, SourceType, Symbol, SymbolKind};
use serde_json::json;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn embedding_serialization_round_trips() {
    let values = vec![0.25_f32, -1.0, 3.5];
    assert_eq!(decode_embedding(&encode_embedding(&values)), Some(values));
    assert_eq!(decode_embedding(&[0, 1]), None);
}

#[test]
fn content_hash_is_stable_sha256_hex() {
    let hash = StorageEngine::content_hash(b"repomemo");

    assert_eq!(hash.len(), 64);
    assert_eq!(hash, StorageEngine::content_hash(b"repomemo"));
    assert_ne!(hash, StorageEngine::content_hash(b"RepoMemo"));
}

#[tokio::test]
async fn fts_search_returns_snippet_and_respects_language_filter() {
    let data_dir = std::env::temp_dir().join(format!(
        "repomemo-search-test-{}",
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
    ));
    let storage = StorageEngine::open(test_config(&data_dir).await).await.unwrap();
    let workspace = storage.create_workspace("Search test").await.unwrap();
    let source = storage
        .create_or_get_source(&workspace.id, SourceType::Folder, "fixture", Some("fixture"))
        .await
        .unwrap();
    let bytes = b"RepoMemo provides local artifact retrieval.";
    let content_hash = StorageEngine::content_hash(bytes);
    storage
        .store_blob(&content_hash, bytes, Some("text/markdown"))
        .await
        .unwrap();
    let stored = storage
        .store_artifact(NewArtifact {
            workspace_id: workspace.id.clone(),
            source_id: source.id.clone(),
            artifact_type: ArtifactType::MarkdownDoc,
            title: "README.md".to_owned(),
            path: "README.md".to_owned(),
            content_hash: content_hash.clone(),
            mime_type: Some("text/markdown".to_owned()),
            language: Some("Markdown".to_owned()),
            size_bytes: bytes.len() as i64,
            metadata: json!({}),
        })
        .await
        .unwrap();
    storage
        .replace_artifact_index(
            &stored.artifact.id,
            vec![Chunk {
                id: String::new(),
                artifact_id: stored.artifact.id.clone(),
                workspace_id: workspace.id.clone(),
                chunk_index: 0,
                text: String::from_utf8(bytes.to_vec()).unwrap(),
                token_count: Some(5),
                start_line: Some(1),
                end_line: Some(1),
                heading_path: Some("Overview".to_owned()),
                content_hash,
                embedding_status: "not_configured".to_owned(),
                metadata: json!({}),
            }],
            vec![Symbol {
                id: String::new(),
                artifact_id: stored.artifact.id.clone(),
                workspace_id: workspace.id.clone(),
                kind: SymbolKind::Function,
                name: "retrieve_artifact".to_owned(),
                signature: Some("fn retrieve_artifact()".to_owned()),
                start_line: Some(7),
                end_line: Some(9),
                metadata: json!({}),
            }],
            0,
        )
        .await
        .unwrap();

    let request = SearchRequest {
        workspace_id: workspace.id,
        query: "artifact retrieval".to_owned(),
        artifact_types: vec![ArtifactType::MarkdownDoc],
        languages: vec!["Markdown".to_owned()],
        source_ids: vec![source.id],
        limit: Some(10),
        ..Default::default()
    };
    let results = storage
        .search_chunks(&request, "\"artifact\"* AND \"retrieval\"*")
        .await
        .unwrap();

    assert_eq!(results.len(), 1);
    assert_eq!(results[0].artifact_id, stored.artifact.id);
    assert_eq!(results[0].start_line, Some(1));
    assert!(results[0].snippet.contains("<mark>artifact</mark>"));

    let symbol_results = storage
        .search_symbols(&request.workspace_id, "retrieve", 10)
        .await
        .unwrap();
    assert_eq!(symbol_results.len(), 1);
    assert_eq!(symbol_results[0].symbol.name, "retrieve_artifact");
    assert_eq!(symbol_results[0].symbol.start_line, Some(7));

    storage.db.close().await;
    drop(storage);
    let _ = std::fs::remove_dir_all(data_dir);
}

#[tokio::test]
async fn reindexing_keeps_unchanged_chunks_and_their_embeddings() {
    let data_dir = std::env::temp_dir().join(format!(
        "repomemo-reindex-test-{}",
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
    ));
    let storage = StorageEngine::open(test_config(&data_dir).await).await.unwrap();
    let workspace = storage.create_workspace("Reindex test").await.unwrap();
    let source = storage
        .create_or_get_source(&workspace.id, SourceType::Folder, "fixture", Some("fixture"))
        .await
        .unwrap();
    let bytes = b"placeholder";
    let content_hash = StorageEngine::content_hash(bytes);
    storage
        .store_blob(&content_hash, bytes, Some("text/markdown"))
        .await
        .unwrap();
    let artifact = storage
        .store_artifact(NewArtifact {
            workspace_id: workspace.id.clone(),
            source_id: source.id,
            artifact_type: ArtifactType::MarkdownDoc,
            title: "Notes".to_owned(),
            path: "notes.md".to_owned(),
            content_hash,
            mime_type: Some("text/markdown".to_owned()),
            language: Some("Markdown".to_owned()),
            size_bytes: bytes.len() as i64,
            metadata: json!({}),
        })
        .await
        .unwrap()
        .artifact;

    let chunk = |index: i64, text: &str| Chunk {
        id: String::new(),
        artifact_id: artifact.id.clone(),
        workspace_id: workspace.id.clone(),
        chunk_index: index,
        text: text.to_owned(),
        token_count: Some(1),
        start_line: Some(index + 1),
        end_line: Some(index + 1),
        heading_path: None,
        content_hash: StorageEngine::content_hash(text.as_bytes()),
        embedding_status: "not_configured".to_owned(),
        metadata: json!({}),
    };

    storage
        .replace_artifact_index(
            &artifact.id,
            vec![chunk(0, "alpha stays"), chunk(1, "beta moves"), chunk(2, "gamma goes")],
            Vec::new(),
            1,
        )
        .await
        .unwrap();
    let before = storage.list_chunks_for_artifact(&artifact.id).await.unwrap();
    let id_of = |chunks: &[Chunk], text: &str| {
        chunks
            .iter()
            .find(|candidate| candidate.text == text)
            .map(|candidate| candidate.id.clone())
    };
    storage
        .upsert_embeddings(
            &workspace.id,
            "test-model",
            vec![
                (id_of(&before, "alpha stays").unwrap(), vec![1.0, 0.0]),
                (id_of(&before, "gamma goes").unwrap(), vec![0.0, 1.0]),
            ],
        )
        .await
        .unwrap();
    assert_eq!(storage.embedding_count(&workspace.id).await.unwrap(), 2);

    // `beta` moves to a new position, `gamma` is removed, `delta` is new.
    storage
        .replace_artifact_index(
            &artifact.id,
            vec![
                chunk(0, "alpha stays"),
                chunk(1, "delta arrives"),
                chunk(2, "beta moves"),
            ],
            Vec::new(),
            2,
        )
        .await
        .unwrap();
    let after = storage.list_chunks_for_artifact(&artifact.id).await.unwrap();

    assert_eq!(after.len(), 3);
    assert_eq!(
        after.iter().map(|chunk| chunk.chunk_index).collect::<Vec<_>>(),
        vec![0, 1, 2]
    );
    assert_eq!(id_of(&after, "alpha stays"), id_of(&before, "alpha stays"));
    assert_eq!(id_of(&after, "beta moves"), id_of(&before, "beta moves"));
    assert!(id_of(&after, "gamma goes").is_none());
    assert!(id_of(&before, "delta arrives").is_none());
    assert_eq!(
        after
            .iter()
            .find(|chunk| chunk.text == "beta moves")
            .unwrap()
            .chunk_index,
        2
    );
    // The embedding of the unchanged chunk survived; the removed chunk's went with it.
    assert_eq!(storage.embedding_count(&workspace.id).await.unwrap(), 1);
    assert_eq!(
        after
            .iter()
            .find(|chunk| chunk.text == "alpha stays")
            .unwrap()
            .embedding_status,
        "ready"
    );

    // Full-text search follows the renumbering and the removal.
    let search = |query: &str| SearchRequest {
        workspace_id: workspace.id.clone(),
        query: query.to_owned(),
        artifact_types: Vec::new(),
        languages: Vec::new(),
        source_ids: Vec::new(),
        limit: Some(10),
        ..Default::default()
    };
    for (word, expected) in [("delta", 1), ("beta", 1), ("gamma", 0)] {
        let results = storage
            .search_chunks(&search(word), &format!("\"{word}\"*"))
            .await
            .unwrap();
        assert_eq!(results.len(), expected, "search for {word}");
    }

    // Only the index version distinguishes fresh from stale artifacts.
    assert!(storage
        .list_artifacts_needing_index(Some(&workspace.id), 2, true)
        .await
        .unwrap()
        .is_empty());
    assert_eq!(
        storage
            .list_artifacts_needing_index(Some(&workspace.id), 3, true)
            .await
            .unwrap()
            .len(),
        1
    );

    storage.db.close().await;
    drop(storage);
    let _ = std::fs::remove_dir_all(data_dir);
}

/// The background queue indexes several artifacts at once, so concurrent
/// re-indexing must wait for the write lock instead of failing with
/// "database is locked".
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn concurrent_reindexing_of_different_artifacts_does_not_lock_the_database() {
    let data_dir = std::env::temp_dir().join(format!(
        "repomemo-concurrent-index-test-{}",
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
    ));
    let storage = StorageEngine::open(test_config(&data_dir).await).await.unwrap();
    let workspace = storage.create_workspace("Concurrent index").await.unwrap();
    let source = storage
        .create_or_get_source(&workspace.id, SourceType::Folder, "fixture", Some("fixture"))
        .await
        .unwrap();

    let mut artifact_ids = Vec::new();
    for number in 0..12 {
        let bytes = format!("artifact number {number}").into_bytes();
        let content_hash = StorageEngine::content_hash(&bytes);
        storage
            .store_blob(&content_hash, &bytes, Some("text/plain"))
            .await
            .unwrap();
        let artifact = storage
            .store_artifact(NewArtifact {
                workspace_id: workspace.id.clone(),
                source_id: source.id.clone(),
                artifact_type: ArtifactType::File,
                title: format!("File {number}"),
                path: format!("file-{number}.txt"),
                content_hash,
                mime_type: Some("text/plain".to_owned()),
                language: Some("Text".to_owned()),
                size_bytes: bytes.len() as i64,
                metadata: json!({}),
            })
            .await
            .unwrap()
            .artifact;
        artifact_ids.push(artifact.id);
    }

    // Two passes: the second one finds existing chunks to reuse.
    for pass in 0..2 {
        let mut tasks = Vec::new();
        for artifact_id in &artifact_ids {
            let storage = storage.clone();
            let workspace_id = workspace.id.clone();
            let artifact_id = artifact_id.clone();
            tasks.push(tokio::spawn(async move {
                let chunks = (0..3)
                    .map(|index| {
                        let text = format!("{artifact_id} chunk {index} pass 0");
                        Chunk {
                            id: String::new(),
                            artifact_id: artifact_id.clone(),
                            workspace_id: workspace_id.clone(),
                            chunk_index: index,
                            content_hash: StorageEngine::content_hash(text.as_bytes()),
                            text,
                            token_count: Some(1),
                            start_line: Some(index + 1),
                            end_line: Some(index + 1),
                            heading_path: None,
                            embedding_status: "not_configured".to_owned(),
                            metadata: json!({}),
                        }
                    })
                    .collect();
                storage
                    .replace_artifact_index(&artifact_id, chunks, Vec::new(), 1)
                    .await
            }));
        }
        for task in tasks {
            task.await.unwrap().unwrap_or_else(|error| {
                panic!("re-index failed on pass {pass}: {error}");
            });
        }
    }

    storage.db.close().await;
    drop(storage);
    let _ = std::fs::remove_dir_all(data_dir);
}

#[tokio::test]
async fn memory_cards_link_evidence_and_are_searchable() {
    let data_dir = std::env::temp_dir().join(format!(
        "repomemo-memory-test-{}",
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
    ));
    let storage = StorageEngine::open(test_config(&data_dir).await).await.unwrap();
    let workspace = storage.create_workspace("Memory test").await.unwrap();
    let source = storage
        .create_or_get_source(&workspace.id, SourceType::Manual, "Notes", None)
        .await
        .unwrap();
    let bytes = b"Local evidence for a durable memory card.";
    let content_hash = StorageEngine::content_hash(bytes);
    storage
        .store_blob(&content_hash, bytes, Some("text/plain"))
        .await
        .unwrap();
    let artifact = storage
        .store_artifact(NewArtifact {
            workspace_id: workspace.id.clone(),
            source_id: source.id,
            artifact_type: ArtifactType::Note,
            title: "Evidence note".to_owned(),
            path: "evidence.txt".to_owned(),
            content_hash,
            mime_type: Some("text/plain".to_owned()),
            language: Some("Text".to_owned()),
            size_bytes: bytes.len() as i64,
            metadata: json!({}),
        })
        .await
        .unwrap()
        .artifact;
    let card = storage
        .create_memory_card(
            &workspace.id,
            "Keep local evidence",
            "Evidence remains inspectable.",
            "manual",
            None,
            &[Citation {
                locator: None,
                artifact_id: artifact.id.clone(),
                chunk_id: None,
                title: artifact.title.clone(),
                path: artifact.path.clone(),
                start_line: None,
                end_line: None,
                confidence: None,
                commit: None,
                last_author: None,
                last_changed_at: None,
            }],
        )
        .await
        .unwrap();
    let matches = storage.search_memory_cards(&workspace.id, "inspectable").await.unwrap();
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].evidence_count, 1);
    let detail = storage.get_memory_card(&card.id).await.unwrap();
    assert_eq!(detail.evidence.len(), 1);
    assert!(detail.evidence[0].exists);
    let updated = storage
        .update_memory_card(
            &card.id,
            "Keep verified evidence",
            "Evidence remains local and inspectable.",
            "manual",
            None,
            None,
        )
        .await
        .unwrap();
    assert_eq!(updated.title, "Keep verified evidence");

    storage.db.close().await;
    drop(storage);
    let _ = std::fs::remove_dir_all(data_dir);
}

/// The configuration of a test's engine: SQLite in the folder, or a schema of its own when `REPOMEMO_TEST_DATABASE_URL` names a
/// PostgreSQL server (CI runs this file on both). A test that needs SQLite itself uses `StorageConfig::new` and says why.
async fn test_config(data_dir: &std::path::Path) -> StorageConfig {
    let mut config = StorageConfig::new(data_dir);
    if let Some((url, _, _)) = crate::tests_postgres::schema_address().await {
        config.database_url = Some(url);
        config.postgres.allow_superuser = true;
    }
    config
}

async fn temp_storage(label: &str) -> (StorageEngine, std::path::PathBuf) {
    let data_dir = std::env::temp_dir().join(format!("repomemo-{label}-{}", uuid::Uuid::new_v4()));
    let storage = StorageEngine::open(test_config(&data_dir).await).await.unwrap();
    (storage, data_dir)
}

fn cloud_provider(workspace_id: &str, base_url: &str, api_key: Option<&str>) -> repomemo_domain::ProviderSettings {
    repomemo_domain::ProviderSettings {
        id: String::new(),
        workspace_id: Some(workspace_id.to_owned()),
        provider_type: "openrouter".to_owned(),
        name: "Cloud".to_owned(),
        base_url: Some(base_url.to_owned()),
        model: Some("openai/gpt-4o-mini".to_owned()),
        embedding_model: None,
        enabled: true,
        metadata: json!({ "cloud_content_acknowledged": true, "purpose": "text" }),
        api_key: api_key.map(str::to_owned),
    }
}

#[tokio::test]
async fn provider_api_keys_are_encrypted_and_never_follow_a_new_endpoint() {
    let (storage, data_dir) = temp_storage("provider-keys").await;
    let workspace = storage.create_workspace("Keys").await.unwrap();
    let saved = storage
        .save_provider_settings(cloud_provider(
            &workspace.id,
            "https://openrouter.ai/api/v1",
            Some("sk-or-secret-value"),
        ))
        .await
        .unwrap();
    assert_eq!(saved.api_key.as_deref(), Some("sk-or-secret-value"));
    assert!(
        saved.metadata.get("api_key_sealed").is_none(),
        "the sealed key is not exposed in metadata"
    );
    let raw: String = storage
        .db
        .write("SELECT metadata_json FROM provider_settings WHERE id = ?1")
        .bind(&saved.id)
        .scalar()
        .await
        .unwrap();
    assert!(
        !raw.contains("sk-or-secret-value"),
        "the key is not stored in plain text"
    );
    assert!(raw.contains("api_key_sealed"));

    // Saving without a key keeps it while the endpoint stays the same.
    let mut unchanged = cloud_provider(&workspace.id, "https://openrouter.ai/api/v1/", None);
    unchanged.id = saved.id.clone();
    let kept = storage.save_provider_settings(unchanged).await.unwrap();
    assert_eq!(kept.api_key.as_deref(), Some("sk-or-secret-value"));

    // Pointing the provider somewhere else drops the stored key.
    let mut moved = cloud_provider(&workspace.id, "https://attacker.example/api", None);
    moved.id = saved.id.clone();
    let moved = storage.save_provider_settings(moved).await.unwrap();
    assert_eq!(moved.api_key, None);

    // Keys saved before encryption existed are sealed at startup.
    storage
        .db
        .write("UPDATE provider_settings SET metadata_json = ?1 WHERE id = ?2")
        .bind(r#"{"purpose":"text","api_key":"legacy-plaintext-key"}"#)
        .bind(&saved.id)
        .execute()
        .await
        .unwrap();
    assert_eq!(
        storage
            .get_provider_settings(&saved.id)
            .await
            .unwrap()
            .api_key
            .as_deref(),
        Some("legacy-plaintext-key")
    );
    assert_eq!(storage.seal_plaintext_provider_keys().await.unwrap(), 1);
    let raw: String = storage
        .db
        .write("SELECT metadata_json FROM provider_settings WHERE id = ?1")
        .bind(&saved.id)
        .scalar()
        .await
        .unwrap();
    assert!(!raw.contains("legacy-plaintext-key"));
    assert_eq!(
        storage
            .get_provider_settings(&saved.id)
            .await
            .unwrap()
            .api_key
            .as_deref(),
        Some("legacy-plaintext-key")
    );

    storage.db.close().await;
    drop(storage);
    let _ = std::fs::remove_dir_all(data_dir);
}

#[tokio::test]
async fn ending_sessions_bumps_the_version_and_revokes_refresh_tokens() {
    let (storage, data_dir) = temp_storage("sessions").await;
    let user = storage
        .create_user("sessions@example.com", "Sessions", "hash")
        .await
        .unwrap();
    assert_eq!(storage.user_session_version(&user.id).await.unwrap(), Some(0));
    let refresh = storage.create_refresh_token(&user.id, 30).await.unwrap();
    assert_eq!(storage.end_user_sessions(&user.id).await.unwrap(), 1);
    assert_eq!(storage.user_session_version(&user.id).await.unwrap(), Some(1));
    assert_eq!(
        storage.consume_refresh_token(&refresh).await.unwrap(),
        crate::RefreshOutcome::Refused
    );
    assert_eq!(storage.user_session_version("missing").await.unwrap(), None);
    assert_eq!(storage.count_users().await.unwrap(), 1);

    // Only expired tokens are purged; revoked ones stay for reuse detection.
    storage.create_refresh_token(&user.id, 30).await.unwrap();
    storage.create_refresh_token(&user.id, -1).await.unwrap();
    let purged = storage
        .purge_expired_refresh_tokens(&chrono::Utc::now().to_rfc3339())
        .await
        .unwrap();
    assert_eq!(purged, 1);

    storage.db.close().await;
    drop(storage);
    let _ = std::fs::remove_dir_all(data_dir);
}

/// V0.2.153: a received file is written to `<data>/tmp/` and hashed as it
/// arrives, then moved into the blob store; nothing is left behind.
#[tokio::test]
async fn a_received_file_is_hashed_as_it_arrives_and_moved_into_the_blob_store() {
    let data_dir = std::env::temp_dir().join(format!(
        "repomemo-staged-blob-test-{}",
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
    ));
    let storage = StorageEngine::open(test_config(&data_dir).await).await.unwrap();
    let leftovers = || {
        std::fs::read_dir(data_dir.join("tmp"))
            .map(|entries| entries.count())
            .unwrap_or(0)
    };
    let bytes: Vec<u8> = (0..300_000_u32).map(|n| (n % 251) as u8).collect();

    let mut writer = storage.begin_staged_blob().await.unwrap();
    for chunk in bytes.chunks(64 * 1024) {
        writer.write(chunk).await.unwrap();
    }
    assert_eq!(writer.size(), bytes.len() as u64);
    let staged = writer.finish().await.unwrap();
    assert_eq!(staged.content_hash, StorageEngine::content_hash(&bytes));
    assert_eq!(staged.size_bytes, bytes.len() as u64);
    let hash = staged.content_hash.clone();
    storage
        .store_staged_blob(staged, Some("application/octet-stream"))
        .await
        .unwrap();
    assert_eq!(storage.read_blob(&hash).await.unwrap(), bytes);
    assert_eq!(leftovers(), 0, "the received file moved, it was not copied");

    // The same content again keeps the one stored file and deletes the received copy.
    let mut again = storage.begin_staged_blob().await.unwrap();
    again.write(&bytes).await.unwrap();
    storage
        .store_staged_blob(again.finish().await.unwrap(), Some("application/octet-stream"))
        .await
        .unwrap();
    assert_eq!(storage.read_blob(&hash).await.unwrap(), bytes);
    assert_eq!(leftovers(), 0);

    // An upload that stops half way, or a received file nobody stores, leaves nothing.
    let mut stopped = storage.begin_staged_blob().await.unwrap();
    stopped.write(b"partial").await.unwrap();
    assert_eq!(leftovers(), 1);
    drop(stopped);
    let mut unused = storage.begin_staged_blob().await.unwrap();
    unused.write(b"complete but unused").await.unwrap();
    let unused = unused.finish().await.unwrap();
    assert_eq!(leftovers(), 1);
    drop(unused);
    assert_eq!(leftovers(), 0);

    drop(storage);
    let _ = std::fs::remove_dir_all(data_dir);
}

/// V0.2.154: a page of a workspace's files is read in SQL, newest change first,
/// with the total; the folders and repositories of a page come for its ids only.
#[tokio::test]
async fn a_page_of_files_is_read_in_sql_with_the_total() {
    let (storage, data_dir) = temp_storage("file-pages").await;
    let workspace = storage.create_workspace("Pages").await.unwrap();
    let source = storage
        .create_or_get_source(&workspace.id, SourceType::Folder, "fixture", Some("fixture"))
        .await
        .unwrap();
    let bytes = b"one shared file";
    let content_hash = StorageEngine::content_hash(bytes);
    storage
        .store_blob(&content_hash, bytes, Some("text/markdown"))
        .await
        .unwrap();
    let first = storage
        .store_artifact(NewArtifact {
            workspace_id: workspace.id.clone(),
            source_id: source.id.clone(),
            artifact_type: ArtifactType::MarkdownDoc,
            title: "Seed".to_owned(),
            path: "seed.md".to_owned(),
            content_hash: content_hash.clone(),
            mime_type: Some("text/markdown".to_owned()),
            language: Some("Markdown".to_owned()),
            size_bytes: bytes.len() as i64,
            metadata: json!({}),
        })
        .await
        .unwrap()
        .artifact;
    // 2,099 more rows of the same kind, made in one statement; the dates differ so the order is a real one.
    storage
        .db
        .write(
            r#"
        WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 2099)
        INSERT INTO artifacts (id, workspace_id, source_id, type, title, path, content_hash, mime_type, language,
                               size_bytes, created_at, updated_at, indexed_at, metadata_json)
        SELECT 'bulk-' || n.i, a.workspace_id, a.source_id, a.type, 'Bulk ' || n.i, 'bulk/' || n.i || '.md',
               a.content_hash, a.mime_type, a.language, a.size_bytes, a.created_at,
               '2020-' || (n.i % 3 + 10) || '-' || (n.i % 19 + 10) || 'T00:00:00+00:00', NULL, '{}'
        FROM n, artifacts a WHERE a.id = ?1
        "#,
        )
        .bind(&first.id)
        .execute()
        .await
        .unwrap();

    let (page, total) = storage.list_artifacts_page(&workspace.id, 2_000, 0).await.unwrap();
    assert_eq!(
        (page.len(), total),
        (2_000, 2_100),
        "a page is capped at its size and the total is all of them"
    );
    let all = storage.list_artifacts(&workspace.id).await.unwrap();
    assert_eq!(
        page.iter().map(|artifact| artifact.id.as_str()).collect::<Vec<_>>(),
        all.iter()
            .take(2_000)
            .map(|artifact| artifact.id.as_str())
            .collect::<Vec<_>>(),
        "the same order as the whole list"
    );
    let (rest, total) = storage.list_artifacts_page(&workspace.id, 50, 2_090).await.unwrap();
    assert_eq!((rest.len(), total), (10, 2_100));
    let (nothing, total) = storage.list_artifacts_page(&workspace.id, 50, 5_000).await.unwrap();
    assert_eq!((nothing.len(), total), (0, 2_100));

    let (first_cursor_page, _) = storage.list_artifacts_page(&workspace.id, 25, 0).await.unwrap();
    let second_cursor_page = storage
        .list_artifacts_after(&workspace.id, &first_cursor_page[24].id, 25)
        .await
        .unwrap();
    assert_eq!(second_cursor_page.len(), 25);
    assert_eq!(second_cursor_page[0].id, all[25].id);
    assert!(first_cursor_page
        .iter()
        .all(|item| second_cursor_page.iter().all(|next| next.id != item.id)));

    // Folders and repositories are looked up for the ids of a page only.
    let folder = storage.create_folder(&workspace.id, None, "Plans", None).await.unwrap();
    storage.set_artifact_folder(&first.id, Some(&folder.id)).await.unwrap();
    let ids = vec![first.id.clone(), "bulk-7".to_owned()];
    let folders = storage.artifact_folder_ids_for(&ids).await.unwrap();
    assert_eq!(folders.len(), 1);
    assert_eq!(folders.get(&first.id), Some(&folder.id));
    assert!(storage.repo_artifact_sources_for(&ids).await.unwrap().is_empty());
    assert!(storage.artifact_folder_ids_for(&[]).await.unwrap().is_empty());

    storage.db.close().await;
    drop(storage);
    let _ = std::fs::remove_dir_all(data_dir);
}

#[tokio::test]
async fn job_cursor_pages_keep_filters_and_order() {
    let (storage, data_dir) = temp_storage("job-cursor-pages").await;
    let workspace = storage.create_workspace("Job pages").await.unwrap();
    let other = storage.create_workspace("Other jobs").await.unwrap();
    for _ in 0..5 {
        storage
            .create_job(&workspace.id, None, "embedding", "queued", None)
            .await
            .unwrap();
    }
    storage
        .create_job(&workspace.id, None, "indexing", "queued", None)
        .await
        .unwrap();
    storage
        .create_job(&other.id, None, "embedding", "queued", None)
        .await
        .unwrap();
    let first = storage
        .list_workspace_jobs(&workspace.id, Some("embedding"), None, 2)
        .await
        .unwrap();
    let second = storage
        .list_workspace_jobs_after(&workspace.id, Some("embedding"), None, &first[1].id, 2)
        .await
        .unwrap();
    assert_eq!((first.len(), second.len()), (2, 2));
    assert!(first.iter().all(|item| second.iter().all(|next| next.id != item.id)));
    let (system_first, total) = storage.list_all_jobs_page(Some("running"), None, 3).await.unwrap();
    assert_eq!(total, 7);
    let (system_next, _) = storage
        .list_all_jobs_page(Some("running"), Some(&system_first[2].id), 3)
        .await
        .unwrap();
    assert_eq!(system_next.len(), 3);
    assert!(system_first
        .iter()
        .all(|item| system_next.iter().all(|next| next.id != item.id)));
    storage.db.close().await;
    let _ = std::fs::remove_dir_all(data_dir);
}

/// V0.2.159: the read connections get a larger page cache, memory-mapped reads and temporary
/// tables in memory; the connection that writes keeps SQLite's defaults.
// SQLite only: it reads SQLite's own settings.
#[tokio::test]
async fn read_connections_get_a_larger_cache_memory_mapped_reads_and_memory_temporaries() {
    let pragma = |engine: &StorageEngine, name: &'static str, writer: bool| {
        let pool = if writer {
            engine.db.writer().clone()
        } else {
            engine.db.reader().clone()
        };
        async move {
            sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(format!("PRAGMA {name}")))
                .fetch_one(&pool)
                .await
                .unwrap()
        }
    };
    let data_dir = std::env::temp_dir().join(format!("repomemo-read-tuning-{}", uuid::Uuid::new_v4()));
    let storage = StorageEngine::open(StorageConfig::new(data_dir.clone())).await.unwrap();
    assert_eq!(
        pragma(&storage, "cache_size", false).await,
        -32 * 1024,
        "32 MiB by default"
    );
    assert_eq!(
        pragma(&storage, "mmap_size", false).await,
        256 * 1024 * 1024,
        "256 MiB by default"
    );
    assert_eq!(pragma(&storage, "temp_store", false).await, 2, "in memory");
    assert_ne!(
        pragma(&storage, "cache_size", true).await,
        -32 * 1024,
        "the writer keeps SQLite's default"
    );
    assert_ne!(pragma(&storage, "mmap_size", true).await, 256 * 1024 * 1024);
    storage.db.close().await;
    drop(storage);
    let _ = std::fs::remove_dir_all(data_dir);

    // Set by the operator, and 0 leaves SQLite's own default.
    let data_dir = std::env::temp_dir().join(format!("repomemo-read-tuning-set-{}", uuid::Uuid::new_v4()));
    let mut config = StorageConfig::new(data_dir.clone());
    config.read_cache_mb = 64;
    config.read_mmap_mb = 0;
    let storage = StorageEngine::open(config).await.unwrap();
    assert_eq!(pragma(&storage, "cache_size", false).await, -64 * 1024);
    assert_eq!(pragma(&storage, "mmap_size", false).await, 0, "memory-mapped reads off");
    storage.db.close().await;
    drop(storage);
    let _ = std::fs::remove_dir_all(data_dir);

    let data_dir = std::env::temp_dir().join(format!("repomemo-read-tuning-off-{}", uuid::Uuid::new_v4()));
    let mut config = StorageConfig::new(data_dir.clone());
    config.read_cache_mb = 0;
    let storage = StorageEngine::open(config).await.unwrap();
    assert_ne!(
        pragma(&storage, "cache_size", false).await,
        -32 * 1024,
        "0 keeps SQLite's default cache"
    );
    storage.db.close().await;
    drop(storage);
    let _ = std::fs::remove_dir_all(data_dir);
}

/// V0.2.155 Bis: the artifact query also filters by folder, leaves out repository files and takes
/// kinds of file (a type, an extension), which a view of the evidence section is made of.
#[tokio::test]
async fn the_artifact_query_filters_by_folder_repository_and_kind_and_folders_count_their_files() {
    let (storage, data_dir) = temp_storage("query-views").await;
    let workspace = storage.create_workspace("Views").await.unwrap();
    let source = storage
        .create_or_get_source(&workspace.id, SourceType::Folder, "fixture", Some("fixture"))
        .await
        .unwrap();
    let mut ids = std::collections::HashMap::new();
    for (path, artifact_type) in [
        ("plan.docx", ArtifactType::File),
        ("budget.xlsx", ArtifactType::File),
        ("notes.txt", ArtifactType::File),
        ("guide.md", ArtifactType::MarkdownDoc),
        ("main.rs", ArtifactType::CodeFile),
    ] {
        let bytes = path.as_bytes();
        let content_hash = StorageEngine::content_hash(bytes);
        storage.store_blob(&content_hash, bytes, None).await.unwrap();
        let artifact = storage
            .store_artifact(NewArtifact {
                workspace_id: workspace.id.clone(),
                source_id: source.id.clone(),
                artifact_type,
                title: path.to_owned(),
                path: path.to_owned(),
                content_hash,
                mime_type: None,
                language: None,
                size_bytes: bytes.len() as i64,
                metadata: json!({}),
            })
            .await
            .unwrap()
            .artifact;
        ids.insert(path, artifact.id);
    }
    let folder = storage.create_folder(&workspace.id, None, "Plans", None).await.unwrap();
    storage
        .set_artifact_folder(&ids["plan.docx"], Some(&folder.id))
        .await
        .unwrap();
    storage
        .set_artifact_folder(&ids["notes.txt"], Some(&folder.id))
        .await
        .unwrap();
    // A repository file: tracked by a repo_files row.
    storage.db.write(
        "INSERT INTO repo_files (source_id, path, artifact_id, blob_sha, commit_sha, updated_at) VALUES (?1, 'main.rs', ?2, 'b', 'c', 'now')",
    )
    .bind(&source.id)
    .bind(&ids["main.rs"])
    .execute()
    .await
    .unwrap();

    let titles = |found: Vec<repomemo_domain::ArtifactSummary>| {
        let mut titles: Vec<String> = found.into_iter().map(|artifact| artifact.title).collect();
        titles.sort();
        titles
    };
    let ask = |query: super::ArtifactQuery| {
        let storage = &storage;
        async move { storage.query_artifacts(&query).await.unwrap() }
    };
    let base = || super::ArtifactQuery {
        workspace_id: workspace.id.clone(),
        ..Default::default()
    };

    // A folder, the top level, and no repository files.
    let (found, total) = ask(super::ArtifactQuery {
        in_folder: Some(folder.id.clone()),
        ..base()
    })
    .await;
    assert_eq!(
        (titles(found), total),
        (vec!["notes.txt".to_owned(), "plan.docx".to_owned()], 2)
    );
    let (first, _) = ask(super::ArtifactQuery {
        in_folder: Some(folder.id.clone()),
        limit: Some(1),
        ..base()
    })
    .await;
    let (next, total) = ask(super::ArtifactQuery {
        in_folder: Some(folder.id.clone()),
        after_id: Some(first[0].id.clone()),
        limit: Some(1),
        ..base()
    })
    .await;
    assert_eq!((next.len(), total), (1, 2));
    assert_ne!(first[0].id, next[0].id);
    let (found, _) = ask(super::ArtifactQuery {
        top_level_only: true,
        ledger_only: true,
        ..base()
    })
    .await;
    assert_eq!(
        titles(found),
        ["budget.xlsx", "guide.md"],
        "the repository file is left out"
    );

    // Kinds are alternatives: Word files, or Markdown.
    let word = super::KindFilter {
        extensions: vec!["doc".into(), "docx".into()],
        ..Default::default()
    };
    let markdown = super::KindFilter {
        artifact_types: vec![ArtifactType::MarkdownDoc],
        ..Default::default()
    };
    let (found, _) = ask(super::ArtifactQuery {
        kinds: vec![word.clone(), markdown],
        ..base()
    })
    .await;
    assert_eq!(titles(found), ["guide.md", "plan.docx"]);
    // Plain text is a file that is not one of the document formats.
    let text = super::KindFilter {
        artifact_types: vec![ArtifactType::File],
        not_extensions: vec!["docx".into(), "xlsx".into()],
        ..Default::default()
    };
    let (found, _) = ask(super::ArtifactQuery {
        kinds: vec![text],
        ..base()
    })
    .await;
    assert_eq!(titles(found), ["notes.txt"]);
    // A value that is not an extension cannot reach the query as a pattern.
    let odd = super::KindFilter {
        extensions: vec!["%".into(), "docx'--".into()],
        ..Default::default()
    };
    let (found, _) = ask(super::ArtifactQuery {
        kinds: vec![odd],
        ..base()
    })
    .await;
    assert_eq!(titles(found), ["plan.docx"], "only the letters and digits count: docx");

    // A folder knows how many files sit directly in it.
    let folders = storage.list_folders(&workspace.id).await.unwrap();
    assert_eq!(
        folders.iter().find(|entry| entry.id == folder.id).unwrap().file_count,
        2
    );

    storage.db.close().await;
    drop(storage);
    let _ = std::fs::remove_dir_all(data_dir);
}

/// V0.9.136: the artifact query sorts by size, dates or title in either direction, filters by a date window and a
/// minimum size, and pages stably under a sort.
#[tokio::test]
async fn the_artifact_query_sorts_by_size_and_dates_and_pages_stably_under_a_sort() {
    use super::{ArtifactQuery, ArtifactSort};
    let (storage, data_dir) = temp_storage("query-sort").await;
    let workspace = storage.create_workspace("Sorted").await.unwrap();
    let source = storage
        .create_or_get_source(&workspace.id, SourceType::Folder, "fixture", Some("fixture"))
        .await
        .unwrap();
    let mut ids = std::collections::HashMap::new();
    // Three files of known sizes and dates; two share a size, so the id has to break the tie.
    for (path, size, day) in [
        ("small.md", 10_i64, "2026-01-10"),
        ("big.md", 5_000, "2026-03-10"),
        ("mid.md", 300, "2026-02-10"),
    ] {
        let bytes = path.as_bytes();
        let content_hash = StorageEngine::content_hash(bytes);
        storage.store_blob(&content_hash, bytes, None).await.unwrap();
        let artifact = storage
            .store_artifact(NewArtifact {
                workspace_id: workspace.id.clone(),
                source_id: source.id.clone(),
                artifact_type: ArtifactType::MarkdownDoc,
                title: path.to_owned(),
                path: path.to_owned(),
                content_hash,
                mime_type: None,
                language: None,
                size_bytes: size,
                metadata: json!({}),
            })
            .await
            .unwrap()
            .artifact;
        storage
            .db
            .write("UPDATE artifacts SET updated_at = ?1, created_at = ?1 WHERE id = ?2")
            .bind(format!("{day}T12:00:00+00:00"))
            .bind(&artifact.id)
            .execute()
            .await
            .unwrap();
        ids.insert(path, artifact.id);
    }
    let ask = |query: ArtifactQuery| {
        let storage = &storage;
        let workspace_id = workspace.id.clone();
        async move {
            let (found, total) = storage
                .query_artifacts(&ArtifactQuery { workspace_id, ..query })
                .await
                .unwrap();
            (found.into_iter().map(|file| file.title).collect::<Vec<_>>(), total)
        }
    };
    // The largest of the three files comes first, and the order reverses.
    let (found, total) = ask(ArtifactQuery {
        sort: Some(ArtifactSort::Size),
        descending: true,
        ..Default::default()
    })
    .await;
    assert_eq!(
        (found, total),
        (vec!["big.md".to_owned(), "mid.md".to_owned(), "small.md".to_owned()], 3)
    );
    let (found, _) = ask(ArtifactQuery {
        sort: Some(ArtifactSort::Size),
        ..Default::default()
    })
    .await;
    assert_eq!(found, ["small.md", "mid.md", "big.md"]);
    let (found, _) = ask(ArtifactQuery {
        sort: Some(ArtifactSort::Title),
        ..Default::default()
    })
    .await;
    assert_eq!(found, ["big.md", "mid.md", "small.md"]);
    let (found, _) = ask(ArtifactQuery {
        sort: Some(ArtifactSort::Modified),
        descending: true,
        ..Default::default()
    })
    .await;
    assert_eq!(found, ["big.md", "mid.md", "small.md"]);
    let (found, _) = ask(ArtifactQuery {
        sort: Some(ArtifactSort::Created),
        ..Default::default()
    })
    .await;
    assert_eq!(found, ["small.md", "mid.md", "big.md"]);
    // A date window and a minimum size narrow the list; the total counts only what matches.
    let (found, total) = ask(ArtifactQuery {
        modified_after: Some("2026-02-01".to_owned()),
        modified_before: Some("2026-03-01".to_owned()),
        ..Default::default()
    })
    .await;
    assert_eq!((found, total), (vec!["mid.md".to_owned()], 1));
    let (found, total) = ask(ArtifactQuery {
        min_bytes: Some(300),
        sort: Some(ArtifactSort::Size),
        descending: true,
        ..Default::default()
    })
    .await;
    assert_eq!((found, total), (vec!["big.md".to_owned(), "mid.md".to_owned()], 2));
    // Paging is stable under a sort, by offset and by cursor.
    let paged = |after: Option<String>, offset: i64| ArtifactQuery {
        sort: Some(ArtifactSort::Size),
        descending: true,
        limit: Some(1),
        offset,
        after_id: after,
        ..Default::default()
    };
    let (first, _) = ask(paged(None, 0)).await;
    let (second, _) = ask(paged(None, 1)).await;
    let (third, _) = ask(paged(None, 2)).await;
    assert_eq!(
        (first[0].as_str(), second[0].as_str(), third[0].as_str()),
        ("big.md", "mid.md", "small.md")
    );
    let (after_big, _) = ask(paged(Some(ids["big.md"].clone()), 0)).await;
    let (after_mid, _) = ask(paged(Some(ids["mid.md"].clone()), 0)).await;
    assert_eq!((after_big[0].as_str(), after_mid[0].as_str()), ("mid.md", "small.md"));

    storage.db.close().await;
    drop(storage);
    let _ = std::fs::remove_dir_all(data_dir);
}

#[tokio::test]
async fn unreferenced_blobs_are_collected_after_the_grace_period() {
    let (storage, data_dir) = temp_storage("blob-gc").await;
    let workspace = storage.create_workspace("Blobs").await.unwrap();
    let source = storage
        .create_or_get_source(&workspace.id, SourceType::Upload, "Uploads", None)
        .await
        .unwrap();
    let mut stored = Vec::new();
    for text in ["kept content", "deleted content"] {
        let bytes = text.as_bytes();
        let hash = StorageEngine::content_hash(bytes);
        storage.store_blob(&hash, bytes, Some("text/plain")).await.unwrap();
        let artifact = storage
            .store_artifact(NewArtifact {
                workspace_id: workspace.id.clone(),
                source_id: source.id.clone(),
                artifact_type: ArtifactType::File,
                title: text.to_owned(),
                path: format!("{text}.txt"),
                content_hash: hash.clone(),
                mime_type: Some("text/plain".to_owned()),
                language: None,
                size_bytes: bytes.len() as i64,
                metadata: json!({}),
            })
            .await
            .unwrap()
            .artifact;
        stored.push((artifact, hash));
    }
    storage.delete_artifact(&stored[1].0.id).await.unwrap();

    // Within the grace period nothing is removed.
    let early = storage
        .collect_orphan_blobs(chrono::Duration::hours(1), 100)
        .await
        .unwrap();
    assert!(early.removed.is_empty());

    // A deleted upload keeps its content while it is in the trash.
    let trashed = storage
        .collect_orphan_blobs(chrono::Duration::seconds(-1), 100)
        .await
        .unwrap();
    assert!(trashed.removed.is_empty());
    let item = storage.list_trash(&workspace.id).await.unwrap().remove(0);
    storage.purge_trash_item(&workspace.id, &item.id).await.unwrap();

    let collected = storage
        .collect_orphan_blobs(chrono::Duration::seconds(-1), 100)
        .await
        .unwrap();
    assert_eq!(collected.removed, vec![stored[1].1.clone()]);
    assert!(!storage.blob_path(&stored[1].1).exists());
    assert!(storage.blob_path(&stored[0].1).exists());
    assert!(storage.read_artifact_blob(&stored[0].0.id).await.is_ok());
    assert!(!storage.blob_exists(&stored[1].1).await.unwrap());

    // Storing the same content again brings it back.
    storage
        .store_blob(&stored[1].1, b"deleted content", Some("text/plain"))
        .await
        .unwrap();
    assert!(storage.blob_path(&stored[1].1).exists());

    // A stray file with no row is swept once it is old enough.
    let stray = storage.blob_dir().join("zz").join("zz");
    std::fs::create_dir_all(&stray).unwrap();
    std::fs::write(stray.join("zzzzstray.tmp-1"), b"partial").unwrap();
    assert_eq!(
        storage
            .sweep_untracked_blob_files(std::time::Duration::from_secs(3600))
            .await
            .unwrap(),
        0
    );
    assert_eq!(
        storage
            .sweep_untracked_blob_files(std::time::Duration::ZERO)
            .await
            .unwrap(),
        1
    );
    assert!(storage.blob_path(&stored[0].1).exists());

    storage.db.close().await;
    drop(storage);
    let _ = std::fs::remove_dir_all(data_dir);
}

#[tokio::test]
async fn interrupted_jobs_fail_and_old_finished_jobs_are_pruned() {
    let (storage, data_dir) = temp_storage("jobs").await;
    let workspace = storage.create_workspace("Jobs").await.unwrap();
    let running = storage
        .create_job(&workspace.id, None, "embedding", "embedding_chunks", Some(4))
        .await
        .unwrap();
    let done = storage
        .create_job(&workspace.id, None, "indexing", "chunking", Some(1))
        .await
        .unwrap();
    storage
        .update_indexing_job(&done.id, "completed", "chunked", 1, None)
        .await
        .unwrap();

    assert_eq!(
        storage
            .fail_all_interrupted_jobs("Interrupted by a server restart.")
            .await
            .unwrap(),
        1
    );
    let failed = storage.get_job(&running.id).await.unwrap().unwrap();
    assert_eq!(failed.status, "failed");
    assert_eq!(
        failed.error_message.as_deref(),
        Some("Interrupted by a server restart.")
    );

    let future = (chrono::Utc::now() + chrono::Duration::days(1)).to_rfc3339();
    assert_eq!(storage.prune_finished_jobs(&future).await.unwrap(), 2);
    assert!(storage.get_job(&done.id).await.unwrap().is_none());

    storage.db.close().await;
    drop(storage);
    let _ = std::fs::remove_dir_all(data_dir);
}

crate::tests_postgres::on_both! {
    async fn workspace_settings_keep_other_keys(storage) {
            let workspace = storage.create_workspace("Settings").await.unwrap();
        assert_eq!(storage.workspace_settings(&workspace.id).await.unwrap(), json!({}));
        storage
            .set_workspace_setting(&workspace.id, "a", json!(1))
            .await
            .unwrap();
        let settings = storage
            .set_workspace_setting(&workspace.id, "b", json!("two"))
            .await
            .unwrap();
        assert_eq!(settings, json!({ "a": 1, "b": "two" }));
        assert_eq!(storage.workspace_settings(&workspace.id).await.unwrap(), settings);
        assert!(storage.workspace_settings("missing").await.is_err());
    }
}

#[tokio::test]
async fn a_workspace_remembers_its_template_and_an_import_keeps_it() {
    use repomemo_domain::WorkspaceTemplateRef;

    let (storage, data_dir) = temp_storage("template-ref").await;
    let workspace = storage.create_workspace("Runbooks").await.unwrap();
    assert_eq!(storage.workspace_template_ref(&workspace.id).await.unwrap(), None);
    assert!(storage.workspace_template_ref("missing").await.is_err());

    // Saved with its adjustments, and the other settings stay.
    let chosen = WorkspaceTemplateRef {
        id: "operations".to_owned(),
        version: 2,
        overrides: json!({ "landing": "review" }),
    };
    storage
        .set_workspace_setting(&workspace.id, "icon", json!("rocket"))
        .await
        .unwrap();
    storage
        .set_workspace_template_ref(&workspace.id, Some(&chosen))
        .await
        .unwrap();
    assert_eq!(
        storage.workspace_template_ref(&workspace.id).await.unwrap(),
        Some(chosen.clone())
    );
    assert_eq!(
        storage.workspace_settings(&workspace.id).await.unwrap()["icon"],
        json!("rocket")
    );
    let plain = WorkspaceTemplateRef {
        id: "general".to_owned(),
        version: 1,
        overrides: json!(null),
    };
    storage
        .set_workspace_template_ref(&workspace.id, Some(&plain))
        .await
        .unwrap();
    assert_eq!(
        storage.workspace_settings(&workspace.id).await.unwrap()["template"],
        json!({ "id": "general", "version": 1 }),
        "no adjustments are written when there are none"
    );

    // A setting that is not shaped like a reference reads as no template.
    let too_big = json!({ "id": "ops", "version": 1, "overrides": { "x": "y".repeat(20_000) } });
    for bad in [
        json!("operations"),
        json!({ "id": "Ops", "version": 1 }),
        json!({ "id": "", "version": 1 }),
        json!({ "id": "ops", "version": 0 }),
        json!({ "id": "ops", "version": 1, "overrides": [1] }),
        too_big,
        json!(null),
    ] {
        storage
            .set_workspace_setting(&workspace.id, "template", bad.clone())
            .await
            .unwrap();
        assert_eq!(
            storage.workspace_template_ref(&workspace.id).await.unwrap(),
            None,
            "{bad}"
        );
    }

    // The archive carries it, and an import writes it into the new workspace.
    storage
        .set_workspace_template_ref(&workspace.id, Some(&chosen))
        .await
        .unwrap();
    let data = storage.export_workspace_data(&workspace.id).await.unwrap();
    assert_eq!(data.workspace.settings["template"]["id"], json!("operations"));
    let copy = storage.create_workspace("Copy").await.unwrap();
    storage
        .import_workspace_data(&copy.id, "importer", &data)
        .await
        .unwrap();
    assert_eq!(
        storage.workspace_template_ref(&copy.id).await.unwrap(),
        Some(chosen.clone())
    );

    // A reference an archive should not carry is left behind.
    let mut tampered = data.clone();
    tampered.workspace.settings["template"] = json!({ "id": "../../etc", "version": 1 });
    let other = storage.create_workspace("Other").await.unwrap();
    storage
        .import_workspace_data(&other.id, "importer", &tampered)
        .await
        .unwrap();
    assert_eq!(storage.workspace_template_ref(&other.id).await.unwrap(), None);

    // Clearing it returns the workspace to no template.
    storage.set_workspace_template_ref(&workspace.id, None).await.unwrap();
    assert_eq!(storage.workspace_template_ref(&workspace.id).await.unwrap(), None);

    storage.db.close().await;
    drop(storage);
    let _ = std::fs::remove_dir_all(data_dir);
}

crate::tests_postgres::on_both! {
    async fn a_workspace_made_from_a_template_starts_with_its_choice_and_folders_or_not_at_all(storage) {
        use crate::StarterSetup;
        use repomemo_domain::WorkspaceTemplateRef;

            let owner = storage
            .create_user("starter-owner@example.com", "Owner", "hash")
            .await
            .unwrap();
        let organization = storage.create_organization(&owner.id, "Team").await.unwrap();
        let setup = |folders: Vec<(&str, Vec<&str>)>| StarterSetup {
            reference: WorkspaceTemplateRef {
                id: "operations".to_owned(),
                version: 2,
                overrides: json!(null),
            },
            template_name: "Operations and incidents".to_owned(),
            folders: folders
                .into_iter()
                .map(|(name, children)| (name.to_owned(), children.into_iter().map(str::to_owned).collect()))
                .collect(),
        };

        // The template's folders exist, nested as listed, with the choice saved and the feed saying where it came from.
        let from_template = setup(vec![("Runbooks", vec![]), ("Incidents", vec!["2026", "Postmortems"])]);
        let created = storage
            .create_shared_workspace_from(&owner.id, &organization.id, "Ops", Some(&from_template))
            .await
            .unwrap();
        let id = created.workspace.id.clone();
        let folders = storage.list_folders(&id).await.unwrap();
        let incidents = folders.iter().find(|folder| folder.name == "Incidents").unwrap();
        assert_eq!(folders.len(), 4);
        assert!(folders
            .iter()
            .find(|folder| folder.name == "Runbooks")
            .unwrap()
            .parent_id
            .is_none());
        assert!(incidents.parent_id.is_none());
        let mut below: Vec<&str> = folders
            .iter()
            .filter(|folder| folder.parent_id.as_deref() == Some(incidents.id.as_str()))
            .map(|folder| folder.name.as_str())
            .collect();
        below.sort();
        assert_eq!(below, ["2026", "Postmortems"]);
        assert_eq!(
            storage.workspace_template_ref(&id).await.unwrap(),
            Some(from_template.reference.clone())
        );
        assert_eq!(created.workspace.settings["template"]["id"], json!("operations"));
        let activity = storage.list_workspace_activity(&id, 10).await.unwrap();
        assert!(
            activity
                .iter()
                .any(|event| event.summary == "Created workspace Ops from the Operations and incidents template."),
            "{activity:?}"
        );

        // Without a template there are no folders and no choice, as before.
        let plain = storage
            .create_shared_workspace(&owner.id, &organization.id, "Plain")
            .await
            .unwrap();
        assert!(storage.list_folders(&plain.workspace.id).await.unwrap().is_empty());
        assert_eq!(storage.workspace_template_ref(&plain.workspace.id).await.unwrap(), None);
        assert_eq!(plain.workspace.settings, json!({}));
        let empty_template = setup(vec![]);
        let bare = storage
            .create_shared_workspace_from(&owner.id, &organization.id, "Bare", Some(&empty_template))
            .await
            .unwrap();
        assert!(storage.list_folders(&bare.workspace.id).await.unwrap().is_empty());
        assert!(storage
            .workspace_template_ref(&bare.workspace.id)
            .await
            .unwrap()
            .is_some());

        // A folder that cannot be made leaves no workspace behind: a repeated name, a slash.
        let before = storage.list_workspaces().await.unwrap().len();
        for broken in [
            setup(vec![("Same", vec![]), ("same", vec![])]),
            setup(vec![("Fine", vec!["Kid", "kid"])]),
            setup(vec![("Fine", vec![]), ("a/b", vec![])]),
        ] {
            assert!(storage
                .create_shared_workspace_from(&owner.id, &organization.id, "Broken", Some(&broken))
                .await
                .is_err());
        }
        assert_eq!(storage.list_workspaces().await.unwrap().len(), before);
    }
}

#[tokio::test]
async fn the_times_files_were_last_changed_are_read_for_the_files_asked_about_only() {
    let (storage, data_dir) = temp_storage("updated-times").await;
    let workspace = storage.create_workspace("Times").await.unwrap();
    let other = storage.create_workspace("Other").await.unwrap();
    let source = storage
        .create_or_get_source(&workspace.id, SourceType::Folder, "fixture", Some("fixture"))
        .await
        .unwrap();
    let other_source = storage
        .create_or_get_source(&other.id, SourceType::Folder, "fixture", Some("fixture"))
        .await
        .unwrap();
    let mut ids = Vec::new();
    for (workspace_id, source_id, path) in [
        (&workspace.id, &source.id, "a.md"),
        (&workspace.id, &source.id, "b.md"),
        (&other.id, &other_source.id, "c.md"),
    ] {
        let bytes = path.as_bytes();
        let content_hash = StorageEngine::content_hash(bytes);
        storage.store_blob(&content_hash, bytes, None).await.unwrap();
        let artifact = storage
            .store_artifact(NewArtifact {
                workspace_id: workspace_id.clone(),
                source_id: source_id.clone(),
                artifact_type: ArtifactType::MarkdownDoc,
                title: path.to_owned(),
                path: path.to_owned(),
                content_hash,
                mime_type: None,
                language: None,
                size_bytes: bytes.len() as i64,
                metadata: json!({}),
            })
            .await
            .unwrap()
            .artifact;
        ids.push(artifact);
    }
    let asked = vec![ids[0].id.clone(), ids[2].id.clone(), "no-such-file".to_owned()];
    let times = storage.artifact_updated_times(&workspace.id, &asked).await.unwrap();
    // The file asked about is there with its time; the other workspace's file and the missing one are not.
    assert_eq!(times.len(), 1);
    assert_eq!(times[&ids[0].id], ids[0].updated_at);
    assert!(storage
        .artifact_updated_times(&workspace.id, &[])
        .await
        .unwrap()
        .is_empty());
    assert_eq!(
        storage
            .artifact_updated_times(&workspace.id, &[ids[1].id.clone()])
            .await
            .unwrap()
            .len(),
        1
    );

    storage.db.close().await;
    drop(storage);
    let _ = std::fs::remove_dir_all(data_dir);
}

#[tokio::test]
async fn the_time_a_file_was_last_marked_verified_is_read_for_verified_files_only() {
    use repomemo_domain::ArtifactType;
    let (storage, data_dir) = temp_storage("verified-times").await;
    let workspace = storage.create_workspace("Verified").await.unwrap();
    let source = storage
        .create_or_get_source(&workspace.id, SourceType::Folder, "fixture", Some("fixture"))
        .await
        .unwrap();
    let mut ids = Vec::new();
    for path in ["checked.md", "plain.md"] {
        let bytes = path.as_bytes();
        let content_hash = StorageEngine::content_hash(bytes);
        storage.store_blob(&content_hash, bytes, None).await.unwrap();
        let artifact = storage
            .store_artifact(NewArtifact {
                workspace_id: workspace.id.clone(),
                source_id: source.id.clone(),
                artifact_type: ArtifactType::MarkdownDoc,
                title: path.to_owned(),
                path: path.to_owned(),
                content_hash,
                mime_type: None,
                language: None,
                size_bytes: bytes.len() as i64,
                metadata: json!({}),
            })
            .await
            .unwrap()
            .artifact;
        ids.push(artifact.id);
    }
    assert!(storage.verified_times(&workspace.id).await.unwrap().is_empty());
    let reviewer = storage
        .create_user("verifier@example.com", "Verifier", "hash")
        .await
        .unwrap();
    storage
        .save_artifact_lifecycle(
            &ids[0],
            &reviewer.id,
            crate::SaveArtifactLifecycle {
                status: "verified".to_owned(),
                owner_user_id: None,
                review_note: "Checked.".to_owned(),
                superseded_by_artifact_id: None,
            },
        )
        .await
        .unwrap();
    let times = storage.verified_times(&workspace.id).await.unwrap();
    assert_eq!(times.len(), 1);
    assert!(times.contains_key(&ids[0]) && !times.contains_key(&ids[1]));
    assert!(chrono::DateTime::parse_from_rfc3339(&times[&ids[0]]).is_ok());

    storage.db.close().await;
    drop(storage);
    let _ = std::fs::remove_dir_all(data_dir);
}

#[tokio::test]
async fn vector_search_uses_the_index_and_agrees_with_a_scan() {
    let (storage, data_dir) = temp_storage("vectors").await;
    let workspace = storage.create_workspace("Vectors").await.unwrap();
    let source = storage
        .create_or_get_source(&workspace.id, SourceType::Folder, "fixture", Some("fixture"))
        .await
        .unwrap();
    let bytes = b"vectors";
    let content_hash = StorageEngine::content_hash(bytes);
    storage
        .store_blob(&content_hash, bytes, Some("text/markdown"))
        .await
        .unwrap();
    let artifact = storage
        .store_artifact(NewArtifact {
            workspace_id: workspace.id.clone(),
            source_id: source.id,
            artifact_type: ArtifactType::MarkdownDoc,
            title: "Vectors".to_owned(),
            path: "vectors.md".to_owned(),
            content_hash,
            mime_type: Some("text/markdown".to_owned()),
            language: Some("Markdown".to_owned()),
            size_bytes: bytes.len() as i64,
            metadata: json!({}),
        })
        .await
        .unwrap()
        .artifact;
    let chunk = |index: i64, text: &str| Chunk {
        id: String::new(),
        artifact_id: artifact.id.clone(),
        workspace_id: workspace.id.clone(),
        chunk_index: index,
        text: text.to_owned(),
        token_count: Some(1),
        start_line: Some(index + 1),
        end_line: Some(index + 1),
        heading_path: None,
        content_hash: StorageEngine::content_hash(text.as_bytes()),
        embedding_status: "not_configured".to_owned(),
        metadata: json!({}),
    };
    storage
        .replace_artifact_index(
            &artifact.id,
            vec![
                chunk(0, "east"),
                chunk(1, "north"),
                chunk(2, "north east"),
                chunk(3, "west"),
            ],
            Vec::new(),
            1,
        )
        .await
        .unwrap();
    let chunks = storage.list_chunks_for_artifact(&artifact.id).await.unwrap();
    let id_of = |text: &str| chunks.iter().find(|chunk| chunk.text == text).unwrap().id.clone();
    // Every write to a file's passages or vectors moves its number in the journal
    // that derived results (the knowledge map, health) compare against.
    let after_indexing = storage.vector_stamps(&workspace.id).of(&artifact.id);
    assert!(after_indexing > 0, "indexing is journalled");
    storage
        .upsert_embeddings(
            &workspace.id,
            "m",
            vec![
                (id_of("east"), vec![1.0, 0.0]),
                (id_of("north"), vec![0.0, 1.0]),
                (id_of("north east"), vec![1.0, 1.0]),
            ],
        )
        .await
        .unwrap();
    let after_embedding = storage.vector_stamps(&workspace.id).of(&artifact.id);
    assert!(after_embedding > after_indexing, "embedding is journalled");
    assert_eq!(storage.vector_stamps("another").of(&artifact.id), 0, "per workspace");
    let counts = storage
        .chunk_counts_for_artifacts(Some("m"), std::slice::from_ref(&artifact.id))
        .await
        .unwrap();
    assert_eq!(counts[&artifact.id], (4, 3), "four passages, three with a vector");
    let centroids = storage
        .artifact_embedding_centroids_for("m", std::slice::from_ref(&artifact.id))
        .await
        .unwrap();
    let everywhere = storage.artifact_embedding_centroids(&workspace.id, "m").await.unwrap();
    assert_eq!(
        centroids, everywhere,
        "reading one file is reading the workspace, for that file"
    );

    let request = SearchRequest {
        workspace_id: workspace.id.clone(),
        limit: Some(2),
        ..Default::default()
    };
    let query = [1.0_f32, 0.1];
    let indexed = storage.search_chunks_by_embedding(&request, "m", &query).await.unwrap();
    let scanned = storage
        .scan_chunks_by_embedding(&request, &[], "m", &query)
        .await
        .unwrap();
    assert_eq!(indexed.len(), 2);
    assert_eq!(indexed[0].chunk_id, id_of("east"));
    assert_eq!(indexed[1].chunk_id, id_of("north east"));
    assert_eq!(
        indexed.iter().map(|result| &result.chunk_id).collect::<Vec<_>>(),
        scanned
            .iter()
            .take(2)
            .map(|result| &result.chunk_id)
            .collect::<Vec<_>>()
    );
    assert!((indexed[0].score - scanned[0].score).abs() < 1e-4);
    assert_eq!(storage.vector_index_usage().1, 1, "the workspace has an index now");

    // A vector written after the index was built is found without a rebuild.
    storage
        .upsert_embeddings(&workspace.id, "m", vec![(id_of("west"), vec![1.0, 0.12])])
        .await
        .unwrap();
    let after = storage.search_chunks_by_embedding(&request, "m", &query).await.unwrap();
    assert_eq!(after[0].chunk_id, id_of("west"));

    // Another model has no vectors here.
    assert!(storage
        .search_chunks_by_embedding(&request, "other", &query)
        .await
        .unwrap()
        .is_empty());

    // Clearing a workspace's vectors is journalled for every file, and the
    // search index forgets them.
    let before_clear = storage.vector_stamps(&workspace.id).of(&artifact.id);
    assert!(storage.clear_workspace_embeddings(&workspace.id).await.unwrap() >= 4);
    assert!(storage.vector_stamps(&workspace.id).of(&artifact.id) > before_clear);
    assert!(storage
        .search_chunks_by_embedding(&request, "m", &query)
        .await
        .unwrap()
        .is_empty());
    assert_eq!(storage.embedding_count(&workspace.id).await.unwrap(), 0);

    storage.db.close().await;
    drop(storage);
    let _ = std::fs::remove_dir_all(data_dir);
}

#[tokio::test]
async fn mail_settings_keep_the_password_sealed_and_the_outbox_retries_then_gives_up() {
    let (storage, data_dir) = temp_storage("mail").await;
    assert!(storage.mail_settings().await.unwrap().is_none());
    storage
        .save_mail_settings(
            crate::MailSettingsUpdate {
                enabled: true,
                host: "smtp.example.com".to_owned(),
                port: 587,
                security: "starttls".to_owned(),
                username: "memo".to_owned(),
                password: Some("smtp-password-1".to_owned()),
                from_address: "memo@example.com".to_owned(),
                from_name: "RepoMemo".to_owned(),
            },
            None,
        )
        .await
        .unwrap();
    let raw = storage
        .db
        .write("SELECT password_sealed FROM mail_settings WHERE id = 1")
        .scalar::<Option<String>>()
        .await
        .unwrap()
        .unwrap();
    assert!(crate::secrets::SecretBox::is_sealed(&raw) && !raw.contains("smtp-password-1"));
    let stored = storage.mail_settings().await.unwrap().unwrap();
    assert_eq!(stored.password.as_deref(), Some("smtp-password-1"));
    let view = storage.mail_settings_view().await.unwrap();
    assert!(view.configured && view.password_set);
    assert!(!format!("{view:?}").contains("smtp-password-1"));

    // The outbox: claimed once, retried later, then given up on with the body dropped.
    let entry = storage
        .enqueue_mail("ada@example.com", "Hello", "Body with a one-time link", "test")
        .await
        .unwrap();
    assert_eq!(entry.status, "queued");
    let claimed = storage.claim_due_mail(10).await.unwrap();
    assert_eq!(claimed.len(), 1);
    assert_eq!(claimed[0].body, "Body with a one-time link");
    assert!(
        storage.claim_due_mail(10).await.unwrap().is_empty(),
        "a claimed message is not claimed twice"
    );
    let later = (chrono::Utc::now() + chrono::Duration::hours(1)).to_rfc3339();
    storage.retry_mail_later(&entry.id, "busy", &later).await.unwrap();
    assert!(storage.claim_due_mail(10).await.unwrap().is_empty(), "not due yet");
    let retried = storage.mail_entry(&entry.id).await.unwrap();
    assert_eq!((retried.status.as_str(), retried.attempts), ("queued", 1));
    storage.mark_mail_failed(&entry.id, "gave up").await.unwrap();
    let body = storage
        .db
        .write("SELECT body FROM mail_outbox WHERE id = ?1")
        .bind(&entry.id)
        .scalar::<String>()
        .await
        .unwrap();
    assert!(body.is_empty(), "a message that is finished keeps no body");
    let counts = storage.mail_outbox_counts().await.unwrap();
    assert_eq!((counts.queued, counts.failed_last_day), (0, 1));

    storage.db.close().await;
    drop(storage);
    let _ = std::fs::remove_dir_all(data_dir);
}

/// Timings on a large workspace (roadmap V0.1.74 targets). Slow, so it only
/// runs on request:
/// `cargo test -p repomemo-storage --release performance_at_scale -- --ignored --nocapture`
/// `REPOMEMO_PERF_PASSAGES` sets the size (default 50,000).
#[tokio::test]
#[ignore = "a performance run, not a check"]
async fn performance_at_scale() {
    use std::time::Instant;
    let passages: usize = std::env::var("REPOMEMO_PERF_PASSAGES")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(50_000);
    let per_file = 100;
    let dims = 384;
    let (storage, data_dir) = temp_storage("scale").await;
    let workspace = storage.create_workspace("Scale").await.unwrap();
    let source = storage
        .create_or_get_source(&workspace.id, SourceType::Folder, "fixture", Some("fixture"))
        .await
        .unwrap();

    let started = Instant::now();
    let mut seed = 0x2545_f491_u64;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % 10_000) as f32 / 10_000.0 - 0.5
    };
    let mut batch: Vec<(String, Vec<f32>)> = Vec::new();
    for file in 0..passages.div_ceil(per_file) {
        let bytes = format!("file {file}").into_bytes();
        let content_hash = StorageEngine::content_hash(&bytes);
        storage
            .store_blob(&content_hash, &bytes, Some("text/markdown"))
            .await
            .unwrap();
        let artifact = storage
            .store_artifact(NewArtifact {
                workspace_id: workspace.id.clone(),
                source_id: source.id.clone(),
                artifact_type: ArtifactType::MarkdownDoc,
                title: format!("Document {file}"),
                path: format!("docs/{file}.md"),
                content_hash,
                mime_type: Some("text/markdown".to_owned()),
                language: Some("Markdown".to_owned()),
                size_bytes: bytes.len() as i64,
                metadata: json!({}),
            })
            .await
            .unwrap()
            .artifact;
        let count = per_file.min(passages - file * per_file);
        let chunks = (0..count)
            .map(|index| {
                let text = format!(
                    "passage {index} of document {file} covers topic{} and release",
                    (file + index) % 97
                );
                Chunk {
                    id: String::new(),
                    artifact_id: artifact.id.clone(),
                    workspace_id: workspace.id.clone(),
                    chunk_index: index as i64,
                    token_count: Some(12),
                    start_line: Some(index as i64 + 1),
                    end_line: Some(index as i64 + 1),
                    heading_path: None,
                    content_hash: StorageEngine::content_hash(text.as_bytes()),
                    embedding_status: "not_configured".to_owned(),
                    metadata: json!({}),
                    text,
                }
            })
            .collect();
        storage
            .replace_artifact_index(&artifact.id, chunks, Vec::new(), 1)
            .await
            .unwrap();
        for chunk in storage.list_chunks_for_artifact(&artifact.id).await.unwrap() {
            batch.push((chunk.id, (0..dims).map(|_| next()).collect()));
        }
        if batch.len() >= 2_000 {
            storage
                .upsert_embeddings(&workspace.id, "perf", std::mem::take(&mut batch))
                .await
                .unwrap();
        }
    }
    if !batch.is_empty() {
        storage.upsert_embeddings(&workspace.id, "perf", batch).await.unwrap();
    }
    println!("built {passages} passages in {:?}", started.elapsed());

    let percentile = |mut samples: Vec<u128>| {
        samples.sort_unstable();
        samples[(samples.len() * 95 / 100).min(samples.len() - 1)]
    };
    let request = SearchRequest {
        workspace_id: workspace.id.clone(),
        query: "release".to_owned(),
        limit: Some(12),
        ..Default::default()
    };
    let query: Vec<f32> = (0..dims).map(|index| ((index * 31 % 17) as f32) - 8.0).collect();

    let first = Instant::now();
    storage
        .search_chunks_by_embedding(&request, "perf", &query)
        .await
        .unwrap();
    println!("vector search, first (builds the index): {:?}", first.elapsed());
    let mut samples = Vec::new();
    for _ in 0..20 {
        let started = Instant::now();
        let found = storage
            .search_chunks_by_embedding(&request, "perf", &query)
            .await
            .unwrap();
        samples.push(started.elapsed().as_millis());
        assert_eq!(found.len(), 12);
    }
    println!(
        "vector search p95: {} ms (target 300 ms with keyword search)",
        percentile(samples)
    );

    let mut samples = Vec::new();
    for _ in 0..20 {
        let started = Instant::now();
        storage.search_chunks(&request, "\"release\"*").await.unwrap();
        samples.push(started.elapsed().as_millis());
    }
    println!("keyword search p95: {} ms", percentile(samples));

    let mut samples = Vec::new();
    for _ in 0..20 {
        let started = Instant::now();
        storage
            .workspace_artifact_stats(&workspace.id, "2000-01-01")
            .await
            .unwrap();
        storage.workspace_overview(&workspace.id).await.unwrap();
        samples.push(started.elapsed().as_millis());
    }
    println!("figures (artifact stats and overview) p95: {} ms", percentile(samples));

    let started = Instant::now();
    storage.workspace_content_version(&workspace.id).await.unwrap();
    println!("content version: {:?}", started.elapsed());
    let started = Instant::now();
    let (page, total) = storage
        .query_artifacts(&super::ArtifactQuery {
            workspace_id: workspace.id.clone(),
            text: "document 1".to_owned(),
            limit: Some(50),
            ..Default::default()
        })
        .await
        .unwrap();
    println!("artifact query: {:?} ({} of {total})", started.elapsed(), page.len());

    // A page of the file list in a workspace of many files (V0.2.154, target under 100 ms at
    // 100,000 files). The files are bare rows made in one statement; `REPOMEMO_PERF_LISTED_FILES`
    // sets how many (default 100,000).
    let listed: usize = std::env::var("REPOMEMO_PERF_LISTED_FILES")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(100_000);
    let seed_id: String = storage
        .db
        .write("SELECT id FROM artifacts WHERE workspace_id = ?1 LIMIT 1")
        .bind(&workspace.id)
        .scalar()
        .await
        .unwrap();
    storage
        .db
        .write(
            r#"
        WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < ?2)
        INSERT INTO artifacts (id, workspace_id, source_id, type, title, path, content_hash, mime_type, language,
                               size_bytes, created_at, updated_at, indexed_at, metadata_json)
        SELECT 'listed-' || n.i, a.workspace_id, a.source_id, a.type, 'Listed ' || n.i, 'listed/' || n.i || '.md',
               a.content_hash, a.mime_type, a.language, a.size_bytes, a.created_at,
               '2020-' || (n.i % 3 + 10) || '-' || (n.i % 19 + 10) || 'T00:00:00+00:00', NULL, '{}'
        FROM n, artifacts a WHERE a.id = ?1
        "#,
        )
        .bind(&seed_id)
        .bind(listed as i64)
        .execute()
        .await
        .unwrap();
    let mut samples = Vec::new();
    for _ in 0..20 {
        let started = Instant::now();
        let (page, total) = storage.list_artifacts_page(&workspace.id, 50, 0).await.unwrap();
        let ids: Vec<String> = page.iter().map(|artifact| artifact.id.clone()).collect();
        storage.artifact_folder_ids_for(&ids).await.unwrap();
        storage.repo_artifact_sources_for(&ids).await.unwrap();
        samples.push(started.elapsed().as_millis());
        assert_eq!(page.len(), 50);
        assert!(total >= listed as i64);
    }
    println!(
        "file list, a page of 50 among {listed}+ files, p95: {} ms (target 100 ms)",
        percentile(samples)
    );
    let started = Instant::now();
    let (page, total) = storage.list_artifacts_page(&workspace.id, 50, 50_000).await.unwrap();
    println!(
        "file list, a page at offset 50,000: {:?} ({} of {total})",
        started.elapsed(),
        page.len()
    );

    storage.db.close().await;
    drop(storage);
    let _ = std::fs::remove_dir_all(data_dir);
}

/// Environments written by older versions open in place. The schemas of
/// V0.1.40 (migration 13), V0.1.52 (17) and V0.1.65 (23) are rebuilt from the
/// migration files up to that number, filled with data the way those versions
/// stored it, and then opened by the current engine.
// SQLite only: no release has made a PostgreSQL database yet.
#[tokio::test]
async fn environments_from_older_versions_upgrade_in_place() {
    use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
    let migrations = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("migrations");
    for (version, last_migration) in [("0.1.40", 13), ("0.1.52", 17), ("0.1.65", 23)] {
        let data_dir = std::env::temp_dir().join(format!("repomemo-upgrade-{version}-{}", uuid::Uuid::new_v4()));
        let old_schema = data_dir.join("old-migrations");
        std::fs::create_dir_all(&old_schema).unwrap();
        for entry in std::fs::read_dir(&migrations).unwrap().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let number = name.split('_').next().and_then(|digits| digits.parse::<u32>().ok());
            if number.is_some_and(|number| number <= last_migration) {
                std::fs::copy(entry.path(), old_schema.join(&name)).unwrap();
            }
        }
        let options = SqliteConnectOptions::new()
            .filename(data_dir.join("repomemo.sqlite"))
            .create_if_missing(true)
            .foreign_keys(true);
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(options)
            .await
            .unwrap();
        sqlx::migrate::Migrator::new(old_schema.as_path())
            .await
            .unwrap()
            .run(&pool)
            .await
            .unwrap();
        let hash = StorageEngine::content_hash(version.as_bytes());
        for statement in [
            "INSERT INTO workspaces (id, name, created_at, updated_at) VALUES ('w1', 'Old workspace', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            "INSERT INTO sources (id, workspace_id, type, name, created_at, updated_at) VALUES ('s1', 'w1', 'folder', 'docs', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            "INSERT INTO artifacts (id, workspace_id, source_id, type, title, path, content_hash, size_bytes, created_at, updated_at) VALUES ('a1', 'w1', 's1', 'markdown_doc', 'Runbook', 'runbook.md', ?1, 10, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            "INSERT INTO chunks (id, artifact_id, workspace_id, chunk_index, text, content_hash) VALUES ('c1', 'a1', 'w1', 0, 'Restart the ingestion worker after a deploy', 'h1')",
        ] {
            if statement.contains("INTO artifacts") {
                sqlx::query("INSERT INTO blobs (hash, storage_uri, size_bytes, created_at) VALUES (?1, 'blobs/x', 10, '2026-01-01T00:00:00Z')")
                    .bind(&hash)
                    .execute(&pool)
                    .await
                    .unwrap();
            }
            let query = sqlx::query(statement);
            let query = if statement.contains("?1") { query.bind(&hash) } else { query };
            query.execute(&pool).await.unwrap_or_else(|error| panic!("{version}: {statement}: {error}"));
        }
        pool.close().await;

        // The current engine migrates the rest and serves the old data.
        let storage = StorageEngine::open(StorageConfig::new(data_dir.clone()))
            .await
            .unwrap_or_else(|error| {
                panic!("{version} did not upgrade: {error:#}");
            });
        let workspaces = storage.list_workspaces().await.unwrap();
        assert_eq!(workspaces.len(), 1, "{version}");
        let artifacts = storage.list_artifacts("w1").await.unwrap();
        assert_eq!(artifacts.len(), 1, "{version}");
        assert_eq!(artifacts[0].title, "Runbook");
        let found = storage
            .search_chunks(
                &SearchRequest {
                    workspace_id: "w1".to_owned(),
                    query: "ingestion".to_owned(),
                    limit: Some(5),
                    ..Default::default()
                },
                "\"ingestion\"*",
            )
            .await
            .unwrap();
        assert_eq!(found.len(), 1, "{version}: full-text search follows the upgrade");
        let integrity: String = storage.db.write("PRAGMA integrity_check").scalar().await.unwrap();
        assert_eq!(integrity, "ok", "{version}");
        let broken: Vec<_> = storage.db.write("PRAGMA foreign_key_check").fetch_all().await.unwrap();
        assert!(broken.is_empty(), "{version}: foreign keys hold after the upgrade");
        storage.db.close().await;
        drop(storage);
        let _ = std::fs::remove_dir_all(data_dir);
    }
}

#[tokio::test]
async fn earlier_versions_are_kept_and_their_blobs_survive_collection() {
    let (storage, data_dir) = temp_storage("versions").await;
    let workspace = storage.create_workspace("Versions").await.unwrap();
    let source = storage
        .create_or_get_source(&workspace.id, SourceType::Upload, "Uploads", None)
        .await
        .unwrap();
    let first = b"first text";
    let first_hash = StorageEngine::content_hash(first);
    storage
        .store_blob(&first_hash, first, Some("text/plain"))
        .await
        .unwrap();
    let artifact = storage
        .store_artifact(NewArtifact {
            workspace_id: workspace.id.clone(),
            source_id: source.id.clone(),
            artifact_type: ArtifactType::File,
            title: "notes".to_owned(),
            path: "notes.txt".to_owned(),
            content_hash: first_hash.clone(),
            mime_type: Some("text/plain".to_owned()),
            language: None,
            size_bytes: first.len() as i64,
            metadata: json!({}),
        })
        .await
        .unwrap()
        .artifact;
    let user = storage
        .create_user("versions@example.com", "Versions", "hash")
        .await
        .unwrap();

    // Never replaced: one version, the current one.
    let alone = storage.list_artifact_versions(&artifact.id).await.unwrap();
    assert_eq!(alone.len(), 1);
    assert!(alone[0].is_current && alone[0].version == 1 && alone[0].uploaded_by.is_none());

    let mut hashes = vec![first_hash.clone()];
    for text in ["second text", "third text, longer"] {
        let hash = StorageEngine::content_hash(text.as_bytes());
        storage
            .store_blob(&hash, text.as_bytes(), Some("text/plain"))
            .await
            .unwrap();
        storage
            .replace_artifact_content(
                &artifact.id,
                &hash,
                text.len() as i64,
                Some("text/plain"),
                Some(&user.id),
            )
            .await
            .unwrap();
        hashes.push(hash);
    }
    // The same content again is refused and leaves no version behind.
    assert!(storage
        .replace_artifact_content(&artifact.id, &hashes[2], 1, None, Some(&user.id))
        .await
        .is_err());

    let versions = storage.list_artifact_versions(&artifact.id).await.unwrap();
    assert_eq!(
        versions.iter().map(|version| version.version).collect::<Vec<_>>(),
        [3, 2, 1]
    );
    assert_eq!(
        versions
            .iter()
            .map(|version| version.content_hash.clone())
            .collect::<Vec<_>>(),
        [hashes[2].clone(), hashes[1].clone(), hashes[0].clone()]
    );
    assert!(versions[0].is_current && !versions[1].is_current && versions[0].replaced_at.is_none());
    // Version 1 has no recorded author; the others were uploaded by the user.
    assert_eq!(versions[2].uploaded_by, None);
    assert_eq!(versions[1].uploaded_by.as_deref(), Some("Versions"));
    assert_eq!(versions[0].uploaded_by.as_deref(), Some("Versions"));
    assert_eq!(versions[0].created_at, versions[1].replaced_at.clone().unwrap());

    // Earlier content is not unreferenced: collecting leaves every blob.
    let collected = storage
        .collect_orphan_blobs(chrono::Duration::seconds(-1), 100)
        .await
        .unwrap();
    assert!(collected.removed.is_empty(), "{:?}", collected.removed);
    assert_eq!(storage.read_blob(&hashes[0]).await.unwrap(), first);

    // They count in what the workspace holds, until the file goes.
    assert_eq!(
        storage.workspace_stored_bytes(&workspace.id).await.unwrap(),
        (first.len() + "second text".len() + "third text, longer".len()) as i64
    );

    // Restoring version 2 of three makes a fourth with its content; the history keeps all four (V0.3.8).
    let restored = storage
        .restore_artifact_version(&artifact.id, 2, Some(&user.id))
        .await
        .unwrap();
    assert_eq!(restored.content_hash, hashes[1]);
    let versions = storage.list_artifact_versions(&artifact.id).await.unwrap();
    assert_eq!(
        versions.iter().map(|version| version.version).collect::<Vec<_>>(),
        [4, 3, 2, 1]
    );
    assert_eq!(versions[0].content_hash, hashes[1]);
    assert_eq!(versions[1].content_hash, hashes[2], "the version it replaced is kept");
    assert!(versions[0].is_current && !versions[1].is_current);
    assert_eq!(versions[0].uploaded_by.as_deref(), Some("Versions"));
    // The current version is not restored over itself, and an unknown one is not found.
    assert!(storage.restore_artifact_version(&artifact.id, 4, None).await.is_err());
    assert!(storage.restore_artifact_version(&artifact.id, 9, None).await.is_err());
    assert_eq!(storage.list_artifact_versions(&artifact.id).await.unwrap().len(), 4);
    // The restored content counts again in what the workspace holds, and no blob is lost.
    assert_eq!(
        storage.workspace_stored_bytes(&workspace.id).await.unwrap(),
        (first.len() + 2 * "second text".len() + "third text, longer".len()) as i64
    );
    let collected = storage
        .collect_orphan_blobs(chrono::Duration::seconds(-1), 100)
        .await
        .unwrap();
    assert!(collected.removed.is_empty(), "{:?}", collected.removed);

    // Deleting the file and its place in the trash lets them go.
    storage.delete_artifact(&artifact.id).await.unwrap();
    let item = storage.list_trash(&workspace.id).await.unwrap().remove(0);
    storage.purge_trash_item(&workspace.id, &item.id).await.unwrap();
    let collected = storage
        .collect_orphan_blobs(chrono::Duration::seconds(-1), 100)
        .await
        .unwrap();
    assert_eq!(collected.removed.len(), 3);

    storage.db.close().await;
    drop(storage);
    let _ = std::fs::remove_dir_all(data_dir);
}

/// The last migrations of V0.9.176 (the release before 0.11; there was no 0.10) and of V0.11.113.
const V0_9_176_LAST_MIGRATION: i64 = 110;
const V0_11_113_LAST_MIGRATION: i64 = 114;

/// An environment as an earlier release left it: for each step, the migrations up to that release's last and then the rows
/// it wrote. Then opened by the current code, which runs the rest.
async fn upgraded_from(steps: &[(i64, &'static str)]) -> (std::path::PathBuf, StorageEngine) {
    use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};

    let data_dir = std::env::temp_dir().join(format!(
        "repomemo-upgrade-test-{}",
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
    ));
    std::fs::create_dir_all(&data_dir).unwrap();
    let options = SqliteConnectOptions::new()
        .filename(data_dir.join("repomemo.sqlite"))
        .create_if_missing(true)
        .foreign_keys(true)
        .journal_mode(SqliteJournalMode::Wal);
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await
        .unwrap();
    for (last, rows) in steps {
        let mut released = sqlx::migrate::Migrator::DEFAULT;
        released.migrations = std::borrow::Cow::Owned(
            super::MIGRATOR
                .migrations
                .iter()
                .filter(|migration| migration.version <= *last)
                .cloned()
                .collect(),
        );
        released.run(&pool).await.unwrap();
        sqlx::raw_sql(*rows).execute(&pool).await.unwrap();
    }
    pool.close().await;
    let storage = StorageEngine::open(StorageConfig::new(&data_dir)).await.unwrap();
    (data_dir, storage)
}

/// V0.11.270: a database saved by 0.9.176, and one saved by 0.11.113, open and keep what they held.
// SQLite only: no release has made a PostgreSQL database yet.
#[tokio::test]
async fn databases_of_0_9_176_and_of_0_11_113_upgrade_and_keep_their_data() {
    const V0_2_0: &str = include_str!("../tests/fixtures/v0.2.0-seed.sql");
    const V0_9: &str = include_str!("../tests/fixtures/v0.9.176-seed.sql");
    const V0_11: &str = include_str!("../tests/fixtures/v0.11.113-seed.sql");
    let nine = [(V0_2_0_LAST_MIGRATION, V0_2_0), (V0_9_176_LAST_MIGRATION, V0_9)];
    let eleven = [nine[0], nine[1], (V0_11_113_LAST_MIGRATION, V0_11)];

    for steps in [&nine[..], &eleven[..]] {
        let (data_dir, storage) = upgraded_from(steps).await;
        let data = storage.export_workspace_data("w-atlas").await.unwrap();
        assert_eq!(data.artifacts.len(), 2);
        assert_eq!(data.memory_cards.len(), 1);
        assert_eq!(data.tasks.len(), 1);
        assert_eq!(data.comments.len(), 1);
        let (projects, labels, calls): (i64, i64, i64) = sqlx::query_as(
            "SELECT (SELECT COUNT(*) FROM workspace_projects), (SELECT COUNT(*) FROM task_labels), (SELECT SUM(calls) FROM ai_usage_daily)",
        )
        .fetch_one(storage.db.reader())
        .await
        .unwrap();
        assert_eq!((projects, labels, calls), (1, 1, 4));
        let (applied,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM _sqlx_migrations WHERE success = 1")
            .fetch_one(storage.db.reader())
            .await
            .unwrap();
        assert_eq!(applied as usize, super::MIGRATOR.migrations.len());
        storage.close().await;
        let _ = std::fs::remove_dir_all(data_dir);
    }
}

/// The last migration of RepoMemo 0.2.0 (the tag `RM-V0.2.0`). Every release after it only adds migrations.
const V0_2_0_LAST_MIGRATION: i64 = 24;

/// Roadmap R9 (V0.2.53). The environment folder of a server made by 0.2.0 (its schema, the rows it wrote
/// and the files it stored) is opened by the current code, which migrates it in place, and everything in it
/// is still there and still works: the people, the workspace, its files and their text, the memory card
/// with the passage and the file it cites, the task, the comment, the lifecycle and the system setting.
/// What 0.2.0 wrote is kept in `tests/fixtures/v0.2.0-seed.sql`; the migrations are the ones of the code
/// itself, cut at 0.2.0 (`scripts/check-migrations.mjs` keeps a released migration from being edited).
// SQLite only: no release has made a PostgreSQL database yet.
#[tokio::test]
async fn an_environment_made_by_v0_2_0_upgrades_in_place_and_keeps_its_data() {
    use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};

    const REFUNDS: &[u8] = b"Refunds are issued within fourteen days of purchase.";
    const SHIPPING: &[u8] = b"Parcels leave the warehouse every weekday.";
    let data_dir = std::env::temp_dir().join(format!(
        "repomemo-upgrade-test-{}",
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
    ));
    std::fs::create_dir_all(&data_dir).unwrap();

    // The environment as 0.2.0 left it: its migrations only, the rows it wrote, the files it stored.
    let options = SqliteConnectOptions::new()
        .filename(data_dir.join("repomemo.sqlite"))
        .create_if_missing(true)
        .foreign_keys(true)
        .journal_mode(SqliteJournalMode::Wal);
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await
        .unwrap();
    let mut released = sqlx::migrate::Migrator::DEFAULT;
    released.migrations = std::borrow::Cow::Owned(
        super::MIGRATOR
            .migrations
            .iter()
            .filter(|migration| migration.version <= V0_2_0_LAST_MIGRATION)
            .cloned()
            .collect(),
    );
    assert_eq!(
        released.migrations.len() as i64,
        V0_2_0_LAST_MIGRATION,
        "no migration is missing or renumbered"
    );
    released.run(&pool).await.unwrap();
    sqlx::raw_sql(include_str!("../tests/fixtures/v0.2.0-seed.sql"))
        .execute(&pool)
        .await
        .unwrap();
    pool.close().await;
    for (bytes, hash) in [
        (
            REFUNDS,
            "25b9033a79705adbe5e5e258fee1e70adab08041373f9b0078fc0b9c3ffbe561",
        ),
        (
            SHIPPING,
            "5eb51d20b9012cdff150b9825024a9ae9514028e20e158524e8e0861020df504",
        ),
    ] {
        assert_eq!(
            StorageEngine::content_hash(bytes),
            hash,
            "the seed names the file it holds"
        );
        let place = data_dir.join("blobs").join(&hash[0..2]).join(&hash[2..4]);
        std::fs::create_dir_all(&place).unwrap();
        std::fs::write(place.join(hash), bytes).unwrap();
    }

    // The current code opens it: the migrations after 0.2.0 run in place.
    let storage = StorageEngine::open(StorageConfig::new(&data_dir)).await.unwrap();
    let (applied, failed): (i64, i64) = sqlx::query_as(
        "SELECT COUNT(*), COALESCE(SUM(CASE WHEN success = 0 THEN 1 ELSE 0 END), 0) FROM _sqlx_migrations",
    )
    .fetch_one(storage.db.reader())
    .await
    .unwrap();
    assert_eq!(applied as usize, super::MIGRATOR.migrations.len());
    assert_eq!(failed, 0);
    assert!(
        applied > V0_2_0_LAST_MIGRATION,
        "the migrations after 0.2.0 were applied"
    );

    // People, organization and workspace.
    let grace = storage
        .find_user_by_email("grace@example.com")
        .await
        .unwrap()
        .expect("an account is kept");
    assert_eq!(grace.display_name, "Grace");
    let workspaces = storage.list_workspaces().await.unwrap();
    assert_eq!(workspaces.len(), 1);
    assert_eq!(workspaces[0].name, "Atlas");

    // The workspace as the current export reads it: every record, with what the new migrations added.
    let data = storage.export_workspace_data("w-atlas").await.unwrap();
    assert_eq!(data.folders.len(), 1);
    assert_eq!(data.artifacts.len(), 2);
    let refunds = data
        .artifacts
        .iter()
        .find(|artifact| artifact.title == "Refund policy")
        .unwrap();
    assert_eq!(refunds.folder_id.as_deref(), Some("f-policies"));
    assert_eq!(data.lifecycle.len(), 1);
    assert_eq!(data.lifecycle[0].status, "verified");
    assert_eq!(data.lifecycle[0].events.len(), 1);
    assert_eq!(data.memory_cards.len(), 1);
    assert_eq!(
        data.memory_cards[0].citations.len(),
        2,
        "the passage and the file it cites"
    );
    assert_eq!(data.omitted_citations, 0);
    assert_eq!(data.tasks.len(), 1);
    assert_eq!(data.tasks[0].checklist.len(), 1);
    assert_eq!(data.comments.len(), 1);
    assert_eq!(data.comments[0].body, "Looks right to me.");

    // The stored files and the text search.
    assert_eq!(storage.read_blob(&refunds.content_hash).await.unwrap(), REFUNDS);
    let request = SearchRequest {
        workspace_id: "w-atlas".to_owned(),
        query: "parcels".to_owned(),
        limit: Some(5),
        ..Default::default()
    };
    let found = storage.search_chunks(&request, "\"parcels\"*").await.unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].title, "Shipping notes");

    // The system setting and a first write after the upgrade.
    let settings = storage.list_system_settings().await.unwrap();
    assert!(settings
        .iter()
        .any(|setting| setting.key == "log_http_level" && setting.value == json!("debug")));
    let added = storage.create_workspace("Added after the upgrade").await.unwrap();
    assert_eq!(storage.list_workspaces().await.unwrap().len(), 2);
    assert!(storage.workspace_exists(&added.id).await.unwrap());

    // And the folder opens again: nothing is migrated twice.
    storage.close().await;
    let again = StorageEngine::open(StorageConfig::new(data_dir.clone())).await.unwrap();
    let (reapplied,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM _sqlx_migrations")
        .fetch_one(again.db.reader())
        .await
        .unwrap();
    assert_eq!(reapplied, applied);
    drop(again);
    let _ = std::fs::remove_dir_all(data_dir);
}

/// S5-4: two tabs that refresh at the same moment present the same cookie. The second must not end the
/// account's sessions; an older rotated token (real reuse) still does.
#[tokio::test]
async fn a_token_rotated_a_moment_ago_is_refused_without_ending_the_sessions_but_older_reuse_ends_them() {
    use crate::RefreshOutcome::{JustRotated, Refused, Rotated};
    let (storage, data_dir) = temp_storage("rotation-grace").await;
    let user = storage.create_user("grace@example.com", "Grace", "hash").await.unwrap();
    let first = storage.create_refresh_token(&user.id, 30).await.unwrap();
    assert_eq!(
        storage.consume_refresh_token(&first).await.unwrap(),
        Rotated(user.id.clone())
    );
    // The cookie the first tab received.
    let second = storage.create_refresh_token(&user.id, 30).await.unwrap();

    // The second tab presents the old cookie a moment later: refused, nothing revoked.
    assert_eq!(storage.consume_refresh_token(&first).await.unwrap(), JustRotated);
    assert_eq!(
        storage.consume_refresh_token(&first).await.unwrap(),
        JustRotated,
        "and again"
    );
    assert_eq!(
        storage.refresh_token_user(&second).await.unwrap().as_deref(),
        Some(user.id.as_str()),
        "the new token still works"
    );

    // Presented long after its rotation, the same token is theft: every session ends.
    storage
        .db
        .write("UPDATE refresh_tokens SET replaced_at = '2000-01-01T00:00:00+00:00' WHERE token_hash = ?1")
        .bind(crate::hash_refresh_token(&first))
        .execute()
        .await
        .unwrap();
    let version_before = storage.user_session_version(&user.id).await.unwrap().unwrap();
    assert_eq!(storage.consume_refresh_token(&first).await.unwrap(), Refused);
    assert_eq!(
        storage.consume_refresh_token(&second).await.unwrap(),
        Refused,
        "reuse ended every session"
    );
    let version_after = storage.user_session_version(&user.id).await.unwrap().unwrap();
    assert_eq!(
        version_after,
        version_before + 1,
        "and every access token issued so far"
    );
    // The same copy presented again signs nobody out a second time.
    assert_eq!(storage.consume_refresh_token(&first).await.unwrap(), Refused);
    assert_eq!(
        storage.user_session_version(&user.id).await.unwrap().unwrap(),
        version_after
    );

    // A token revoked for another reason is reuse at once: signing out, then presenting it again.
    let third = storage.create_refresh_token(&user.id, 30).await.unwrap();
    let fourth = storage.create_refresh_token(&user.id, 30).await.unwrap();
    storage.revoke_refresh_token(&third).await.unwrap();
    assert_eq!(storage.consume_refresh_token(&third).await.unwrap(), Refused);
    assert_eq!(storage.consume_refresh_token(&fourth).await.unwrap(), Refused);

    // An unknown token is just refused.
    assert_eq!(storage.consume_refresh_token("unknown").await.unwrap(), Refused);
    storage.db.close().await;
    drop(storage);
    let _ = std::fs::remove_dir_all(data_dir);
}

/// E13: a new address or name refuses control and text-direction characters; looking an address up stays as
/// lenient as before, so accounts made earlier still sign in.
#[tokio::test]
async fn new_addresses_and_names_refuse_hidden_characters_but_lookups_stay_lenient() {
    let (storage, data_dir) = temp_storage("hidden-characters").await;
    for refused in [
        "ada lovelace@example.com",
        "ada@exam ple.com",
        "ada\n@example.com",
        "ada@example.com\u{0}",
        "ada\u{202E}@example.com",
        "ada\u{2066}@example.com",
        "ada@@example.com",
        "ada@b@example.com",
        "@example.com",
        "ada@",
    ] {
        assert!(
            storage.create_user(refused, "Ada", "hash").await.is_err(),
            "{refused:?} should be refused for a new account"
        );
    }
    let user = storage.create_user("Ada@Example.com ", "Ada", "hash").await.unwrap();
    assert_eq!(user.email.as_deref(), Some("ada@example.com"));
    assert!(
        storage.find_user_by_email(" ADA@example.com").await.unwrap().is_some(),
        "lookups stay lenient"
    );

    assert!(storage
        .change_user_email(&user.id, "ada@lovelace\u{202E}.com")
        .await
        .is_err());
    assert!(storage.update_user_display_name(&user.id, "Ada\u{202E}").await.is_err());
    assert!(storage
        .update_user_display_name(&user.id, "Ada\nLovelace")
        .await
        .is_err());
    assert!(storage.update_user_display_name(&user.id, "Ada Lovelace").await.is_ok());
    assert!(storage.create_organization(&user.id, "Team\u{2067}").await.is_err());
    assert!(storage.create_organization(&user.id, "Engineering").await.is_ok());

    // What is written to a log is the Debug form, which cannot start a line of its own.
    let hostile = "ada@example.com\nINFO forged line";
    assert!(!format!("{hostile:?}").contains('\n'));
    storage.db.close().await;
    drop(storage);
    let _ = std::fs::remove_dir_all(data_dir);
}

#[tokio::test]
async fn a_snoozed_review_item_is_kept_for_its_person_until_its_date() {
    let (storage, data_dir) = temp_storage("review-snoozes").await;
    let workspace = storage.create_workspace("Snoozes").await.unwrap();
    let other = storage.create_workspace("Other").await.unwrap();
    let ada = storage
        .create_user("ada-snooze@example.com", "Ada", "hash")
        .await
        .unwrap();
    let grace = storage
        .create_user("grace-snooze@example.com", "Grace", "hash")
        .await
        .unwrap();
    let soon = (chrono::Utc::now() + chrono::Duration::days(2)).to_rfc3339();
    let later = (chrono::Utc::now() + chrono::Duration::days(9)).to_rfc3339();
    let gone = (chrono::Utc::now() - chrono::Duration::days(1)).to_rfc3339();

    storage
        .snooze_review_item(&ada.id, &workspace.id, "evidence", "file-b", &later)
        .await
        .unwrap();
    storage
        .snooze_review_item(&ada.id, &workspace.id, "memory_card", "card-a", &soon)
        .await
        .unwrap();
    // Her own list only: Grace and the other workspace see nothing.
    let held = storage.review_snoozes(&ada.id, &workspace.id).await.unwrap();
    assert_eq!(
        held.iter()
            .map(|(kind, id, _)| (kind.as_str(), id.as_str()))
            .collect::<Vec<_>>(),
        [("memory_card", "card-a"), ("evidence", "file-b")],
        "the soonest to come back first"
    );
    assert!(storage
        .review_snoozes(&grace.id, &workspace.id)
        .await
        .unwrap()
        .is_empty());
    assert!(storage.review_snoozes(&ada.id, &other.id).await.unwrap().is_empty());

    // Snoozing again moves the date; it does not add a row.
    storage
        .snooze_review_item(&ada.id, &workspace.id, "memory_card", "card-a", &later)
        .await
        .unwrap();
    assert_eq!(storage.review_snoozes(&ada.id, &workspace.id).await.unwrap().len(), 2);

    // A snooze whose date has passed is no longer held, and is cleared when the person snoozes something.
    storage
        .db
        .write("UPDATE review_snoozes SET until = ?1 WHERE item_id = 'file-b'")
        .bind(&gone)
        .execute()
        .await
        .unwrap();
    let held = storage.review_snoozes(&ada.id, &workspace.id).await.unwrap();
    assert_eq!(held.len(), 1, "file-b came back by itself");
    storage
        .snooze_review_item(&ada.id, &workspace.id, "health_finding", "finding-c", &soon)
        .await
        .unwrap();
    let rows: i64 = storage
        .db
        .write("SELECT COUNT(*) FROM review_snoozes WHERE user_id = ?1")
        .bind(&ada.id)
        .scalar()
        .await
        .unwrap();
    assert_eq!(rows, 2, "the expired row was cleared");

    // Bringing an item back is immediate, and an item that is not snoozed is not an error.
    storage
        .unsnooze_review_item(&ada.id, &workspace.id, "memory_card", "card-a")
        .await
        .unwrap();
    storage
        .unsnooze_review_item(&ada.id, &workspace.id, "memory_card", "card-a")
        .await
        .unwrap();
    assert_eq!(storage.review_snoozes(&ada.id, &workspace.id).await.unwrap().len(), 1);

    // Snoozes go with the workspace.
    storage.delete_workspace(&workspace.id).await.unwrap();
    let rows: i64 = storage
        .db
        .write("SELECT COUNT(*) FROM review_snoozes WHERE workspace_id = ?1")
        .bind(&workspace.id)
        .scalar()
        .await
        .unwrap();
    assert_eq!(rows, 0);

    storage.db.close().await;
    drop(storage);
    let _ = std::fs::remove_dir_all(data_dir);
}

#[tokio::test]
async fn a_memory_card_keeps_the_commit_its_citation_names_and_ignores_one_that_is_not_a_commit() {
    let (storage, data_dir) = temp_storage("memory-commit").await;
    let workspace = storage.create_workspace("Commits").await.unwrap();
    let source = storage
        .create_or_get_source(&workspace.id, SourceType::Manual, "Notes", None)
        .await
        .unwrap();
    let bytes = b"fn main() {}";
    let content_hash = StorageEngine::content_hash(bytes);
    storage
        .store_blob(&content_hash, bytes, Some("text/plain"))
        .await
        .unwrap();
    let artifact = storage
        .store_artifact(NewArtifact {
            workspace_id: workspace.id.clone(),
            source_id: source.id,
            artifact_type: ArtifactType::CodeFile,
            title: "main.rs".to_owned(),
            path: "src/main.rs".to_owned(),
            content_hash,
            mime_type: Some("text/plain".to_owned()),
            language: Some("Rust".to_owned()),
            size_bytes: bytes.len() as i64,
            metadata: json!({}),
        })
        .await
        .unwrap()
        .artifact;
    let cite = |commit: Option<&str>| Citation {
        locator: None,
        artifact_id: artifact.id.clone(),
        chunk_id: None,
        title: artifact.title.clone(),
        path: artifact.path.clone(),
        start_line: None,
        end_line: None,
        confidence: None,
        commit: commit.map(str::to_owned),
        last_author: None,
        last_changed_at: None,
    };
    let full = "0123456789ABCDEF0123456789abcdef01234567";
    let card = storage
        .create_memory_card(
            &workspace.id,
            "Entry point",
            "Starts here.",
            "manual",
            None,
            &[cite(Some(full))],
        )
        .await
        .unwrap();
    let evidence = storage.get_memory_card(&card.id).await.unwrap().evidence;
    assert_eq!(evidence.len(), 1);
    assert_eq!(
        evidence[0].commit.as_deref(),
        Some(full.to_ascii_lowercase().as_str()),
        "the commit the citation named, in lower case"
    );

    // Saying the commit again keeps it; leaving it out, or naming something that is not a commit, stores none.
    storage
        .update_memory_card(
            &card.id,
            "Entry point",
            "Starts here.",
            "manual",
            None,
            Some(&[cite(Some(full))]),
        )
        .await
        .unwrap();
    assert!(storage.get_memory_card(&card.id).await.unwrap().evidence[0]
        .commit
        .is_some());
    for named in [
        None,
        Some("main"),
        Some("../../etc/passwd"),
        Some("abc"),
        Some("zzzzzzzzzz"),
    ] {
        storage
            .update_memory_card(
                &card.id,
                "Entry point",
                "Starts here.",
                "manual",
                None,
                Some(&[cite(named)]),
            )
            .await
            .unwrap();
        assert_eq!(
            storage.get_memory_card(&card.id).await.unwrap().evidence[0].commit,
            None,
            "{named:?}"
        );
    }

    storage.db.close().await;
    drop(storage);
    let _ = std::fs::remove_dir_all(data_dir);
}

#[tokio::test]
async fn an_archive_carries_earlier_file_versions_and_saved_searches_and_an_import_restores_them() {
    use crate::NewSavedSearch;

    let (storage, data_dir) = temp_storage("archive-versions").await;
    let author = storage
        .create_user("archive-author@example.com", "Author", "hash")
        .await
        .unwrap();
    let importer = storage
        .create_user("archive-importer@example.com", "Importer", "hash")
        .await
        .unwrap();
    let workspace = storage.create_workspace("Versions to move").await.unwrap();
    let source = storage
        .create_or_get_source(&workspace.id, SourceType::Upload, "Uploads", None)
        .await
        .unwrap();
    let texts = [
        "first edition",
        "second edition, longer",
        "third edition, longest of all",
    ];
    let mut hashes = Vec::new();
    for text in texts {
        let hash = StorageEngine::content_hash(text.as_bytes());
        storage
            .store_blob(&hash, text.as_bytes(), Some("text/plain"))
            .await
            .unwrap();
        hashes.push(hash);
    }
    let artifact = storage
        .store_artifact(NewArtifact {
            workspace_id: workspace.id.clone(),
            source_id: source.id.clone(),
            artifact_type: ArtifactType::File,
            title: "guide".to_owned(),
            path: "guide.txt".to_owned(),
            content_hash: hashes[0].clone(),
            mime_type: Some("text/plain".to_owned()),
            language: None,
            size_bytes: texts[0].len() as i64,
            metadata: json!({}),
        })
        .await
        .unwrap()
        .artifact;
    for (index, hash) in hashes.iter().enumerate().skip(1) {
        storage
            .replace_artifact_content(
                &artifact.id,
                hash,
                texts[index].len() as i64,
                Some("text/plain"),
                Some(&author.id),
            )
            .await
            .unwrap();
    }
    storage
        .create_saved_search(
            &workspace.id,
            &author.id,
            NewSavedSearch {
                name: "Login".to_owned(),
                query: "login session".to_owned(),
                artifact_types: vec![ArtifactType::File],
                languages: vec!["Rust".to_owned()],
                source_ids: vec![source.id.clone(), "a-source-that-is-gone".to_owned()],
                result_limit: 20,
            },
        )
        .await
        .unwrap();

    // The archive holds both, in the shape of the format.
    let data = storage.export_workspace_data(&workspace.id).await.unwrap();
    assert_eq!(
        data.versions.iter().map(|version| version.version).collect::<Vec<_>>(),
        [1, 2],
        "the earlier versions, oldest first; the current content is the file's own"
    );
    assert_eq!(data.versions[0].content_hash, hashes[0]);
    assert_eq!(
        data.versions[1].replaced_by.as_ref().map(|person| person.name.as_str()),
        Some("Author")
    );
    assert_eq!(data.saved_searches.len(), 1);
    assert!(!data.saved_searches[0].shared);
    assert_eq!(data.saved_searches[0].artifact_types, ["file"]);
    let counts = data.counts(3);
    assert_eq!((counts.versions, counts.saved_searches), (2, 1));
    let files: Vec<&str> = data.stored_files().into_iter().map(|(hash, _)| hash).collect();
    assert!(
        hashes.iter().all(|hash| files.contains(&hash.as_str())),
        "every version's content is a stored file"
    );
    assert!(data.check().problems.is_empty(), "{:?}", data.check().problems);

    // Importing it makes a workspace with the same history and the same searches.
    let copy = storage.create_workspace("Copy").await.unwrap();
    let imported = storage
        .import_workspace_data(&copy.id, &importer.id, &data)
        .await
        .unwrap();
    let new_id = &imported.artifact_ids[&artifact.id];
    let history = storage.list_artifact_versions(new_id).await.unwrap();
    assert_eq!(
        history.iter().map(|version| version.version).collect::<Vec<_>>(),
        [3, 2, 1]
    );
    assert_eq!(
        history
            .iter()
            .map(|version| version.content_hash.clone())
            .collect::<Vec<_>>(),
        [hashes[2].clone(), hashes[1].clone(), hashes[0].clone()]
    );
    assert_eq!(storage.read_blob(&hashes[0]).await.unwrap(), texts[0].as_bytes());
    // Nobody is credited by account.
    assert!(history.iter().all(|version| version.uploaded_by.is_none()));
    let searches = storage.list_saved_searches(&copy.id).await.unwrap();
    assert!(!searches[0].shared);
    assert_eq!(searches.len(), 1);
    assert_eq!(
        (searches[0].name.as_str(), searches[0].query.as_str()),
        ("Login", "login session")
    );
    assert_eq!(searches[0].created_by.id, importer.id);
    let copy_sources = storage
        .list_sources_of_type(Some(&copy.id), SourceType::Upload)
        .await
        .unwrap();
    assert_eq!(copy_sources.len(), 1);
    assert_eq!(
        searches[0].source_ids,
        [copy_sources[0].id.clone()],
        "the source it keeps to is the new one; the gone one is dropped"
    );
    // The earlier versions count against the allowance like any other file.
    assert_eq!(
        storage.workspace_stored_bytes(&copy.id).await.unwrap(),
        (texts[2].len() + texts[0].len() + texts[1].len()) as i64
    );

    // An archive of format 1 has neither and still reads.
    let mut older = serde_json::to_value(&data).unwrap();
    older.as_object_mut().unwrap().remove("versions");
    older.as_object_mut().unwrap().remove("saved_searches");
    let older: repomemo_domain::WorkspaceArchiveData = serde_json::from_value(older).unwrap();
    assert!(older.versions.is_empty() && older.saved_searches.is_empty());
    assert!(older.check().problems.is_empty());
    let empty = storage.create_workspace("Older archive").await.unwrap();
    storage
        .import_workspace_data(&empty.id, &importer.id, &older)
        .await
        .unwrap();
    assert!(storage.list_saved_searches(&empty.id).await.unwrap().is_empty());

    storage.db.close().await;
    drop(storage);
    let _ = std::fs::remove_dir_all(data_dir);
}

#[tokio::test]
async fn the_calls_a_webhook_received_are_kept_newest_first_a_hundred_to_a_source_and_go_with_it() {
    let (storage, data_dir) = temp_storage("webhook-deliveries").await;
    let workspace = storage.create_workspace("Deliveries").await.unwrap();
    let user = storage
        .create_user("ada-deliveries@example.com", "Ada", "hash")
        .await
        .unwrap();
    let source = storage
        .create_or_get_source(&workspace.id, SourceType::Folder, "tracker", Some("tracker"))
        .await
        .unwrap();
    let other = storage
        .create_or_get_source(&workspace.id, SourceType::Folder, "other", Some("other"))
        .await
        .unwrap();

    let first = storage
        .record_webhook_delivery(&source.id, "github", "ping", "d-1", "pong", "")
        .await
        .unwrap();
    let second = storage
        .record_webhook_delivery(
            &source.id,
            "gitlab",
            "Issue Hook",
            "",
            "failed",
            "paused until tomorrow",
        )
        .await
        .unwrap();
    storage
        .record_webhook_delivery(&other.id, "other", "call", "", "queued", "")
        .await
        .unwrap();
    let listed = storage.list_webhook_deliveries(&source.id, 10).await.unwrap();
    assert_eq!(
        listed.iter().map(|delivery| delivery.id.as_str()).collect::<Vec<_>>(),
        vec![second.as_str(), first.as_str()],
        "newest first, and only this source's"
    );
    assert_eq!(
        (
            listed[0].sender.as_str(),
            listed[0].event.as_str(),
            listed[0].outcome.as_str(),
            listed[0].reason.as_str()
        ),
        ("gitlab", "Issue Hook", "failed", "paused until tomorrow")
    );
    assert_eq!(listed[1].delivery_id, "d-1");
    assert!(listed[0].resent_at.is_none());

    // One call is found by its source and id only, and sending it again is noted.
    assert!(storage.webhook_delivery(&other.id, &second).await.unwrap().is_none());
    storage
        .mark_webhook_delivery_resent(&source.id, &second, &user.id)
        .await
        .unwrap();
    let marked = storage.webhook_delivery(&source.id, &second).await.unwrap().unwrap();
    assert!(marked.resent_at.is_some());
    assert!(storage
        .webhook_delivery(&source.id, &first)
        .await
        .unwrap()
        .unwrap()
        .resent_at
        .is_none());

    // Text is kept short, and only the newest hundred stay.
    let long = "x".repeat(1_000);
    let clipped = storage
        .record_webhook_delivery(&source.id, "github", &long, &long, "failed", &long)
        .await
        .unwrap();
    let clipped = storage.webhook_delivery(&source.id, &clipped).await.unwrap().unwrap();
    assert_eq!(
        (clipped.event.len(), clipped.delivery_id.len(), clipped.reason.len()),
        (80, 128, 400)
    );
    for number in 0..110 {
        storage
            .record_webhook_delivery(&source.id, "github", "issues", &format!("n-{number}"), "queued", "")
            .await
            .unwrap();
    }
    let kept = storage.list_webhook_deliveries(&source.id, 500).await.unwrap();
    assert_eq!(kept.len(), 100);
    assert_eq!(kept[0].delivery_id, "n-109");
    assert!(storage.webhook_delivery(&source.id, &first).await.unwrap().is_none());
    assert_eq!(storage.list_webhook_deliveries(&other.id, 500).await.unwrap().len(), 1);

    // They go with the source.
    storage.delete_source(&source.id).await.unwrap();
    assert!(storage
        .list_webhook_deliveries(&source.id, 500)
        .await
        .unwrap()
        .is_empty());
    assert_eq!(storage.list_webhook_deliveries(&other.id, 500).await.unwrap().len(), 1);
    let _ = std::fs::remove_dir_all(data_dir);
}

// SQLite only: it looks for the database file.
#[tokio::test]
async fn the_database_the_files_and_the_backups_can_sit_in_three_folders() {
    let base = std::env::temp_dir().join(format!("repomemo-split-{}", uuid::Uuid::new_v4()));
    let (data, db, blobs, backups) = (
        base.join("data"),
        base.join("database"),
        base.join("files"),
        base.join("backups"),
    );
    let mut config = StorageConfig::new(data.clone());
    config.db_dir = Some(db.clone());
    config.blob_dir = Some(blobs.clone());
    config.backup_dir = Some(backups.clone());
    let storage = StorageEngine::open(config).await.unwrap();

    assert!(
        db.join("repomemo.sqlite").is_file(),
        "the database is in its own folder"
    );
    assert!(!data.join("repomemo.sqlite").exists(), "and not in the data folder");
    assert_eq!(storage.db_dir(), db);
    assert_eq!(storage.blob_dir(), blobs);
    assert_eq!(storage.backup_dir(), backups);

    // A received file waits beside the stored ones, so storing it is a rename on one volume.
    let bytes = b"stored on its own volume".to_vec();
    let mut writer = storage.begin_staged_blob().await.unwrap();
    writer.write(&bytes).await.unwrap();
    let staged = writer.finish().await.unwrap();
    assert!(blobs.join(".incoming").is_dir());
    assert!(!data.join("tmp").exists());
    let hash = staged.content_hash.clone();
    storage.store_staged_blob(staged, Some("text/plain")).await.unwrap();
    assert!(storage.blob_path_for_hash(&hash).starts_with(&blobs));
    assert_eq!(storage.read_blob(&hash).await.unwrap(), bytes);

    // The sweep of untracked files leaves a file that is still being received alone.
    let waiting = blobs.join(".incoming").join("upload-waiting.part");
    std::fs::write(&waiting, b"half").unwrap();
    storage
        .sweep_untracked_blob_files(std::time::Duration::from_secs(0))
        .await
        .unwrap();
    assert!(waiting.exists());

    // The environment is recognised from the database folder, though the data folder holds no database.
    assert_eq!(
        super::inspect_environment_split(&data, &db).await,
        super::EnvironmentState::Valid
    );
    drop(storage);
    let _ = std::fs::remove_dir_all(base);
}
// SQLite only: it compares the database file before and after.
#[tokio::test]
async fn a_database_from_a_newer_release_is_refused_and_left_as_it_was() {
    let data = std::env::temp_dir().join(format!("repomemo-newer-{}", uuid::Uuid::new_v4()));
    let storage = StorageEngine::open(StorageConfig::new(data.clone())).await.unwrap();
    storage.close().await;
    assert_eq!(
        std::fs::read_to_string(data.join("repomemo.version")).unwrap().trim(),
        env!("CARGO_PKG_VERSION"),
        "a start leaves the release that opened the database"
    );

    // A newer release has opened it since.
    std::fs::write(data.join("repomemo.version"), "99.1.0\n").unwrap();
    let before = std::fs::read(data.join("repomemo.sqlite")).unwrap();
    let error = StorageEngine::open(StorageConfig::new(data.clone()))
        .await
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("99.1.0") && error.contains(env!("CARGO_PKG_VERSION")),
        "{error}"
    );
    assert_eq!(
        std::fs::read(data.join("repomemo.sqlite")).unwrap(),
        before,
        "nothing was changed"
    );

    // Without the marker, a migration this program does not know gives it away.
    std::fs::remove_file(data.join("repomemo.version")).unwrap();
    let options = sqlx::sqlite::SqliteConnectOptions::new().filename(data.join("repomemo.sqlite"));
    let pool = sqlx::SqlitePool::connect_with(options).await.unwrap();
    sqlx::query("INSERT INTO _sqlx_migrations (version, description, success, checksum, execution_time) VALUES (999999, 'from the future', 1, X'00', 0)")
        .execute(&pool)
        .await
        .unwrap();
    pool.close().await;
    let error = StorageEngine::open(StorageConfig::new(data.clone()))
        .await
        .unwrap_err()
        .to_string();
    assert!(error.contains("migration 999999"), "{error}");
    let _ = std::fs::remove_dir_all(data);
}

crate::tests_postgres::on_both! {
    async fn a_guest_loses_access_at_the_end_date_and_regains_it_when_renewed(storage) {
        use repomemo_domain::WorkspaceRole;
                let owner = storage.create_user("owner@example.com", "Owner", "hash").await.unwrap();
        let guest = storage.create_user("guest@example.com", "Guest", "hash").await.unwrap();
        let organization = storage.create_organization(&owner.id, "Org").await.unwrap();
        let workspace = storage
            .create_shared_workspace(&owner.id, &organization.id, "Shared")
            .await
            .unwrap()
            .workspace
            .id;
        storage
            .upsert_workspace_member(&workspace, "guest@example.com", WorkspaceRole::Member)
            .await
            .unwrap();
        let tomorrow = (chrono::Utc::now() + chrono::Duration::days(1)).to_rfc3339();
        let guests = storage.list_workspace_guests(&workspace).await.unwrap();
        assert_eq!(guests.len(), 1);
        assert!(guests[0]["expires_at"].is_null());
        // Only a guest has an end date, and it must be a sensible one.
        assert!(storage
            .set_guest_expiry(&workspace, &owner.id, Some(&tomorrow))
            .await
            .is_err());
        let yesterday = (chrono::Utc::now() - chrono::Duration::days(1)).to_rfc3339();
        assert!(storage
            .set_guest_expiry(&workspace, &guest.id, Some(&yesterday))
            .await
            .is_err());
        let far = (chrono::Utc::now() + chrono::Duration::days(800)).to_rfc3339();
        assert!(storage
            .set_guest_expiry(&workspace, &guest.id, Some(&far))
            .await
            .is_err());
        assert!(!storage
            .set_guest_expiry(&workspace, &guest.id, Some(&tomorrow))
            .await
            .unwrap());
        assert!(storage
            .workspace_role_for_user(&guest.id, &workspace)
            .await
            .unwrap()
            .is_some());
        assert_eq!(storage.record_expired_guests().await.unwrap(), 0);

        storage.db.write("UPDATE workspace_memberships SET expires_at = '2000-01-01T00:00:00+00:00' WHERE user_id = ?1")
            .bind(&guest.id)
            .execute()
            .await
            .unwrap();
        assert!(storage
            .workspace_role_for_user(&guest.id, &workspace)
            .await
            .unwrap()
            .is_none());
        assert!(storage
            .list_shared_workspaces_for_user(&guest.id)
            .await
            .unwrap()
            .is_empty());
        assert!(storage
            .workspace_memberships_for_user(&guest.id)
            .await
            .unwrap()
            .is_empty());
        assert!(storage.list_organizations_for_user(&guest.id).await.unwrap().is_empty());
        assert_eq!(storage.list_workspace_members(&workspace).await.unwrap().len(), 1);
        assert_eq!(
            storage.list_workspace_guests(&workspace).await.unwrap()[0]["expired"],
            true
        );
        assert_eq!(storage.record_expired_guests().await.unwrap(), 1);
        assert_eq!(storage.record_expired_guests().await.unwrap(), 0);
        let noted: i64 = storage
            .db
            .read("SELECT COUNT(*) FROM system_audit_events WHERE action = 'guest_access_expired'")
            .scalar()
            .await
            .unwrap();
        assert_eq!(noted, 1);

        assert!(storage
            .set_guest_expiry(&workspace, &guest.id, Some(&tomorrow))
            .await
            .unwrap());
        assert!(storage
            .workspace_role_for_user(&guest.id, &workspace)
            .await
            .unwrap()
            .is_some());
        assert_eq!(
            storage.list_shared_workspaces_for_user(&guest.id).await.unwrap().len(),
            1
        );
    }
}

crate::tests_postgres::on_both! {
    async fn access_added_after_0_5_leaves_every_existing_grant_as_it_was(storage) {
        use repomemo_domain::WorkspaceRole;
                let owner = storage.create_user("owner@example.com", "Owner", "hash").await.unwrap();
        let member = storage
            .create_user("member@example.com", "Member", "hash")
            .await
            .unwrap();
        let organization = storage.create_organization(&owner.id, "Org").await.unwrap();
        let workspace = storage
            .create_shared_workspace(&owner.id, &organization.id, "Shared")
            .await
            .unwrap()
            .workspace
            .id;
        storage
            .upsert_workspace_member(&workspace, "member@example.com", WorkspaceRole::Viewer)
            .await
            .unwrap();
        let (_, _) = storage
            .create_personal_token(&member.id, "script", "read", 30)
            .await
            .unwrap();
        // Everything made the old way means what it meant: shared, no end date, unlimited, no second factor.
        assert_eq!(
            storage.workspace_access_policy(&workspace).await.unwrap().as_deref(),
            Some("shared")
        );
        assert_eq!(storage.membership_expiry(&member.id, &workspace).await.unwrap(), None);
        assert!(matches!(
            storage.workspace_role_for_user(&member.id, &workspace).await.unwrap(),
            Some(WorkspaceRole::Viewer)
        ));
        let tokens = storage.list_personal_tokens(&member.id).await.unwrap();
        assert_eq!(tokens.len(), 1);
        assert!(tokens[0].workspaces.is_none());
        assert_eq!(storage.mfa_status(&member.id).await.unwrap(), (false, 0));
        // A person who joins the organization later is still enrolled in the shared workspace, as before.
        let later = storage.create_user("later@example.com", "Later", "hash").await.unwrap();
        storage
            .upsert_organization_member(
                &organization.id,
                "later@example.com",
                repomemo_domain::OrganizationRole::Member,
            )
            .await
            .unwrap();
        assert!(storage
            .workspace_role_for_user(&later.id, &workspace)
            .await
            .unwrap()
            .is_some());
    }
}

#[tokio::test]
async fn a_due_review_is_reminded_once_per_window_and_skips_snoozed_viewers_and_departed_reviewers() {
    use repomemo_domain::WorkspaceRole;
    let (storage, data_dir) = temp_storage("review-reminders").await;
    let owner = storage
        .create_user("owner-rem@example.com", "Owner", "hash")
        .await
        .unwrap();
    let ada = storage.create_user("ada-rem@example.com", "Ada", "hash").await.unwrap();
    let viewer = storage
        .create_user("viewer-rem@example.com", "Viewer", "hash")
        .await
        .unwrap();
    let organization = storage.create_organization(&owner.id, "Org").await.unwrap();
    let workspace = storage
        .create_shared_workspace(&owner.id, &organization.id, "Shared")
        .await
        .unwrap()
        .workspace
        .id;
    for (email, role) in [
        ("ada-rem@example.com", WorkspaceRole::Member),
        ("viewer-rem@example.com", WorkspaceRole::Viewer),
    ] {
        storage.upsert_workspace_member(&workspace, email, role).await.unwrap();
    }
    let card = storage
        .create_memory_card(&workspace, "Refund window", "Fourteen days.", "test", None, &[])
        .await
        .unwrap();
    let other = storage
        .create_memory_card(&workspace, "Shipping", "Weekdays.", "test", None, &[])
        .await
        .unwrap();
    let past = (chrono::Utc::now() - chrono::Duration::days(3)).to_rfc3339();
    let future = (chrono::Utc::now() + chrono::Duration::days(3)).to_rfc3339();
    storage
        .set_review_assignment(
            &workspace,
            "memory_card",
            &card.id,
            Some(&ada.id),
            Some(&past),
            &owner.id,
        )
        .await
        .unwrap();
    // A reviewer who cannot edit, and an item not yet due, are not reminded.
    storage
        .set_review_assignment(
            &workspace,
            "memory_card",
            &other.id,
            Some(&viewer.id),
            Some(&past),
            &owner.id,
        )
        .await
        .unwrap();
    let candidates = storage.reminder_candidates(7).await.unwrap();
    assert_eq!(candidates.len(), 1);
    assert_eq!(candidates[0].user_id, ada.id);
    assert_eq!(candidates[0].item_id, card.id);

    // Once sent, no second reminder inside the window, however many passes run.
    storage.record_reminder(&candidates[0]).await.unwrap();
    assert!(storage.reminder_candidates(7).await.unwrap().is_empty());
    assert!(storage.reminder_candidates(7).await.unwrap().is_empty());
    // A shorter window than the age of the reminder would allow another, which is how the window is the policy.
    assert!(storage
        .reminder_candidates(0)
        .await
        .unwrap()
        .iter()
        .any(|c| c.item_id == card.id));

    // Moving the date makes a reminder possible at once.
    let earlier = (chrono::Utc::now() - chrono::Duration::days(1)).to_rfc3339();
    storage
        .set_review_assignment(
            &workspace,
            "memory_card",
            &card.id,
            Some(&ada.id),
            Some(&earlier),
            &owner.id,
        )
        .await
        .unwrap();
    assert_eq!(storage.reminder_candidates(7).await.unwrap().len(), 1);
    storage
        .record_reminder(&storage.reminder_candidates(7).await.unwrap()[0])
        .await
        .unwrap();

    // A snooze silences it for that person until it ends.
    let later = (chrono::Utc::now() + chrono::Duration::days(2)).to_rfc3339();
    storage
        .set_review_assignment(
            &workspace,
            "memory_card",
            &card.id,
            Some(&ada.id),
            Some(&past),
            &owner.id,
        )
        .await
        .unwrap();
    storage
        .snooze_review_item(&ada.id, &workspace, "memory_card", &card.id, &later)
        .await
        .unwrap();
    assert!(storage.reminder_candidates(7).await.unwrap().is_empty());
    storage
        .unsnooze_review_item(&ada.id, &workspace, "memory_card", &card.id)
        .await
        .unwrap();
    assert_eq!(storage.reminder_candidates(7).await.unwrap().len(), 1);

    // A date in the future is not due; a reviewer who left gets nothing.
    storage
        .set_review_assignment(
            &workspace,
            "memory_card",
            &card.id,
            Some(&ada.id),
            Some(&future),
            &owner.id,
        )
        .await
        .unwrap();
    assert!(storage.reminder_candidates(7).await.unwrap().is_empty());
    storage
        .set_review_assignment(
            &workspace,
            "memory_card",
            &card.id,
            Some(&ada.id),
            Some(&past),
            &owner.id,
        )
        .await
        .unwrap();
    storage.remove_workspace_member(&workspace, &ada.id).await.unwrap();
    assert!(storage.reminder_candidates(7).await.unwrap().is_empty());
    let assignment = storage
        .review_assignment("memory_card", &card.id)
        .await
        .unwrap()
        .unwrap();
    assert!(assignment.reviewer_departed);
    let _ = std::fs::remove_dir_all(data_dir);
}

/// V0.9.39: a run's trace is stored with its steps, belongs to the chat it answered, goes with the chat and with the account's
/// anonymization, and is pruned after its retention.
#[tokio::test]
async fn a_run_trace_is_kept_with_its_steps_and_goes_with_its_chat_and_its_age() {
    use crate::NewAgentRun;
    use repomemo_domain::{AgentMessage, AgentReply, AgentRouting, AgentStep, AgentStepEvidence};
    let (storage, data_dir) = temp_storage("run-traces").await;
    let user = storage.create_user("runs@example.com", "Runs", "hash").await.unwrap();
    let workspace = storage.create_workspace("Runs").await.unwrap();
    let conversation = storage
        .create_agent_conversation(&workspace.id, &user.id, "Retries")
        .await
        .unwrap();
    let reply = AgentReply {
        model: None,
        capability: None,
        routing: AgentRouting::Unmatched,
        subject: String::new(),
        reply_markdown: "Hello".to_owned(),
        generated: false,
        files: Vec::new(),
        matches: Vec::new(),
        citations: Vec::new(),
        warnings: Vec::new(),
        context_turns: 0,
        proposals: Vec::new(),
        file_set: None,
        memory_cards: Vec::new(),
        changeset: None,
        trust: None,
        ai_unavailable_reason: None,
    };
    let turn = storage
        .append_agent_turn(&conversation.id, "Hi", &AgentMessage::default(), &reply)
        .await
        .unwrap();
    let run = |started: &str| NewAgentRun {
        turn_id: Some(turn.id.clone()),
        conversation_id: conversation.id.clone(),
        user_id: user.id.clone(),
        workspace_id: workspace.id.clone(),
        origin: "chat".to_owned(),
        provider_id: None,
        model: Some("llama3.2".to_owned()),
        tool_mode: Some("none".to_owned()),
        state: "answered".to_owned(),
        input_tokens: 10,
        output_tokens: 4,
        cost_micros: Some(250),
        started_at: started.to_owned(),
        ended_at: Some("2026-11-23T10:00:02.000+00:00".to_owned()),
        steps: vec![
            AgentStep {
                position: 1,
                kind: "tool".to_owned(),
                tool: Some("search_content".to_owned()),
                summary: "Search content: retries".to_owned(),
                evidence: vec![AgentStepEvidence {
                    artifact_id: "a1".to_owned(),
                    title: "retries.md".to_owned(),
                }],
                duration_ms: 900,
                error: None,
            },
            AgentStep {
                position: 2,
                kind: "answer".to_owned(),
                tool: None,
                summary: "Answered".to_owned(),
                evidence: Vec::new(),
                duration_ms: 0,
                error: None,
            },
        ],
    };
    storage
        .record_agent_run(run("2026-11-23T10:00:00.000+00:00"))
        .await
        .unwrap();
    let found = storage.get_agent_run_for_turn(&turn.id).await.unwrap().unwrap();
    assert_eq!(
        (found.state.as_str(), found.step_count, found.duration_ms),
        ("answered", 2, 2000)
    );
    assert_eq!(found.steps[0].evidence[0].title, "retries.md");
    assert_eq!(found.steps[0].tool.as_deref(), Some("search_content"));
    assert!(storage.get_agent_run_for_turn("no-such-turn").await.unwrap().is_none());

    // Retention: a trace older than the cutoff goes, a newer one stays.
    assert_eq!(storage.prune_agent_runs("2026-11-23T09:00:00+00:00").await.unwrap(), 0);
    assert_eq!(storage.prune_agent_runs("2026-11-24T00:00:00+00:00").await.unwrap(), 1);
    assert!(storage.get_agent_run_for_turn(&turn.id).await.unwrap().is_none());

    // The chat takes its traces with it.
    storage
        .record_agent_run(run("2026-11-23T10:00:00.000+00:00"))
        .await
        .unwrap();
    assert_eq!(storage.count_agent_runs(&conversation.id).await.unwrap(), 1);
    storage
        .delete_agent_conversation(&conversation.id, &user.id)
        .await
        .unwrap();
    assert_eq!(storage.count_agent_runs(&conversation.id).await.unwrap(), 0);

    // So does anonymizing the account, which deletes its chats.
    let again = storage
        .create_agent_conversation(&workspace.id, &user.id, "Again")
        .await
        .unwrap();
    let again_turn = storage
        .append_agent_turn(&again.id, "Hi", &AgentMessage::default(), &reply)
        .await
        .unwrap();
    let mut kept = run("2026-11-23T10:00:00.000+00:00");
    kept.conversation_id = again.id.clone();
    kept.turn_id = Some(again_turn.id.clone());
    storage.record_agent_run(kept).await.unwrap();
    storage.deactivate_user(&user.id).await.unwrap();
    storage.anonymize_user(&user.id).await.unwrap();
    assert_eq!(storage.count_agent_runs(&again.id).await.unwrap(), 0);
    let _ = std::fs::remove_dir_all(data_dir);
}

/// V0.9.48: a chat keeps a rolling summary of its older turns, which can be read, replaced and cleared, and goes with the chat.
#[tokio::test]
async fn a_chat_keeps_a_summary_of_its_older_turns_until_it_is_cleared_or_the_chat_goes() {
    use repomemo_domain::{AgentHistoryFile, AgentSummary};
    let (storage, data_dir) = temp_storage("chat-summary").await;
    let user = storage
        .create_user("summary@example.com", "Summary", "hash")
        .await
        .unwrap();
    let workspace = storage.create_workspace("Summary").await.unwrap();
    let conversation = storage
        .create_agent_conversation(&workspace.id, &user.id, "A long chat")
        .await
        .unwrap();
    assert!(storage.get_agent_summary(&conversation.id).await.unwrap().is_none());
    let summary = AgentSummary {
        text: "We looked at the retry policy.".to_owned(),
        covers_up_to: 24,
        files: vec![AgentHistoryFile {
            id: "f2".to_owned(),
            title: "retry-policy.md".to_owned(),
        }],
    };
    storage
        .set_agent_summary(&conversation.id, Some(&summary))
        .await
        .unwrap();
    let read = storage.get_agent_summary(&conversation.id).await.unwrap().unwrap();
    assert_eq!((read.covers_up_to, read.files.len()), (24, 1));
    assert_eq!(read.text, "We looked at the retry policy.");
    storage.set_agent_summary(&conversation.id, None).await.unwrap();
    assert!(storage.get_agent_summary(&conversation.id).await.unwrap().is_none());
    // Another chat has its own, and an unknown one has none.
    assert!(storage.get_agent_summary("no-such-chat").await.unwrap().is_none());
    let _ = std::fs::remove_dir_all(data_dir);
}

#[tokio::test]
async fn a_person_finds_their_own_earlier_chats_and_nothing_deleted_or_anyone_elses() {
    use repomemo_domain::{AgentMessage, AgentReply, AgentRouting};
    let (storage, data_dir) = temp_storage("chat-search").await;
    let ana = storage.create_user("ana@example.com", "Ana", "hash").await.unwrap();
    let ben = storage.create_user("ben@example.com", "Ben", "hash").await.unwrap();
    let workspace = storage.create_workspace("Chats").await.unwrap();
    let reply = |text: &str| AgentReply {
        model: None,
        capability: None,
        routing: AgentRouting::Unmatched,
        subject: String::new(),
        reply_markdown: text.to_owned(),
        generated: false,
        files: Vec::new(),
        matches: Vec::new(),
        citations: Vec::new(),
        warnings: Vec::new(),
        context_turns: 0,
        proposals: Vec::new(),
        file_set: None,
        memory_cards: Vec::new(),
        changeset: None,
        trust: None,
        ai_unavailable_reason: None,
    };
    let anas = storage
        .create_agent_conversation(&workspace.id, &ana.id, "Retries")
        .await
        .unwrap();
    let bens = storage
        .create_agent_conversation(&workspace.id, &ben.id, "Retries too")
        .await
        .unwrap();
    let turn = storage
        .append_agent_turn(
            &anas.id,
            "What did we decide about retries?",
            &AgentMessage::default(),
            &reply("We decided to retry five times with backoff."),
        )
        .await
        .unwrap();
    storage
        .append_agent_turn(
            &bens.id,
            "Retries again",
            &AgentMessage::default(),
            &reply("Ben's own note about retries."),
        )
        .await
        .unwrap();

    let hits = storage
        .search_agent_chats(&ana.id, &workspace.id, "\"retries\"*", 10)
        .await
        .unwrap();
    assert_eq!(hits.len(), 1, "only Ana's own chat is returned");
    assert_eq!(hits[0].conversation_id, anas.id);
    assert!(hits[0].snippet.contains("backoff") || hits[0].snippet.contains("retry"));
    // The words of the reply are searched too, and a replaced reply is searched as it now reads.
    assert_eq!(
        storage
            .search_agent_chats(&ana.id, &workspace.id, "\"backoff\"*", 10)
            .await
            .unwrap()
            .len(),
        1
    );
    storage
        .update_agent_turn_reply(&turn.id, &reply("Changed to ten attempts."))
        .await
        .unwrap();
    assert!(storage
        .search_agent_chats(&ana.id, &workspace.id, "\"backoff\"*", 10)
        .await
        .unwrap()
        .is_empty());
    assert_eq!(
        storage
            .search_agent_chats(&ana.id, &workspace.id, "\"attempts\"*", 10)
            .await
            .unwrap()
            .len(),
        1
    );
    // A deleted chat is gone.
    storage.delete_agent_conversation(&anas.id, &ana.id).await.unwrap();
    assert!(storage
        .search_agent_chats(&ana.id, &workspace.id, "\"retries\"*", 10)
        .await
        .unwrap()
        .is_empty());
    assert_eq!(
        storage
            .search_agent_chats(&ben.id, &workspace.id, "\"retries\"*", 10)
            .await
            .unwrap()
            .len(),
        1
    );
    let _ = std::fs::remove_dir_all(data_dir);
}

#[tokio::test]
async fn a_shared_chat_is_read_searched_and_copied_by_others_until_it_is_unshared() {
    use repomemo_domain::{AgentMessage, AgentReply, AgentRouting};
    let (storage, data_dir) = temp_storage("chat-share").await;
    let ana = storage.create_user("ana@example.com", "Ana", "hash").await.unwrap();
    let ben = storage.create_user("ben@example.com", "Ben", "hash").await.unwrap();
    let workspace = storage.create_workspace("Shared").await.unwrap();
    let reply = AgentReply {
        model: None,
        capability: None,
        routing: AgentRouting::Unmatched,
        subject: String::new(),
        reply_markdown: "We chose exponential backoff.".to_owned(),
        generated: false,
        files: Vec::new(),
        matches: Vec::new(),
        citations: Vec::new(),
        warnings: Vec::new(),
        context_turns: 0,
        proposals: Vec::new(),
        file_set: None,
        memory_cards: Vec::new(),
        changeset: None,
        trust: None,
        ai_unavailable_reason: None,
    };
    let chat = storage
        .create_agent_conversation(&workspace.id, &ana.id, "Backoff")
        .await
        .unwrap();
    storage
        .append_agent_turn(&chat.id, "Which retry strategy?", &AgentMessage::default(), &reply)
        .await
        .unwrap();
    let query = "\"backoff\"*";
    // Not shared: Ben sees nothing, finds nothing and cannot copy it.
    assert!(storage
        .list_shared_agent_conversations(&workspace.id)
        .await
        .unwrap()
        .is_empty());
    assert!(storage
        .search_agent_chats(&ben.id, &workspace.id, query, 5)
        .await
        .unwrap()
        .is_empty());
    assert!(storage
        .copy_shared_agent_conversation(&chat.id, &workspace.id, &ben.id)
        .await
        .is_err());
    // Only the owner can share it.
    assert!(storage.share_agent_conversation(&chat.id, &ben.id).await.is_err());
    storage.share_agent_conversation(&chat.id, &ana.id).await.unwrap();
    let listed = storage.list_shared_agent_conversations(&workspace.id).await.unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].shared_by_name, "Ana");
    assert!(storage.get_agent_conversation(&chat.id, &ana.id).await.unwrap().shared);
    assert_eq!(
        storage
            .search_agent_chats(&ben.id, &workspace.id, query, 5)
            .await
            .unwrap()
            .len(),
        1
    );
    let copy = storage
        .copy_shared_agent_conversation(&chat.id, &workspace.id, &ben.id)
        .await
        .unwrap();
    assert_eq!(copy.turn_count, 1);
    assert!(!copy.shared);
    // Unsharing ends access at once; Ben keeps his own copy.
    storage.unshare_agent_conversation(&chat.id, &ana.id).await.unwrap();
    assert!(storage
        .get_shared_agent_conversation(&chat.id, &workspace.id)
        .await
        .is_err());
    assert!(
        storage
            .search_agent_chats(&ben.id, &workspace.id, query, 5)
            .await
            .unwrap()
            .len()
            == 1,
        "only his own copy"
    );
    assert_eq!(
        storage
            .get_agent_conversation(&copy.id, &ben.id)
            .await
            .unwrap()
            .turn_count,
        1
    );
    let _ = std::fs::remove_dir_all(data_dir);
}

#[tokio::test]
async fn a_chat_across_workspaces_and_the_inbox_cannot_be_shared() {
    let (storage, data_dir) = temp_storage("chat-share-refused").await;
    let ana = storage.create_user("ana@example.com", "Ana", "hash").await.unwrap();
    let workspace = storage.create_workspace("Home").await.unwrap();
    let wide = storage
        .create_agent_conversation(&workspace.id, &ana.id, "Everywhere")
        .await
        .unwrap();
    storage.set_agent_conversation_all_workspaces(&wide.id).await.unwrap();
    assert!(storage.share_agent_conversation(&wide.id, &ana.id).await.is_err());
    let inbox = storage.inbox_conversation(&workspace.id, &ana.id).await.unwrap();
    assert_eq!(inbox.origin, "inbox");
    assert_eq!(
        storage.inbox_conversation(&workspace.id, &ana.id).await.unwrap().id,
        inbox.id
    );
    assert!(storage.share_agent_conversation(&inbox.id, &ana.id).await.is_err());
    assert_eq!(storage.pending_inbox_proposals(&ana.id).await.unwrap(), 0);
    let _ = std::fs::remove_dir_all(data_dir);
}

#[tokio::test]
async fn a_person_ends_one_of_their_sessions_and_nobody_elses() {
    let (storage, data_dir) = temp_storage("signed-in-devices").await;
    let ada = storage
        .create_user("ada-devices@example.com", "Ada", "hash")
        .await
        .unwrap();
    let grace = storage
        .create_user("grace-devices@example.com", "Grace", "hash")
        .await
        .unwrap();
    let laptop = storage.create_refresh_token(&ada.id, 30).await.unwrap();
    let phone = storage.create_refresh_token(&ada.id, 30).await.unwrap();
    storage.create_refresh_token(&grace.id, 30).await.unwrap();
    let sessions = storage.list_refresh_sessions(&ada.id, Some(&laptop)).await.unwrap();
    assert_eq!(sessions.len(), 2);
    assert_eq!(sessions.iter().filter(|session| session.3).count(), 1);
    let other = sessions.iter().find(|session| !session.3).unwrap().0;
    // Grace cannot end Ada's session.
    assert!(!storage.end_refresh_session(&grace.id, other).await.unwrap());
    assert!(storage.end_refresh_session(&ada.id, other).await.unwrap());
    assert!(!storage.end_refresh_session(&ada.id, other).await.unwrap());
    // The ended device is refused and the others keep working.
    assert!(matches!(
        storage.consume_refresh_token(&phone).await.unwrap(),
        crate::RefreshOutcome::Refused
    ));
    assert!(matches!(
        storage.consume_refresh_token(&laptop).await.unwrap(),
        crate::RefreshOutcome::Rotated(_)
    ));
    storage.db.close().await;
    drop(storage);
    let _ = std::fs::remove_dir_all(data_dir);
}

#[tokio::test]
async fn an_edited_or_removed_audit_event_is_the_first_break() {
    let (storage, data_dir) = temp_storage("audit-chain").await;
    for detail in ["one", "two", "three", "four"] {
        storage
            .record_system_event(None, "setting_changed", detail)
            .await
            .unwrap();
    }
    let clean = storage.verify_audit_chain().await.unwrap();
    assert_eq!(clean.checked, 4);
    assert!(clean.first_break.is_none() && clean.head.is_some());
    let page = storage.list_system_events_page(None, None, None, 10).await.unwrap();
    assert!(page
        .iter()
        .all(|event| event.hash.is_some() && event.prev_hash.is_some()));

    storage
        .db
        .write("UPDATE system_audit_events SET detail = 'two, edited' WHERE detail = 'two'")
        .execute()
        .await
        .unwrap();
    let broken = storage.verify_audit_chain().await.unwrap().first_break.unwrap();
    assert_eq!(broken.reason, "changed");
    assert_eq!(broken.id, page.iter().find(|event| event.detail == "two").unwrap().id);

    storage
        .db
        .write("UPDATE system_audit_events SET detail = 'two' WHERE detail = 'two, edited'")
        .execute()
        .await
        .unwrap();
    storage
        .db
        .write("DELETE FROM system_audit_events WHERE detail = 'three'")
        .execute()
        .await
        .unwrap();
    let broken = storage.verify_audit_chain().await.unwrap().first_break.unwrap();
    assert_eq!(broken.reason, "missing_before");
    storage.db.close().await;
    drop(storage);
    let _ = std::fs::remove_dir_all(data_dir);
}

crate::tests_postgres::on_both! {
    async fn archiving_a_workspace_marks_it_until_it_is_restored(storage) {
            let workspace = storage.create_workspace("Atlas").await.unwrap();
        assert!(!storage.workspace_is_archived(&workspace.id).await.unwrap());
        let first = storage.set_workspace_archived(&workspace.id, true).await.unwrap();
        assert!(storage.workspace_is_archived(&workspace.id).await.unwrap());
        assert_eq!(
            storage.set_workspace_archived(&workspace.id, true).await.unwrap(),
            first
        );
        assert_eq!(
            storage.set_workspace_archived(&workspace.id, false).await.unwrap(),
            None
        );
        assert!(!storage.workspace_is_archived(&workspace.id).await.unwrap());
    }
}

crate::tests_postgres::on_both! {
    async fn cleaning_up_a_workspace_empties_it_and_keeps_it(storage) {
            let workspace = storage.create_workspace("Atlas").await.unwrap();
        storage.db.write(
            "INSERT INTO folders (id, workspace_id, parent_id, name, created_at) VALUES ('f1', ?1, NULL, 'Notes', '')",
        )
        .bind(&workspace.id)
        .execute()
        .await
        .unwrap();
        assert!(storage.empty_workspace(&workspace.id, "atlas").await.is_err());
        storage.empty_workspace(&workspace.id, "Atlas").await.unwrap();
        let folders = storage.db.write("SELECT COUNT(*) FROM folders WHERE workspace_id = ?1")
            .bind(&workspace.id)
            .scalar::<i64>()
            .await
            .unwrap();
        assert_eq!(folders, 0);
        assert!(storage.workspace_exists(&workspace.id).await.unwrap());
    }
}

#[tokio::test]
async fn a_person_has_one_unfinished_run_and_it_counts_against_the_budget() {
    let (storage, data_dir) = temp_storage("run-reservation").await;
    let user = storage
        .create_user("runner@example.com", "Runner", "hash")
        .await
        .unwrap();
    let other = storage.create_user("other@example.com", "Other", "hash").await.unwrap();
    let workspace = storage.create_workspace("Runs").await.unwrap();
    let mut policy = crate::WorkspaceCairnPolicy::default();
    policy.guardrails.daily_runs_per_person = Some(3);
    policy.guardrails.daily_tokens_per_person = Some(100_000);
    storage
        .save_workspace_cairn_settings(&workspace.id, 0, &policy, None)
        .await
        .unwrap();

    let before = storage.person_budget(&workspace.id, &user.id, false).await.unwrap();
    assert_eq!((before.runs_used, before.tokens_used), (0, 0));
    let first = storage
        .reserve_agent_run(&user.id, &workspace.id, 4_000)
        .await
        .unwrap()
        .expect("the first run is reserved");
    // The run that has not finished is counted, and its person cannot start another.
    let during = storage.person_budget(&workspace.id, &user.id, false).await.unwrap();
    assert_eq!((during.runs_used, during.tokens_used), (1, 4_000));
    assert!(storage
        .reserve_agent_run(&user.id, &workspace.id, 4_000)
        .await
        .unwrap()
        .is_none());
    // Someone else is not held up by it.
    assert!(storage
        .reserve_agent_run(&other.id, &workspace.id, 4_000)
        .await
        .unwrap()
        .is_some());
    // Releasing it frees the person and the budget.
    assert!(storage.release_agent_run(&first).await.unwrap());
    assert!(!storage.release_agent_run(&first).await.unwrap(), "released once");
    let after = storage.person_budget(&workspace.id, &user.id, false).await.unwrap();
    assert_eq!((after.runs_used, after.tokens_used), (0, 0));
    assert!(storage
        .reserve_agent_run(&user.id, &workspace.id, 4_000)
        .await
        .unwrap()
        .is_some());
    // A starting server forgets what a stopped one left.
    assert_eq!(storage.clear_agent_run_reservations().await.unwrap(), 2);
    assert_eq!(storage.agent_run_reservation_count(&user.id).await.unwrap(), 0);
    let _ = std::fs::remove_dir_all(data_dir);
}

#[tokio::test]
async fn a_task_due_today_is_not_overdue_and_one_due_yesterday_or_an_hour_ago_is() {
    let (storage, data_dir) = temp_storage("overdue").await;
    let user = storage.create_user("due@example.com", "Due", "hash").await.unwrap();
    let workspace = storage.create_workspace("Overdue").await.unwrap();
    let now = chrono::Utc::now();
    let day = |offset: i64| (now + chrono::Duration::days(offset)).format("%Y-%m-%d").to_string();
    let hour = |offset: i64| (now + chrono::Duration::hours(offset)).to_rfc3339();
    for (due, status) in [
        (day(0), "open"),
        (day(-1), "open"),
        (hour(-1), "open"),
        (hour(1), "open"),
        (day(-3), "done"),
    ] {
        let task = super::NewCollaborationTask {
            title: format!("Due {due}"),
            status: status.to_owned(),
            priority: "medium".to_owned(),
            due_at: Some(due),
            ..Default::default()
        };
        storage
            .create_collaboration_task(&workspace.id, &user.id, task)
            .await
            .unwrap();
    }
    // Yesterday's date and the time an hour ago; today's date, the next hour and the finished task are not overdue.
    assert_eq!(storage.count_overdue_tasks(&workspace.id).await.unwrap(), 2);
    assert_eq!(
        storage
            .workspace_collaboration_counts(&workspace.id)
            .await
            .unwrap()
            .overdue_tasks,
        2
    );
    assert!(!super::due_has_passed(&day(0), now));
    assert!(super::due_has_passed(&day(-1), now));
    assert!(super::due_has_passed(&hour(-1), now));
    assert!(!super::due_has_passed(&hour(1), now));
    let _ = std::fs::remove_dir_all(data_dir);
}

#[tokio::test]
async fn assigned_tasks_come_a_page_at_a_time_with_totals_counted_in_full() {
    let (storage, data_dir) = temp_storage("assigned-page").await;
    let owner = storage
        .create_user("assigned@example.com", "Owner", "hash")
        .await
        .unwrap();
    let organization = storage.create_organization(&owner.id, "Team").await.unwrap();
    let first = storage
        .create_shared_workspace(&owner.id, &organization.id, "First")
        .await
        .unwrap();
    let second = storage
        .create_shared_workspace(&owner.id, &organization.id, "Second")
        .await
        .unwrap();
    let yesterday = (chrono::Utc::now() - chrono::Duration::days(1))
        .format("%Y-%m-%d")
        .to_string();
    for (workspace, status, due) in [
        (&first.workspace.id, "open", Some(yesterday.clone())),
        (&first.workspace.id, "open", None),
        (&first.workspace.id, "in_progress", None),
        (&first.workspace.id, "done", Some(yesterday)),
        (&second.workspace.id, "open", None),
    ] {
        let task = super::NewCollaborationTask {
            title: "Assigned".to_owned(),
            status: status.to_owned(),
            priority: "medium".to_owned(),
            assignee_user_id: Some(owner.id.clone()),
            due_at: due,
            ..Default::default()
        };
        storage
            .create_collaboration_task(workspace, &owner.id, task)
            .await
            .unwrap();
    }
    let all = storage
        .assigned_collaboration_tasks(&owner.id, None, None, 2)
        .await
        .unwrap();
    assert_eq!((all.tasks.len(), all.total, all.overdue), (2, 4, 1));
    let limited = [first.workspace.id.clone()];
    let first_only = storage
        .assigned_collaboration_tasks(&owner.id, Some(&limited), None, 50)
        .await
        .unwrap();
    assert_eq!(
        (first_only.tasks.len(), first_only.total, first_only.overdue),
        (3, 3, 1)
    );
    let none = storage
        .assigned_collaboration_tasks(&owner.id, Some(&[]), None, 50)
        .await
        .unwrap();
    assert_eq!((none.tasks.len(), none.total), (0, 0));
    let _ = std::fs::remove_dir_all(data_dir);
}

#[test]
fn names_and_titles_are_counted_in_characters_not_bytes() {
    use crate::helpers::{require_name, require_title};
    // 120 Chinese characters are 360 bytes: they fit, and the 121st is refused.
    let chinese = "知".repeat(120);
    assert_eq!(require_name(&chinese, "Name").unwrap(), chinese);
    assert_eq!(require_title(&chinese, "Title").unwrap(), chinese);
    assert!(require_name(&format!("{chinese}识"), "Name").is_err());
    assert!(require_title(&format!("{chinese}识"), "Title").is_err());
    assert!(require_name(&"ب".repeat(120), "Name").is_ok());
}

#[tokio::test]
async fn the_delivery_list_holds_one_to_two_hundred_whatever_limit_is_asked() {
    let (storage, data_dir) = temp_storage("delivery-limit").await;
    let user = storage.create_user("hooks@example.com", "Hooks", "hash").await.unwrap();
    let workspace = storage.create_workspace("Hooks").await.unwrap();
    let (endpoint, _) = storage
        .create_outbound_endpoint(&workspace.id, "Out", "https://hooks.example.com/in", &[], &user.id)
        .await
        .unwrap();
    for _ in 0..3 {
        storage.enqueue_outbound_ping(&endpoint.id).await.unwrap();
    }
    // SQLite reads `LIMIT -1` as no limit: the list clamps it to one, and a huge limit to what there is.
    assert_eq!(
        storage.list_outbound_deliveries(&endpoint.id, -1).await.unwrap().len(),
        1
    );
    assert_eq!(
        storage.list_outbound_deliveries(&endpoint.id, 0).await.unwrap().len(),
        1
    );
    assert_eq!(
        storage
            .list_outbound_deliveries(&endpoint.id, i64::MAX)
            .await
            .unwrap()
            .len(),
        3
    );
    let _ = std::fs::remove_dir_all(data_dir);
}

#[tokio::test]
async fn an_older_database_opens_as_it_is_before_it_is_updated() {
    let dir = std::env::temp_dir().join(format!("repomemo-upgrade-{}", uuid::Uuid::new_v4()));
    let config = || super::StorageConfig::new(dir.clone());
    assert!(StorageEngine::open_before_upgrade(config()).await.unwrap().is_none());
    assert!(!dir.join(super::DATABASE_FILE).exists(), "looking makes no database");

    std::fs::create_dir_all(&dir).unwrap();
    let options = sqlx::sqlite::SqliteConnectOptions::new()
        .filename(dir.join(super::DATABASE_FILE))
        .create_if_missing(true);
    let pool = sqlx::SqlitePool::connect_with(options).await.unwrap();
    super::MIGRATOR.run_to(120, &pool).await.unwrap();
    pool.close().await;

    let before = StorageEngine::open_before_upgrade(config())
        .await
        .unwrap()
        .expect("it is behind");
    let applied: i64 = before
        .db
        .read("SELECT MAX(version) FROM _sqlx_migrations")
        .scalar()
        .await
        .unwrap();
    assert_eq!(applied, 120, "nothing was updated");
    before.close().await;

    StorageEngine::open(config()).await.unwrap().close().await;
    assert!(
        StorageEngine::open_before_upgrade(config()).await.unwrap().is_none(),
        "it is up to date"
    );
    let _ = std::fs::remove_dir_all(dir);
}
