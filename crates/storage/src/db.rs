//! The database behind the engine (ADR 0011).
//!
//! `Db` is the one place that knows which database the engine runs on. A module that is ported (see
//! `docs/architecture/postgres-porting.md`) writes its queries once, in SQLite's numbered form (`?1`), through `read`, `write` or a
//! `Tx`, binds plain values, and reads rows through `DbRow`. This file turns that into SQLite or PostgreSQL calls, and no other
//! module can reach a connection of either (V0.12.94).

use std::borrow::Cow;

use repomemo_domain::SharedUser;
use sqlx::{
    postgres::{PgPool, PgRow},
    sqlite::SqliteRow,
    Column as _, Postgres, Row, Sqlite, SqlitePool, Transaction, TypeInfo as _,
};

use crate::dialect::{self, Backend};

/// A value bound to a placeholder. Flags are integers (`1` or `0`), on both databases.
#[derive(Clone)]
pub(crate) enum Val {
    Text(Option<String>),
    Int(Option<i64>),
    Float(Option<f64>),
    Bytes(Option<Vec<u8>>),
}

macro_rules! val_from {
    ($($from:ty => $variant:ident, |$v:ident| $to:expr;)*) => {$(
        impl From<$from> for Val {
            fn from($v: $from) -> Self {
                Val::$variant($to)
            }
        }
    )*};
}

val_from! {
    &str => Text, |v| Some(v.to_owned());
    &String => Text, |v| Some(v.clone());
    String => Text, |v| Some(v);
    Option<&str> => Text, |v| v.map(str::to_owned);
    Option<&String> => Text, |v| v.cloned();
    Option<String> => Text, |v| v;
    i64 => Int, |v| Some(v);
    i32 => Int, |v| Some(i64::from(v));
    u32 => Int, |v| Some(i64::from(v));
    bool => Int, |v| Some(i64::from(v));
    Option<i64> => Int, |v| v;
    f64 => Float, |v| Some(v);
    Option<f64> => Float, |v| v;
    &[u8] => Bytes, |v| Some(v.to_vec());
    Vec<u8> => Bytes, |v| Some(v);
}

/// Bound values: also by reference, for what a caller holds as `&i64` or `&Option<String>`.
impl From<&i64> for Val {
    fn from(v: &i64) -> Self {
        Val::Int(Some(*v))
    }
}

impl From<&Option<String>> for Val {
    fn from(v: &Option<String>) -> Self {
        Val::Text(v.clone())
    }
}

impl From<usize> for Val {
    fn from(v: usize) -> Self {
        Val::Int(i64::try_from(v).ok())
    }
}

/// What one column reads as on both databases: text, a whole or decimal number, bytes, an `Option` of those, or a flag.
pub(crate) trait Column: Sized {
    fn read(row: &DbRow, index: usize) -> Result<Self, sqlx::Error>;
}

macro_rules! column {
    ($($t:ty),+) => {$(
        impl Column for $t {
            fn read(row: &DbRow, index: usize) -> Result<Self, sqlx::Error> {
                match row {
                    DbRow::Sqlite(row) => row.try_get(index),
                    DbRow::Postgres(row) => row.try_get(index),
                }
            }
        }
    )+};
}

column!(String, f64, Vec<u8>, Option<String>, Option<f64>, Option<Vec<u8>>);

/// PostgreSQL gives a number written in the query (`SELECT 1`, `THEN 1 ELSE 0`) four bytes, and a column eight.
impl Column for Option<i64> {
    fn read(row: &DbRow, index: usize) -> Result<Self, sqlx::Error> {
        match row {
            DbRow::Sqlite(row) => row.try_get(index),
            DbRow::Postgres(row) if row.column(index).type_info().name() == "INT4" => {
                Ok(row.try_get::<Option<i32>, _>(index)?.map(i64::from))
            }
            DbRow::Postgres(row) => row.try_get(index),
        }
    }
}

impl Column for i64 {
    fn read(row: &DbRow, index: usize) -> Result<Self, sqlx::Error> {
        Option::<i64>::read(row, index)?.ok_or_else(|| sqlx::Error::ColumnDecode {
            index: index.to_string(),
            source: Box::new(sqlx::error::UnexpectedNullError),
        })
    }
}

/// A flag is a whole number on both, so PostgreSQL never sees its own boolean type.
impl Column for bool {
    fn read(row: &DbRow, index: usize) -> Result<Self, sqlx::Error> {
        Ok(i64::read(row, index)? != 0)
    }
}

