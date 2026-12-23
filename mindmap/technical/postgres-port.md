# PostgreSQL port: what ties the storage crate to SQLite

Written at V0.11.163 for [ADR 0011](../../docs/decisions/0011-postgresql-for-team-servers.md) and the [ship plan](../plans/2026-12-09-0.11-ship.md#5-postgresql). It is made by `npm run sql:scan` (`scripts/sql-dialect-scan.mjs`), which reads the text of `crates/storage/src/`: it is a guide, not a parser.

## What the scan cannot see

- SQL assembled with `format!` or `push_str` across statements: a construct split between two strings is missed.
- A flag decoded through a struct field on several lines, or compared with `== 1`. The boolean list is a lower bound: the baseline row (V0.11.166) confirms each boolean column from the schema, where a column named like a flag (`enabled`, `vision`, `edited`) has a default of 0 or 1.
- A literal `= 1` or `= 0` counts every place the text appears, including ones that compare a count, so it overstates what must become `= TRUE` or `= FALSE`.

## How to read the table

One row per module that holds a query. Columns count: `queries` (`sqlx::query*` calls), numbered placeholders `?N` (to become `$N`), `json_extract` and `json_each`, `COLLATE NOCASE`, `INSERT OR IGNORE` and `INSERT OR REPLACE`, `ON CONFLICT` (the same syntax on PostgreSQL), `rowid` and `last_insert_rowid`, FTS5 (`MATCH`, `bm25`, `snippet`), `PRAGMA`, `VACUUM INTO`, `QueryBuilder<Sqlite>`, `SqliteRow`, `.begin()` and flags read as `!= 0`.

## Modules

| Module | Lines | queries | numbered ?N | json_extract | json_each | COLLATE NOCASE | INSERT OR IGNORE | INSERT OR REPLACE | ON CONFLICT | rowid | FTS5 | PRAGMA | VACUUM INTO | QueryBuilder<Sqlite> | SqliteRow | .begin() | flag != 0 | = 1 or = 0 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `access.rs` | 1127 | 53 | 128 |  |  |  | 2 |  | 2 |  | 1 |  |  |  |  | 8 |  | 6 |
| `accounts.rs` | 449 | 41 | 89 |  |  | 1 |  |  |  |  |  |  |  |  |  | 3 |  | 10 |
| `activity.rs` | 205 | 9 | 21 |  |  |  |  |  |  |  | 1 |  |  |  |  |  |  |  |
| `agent_corrections.rs` | 108 | 6 | 19 |  |  |  |  |  |  |  |  |  |  |  |  | 1 |  | 2 |
| `agent_routines.rs` | 353 | 17 | 42 | 2 |  |  |  |  |  |  |  |  |  |  | 1 |  |  | 1 |
| `agent_runs.rs` | 173 | 6 | 27 |  |  |  |  |  |  |  | 1 |  |  |  |  | 1 |  |  |
| `agent_shares.rs` | 263 | 12 | 19 | 3 | 3 |  | 1 |  |  |  |  |  |  |  |  |  |  | 1 |
| `agent_upkeep.rs` | 188 | 10 | 25 | 2 |  |  | 1 |  | 1 |  | 1 |  |  |  | 1 |  | 1 | 3 |
| `ai_usage.rs` | 293 | 10 | 24 |  | 1 |  |  |  | 3 |  | 2 |  |  |  |  | 1 |  | 2 |
| `approvals.rs` | 125 | 5 | 11 |  |  |  |  |  |  |  |  |  |  |  |  | 1 |  |  |
| `archive.rs` | 576 | 11 | 12 |  |  |  |  |  |  |  | 2 |  |  |  |  |  |  | 3 |
| `archive_import.rs` | 772 | 22 | 146 |  |  |  |  | 1 | 1 |  | 8 |  |  |  |  | 2 |  | 5 |
| `archive_integrations.rs` | 138 | 5 | 17 |  |  |  |  |  |  |  |  |  |  |  |  |  |  |  |
| `archive_work.rs` | 602 | 16 | 115 |  |  |  | 7 |  |  |  | 6 |  |  |  |  |  |  |  |
| `artifacts.rs` | 1626 | 58 | 169 |  | 3 | 4 | 1 |  | 2 |  | 7 |  |  |  |  | 4 |  | 13 |
| `audit_chain.rs` | 197 | 4 | 5 |  |  |  |  |  |  | 1 |  |  |  |  |  | 1 |  | 1 |
| `cairn_abilities.rs` | 480 | 15 | 53 |  |  |  | 1 |  |  |  | 2 |  |  |  | 1 | 2 | 1 | 4 |
| `cairn_brief.rs` | 587 | 19 | 44 |  |  |  | 1 |  |  |  | 6 |  |  |  | 1 | 2 | 1 | 6 |
| `cairn_catalog.rs` | 1031 | 20 | 68 | 1 |  | 2 |  |  |  |  | 4 |  |  |  | 2 | 1 | 3 | 9 |
| `cairn_memory.rs` | 118 | 2 | 4 |  | 2 |  |  |  |  |  |  |  |  |  |  |  |  | 2 |
| `cairn_preferences.rs` | 154 | 2 | 4 |  |  |  |  |  | 1 |  | 2 |  |  |  |  |  |  |  |
| `cairn_resolution.rs` | 1587 | 5 | 14 |  | 1 |  | 1 |  |  |  | 15 |  |  |  |  |  |  | 10 |
| `cairn_retention.rs` | 93 | 3 | 7 |  |  |  |  |  |  |  | 2 |  |  |  |  |  |  |  |
| `cairn_usage.rs` | 76 | 1 | 3 |  | 1 |  |  |  |  |  |  |  |  |  |  |  |  | 1 |
| `chat.rs` | 230 | 13 | 35 | 1 |  |  | 1 |  |  |  | 1 |  |  |  |  |  | 1 | 3 |
| `chat_search.rs` | 60 | 1 | 4 |  |  |  |  |  |  | 2 | 3 |  |  |  |  |  |  |  |
| `collaboration.rs` | 883 | 53 | 171 |  | 1 |  | 2 |  | 2 |  | 5 |  |  |  |  | 3 |  | 10 |
| `connector_quarantine.rs` | 89 | 4 | 7 |  |  |  | 1 |  |  |  |  |  |  |  |  |  |  |  |
| `connectors.rs` | 313 | 12 | 56 |  |  |  |  |  |  |  | 2 |  |  |  |  | 1 |  |  |
| `credentials.rs` | 500 | 21 | 48 |  |  |  |  |  | 2 | 2 | 3 |  |  |  | 1 |  |  | 2 |
| `directory_imports.rs` | 85 | 2 | 8 |  |  |  |  |  | 1 |  | 1 |  |  |  |  |  |  |  |
| `engine.rs` | 236 | 5 | 1 |  |  |  |  |  |  |  | 1 | 3 |  |  |  |  |  |  |
| `environment.rs` | 173 | 2 |  |  |  |  |  |  |  |  | 4 |  |  |  |  |  |  |  |
| `helpers.rs` | 364 |  |  |  |  |  |  |  |  |  | 11 |  |  | 1 | 1 |  |  |  |
| `identity.rs` | 875 | 34 | 76 |  |  |  | 1 |  | 4 |  | 5 |  |  |  |  | 7 |  | 11 |
| `jobs.rs` | 369 | 13 | 33 |  |  |  |  |  |  |  | 1 |  |  |  |  |  |  | 3 |
| `knowledge.rs` | 147 | 8 | 16 |  |  |  |  | 1 |  |  |  |  |  |  |  |  |  |  |
| `lib.rs` | 478 |  |  |  |  |  |  |  |  |  | 2 |  |  |  | 1 |  |  |  |
| `mail.rs` | 443 | 20 | 42 |  |  |  |  |  | 2 |  | 4 |  |  |  | 1 | 1 | 1 | 4 |
| `memory.rs` | 512 | 15 | 38 | 1 |  |  |  |  |  |  | 3 |  |  |  |  | 2 |  | 3 |
| `memory_revisions.rs` | 357 | 15 | 42 |  |  |  |  |  |  |  | 2 |  |  |  | 1 | 1 |  |  |
| `mentions.rs` | 162 | 6 | 11 |  |  |  | 1 |  |  |  |  |  |  |  |  | 1 |  |  |
| `mfa.rs` | 215 | 13 | 23 |  |  |  |  |  | 1 |  |  |  |  |  |  | 3 |  | 11 |
| `milestones.rs` | 186 | 6 | 24 |  |  |  |  |  |  |  | 1 |  |  |  | 1 |  |  | 3 |
| `newer.rs` | 141 | 2 |  |  |  |  |  |  |  |  |  |  |  |  |  |  |  |  |
| `organization_cairn.rs` | 398 | 4 | 12 | 1 | 1 |  | 1 |  |  |  | 1 |  |  |  | 1 |  |  | 3 |
| `organization_templates.rs` | 159 | 7 | 19 |  |  |  |  |  |  |  |  |  |  |  | 1 | 1 |  |  |
| `organizations.rs` | 1043 | 61 | 155 |  |  | 1 |  | 1 | 4 |  | 5 |  |  |  |  | 12 |  | 8 |
| `outbound.rs` | 422 | 16 | 50 |  |  |  | 1 |  |  |  | 2 |  |  |  |  |  | 2 | 4 |
| `personal_memory.rs` | 187 | 9 | 21 |  |  |  |  |  | 1 |  |  |  |  |  | 1 |  |  | 3 |
| `project_references.rs` | 147 | 9 | 23 |  |  |  |  |  |  |  |  |  |  |  | 1 |  |  | 2 |
| `project_updates.rs` | 330 | 9 | 27 |  |  |  | 1 |  |  | 1 | 2 |  |  |  | 1 | 1 |  | 2 |
| `projects.rs` | 154 | 6 | 26 |  |  |  |  |  |  |  | 1 |  |  |  | 2 |  |  | 2 |
| `providers.rs` | 198 | 6 | 15 |  |  |  |  |  | 1 |  | 4 |  |  |  |  |  |  | 2 |
| `publications.rs` | 192 | 10 | 28 |  |  |  |  |  |  |  | 2 |  |  |  |  |  |  |  |
| `recurring.rs` | 579 | 12 | 71 | 1 |  | 1 | 1 |  |  |  | 8 |  |  |  | 3 | 1 |  | 3 |
| `repo.rs` | 839 | 40 | 144 | 3 |  |  |  |  | 2 |  | 1 |  |  |  |  | 6 |  | 4 |
| `review_assignments.rs` | 309 | 9 | 34 | 1 |  |  |  |  | 2 |  | 1 |  |  |  | 2 |  |  | 2 |
| `rows.rs` | 969 |  |  |  |  |  |  |  |  |  | 1 |  |  |  |  |  | 1 | 1 |
| `search.rs` | 745 | 15 | 32 |  |  |  |  |  | 1 | 4 | 7 |  |  |  | 4 | 2 |  |  |
| `search_feedback.rs` | 277 | 11 | 37 |  |  |  |  |  |  |  |  |  |  |  | 2 | 2 |  | 1 |
| `secrets.rs` | 257 |  |  |  |  |  |  |  |  |  | 5 |  |  |  |  |  |  | 1 |
| `setup.rs` | 195 | 4 | 10 |  |  |  |  |  | 1 |  | 1 |  |  |  |  | 1 |  | 2 |
| `stats.rs` | 628 | 9 | 21 |  |  |  |  |  |  |  | 10 |  | 1 | 3 |  |  |  | 3 |
| `system.rs` | 920 | 36 | 56 | 1 |  | 3 | 1 |  | 1 |  |  |  |  |  |  | 1 | 3 | 23 |
| `task_dependencies.rs` | 171 | 9 | 15 |  |  |  |  |  |  |  |  |  |  |  | 2 |  |  | 1 |
| `task_discussion.rs` | 159 | 10 | 23 |  |  |  |  |  | 1 |  |  |  |  |  | 1 |  |  | 2 |
| `task_hierarchy.rs` | 67 | 3 | 3 |  |  |  |  |  |  |  | 1 |  |  |  |  |  |  | 2 |
| `task_imports.rs` | 120 | 5 | 27 |  |  |  | 2 |  |  |  |  |  |  |  |  | 1 |  | 1 |
| `task_labels.rs` | 200 | 11 | 25 |  |  |  | 1 |  |  |  | 2 |  |  |  | 1 | 2 |  | 3 |
| `task_query.rs` | 276 | 7 | 20 |  |  | 1 |  |  |  |  | 4 |  |  | 1 | 1 |  |  | 4 |
| `task_references.rs` | 230 | 11 | 27 | 4 |  |  | 1 |  |  |  |  |  |  |  | 1 |  |  | 2 |
| `task_reminders.rs` | 86 | 3 | 11 | 1 |  |  |  |  | 1 |  |  |  |  |  |  |  |  |  |
| `tests.rs` | 3903 | 28 | 24 |  |  |  |  |  |  |  |  | 3 |  |  |  |  |  | 6 |
| `trash.rs` | 679 | 27 | 131 | 1 |  |  |  | 1 |  |  | 3 |  |  |  |  | 1 |  | 2 |
| `users.rs` | 374 | 27 | 57 |  |  |  |  |  | 1 | 2 |  |  |  |  |  | 2 |  | 6 |
| `vectors.rs` | 476 | 2 | 6 |  |  |  |  |  |  |  | 7 |  |  |  |  |  |  | 6 |
| `workflow.rs` | 212 | 9 | 27 |  |  |  |  |  |  |  | 1 |  |  |  | 1 | 2 |  |  |
| `workspace_archive.rs` | 36 | 1 | 1 | 1 |  |  |  |  |  |  |  |  |  |  |  |  |  |  |
| `workspace_cairn.rs` | 128 | 4 | 12 | 1 | 1 |  | 1 |  |  |  | 1 |  |  |  | 1 |  |  | 2 |
| `workspace_cleanup.rs` | 83 | 3 | 3 |  |  |  |  |  |  |  |  |  |  |  |  | 1 |  |  |
| **Total** | 34448 | **1030** | **2894** | **25** | **14** | **13** | **31** | **4** | **38** | **12** | **179** | **6** | **1** | **5** | **38** | **82** | **14** | **232** |

### Columns read as booleans (15)

- `agent_upkeep.rs:54` `enabled`
- `cairn_abilities.rs:121` `enabled`
- `cairn_brief.rs:366` `edited`
- `cairn_catalog.rs:135` `enabled`
- `cairn_catalog.rs:154` `vision`
- `cairn_catalog.rs:162` `enabled`
- `chat.rs:39` `6`
- `environment.rs:122` (tuple column)
- `mail.rs:120` `enabled`
- `outbound.rs:68` `5`
- `outbound.rs:322` `8`
- `rows.rs:885` `cancel_requested`
- `system.rs:292` `is_system_admin`
- `system.rs:293` `is_app_admin`
- `system.rs:294` `is_cairn_admin`


## What runs against PostgreSQL

`REPOMEMO_TEST_DATABASE_URL=postgres://… cargo test -p repomemo-storage postgres_` (CI: *Storage on PostgreSQL 15*). Each such test works in a schema of its own. Since V0.11.482 one test applies the PostgreSQL migrations and checks that every SQLite table has its twin; the search tables are owed to the search rows.

## Owed list

Ported since V0.12.13, written without a PostgreSQL at hand and so proven on SQLite only until CI or a container has run them: `organizations.rs`, with `organization_exists` and the two administrator lists in `system.rs`, `organization_templates.rs`, `organization_cairn.rs`, `workspace_archive.rs`, `workspace_cleanup.rs`, `local_device.rs`, `personal_export.rs`, `artifacts.rs`, `search_context.rs`, `artifact_kinds.rs`, `artifact_labels.rs`, `artifact_links.rs`, `document_facts.rs`, `repo.rs`, `connectors.rs`, `connector_quarantine.rs`, `directory_imports.rs`, the reading half of `archive_integrations.rs`, `trash.rs`, `publications.rs`, `stats.rs` (all but `snapshot_database`, which copies a SQLite file), `search_feedback.rs`, `activity.rs`, `approvals.rs`, `mentions.rs`, `personal_memory.rs`, `memory.rs`, `memory_revisions.rs`, `card_recall.rs`, `knowledge.rs`, `knowledge_edges.rs`, `review_assignments.rs`, `decisions.rs`, `glossary.rs`, `typed_links.rs`, `collaboration.rs`, `task_query.rs`, `task_references.rs`, `task_labels.rs`, `workflow.rs`, `recurring.rs`, `task_dependencies.rs`, `task_hierarchy.rs`, `task_discussion.rs`, `task_reminders.rs`, `task_imports.rs`, `projects.rs`, `project_references.rs`, `project_updates.rs`, `milestones.rs`, `cairn_resolution.rs`, `cairn_catalog.rs`, `agent_runs.rs`, `agent_reservations.rs`, `cairn_brief.rs`, `cairn_abilities.rs`, `cairn_preferences.rs`, `cairn_memory.rs`, `cairn_retention.rs`, `cairn_usage.rs`, `workspace_cairn.rs`, `ai_usage.rs`, `agent_routines.rs`, `agent_shares.rs`, `agent_upkeep.rs`, `agent_corrections.rs`, `chat.rs`, `system.rs`, `mail.rs`, `outbound.rs`, `audit_chain.rs`, `archive.rs`, `archive_import.rs`, `archive_integrations.rs`, `archive_work.rs`. Left on SQLite: the word search of memory cards in `memory.rs` and `card_recall.rs`, owed to the search rows (V0.12.88 on).

Ported since V0.11.484: `access.rs`, `identity.rs`, `credentials.rs`, `setup.rs`, `providers.rs`, and `user_access` in `system.rs`; their tests that need organizations (`credentials`, `identity` group sync) run on PostgreSQL since V0.12.13. Ported since V0.11.483: `accounts.rs`, `mfa.rs` and `users.rs` (with `Db`'s query layer in `db.rs`, see [the recipe](../../docs/architecture/postgres-porting.md)), and `ping` and `optimize` in `engine.rs`. Every other module above is owed, and so are the two calls at the end of `StorageEngine::open` (`clear_agent_run_reservations`, `seal_plaintext_provider_keys`), which a PostgreSQL engine skips until their modules are ported. Each area row (V0.11.170 to V0.11.181) removes its modules from this list in its own commit.
