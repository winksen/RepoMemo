# Performance: targets, runs and results

> **Branch of:** [TECHNICAL_MINDMAP.md](../TECHNICAL_MINDMAP.md) · **Roadmap:** [R4 (V0.1.76)](../ROADMAP.md#v0176-release-candidate), [R10 (V0.2.54)](../ROADMAP.md) · **Status:** V0.3.4. The runs below are the maintainer's: they need release builds, which this repository's rules keep from the automated work, so the result columns are empty until they are recorded. V0.3.4 adds the record sheet at the end of §3 (what to run, at which commit, and where each figure goes); nothing was run for it and no figure in this page is invented.

RepoMemo promises that a workspace stays quick when it is large. The numbers it promises were set at V0.1.74, measured at V0.1.76 (R4), and are checked again at V0.2.54 with the sources V0.2.x added: **a remote repository of 100,000 files** and **a tracker with 10,000 issues**.

---

## 1. Targets

| What | Target | How it is asked |
|---|---|---|
| Keyword search | p95 under 300 ms | `POST /v1/workspaces/{id}/search` |
| The dashboard | p95 under 500 ms | `GET /v1/dashboard` (three grouped queries) |
| Knowledge map and health | under 2 s on first load, then cached | `GET …/knowledge-map`, `GET …/health` |
| Map and health after one changed file | under 10% of the first, full run | P11 (V0.2.8) |
| A repository sync with nothing changed, and after one changed file | each under 10% of the first sync | R10 |
| Everything above | still holds with 100,000 repository files, or 10,000 issues, in the workspace | R10 |

## 2. The runs

All four are `#[ignore]`d tests that print their timings, so they never run in CI. Use **release** builds: the debug numbers of V0.1.74 were ten times slower and are not a verdict. Each leaves its data in the system temp folder only while it runs.

```powershell
# 50,000 passages: search, the dashboard's queries, the first search that builds the vector index, and (V0.2.154) a page of
# the file list among 100,000 files (REPOMEMO_PERF_LISTED_FILES sets how many)
cargo test -p repomemo-storage --release performance_at_scale -- --ignored --nocapture

# 50,000 passages: the knowledge map and health, first load, cached, and after one changed file (REPOMEMO_PERF_PASSAGES sets the size)
cargo test -p repomemo-api --release map_and_health_at_scale -- --ignored --nocapture

# A repository of 100,000 files: the first sync, a sync with nothing changed, a sync after one changed file,
# then search, the map and health on what it indexed (REPOMEMO_PERF_FILES sets the size)
cargo test -p repomemo-api --release repo_sync_at_scale -- --ignored --nocapture

# A tracker with 10,000 issues through a connector: the passes it takes, the time to index them, then search,
# the dashboard, the map and health (REPOMEMO_PERF_ISSUES sets the size)
cargo test -p repomemo-server --release ten_thousand_issues -- --ignored --nocapture
```

**What the repository run measures, and what it does not.** A remote repository is a bare partial clone on the server that the sync engine reads exactly like a local one, and `repo_sync_at_scale` builds a local repository of that many files (with `git fast-import`) and syncs it: it measures everything after the clone. The transfer of the clone is git's and the host's, and is bounded by `REPOMEMO_REPO_CLONE_MAX_MB` and `REPOMEMO_REPO_CLONE_TIMEOUT_MINUTES`, not by this run.

**What the issues run measures.** A stand-in for GitHub serves the issues the way GitHub pages them. A sync reads at most 30 pages of 100 and resumes from its cursor, so 10,000 issues take at least four passes; the test triggers them one after another and prints each. Issues have no comments here (a comment costs a request each, within the sync's budget of 500).

Each run asserts the targets it can (search p95, the dashboard, the map and health, the 10% rules) and prints the rest.

## 3. Results

Record a run here when it is made: the date, the machine, the commit, the build and the figures.

| Measure | Target | V0.1.76 (R4: release build, 50,000 passages) | V0.2.54 (R10) |
|---|---|---|---|
| Keyword search, p95 | 300 ms | 63 ms | *to record* |
| Meaning search, p95 | | 112 ms | *to record* |
| The dashboard's grouped queries, p95 | 500 ms | 6 ms (figures) | *to record* |
| Knowledge map, first load | 2 s | 0.5 s | *to record* |
| Health, first load | 2 s | 0.4 s | *to record* |
| Map and health after one changed file | 10% of the first | 4.6% (debug build) | *to record* |
| Repository of 100,000 files: first sync | | | *to record* |
| …a sync with nothing changed | 10% of the first | | *to record* |
| …a sync after one changed file | 10% of the first | | *to record* |
| …keyword search p95 / map / health | 300 ms / 2 s / 2 s | | *to record* |
| 10,000 issues: passes and time to read them | | | *to record* |
| …time to index them | | | *to record* |
| …search p95 / dashboard / map / health | 300 ms / 500 ms / 2 s / 2 s | | *to record* |
| A page of 50 in the file list (`GET …/artifacts`), 100,000 files in the workspace, p95 | 100 ms | | *to record (V0.2.154)* |
| SQLite read tuning (V0.2.159): keyword search p95, figures and file list, with `REPOMEMO_SQLITE_CACHE_MB=0` and `REPOMEMO_SQLITE_MMAP_MB=0` (SQLite's defaults) and then with the new defaults (32 and 256) | no slower anywhere | | *to record (V0.2.159): run `performance_at_scale` twice, once for each setting, and write both columns here* |

### Record sheet (V0.3.4)

Track M changed what is measured (SQLite read tuning, a paged file list, compression, a sync that stops when nothing changed), so the runs are made at two commits and compared, on the same machine and with the same sizes:

| Label | Commit | What it is |
|---|---|---|
| **Before track M** | `7291584` (`Update V0.2.148`) | The last release before the backend hardening |
| **After track M** | `457d094` (`Update V0.2.162`) | The release that closed track M |
| **Now** | the release being checked | The current tree; the same as the line above unless later releases touched the paths measured |

For each label: `git checkout <commit>`, then the four commands of §2 on a release build. Before track M the file-list page and the read tuning do not exist, so those rows have only the later columns (the run at `457d094` and after is made twice for the tuning, with `REPOMEMO_SQLITE_CACHE_MB=0 REPOMEMO_SQLITE_MMAP_MB=0` and with the defaults). Write the machine once, then the figures, and keep the lines the tests print.

| Field | Value |
|---|---|
| Date and who ran it | |
| Machine (CPU, memory, disk) and operating system | |
| Rust toolchain (`rustc --version`) | |

| Measure | Target | Before track M | After track M | Now |
|---|---|---|---|---|
| Keyword search, p95 | 300 ms | | | |
| Meaning search, p95 | | | | |
| The dashboard's grouped queries, p95 | 500 ms | | | |
| A page of 50 in the file list, 100,000 files, p95 | 100 ms | *not built* | | |
| Knowledge map and health, first load | 2 s | | | |
| Map and health after one changed file | 10% of the first | | | |
| Repository of 100,000 files: first sync / nothing changed / one changed file | 10% of the first, for the last two | | | |
| 10,000 issues: passes, time to read, time to index | | | | |
| SQLite read tuning: search p95 with the defaults of SQLite and with 32 and 256 | no slower | *not built* | | |

A target that is missed becomes a release of the 0.3 line (it takes the next number), after §4 says where to look.

## 4. Where to look when a number is missed

- **Search or the dashboard**: the query plans in `crates/storage/src/search.rs` and `stats.rs`; the Performance log category (`log_performance_level`) records the duration and size of each.
- **Map and health**: the per-file cache of `crates/api/src/meaning.rs` (P11); a full run recomputes every file's meaning.
- **A repository sync**: `crates/api/src/repo_sync.rs` reads the tree once, compares hashes with the stored files and indexes only what changed; the last author and date come from one `git log` pass (`crates/git`). A sync with nothing changed should read the tree and stop.
- **Issues**: the `MAX_PAGES_PER_SYNC` and `MAX_REQUESTS_PER_SYNC` limits of `crates/api/src/connectors.rs`, and indexing, which is the same queue as for files.

---

## 5. Capacity: many people at once (V0.11.263)

The runs above ask one question at a time. This one has 50, then 200, virtual people searching, asking, opening pages and uploading for
three minutes each, against 100,000 passages. It has not been run: the maintainer runs it and records the figures here.

**Start a server for it** (release build, an empty data folder, never one people work on), with the per-person limits out of the way:

```powershell
$env:REPOMEMO_HEAVY_REQUESTS_PER_MINUTE = "1000000"
$env:REPOMEMO_UPLOADS_PER_HOUR = "1000000"
$env:REPOMEMO_WORKSPACE_STORAGE_MB = "102400"
```

Set it up in the browser, then run:

```powershell
$env:REPOMEMO_LOAD_PASSWORD = "the administrator's password"
node scripts/load-test.mjs --url http://127.0.0.1:3020 --email you@example.com
```

The first run fills the workspace (about 2,000 documents) and waits for indexing; it prints the workspace's id, and
`--workspace <id>` reuses it. The last thing printed is the table below. "Ask (retrieval only)" is the search a question runs before a
model is called, so no model is needed.

**SQLite** — date, commit, machine: *to record*

| What | People | Answered | p50 | p95 | Errors |
|---|---|---|---|---|---|
| *to record* | | | | | |

**PostgreSQL** — *to record, once the server runs on it (the PostgreSQL rows of 0.11 are not built).*

| What | People | Answered | p50 | p95 | Errors |
|---|---|---|---|---|---|
| *to record* | | | | | |

Then put the p95 figures and the machine in the table of [DEPLOYMENT.md](../../docs/DEPLOYMENT.md), *By number of people*.

---

## 6. Search among many files (V0.14.20)

The questions of the retrieval benchmark, with other passages around the 150 files that answer them. The other passages are sixty words
drawn from the benchmark's own, each as frequent as it is there, so common words come up in every one of them; real files are kinder.

```powershell
$env:REPOMEMO_RETRIEVAL_OTHERS = "10000,100000,1000000"   # the sizes; 10,000 and 100,000 without it
$env:REPOMEMO_RETRIEVAL_EVERY = "3"                       # one question in three; all of them without it
cargo test -p repomemo-api --test retrieval_eval search_among -- --ignored --nocapture
```

A million passages take about 1 GB on SQLite, removed at the end, and 2 GB on PostgreSQL (`REPOMEMO_TEST_DATABASE_URL`).

**2026-12-25, V0.14.20, one question in three (40), a debug build, 14 processors; PostgreSQL 15 in a container, its data in memory.**
Keywords only: no vectors are recorded. Recall is at 10; the time is the mean of the eight groups, and of the slowest one.

| Other passages | Database | CAIRN: recall | MRR | Time | Slowest group | Search page: recall | Time | Exact text that is nowhere |
|---|---|---|---|---|---|---|---|---|
| 10,000 | SQLite | 0.80 | 0.73 | 18 ms | 42 ms | 0.50 | 10 ms | 11 ms |
| 10,000 | PostgreSQL | 0.82 | 0.75 | 81 ms | 124 ms | 0.53 | 42 ms | 12 ms |
| 100,000 | SQLite | 0.70 | 0.57 | 82 ms | 201 ms | 0.48 | 34 ms | 0.1 s |
| 100,000 | PostgreSQL | 0.72 | 0.62 | 285 ms | 487 ms | 0.50 | 152 ms | 0.07 s |
| 1,000,000 | SQLite | 0.59 | 0.44 | 1.5 s | 5.0 s | 0.43 | 0.5 s | 3 s |
| 1,000,000 | PostgreSQL | 0.66 | 0.46 | 3.4 s | 10.0 s | 0.48 | 1.8 s | 1 s |

What it says:

- **Up to 100,000 passages** keyword search is quick on both. At a million it is not: a question matches most passages by its common
  words, and each match is read to be scored.
- **What is lost with size is wording.** Reworded questions go from 0.40 to 0.20 and then to 0.00 on SQLite (0.20 on PostgreSQL). File
  names (0.80 or better) and exact words hold. Only search by meaning can bring the others back, and it is not measured here.
- **When V0.14.102 is needed.** Search by meaning compares the question with every vector, and took 112 ms at the 95th percentile for
  50,000 passages (V0.1.76, section 3). In proportion, that passes the 100 ms V0.14.102 aims at **from about 50,000 passages**, and takes about two
  seconds at a million. That is worked out, not measured. V0.14.102 does not make keyword search quicker, which needs its own work
  above 100,000 passages.

---

## 7. The index against whole files (V0.14.21)

Every answer of the benchmark is in a passage of its file: reading and cutting the files lose none. These are the ones CAIRN's search leaves
out of its first ten passages, with the step that lost each, on SQLite on 2026-12-25, by keywords only:

| Group | Question | File that answers | Lost by |
|---|---|---|---|
| paraphrase | how long do I have to report that I am ill | employee-handbook.docx | words: the passage holds no word of the question |
| paraphrase | who pays when the hosting company is down | supplier-contract-northwind.pdf | words: the passage holds no word of the question |
| paraphrase | suspicious email what should I do | phishing.md | words: the passage holds no word of the question |
| paraphrase | someone stole our data what now | data-breach-procedure.docx | passage: another passage of the file was given |
| paraphrase | biggest number of simultaneous users we can serve | load-test-results.md | words: the passage holds no word of the question |
| question | How often are fire drills held in the offices each year? | procedure-incendie.docx | words: the passage holds no word of the question |
| multi-hop | database replaced after the November incident | adr-007-database.md | passage: another passage of the file was given |
| multi-hop | invoice service database and its alert | svc-adour.md | order: the passage comes at place 31 by its words |
| multi-hop | invoice service database and its alert | runbook-adour.md | order: the passage comes at place 17 by its words |
| multi-hop | restart the search service at night | runbook-rhone.md | order: the passage comes at place 39 by its words |

- **Words** (5): the passage says it in other words, or in another language. Search by meaning is what can find it; until vectors are recorded the
  benchmark cannot tell.
- **Order** (3): the passage is found, too far down. They are questions with two answers; the second file is hidden behind the first one's subject.
- **Passage** (2): the right file is given, with another of its passages. CAIRN can still reach it, with `read_file`.

To print it again, and to have a model answer every question from the ten passages and then from the whole files (240 requests; it runs
on your Ollama and has not been done yet):

```powershell
$env:REPOMEMO_RETRIEVAL_ASK = "<a model you have pulled>"
cargo test -p repomemo-api --test retrieval_eval whole_files -- --ignored --nocapture
```

An answer counts as right when it copies the words of the passage. The last lines name the questions on which the two differ.
