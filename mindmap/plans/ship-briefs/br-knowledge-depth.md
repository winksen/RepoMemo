# Briefs: BR. Knowledge depth (V0.11.199 to V0.11.225)

Procedure: [README](README.md). The study each row comes from, with file and line references as of 2026-12-02: [indexing and knowledge study](../../analysis/2026-12-02-indexing-and-knowledge-study.md). Its guardrails (§9) apply to every row.

**Rules for this track:**
- **Both databases.** Every migration comes in both dialects (V0.11.167), and every search change is written for FTS5 and `tsvector`. A row that cannot do both stops and says so.
- **Benchmark gate.** A row that changes ranking records the benchmark's numbers before and after in its changelog, per group, on both backends. **Needs a test run**: `npm run retrieval:eval`, run in CI or by the maintainer.
- **Index version.** Rows that change stored passages bump `INDEXER_VERSION` (`crates/indexer/src/lib.rs:22`) once each.
- **Citations never move.** A passage's id and line range are what citations hold; read the *citation durability* tests (`apps/server/src/tests/citation_durability.rs`) before changing chunking.
- **AI is optional.** Everything before V0.11.222 runs without a provider.

## V0.11.199 Retrieval benchmark (KE1)

- **Read:** `docs/evaluation/ask-eval-v1.json` and the script that runs it (`scripts/cairn-eval.mjs`), and the knowledge fixture in `apps/server/src/tests/knowledge_fixture.rs`.
- **Do:**
  - **Fixture.** `docs/evaluation/retrieval-v1/files/` with about 150 files: Markdown, notes, 6 PDFs, 6 Word, 4 Excel, 4 PowerPoint, code in Rust, TypeScript and Python, and 10 issue JSON files in the connector format. Write the content yourself, plausible and coherent (one fictional company). No real people.
  - **Queries.** `docs/evaluation/retrieval-v1/queries.json` with about 120 queries, each with its `group` (exact, paraphrase, identifier, file name, french, question, multi-hop, stale trap) and the relevant file paths and line ranges.
  - **Runner.** A Rust test binary or a server test (`apps/server/src/tests/retrieval_eval.rs`) that indexes the fixture into a fresh storage, runs each query through `hybrid_search` in keyword mode, and prints recall@5, recall@10, MRR, nDCG@10 and zero-result rate per group. It writes `docs/evaluation/retrieval-v1/baseline.json` when asked (`--record`), and fails when a group drops more than 0.02 below the baseline.
  - **Recorded vectors.** Run once with a provider by the maintainer and stored in `vectors.bin` beside the fixture, so CI can run the hybrid mode without a provider. Until then, CI runs keyword mode only.
  - Add `"retrieval:eval"` to `package.json`, and a CI job on SQLite and PostgreSQL.
- **Watch:** the fixture's binary documents must be small, under 200 KB each. Generate them with a script you commit (`scripts/make-retrieval-fixture.mjs`) rather than committing opaque files you cannot review.

## V0.11.200 Whole passages and their origin (KA1, KA3)

- **Read:** `crates/api/src/agent/tools/atoms.rs` (`search_evidence`, the 600-character cap at line 22), `crates/storage/src/search.rs:288` (meaning-hit snippets), Ask's prompt assembly in `crates/api/src/lib.rs`, and V0.11.112's neighbour expansion.
- **Do:**
  - Return the top three passages whole, bounded at 2,400 characters each and expanded by V0.11.112.
  - Prefix each passage with a one-line header: `title · path · locator · kind · verified|needs review · changed <date> · untrusted` (only the parts known).
  - Ask gets the same header.
- **Watch:** untrusted text stays inside the existing untrusted quoting (ADR 0006 §5). The header goes outside the quote and is produced by the server, never copied from the file.

## V0.11.201 Representation column (KS3)

- **Do:**
  - Migration: `chunks.representation TEXT NOT NULL DEFAULT 'text'` with an index on `(workspace_id, representation)`.
  - Backfill from the image marks in chunk metadata (`visual_description`, `image_metadata`).
  - Replace the JSON checks in `search.rs` and the citation code with the column.
