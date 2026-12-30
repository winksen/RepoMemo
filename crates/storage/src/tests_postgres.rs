//! What runs against a real PostgreSQL (ADR 0011, V0.11.482). Each test makes a schema of its own in the database named by
//! `REPOMEMO_TEST_DATABASE_URL` and drops it afterwards. Without that setting the tests pass without doing anything.

use std::str::FromStr;

use sqlx::{
    postgres::{PgConnectOptions, PgPool, PgPoolOptions},
    Row,
};

use super::{NewArtifact, StorageConfig, StorageEngine, POSTGRES_MIGRATOR};
use repomemo_domain::{ArtifactType, Chunk, SourceType, Symbol, SymbolKind};

/// A pool whose every connection works inside a schema that did not exist before, or nothing when no database is named.
async fn fresh_schema() -> Option<(PgPool, PgPool, String)> {
    let url = std::env::var("REPOMEMO_TEST_DATABASE_URL")
        .ok()
        .filter(|url| !url.is_empty())?;
    let schema = format!("t_{}", uuid::Uuid::new_v4().simple());
    let admin = PgPool::connect(&url).await.expect("PostgreSQL answers");
    sqlx::query(sqlx::AssertSqlSafe(format!("CREATE SCHEMA {schema}")))
        .execute(&admin)
        .await
        .expect("a schema");
    let options = PgConnectOptions::from_str(&url)
        .expect("a PostgreSQL address")
        .options([("search_path", schema.as_str())]);
    let pool = PgPoolOptions::new()
        .max_connections(4)
        .connect_with(options)
        .await
        .expect("a pool in the schema");
    Some((admin, pool, schema))
}

async fn drop_schema(admin: PgPool, pool: PgPool, schema: String) {
    pool.close().await;
    sqlx::query(sqlx::AssertSqlSafe(format!("DROP SCHEMA {schema} CASCADE")))
        .execute(&admin)
        .await
        .expect("the schema is dropped");
}

#[tokio::test]
async fn postgres_migrations_apply_and_make_every_table_of_sqlite() {
    let Some((admin, pool, schema)) = fresh_schema().await else {
        return;
    };
    POSTGRES_MIGRATOR
        .run(&pool)
        .await
        .expect("the PostgreSQL migrations apply");

    let postgres =
        sqlx::query("SELECT table_name::text FROM information_schema.tables WHERE table_schema = current_schema()")
            .fetch_all(&pool)
            .await
            .expect("the tables")
            .iter()
            .map(|row| row.get::<String, _>(0))
            .collect::<std::collections::BTreeSet<_>>();

    let sqlite = sqlx::SqlitePool::connect("sqlite::memory:")
        .await
        .expect("SQLite opens");
    super::MIGRATOR.run(&sqlite).await.expect("the SQLite migrations apply");
    // PostgreSQL searches through columns and indexes of the tables themselves, and `search_names` is a view there.
    let missing = sqlx::query(
        "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE '%fts%' AND name <> 'search_names' AND name NOT LIKE 'sqlite_%'",
    )
    .fetch_all(&sqlite)
    .await
    .expect("the tables")
    .iter()
    .map(|row| row.get::<String, _>(0))
    .filter(|name| !postgres.contains(name))
    .collect::<Vec<_>>();

    drop_schema(admin, pool, schema).await;
    assert!(missing.is_empty(), "tables PostgreSQL lacks: {missing:?}");
}

/// A SQLite engine in a folder of its own, for a test that runs on both databases.
pub(crate) async fn sqlite_engine() -> (StorageEngine, std::path::PathBuf) {
    let dir = std::env::temp_dir().join(format!("repomemo-test-{}", uuid::Uuid::new_v4()));
    (StorageEngine::open(StorageConfig::new(&dir)).await.unwrap(), dir)
}

