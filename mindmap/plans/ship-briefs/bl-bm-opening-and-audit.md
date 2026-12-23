# Briefs: BL. Opening and BM. Open audit findings (V0.11.114 to V0.11.124)

Procedure, migrations and verification rules: [README](README.md). The findings' full text: [the audit](../../security/2026-12-02-0.12-security-audit.md).

## V0.11.114 Ship plan and audit fold

- **Commit only what exists.**
  - The planning files: `mindmap/plans/2026-12-09-0.11-ship.md`, `mindmap/plans/ship-briefs/`, `mindmap/RELEASES_0.11.md`, `mindmap/security/2026-12-02-security-audit-rows.md`, `mindmap/ROADMAP.md`.
  - The study and the audit: `mindmap/analysis/2026-12-02-indexing-and-knowledge-study.md`, `mindmap/security/2026-12-02-0.12-security-audit.md`.
  - What audit row 0 planned: `.github/workflows/security-sweep.yml`, `scripts/security-scan.mjs`, `docs/SECURITY_SWEEPS.md`, `.claude/skills/security-sweep/`, plus the already modified `CLAUDE.md`, `docs/API.md`, `docs/DEVELOPMENT_COMMANDS.md` and `mindmap/TECHNICAL_MINDMAP.md`.
- **Leave out** `collections/`, `scripts/build-postman-collection.mjs` and `apps/desktop/tsconfig.node.tsbuildinfo`. They belong to other work. Ask the maintainer about them.
- **Add the script** `"security:scan": "node scripts/security-scan.mjs"` to `package.json` if it is missing.
- **Check:** `npm run docs:check`, `npm run container:check`.

## V0.11.115 Page inventory

- **Read:** the router in `apps/desktop/src/web/navigation.tsx` and `SharedWebApp.tsx`, the section list in `crates/templates/src/sections.rs`, and every component under `apps/desktop/src/web/`.
- **Do:** write `mindmap/technical/page-inventory.md` as one table, one row per page or settings panel. Columns: route or place, component file, uses `PageHeader`, uses the Overview card classes, characters of help text (the longest `shared-muted-copy` or `description=` string), has an empty, a loading and an error state, and the BO or BP row that closes it.
- **Shortcut:** count help text with a throw-away grep (for example `grep -rhoE 'shared-muted-copy">[^<{]+'`). Do not commit the counting script. V0.11.151 adds the real check.

## V0.11.116 Advisories

- **Do:**
  - `cargo update -p url -p cookie`, and update `ws` in the dev dependencies with `npm update ws`.
  - In `deny.toml` add `[advisories] ignore` entries for RUSTSEC-2026-0620, RUSTSEC-2026-0543, RUSTSEC-2026-0429, RUSTSEC-2026-0545 and RUSTSEC-2026-0548. Each gets a `reason =` taken from the audit's advisory table and a comment `# look again: 2027-03-01`.
- **Watch:** keep the existing `[advisories] ignore` style of the file, and change no version of anything else.
- **Needs a test run:** `cargo deny check advisories` with and without `--exclude repomemo-desktop`, and `npm audit --audit-level=moderate`. These are network commands, so ask before running them.

## V0.11.117 calamine 0.39

- **Read:** `crates/ingestion/src/documents.rs` (`sheets_to_text` and the calamine calls), and `Cargo.toml`.
- **Watch:** calamine renames some types between minor versions (`DataType` and `Data`, `Range` cell access). Fix only what the compiler names. The text written for each sheet must stay byte for byte the same, because a change would re-index every spreadsheet without an index version bump.
- **Needs a test run:** `cargo test -p repomemo-ingestion sheet`.

## V0.11.118 sqlx 0.9

- **Read:** the sqlx 0.9 changelog for SQLite: `SqliteConnectOptions`, `QueryBuilder`, `Migrator`, the `chrono` and `uuid` features, and `Row::get` on `Option`.
- **Do:**
  - Bump `Cargo.toml`'s workspace `sqlx` and keep the features list.
  - Fix the compile errors in `crates/storage` only.
  - Check that `libsqlite3-sys` moves to the bundled SQLite that closes RUSTSEC-2026-0459.
- **Watch:**
  - Released migrations must not change: `node scripts/check-migrations.mjs` must pass.
  - The FTS5 virtual tables and the `PRAGMA` options in `engine.rs` must behave the same.
  - This row is the base of the PostgreSQL track. Do not start any dialect work here.
- **Needs a test run:** `cargo test -p repomemo-storage`, and `node scripts/upgrade-test.mjs` on an existing environment, run by the maintainer.

## V0.11.119 Provider linking completes it (SA-1, first part)

- **Read:**
  - `apps/server/src/identity.rs`: `callback` (line 411), `exchange` (line 255), `complete` (line 484), `sync_groups` (line 897).
  - `crates/storage/src/identity.rs`: `link_identity`, `gate_identity_flow`, `complete_identity_flow`.
- **Do:**
  - At `callback`, after the token exchange, store the verified claims sealed in the flow row (it already holds a JSON `Value`) and do nothing else: no link, no enrolment, no invitation, no group sync.
  - Move every one of those actions into `complete`, after `gate_identity_flow` has accepted the proof and the confirmation code.
  - Apply them in one transaction where the storage allows.
- **Watch:**
  - The sign-in flow (not linking) must keep working.
  - A completed flow cannot be completed twice: mark it used inside the same transaction.