/// What a row becomes: a tuple of columns read by position, or a struct that reads its own (`from_row`).
pub(crate) trait FromDbRow: Sized {
    fn from_db_row(row: &DbRow) -> Result<Self, sqlx::Error>;
}

macro_rules! tuple_from_row {
    ($(($($t:ident $i:tt),+))*) => {$(
        impl<$($t: Column),+> FromDbRow for ($($t,)+) {
            fn from_db_row(row: &DbRow) -> Result<Self, sqlx::Error> {
                Ok(($(row.get::<$t>($i)?,)+))
            }
        }
    )*};
}

tuple_from_row! {
    (A 0)
    (A 0, B 1)
    (A 0, B 1, C 2)
    (A 0, B 1, C 2, D 3)
    (A 0, B 1, C 2, D 3, E 4)
    (A 0, B 1, C 2, D 3, E 4, F 5)
    (A 0, B 1, C 2, D 3, E 4, F 5, G 6)
    (A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7)
    (A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8)
    (A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9)
    (A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9, K 10)
    (A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9, K 10, L 11)
}

/// Which column of a row: a position, or a name for a statement with many columns.
pub(crate) trait At {
    fn position(self, row: &DbRow) -> Result<usize, sqlx::Error>;
}

impl At for usize {
    fn position(self, _: &DbRow) -> Result<usize, sqlx::Error> {
        Ok(self)
    }
}

impl At for &str {
    fn position(self, row: &DbRow) -> Result<usize, sqlx::Error> {
        match row {
            DbRow::Sqlite(row) => Ok(row.try_column(self)?.ordinal()),
            DbRow::Postgres(row) => Ok(row.try_column(self)?.ordinal()),
        }
    }
}

/// A row from either database.
pub(crate) enum DbRow {
    Sqlite(SqliteRow),
    Postgres(PgRow),
}

impl DbRow {
    /// How many columns the row has.
    pub(crate) fn len(&self) -> usize {
        match self {
            Self::Sqlite(row) => row.len(),
            Self::Postgres(row) => row.len(),
        }
    }

    /// The value of a column, by its position or by the name the statement gives it.
    pub(crate) fn get<T: Column>(&self, at: impl At) -> Result<T, sqlx::Error> {
        T::read(self, at.position(self)?)
    }

    /// The person in the columns `<prefix>_id`, `<prefix>_name` and `<prefix>_email`, or nobody.
    pub(crate) fn person(&self, prefix: &str) -> Result<Option<SharedUser>, sqlx::Error> {
        let Some(id) = self.get::<Option<String>>(format!("{prefix}_id").as_str())? else {
            return Ok(None);
        };
        Ok(Some(SharedUser {
            id,
            display_name: self.get(format!("{prefix}_name").as_str())?,
            email: self.get(format!("{prefix}_email").as_str())?,
        }))
    }
}

#[derive(Clone)]
enum Pools {
    /// One connection that writes (and runs every transaction), and read-only connections for everything that only looks.
    Sqlite { writer: SqlitePool, reader: SqlitePool },
    /// Connections for requests, whose statements must end soon, and for background work, whose statements may take long.
    Postgres { requests: PgPool, work: PgPool },
}

tokio::task_local! {
    /// Set while a request is served (`for_request`). Work a request spawns is background work.
    static SERVING_A_REQUEST: ();
}

/// Runs the future as a request: on PostgreSQL its statements use the connections with the short statement timeout.
pub async fn for_request<F: std::future::Future>(future: F) -> F::Output {
    SERVING_A_REQUEST.scope((), future).await
}

/// The PostgreSQL connections for what is running now.
fn pool_for<'p>(requests: &'p PgPool, work: &'p PgPool) -> &'p PgPool {
    if SERVING_A_REQUEST.try_with(|()| ()).is_ok() {
        requests
    } else {
        work
    }
}

/// The connections of the engine.
#[derive(Clone)]
pub(crate) struct Db {
    pools: Pools,
}