/// Writes a test once and runs it on SQLite (`name::sqlite`) and on PostgreSQL (`name::postgres_run`, which returns at once
/// when `REPOMEMO_TEST_DATABASE_URL` is not set). Only modules that are ported may be used inside it: a test that needs one that is not
/// carries `#[ignore = "needs … (V0.11.N)"]`, which applies to the PostgreSQL run only, and loses it when that row lands.
macro_rules! on_both {
    ($(#[$meta:meta])* async fn $name:ident($storage:ident) $body:block) => {
        mod $name {
            #[allow(unused_imports, reason = "RUST-7: a macro; some of the tests it makes need nothing from the parent")]
            use super::*;

            async fn run($storage: &$crate::StorageEngine) $body

            #[tokio::test]
            async fn sqlite() {
                let (engine, dir) = $crate::tests_postgres::sqlite_engine().await;
                run(&engine).await;
                engine.close().await;
                let _ = std::fs::remove_dir_all(dir);
            }

            $(#[$meta])*
            #[tokio::test]
            async fn postgres_run() {
                if let Some(pg) = $crate::tests_postgres::postgres_engine().await {
                    run(&pg.engine).await;
                    pg.finish().await;
                }
            }
        }
    };
}
pub(crate) use on_both;

/// An engine on a fresh PostgreSQL schema (or nothing, when no database is named), for the modules that are ported.
pub(crate) struct PgEngine {
    pub(crate) engine: StorageEngine,
    admin: PgPool,
    schema: String,
    dir: std::path::PathBuf,
}

/// The address of a schema that did not exist before, with the connection that made it and its name, or nothing when no database
/// is named.
pub(crate) async fn schema_address() -> Option<(String, PgPool, String)> {
    let url = std::env::var("REPOMEMO_TEST_DATABASE_URL")
        .ok()
        .filter(|url| !url.is_empty())?;
    let schema = format!("t_{}", uuid::Uuid::new_v4().simple());
    let admin = PgPool::connect(&url).await.expect("PostgreSQL answers");
    sqlx::query(sqlx::AssertSqlSafe(format!("CREATE SCHEMA {schema}")))
        .execute(&admin)
        .await
        .expect("a schema");
    let joiner = if url.contains('?') { '&' } else { '?' };
    Some((
        format!("{url}{joiner}options=-c%20search_path%3D{schema}"),
        admin,
        schema,
    ))
}

pub(crate) async fn postgres_engine() -> Option<PgEngine> {
    let (url, admin, schema) = schema_address().await?;
    let dir = std::env::temp_dir().join(format!("repomemo-pg-{}", uuid::Uuid::new_v4()));
    let mut config = StorageConfig::new(&dir);
    config.database_url = Some(url);
    config.postgres.allow_superuser = true;
    let engine = StorageEngine::open(config)
        .await
        .expect("the engine opens on PostgreSQL");
    Some(PgEngine {
        engine,
        admin,
        schema,
        dir,
    })
}

impl PgEngine {
    pub(crate) async fn finish(self) {
        self.engine.close().await;
        sqlx::query(sqlx::AssertSqlSafe(format!("DROP SCHEMA {} CASCADE", self.schema)))
            .execute(&self.admin)
            .await
            .expect("the schema is dropped");
        let _ = std::fs::remove_dir_all(self.dir);
    }
}

on_both! {
    async fn the_database_says_which_it_is(storage) {
        let state = storage.database_state().await.unwrap();
        assert_eq!(state.backend == "PostgreSQL", storage.on_postgres());
        assert!(state.version.starts_with(|first: char| first.is_ascii_digit()), "{}", state.version);
        assert!(state.bytes > 0 && state.connections > 0 && state.connections <= state.connection_limit, "{state:?}");
        assert!(storage.optimize().await.unwrap()[0].starts_with("query statistics refreshed"));
        let steps = storage.migration_states().await.unwrap();
        assert!(steps.len() > 1 && steps[0].version > steps[1].version);
        assert!(steps.iter().all(|step| step.applied_at.is_some()), "{steps:?}");
    }
}

#[tokio::test]
async fn an_older_postgres_database_opens_as_it_is_before_it_is_updated() {
    let Some((url, admin, schema)) = schema_address().await else {
        return;
    };
    let dir = std::env::temp_dir().join(format!("repomemo-pg-{}", uuid::Uuid::new_v4()));
    let config = || {
        let mut config = StorageConfig::new(&dir);
        config.database_url = Some(url.clone());
        config.postgres.allow_superuser = true;
        config
    };
    assert!(
        StorageEngine::open_before_upgrade(config()).await.unwrap().is_none(),
        "it is new"
    );
    StorageEngine::open(config()).await.unwrap().close().await;
    assert!(
        StorageEngine::open_before_upgrade(config()).await.unwrap().is_none(),
        "it is up to date"
    );
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "DELETE FROM {schema}._sqlx_migrations WHERE version = (SELECT MAX(version) FROM {schema}._sqlx_migrations)"
    )))
    .execute(&admin)
    .await
    .unwrap();
    let before = StorageEngine::open_before_upgrade(config())
        .await
        .unwrap()
        .expect("it is behind");
    before.close().await;
    sqlx::query(sqlx::AssertSqlSafe(format!("DROP SCHEMA {schema} CASCADE")))
        .execute(&admin)
        .await
        .unwrap();
    let _ = std::fs::remove_dir_all(dir);
}