- **Tests:** image search unchanged; a non-`text` passage is never cited.

## V0.11.202 Word and PowerPoint structure (KI1)

- **Read:** `crates/ingestion/src/lib.rs:342` (`extract_docx_text`), `documents.rs:845` (`slides_to_text`), and `crates/indexer/src/lib.rs:88` (which kinds chunk by heading).
- **Do:**
  - Make extraction return `Vec<Section { heading_path, locator, lines }>`.
  - Word headings come from `w:pStyle` `Heading1` to `Heading9` and from `w:outlineLvl`. Tables become `a | b | c` lines under their heading.
  - Each slide is a section with locator `slide N: <title>`.
  - The indexer chunks inside sections as it does for Markdown, writing the locator into `heading_path` (`Scope > 2.1 Budget`) and into chunk metadata `locator`.
  - Index version bump.
- **Watch:** keep the plain-text path for files that have no styles. A Word file without headings must give the same passages as before, apart from the size cap of V0.11.105.

## V0.11.203 PDF pages and mail headers (KI1)

- **Do:**
  - Use `pdf_extract::extract_text_from_mem_by_pages` (already in `Cargo.lock` 0.12.1). Keep blank lines inside a page as paragraph breaks. Each page is a section `page N`.
  - Mail: headers (From, To, Date, Subject) form one section and the body another.
- **Watch:** the reader runs in a child process (`reader.rs`). Return sections over the same channel, and keep the memory and time limits.

## V0.11.204 Citations show the place

- **Do:**
  - Add `locator` to the citation and search-hit shapes, both in the server's responses and as generated types (`npm run types:generate`, or `scripts/generate-types.mjs`).
  - Show it on `SearchHitCard.tsx`, CAIRN's citation chips, and the file page.
  - The PDF viewer (`DocumentViewer.tsx`) opens at `#page=N`.

## V0.11.205 Spreadsheet headers (KI2)

- **Read:** `documents.rs:717` (`sheets_to_text`).
- **Do:**
  - The first non-empty row of a sheet is its header.
  - Chunk in groups of 40 rows or 1,600 characters, whichever comes first, and repeat the header line at the top of each chunk's text.
  - Tables of six columns or fewer are written as `Column: value; Column: value`.
  - The line range stays the rows' own.
  - Index version bump.

## V0.11.206 Document metadata (KI3)

- **Do:**
  - Read `docProps/core.xml` (title, creator, created, modified) for Word and PowerPoint, the PDF Info dictionary, mail headers, and Markdown front matter (YAML between `---` lines; parse with the YAML crate already in the tree if one is; otherwise a tolerant key-value reader).
  - Store them in `artifacts.metadata_json.document`, show them on the file page, and add `author` and `document_date` to `push_search_filters` (`helpers.rs:283`).
- **Watch:** author names are file content. They go out with the file in archives and are never linked to accounts.

## V0.11.207 Titles, paths and kinds in keyword search (KC2, KC3)

- **Do:**
  - **SQLite:** recreate `chunks_fts` with a third column `context`, using `tokenize='unicode61 remove_diacritics 2'`. Weigh it in `bm25(chunks_fts, 1.0, 2.0, 1.2)` (text, heading, context). This is one migration that rebuilds the table: copy text and heading from `chunks`, and compute context in Rust after the migration through a re-index job, since SQL cannot split paths well.
  - **PostgreSQL:** add a `context` column to `chunks` and give it weight `C` in the generated `tsvector`.
  - On rename and on folder move (find both in `artifacts.rs`), refresh the context of that file's chunks.
- **Watch:** keep `snippet()` and `ts_headline` on the text column only.

## V0.11.208 Identifiers in keyword search (KC3)

Split camelCase, PascalCase, snake_case and kebab-case identifiers found in a passage (code passages: the symbols already extracted by tree-sitter; other text: words matching `[A-Za-z][a-z0-9]+[A-Z]` and words with `_`) into words, and append them to `context`. Bump the index version.