/// A transaction on either database. Dropping it without `commit` rolls it back.
pub(crate) enum Tx {
    Sqlite(Transaction<'static, Sqlite>),
    Postgres(Transaction<'static, Postgres>),
}

impl Tx {
    pub(crate) fn backend(&self) -> Backend {
        match self {
            Self::Sqlite(_) => Backend::Sqlite,
            Self::Postgres(_) => Backend::Postgres,
        }
    }

    /// A statement that runs inside this transaction.
    pub(crate) fn query<'a>(&'a mut self, sql: impl Into<Cow<'a, str>>) -> Query<'a> {
        let backend = self.backend();
        Query::new(backend, Target::Tx(self), sql)
    }

    /// A statement put together from pieces, inside this transaction.
    pub(crate) fn query_statement(&mut self, statement: Statement) -> Query<'_> {
        let mut query = self.query(statement.sql);
        query.binds = statement.binds;
        query
    }

    /// Keeps other transactions from changing the row `id` of `table`, or taking this lock, until this one ends, so what is read
    /// next stays true until it is written. SQLite has one connection that writes, so its transactions already take turns.
    /// Lock a parent before its children, and never two rows of one table, or two transactions can wait for each other.
    pub(crate) async fn lock(&mut self, table: &'static str, id: &str) -> Result<(), sqlx::Error> {
        if self.backend() == Backend::Postgres {
            self.query(format!("SELECT id FROM {table} WHERE id = ?1 FOR NO KEY UPDATE"))
                .bind(id)
                .fetch_optional()
                .await?;
        }
        Ok(())
    }

    pub(crate) async fn commit(self) -> Result<(), sqlx::Error> {
        match self {
            Self::Sqlite(tx) => tx.commit().await,
            Self::Postgres(tx) => tx.commit().await,
        }
    }
}

/// A piece of scheduled work this process alone does (`Db::exclusive`). Dropping it gives the work back.
pub struct Exclusive {
    _tx: Option<Tx>,
}

enum Target<'a> {
    Read(&'a Db),
    Write(&'a Db),
    Tx(&'a mut Tx),
}

/// A statement put together piece by piece, for filters that come and go. The text is the program's; every value is bound.
pub(crate) struct Statement {
    sql: String,
    binds: Vec<Val>,
}

impl Statement {
    pub(crate) fn new(sql: impl Into<String>) -> Self {
        Self {
            sql: sql.into(),
            binds: Vec::new(),
        }
    }

    pub(crate) fn push(&mut self, sql: impl AsRef<str>) -> &mut Self {
        self.sql.push_str(sql.as_ref());
        self
    }

    /// Binds a value and returns its placeholder, for text that a helper of `dialect` writes.
    pub(crate) fn value(&mut self, value: impl Into<Val>) -> String {
        self.binds.push(value.into());
        format!("?{}", self.binds.len())
    }

    /// Adds the placeholder of a value.
    pub(crate) fn push_bind(&mut self, value: impl Into<Val>) -> &mut Self {
        let placeholder = self.value(value);
        self.push(placeholder)
    }

    /// Adds `(?1, ?2, …)` with the values, which must not be none.
    pub(crate) fn push_list<T: Into<Val>>(&mut self, values: impl IntoIterator<Item = T>) -> &mut Self {
        let placeholders: Vec<_> = values.into_iter().map(|value| self.value(value)).collect();
        self.push(format!("({})", placeholders.join(", ")))
    }

    #[cfg(test)]
    pub(crate) fn sql(&self) -> &str {
        &self.sql
    }
}

/// Whether PostgreSQL ended a statement only because another writer was in its way (a serialization failure or a deadlock), so the
/// same work can succeed when it is done again.
pub(crate) fn lost_to_another_writer(error: &sqlx::Error) -> bool {
    error
        .as_database_error()
        .and_then(|error| error.code())
        .is_some_and(|code| matches!(code.as_ref(), "40001" | "40P01"))
}

/// Whether PostgreSQL ended a statement because it ran longer than its connection allows.
pub(crate) fn ran_too_long(error: &sqlx::Error) -> bool {
    error
        .as_database_error()
        .and_then(|error| error.code())
        .is_some_and(|code| code == "57014")
}

/// Runs one statement of its own again when it lost to another writer, as SQLite's `busy_timeout` waits for its turn.
/// shortcut: a transaction is not run again, its caller gets the error (the server answers "try again"); give `begin` a closure to
/// repeat when that message is seen in practice.
async fn retried<T, F>(mut run: impl FnMut() -> F) -> Result<T, sqlx::Error>
where
    F: std::future::Future<Output = Result<T, sqlx::Error>>,
{
    for wait in [20, 100] {
        match run().await {
            Err(error) if lost_to_another_writer(&error) => {
                tokio::time::sleep(std::time::Duration::from_millis(wait)).await;
            }
            done => return done,
        }
    }
    run().await
}

impl Target<'_> {
    /// How the metrics name the statement.
    fn kind(&self) -> &'static str {
        match self {
            Self::Read(_) => "read",
            Self::Write(_) => "write",
            Self::Tx(_) => "transaction",
        }
    }
}

fn took(kind: &'static str, sql: &str, took: std::time::Duration) {
    repomemo_domain::timings::observe("database", kind, took);
    crate::slow_statements::note(sql, took);
}

/// One statement with its values, run on the connection it was made for.
pub(crate) struct Query<'a> {
    target: Target<'a>,
    sql: Cow<'a, str>,
    binds: Vec<Val>,
}