#[tokio::test]
async fn a_server_moves_from_sqlite_to_postgres_whole_or_not_at_all() {
    let Some((url, admin, schema)) = schema_address().await else {
        return;
    };
    let (source, dir) = sqlite_engine().await;
    let (_, workspace, file) = person_workspace_file(&source, "Harbour study").await;
    add_passage(
        &source,
        &workspace,
        &file,
        "Harbour",
        "Résumé of the harbour\u{0} study",
    )
    .await;
    let before = source.system_statistics().await.unwrap();
    let quiet = &mut |_: String| {};

    let plan = super::plan_move(&dir, &url, true).await.unwrap();
    assert!(plan.problems.is_empty(), "{plan:?}");
    assert!(plan.tables.contains(&("users".to_owned(), 1)), "{plan:?}");
    let refused = super::move_to_postgres(&dir, &url, true, quiet).await.unwrap_err();
    assert!(refused.to_string().contains("Stop the server"), "{refused:#}");

    // A row whose reference leads nowhere stops the move at its very end; once it is gone, the same move starts again.
    let mut raw = source.db.writer().acquire().await.unwrap();
    sqlx::query("PRAGMA foreign_keys = OFF")
        .execute(&mut *raw)
        .await
        .unwrap();
    sqlx::query("UPDATE artifacts SET workspace_id = 'nowhere'")
        .execute(&mut *raw)
        .await
        .unwrap();
    drop(raw);
    source.close().await;
    let refused = super::move_to_postgres(&dir, &url, true, quiet).await.unwrap_err();
    assert!(refused.to_string().contains("leads nowhere"), "{refused:#}");
    let options = sqlx::sqlite::SqliteConnectOptions::new().filename(dir.join("repomemo.sqlite"));
    let repair = sqlx::SqlitePool::connect_with(options).await.unwrap();
    sqlx::query("UPDATE artifacts SET workspace_id = ?1")
        .bind(&workspace)
        .execute(&repair)
        .await
        .unwrap();
    repair.close().await;

    let moved = super::move_to_postgres(&dir, &url, true, quiet).await.unwrap();
    assert_eq!((moved.tables, moved.cleaned_texts), (plan.tables.len(), 1));
    let again = super::plan_move(&dir, &url, true).await.unwrap();
    assert!(again.problems[0].contains("1 accounts"), "{again:?}");

    let mut config = StorageConfig::new(&dir);
    config.database_url = Some(url);
    config.postgres.allow_superuser = true;
    let engine = StorageEngine::open(config).await.unwrap();
    let after = engine.system_statistics().await.unwrap();
    assert_eq!(
        (after.workspace_count, after.artifact_count, after.user_count),
        (before.workspace_count, before.artifact_count, before.user_count)
    );
    let hits: i64 = engine
        .db
        .read("SELECT COUNT(*) FROM chunks WHERE words @@ to_tsquery('repomemo', 'resume')")
        .scalar()
        .await
        .unwrap();
    assert_eq!(hits, 1, "the search columns are filled by the copy");
    PgEngine {
        engine,
        admin,
        schema,
        dir,
    }
    .finish()
    .await;
}

/// Sends a workspace of `from` to a new workspace of `to`, as an archive does: the records as JSON, and each stored file. Returns
/// what was sent and the workspace it became.
async fn send(
    from: &StorageEngine,
    workspace: &str,
    to: &StorageEngine,
) -> (repomemo_domain::WorkspaceArchiveData, String) {
    let sent = from.export_workspace_data(workspace).await.unwrap();
    for (hash, _) in sent.stored_files() {
        let bytes = from.read_blob(hash).await.unwrap();
        to.store_blob(hash, &bytes, None).await.unwrap();
    }
    let read = serde_json::from_slice(&serde_json::to_vec(&sent).unwrap()).unwrap();
    let person = match to.find_user_by_email("mover@example.com").await.unwrap() {
        Some(user) => user.id,
        None => to.create_user("mover@example.com", "Mover", "hash").await.unwrap().id,
    };
    let there = to.create_workspace("Arrived").await.unwrap().id;
    to.import_workspace_data(&there, &person, &read).await.unwrap();
    (sent, there)
}

