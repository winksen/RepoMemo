# Code quality review: 2026-12-29

> **Scope:** the whole repository at V0.14.228 (`efc22672`): 183,654 lines in 456 Rust source files, 39,762 lines in 457 TypeScript source files, their tests, and the pipeline. The desktop shell (`src-tauri`) was only counted, not reviewed.
> **Reference:** [Code quality referential](../../docs/CODE_QUALITY.md). Rule numbers below are its rules.
> **Method:** tools first, then reading. Reviewed by an assistant, on code written by assistants; it is not an independent human review.
> **Not run:** no test, build or server, by the repository's rule. What is said about tests comes from CI logs.
> **Since then:** [section 10](#10-after-the-repairs-30-december-v014250) says what was repaired and [section 11](#11-after-an-independent-second-look-30-december-v014264) what a second reader found and which claims it corrects; the score is now 65 / 100, still a Fail.

## 1. Verdict

**Fail: 57 / 100, with one open Blocker.**

The code is better than its process. Line by line, this is not typical careless generated code: almost no duplication, almost no
`any`, almost nothing that can panic, typed errors, and comments that give reasons. What fails is what should prove it. **None of the
180 CI runs GitHub lists has passed, a clean clone does not compile, and nobody could tell, because red is the normal state.** The assistants are
told not to run the tests, on the understanding that something else does. Nothing automatic does so successfully.

Fixing the Blocker is small. Without it, every other number here is an opinion about code that nobody has shown to work.

## 2. Score

| Section | Weight | Score | Why |
|---|---|---|---|
| GATE | 12 | **2** | Q-1, Q-2, Q-3: thorough jobs, none of which can stop anything |
| REV | 5 | **4** | Q-7: small changes, well described, but pushed straight to `main` with no second look |
| SLOP | 7 | **8** | Duplication 0.3% and 0.6%, no `TODO`, no stubs; about 40 unused exports |
| ARCH | 7 | **7** | One-way crates and generated types; very large files, 7 import cycles |
| CPLX | 7 | **4** | Q-5: a few enormous functions in the most important places |
| TS | 7 | **7** | `strict`, one `any`, no `@ts-ignore` in source; nothing checks promises |
| REACT | 8 | **5** | Q-6: 151 breaches of React's rules in 72 files, with no linter to see them |
| RUST | 9 | **8** | 2 `unwrap` in production code; lost error causes keep it from 9 |
| ASYNC | 5 | **7** | Blocking work is mostly moved off async threads; very large futures |
| DATA | 7 | **6** | Q-4: locked migrations and bound values, but one path can lose a backup |
| SEC | 6 | **7** | Regular reviews; the weekly sweep is red and SQL's compile-time guard is waived centrally |
| TEST | 10 | **4** | Q-3: about 2,300 tests that nothing shows passing |
| UI | 4 | **8** | Contrast, targets, dialogs and bundle size are checked by scripts |
| DEP | 3 | **7** | Locked, licensed, waivers with dates; one new advisory blocks |
| DOC | 3 | **8** | Unusually complete; code comments carry release history |

## 3. Findings to act on

### Q-1 · Blocker · A clean clone does not compile (GATE-2)

`apps/server/src/lib.rs:907` embeds `docs/api/openapi.json` with `include_str!`. `.gitignore:32` ignores `/docs/api`, so the
file is on the maintainer's disk and nowhere else. Since V0.12.157 (2026-12-24) the server cannot be built by CI, by Docker or
by anyone who clones the repository. Of the 25 failed jobs of the last run, 21 trace to this file. It is the only embedded
file that is not committed.

**Fix:** ignore `/docs/api/*` and add `!/docs/api/openapi.json`, then commit the file. The Postman collections beside it stay ignored.

### Q-2 · Blocker, with Q-1 · No CI run has passed, and nothing requires one (GATE-1, GATE-3, GATE-4)

- GitHub lists 180 runs of the CI workflow since October: **170 failed, 10 cancelled, 0 succeeded.**
- `main` has no branch protection. [Security sweeps](../../docs/SECURITY_SWEEPS.md) says these checks block; they do not.
- The weekly security workflow failed on its last three runs.
- `rust-toolchain.toml` says `stable`. CI has Rust 1.101 and fails Clippy on `needless_borrows_for_generic_args`; this machine has 1.100 and passes.

Other causes in the last run, hidden behind Q-1: a compression check of the web image; `RUSTSEC-2026-0724` in `zbus`; and one
PostgreSQL 15 test, `a_dump_of_postgres_is_restored_into_an_empty_schema`, where `pg_restore` sends a setting that version 15
does not know (`transaction_timeout`). The last one may affect real restores and deserves a look of its own.

### Q-3 · High · The tests are written but not shown to pass (TEST-3)

There are 1,434 Rust tests and about 865 web tests.

- **Web tests:** in the seven latest completed runs on `main`, the job stopped at an earlier step every time. They did not run once.
- **Rust tests:** they do not compile in CI since Q-1. Before it, V0.11.501 had 10 failures in `repomemo-api`, and Cargo stopped there, so later crates were not tried. Whether those 10 still fail is unknown.
- **Storage on PostgreSQL** is the exception: 328 passed, 1 failed.
- Of the last 600 commits, 396 add 30 lines or more of source; 136 of those (34%) also touch a test.
- No coverage or mutation testing exists, so the strength of the tests is not known.

### Q-4 · High · A failed re-seal can lose a backup without saying so (DATA-4, DATA-5, SLOP-4)

`reseal_backup` in `apps/server/src/backup.rs:1389-1398` renames the backup to `<name>.replaced.partial`, then puts the new one
in its place. If that second rename fails, the rollback is `let _ = rename_with_retries(…)` and the new copy is deleted. If the
rollback fails too, as a locked folder on Windows can cause, or the server stops between the two renames, the only copy is the
`.partial` folder. The error does not say so, and `prune` (`backup.rs:786`), which runs after the next backup, deletes everything
that ends in `.partial`. It needs two failures in a row, so it is unlikely, but it destroys what exists for the bad day.

**Fix:** give the set-aside folder a suffix `prune` does not match, report a failed rollback with that path, and test the failure of each rename.

### Q-5 · High · A few functions are far beyond review (CPLX-1, CPLX-2, CPLX-6)

The median Rust function is 13 lines, which is excellent. The tail is not:

| Function | Lines | Cognitive complexity |
|---|---|---|
| `execute`, `apps/server/src/system/console.rs:543` | 1,529 | 129 |
| `run_message`, `apps/server/src/agent.rs:315` | 672 | 119 |
| `merge_workspace_data`, `crates/storage/src/archive_import.rs:251` | 487 | 51 |
| `sync_repo`, `crates/api/src/repo_sync.rs:540` | 397 | 100 |
| `build_state`, `apps/server/src/lib.rs:416` | 365 | 158 |
| `run_pass`, `apps/server/src/maintenance.rs:193` | about 180 | 128 |
| `SharedWorkspaceDetail`, `web/WorkspaceDetail.tsx:42` | 239 | 256 (limit 15) |
| `ArtifactDetail.tsx:73` | 267 | 135 |
| `EvidenceSection`, `web/workspace/EvidenceSection.tsx:59` | 450 | 118 |
| `AssistantPanel.tsx:140` | 590 | 103 |

In all, 96 Rust functions exceed 100 lines, 51 exceed complexity 25, and 79 TypeScript functions exceed 15. `run_message` decides
the role, the model, the quota, the memory and the tools of every CAIRN answer in one body; that is where a mistake is both
most likely and most expensive. `console.rs` is long but regular: one function per command is a mechanical change.

### Q-6 · High · React's rules are broken, and no linter is installed (GATE-5, REACT-1 to REACT-4, TS-4)

The web client has no ESLint. The code holds `eslint-disable` comments for a linter that does not exist. Run from outside the
repository, it reports in production code:

| Rule | Hits | Meaning |
|---|---|---|
| `exhaustive-deps` | 52 | An effect can use an old value |
| `set-state-in-effect` | 52 | Copies or derives state in an effect; an extra render, sometimes a flash of the old value |
| `refs`, `purity`, `immutability`, `preserve-manual-memoization` | 47 | Rendering is not pure |
| `no-misused-promises`, `no-floating-promises` | 39 | A failure may go nowhere |
| `jsx-a11y`, all rules | 38 | 16 are `autoFocus`, often right in a dialog |

Most are not bugs today; I read about a dozen and several are deliberate and commented. One is a real defect:
**`OrganizationAdministration`** (`web/Organization.tsx:66-70`) loads members in an effect with no guard and is rendered without a
`key` (`web/Dashboard.tsx:161`). Switch organization while the first answer is on its way and the late one shows the members of
the wrong organization, next to buttons that act on the current one.

The state itself is heavy: 814 `useState`, 212 `useEffect`, 32 `useState` in `AssistantPanel` alone. Reading through the query
cache is well done (`lib/useServerState.ts`), but 22 effects still load data by hand, and no screen uses mutations.

### Q-7 · High · Nobody but the author looks (REV-3)

About 100 commits a day, five days in a row, go straight to `main`. They are small (median 92 lines, 4 of 535 over 1,000) and well
described, which is better than most teams. But no pull request, no second reader and no working gate means one author's blind spot
becomes everyone's. A 2026 study of agent changes found that reviewers judge plausible generated code more kindly than its
redundancy deserves, so the second look should work from the referential, not from an impression.

## 4. Medium and Low

| # | Severity | Finding | Rule |
|---|---|---|---|
| Q-8 | Medium | No `[workspace.lints]`, so the strictness lives only in the CI command; 22 `#[allow]` have no `reason` (some explain themselves in a comment) | RUST-7 |
| Q-9 | Medium | 120 `map_err(\|_\| …)` drop the cause, 18 in `identity.rs`. Hiding it from the caller is right; not logging it makes sign-in failures hard to diagnose | RUST-3 |
| Q-10 | Medium | About 198 `let _ =` on a result. Those read are mostly cleanup, but none says why it is safe, which is how Q-4 stayed hidden | SLOP-4 |
| Q-11 | Medium | Every statement goes through `AssertSqlSafe(sql.to_owned())` (`crates/storage/src/db.rs:409`), so sqlx's guard against built SQL is off everywhere. In 126 formatted statements, those sampled insert only fragments made by code | DATA-1 |
| Q-12 | Medium | `crates/domain/src/lib.rs` holds 4,148 lines of types; 61 Rust source files exceed 800 lines, some of them tests in the same file | ARCH-5, CPLX-3 |
| Q-13 | Medium | Stricter compiler flags find 211 unchecked index reads and 142 optional-property mismatches in web source | TS-8 |
| Q-14 | Medium | 34 type names exist in both `types.ts` and the generated file. The file explains why, but drift is possible | ARCH-4 |
| Q-15 | Medium | 87 very large futures, 24 to 30 KB in the CAIRN path | ASYNC |
| Q-16 | Low | 196 unused imports, types and variables (119 in `types.ts`), 42 unused exports, some with an API call behind them | SLOP-2 |
| Q-17 | Low | 7 import cycles, six of them around `web/lazy.tsx` | ARCH-3 |
| Q-18 | Low | About 2,660 version tags such as "(V0.9.157)" in code comments. Git already knows, and they bury the useful half of the comment | DOC-6 |
| Q-19 | Low | No formatter for TypeScript: 2,362 lines over 160 characters, some holding a whole component | GATE-5 |
| Q-20 | Low | React 18, one major version behind; `moduleResolution: "Node"` is the legacy mode | DEP-5 |

## 5. What is good, and should be protected

- **Rust error handling.** Two `unwrap` in 183,000 lines, both after a `push`. No `todo!`, no `dbg!`, no undocumented `unsafe`. Errors are classified once (`map_storage_error`) into honest answers, and a panic in a request is caught and answered.
- **Untrusted files** are parsed with panics contained and memory bounded.
- **Little duplication:** 0.32% in TypeScript, 0.64% in Rust, no clone over 24 lines. Studies of assistant-written code usually find the opposite.
- **Types across the wire** are generated from Rust and checked for drift.
- **House checks** that few projects have: released migrations locked, every route called or listed with a reason, contrast, bundle size, documentation against code. All those run here pass locally.
- **Honest limits:** 28 `shortcut:` notes say what is not handled, and advisory waivers have dates.

## 6. Suspected, then refuted

| Suspicion | Outcome |
|---|---|
| Text cut at an offset found in its lower-case copy could panic on accents | The copies use `to_ascii_lowercase`, which keeps the length; `health.rs:1244` handles the other case explicitly |
| Dozens of `unwrap` in `agent/eval.rs`, `agent/injection.rs`, `ai/contract.rs` | All compiled for tests only |
| The access token missing from query keys mixes accounts | Deliberate; the cache is cleared when the account changes (`lib/api/core.ts:174`) |
| Health and review panels can show another workspace's answer | They are remounted with a `key` |

## 7. In what order

1. **Commit the API description** (Q-1), pin Rust to an exact version, then repair what CI shows next until one run is green. Expect real test failures once it compiles.
2. **Protect `main`** with the fast jobs as required checks (Q-2).
3. **Fix the backup re-seal** and the organization race (Q-4, Q-6), each with its test.
4. **Install the linters** of the referential with a baseline that can only shrink (Q-6, Q-8).
5. **Split `run_message`**, then `SharedWorkspaceDetail`, then the console, one change each, after the tests run (Q-5).
6. **Add a second look**: a fresh session reviewing each change against the referential, and a person for sign-in, permissions, migrations, backup and deletion (Q-7).

Steps 1 to 3 would lift the Blocker and, if the tests turn out green, two of the five High findings. *Pass with conditions* then
needs 65 points and a planned row for each High that remains.

## 8. Baseline for the next review

| Measure | Today | Tool |
|---|---|---|
| Successful CI runs, of 180 | 0 | `gh run list` |
| Duplicated lines, TypeScript / Rust | 0.32% / 0.64% | jscpd, 70 tokens, 8 lines |
| Rust functions over 100 lines / complexity over 25 | 96 / 51 | Clippy 1.100 |
| TypeScript functions over complexity 15 | 79 | eslint-plugin-sonarjs |
| React rule breaches, source only | 151 in 72 files | eslint-plugin-react-hooks |
| Promise rule breaches, source only | 39 | typescript-eslint |
| Production `unwrap` / `expect` | 2 / about 22 | Clippy |
| `map_err` that drops the cause / `let _ =` on a result | 120 / 198 | Clippy |
| Direct indexing and slicing / text slicing | about 670 / 222 | Clippy |
| Unchecked index reads / optional-property mismatches | 211 / 142 | `tsc` 5.9.3 |
| Unused exports / import cycles | 42 / 7 | knip / madge |
| Known production vulnerabilities in npm | 0 | `npm audit` |

Counts leave tests out by path and by `#[cfg(test)]` blocks; a few test-only files compiled from `mod` declarations remain in
the Rust figures, so read those as close, not exact. Many indexing hits are JSON lookups, which do not panic when reading.

## 9. Not covered

- No test was run, so no test's quality was proved; about 865 web tests were counted and part of one file read.
- Security beyond coding rules: see the [latest sweep](../security/2026-12-27-security-sweep.md).
- The desktop shell, the shell and PowerShell scripts, the workflows' content, CSS and SQL plans.
- Speed at run time, memory and real accessibility with a screen reader.
- The ten largest functions were measured, but only `execute` and `run_message` were read, and only in part.

## 10. After the repairs (30 December, V0.14.250)

The findings above describe V0.14.228 and are left as they were written. This is what became of them.

**Verdict: 66 / 100, still a Fail until CI has run once on these commits.** Everything passes on this machine; nothing has been
pushed, so the Blocker is repaired but not shown to be. The repairs were made and judged by the same assistant.

| # | State | What was done, and what is left |
|---|---|---|
| Q-1 | Repaired, to be confirmed by CI | The API description is committed (V0.14.229) |
| Q-2 | **Open, High** | The causes found are repaired: Rust is pinned, the `zbus` advisory, the compression check, the PostgreSQL 15 restore, checks that hid others. Left: a green run, then protecting `main`, which the owner of the repository decides |
| Q-3 | Repaired, to be confirmed by CI | Every Rust and web test was run. 39 of the server, 83 of the web client and a few of other crates failed; all were read, and 1,560 Rust tests and 890 web tests pass. No coverage or mutation testing yet |
| Q-4 | Repaired | The old backup stays whole until the new one is in its place, with a test of each way the swap can end (V0.14.234) |
| Q-5 | **Open, High** | `run_message`, `execute` and `SharedWorkspaceDetail` are split. `build_state`, now the most complex Rust function, `run_pass`, `sync_repo` and `merge_workspace_data` are next. The limit now blocks new ones: 94 Rust functions over 100 lines and 51 over the complexity limit are counted by file |
| Q-6 | Repaired, backlog Medium | The organization race is gone and ESLint blocks new breaches. The old ones, 555 in 196 files with 144 of React's rules, are counted in `eslint-suppressions.json` |
| Q-7 | **Open, High** | The second look is described in the referential and asked for by the pull request template. It has not been used yet, not even for these repairs |
| Q-8 | Repaired | Workspace lints; every exception has a reason |
| Q-9, Q-10, Q-15 | Medium | Counted and blocked from growing: 113 lost causes, 188 ignored results, 109 large futures (87 when first counted; 46 are in the console, whose commands are now functions of their own) |
| Q-16 | Partly | Unused imports are gone and blocked; unused exports are not |
| Q-11 to Q-14, Q-17 to Q-20 | As before | |

### What running the tests showed

The first review could only say that nobody knew. These faults had failing tests that nobody saw, or were found on the way:

| Fault | Severity | Repaired in |
|---|---|---|
| A source file nested thousands of levels deep stopped the whole server while it was indexed | High | V0.14.235 |
| Deleting a file removed every citation of it, so memory cards never said that their source was gone, and the history of such a card could not be opened | High | V0.14.237 |
| A backup made with the tools in the image did not restore into PostgreSQL 15 or 16 | High | V0.14.233 |
| Templates saved by an organization were never offered to it | Medium | V0.14.238 |
| The account of a program could not be added to any workspace | Medium | V0.14.239 |
| Evidence filters left out files that the list names by that type | Medium | V0.14.241 |
| A task without a status was refused, though the description calls it optional; missing files answered 400; spaces lost in Confluence pages; and others | Low to Medium | V0.14.240, 242, 243 |

### Corrections to the first review

- **Promises (Q-6).** Of the 39 breaches reported, 37 are forms whose `onSubmit` handler catches its own errors, and the other two also handle theirs. None loses a failure. The rule now allows the first kind.
- **Web tests.** The first review counted about 865; there are 890.

### Score

| Section | Before | After | Why |
|---|---|---|---|
| GATE | 2 | **3** | Capped by the Blocker until a run is green; `main` is still open |
| REV | 4 | **4** | Described, not practised |
| SLOP | 8 | **8** | Unused imports and made-up chart data gone; unused exports remain |
| ARCH | 7 | **7** | |
| CPLX | 4 | **5** | Three of the worst are split and none may grow, but the counts barely moved: 96 to 94 Rust functions over 100 lines, 51 over the complexity limit before and after |
| TS | 7 | **8** | The strict rules block |
| REACT | 5 | **7** | The defect is repaired and the rules block; the backlog is long |
| RUST | 8 | **8** | |
| ASYNC | 7 | **7** | |
| DATA | 6 | **8** | Backup, restore and citations |
| SEC | 7 | **7** | |
| TEST | 4 | **7** | They pass here; how strong they are is still unknown |
| UI | 8 | **8** | |
| DEP | 7 | **8** | No open advisory |
| DOC | 8 | **8** | |

With a green run and `main` protected, GATE leaves its cap and the total is about 70. *Pass* (80) needs Q-5 and Q-7 closed
and the backlogs well down.

## 11. After an independent second look (30 December, V0.14.264)

A separate session, which had not made the repairs, read the 22 commits V0.14.229 to V0.14.250. Its answer was **do not push
yet**: two High findings, six Medium and about a dozen Low. Each was checked against the code and the CI logs, and checking them
turned up two more faults, one of them High. It is the first time REV-3 was applied here, and it paid for itself.

The commits were pushed the same day, so CI ran for the first time since the build broke in V0.12.157: **13 of its 33 jobs failed**. Each cause is
in this table. Five of the 13 came from the server that did not start on PostgreSQL.

| Finding | Severity | State |
|---|---|---|
| **The server did not start on PostgreSQL**, since V0.12.130. Found while checking the others: the server tests had only been run on SQLite here | High | Repaired in V0.14.251 |
| **A new version of a file could stay out of search**: uploaded while the old one was being read, it was never read itself. Found by a server test that failed on PostgreSQL only; SQLite has it too | Medium | Repaired in V0.14.261 |
| Clippy failed on Linux, and its backlog was counted on Windows but compared on Linux | High | Repaired in V0.14.253 and 257 |
| Container jobs of CI could not pass, whatever the product did: refused passwords, a wrong field, a wait that was missing, dependencies compiled twice | High | Repaired in V0.14.252 and 253, to be confirmed by the next run |
| Six server tests failed on the Windows runner of CI, whose temporary folder goes by a short name that is refused on purpose | High | Repaired in V0.14.262 |
| Two new advisories in `zbus` and `zvariant`, which the desktop app uses on Linux | High | Repaired in V0.14.263 |
| The image scan lists high findings in Caddy, with no written exception (DEP-4) | High | 13 are now 8 (V0.14.260). **Open**: V0.14.265 |
| A backup sealed again was not on the disk when the old one was deleted | Medium | Repaired in V0.14.254 |
| The restore into PostgreSQL had no test of a failure | Medium | Tested in V0.14.255; it left nothing behind |
| A card with a deleted source lost its name after a save, and could be confirmed for nothing | Medium | Repaired in V0.14.256 |
| Both backlogs could be raised by hand | Medium | Refused since V0.14.257 |
| Part of the files whose passages changed were not read again | Medium | Repaired in V0.14.258 |
| The desktop shell is left out of Clippy and the tests in CI | Medium, older | **Open**: V0.14.269 |
| Rare ends of backup, trash, templates and search | Low | One repaired in V0.14.254 and one in V0.14.259. **Open**: V0.14.270 |

It found no weakened test, no change of behaviour in the three refactors, and no secret.

### Corrections to section 10

- **Q-2** did not name these causes. A log that says *failed* in 25 places has more than one reason, and only the first of each job had been read.
- **Q-4** said that each way the swap can end has a test. Two do; a first rename that fails and an old folder that cannot be deleted do not.
- **Q-6** said that new breaches are blocked. They were, except by someone who raised the count.
- **"Every test passes"** was true on SQLite, and for storage on PostgreSQL. The server had not been tried on PostgreSQL, where 232 of its tests failed. It has now been: its 487 tests pass on PostgreSQL 15 with these repairs, and the 332 of storage on both.
- **The time limit of the image cache** had been called too strict. It was right: every dependency was compiled again with each change.

### Score

**65 / 100, still a Fail** until CI has run green. Two sections go down from section 10, the others stay:

| Section | Section 10 | Now | Why |
|---|---|---|---|
| DATA | 8 | **7** | The backup and the restore each had a gap the repairs had not seen |
| DEP | 8 | **6** | Eight high findings in the web server's libraries have neither a repair nor a written exception |

What is open and High has a planned row: Q-2 (V0.14.265 and 266), Q-5 (V0.14.267 and 268) and Q-7 (V0.14.271).

### Where a person should read

An assistant wrote these lines and another one read them. They decide whether data survives and who gets in, so REV-3 asks for a person:

- **Backup and restore:** `replace_folder`, `clear_leftovers`, `reseal_backup` and `remove_backup` in `apps/server/src/backup.rs`; `reseal_file_inner` in `backup_crypto.rs`; `restore_postgres` and `fill` in `crates/storage/src/pg_tools.rs`.
- **Deletion:** `delete_artifact_by` in `crates/storage/src/artifacts.rs`, the removal of a repository in `repo.rs`, and the restore of a file in `trash.rs`.
- **Access:** `upsert_workspace_member` in `apps/server/src/organizations.rs`; organization templates in `crates/api/src/template.rs` and `apps/server/src/templates.rs`.