macro_rules! backend_calls {
    ($name:ident, $database:ty, $row:ty) => {
        mod $name {
            use super::*;

            fn prepare(
                sql: &str,
                binds: Vec<Val>,
            ) -> sqlx::query::Query<'_, $database, <$database as sqlx::Database>::Arguments> {
                let mut query = sqlx::query::<$database>(sqlx::AssertSqlSafe(sql.to_owned()));
                for value in binds {
                    query = match value {
                        Val::Text(v) => query.bind(v),
                        Val::Int(v) => query.bind(v),
                        Val::Float(v) => query.bind(v),
                        Val::Bytes(v) => query.bind(v),
                    };
                }
                query
            }

            pub(super) async fn execute<'e, E: sqlx::Executor<'e, Database = $database>>(
                executor: E,
                sql: &str,
                binds: Vec<Val>,
            ) -> Result<u64, sqlx::Error> {
                Ok(prepare(sql, binds).execute(executor).await?.rows_affected())
            }

            pub(super) async fn fetch_all<'e, E: sqlx::Executor<'e, Database = $database>>(
                executor: E,
                sql: &str,
                binds: Vec<Val>,
            ) -> Result<Vec<$row>, sqlx::Error> {
                prepare(sql, binds).fetch_all(executor).await
            }

            pub(super) async fn fetch_optional<'e, E: sqlx::Executor<'e, Database = $database>>(
                executor: E,
                sql: &str,
                binds: Vec<Val>,
            ) -> Result<Option<$row>, sqlx::Error> {
                prepare(sql, binds).fetch_optional(executor).await
            }
        }
    };
}

backend_calls!(on_sqlite, Sqlite, SqliteRow);
backend_calls!(on_postgres, Postgres, PgRow);

impl<'a> Query<'a> {
    /// `sql` is text of the program (a literal, or built from helpers of `dialect`), never text from a request.
    fn new(backend: Backend, target: Target<'a>, sql: impl Into<Cow<'a, str>>) -> Self {
        let sql = match sql.into() {
            Cow::Borrowed(text) => dialect::sql(backend, text),
            Cow::Owned(text) => Cow::Owned(dialect::sql(backend, &text).into_owned()),
        };
        Self {
            target,
            sql,
            binds: Vec::new(),
        }
    }

    pub(crate) fn bind(mut self, value: impl Into<Val>) -> Self {
        self.binds.push(value.into());
        self
    }

    /// Runs the statement and returns how many rows it changed.
    pub(crate) async fn execute(self) -> Result<u64, sqlx::Error> {
        let started = std::time::Instant::now();
        let kind = self.target.kind();
        let done = Self::execute_on(self.target, &self.sql, self.binds).await;
        took(kind, &self.sql, started.elapsed());
        done
    }

    pub(crate) async fn fetch_all(self) -> Result<Vec<DbRow>, sqlx::Error> {
        let started = std::time::Instant::now();
        let kind = self.target.kind();
        let done = Self::fetch_all_on(self.target, &self.sql, self.binds).await;
        took(kind, &self.sql, started.elapsed());
        done
    }

    pub(crate) async fn fetch_optional(self) -> Result<Option<DbRow>, sqlx::Error> {
        let started = std::time::Instant::now();
        let kind = self.target.kind();
        let done = Self::fetch_optional_on(self.target, &self.sql, self.binds).await;
        took(kind, &self.sql, started.elapsed());
        done
    }

    async fn execute_on(target: Target<'_>, sql: &str, binds: Vec<Val>) -> Result<u64, sqlx::Error> {
        match target {
            Target::Tx(Tx::Sqlite(tx)) => on_sqlite::execute(&mut **tx, sql, binds).await,
            Target::Tx(Tx::Postgres(tx)) => on_postgres::execute(&mut **tx, sql, binds).await,
            Target::Read(db) | Target::Write(db) => match &db.pools {
                Pools::Sqlite { writer, .. } => on_sqlite::execute(writer, sql, binds).await,
                Pools::Postgres { requests, work } => {
                    retried(|| on_postgres::execute(pool_for(requests, work), sql, binds.clone())).await
                }
            },
        }
    }