/// With a PostgreSQL named, an archive goes there and comes back; without one, both servers are on SQLite.
#[tokio::test]
async fn an_archive_crosses_between_databases_with_nothing_lost() {
    let (first, dir) = sqlite_engine().await;
    let (_, workspace, file) = person_workspace_file(&first, "Étude du port ☕.md").await;
    first.create_folder(&workspace, None, "Études", None).await.unwrap();
    first
        .create_memory_card(&workspace, "L’accès", "Fermé à 18 h.", "user", Some(0.25), &[])
        .await
        .unwrap();
    first
        .create_glossary_term(
            &workspace,
            "Quai",
            &["Dock".to_owned()],
            "Où l’on accoste.",
            &[],
            true,
            None,
        )
        .await
        .unwrap();
    // Somebody who left, and whose name was taken off what they wrote.
    let gone = first
        .create_user("gone@example.com", "Gone Person", "hash")
        .await
        .unwrap()
        .id;
    first
        .create_artifact_comment(&workspace, &file, &gone, "À relire")
        .await
        .unwrap();
    first.deactivate_user(&gone).await.unwrap();
    first.anonymize_user(&gone).await.unwrap();

    let postgres = postgres_engine().await;
    let (other, other_dir) = sqlite_engine().await;
    let second = postgres.as_ref().map_or(&other, |found| &found.engine);
    let (sent, there) = send(&first, &workspace, second).await;
    let (returned, back) = send(second, &there, &first).await;
    let last = first.export_workspace_data(&back).await.unwrap();

    let text = serde_json::to_string(&sent).unwrap();
    assert!(
        !text.contains("Gone Person") && !text.contains("gone@example.com") && !text.contains("anonymized.invalid")
    );
    assert_eq!(sent.comments[0].author.email, None);
    // Everything but the ids, which are new on every server, and the names a comment or a card gathers on its way.
    let kept = |data: &repomemo_domain::WorkspaceArchiveData| {
        let artifact = &data.artifacts[0];
        let card = &data.memory_cards[0];
        let term = &data.work.glossary[0];
        (
            data.counts(0),
            data.folders[0].name.clone(),
            (
                artifact.title.clone(),
                artifact.path.clone(),
                artifact.content_hash.clone(),
                artifact.metadata["kept"].clone(),
            ),
            (
                card.title.clone(),
                card.body_markdown.clone(),
                card.confidence,
                card.created_at.clone(),
            ),
            (term.term.clone(), term.synonyms.clone(), term.definition.clone()),
        )
    };
    assert_eq!(kept(&sent), kept(&returned));
    assert_eq!(kept(&sent), kept(&last));
    assert!(last.comments[0].body.contains("À relire"), "{}", last.comments[0].body);

    if let Some(postgres) = postgres {
        postgres.finish().await;
    }
    other.close().await;
    first.close().await;
    let _ = std::fs::remove_dir_all(other_dir);
    let _ = std::fs::remove_dir_all(dir);
}

/// Needs `pg_dump` and `pg_restore`, of the database's version or later, on the `PATH`.
#[tokio::test]
async fn a_dump_of_postgres_is_restored_into_an_empty_schema() {
    let Some((url, admin, schema)) = schema_address().await else {
        return;
    };
    let dir = std::env::temp_dir().join(format!("repomemo-pg-{}", uuid::Uuid::new_v4()));
    let open = || {
        let mut config = StorageConfig::new(&dir);
        config.database_url = Some(url.clone());
        config.postgres.allow_superuser = true;
        StorageEngine::open(config)
    };
    let engine = open().await.unwrap();
    let (_, workspace, file) = person_workspace_file(&engine, "Harbour study").await;
    add_passage(&engine, &workspace, &file, "Harbour", "Résumé of the harbour study").await;
    let before = engine.system_statistics().await.unwrap();
    let dump = dir.join("database.pgdump");
    assert_eq!(engine.snapshot_database(&dump).await.unwrap(), Some(schema.clone()));

    let refused = super::restore_postgres(&url, true, &schema, &dump).await.unwrap_err();
    assert!(refused.to_string().contains("holds a RepoMemo already"), "{refused:#}");
    engine.close().await;
    for step in ["DROP SCHEMA {} CASCADE", "CREATE SCHEMA {}"] {
        sqlx::query(sqlx::AssertSqlSafe(step.replace("{}", &schema)))
            .execute(&admin)
            .await
            .unwrap();
    }

    // A dump that is cut short, and a statement the database refuses, leave it as it was.
    let tables = || async {
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM pg_tables WHERE schemaname = $1")
            .bind(&schema)
            .fetch_one(&admin)
            .await
            .unwrap()
    };
    let cut = dir.join("cut.pgdump");
    let whole = std::fs::read(&dump).unwrap();
    std::fs::write(&cut, &whole[..whole.len() * 3 / 4]).unwrap();
    let error = super::restore_postgres(&url, true, &schema, &cut).await.unwrap_err();
    assert!(format!("{error:#}").contains("pg_restore failed"), "{error:#}");
    assert_eq!(tables().await, 0);
    let in_the_way = format!("{schema}.users");
    sqlx::query(sqlx::AssertSqlSafe(format!("CREATE TABLE {in_the_way} (id TEXT)")))
        .execute(&admin)
        .await
        .unwrap();
    let error = super::restore_postgres(&url, true, &schema, &dump).await.unwrap_err();
    assert!(format!("{error:#}").contains("already exists"), "{error:#}");
    assert_eq!(tables().await, 1);
    sqlx::query(sqlx::AssertSqlSafe(format!("DROP TABLE {in_the_way}")))
        .execute(&admin)
        .await
        .unwrap();

    super::restore_postgres(&url, true, &schema, &dump).await.unwrap();
    let engine = open().await.unwrap();
    let after = engine.system_statistics().await.unwrap();
    assert_eq!(
        (after.workspace_count, after.artifact_count, after.user_count),
        (before.workspace_count, before.artifact_count, before.user_count)
    );
    let words: i64 = engine
        .db
        .read("SELECT COUNT(*) FROM chunks WHERE words @@ to_tsquery('repomemo', 'resume')")
        .scalar()
        .await
        .unwrap();
    assert_eq!(words, 1, "the search columns are there again");
    PgEngine {
        engine,
        admin,
        schema,
        dir,
    }
    .finish()
    .await;
}

