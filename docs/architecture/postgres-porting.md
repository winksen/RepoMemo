# Porting a storage module to PostgreSQL

How a module of `crates/storage/src/` learns to run on both databases (ADR [0011](../decisions/0011-postgresql-for-team-servers.md)). The worked examples are the three modules of the pilot (V0.11.483): `accounts.rs`, `mfa.rs` and `users.rs`. Every module is ported since V0.12.94 ([postgres-port.md](../../mindmap/technical/postgres-port.md)); a new query follows the same rules, and `db.rs` keeps the connections to itself.

## The tools

| Where | What it gives |
|---|---|
| `db.rs` | `self.db.read(sql)` and `self.db.write(sql)` for one statement, `self.db.begin()` for a transaction (`tx.query(sql)`, `tx.commit()`); `.bind(value)`, then `.execute()` (rows changed), `.fetch_all()`, `.fetch_optional()`, `.fetch_one()` (each also `…_as::<T>()` for a tuple or a struct), `.scalar::<T>()`, `.scalar_optional::<T>()` or `.scalar_all::<T>()` |
| `DbRow` | `row.get::<T>(index)`: `String`, `i64`, `f64`, `Vec<u8>`, an `Option` of those, or `bool` for a flag (read as a number). Nothing else decodes on both |
| `rows.rs` | `read_in_order! { Name { field, … } }`: reads a struct from the columns in that order |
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

**A read that decides a write.** SQLite runs one writing transaction at a time; PostgreSQL runs many, and each reads what the others have not committed yet as absent. Inside the transaction, call `tx.lock("workspace_tasks", task_id)` on the parent row before a `MAX(position)`, a count or a "does it exist" that the insert depends on (V0.12.95). Better, let one statement or a unique constraint decide.

**A deadlock.** PostgreSQL ends one of two writers that wait for each other. A statement run with `self.db.write` is run again by itself (V0.12.99); a transaction is not, and its caller gets an error the server answers with "try again". Take locks in the same order everywhere: a parent before its children.

**A slow statement.** On PostgreSQL a statement of a request ends after 30 seconds and one of background work after an hour (V0.12.101). `repomemo_storage::for_request` marks what a request runs; anything it spawns counts as background work.

**A row read as a tuple or a struct.** Read it by position: a tuple is `fetch_all_as::<(String, i64)>()` (also `fetch_optional_as`, `scalar_all`). `sqlx::query_as` and `query_scalar` calls convert one to one. A struct that derived `sqlx::FromRow` is named in `read_in_order!` in `rows.rs` instead. Every statement that fills it selects all its columns, in that order.

**A flag.** Flags are `BIGINT` holding 0 or 1 on both. Bind a Rust `bool` (it is sent as 0 or 1), compare with `= 1` or `= 0` (`CASE WHEN ?2 = 1`, never `CASE WHEN ?2`), read as `bool` or `i64`. A test that produces a flag is a boolean on PostgreSQL and an integer on SQLite, so wrap it: `CAST(CASE WHEN EXISTS (…) THEN 1 ELSE 0 END AS BIGINT)` instead of `EXISTS (…)` or `x IS NOT NULL`. Never add a boolean to a number (`+ (?2 IS NULL)`).

**A number written in the query.** `SELECT 1` and `0 AS guest` are 32-bit on PostgreSQL and do not read as `i64`. Ask `SELECT COUNT(*)` when the question is whether a row is there, and write `CAST(0 AS BIGINT)` for a constant column.

**A parameter nothing types.** `?2 IS NOT NULL` fails on PostgreSQL ("could not determine the data type of parameter"). Do not bind a value a query does not use; if one must be, cast it (`CAST(?2 AS TEXT)`).

**Case-insensitive order or match.** `ORDER BY name COLLATE NOCASE` becomes `ORDER BY {ci}` with `let ci = dialect::ci(self.db.backend(), "name")`. Build the text with `format!` and pass the `String` to `read`, `write` or `tx.query`; only text of the program goes in, never text from a request.

