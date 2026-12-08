# Briefs: BQ. PostgreSQL for team servers (V0.11.162 to V0.11.198)

Procedure: [README](README.md). Design and decisions D13 to D15: [ship plan §5](../2026-12-09-0.11-ship.md#5-postgresql).

**Every row of this track needs a test run** (README, *Verification*). `cargo check` proves the code compiles, not that a query works on PostgreSQL. Each row's changelog names the command that proves it, for example `REPOMEMO_TEST_DATABASE_URL=postgres://… cargo test -p repomemo-storage accounts`, and the row stays 🧪 until the maintainer or CI has run it.

## What the storage crate is today (read on 2026-12-09)

- **Where the SQL lives.** All SQL is in `crates/storage/src/`: about 1,000 `sqlx::query*` calls built at run time, with no `query!` macros. Nothing outside the crate runs SQL.
- **Placeholders** are numbered SQLite style: `?1`, `?2`. Some ids repeat in one query.
- **Pools.** `engine.rs` opens a **writer pool of one connection** (WAL, `busy_timeout` 15 s) and a **read-only pool** (`reader()`, used about 440 times, with `self.pool` about 350 times). Every write is therefore serialized by SQLite and by the pool. Code written on that assumption is the main risk on PostgreSQL (V0.11.186).
- **Types.**
  - Ids are `TEXT` (UUID strings).
  - Times are `TEXT` in RFC 3339 (`Utc::now().to_rfc3339()`); no `DateTime` is decoded from a row.
  - JSON is `TEXT` (`settings_json`, `metadata_json`, `reply_json`).
  - Flags are `INTEGER` 0 or 1, decoded as `bool` in about 61 places.
- **SQLite-only SQL:**
  - `json_extract`: 25 places;
  - `json_each`: in `agent_shares.rs` and others;
  - `COLLATE NOCASE`: 13;
  - `INSERT OR IGNORE`: 30;
  - `INSERT OR REPLACE`: 4;
  - `ON CONFLICT … DO UPDATE`: 38, the same syntax on PostgreSQL;
  - `rowid`: the FTS joins in `search.rs`;
  - FTS5 `MATCH`, `bm25()` and `snippet()`: `search.rs`, `chat_search.rs`;
  - `PRAGMA`: `engine.rs`, `stats.rs`;
  - `VACUUM INTO`: `stats.rs:554`, used by `apps/server/src/backup.rs`.
- **Read-then-write.** `MAX(position)` is read and written back inside transactions 13 times.
- **Other parts:**
  - `QueryBuilder<Sqlite>`: 32 uses, mostly `helpers.rs` `push_search_filters`;
  - `SqliteRow`: 38 uses, mostly row mappers in `rows.rs` (968 lines);
  - transactions: `.begin()` 82 times;
  - `is_unique_violation` in `helpers.rs` reads `sqlx::Error`, which works on both.
- **Migrations:** `sqlx::migrate!("./migrations")` (`lib.rs:192`), 114 files, locked by `migrations.lock` and `scripts/check-migrations.mjs`.
- **Background jobs** run in the server process (`apps/server/src/indexing.rs`, a `Semaphore`). The `indexing_jobs` rows are records, not a queue, so nothing needs to be claimed.

## V0.11.162 PostgreSQL design (ADR 0011)

Write `docs/decisions/0011-postgresql-for-team-servers.md` in the style of ADR 0009. It must decide:

1. **The mechanism.** Compare:
   - **(a)** an executor `Db` holding `enum Pools { Sqlite { writer, reader }, Postgres(PgPool) }`, with a small `DbRow` wrapper whose `get::<T>(column)` requires `T: Decode<Sqlite> + Decode<Postgres>`, and a macro or builder that binds the same values to either query type;
   - **(b)** `sqlx::Any`, which supports `bool`, the integers, `f64`, `String`, `Vec<u8>` and `Option` of each. That is enough, since times and JSON are text, but it loses `QueryBuilder` typing and prepared-statement caching differences.

   Recommend (a) unless the pilot shows otherwise. It keeps native drivers and lets the busy and serialization retry live per backend.
2. **The type map:**
   - TEXT → TEXT;
   - INTEGER → BIGINT, or BOOLEAN for the flags the inventory lists;
   - REAL → DOUBLE PRECISION;
   - BLOB → BYTEA;
   - times stay TEXT (sortable RFC 3339), so no query changes its comparisons.
3. **Search:** a weighted `tsvector` generated column plus `unaccent` and `pg_trgm`.
4. **What stays out:** several server processes, object storage and `pgvector`.
5. **Supported versions:** 15 or later. `unaccent` and `pg_trgm` must be available; managed services all ship them.

## V0.11.163 Dialect inventory

- **Do:** write `scripts/sql-dialect-scan.mjs` with its test.
  - Per file of `crates/storage/src/`, count the constructs listed above, and list the `bool` decodes with their column names (look for `.get::<bool` and tuple types with `bool` in `query_as`).
  - Write `mindmap/technical/postgres-port.md`: a table per module, and a *columns read as booleans* list (table.column). The baseline row (V0.11.166) uses that list.
  - Add `"sql:scan"` to `package.json`.
- **Watch:** the scan is a guide, not a parser. Note the patterns it cannot see (SQL built with `format!`).

## V0.11.164 Storage behind an executor

- **Do:**
  - Create `crates/storage/src/db.rs` with `Db`, still SQLite only. `writer()`, `reader()` and `begin()` return the existing types for now.
  - Replace `pool: SqlitePool` and `read_pool` in `StorageEngine` with `db: Db`.
  - Mechanically rewrite `&self.pool` as `self.db.writer()`.
  - Put a retry for `SQLITE_BUSY` (if any exists) in one place.
- **Watch:** this commit touches many files mechanically. Make no other change, so the diff is reviewable by search and replace.

## V0.11.165 Dialect helpers

- **Do:** create `crates/storage/src/dialect.rs`:
  - `sql(&'static str) -> Cow<str>` turns `?N` into `$N` for PostgreSQL. It skips quoted literals, and keeps a small cache keyed by the pointer.
  - `json_text(col, "$.a.b")` gives `json_extract(col,'$.a.b')` on SQLite and `(col::jsonb #>> '{a,b}')` on PostgreSQL.
  - `json_items(col, "$.p")` gives `json_each(col,'$.p')` on SQLite and `jsonb_array_elements(col::jsonb -> 'p')` on PostgreSQL. Its column is `value` on both: alias it.
  - `ci(col)` gives `col COLLATE NOCASE` on SQLite and `lower(col)` on PostgreSQL. Use it for `ORDER BY` and `=`.
  - `insert_ignore` writes `INSERT … ON CONFLICT DO NOTHING`, which both understand.
  - The 4 `INSERT OR REPLACE` become explicit `ON CONFLICT (key) DO UPDATE SET …`. Find each table's conflict key in its migration.
- **Watch:** booleans bound from Rust `bool` work on both. Literals `= 1` and `= 0` in SQL against a BOOLEAN column fail on PostgreSQL: write `= TRUE` and `= FALSE` (SQLite accepts both since 3.23).

## V0.11.166 PostgreSQL schema

- **Do:**
  - Produce `crates/storage/migrations/postgres/0001_baseline.sql` from the SQLite schema after the last migration. Read each `CREATE TABLE` and `CREATE INDEX` of all migrations in order, apply the type map, and use the inventory's boolean list.
  - Leave out the FTS5 virtual tables and their triggers. V0.11.182 and V0.11.183 add the PostgreSQL search columns.
  - `CREATE INDEX IF NOT EXISTS` works on both.
  - Wire a second migrator: `sqlx::migrate!("./migrations/postgres")`, chosen by the backend.
- **Watch:**
  - SQLite `INTEGER PRIMARY KEY` used as `rowid` exists only in the FTS link tables; drop it with them.
  - `DEFAULT (datetime('now'))` does not exist in the schema today (no `datetime(` found). Keep it that way.
  - Foreign keys with `ON DELETE CASCADE` carry over as they are.

## V0.11.167 Migrations in both dialects

- **Do:** extend `scripts/check-migrations.mjs`:
  - a second lock `migrations/postgres.lock`;
  - a check that every SQLite migration numbered 0115 or later has a PostgreSQL file of the same number;
  - a structural comparison of `CREATE TABLE` column names per table between the two sets after all migrations (parse names only, not types).
  - Add a test case for each failure.

## V0.11.168 Tests on both databases

- **Do:**
  - The storage tests open `StorageEngine::open(StorageConfig::new(data_dir))` (`tests.rs:28`). Add `StorageConfig::database_url`.
  - When `REPOMEMO_TEST_DATABASE_URL` is set, each test creates a fresh schema (`CREATE SCHEMA t_<random>`, `SET search_path`) and drops it at the end.
  - In `.github/workflows/ci.yml`, add a job with a `postgres:15` service running `cargo test -p repomemo-storage`. Tests named in `postgres-port.md`'s owed list are skipped there with a marker (`#[cfg_attr(…, ignore)]` or a runtime skip reading the list).
- **Watch:** tests must not share state across schemas, and must not assume ordering without `ORDER BY`. PostgreSQL returns rows in any order, where SQLite often happens to return insertion order. This is the most common failure you will see.

## V0.11.169 Porting recipe and pilot

- **Do:** port `accounts.rs`, `mfa.rs` and `users.rs` with the executor and helpers. Then write `docs/architecture/postgres-porting.md`:
  - one before and after per construct, from these three modules;
  - the *no order without ORDER BY* rule;
  - the boolean rule;
  - how to run one module's tests on both;
  - a checklist that the area rows copy into their commit body.
- **Watch:** if the pilot shows the ADR's mechanism is wrong, stop. Update the ADR in this commit and tell the maintainer before any area row.

## V0.11.170 to V0.11.181 Area ports

Each area row:
1. Read `postgres-port.md` for its modules.
2. Apply the recipe module by module.
3. Run the module's tests on both. Ask the maintainer, or rely on CI as decision D20 says.
4. Remove the modules from the owed list.

The diff should contain only SQL text, helper calls and row decoding. If a query needs a behaviour change to work on PostgreSQL, put it in its own clearly named hunk and mention it in the changelog.

| Row | Modules | Particular risks |
|---|---|---|
| V0.11.170 sign-in | `access.rs`, `identity.rs`, `credentials.rs`, `setup.rs`, `providers.rs` | Expiry comparisons on text times: keep RFC 3339 with the same offset (`+00:00`) everywhere, or the string comparison breaks |
| V0.11.171 organizations | `organizations.rs`, `organization_templates.rs`, `organization_cairn.rs`, `workspace_archive.rs`, `workspace_cleanup.rs`, `environment.rs` | `environment.rs` reads the SQLite file and `MIGRATOR`: keep it SQLite-only, and give PostgreSQL its own "newer database" check reading `_sqlx_migrations` |
| V0.11.172 files | `artifacts.rs` (1,625 lines), `newer.rs`, `staging.rs`, `embeddings.rs`, `vectors.rs` table reads | `json_extract` on `metadata_json`; `LIKE` is case-sensitive on PostgreSQL but not on SQLite for ASCII: use `ci()` or `ILIKE` through a helper |
| V0.11.173 repositories | `repo.rs`, `connectors.rs`, `connector_quarantine.rs`, `directory_imports.rs`, `archive_integrations.rs` | Large batch inserts: PostgreSQL limits a statement to 65,535 bind values, so chunk them |
| V0.11.174 trash and figures | `trash.rs`, `publications.rs`, `stats.rs`, `search_feedback.rs`, `activity.rs` | `stats.rs` has `PRAGMA` and `VACUUM INTO`: those go behind backend checks (V0.11.193, V0.11.194 finish them) |
| V0.11.175 memory | `memory.rs`, `memory_revisions.rs`, `approvals.rs`, `knowledge.rs`, `mentions.rs`, `personal_memory.rs`, `review_assignments.rs` | `memory.rs:292` matches `lower(title || ' ' || body) LIKE '%'…`, which works on both. Leave it; V0.11.213 replaces it |
| V0.11.176 tasks | `collaboration.rs` (881 lines), `task_query.rs`, `task_references.rs`, `task_labels.rs`, `workflow.rs` | `MAX(position)` sequences: port them as they are; V0.11.186 makes them safe |
| V0.11.177 task details and projects | `recurring.rs`, `task_dependencies.rs`, `task_hierarchy.rs`, `task_discussion.rs`, `task_reminders.rs`, `task_imports.rs`, `projects.rs`, `project_references.rs`, `project_updates.rs`, `milestones.rs` | Recursive CTEs in hierarchy and dependencies: `WITH RECURSIVE` works on both, but PostgreSQL needs the column types of the anchor and recursive parts to match exactly (cast literals) |
| V0.11.178 CAIRN resolution and catalog | `cairn_resolution.rs` (1,586 lines, 5 queries), `cairn_catalog.rs` | Little SQL but large; read the queries, not the whole file |
| V0.11.179 CAIRN runs and chats | 14 modules (see the row) | `json_each` over `reply_json` in `agent_shares.rs`: use `json_items` |
| V0.11.180 system | `system.rs`, `mail.rs`, `outbound.rs`, `audit_chain.rs`, the maintenance queries of `engine.rs` | `audit_chain.rs` hashes rows: the text fed to the hash must be identical on both (same time format, same JSON text, no re-serialisation by `jsonb`) |
| V0.11.181 archives | `archive.rs`, `archive_import.rs`, `archive_work.rs` | Import writes many rows in one transaction; keep it one transaction on PostgreSQL |

## V0.11.182 Keyword search on PostgreSQL

- **Read:** `search.rs` (lines 590 to 660: `chunks_fts MATCH`, `bm25`, `snippet`), `crates/retrieval/src/lib.rs` (`fts_tokens`, the fusion), and `chunks_fts` in `0001_init.sql`.
- **Do:**
  - PostgreSQL migration: `chunks.search tsvector GENERATED ALWAYS AS (setweight(to_tsvector('simple', unaccent(coalesce(heading_path,''))), 'A') || setweight(to_tsvector('simple', unaccent(text)), 'B')) STORED` with a GIN index.
  - `unaccent` must be wrapped in an `IMMUTABLE` SQL function to be used in a generated column. This is a known PostgreSQL catch.
  - Build the `tsquery` from the same tokens `fts_tokens` makes: prefix terms as `term:*`, phrases with `<->`, and the AND or OR mode.
  - Rank with `ts_rank_cd(search, q, 32)`.
  - Snippets with `ts_headline('simple', text, q, 'StartSel=<mark>,StopSel=</mark>,MaxWords=24,MinWords=8')`.
  - The fusion uses ranks, not scores, so the scale difference with `bm25` does not matter. Check that it really uses ranks.
- **Watch:** use the `simple` configuration (no stemming) to match FTS5 `unicode61`. Stemming comes with V0.11.210, the same way on both.
- **Tests:** the existing search tests on both, plus a parity test over the fixed query set of V0.11.197.

## V0.11.183 Chat search on PostgreSQL

The same approach for `chat_search.rs` and migration `0091`'s table (`remove_diacritics 2` maps to `unaccent`).

## V0.11.184 Vectors on PostgreSQL

`chunk_embeddings` holds BLOBs. On PostgreSQL they are `bytea`, read the same way into `vectors.rs`'s cache, and the half-precision path (V0.11.52) is unchanged. Test that one vector written and read back is byte-identical on both.

## V0.11.185 Jobs on PostgreSQL

Port `jobs.rs`. Recovery at start (`apps/server/src/lib.rs` around line 385, "Closed jobs interrupted by the previous shutdown") must find interrupted jobs on PostgreSQL too. No claiming is needed while one server process runs. Write that limit in the ADR.

## V0.11.186 Writes without the single writer

- **Do:**
  - List every transaction that reads, then writes, based on what it read:
    - the 13 `MAX(position)` reads;
    - next task keys (`T-12`);
    - counters;
    - "exists, then insert";
    - version checks.
  - Make each safe: a unique constraint plus a retry on `is_unique_violation`; or `SELECT … FOR UPDATE` on a parent row (`workspaces` for per-workspace sequences); or a single `UPDATE … RETURNING`.
  - SQLite ignores `FOR UPDATE`, so put it behind a helper that adds nothing on SQLite.
- **Tests:** twenty concurrent task creations in one workspace get twenty distinct keys and positions on PostgreSQL. Use `tokio::join!` over clones of the engine.

## V0.11.187 Transactions on PostgreSQL

- **Do:**
  - Retry SQLSTATE `40001` (serialization failure) and `40P01` (deadlock) up to three times with jitter, in `Db`'s transaction helper.
  - Keep the default isolation, `READ COMMITTED`, plus the row locks of V0.11.186. Do not use `SERIALIZABLE` globally.
- **Watch:** a retried closure must be safe to run twice. Nothing outside the database (mail, notifications, files) may happen inside it. Read the 82 `.begin()` sites for side effects, and list any that do something else in the changelog.

## V0.11.188 Database connection settings

- **Settings:** `REPOMEMO_DATABASE_URL` (and `_FILE`, like the other secrets since V0.4.1), `REPOMEMO_DATABASE_POOL` (default 10), `REPOMEMO_DATABASE_STATEMENT_TIMEOUT_MS` (default 30,000), and the TLS modes through the URL (`sslmode=verify-full&sslrootcert=…`).
- **`check-config`** (`apps/server/src/check_config.rs`): connect, read `server_version_num` (at least 150000), check `CREATE` on the schema for the owner role, and print one line per problem.

## V0.11.189 Least-privilege database roles

- **Roles:** `REPOMEMO_DATABASE_MIGRATE_URL` (the owner role, used only for migrations) and `REPOMEMO_DATABASE_URL` (a runtime role with `SELECT, INSERT, UPDATE, DELETE` and sequence use).
- **Refuse a superuser** at start (`SELECT rolsuper FROM pg_roles WHERE rolname = current_user`) unless `REPOMEMO_DATABASE_ALLOW_SUPERUSER=1`.
- **The guide** gives the SQL to create both roles.

## V0.11.190 Setup mode

- **Read:** `apps/server/src/setup.rs` and `crates/storage/src/setup.rs` (the first administrator today), and `apps/server/src/config.rs`.
- **Do:**
  - When neither `REPOMEMO_DATABASE_URL` nor an existing SQLite database is present, and a new setting `REPOMEMO_DATABASE=ask` (the default for new installs) is in force, start only a small router:
    - `GET /setup/status`;
    - `POST /setup/database/test`;
    - `POST /setup/database`;
    - the static setup page.
  - Every other route returns 503 `setup_required`.
  - A one-time code is printed in the log and required in a header. Wrong codes are limited (5 a minute) and logged.
  - Choosing writes `database.toml` into the data folder (mode 0600 on Unix, owner-only ACL on Windows, as `install.ps1` does for the env file), migrates, then hands over to the normal start without a restart if that is simple, or exits for the service manager to restart.
- **Watch:**
  - An existing SQLite server never enters setup mode. Upgrades must be untouched; test this explicitly.
  - Testing a connection to an address the person types is a request to the network: apply the same refusal of metadata and link-local addresses the remote policy uses (`crates/api/src/remote_policy.rs`).
- **Tests:** 503 on every other route; the code required; setup not reachable once done; an existing database skips setup.

## V0.11.191 Setup page

- **Read:** `components/PlatformSetup.tsx` (the first administrator today).
- **Do:** add a first step:
  - the code;
  - PostgreSQL preselected, with fields for the address (or a full URL) and *Test connection*, which shows the server's one-line answer;
  - SQLite as the other choice, with a one-line note: *One file in the data folder; fine for a small team*.
  - Then the existing administrator step.
- **Words:** under the D8 rule.

## V0.11.192 Containers default to PostgreSQL

- **Read:** `docker-compose.yml`, `deploy/init.sh`, `deploy/init.ps1`, `deploy/quickstart.sh`, `deploy/upgrade.sh`, `deploy/backup-volumes.sh`, `scripts/check-compose-images.mjs`, `scripts/check-container.mjs`.
- **Do:**
  - Add a `postgres:15-alpine` service pinned by digest, as the other images are (`scripts/pins.mjs`). Give it a named volume, a `pg_isready` health check, `POSTGRES_PASSWORD_FILE` from a generated secret, and no published port.
  - The server `depends_on` it as healthy.
  - `init.sh` and `init.ps1` generate the password and write `REPOMEMO_DATABASE_URL`.
  - `--sqlite` keeps today's stack.
  - `upgrade.sh` and the volume scripts include the new volume.
- **Watch:** an existing SQLite stack that runs `upgrade.sh` must stay on SQLite. Detect the existing database and do not switch.

## V0.11.193 Backups on PostgreSQL

- **Read:** `apps/server/src/backup.rs`, `backup_crypto.rs`, and the sealed format (which V0.11.241 changes later).
- **Do:**
  - On PostgreSQL run `pg_dump --format=custom --no-owner` as a child process using the runtime URL, writing `database.dump` in place of `repomemo.db`, sealed the same way.
  - Restore with `pg_restore --clean --if-exists` into the configured database.
  - The server image installs `postgresql15-client`; the direct install's guide says to install it.
- **Watch:** the manifest records the backend, and a restore refuses a backup of the other backend with a clear message (use `migrate-db` for that).

## V0.11.194 Maintenance on PostgreSQL

`apps/server/src/maintenance.rs` and `web/system/Maintenance.tsx`:
- on PostgreSQL, *Check the database* runs `ANALYZE` and reads `pg_stat_user_tables` for dead tuples;
- the size comes from `pg_database_size(current_database())`;
- the backend and version are shown on System › Overview.

## V0.11.195 Move to PostgreSQL

- **Do:** add the `repomemo-server migrate-db --to <url> [--dry-run]` subcommand (see `main.rs` for the existing ones):
  1. open the SQLite database read-only and the target;
  2. refuse a non-empty target;
  3. run the PostgreSQL migrations;
  4. copy tables in foreign-key order in batches inside one transaction per table;
  5. compare row counts and a hash per table, ordered by primary key;
  6. rebuild the search columns, which are generated;
  7. print a summary.
  The dry run does steps 1, 2 and 5 against an empty count.
- **Watch:** copy BOOLEAN columns from 0 and 1 integers. Copy BLOBs as bytes. Text times stay text. Never write to the SQLite file.

## V0.11.196 Archives on both databases

Run the archive round-trip tests (`apps/server/src/tests/archive_roundtrip.rs`) on PostgreSQL, then add a test that exports from SQLite and imports into PostgreSQL.

## V0.11.197 Parity on PostgreSQL

Create a fixed query set of about 30 queries over a test fixture. Assert in CI that the top 5 results agree between the two databases at or above a recorded overlap, 0.8 to begin with. The retrieval benchmark (V0.11.199) later adds both backends to its run.

## V0.11.198 PostgreSQL guide

Cover the supported versions, managed services (Azure Database for PostgreSQL, Amazon RDS, Cloud SQL), the two roles, TLS, sizing next to V0.11.263's figures, backups and `migrate-db`. Update DEPLOYMENT.md, ADMIN_GUIDE.md and DEVELOPMENT_COMMANDS.md, and §1 of TECHNICAL_MINDMAP.md.