/// Accounts, sessions, two-step sign-in and the deactivation of an account, one after the other. It runs on SQLite and on
/// PostgreSQL, and must give the same answers.
async fn sign_in_flow(storage: &StorageEngine) {
    let user = storage.create_user("Flow@Example.com", " Flo ", "hash").await.unwrap();
    assert_eq!(storage.count_users().await.unwrap(), 1);
    assert_eq!(
        storage
            .find_user_for_auth("flow@example.com")
            .await
            .unwrap()
            .unwrap()
            .user
            .id,
        user.id
    );
    assert_eq!(storage.find_user(&user.id).await.unwrap().unwrap().display_name, "Flo");
    assert_eq!(
        storage
            .find_user_by_email("FLOW@example.com")
            .await
            .unwrap()
            .unwrap()
            .id,
        user.id
    );
    assert!(storage.create_user("flow@example.com", "Again", "hash").await.is_err());
    assert!(storage
        .get_user_profile(&user.id)
        .await
        .unwrap()
        .unwrap()
        .last_connected_at
        .is_none());
    storage.touch_user_connection(&user.id).await.unwrap();
    assert!(storage
        .get_user_profile(&user.id)
        .await
        .unwrap()
        .unwrap()
        .last_connected_at
        .is_some());
    assert_eq!(
        storage
            .update_user_display_name(&user.id, "Florence")
            .await
            .unwrap()
            .display_name,
        "Florence"
    );
    storage.update_user_password(&user.id, "other-hash").await.unwrap();
    assert_eq!(
        storage
            .find_user_for_auth("flow@example.com")
            .await
            .unwrap()
            .unwrap()
            .password_hash,
        "other-hash"
    );

    assert_eq!(storage.user_time_zone(&user.id).await.unwrap(), None);
    storage
        .set_user_time_zone(&user.id, "Europe/Paris", true)
        .await
        .unwrap();
    storage.set_user_time_zone(&user.id, "Asia/Tokyo", true).await.unwrap();
    assert_eq!(
        storage.user_time_zone(&user.id).await.unwrap().as_deref(),
        Some("Europe/Paris")
    );

    assert!(storage.get_user_avatar(&user.id).await.unwrap().is_none());
    storage
        .set_user_avatar(&user.id, "image/png", &[0, 1, 2, 255])
        .await
        .unwrap();
    storage
        .set_user_avatar(&user.id, "image/png", &[9, 8, 7])
        .await
        .unwrap();
    assert_eq!(
        storage.get_user_avatar(&user.id).await.unwrap(),
        Some(("image/png".to_owned(), vec![9, 8, 7]))
    );
    storage.delete_user_avatar(&user.id).await.unwrap();
    assert!(storage.get_user_avatar(&user.id).await.unwrap().is_none());
    let other = storage.create_user("other@example.com", "Other", "hash").await.unwrap();
    assert!(!storage.users_share_a_group(&user.id, &other.id).await.unwrap());

    // Sessions.
    let first = storage.create_refresh_token(&user.id, 30).await.unwrap();
    assert_eq!(
        storage.refresh_token_user(&first).await.unwrap().as_deref(),
        Some(user.id.as_str())
    );
    let listed = storage.list_refresh_sessions(&user.id, Some(&first)).await.unwrap();
    assert_eq!(listed.len(), 1);
    assert!(listed[0].3);
    assert!(!storage.list_refresh_sessions(&user.id, None).await.unwrap()[0].3);
    assert!(!storage.end_refresh_session(&other.id, listed[0].0).await.unwrap());
    assert!(storage.end_refresh_session(&user.id, listed[0].0).await.unwrap());
    assert!(!storage.end_refresh_session(&user.id, listed[0].0).await.unwrap());
    assert_eq!(
        storage.consume_refresh_token(&first).await.unwrap(),
        crate::RefreshOutcome::Refused
    );
    let second = storage.create_refresh_token(&user.id, 30).await.unwrap();
    assert_eq!(
        storage.consume_refresh_token(&second).await.unwrap(),
        crate::RefreshOutcome::Rotated(user.id.clone())
    );
    assert_eq!(
        storage.consume_refresh_token(&second).await.unwrap(),
        crate::RefreshOutcome::JustRotated
    );
    let version = storage.user_session_version(&user.id).await.unwrap().unwrap();
    assert_eq!(storage.end_user_sessions(&user.id).await.unwrap(), version + 1);
    assert_eq!(storage.end_all_sessions().await.unwrap(), 2);
    storage.revoke_refresh_token(&second).await.unwrap();
    assert_eq!(
        storage
            .purge_expired_refresh_tokens("9999-01-01T00:00:00+00:00")
            .await
            .unwrap(),
        2
    );

    // Two-step sign-in.
    assert_eq!(storage.mfa_status(&user.id).await.unwrap(), (false, 0));
    storage.begin_mfa(&user.id, "JBSWY3DPEHPK3PXP").await.unwrap();
    assert_eq!(storage.mfa_status(&user.id).await.unwrap(), (false, 0));
    let (secret, enabled, _) = storage.mfa_secret(&user.id).await.unwrap().unwrap();
    assert_eq!((secret.as_str(), enabled), ("JBSWY3DPEHPK3PXP", false));
    let raw: String = storage
        .db
        .read("SELECT secret FROM user_mfa WHERE user_id = ?1")
        .bind(&user.id)
        .scalar()
        .await
        .unwrap();
    assert!(!raw.contains("JBSWY3DPEHPK3PXP"));
    let hashes = vec![
        crate::mfa::recovery_code_hash("AAAAA-BBBBB"),
        crate::mfa::recovery_code_hash("ccccc-ddddd"),
    ];
    assert!(storage.enable_mfa(&user.id, 100, &hashes).await.unwrap());
    assert!(!storage.enable_mfa(&user.id, 101, &hashes).await.unwrap());
    assert_eq!(storage.mfa_status(&user.id).await.unwrap(), (true, 2));
    assert!(storage.two_step_state(&user.id).await.unwrap().unwrap().1);
    assert!(!storage.two_step_state(&other.id).await.unwrap().unwrap().1);
    assert!(storage.two_step_state("nobody").await.unwrap().is_none());
    assert!(storage.begin_mfa(&user.id, "OTHER").await.is_err());
    assert!(!storage.accept_mfa_step(&user.id, 100).await.unwrap());
    assert!(storage.accept_mfa_step(&user.id, 101).await.unwrap());
    assert!(!storage.accept_mfa_step(&user.id, 101).await.unwrap());
    assert!(storage
        .use_recovery_code(&user.id, &crate::mfa::recovery_code_hash("aaaaabbbbb"))
        .await
        .unwrap());
    assert!(!storage
        .use_recovery_code(&user.id, &crate::mfa::recovery_code_hash("AAAAA-BBBBB"))
        .await
        .unwrap());
    assert_eq!(storage.mfa_status(&user.id).await.unwrap(), (true, 1));
    storage
        .replace_recovery_codes(&user.id, &[crate::mfa::recovery_code_hash("NEWCO-DE123")])
        .await
        .unwrap();
    assert!(!storage
        .use_recovery_code(&user.id, &crate::mfa::recovery_code_hash("ccccc-ddddd"))
        .await
        .unwrap());
    assert!(storage.disable_mfa(&user.id).await.unwrap());
    assert!(!storage.disable_mfa(&user.id).await.unwrap());

    // Leaving: what the account owns and holds, deactivating, coming back, and anonymizing.
    assert!(!storage.is_deactivated(&user.id).await.unwrap());
    assert!(storage.owned_places(&user.id).await.unwrap().is_empty());
    let preview = storage.offboarding_preview(&user.id).await.unwrap();
    assert_eq!(preview["open_tasks"], 0);
    assert_eq!(
        storage
            .offboarding_remaining(&user.id, "2000-01-01T00:00:00+00:00")
            .await
            .unwrap()["owned"],
        0
    );
    assert!(storage
        .task_handover_blockers(&user.id, &other.id)
        .await
        .unwrap()
        .is_empty());
    assert_eq!(storage.reassign_open_tasks(&user.id, &other.id).await.unwrap(), 0);
    assert_eq!(storage.other_active_system_admins(&user.id).await.unwrap(), 0);
    assert!(storage.deactivate_user(&user.id).await.unwrap().is_some());
    assert!(storage.deactivate_user(&user.id).await.unwrap().is_none());
    assert!(storage.deactivate_user("nobody").await.is_err());
    assert!(storage.is_deactivated(&user.id).await.unwrap());
    assert!(storage.reactivate_user(&user.id).await.unwrap());
    assert!(!storage.reactivate_user(&user.id).await.unwrap());
    assert!(storage.anonymize_user(&user.id).await.is_err());
    storage.deactivate_user(&user.id).await.unwrap();
    storage.anonymize_user(&user.id).await.unwrap();
    assert!(storage.is_anonymized(&user.id).await.unwrap());
    assert!(storage.anonymize_user(&user.id).await.is_err());
    assert_eq!(
        storage.find_user(&user.id).await.unwrap().unwrap().display_name,
        crate::accounts::FORMER_MEMBER
    );
}