**`json_set`, `json_remove`.** `dialect::json_put(backend, column, key, value)` sets one key to a JSON text and `dialect::json_drop(backend, column, key)` takes one away; both give the whole object back as text. A plain string is bound as JSON (`serde_json::to_string`). PostgreSQL writes the object in its own spacing and key order, so never compare one as text with JSON made in Rust.

**A sub-query in `FROM`.** PostgreSQL 15 wants a name for it: `FROM (SELECT …) AS kept`.

**A statement with filters that come and go.** sqlx's `QueryBuilder` knows one database. `db::Statement` takes its place: `push` adds text, `push_bind` and `push_list` add bound values, `value` binds one and returns its placeholder for a helper of `dialect`; `self.db.read_statement(statement)` runs it (`query_artifacts` in `stats.rs`). A fixed statement over a list of ids needs none of it: bind the list as JSON and write `IN (SELECT value FROM {items})` with `dialect::json_items(backend, "?1", "$")`.

**An ordered union.** PostgreSQL orders a `UNION` by its column names only. Put the union in a sub-query with named columns and order outside it (`owned_places` in `accounts.rs`).

**`MATCH`.** Write the keyword query for FTS5 as before and bind it through `self.db.words(query)`, which gives `to_tsquery` its own spelling on PostgreSQL (`dialect::word_query`). The passages have a generated column `words` there, made with the text search configuration `repomemo`; other text is read with `to_tsvector('repomemo', repomemo_spaced(text))` (`found_cards` in `memory.rs`).

**`instr`.** `dialect::position(backend, haystack, needle)` writes `instr` on SQLite and `strpos` on PostgreSQL.

**`rowid`.** PostgreSQL has none. For a table keyed by a SHA-256 hex text, `dialect::row_number(backend, "token_hash")` is `rowid` on SQLite and the first 60 bits of the key on PostgreSQL (`list_refresh_sessions`). A tie-break after a time (`ORDER BY received_at DESC, rowid DESC`) is `dialect::tiebreak(backend, "id")`: `rowid` on SQLite, the text id on PostgreSQL (unique, but not in insertion order). A list that must keep insertion order exactly needs a real column instead, added to both dialects in the area row that finds it.

**An upsert.** `ON CONFLICT (key) DO UPDATE SET … = excluded.…` is the same on both and stays as it is, but PostgreSQL wants the key named: write `ON CONFLICT (issuer, subject) DO UPDATE`, never a bare `ON CONFLICT DO UPDATE`. When a table has a second unique key that the bare form used to catch, add a `NOT EXISTS` guard to the statement (`link_identity`). `ON CONFLICT DO NOTHING` needs no key and replaces `INSERT OR IGNORE` as it is. `INSERT OR IGNORE` becomes `dialect::insert_ignore` and `dialect::on_conflict_ignore`; `INSERT OR REPLACE` becomes an explicit upsert.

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

A test that must give the same answers on both is written inside `crate::tests_postgres::on_both! { async fn name(storage) { … } }`, which makes `name::sqlite` and `name::postgres_run` (a schema of its own, dropped at the end). A test that still needs a module that is not ported carries `#[ignore = "needs … (V0.11.N)"]`, which applies to the PostgreSQL run only; delete it when that row lands. `sign_in_flow` in `tests_postgres.rs` is a hand-written example. Without `REPOMEMO_TEST_DATABASE_URL` the PostgreSQL test returns at once, so it never fails a run that has no database.

## Checklist for an area row

Copy into the commit body:

- [ ] every query of the modules goes through `self.db` (no `self.reader()`, no `self.db.writer()`)
- [ ] placeholders stay `?N`; no `$N` written by hand
- [ ] flags are read as `bool` or `i64`; constants are `CAST(n AS BIGINT)`; tests that produce one are `CAST(CASE … END AS BIGINT)`
- [ ] every list has an `ORDER BY`
- [ ] `COLLATE NOCASE`, `instr`, `rowid`, `INSERT OR …`, `json_*` go through `dialect`
- [ ] no bare `ON CONFLICT DO UPDATE`; no `INSERT OR …`
- [ ] a test over the module runs on SQLite and on PostgreSQL, and both passed
- [ ] the modules are off the owed list of `postgres-port.md`
