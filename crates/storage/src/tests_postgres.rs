//! What runs against a real PostgreSQL (ADR 0011, V0.11.482). Each test makes a schema of its own in the database named by
//! `REPOMEMO_TEST_DATABASE_URL` and drops it afterwards. Without that setting the tests pass without doing anything.

use std::str::FromStr;

use sqlx::{
    postgres::{PgConnectOptions, PgPool, PgPoolOptions},
    Row,
};

use super::POSTGRES_MIGRATOR;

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
    // The search tables have no twin yet: the full-text ones, and `search_names` (migration 0123), come with the PostgreSQL search.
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