#[tokio::test]
async fn sign_in_flow_on_sqlite() {
    let dir = std::env::temp_dir().join(format!("repomemo-flow-{}", uuid::Uuid::new_v4()));
    let storage = StorageEngine::open(StorageConfig::new(&dir)).await.unwrap();
    sign_in_flow(&storage).await;
    storage.close().await;
    let _ = std::fs::remove_dir_all(dir);
}

#[tokio::test]
async fn postgres_sign_in_flow() {
    let Some(pg) = postgres_engine().await else {
        return;
    };
    sign_in_flow(&pg.engine).await;
    pg.finish().await;
}

/// A document called `title`, stored in a workspace as an upload. Returns its id.
pub(crate) async fn add_file(storage: &StorageEngine, workspace: &str, title: &str) -> String {
    let source = storage
        .create_or_get_source(workspace, SourceType::Upload, "Uploads", None)
        .await
        .unwrap();
    let hash = StorageEngine::content_hash(title.as_bytes());
    storage
        .store_blob(&hash, title.as_bytes(), Some("text/markdown"))
        .await
        .unwrap();
    let file = NewArtifact {
        workspace_id: workspace.to_owned(),
        source_id: source.id,
        artifact_type: ArtifactType::MarkdownDoc,
        title: title.to_owned(),
        path: title.to_owned(),
        content_hash: hash,
        mime_type: Some("text/markdown".to_owned()),
        language: None,
        size_bytes: 4,
        metadata: serde_json::json!({ "kept": true }),
    };
    storage.store_artifact(file).await.unwrap().artifact.id
}