    async fn fetch_all_on(target: Target<'_>, sql: &str, binds: Vec<Val>) -> Result<Vec<DbRow>, sqlx::Error> {
        Ok(match target {
            Target::Tx(Tx::Sqlite(tx)) => on_sqlite::fetch_all(&mut **tx, sql, binds)
                .await?
                .into_iter()
                .map(DbRow::Sqlite)
                .collect(),
            Target::Tx(Tx::Postgres(tx)) => on_postgres::fetch_all(&mut **tx, sql, binds)
                .await?
                .into_iter()
                .map(DbRow::Postgres)
                .collect(),
            Target::Read(db) => match &db.pools {
                Pools::Sqlite { reader, .. } => on_sqlite::fetch_all(reader, sql, binds)
                    .await?
                    .into_iter()
                    .map(DbRow::Sqlite)
                    .collect(),
                Pools::Postgres { requests, work } => on_postgres::fetch_all(pool_for(requests, work), sql, binds)
                    .await?
                    .into_iter()
                    .map(DbRow::Postgres)
                    .collect(),
            },
            Target::Write(db) => match &db.pools {
                Pools::Sqlite { writer, .. } => on_sqlite::fetch_all(writer, sql, binds)
                    .await?
                    .into_iter()
                    .map(DbRow::Sqlite)
                    .collect(),
                Pools::Postgres { requests, work } => {
                    retried(|| on_postgres::fetch_all(pool_for(requests, work), sql, binds.clone()))
                        .await?
                        .into_iter()
                        .map(DbRow::Postgres)
                        .collect()
                }
            },
        })
    }

    async fn fetch_optional_on(target: Target<'_>, sql: &str, binds: Vec<Val>) -> Result<Option<DbRow>, sqlx::Error> {
        Ok(match target {
            Target::Tx(Tx::Sqlite(tx)) => on_sqlite::fetch_optional(&mut **tx, sql, binds)
                .await?
                .map(DbRow::Sqlite),
            Target::Tx(Tx::Postgres(tx)) => on_postgres::fetch_optional(&mut **tx, sql, binds)
                .await?
                .map(DbRow::Postgres),
            Target::Read(db) => match &db.pools {
                Pools::Sqlite { reader, .. } => on_sqlite::fetch_optional(reader, sql, binds).await?.map(DbRow::Sqlite),
                Pools::Postgres { requests, work } => on_postgres::fetch_optional(pool_for(requests, work), sql, binds)
                    .await?
                    .map(DbRow::Postgres),
            },
            Target::Write(db) => match &db.pools {
                Pools::Sqlite { writer, .. } => on_sqlite::fetch_optional(writer, sql, binds).await?.map(DbRow::Sqlite),
                Pools::Postgres { requests, work } => {
                    retried(|| on_postgres::fetch_optional(pool_for(requests, work), sql, binds.clone()))
                        .await?
                        .map(DbRow::Postgres)
                }
            },
        })
    }

    /// The one row the statement returns; `sqlx::Error::RowNotFound` when there is none.
    pub(crate) async fn fetch_one(self) -> Result<DbRow, sqlx::Error> {
        self.fetch_optional().await?.ok_or(sqlx::Error::RowNotFound)
    }

    /// Every row, read as `T`.
    pub(crate) async fn fetch_all_as<T: FromDbRow>(self) -> Result<Vec<T>, sqlx::Error> {
        self.fetch_all().await?.iter().map(T::from_db_row).collect()
    }

    /// The one row, read as `T`, or `None`.
    pub(crate) async fn fetch_optional_as<T: FromDbRow>(self) -> Result<Option<T>, sqlx::Error> {
        self.fetch_optional().await?.map(|row| T::from_db_row(&row)).transpose()
    }

    /// The one row the statement returns, read as `T`.
    pub(crate) async fn fetch_one_as<T: FromDbRow>(self) -> Result<T, sqlx::Error> {
        T::from_db_row(&self.fetch_one().await?)
    }

    /// The first column of every row.
    pub(crate) async fn scalar_all<T: Column>(self) -> Result<Vec<T>, sqlx::Error> {
        self.fetch_all().await?.iter().map(|row| row.get(0)).collect()
    }

    /// The first column of the one row the statement returns.
    pub(crate) async fn scalar<T: Column>(self) -> Result<T, sqlx::Error> {
        self.fetch_one().await?.get(0)
    }