- **Tests** in `apps/server/src/tests/` (the identity tests use a scripted provider):
  - a callback without `complete` leaves no identity link and no group membership;
  - a normal link still works end to end.
- **Needs a test run.**

## V0.11.120 Provider linking stays with its starter (SA-1, second part)

- **Do:**
  - When the flow starts (`POST /v1/profile/identity` and the sign-in start), set a cookie `repomemo_idflow` carrying a random value, `HttpOnly`, `Secure` (unless the server runs on plain HTTP for development, as the other cookies decide), `SameSite=Lax`, `Path=/v1/identity`, `Max-Age` equal to the flow's lifetime.
  - Store its hash in the flow.
  - Refuse the callback and `complete` when the cookie is missing or does not match, with the same error the expired flow gives.
- **Watch:** the desktop app finishes provider flows in the system browser and returns by deep link. Read `apps/desktop/src-tauri/src/deeplink.rs` and check that the browser that started the flow is the one that finishes it. If it is not, stop and record the problem in the changelog instead of shipping a broken desktop sign-in.
- **Tests:** a flow finished with a second cookie jar links nothing; the first jar's flow works.

## V0.11.121 System administrators by address, once (SA-2)

- **Read:** `crates/storage/src/system.rs` `promote_system_admins` (line 127), its call at start in `apps/server/src/lib.rs`, and `verification.rs` (V0.11.113 already refuses the email change).
- **Do:**
  - Migration `0115_promoted_admins.sql`: a table `system_admin_promotions(email TEXT PRIMARY KEY, user_id TEXT, promoted_at TEXT)`.
  - On the first start with a given listed address, promote only an account that exists *and* has a verified email, and record it.
  - At later starts, promote an address only when it has no record yet and its account was verified before the record time of the setting. Keep it simple: store `first_seen_at` per address, and promote only accounts whose `email_verified_at` is earlier.
  - Log in one line what to do for a listed address that cannot be promoted (`repomemo-server users promote <email>` if the console has it; otherwise say *promote from System › Users*).
- **Watch:** the archive does not carry this table (it is server state). Anonymization must clear `user_id` in it.
- **Tests:** registering a listed address and restarting promotes nothing; an account verified before the address was listed is promoted once.

## V0.11.122 A new address waits for its link (SA-3)

- **Read:** `apps/server/src/verification.rs` `change_email` (line 165), `crates/storage/src/organizations.rs` `upsert_workspace_member` and its organization twin, and mention resolution in `crates/api/src/mentions.rs` and the storage `mentions.rs`.
- **Do:**
  - Migration: `users.pending_email TEXT`, `users.pending_email_token_hash TEXT`, `users.pending_email_expires_at TEXT`.
  - `change_email` writes the pending fields and mails the link to the *new* address, plus a notice to the old one. The verify route swaps `email` only when the link is used.
  - Membership by email and mentions match `email` only when it is verified.
- **Watch:**
  - Two accounts may have the same pending address. The swap must re-check uniqueness and refuse with a clear message.
  - The archive's people are carried by name and address: use the current `email`, never the pending one.
- **Tests:** a pending address grants no membership and resolves no mention; after the link it does; the real owner can still be invited while someone else's change is pending.

## V0.11.123 Archive imports bounded (SA-8, rest)

- **Read:** `apps/server/src/workspace_import.rs` (`read_archive` at line 417, `MAX_RUNNING_IMPORTS` at line 67), `crates/api/src/archive.rs` (`read_archive_entries` at line 233, `next_entry`), and the bounds V0.11.111 added.
- **Do:**
  1. Run the whole read in `tokio::task::spawn_blocking` with an `AtomicBool` cancellation checked per entry. Cancel when the request is dropped.
  2. Count decompressed bytes as they are read. Refuse when they pass the manifest's declared total plus 1 %, or the 100:1 ratio.
  3. Make unknown entries an error instead of a warning.
  4. Count synchronous imports, dry runs included, in the running-import limit, and release the slot in a guard.
  5. Before receiving, check free disk space against the upload size plus `REPOMEMO_DISK_FLOOR_MB`.
- **Watch:** existing archives exported by 0.10 and 0.11 must still import. The fixtures in `apps/server/src/tests/archive_roundtrip.rs` must stay green.
- **Tests:** an archive whose entries decompress past the manifest is refused; a third concurrent import gets 429; an unknown entry is refused with its name.

## V0.11.124 Document readers limited (SA-9)

- **Read:** `crates/ingestion/src/reader.rs` (the reader process, `set_memory_limit_mb`), the preview and detail paths in `crates/api/src/lib.rs` and `versions.rs`, and the indexing entry in `apps/server/src/indexing.rs`.
- **Do:**
  - A server-wide `tokio::sync::Semaphore` sized by the new `REPOMEMO_DOCUMENT_READERS` (default: CPU count, at least 2) around every reader start.
  - A preview cache keyed by content hash and preview kind on disk under the data folder, with a size cap (reuse `REPOMEMO_PREVIEW_CACHE_MB` if it exists, otherwise add it).
  - Charge previews to the heavy quota (`apps/server/src/quotas.rs`).
  - Kill the reader when the request future is dropped: a guard that ends the child process.
  - Run indexing and trash-restore extraction in `spawn_blocking`.
- **Docs:** both settings go in DEVELOPMENT_COMMANDS and the production guide.
- **Tests:** a unit test of the semaphore wrapper (N+1 callers, at most N inside); a cache hit does not start a reader.