/// Indexes a file with one passage under a heading, and one symbol.
pub(crate) async fn add_passage(storage: &StorageEngine, workspace: &str, file: &str, heading: &str, text: &str) {
    let passage = Chunk {
        id: String::new(),
        artifact_id: file.to_owned(),
        workspace_id: workspace.to_owned(),
        chunk_index: 0,
        text: text.to_owned(),
        token_count: None,
        start_line: Some(1),
        end_line: Some(9),
        heading_path: Some(heading.to_owned()),
        content_hash: StorageEngine::content_hash(text.as_bytes()),
        embedding_status: "not_configured".to_owned(),
        metadata: serde_json::json!({}),
    };
    let symbol = Symbol {
        id: String::new(),
        artifact_id: file.to_owned(),
        workspace_id: workspace.to_owned(),
        kind: SymbolKind::Function,
        name: "retrieve_artifact".to_owned(),
        signature: None,
        start_line: Some(7),
        end_line: Some(9),
        metadata: serde_json::json!({}),
    };
    storage
        .replace_artifact_index(file, vec![passage], vec![symbol], 0)
        .await
        .unwrap();
}

/// What a test of something that hangs on a file starts from: a person, a workspace and a document in it. Returns their ids.
pub(crate) async fn person_workspace_file(storage: &StorageEngine, title: &str) -> (String, String, String) {
    let user = storage.create_user("me@example.com", "Me", "hash").await.unwrap().id;
    let workspace = storage.create_workspace("Files").await.unwrap().id;
    let file = add_file(storage, &workspace, title).await;
    (user, workspace, file)
}

