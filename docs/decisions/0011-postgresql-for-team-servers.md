# 0011: PostgreSQL for Team Servers

Status: proposed

Date: 2026-12-09

## Context

The storage crate (`crates/storage/src/`) is about 34,000 lines of hand-written SQL: about 1,000 `sqlx::query*` calls built at run time, no `query!` macros, over 114 SQLite migrations. Nothing outside the crate runs SQL.

Team servers want what SQLite's single writer cannot give: several connections writing at once, `pg_dump` backups taken by the database's own tools, managed hosting, and a database a team's operators already run. The personal desktop edition keeps SQLite (D14).

What ties the code to SQLite today:
- numbered placeholders (`?1`, `?2`), some repeated in one query;
- a writer pool of one connection plus a read-only pool, so every write is serial and `MAX(position)` read-then-write sequences (13 of them) are safe by accident;
- `json_extract` (25), `json_each`, `COLLATE NOCASE` (13), `INSERT OR IGNORE` (30), `INSERT OR REPLACE` (4), `rowid` in the FTS joins, FTS5 `MATCH`, `bm25()` and `snippet()`, `PRAGMA`, and `VACUUM INTO` for backups;
- flags stored as `INTEGER` 0 or 1 and decoded as `bool` in about 61 places;
- times as RFC 3339 `TEXT`, ids as UUID `TEXT`, JSON as `TEXT`.

## Decision

1. **The mechanism: one storage crate over an executor that knows its backend.** `Db` holds `enum Pools { Sqlite { writer, reader }, Postgres(PgPool) }`. Rows are read through a small `DbRow` wrapper whose `get::<T>(column)` requires `T: Decode<Sqlite> + Decode<Postgres>`. Queries stay hand-written, with no ORM, and small dialect helpers cover what differs (placeholders, JSON, case-insensitive comparison, upserts).
   - **Considered and set aside: `sqlx::Any`.** It supports `bool`, the integers, `f64`, `String`, `Vec<u8>` and `Option` of each, which would be enough because times and JSON are text. It loses `QueryBuilder` typing and prepared-statement caching, and one busy-or-serialization retry cannot be tuned per backend. Native drivers keep both.
   - **Proof before commitment.** V0.11.169 ports three modules (`accounts.rs`, `mfa.rs`, `users.rs`) first. If the pilot shows this mechanism is wrong, this ADR is changed before any other area is ported. *Pilot result (V0.11.483): the mechanism held. The query layer is a small builder (`db.read`, `db.write`, `tx.query`) that binds plain values and returns `DbRow`s, rather than a generic executor, and the three modules pass the same test on both databases.*
2. **The type map.** `TEXT` stays `TEXT`. `INTEGER` becomes `BIGINT`. The flags stay `BIGINT` holding 0 or 1, not `BOOLEAN` (changed at V0.11.166 from the first draft): the code binds and reads them as integers (`!= 0`, `= 1`), the inventory finds only a lower bound of them, and a column read as one type and written as another fails only when it runs on PostgreSQL. A flag column may move to `BOOLEAN` later, with its readers, once the code is on both databases. `REAL` becomes `DOUBLE PRECISION`, `BLOB` becomes `BYTEA`. Times stay `TEXT` in RFC 3339 with the `+00:00` offset, so they sort as text and no query changes its comparisons. JSON stays `TEXT`, cast to `jsonb` inside the query that needs it.
3. **Search.** A weighted `tsvector` generated column, `unaccent`, and `pg_trgm` for names and symbols. Ranking is normalised so the rank fusion that blends full-text and vector results behaves the same on both databases. Stemming is done in Rust at indexing time, so both databases stem alike.
4. **Schema.** A PostgreSQL baseline equal to the SQLite schema at V0.11.166, without the FTS5 tables. From then on every migration exists in both dialects, and `npm run migrations:check` fails CI otherwise.
5. **Concurrency.** Read-then-write sequences that the single SQLite writer made safe get row locks or unique constraints (V0.11.186), and a transaction retries a serialization failure the way SQLite retries a busy error, in one place per backend.
6. **What stays out.** Several server processes, object storage and `pgvector` are the 2.0 scale-out milestone. Vectors stay in memory, loaded from `BYTEA`. Background jobs still run in the server process; only their records move.
7. **Supported versions.** PostgreSQL 15 or later, with the `unaccent` and `pg_trgm` extensions, which managed services ship.

## Consequences

- Every area port is mechanical but wide: SQL text, helper calls and row decoding, module by module, and the storage tests must run on both databases. A query that behaves differently on PostgreSQL (unordered rows, case-sensitive `LIKE`, `= 1` against a `BOOLEAN`) shows up only when it runs there, so a port is not proven by `cargo check`.
- Rows without an `ORDER BY` start failing where SQLite happened to return insertion order. They are fixed where found.
- The SQLite path stays the default for the personal edition and keeps its writer-of-one guarantees.
- Two migration sets must be kept in step; the check makes drift a CI failure.
- How the ports are proven (the maintainer runs the named command, the session runs the storage tests, or CI runs them on a branch) is decision D20 of the ship plan and is not settled by this ADR.
