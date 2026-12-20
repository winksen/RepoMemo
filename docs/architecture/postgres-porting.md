# Porting a storage module to PostgreSQL

How a module of `crates/storage/src/` learns to run on both databases (ADR [0011](../decisions/0011-postgresql-for-team-servers.md)). The worked examples are the three modules of the pilot (V0.11.483): `accounts.rs`, `mfa.rs` and `users.rs`. The list of modules still to port is in [postgres-port.md](../../mindmap/technical/postgres-port.md).

## The tools

| Where | What it gives |
|---|---|
| `db.rs` | `self.db.read(sql)` and `self.db.write(sql)` for one statement, `self.db.begin()` for a transaction (`tx.query(sql)`, `tx.commit()`); `.bind(value)`, then `.execute()` (rows changed), `.fetch_all()`, `.fetch_optional()`, `.fetch_one()`, `.scalar::<T>()` or `.scalar_optional::<T>()` |
| `DbRow` | `row.get::<T>(index)`: `String`, `i64`, `f64`, `Vec<u8>` or an `Option` of those. Nothing else decodes on both |
| `dialect.rs` | `ci`, `json_text`, `json_items`, `position`, `row_number`, `insert_ignore` and `on_conflict_ignore`: the few constructs the two databases spell differently. They take `self.db.backend()` |

Write the query once, in SQLite's numbered form (`?1`). `db.rs` turns `?1` into `$1` on PostgreSQL.

## Before and after

**A query that reads.**
```rust
// before
sqlx::query_scalar::<_, Option<String>>("SELECT deactivated_at FROM users WHERE id = ?1")
    .bind(user_id).fetch_optional(self.reader()).await?
// after
self.db.read("SELECT deactivated_at FROM users WHERE id = ?1")
    .bind(user_id).scalar_optional::<Option<String>>().await?
```

**A transaction.** `self.db.writer().begin()` becomes `self.db.begin()`, `sqlx::query(sql)…execute(&mut *tx)` becomes `tx.query(sql)…execute()`, and a helper takes `&mut db::Tx` instead of `&mut Transaction<'_, Sqlite>`. `execute()` returns the number of rows changed, not a result to call `rows_affected()` on.

**A row read as a tuple or a struct.** Read it by position. A struct that derived `sqlx::FromRow` gets `fn from_row(row: &DbRow)` (see `UserRow` in `rows.rs`); a tuple is `(row.get(0)?, row.get(1)?)`. Select the columns in the order you read them.

**A flag.** Flags are `BIGINT` holding 0 or 1 on both. Bind a Rust `bool` (it is sent as 0 or 1), compare with `= 1` or `= 0`, read as `i64`. A test that produces a flag is a boolean on PostgreSQL and an integer on SQLite, so wrap it: `CAST(CASE WHEN EXISTS (…) THEN 1 ELSE 0 END AS BIGINT)` instead of `EXISTS (…)` or `x IS NOT NULL`. Never add a boolean to a number (`+ (?2 IS NULL)`).

**A parameter nothing types.** `?2 IS NOT NULL` fails on PostgreSQL ("could not determine the data type of parameter"). Do not bind a value a query does not use; if one must be, cast it (`CAST(?2 AS TEXT)`).

**Case-insensitive order or match.** `ORDER BY name COLLATE NOCASE` becomes `ORDER BY {ci}` with `let ci = dialect::ci(self.db.backend(), "name")`. Build the text with `format!` and pass the `String` to `read`, `write` or `tx.query`; only text of the program goes in, never text from a request.

**An ordered union.** PostgreSQL orders a `UNION` by its column names only. Put the union in a sub-query with named columns and order outside it (`owned_places` in `accounts.rs`).

**`instr`.** `dialect::position(backend, haystack, needle)` writes `instr` on SQLite and `strpos` on PostgreSQL.

**`rowid`.** PostgreSQL has none. For a table keyed by a SHA-256 hex text, `dialect::row_number(backend, "token_hash")` is `rowid` on SQLite and the first 60 bits of the key on PostgreSQL (`list_refresh_sessions`). A table that orders by `rowid` to get insertion order needs a real column instead, added to both dialects in the area row that finds it.

**An upsert.** `ON CONFLICT (key) DO UPDATE SET … = excluded.…` is the same on both and stays as it is. `INSERT OR IGNORE` becomes `dialect::insert_ignore` and `dialect::on_conflict_ignore`; `INSERT OR REPLACE` becomes an explicit upsert.

**A binary value.** Bind `&[u8]` or `Vec<u8>`; read `Vec<u8>`. A column that can be null binds `Option<…>` of a type, so PostgreSQL knows what the null is.

**Text times and JSON.** Both stay `TEXT`. Times are RFC 3339 with the `+00:00` offset (`Utc::now().to_rfc3339()`), so they compare as text. JSON is cast inside the query that needs it (`dialect::json_text`).

## Rules

- **No order without `ORDER BY`.** SQLite often returns rows in insertion order; PostgreSQL does not. Any list a test or a person reads in order has an `ORDER BY`, with a unique tie-breaker.
- **`COUNT(*)` is `i64`; `SUM` is not.** PostgreSQL returns `numeric` for the sum of a `BIGINT`. Cast it (`CAST(SUM(x) AS BIGINT)`).
- **No side effect inside a transaction** other than the database's: a retry (V0.11.187) runs the closure twice.
- **A module not yet ported** keeps `self.db.writer()` and `self.db.reader()`. They return SQLite's pools and panic on PostgreSQL, so a PostgreSQL engine can only run ported modules until the area rows are done.

## Running one module on both

```powershell
docker run -d --rm --name repomemo-pgtest -e POSTGRES_PASSWORD=throwaway-test -p 127.0.0.1:55432:5432 postgres:15-alpine
$env:REPOMEMO_TEST_DATABASE_URL = "postgres://postgres:throwaway-test@127.0.0.1:55432/postgres"
cargo test -p repomemo-storage --locked <test name>
docker rm -f repomemo-pgtest
```

A test that must give the same answers on both is a function over `&StorageEngine` called from two tests: one that opens SQLite, and one named `postgres_…` that opens `postgres_engine()` in `tests_postgres.rs` (a schema of its own, dropped at the end). `sign_in_flow` is the example. Without `REPOMEMO_TEST_DATABASE_URL` the PostgreSQL test returns at once, so it never fails a run that has no database.

## Checklist for an area row

Copy into the commit body:

- [ ] every query of the modules goes through `self.db` (no `self.reader()`, no `self.db.writer()`)
- [ ] placeholders stay `?N`; no `$N` written by hand
- [ ] flags are read as `i64`; tests that produce one are `CAST(CASE … END AS BIGINT)`
- [ ] every list has an `ORDER BY`
- [ ] `COLLATE NOCASE`, `instr`, `rowid`, `INSERT OR …`, `json_*` go through `dialect`
- [ ] a test over the module runs on SQLite and on PostgreSQL, and both passed
- [ ] the modules are off the owed list of `postgres-port.md`
