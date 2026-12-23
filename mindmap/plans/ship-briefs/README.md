# Commit briefs for V0.11.114 to V0.11.274

One brief per row of the [release index](../../RELEASES_0.11.md#every-release), grouped by track. The index row says *what* and *done when*. The brief says *where* in the code, *how*, *what goes wrong*, and *what to test*. Read the row, then its brief, then the files the brief names, and only then write code. The [ship plan](../2026-12-09-0.11-ship.md) holds the design and the decisions (D1 to D19).

| Track | Brief |
|---|---|
| BL, BM. Opening and open audit findings (V0.11.114 to V0.11.124) | [bl-bm-opening-and-audit.md](bl-bm-opening-and-audit.md) |
| BN, BO. Building blocks and pages (V0.11.125 to V0.11.150) | [bn-bo-blocks-and-pages.md](bn-bo-blocks-and-pages.md) |
| BP. Less noise (V0.11.151 to V0.11.161) | [bp-less-noise.md](bp-less-noise.md) |
| BQ. PostgreSQL (V0.11.162 to V0.11.198) | [bq-postgresql.md](bq-postgresql.md) |
| BR. Knowledge depth (V0.11.199 to V0.11.225) | [br-knowledge-depth.md](br-knowledge-depth.md) |
| BS. Decisions and glossary (V0.11.226 to V0.11.233) | [bs-decisions-and-glossary.md](bs-decisions-and-glossary.md) |
| BT. Hardening and reliability (V0.11.234 to V0.11.247) | [bt-hardening.md](bt-hardening.md) |
| BU, BV, BW. Personal edition, team installs, shipping (V0.11.248 to V0.11.274) | [bu-bw-shipping.md](bu-bw-shipping.md) |

## The procedure for every commit

1. **Read before writing.** Read the row, its brief, and every file the brief names. If the code differs from what the brief says (a function moved, a table was renamed), trust the code, then write the difference in the changelog's *Notes*.
2. **Change only what the row says.** A fix noticed on the way becomes a note in the changelog, not part of the commit.
3. **Add the tests the brief lists** next to the existing ones:
   - storage: `crates/storage/src/tests.rs` or a module's own `#[cfg(test)]`;
   - server: `apps/server/src/tests/<area>.rs`;
   - web client: `apps/desktop/src/test/<name>.test.tsx`;
   - scripts: `scripts/<name>.test.mjs`.
   A test must fail without the change. Say in the changelog which test proves the row.
4. **Version.** Run `npm run version:set -- 0.11.N`.
5. **Changelog.** Add a `## V0.11.N (date)` section in the existing format: one plain sentence, then *Changed* (what a person or an API client notices), *Try it* (where to click, what should happen), *Checks* (exactly what was run and what was not). Never write that something passed when it was not run.
6. **Docs.**
   - User guide: when something visible changes.
   - [API.md](../../../docs/API.md): when a route changes.
   - [DEVELOPMENT_COMMANDS.md](../../../docs/DEVELOPMENT_COMMANDS.md): when a setting changes.
   - [TECHNICAL_MINDMAP.md](../../TECHNICAL_MINDMAP.md): when a route, a setting, a migration or an architecture point changes.
   - [FUNCTIONAL_MINDMAP.md](../../FUNCTIONAL_MINDMAP.md): when behaviour changes.
   - The row's status in the release index and the roadmap: 🔜 becomes 🧪 with the date.
   - For an audit row: the [audit](../../security/2026-12-02-0.12-security-audit.md)'s status column and the [audit index](../../security/2026-12-02-security-audit-rows.md).
7. **Checks before committing:**
   - Rust: `cargo fmt --all`, then clippy with `-D warnings` on the crates touched.
   - TypeScript: ask before `npm run typecheck`.
   - Scripts: run the `npm run …:check` a row names (they are node scripts; no server, build or Vite).
   - Never start a server, Vite, Tauri or a build, and never run `cargo test` unless the maintainer said yes for that row (see *Verification* below).
8. **Commit.** Use `Update V0.11.N` with a body of two to four `- ` lines, no trailer. One row per commit.
9. **Stop and say so** when a row cannot be finished as written (a missing route, a design question the brief does not answer). Leave the row 🔜 with a note in the changelog rather than inventing scope.

## Migrations

- The next file is `crates/storage/migrations/0115_<name>.sql`. Lock it with `node scripts/check-migrations.mjs --lock`.
- From V0.11.166, every migration also gets `crates/storage/migrations/postgres/<same number>_<name>.sql`, and V0.11.167's check enforces it.
- A new table or column needs, in the same row:
  - its archive handling (`crates/storage/src/archive*.rs`, `crates/domain/src/archive_import.rs`): exported, or rebuilt on import;
  - its anonymization handling (`crates/storage/src/accounts.rs` `anonymize_user`) when it names a person.
- `INDEXER_VERSION` lives in `crates/indexer/src/lib.rs` (6 today). Bump it in every row that changes stored passages.

## Verification: what a commit can prove

Implementation commits run static checks only (`cargo check`, clippy, the node `…:check` scripts), and the changelog says *Tests were not run*. That is acceptable for screens. It is not enough for:
- the storage port to PostgreSQL (BQ);
- the indexing rows (BR), whose done-when is a benchmark number;
- the security rows (BM, BT), whose done-when is an attack refused.

For those rows the brief says **Needs a test run**, and the changelog's *Checks* names the exact command for the maintainer: a `cargo test -p <crate> <filter>`, the CI job, or the benchmark. Such a row stays 🧪 until that run is recorded. How those runs happen is the maintainer's decision D20 (see the ship plan).

## The words of the product

Everything a person reads follows [DESIGN.md](../../../DESIGN.md) and, from V0.11.151, the words rule: one line of help per panel, at most 120 characters; sentence case; buttons start with a verb; toasts are one short sentence; no "successfully", no exclamation marks, no emoji, no "AI-powered". Errors and successes are toasts (`showToast`), never inline banners. Backgrounds and text are pure greys.
