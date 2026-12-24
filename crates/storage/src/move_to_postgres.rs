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

/// Rows read and sent at a time.
const BATCH_ROWS: usize = 200;

/// The values of one column of a batch.
enum Values {
    Text(Vec<Option<String>>),
    Integer(Vec<Option<i64>>),
    Real(Vec<Option<f64>>),
    Bytes(Vec<Option<Vec<u8>>>),
}

const IN_USE: &str = "The SQLite database is in use. Stop the server, then try again";

struct Column {
    name: String,
    /// The type of the PostgreSQL column: `text`, `bigint`, `double precision` or `bytea`.
    kind: String,
}

impl Column {
    fn values(&self) -> Result<Values> {
        Ok(match self.kind.as_str() {
            "text" => Values::Text(Vec::new()),
            "bigint" => Values::Integer(Vec::new()),
            "double precision" => Values::Real(Vec::new()),
            "bytea" => Values::Bytes(Vec::new()),
            other => bail!("the column {} has the type {other}, which cannot be copied", self.name),
        })
    }
}

/// A sum over the rows of a table that does not depend on their order.
#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
struct Digest {
    rows: u64,
    sum: u128,
}

impl Digest {
    /// Adds one row, given the bytes of each of its values.
    fn add(&mut self, row: &[u8]) {
        let hash = ring::digest::digest(&ring::digest::SHA256, row);
        let mut half = [0_u8; 16];
        half.copy_from_slice(&hash.as_ref()[..16]);
        self.rows += 1;
        self.sum = self.sum.wrapping_add(u128::from_be_bytes(half));
    }
}

/// Adds a value to the bytes a row is hashed as: a length first, so two rows never read the same.
fn note(row: &mut Vec<u8>, value: Option<&[u8]>) {
    match value {
        None => row.push(0),
        Some(value) => {
            row.push(1);
            row.extend_from_slice(&(value.len() as u64).to_be_bytes());
            row.extend_from_slice(value);
        }
    }
}

/// Reads column `at` of a row of either database into `$values` and into the bytes of the row. `$text` is applied to texts.
macro_rules! take {
    ($row:expr, $at:expr, $values:expr, $bytes:expr, $text:expr) => {
        match $values {
            Values::Text(values) => {
                let value = $row.try_get::<Option<String>, _>($at)?.map($text);
                note($bytes, value.as_deref().map(str::as_bytes));
                values.push(value);
            }
            Values::Integer(values) => {
                let value = $row.try_get::<Option<i64>, _>($at)?;
                note($bytes, value.map(i64::to_be_bytes).as_ref().map(<[u8; 8]>::as_slice));
                values.push(value);
            }
            Values::Real(values) => {
                let value = $row.try_get::<Option<f64>, _>($at)?;
                note($bytes, value.map(f64::to_be_bytes).as_ref().map(<[u8; 8]>::as_slice));
                values.push(value);
            }
            Values::Bytes(values) => {
                let value = $row.try_get::<Option<Vec<u8>>, _>($at)?;
                note($bytes, value.as_deref());
                values.push(value);
            }
        }
    };
}

/// What a move did.
#[derive(Debug)]
pub struct Moved {
    pub tables: usize,
    pub rows: u64,
    /// Texts that held a NUL character, which PostgreSQL does not store: it was taken out.
    pub cleaned_texts: u64,
}