/// The id columns no constraint covers, each with why (V0.12.124).
const WITHOUT_A_CONSTRAINT: &[(&str, &str, &str)] = &[
    ("agent_runs", "provider_id", "a run keeps the provider it used after that is removed"),
    ("artifacts", "folder_id", "SQLite would have to make the table, and all that hangs from it, again; the files of a folder are deleted before it"),
    ("artifacts", "kind_set_by", "as folder_id; nobody's account is ever deleted, only anonymized"),
    ("assistant_conversations", "cairn_model_id", "a chat whose model is gone falls back to the default"),
    ("cairn_abilities", "source_playbook_id", "says where an ability came from, after the playbook too"),
    ("cairn_briefs", "job_id", "finished jobs are pruned; the brief stays"),
    ("cairn_models", "model_id", "the provider's own name for the model"),
    ("connector_items", "external_id", "the tracker's own id"),
    ("identity_group_grants", "target_id", "an organization or a workspace, by kind"),
    ("indexing_jobs", "artifact_id", "a job without its file would be taken for one of the whole workspace"),
    ("invitations", "target_id", "an organization or a workspace, by kind"),
    ("links", "from_id", "a card or a file, by kind"),
    ("links", "to_id", "a card, a file or a passage, by kind"),
    ("links", "created_by", "user, import or a rule, not an account"),
    ("organization_templates", "template_id", "the name a template gives itself"),
    ("outbound_deliveries", "event_id", "the id the receiver sees; events are not kept"),
    ("project_references", "target_id", "a card or a file, by kind"),
    ("project_update_links", "target_id", "of several kinds, and kept as published"),
    ("refresh_tokens", "reauth_by", "a time, not a person"),
    ("review_assignments", "item_id", "a card or a file, by kind"),
    ("review_reminders", "item_id", "a card or a file, by kind"),
    ("review_snoozes", "item_id", "a card or a file, by kind"),
    ("search_feedback", "resolution_id", "a card or a file, by kind"),
    ("search_names", "workspace_id", "a search table, filled by triggers"),
    ("search_names", "artifact_id", "a search table, filled by triggers"),
    ("search_names", "symbol_id", "a search table, filled by triggers"),
    ("task_references", "target_id", "a card or a file, by kind"),
    ("trash_items", "item_id", "a card or a file, by kind"),
    ("webhook_deliveries", "delivery_id", "the sender's own id"),
    ("workspace_activity", "subject_id", "of many kinds, and kept after its subject"),
    ("workspace_changes", "item_id", "of four kinds, and kept after it is gone"),
];

#[tokio::test]
async fn every_id_column_has_a_constraint_or_a_reason() {
    let sqlite = sqlx::SqlitePool::connect("sqlite::memory:").await.unwrap();
    super::MIGRATOR.run(&sqlite).await.unwrap();
    let found: std::collections::BTreeSet<(String, String)> = sqlx::query_as(
        r#"SELECT tables.name, columns.name FROM sqlite_master AS tables JOIN pragma_table_info(tables.name) AS columns 
         WHERE tables.type = 'table' AND tables.name NOT LIKE '%fts%' AND tables.name NOT LIKE 'sqlite_%' 
           AND (columns.name LIKE '%\_id' ESCAPE '\' OR columns.name LIKE '%\_by' ESCAPE '\') 
           AND columns.name NOT IN (SELECT "from" FROM pragma_foreign_key_list(tables.name))"#,
    )
    .fetch_all(&sqlite)
    .await
    .unwrap()
    .into_iter()
    .collect();
    let explained = WITHOUT_A_CONSTRAINT
        .iter()
        .map(|(table, column, _)| ((*table).to_owned(), (*column).to_owned()))
        .collect();
    assert_eq!(
        found, explained,
        "declare the reference in a migration, or give the reason above"
    );
}

on_both! {
    async fn a_file_that_is_gone_leaves_no_failure_and_a_folder_goes_with_its_parent(storage) {
        let (_, workspace, file) = person_workspace_file(storage, "guide.md").await;
        storage.record_index_failure(&file, "unreadable", 1).await.unwrap();
        storage.record_index_failure("deleted-meanwhile", "unreadable", 1).await.unwrap();
        assert_eq!(storage.list_index_failures(&workspace).await.unwrap().len(), 1);
        let parent = storage.create_folder(&workspace, None, "Plans", None).await.unwrap().id;
        storage.create_folder(&workspace, Some(&parent), "2026", None).await.unwrap();
        storage.delete_folders(&[parent]).await.unwrap();
        assert!(storage.list_folders(&workspace).await.unwrap().iter().all(|folder| folder.name != "2026"));
    }
}

on_both! {
    async fn a_value_the_product_does_not_know_is_refused_by_the_database(storage) {
        let (user, workspace, file) = person_workspace_file(storage, "guide.md").await;
        add_passage(storage, &workspace, &file, "Guide", "Words").await;
        let task = crate::NewCollaborationTask {
            title: "First".into(), status: "open".into(), priority: "low".into(), ..Default::default()
        };
        storage.create_collaboration_task(&workspace, &user, task).await.unwrap();
        storage.create_indexing_job(&workspace, None, "reading", None).await.unwrap();
        storage.create_invitation("b@example.com", "workspace", &workspace, "viewer", &user, 7).await.unwrap();
        for (table, column, known) in [
            ("artifacts", "type", "runbook"),
            ("sources", "type", "folder"),
            ("symbols", "kind", "class"),
            ("workspace_tasks", "status", "done"),
            ("workspace_tasks", "priority", "high"),
            ("indexing_jobs", "status", "failed"),
            ("invitations", "role", "member"),
        ] {
            let set = |value: &str| storage.db.write(format!("UPDATE {table} SET {column} = '{value}'")).execute();
            assert_eq!(set(known).await.unwrap(), 1, "{table}.{column}");
            assert!(set("nonsense").await.is_err(), "{table}.{column}");
        }
    }
}
