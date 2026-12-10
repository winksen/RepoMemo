# V0.11.273 evidence record: the ship line

Prepared 2026-12-10 from V0.11.272 and the corrections of V0.11.273. It is a local candidate, not a published artifact.
**No walkthrough below has been performed**: no server was started, no browser, desktop app or installer opened, nothing was
built to run and no test was executed. Every result cell is pending, so the rows stay 🧪 (built, not validated) and not ✅.

## What the row asks, and where it stands

| Asked | State |
|---|---|
| Walk every row from V0.11.69 on a server on SQLite | **Owed.** The sheet is below |
| The same on a server on PostgreSQL | **Not possible.** The backend is not built: V0.11.168 to V0.11.198 are open |
| The same in the personal edition | **Owed.** Its installer has never been built |
| The browser journeys | **Owed.** The commits are not pushed, so the job has never run; it is advisory |
| The capacity figures | **Owed.** [performance.md §5](performance.md#5-capacity-many-people-at-once-v011263) has the procedure and empty tables |
| The benchmark | **Owed.** The runs of [performance.md §2](performance.md#2-the-runs) |
| Every row is ✅ or narrowed in the guides | No row is ✅. The guides were searched for the unbuilt features and promise none |

## Static checks

| Check | Result |
|---|---|
| `cargo check --workspace --all-targets` | Passes with no warning, tests included |
| `cargo clippy --workspace --all-targets -- -D warnings` | Passes **on the maintainer's working copy**, which holds an uncommitted change to `crates/api/src/agent.rs` removing two unused re-exports. The committed file still has them, and clippy rejects them |
| `cargo fmt --all --check` | Passes |
| `npm run typecheck` | Passes, after the correction below |
| `types:check` | Passes, after the correction below |
| `troubleshooting:check` | Passes, after the correction below |
| `routes:check` | Passes: 373 routes, 353 called by the client, 20 listed with a reason, none owed |
| `words:check`, `styles:check`, `migrations:check` (120 files), `container:check`, `version:check` | Pass |
| `cargo deny`, `npm audit`, zizmor | Pass (at V0.11.272; gitleaks was not run) |
| `check-accessibility` | **Fails**, 3 problems: two clickable chart shapes with no keyboard way (`OverviewCharts.tsx:73` and `:74`) and one 18 px button (`.shared-assistant-chip button`) |
| `docs:check` | **Fails**, 24 problems: 22 rows of the 0.12 index marked done with no changelog entry, and both mindmaps still describe V0.11.82 |
| `templates:check` | **Fails**, 3 template ids written in `TemplateArt.tsx`, as before this line |
| `desktop:check` | **Fails** on `ProviderSignIn.tsx`, as before this line |

**Corrections made in V0.11.273.** The client's generated types had not been regenerated since jobs gained retries (V0.11.246);
`docs/TROUBLESHOOTING.md` did not list the reworded error for a missing session secret (V0.11.249).

## Never run

- Any test: `cargo test`, the client's tests, the tests of the scripts. Tests written in this line have only been type-checked.
- Any build of a release: the server, the desktop app, the personal installer, the server MSI, the container images.
- Any GitHub workflow of this line. `ci.yml` and `release-tests.yml` were invalid YAML until V0.11.265, so CI has not run these
  tests for a long time: expect failures the first time.

## Rows by track, from V0.11.69

| Track | Built, waiting to be tried | Not built |
|---|---|---|
| BJ. Look and feel | 69–98 | |
| BK. Retrieval and hardening | 99–113 | |
| BL. Opening the ship plan | 114–115 | |
| BM. Open audit findings | 116–119, 121–124 | 120 |
| BN. Building blocks | 125–129 | |
| BO. Pages in the Overview's style | 130–150 | |
| BP. Less noise | 151–161 | |
| BQ. PostgreSQL for team servers | 162–167 | 168–198 |
| BR. Knowledge depth | | 199–225 |
| BS. Decisions and glossary | | 226–233 |
| BT. Hardening and reliability | 234–247 | |
| BU. Personal edition | 248–260 | |
| BV. Team installs | 261–264 | |
| BW. Shipping 1.0 | 265–272 | |

137 rows built, 67 not built. Team servers run on SQLite.

## The walk

Each release's *Try it* lines in [CHANGELOG.md](../../CHANGELOG.md) say what to do and what should happen.

| # | Walk | Rows | Result |
|---|---|---|---|
| 1 | Push a branch and let CI run: tests, browser journeys, third-party notices | all | pending |
| 2 | A team server on SQLite, new: setup, then every page in light and dark, as owner, writer, viewer and guest | 69–161 | pending |
| 3 | The same server upgraded from V0.9.176 and from V0.11.113 data | 270 | pending |
| 4 | Hardening: retries, backups and restore, connection limits, two tabs, an archived workspace | 116–124, 234–247 | pending |
| 5 | The personal edition: install, first start, lock, capture from the tray, backup and restore, move to a team server, update, portable copy | 248–260, 268 | pending |
| 6 | Team installs on Windows: the server MSI (and its two refusals of V0.11.272), the desktop MSI by policy | 261–264, 272 | pending |
| 7 | A release in a fork: tag a candidate, read the draft, verify a download's attestation | 265–267 | pending |
| 8 | The load test: `node scripts/load-test.mjs`, then fill the tables | 263 | pending |
| 9 | The four timed runs of [performance.md §2](performance.md#2-the-runs), release builds | the whole line | pending |

## Open before 1.0

- **SW-2**, high: releases are made in one repository and fetched from another (row V0.11.275,
  [the sweep](../security/2026-12-10-security-sweep.md)).
- SW-4, low: the personal edition trusted whatever answered its port (fixed in V0.11.276).
- The three OFL-licensed fonts are allowed by name in the third-party notices; the maintainer has not confirmed it.
- There is no `LICENSE` file at the root of the repository.
- Private vulnerability reporting, which `SECURITY.md` sends people to, has to be turned on in the repository's settings.