/// Copies every table of the SQLite database in `db_dir` into the database at `url`, reads the copy back and compares it.
///
/// The copy is one transaction: a move that is cut off leaves nothing behind and can start again. The SQLite file is only
/// read, and is locked meanwhile, so the server must be stopped. `said` is told of each table.
pub async fn move_to_postgres(
    db_dir: &Path,
    url: &str,
    allow_superuser: bool,
    said: &mut (dyn FnMut(String) + Send),
) -> Result<Moved> {
    let plan = plan_move(db_dir, url, allow_superuser).await?;
    if !plan.problems.is_empty() {
        bail!("Nothing was copied: {}", plan.problems.join("; "));
    }
    // A server keeps its connections open, so this lock is refused while one runs.
    let mut source = sqlx::ConnectOptions::connect(
        &SqliteConnectOptions::new()
            .filename(&plan.source)
            .locking_mode(sqlx::sqlite::SqliteLockingMode::Exclusive)
            .busy_timeout(std::time::Duration::from_secs(2)),
    )
    .await
    .context(IN_USE)?;
    sqlx::query("BEGIN IMMEDIATE")
        .execute(&mut source)
        .await
        .context(IN_USE)?;

    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(1)
        .connect(url)
        .await?;
    engine::migrate_postgres(&pool, &plan.target).await?;
    let mut target = pool.begin().await?;
    // The references between tables are taken off, so that the order of the copy does not matter, and put back at the end, when
    // PostgreSQL checks every row against them.
    let references: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT quote_ident(relname), quote_ident(conname), pg_get_constraintdef(pg_constraint.oid) \
         FROM pg_constraint JOIN pg_class ON pg_class.oid = conrelid \
         WHERE contype = 'f' AND pg_class.relnamespace = current_schema()::regnamespace ORDER BY 1, 2",
    )
    .fetch_all(&mut *target)
    .await?;
    for (table, name, _) in &references {
        run(&mut target, format!("ALTER TABLE {table} DROP CONSTRAINT {name}")).await?;
    }
    // Triggers would write rows that are copied too.
    let triggers: Vec<String> = sqlx::query_scalar(
        "SELECT DISTINCT quote_ident(relname) FROM pg_trigger JOIN pg_class ON pg_class.oid = tgrelid \
         WHERE NOT tgisinternal AND pg_class.relnamespace = current_schema()::regnamespace ORDER BY 1",
    )
    .fetch_all(&mut *target)
    .await?;
    for table in &triggers {
        run(&mut target, format!("ALTER TABLE {table} DISABLE TRIGGER USER")).await?;
    }

    let mut moved = Moved {
        tables: 0,
        rows: 0,
        cleaned_texts: 0,
    };
    for (table, _) in &plan.tables {
        let columns = columns_of(&mut source, &mut target, table).await?;
        // A migration may have put rows of its own there.
        run(&mut target, format!("DELETE FROM {}", quoted(table))).await?;
        let sent = copy_table(&mut source, &mut target, table, &columns, &mut moved.cleaned_texts)
            .await
            .with_context(|| format!("The table {table} could not be copied, so nothing was"))?;
        let found = digest_of(&mut target, table, &columns).await?;
        if sent != found {
            bail!(
                "The copy of {table} is not the same as its source ({} rows sent, {} found), so nothing was copied",
                sent.rows,
                found.rows
            );
        }
        restart_identities(&mut target, table).await?;
        moved.tables += 1;
        moved.rows += sent.rows;
        said(format!("{table}: {} rows copied and compared", sent.rows));
    }
    for (table, name, definition) in &references {
        run(
            &mut target,
            format!("ALTER TABLE {table} ADD CONSTRAINT {name} {definition}"),
        )
        .await
        .with_context(|| format!("{table} holds rows whose reference leads nowhere, so nothing was copied"))?;
    }
    for table in &triggers {
        run(&mut target, format!("ALTER TABLE {table} ENABLE TRIGGER USER")).await?;
    }
    target.commit().await?;
    run(&mut *pool.acquire().await?, "ANALYZE".to_owned()).await?;
    pool.close().await;
    Ok(moved)
}

async fn run(target: &mut sqlx::PgConnection, sql: String) -> Result<(), sqlx::Error> {
    sqlx::query(sqlx::AssertSqlSafe(sql))
        .persistent(false)
        .execute(target)
        .await?;
    Ok(())
}

/// The columns both databases store. One that only SQLite has would be lost, so it stops the move.
async fn columns_of(
    source: &mut sqlx::SqliteConnection,
    target: &mut sqlx::PgConnection,
    table: &str,
) -> Result<Vec<Column>> {
    let columns = sqlx::query_as::<_, (String, String)>(
        "SELECT column_name::text, data_type::text FROM information_schema.columns \
         WHERE table_schema = current_schema() AND table_name = $1 AND is_generated = 'NEVER' ORDER BY ordinal_position",
    )
    .bind(table)
    .fetch_all(target)
    .await?
    .into_iter()
    .map(|(name, kind)| Column { name, kind })
    .collect::<Vec<_>>();
    let mut here: Vec<String> = sqlx::query_scalar("SELECT name FROM pragma_table_info(?1)")
        .bind(table)
        .fetch_all(source)
        .await?;
    let mut there: Vec<String> = columns.iter().map(|column| column.name.clone()).collect();
    here.sort();
    there.sort();
    if here != there {
        bail!("The table {table} does not have the same columns in both databases, so nothing was copied");
    }
    Ok(columns)
}

fn list(columns: &[Column]) -> String {
    columns
        .iter()
        .map(|column| quoted(&column.name))
        .collect::<Vec<_>>()
        .join(", ")
}