    /// The first column of the first row, or `None` when the statement returns no row.
    pub(crate) async fn scalar_optional<T: Column>(self) -> Result<Option<T>, sqlx::Error> {
        self.fetch_optional().await?.map(|row| row.get(0)).transpose()
    }
}

impl Db {
    pub(crate) fn sqlite(writer: SqlitePool, reader: SqlitePool) -> Self {
        Self {
            pools: Pools::Sqlite { writer, reader },
        }
    }

    pub(crate) fn postgres(requests: PgPool, work: PgPool) -> Self {
        Self {
            pools: Pools::Postgres { requests, work },
        }
    }

    pub(crate) fn backend(&self) -> Backend {
        match self.pools {
            Pools::Sqlite { .. } => Backend::Sqlite,
            Pools::Postgres { .. } => Backend::Postgres,
        }
    }

    /// A statement that only looks (SQLite: a read-only connection).
    pub(crate) fn read<'a>(&'a self, sql: impl Into<Cow<'a, str>>) -> Query<'a> {
        Query::new(self.backend(), Target::Read(self), sql)
    }

    /// A statement that only reads, put together from pieces.
    pub(crate) fn read_statement(&self, statement: Statement) -> Query<'_> {
        let mut query = self.read(statement.sql);
        query.binds = statement.binds;
        query
    }

    /// A keyword query written for FTS5, as this database reads it.
    pub(crate) fn words(&self, query: &str) -> String {
        match self.backend() {
            Backend::Sqlite => query.to_owned(),
            Backend::Postgres => crate::dialect::word_query(query, ""),
        }
    }

    /// A statement that writes.
    pub(crate) fn write<'a>(&'a self, sql: impl Into<Cow<'a, str>>) -> Query<'a> {
        Query::new(self.backend(), Target::Write(self), sql)
    }

    /// Starts a transaction (SQLite: on the one connection that writes).
    pub(crate) async fn begin(&self) -> Result<Tx, sqlx::Error> {
        Ok(match &self.pools {
            Pools::Sqlite { writer, .. } => Tx::Sqlite(writer.begin().await?),
            Pools::Postgres { requests, work } => Tx::Postgres(pool_for(requests, work).begin().await?),
        })
    }

    /// Takes the lock named `work` for as long as the answer is kept, or `None` when another process on this PostgreSQL database
    /// holds it. A SQLite file has one server, so there it is always free. The lock ends with its connection, so a process that
    /// dies does not keep it.
    pub(crate) async fn exclusive(&self, work: &str) -> Result<Option<Exclusive>, sqlx::Error> {
        if self.backend() == Backend::Sqlite {
            return Ok(Some(Exclusive { _tx: None }));
        }
        let mut tx = self.begin().await?;
        // The schema is in the name: two servers on two schemas of one database do not share their work.
        let taken = tx
            .query("SELECT CAST(pg_try_advisory_xact_lock(hashtextextended(current_schema() || ':repomemo:' || ?1, 0)) AS INTEGER)::bigint")
            .bind(work)
            .scalar::<bool>()
            .await?;
        Ok(taken.then_some(Exclusive { _tx: Some(tx) }))
    }

    /// SQLite's own integrity check: `ok`, or what is wrong. PostgreSQL checks its pages when it reads them.
    pub(crate) async fn check_integrity(&self) -> Result<String, sqlx::Error> {
        match &self.pools {
            Pools::Sqlite { reader, .. } => sqlx::query_scalar("PRAGMA integrity_check").fetch_one(reader).await,
            Pools::Postgres { .. } => Ok("ok".to_owned()),
        }
    }

    /// How the database would run a statement, a line each. Nothing runs, so it needs no values.
    pub(crate) async fn plan(&self, sql: &str) -> Result<Vec<String>, sqlx::Error> {
        match &self.pools {
            Pools::Sqlite { reader, .. } => {
                let explain = sqlx::AssertSqlSafe(format!("EXPLAIN QUERY PLAN {sql}"));
                let lines: Vec<(i64, i64, i64, String)> = sqlx::query_as(explain).fetch_all(reader).await?;
                Ok(lines.into_iter().map(|(_, _, _, line)| line).collect())
            }
            Pools::Postgres { work, .. } => {
                // The simple protocol: a statement with `$1` cannot be prepared without a value for it.
                let explain = sqlx::AssertSqlSafe(format!("EXPLAIN (GENERIC_PLAN) {sql}"));
                let lines = sqlx::raw_sql(explain).fetch_all(work).await?;
                lines.iter().map(|line| sqlx::Row::try_get(line, 0)).collect()
            }
        }
    }

    /// Which database this is and how it is doing. The sizes of SQLite's files are the caller's to read.
    pub(crate) async fn state(&self) -> Result<crate::DatabaseState, sqlx::Error> {
        let used = |pools: [(u32, u32); 2]| (pools[0].0 + pools[1].0, pools[0].1 + pools[1].1);
        match &self.pools {
            Pools::Sqlite { writer, reader } => {
                let (connections, connection_limit) =
                    used([writer, reader].map(|pool| (pool.size(), pool.options().get_max_connections())));
                Ok(crate::DatabaseState {
                    backend: "SQLite",
                    version: sqlx::query_scalar("SELECT sqlite_version()").fetch_one(reader).await?,
                    connections,
                    connection_limit,
                    ..Default::default()
                })
            }
            Pools::Postgres { requests, work } => {
                let (connections, connection_limit) =
                    used([requests, work].map(|pool| (pool.size(), pool.options().get_max_connections())));
                let (version, bytes): (String, i64) = sqlx::query_as(
                    "SELECT split_part(current_setting('server_version'), ' ', 1), pg_database_size(current_database())",
                )
                .fetch_one(work)
                .await?;
                let scanned_tables = sqlx::query_as::<_, (String, i64, i64)>(
                    "SELECT relname::text, seq_scan, seq_tup_read FROM pg_stat_user_tables \
                     WHERE schemaname = current_schema() AND seq_tup_read > 0 ORDER BY seq_tup_read DESC LIMIT 5",
                )
                .fetch_all(work)
                .await?
                .into_iter()
                .map(|(name, scans, rows_read)| crate::ScannedTable { name, scans, rows_read })
                .collect();
                Ok(crate::DatabaseState {
                    backend: "PostgreSQL",
                    version,
                    bytes: bytes.unsigned_abs(),
                    log_bytes: 0,
                    connections,
                    connection_limit,
                    scanned_tables,
                })
            }
        }
    }

    /// The database's own upkeep; answers what was done and found, a line each. PostgreSQL reclaims deleted rows by itself
    /// (autovacuum), so what it has not come to yet is reported.
    pub(crate) async fn optimize(&self) -> Result<Vec<String>, sqlx::Error> {
        match &self.pools {
            Pools::Sqlite { writer, .. } => {
                sqlx::query("PRAGMA optimize").execute(writer).await?;
                sqlx::query("PRAGMA wal_checkpoint(TRUNCATE)").execute(writer).await?;
                Ok(vec![
                    "query statistics refreshed".to_owned(),
                    "write-ahead log folded back".to_owned(),
                ])
            }
            Pools::Postgres { work, .. } => {
                sqlx::query("ANALYZE").execute(work).await?;
                let mut done = vec!["query statistics refreshed (ANALYZE)".to_owned()];
                let (dead, live, age): (i64, i64, i32) = sqlx::query_as(
                    "SELECT COALESCE(SUM(n_dead_tup), 0)::bigint, COALESCE(SUM(n_live_tup), 0)::bigint, \
                            (SELECT age(datfrozenxid) FROM pg_database WHERE datname = current_database()) \
                     FROM pg_stat_user_tables WHERE schemaname = current_schema()",
                )
                .fetch_one(work)
                .await?;
                let worst: Option<(String, i64, Option<String>)> = sqlx::query_as(
                    "SELECT relname::text, n_dead_tup, to_char(GREATEST(last_vacuum, last_autovacuum), 'YYYY-MM-DD') \
                     FROM pg_stat_user_tables WHERE schemaname = current_schema() AND n_dead_tup > 0 \
                     ORDER BY n_dead_tup DESC LIMIT 1",
                )
                .fetch_optional(work)
                .await?;
                let share = dead * 100 / (dead + live).max(1);
                done.push(match worst {
                    None => "no deleted rows waiting for a vacuum".to_owned(),
                    Some((table, rows, vacuumed)) => format!(
                        "{dead} deleted rows waiting for a vacuum ({share} % of all), {rows} of them in {table}, vacuumed {}",
                        vacuumed.map_or_else(|| "never".to_owned(), |day| format!("last on {day}"))
                    ),
                });
                // Past 2 billion PostgreSQL stops taking writes; autovacuum acts at 200 million.
                done.push(format!("transaction age {} million of 2,000", age / 1_000_000));
                Ok(done)
            }
        }
    }

    /// Copies the SQLite database into the file `target`, or `false` on PostgreSQL, where no file holds it.
    pub(crate) async fn copy_into(&self, target: &str) -> Result<bool, sqlx::Error> {
        let Pools::Sqlite { reader, .. } = &self.pools else {
            return Ok(false);
        };
        sqlx::query("VACUUM INTO ?1").bind(target).execute(reader).await?;
        Ok(true)
    }

    /// The SQLite connection that writes, for a test that prepares a state no function of the engine makes.
    #[cfg(test)]
    pub(crate) fn writer(&self) -> &SqlitePool {
        match &self.pools {
            Pools::Sqlite { writer, .. } => writer,
            Pools::Postgres { .. } => panic!("only a test of SQLite reaches its connection"),
        }
    }

    /// The SQLite connections that only read, for a test.
    #[cfg(test)]
    pub(crate) fn reader(&self) -> &SqlitePool {
        match &self.pools {
            Pools::Sqlite { reader, .. } => reader,
            Pools::Postgres { .. } => panic!("only a test of SQLite reaches its connection"),
        }
    }

    /// Closes every connection.
    pub(crate) async fn close(&self) {
        match &self.pools {
            Pools::Sqlite { writer, reader } => {
                reader.close().await;
                writer.close().await;
            }
            Pools::Postgres { requests, work } => {
                requests.close().await;
                work.close().await;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    crate::tests_postgres::on_both! {
        async fn a_write_that_a_deadlock_ends_is_done_once(storage) {
            let one = storage.create_user("a@example.com", "A", "hash").await.unwrap().id;
            let two = storage.create_user("b@example.com", "B", "hash").await.unwrap().id;
            if storage.db.backend() == Backend::Sqlite {
                return; // one connection writes, so two writers never wait for each other
            }
            // The transaction holds `two` and then wants `one`; the statement takes `one` (its first row) and wants `two`.
            let mut tx = storage.db.begin().await.unwrap();
            tx.lock("users", &two).await.unwrap();
            let statement = {
                let (storage, one, two) = (storage.clone(), one.clone(), two.clone());
                tokio::spawn(async move {
                    storage.db.write(
                        "WITH first AS MATERIALIZED (SELECT id FROM users WHERE id = ?1 FOR UPDATE), \
                              second AS MATERIALIZED (SELECT id FROM users WHERE id = ?2 AND EXISTS (SELECT 1 FROM first) FOR UPDATE) \
                         UPDATE users SET display_name = display_name || '!' WHERE id IN (SELECT id FROM second)",
                    )
                    .bind(&one)
                    .bind(&two)
                    .execute()
                    .await
                })
            };
            tokio::time::sleep(std::time::Duration::from_millis(300)).await;
            // Whichever of the two PostgreSQL ends, the statement is written once.
            let _ = tx.lock("users", &one).await;
            drop(tx);
            assert_eq!(statement.await.unwrap().unwrap(), 1);
            assert_eq!(storage.find_user(&two).await.unwrap().unwrap().display_name, "B!");
        }
    }

    crate::tests_postgres::on_both! {
        async fn one_process_at_a_time_does_the_scheduled_work(storage) {
            let held = storage.exclusive("maintenance").await.unwrap();
            assert!(held.is_some());
            assert!(storage.exclusive("backup").await.unwrap().is_some(), "other work is free");
            if storage.db.backend() == Backend::Postgres {
                assert!(storage.exclusive("maintenance").await.unwrap().is_none());
            }
            drop(held);
            // The rollback that gives the lock back is sent just after the drop.
            tokio::time::sleep(std::time::Duration::from_millis(200)).await;
            assert!(storage.exclusive("maintenance").await.unwrap().is_some());
        }
    }

    crate::tests_postgres::on_both! {
        async fn a_statement_of_a_request_that_runs_too_long_is_ended(storage) {
            if storage.db.backend() == Backend::Sqlite {
                return; // SQLite has no statement timeout
            }
            let timeout = || storage.db.read("SELECT current_setting('statement_timeout')").scalar::<String>();
            assert_eq!(for_request(timeout()).await.unwrap(), "30s");
            assert_eq!(timeout().await.unwrap(), "1h");
            let mut tx = for_request(storage.db.begin()).await.unwrap();
            tx.query("SET LOCAL statement_timeout = 100").execute().await.unwrap();
            let error = tx.query("SELECT 1 FROM pg_sleep(5)").execute().await.unwrap_err();
            assert!(ran_too_long(&error), "{error}");
            drop(tx);
            assert_eq!(for_request(storage.db.read("SELECT CAST(1 AS BIGINT)").scalar::<i64>()).await.unwrap(), 1);
        }
    }
}
