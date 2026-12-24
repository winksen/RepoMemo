//! Moving the data of a server from SQLite to PostgreSQL (V0.12.120). The stored files, the key and the logs stay where they
//! are: only the database moves.

use sqlx::Row;

use super::*;

/// What a move would copy, and what stands in its way.
#[derive(Debug)]
pub struct MovePlan {
    /// The SQLite file, and its size with its write-ahead log.
    pub source: PathBuf,
    pub bytes: u64,
    /// The PostgreSQL database, without its password.
    pub target: String,
    /// Every table with its number of rows.
    pub tables: Vec<(String, i64)>,
    /// One line each with its fix; empty when the move can start.
    pub problems: Vec<String>,
}

/// Quotes a name for either database.
fn quoted(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}

/// The tables to copy: all but the search tables, which PostgreSQL keeps as columns and indexes, and the migrations' own.
async fn tables_of(source: &mut sqlx::SqliteConnection) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE '%fts%' AND name NOT LIKE 'sqlite_%' \
         AND name NOT IN ('search_names', '_sqlx_migrations') ORDER BY name",
    )
    .fetch_all(source)
    .await
}

/// Reads both databases and changes neither.
pub async fn plan_move(db_dir: &Path, url: &str, allow_superuser: bool) -> Result<MovePlan> {
    let path = db_dir.join(DATABASE_FILE);
    if !path.is_file() {
        bail!("There is no {DATABASE_FILE} in {}", db_dir.display());
    }
    let target = database_name(url)?;
    let size = |name: String| std::fs::metadata(db_dir.join(name)).map_or(0, |metadata| metadata.len());
    let bytes = size(DATABASE_FILE.to_owned()) + size(format!("{DATABASE_FILE}-wal"));

    let mut problems = check_database(url, allow_superuser, false).await?;
    let mut source = sqlx::ConnectOptions::connect(&SqliteConnectOptions::new().filename(&path).read_only(true))
        .await
        .with_context(|| format!("{} could not be opened", path.display()))?;
    let applied: Option<i64> = sqlx::query_scalar("SELECT MAX(version) FROM _sqlx_migrations WHERE success")
        .fetch_one(&mut source)
        .await
        .with_context(|| format!("{} is not a RepoMemo database", path.display()))?;
    let newest = MIGRATOR.iter().map(|migration| migration.version).max();
    if applied != newest {
        problems.push(format!(
            "{DATABASE_FILE} was last used by another version of RepoMemo; start and stop this version of the server on it once"
        ));
    }
    let mut tables = Vec::new();
    for table in tables_of(&mut source).await? {
        let rows = sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT COUNT(*) FROM {}", quoted(&table))))
            .fetch_one(&mut source)
            .await?;
        tables.push((table, rows));
    }
    sqlx::Connection::close(source).await?;

    let mut there = sqlx::ConnectOptions::connect(&url.parse::<sqlx::postgres::PgConnectOptions>()?).await?;
    // A move that was cut off leaves the tables, empty: it can start again.
    let started: bool = sqlx::query("SELECT to_regclass('users') IS NOT NULL")
        .fetch_one(&mut there)
        .await?
        .get(0);
    if started {
        let people: i64 = sqlx::query("SELECT COUNT(*) FROM users")
            .fetch_one(&mut there)
            .await?
            .get(0);
        if people > 0 {
            problems.push(format!(
                "{target} holds a RepoMemo with {people} accounts; name an empty database"
            ));
        }
    }
    Ok(MovePlan {
        source: path,
        bytes,
        target,
        tables,
        problems,
    })
}