async fn copy_table(
    source: &mut sqlx::SqliteConnection,
    target: &mut sqlx::PgConnection,
    table: &str,
    columns: &[Column],
    cleaned_texts: &mut u64,
) -> Result<Digest> {
    let names = list(columns);
    let arrays = columns
        .iter()
        .enumerate()
        .map(|(at, column)| format!("${}::{}[]", at + 1, column.kind))
        .collect::<Vec<_>>()
        .join(", ");
    let insert = format!("INSERT INTO {} ({names}) SELECT * FROM UNNEST({arrays})", quoted(table));
    let select = format!(
        "SELECT {names}, rowid FROM {} WHERE rowid > ?1 ORDER BY rowid LIMIT {BATCH_ROWS}",
        quoted(table)
    );
    let mut digest = Digest::default();
    let mut after = i64::MIN;
    loop {
        let rows = sqlx::query(sqlx::AssertSqlSafe(select.clone()))
            .bind(after)
            .fetch_all(&mut *source)
            .await?;
        let Some(last) = rows.last() else {
            return Ok(digest);
        };
        after = last.try_get(columns.len())?;
        let mut batch = columns.iter().map(Column::values).collect::<Result<Vec<_>>>()?;
        for row in &rows {
            let mut bytes = Vec::new();
            for (at, values) in batch.iter_mut().enumerate() {
                take!(row, at, values, &mut bytes, |text: String| {
                    if text.contains('\0') {
                        *cleaned_texts += 1;
                        text.replace('\0', "")
                    } else {
                        text
                    }
                });
            }
            digest.add(&bytes);
        }
        let mut statement = sqlx::query(sqlx::AssertSqlSafe(insert.clone()));
        for values in batch {
            statement = match values {
                Values::Text(values) => statement.bind(values),
                Values::Integer(values) => statement.bind(values),
                Values::Real(values) => statement.bind(values),
                Values::Bytes(values) => statement.bind(values),
            };
        }
        statement.execute(&mut *target).await?;
    }
}

async fn digest_of(target: &mut sqlx::PgConnection, table: &str, columns: &[Column]) -> Result<Digest> {
    run(
        target,
        format!(
            "DECLARE copied NO SCROLL CURSOR FOR SELECT {} FROM {}",
            list(columns),
            quoted(table)
        ),
    )
    .await?;
    let mut digest = Digest::default();
    loop {
        // Not kept as a prepared statement: the next table gives it other columns.
        let rows = sqlx::query(sqlx::AssertSqlSafe(format!("FETCH {BATCH_ROWS} FROM copied")))
            .persistent(false)
            .fetch_all(&mut *target)
            .await?;
        if rows.is_empty() {
            break;
        }
        for row in &rows {
            let mut bytes = Vec::new();
            for (at, column) in columns.iter().enumerate() {
                take!(row, at, &mut column.values()?, &mut bytes, |text| text);
            }
            digest.add(&bytes);
        }
    }
    run(target, "CLOSE copied".to_owned()).await?;
    Ok(digest)
}

/// Numbers PostgreSQL gives by itself go on after the ones that were copied.
async fn restart_identities(target: &mut sqlx::PgConnection, table: &str) -> Result<()> {
    let columns: Vec<String> = sqlx::query_scalar(
        "SELECT column_name::text FROM information_schema.columns \
         WHERE table_schema = current_schema() AND table_name = $1 AND is_identity = 'YES'",
    )
    .bind(table)
    .fetch_all(&mut *target)
    .await?;
    for column in columns {
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "SELECT setval(pg_get_serial_sequence($1, $2), COALESCE(MAX({0}), 1), MAX({0}) IS NOT NULL) FROM {1}",
            quoted(&column),
            quoted(table)
        )))
        .bind(quoted(table))
        .bind(&column)
        .execute(&mut *target)
        .await?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_digest_does_not_depend_on_the_order_and_sees_every_change() {
        let digest = |rows: &[&[Option<&str>]]| {
            let mut digest = Digest::default();
            for values in rows {
                let mut bytes = Vec::new();
                for value in *values {
                    note(&mut bytes, value.map(str::as_bytes));
                }
                digest.add(&bytes);
            }
            digest
        };
        let (first, second): ([_; 2], [_; 2]) = ([Some("a"), None], [Some("b"), Some("")]);
        assert_eq!(digest(&[&first, &second]), digest(&[&second, &first]));
        assert_ne!(digest(&[&first]), digest(&[&[None, Some("a")]]));
        assert_ne!(digest(&[&[Some("ab"), Some("")]]), digest(&[&[Some("a"), Some("b")]]));
        assert_ne!(digest(&[&first, &first]), digest(&[&first]));
        assert_ne!(digest(&[&[Some("")]]), digest(&[&[None]]));
    }
}