## V0.11.209 Names and symbols ranked (KR4)

- **Read:** `search.rs:66` (`search_symbols`), the fusion in `crates/retrieval/src/lib.rs:344`.
- **Do:**
  - **Names index.** SQLite gets an FTS5 table with `tokenize='trigram'` over artifact titles, paths and symbol names. PostgreSQL gets `pg_trgm` GIN indexes on the same columns.
  - **Fusion.** Add a third ranked list to the fusion: exact, then prefix, then trigram similarity.
  - **Did you mean.** On a zero-result search, return the best trigram match over 0.4 as `did_you_mean`, and show it on the Retrieval page.

## V0.11.210 Word endings by language (decision D16)

- **Do:**
  - Add a `language` workspace setting (`en`, `fr`, `none`; default `none` for existing workspaces, and the template's language for new ones).
  - At indexing, compute stems with the `rust-stemmers` crate (Snowball, English and French) and store them in a `stems` column.
  - **SQLite:** a fourth FTS5 column. **PostgreSQL:** weight `D` in the `tsvector`.
  - At query time, stem the query words with the same stemmer and OR them with the exact words.
  - Changing the language queues a re-index of that workspace.
- **Watch:** never use PostgreSQL's own `english` configuration. Both databases must stem identically, so stems are computed in Rust.
- **Gate:** the benchmark's English and French groups must not drop.

## V0.11.211 Kinds from rules (KC5)

- **Read:** `crates/domain/src/lib.rs:1281` (`ArtifactType`), `crates/api/src/lib.rs:302` (where kinds are set today), and the ranking profiles in `crates/templates`.
- **Do:**
  - A rule table in `crates/indexer` (or `ingestion`):
    - front matter `type:`;
    - paths `adr/`, `decisions/`, `docs/decisions/`, `NNNN-*.md` gives decision;
    - `runbooks/` gives runbook;
    - `postmortems/` and `incidents/` give incident;
    - `openapi.*` and `swagger.*` give API spec;
    - titles starting with `ADR`, `RFC` or `Postmortem`.
  - Store `kind_rule` in metadata and show it on the file page (*Kind: decision, from its folder*).
  - A writer can change the kind. Store `kind_set_by`, so the rules never overwrite a person's choice.

## V0.11.212 Evidence labels (KC5)

Reuse the task labels' tables and screens (migration `0073`, `task_labels.rs`, `web/TaskLabels.tsx`):
- either add an `artifact_labels(artifact_id, label_id)` table, or generalise the join with a `target_kind` column. Choose the smaller change and write the reason in the changelog;
- add a label filter to Evidence and to `push_search_filters`;
- add a ranking rule `label` to the profiles;
- carry labels in archives.

## V0.11.213 Team memory in search (KR2, D17)

- **Read:** `crates/storage/src/memory.rs:292` (`LIKE`), `crates/api/src/agent/team_memory.rs:89`.
- **Do:**
  - Add a keyword index over cards: an FTS5 table `memory_cards_fts(title, body, cited_titles)` on SQLite, and a generated `tsvector` on PostgreSQL. Keep it current on every card write, revision and citation change.
  - Add a route returning matching cards, or extend the search response with a `memory` group.
  - Show the *Team memory* group above passages on the Retrieval page and in the command palette, each card keeping its *Needs review* badge.

## V0.11.214 Team memory by meaning (KR2)

- **Do:**
  - Embed cards in the background with the workspace's embedding provider, in `memory_card_embeddings`, under the same budget rules as passages.
  - Search them hybrid.
  - Replace `team_memory`'s load-every-card with the top 8 current cards for the question.
- **Watch:** a card in a closed folder's workspace, or a restricted one, follows the same access as before. Test with the access matrix (`apps/server/src/tests/access_matrix.rs`).

## V0.11.215 Links from every document (KL1)

- **Read:** `crates/api/src/mentions.rs:372` (`refresh_workspace_mentions`), `find_mentions`, migration `0035_artifact_mentions.sql`, and `apps/server/src/directory_import.rs:421` (the link rewriting).
- **Do:**
  - In `index_artifact_inner`, for text artifacts, run `find_mentions` plus a Markdown link parser (`[x](path)`, `[[wiki]]`, app addresses `/spaces/…/files/…`, relative paths resolved against the file's folder, backticked symbols, task keys `[A-Z]+-\d+`).
  - Store them as `link` and `task` edges. Task targets need `artifact_mentions.to_task_id` or a new `artifact_task_mentions` table, because `to_artifact_id` references artifacts.
  - Show *Linked from* on the file page.
- **Watch:** untrusted sources keep the untrusted mark on their edges. Refreshing must delete the old edges of the file in the same transaction.

## V0.11.216 Broken links

Add a Health detector beside `outdated_evidence_referenced` in `crates/api/src/health.rs`: a link edge whose target is missing or retired. Its fix action opens the source file. Test it by retiring a linked file.

## V0.11.217 One model for relations (KL2, study D3)

Add an SQL view `knowledge_edges` over `links`, `artifact_mentions`, `task_references`, `project_references`, `artifact_lifecycle.superseded_by` and folders, in both dialects. Similarity stays computed (`meaning.rs`) and joins in Rust. Add one storage function `edges_for(kind, id, reader)` that filters by the reader's access.

## V0.11.218 Map and neighbourhood (KL3)

`crates/api/src/knowledge_map.rs` reads the view, and the client's map (`web/map/`) gets toggles per relation kind and origin. Add a *Connections* card on the file page from `edges_for`.

## V0.11.219 Related, memory and symbols for agents (KA2)

- **CAIRN:** add a `related` tool in `crates/api/src/agent/tools/` over `edges_for`.
- **MCP:** `apps/server/src/mcp.rs` gets `related`, `recall_memory` (V0.11.213 and V0.11.214) and `find_symbol`.
- Keep the token's workspace limits.
- **Tests:** in `evidence_tools.rs` and the MCP tests, a closed folder's file never appears.

## V0.11.220 Ranking signals (KR7)

Add to the ranking profile code:
- cited by an approved card: ×1.2;
- inbound links, log scaled: up to ×1.15;
- needs review: ×0.9;
- near-duplicates (same content hash): keep the newest.

Keep the 1.5× cap. Gate on the stale-trap and multi-hop groups.

## V0.11.221 Context in embedded passages (KD4)

`crates/api/src/embeddings.rs:18` builds `title > heading`. Add folder path, kind and locator. That needs a re-embedding: schedule it through the existing rebuild plan with its cost shown, not silently.

## V0.11.222 File digests (KD1, D9)

- **Do:**
  - A table `file_digests(artifact_id, content_hash, model, summary, key_terms_json, questions_json, created_at)`, both dialects, rebuilt on import and not exported.
  - A background job with origin `digest` under the daily allowance and the organization budget (V0.11.82's accounting).
  - A workspace setting off by default. Turning it on shows the estimated cost: file count × average tokens, from the existing estimator.
- **Watch:**
  - Digests of untrusted files are marked untrusted.
  - A closed folder's files get no digest that CAIRN can read.
  - Generated text is labelled with `GeneratedLabel` (V0.11.157).

## V0.11.223 Digests in search and CAIRN

Index each digest as a chunk with `representation = 'digest'` (V0.11.201). It is never citable: a hit resolves to the file's best passages. CAIRN's `read_file` and summary paths use the stored digest when its hash matches.

## V0.11.224 Looked for, not found (KE2)

- **Do:**
  - Aggregate per workspace and per day: zero-result searches, searches followed by another within 30 s, and CAIRN searches whose results nobody cited.
  - Keep query text only within the chat and trace retention (V0.9 retention settings), and show it to administrators only with a count of at least 3 people, so no single person's words are exposed (as V0.11.40 did for upkeep).

## V0.11.225 Brief drift (KA5)

When the files added and retired since the brief's approval pass 20 % of the workspace's files, show administrators a notice on the Overview (`CairnBriefNotice.tsx`). The share is a constant for now.
