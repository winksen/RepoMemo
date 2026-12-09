//! The database behind the engine (ADR 0011).
//!
//! `Db` is the one place that knows which connections the engine has. Today that is SQLite: one connection that writes and runs
//! every transaction, and read-only connections for everything that only looks. Every query reaches its pool through `writer()` or
//! `reader()`, so a second backend can be chosen here without touching the queries again.

use sqlx::SqlitePool;

/// The connections of the engine.
#[derive(Clone)]
pub(crate) struct Db {
    /// The one connection that writes (and runs every transaction).
    writer: SqlitePool,
    /// Read-only connections for everything that only looks.
    reader: SqlitePool,
}

impl Db {
    pub(crate) fn sqlite(writer: SqlitePool, reader: SqlitePool) -> Self {
        Self { writer, reader }
    }

    /// The connection for statements that write, and for every transaction.
    pub(crate) fn writer(&self) -> &SqlitePool {
        &self.writer
    }

    /// The connections for statements that only read.
    pub(crate) fn reader(&self) -> &SqlitePool {
        &self.reader
    }

    /// Closes every connection.
    pub(crate) async fn close(&self) {
        self.reader.close().await;
        self.writer.close().await;
    }
}
