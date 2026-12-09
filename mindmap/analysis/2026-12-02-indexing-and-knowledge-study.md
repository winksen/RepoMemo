# Indexing, retrieval and knowledge links: study of 2026-12-02

> **Scope:** `main` at V0.11.13 with the working tree of 2026-12-02. The code that takes content in, indexes it, stores it, finds it, links it and hands it to AI: `crates/ingestion`, `crates/indexer`, `crates/retrieval`, `crates/storage`, `crates/api` (search, Ask, mentions, knowledge map, health, CAIRN's tools and brief) and `apps/server` (queues, imports, MCP).
> **Method:** the code and migrations were read against the [technical mindmap](../TECHNICAL_MINDMAP.md#6-core-pipelines), ADRs [0003](../../docs/decisions/0003-text-first-retrieval-before-semantic-search.md), [0004](../../docs/decisions/0004-embedded-vector-storage-before-qdrant.md), [0006](../../docs/decisions/0006-cairn-is-a-bounded-tool-loop-over-governed-evidence.md) and [0009](../../docs/decisions/0009-cairn-learns-a-workspace-through-a-reviewed-brief.md) and the [search guide](../../docs/SEARCH_AND_ASK.md). Nothing was run, built or measured. Each finding names the file and line it comes from, so it can be checked again.
> **Goal:** raise the maturity of content indexing, and of how AI (Ask, CAIRN, outside agents over MCP) understands each workspace and its artifacts.
> **Sizes:** S is one release row, M is a few rows, L is a track. **Feeds:** nothing yet. §10 proposes an order and §11 the decisions to agree; no row is added to a release index until the maintainer agrees.

---

## 1. Summary

RepoMemo's retrieval is careful where trust is at stake. Every passage has a stable identity and line range, and citations survive re-indexing. Retired, quarantined and closed evidence is filtered in SQL. CAIRN cites only handles it was shown, and everything works without AI. What holds it back is **depth**, not safety: the index knows the words of each passage, little about what the passage belongs to, and almost nothing about how artifacts relate.

Five findings stand out.

1. **Documents lose their structure on the way in.** Word headings, PDF pages, slides, sheets and mail headers are flattened to plain lines, then cut every 100 lines with no size cap. A PDF or a spreadsheet becomes a few oversized passages, and citations point at lines of extracted text rather than a page or a slide. Most of an oversized passage is never embedded (the first 6,000 characters are) and never read by Ask (2,500 are).
2. **Keyword search misses what people type.** The title, path and folder of a file are not in the keyword index. Query words lose their inner punctuation, so `user.service` becomes `userservice`, which never matches. A camelCase name is one token, and nothing is stemmed. CAIRN's `search_evidence` requires every word, so a question-shaped query from the model finds nothing in a workspace without embeddings.
3. **The team's best knowledge is the hardest to find.** Memory cards, the layer the product trusts most, are matched with `LIKE '%query%'` and by word overlap after loading every card. They have no full-text index, no embeddings, no place in ordinary search results and no MCP tool.
4. **Relations live in six places, and links are extracted from one kind of artifact.** Mentions of files, symbols, commits and items are found only in tracker issues and pull requests. A note that links to five other files, or names a symbol or a task key, creates no edge. The knowledge map draws only *similar* and *cites*.
5. **Nothing the AI learns about a file is kept.** Summaries are generated per request and thrown away. The approved brief is the only standing picture of a workspace, and it is one page. There is no file digest, folder digest, topic or entity for retrieval or for CAIRN to read.

None of this needs a new service. Most of the first two phases (§10) are deterministic, need no AI and fit in SQLite, and they make every later AI step better. The third phase adds AI-derived layers under the rules the brief already follows: generated text is labelled, never cited as evidence, budgeted, and reviewed before it steers CAIRN.

### Maturity, today and after the proposed work

Levels: **1** stored · **2** searchable · **3** structured (the index knows parts, kinds and context) · **4** connected (artifacts, cards, tasks and entities are linked and the links are used) · **5** self-maintaining (derived knowledge refreshes itself and is measured).

| Dimension | Today | Why | After phase C | Main items |
|---|---|---|---|---|
| Extraction | 2 | Text from 11 document formats (Word, Excel, PowerPoint, PDF, OneNote, mail); structure, locators and document metadata dropped | 4 | KI1–KI3 |
| Chunking and representation | 3 for code and Markdown, 2 for everything else | Tree-sitter code chunks and heading paths are good; line windows have no cap and passages carry no context | 4 | KC1–KC5, KS3 |
| Keyword retrieval | 2 | FTS5 with prefix terms; tokenizer mismatch, no title or path, no identifiers, no fuzziness | 4 | KC2, KC3, KR1, KR4 |
| Semantic retrieval and ranking | 3 | Hybrid with rank fusion, template ranking profiles, LLM rerank in Ask | 4 | KR3, KR5–KR7, KD3, KD4 |
| Curated knowledge | 3 | Cards with revisions, approval and staleness; weak retrieval | 4 | KR2, KA4 |
| Links and graph | 2 | Stored for cards, tasks, projects and tracker items; none from documents; no single view | 4 | KL1–KL6 |
| Derived understanding | 2 | One reviewed brief per workspace; nothing per file, folder or topic | 4 | KD1, KD2, KL4, KL6 |
| AI context assembly | 3 | Evidence ledger, untrusted quoting, team memory first; snippets only, no graph tools | 4 | KA1–KA5 |
| Evaluation | 1 | Six safety cases; no relevance metric | 4 | KE1–KE3 |

---

## 2. How it works today, and what to keep

```mermaid
flowchart LR
  U[Upload, note, repository, connector, import] --> X["Extract text<br/>ingestion/documents.rs"]
  X --> C{"Chunk<br/>indexer/lib.rs"}
  C -- Markdown, note --> H[By heading, ~1,600 chars]
  C -- code with a grammar --> T[By declaration, ~1,800 chars + symbols]
  C -- everything else --> W[100-line windows, no cap]
  H & T & W --> S[(chunks + chunks_fts)]
  S --> E[(chunk_embeddings + in-memory index)]
  S & E --> R["hybrid_search: FTS AND/OR + vectors, RRF, ranking profile"]
  R --> A[Ask: rerank, top 8 passages]
  R --> K[CAIRN and MCP: search_evidence snippets]
  M[(memory_cards via LIKE)] --> K
  L[("links, artifact_mentions,<br/>task/project references")] --> MAP[Knowledge map: similar + cites]
```

These parts are sound and every proposal below keeps them:

- **Stable passage identity.** `replace_artifact_index` matches chunks by content hash, so ids, vectors and citations survive a re-index ([§6.2](../TECHNICAL_MINDMAP.md#62-index-index_artifact--index_workspace--index_artifact_inner)).
- **Structure-aware code.** Tree-sitter chunking and symbols for eight languages, with the scope in `heading_path`.
- **Hybrid retrieval with trust signals.** Reciprocal rank fusion, template ranking profiles (verified, type, kind, path, recency) capped at 1.5× ([retrieval/src/lib.rs:177](../../crates/retrieval/src/lib.rs#L177)), retired and quarantined evidence filtered in SQL ([storage/src/lib.rs:1894](../../crates/storage/src/lib.rs#L1894)).
- **Incremental derived data.** File centroids and pairwise similarity are recomputed only for files whose stamp moved ([meaning.rs](../../crates/api/src/meaning.rs)).
- **Governed AI.** The evidence ledger, untrusted text quoted as data, closed folders, provider boundaries, and a brief an administrator approves before it reaches a prompt.
- **One switch for re-indexing.** `INDEXER_VERSION` (now 5, [indexer/src/lib.rs:19](../../crates/indexer/src/lib.rs#L19)) re-processes only what is older.

---

## 3. Extraction and chunking

### KI1. Documents lose their structure (M, no AI)

- **Word.** `extract_docx_text` ([ingestion/src/lib.rs:342](../../crates/ingestion/src/lib.rs#L342)) keeps paragraphs and breaks but not `w:pStyle`, so headings, lists and tables become plain lines. The result is chunked as plain text, because only Markdown, notes, decisions and runbooks are chunked by heading ([indexer/src/lib.rs:88](../../crates/indexer/src/lib.rs#L88)).
- **PowerPoint.** `slides_to_text` ([documents.rs:845](../../crates/ingestion/src/documents.rs#L845)) writes `Slide N: title` lines, but the chunker does not know they are boundaries, so a window can start in the middle of one slide and end in the middle of another.
- **PDF.** `pdf_text` ([documents.rs:922](../../crates/ingestion/src/documents.rs#L922)) reads the whole document at once and drops empty lines, so page and paragraph boundaries are gone. The `pdf-extract` 0.12.1 in `Cargo.lock` also offers `extract_text_from_mem_by_pages`.
- **Mail.** Headers and body are one stream.

**Effect.** A citation says *lines 412–480* of extracted text, which a reader cannot find in the original. Passages mix unrelated sections, which hurts both bm25 and embeddings.

**Proposal.** Extraction returns sections, each with a heading path, a **locator** (`page 3`, `slide 4: Roadmap`, `sheet Budget, rows 20–60`, `section 2.1 Scope`) and its lines. The indexer chunks inside sections as it does for Markdown, `heading_path` carries the heading and locator, and citations show the locator. Word headings come from `Heading1`…`Heading9` styles and the outline level. One `INDEXER_VERSION` bump.

### KI2. Spreadsheet rows lose their column names (S, no AI)

`sheets_to_text` ([documents.rs:717](../../crates/ingestion/src/documents.rs#L717)) writes `Sheet: name`, then each row as `a | b | c`. A window taken from the middle of a sheet holds numbers with no column names, so neither keyword nor meaning search can tell what they are.

**Proposal.** Treat the first non-empty row of a sheet as its header, chunk rows in groups (about 40 rows or 1,600 characters), and repeat the header line at the top of every chunk's text. The line range stays that of the rows themselves. For narrow tables (up to about six columns), write each row as `Column: value; Column: value`, which embeds much better.

### KI3. Document metadata is not read (S–M, no AI)

The type and language come from the extension only ([ingestion/src/lib.rs:123](../../crates/ingestion/src/lib.rs#L123)). Nothing reads Word and PowerPoint `docProps/core.xml` (title, author, created, modified), the PDF Info dictionary, the From, To, Date and Subject of a mail, or Markdown front matter.

**Proposal.** Store what is found in `artifacts.metadata_json.document`, show it in `file_facts` and on the file page, and use it as filters (author, document date). Front matter keys `type`, `status`, `tags` and `supersedes` feed KC5 and KL5. Author names are file content: they follow the file into archives and out with it, never into the accounts model.

### KI4. Scanned PDFs (keep the deferral)

Local OCR was deferred at V0.6.22 for lack of a pilot owner, and that decision stands. When it is reopened, one path needs no OCR engine on the server: a workspace with a vision provider could send rendered pages with a *transcribe* prompt instead of the *describe* prompt images use today. The text would be labelled generated. The cost is a page renderer, and that belongs with the deferral's own criteria.

### KC1. Line windows have no size cap (S, no AI, quick win)

`chunk_by_line_windows` ([indexer/src/lib.rs:400](../../crates/indexer/src/lib.rs#L400)) cuts every 100 lines (`TEXT_WINDOW_LINES`, line 9) whatever their length. It serves plain text, every extracted document, and code without a grammar (JSON, YAML, SQL, HTML, CSS, TOML, shell). A PDF whose paragraphs are single lines yields passages of tens of thousands of characters. The embedding pass sends the first 6,000 characters ([embeddings.rs:18](../../crates/api/src/embeddings.rs#L18)), Ask reads the first 2,500, and a keyword hit's snippet is 24 tokens. The rest is indexed for keywords only and is invisible to meaning search and to answers.

**Proposal.** Cap windows by characters, as Markdown already is (`split_section_by_chars`, [indexer/src/lib.rs:758](../../crates/indexer/src/lib.rs#L758)), at about 1,600 to 1,800 characters, and cut a single overlong line at a sentence or word boundary. Ship it with the first index-version bump.

### KC2. Passages carry no context into the keyword index (M, no AI)

`chunks_fts` indexes `text` and `heading_path` only ([0001_init.sql:77](../../crates/storage/migrations/0001_init.sql#L77)). The embedding input includes `title > heading` ([§6.4](../TECHNICAL_MINDMAP.md#64-semantic-search-cratesapisrcembeddingsrs-appsserversrcembeddingrs)), but keyword search sees no title, path, folder or kind. A runbook `Operations/failover.md` whose passage says "restart the connection pool" is not found by `failover pool`.

**Proposal.** Add a `context` column to `chunks_fts` holding the title, the words of the path and folder, the document kind and, with KC3, the split identifiers of the passage. Weigh the columns in `bm25()` (for example text 1.0, heading 2.0, context 1.2) and keep `snippet()` on the text column. Adding a column to an FTS5 table means recreating it, so this is one migration with a rebuild. Since a rename or a folder move changes the context without changing the content, those two paths refresh the context rows of the file.

### KC3. Query words and index words disagree (S for the query, M for the index)

- **Inner punctuation.** `fts_tokens` ([retrieval/src/lib.rs:416](../../crates/retrieval/src/lib.rs#L416)) deletes every character that is not a letter, a digit or `_` inside a word, while the index tokenizer (`unicode61`) splits on them. `user.service`, `multi-tenant`, `v2.3` and `api/v1` become `userservice`, `multitenant`, `v23` and `apiv1`, and find nothing. **Fix:** split on those characters and quote the pieces as a phrase (`"user service"*`). No migration.
- **Identifiers.** `unicode61` keeps `getUserById` and `PaymentService` as one token each, so `user` or `payment` does not find them. **Fix:** at index time, put the split form (`get user by id`, `payment service`) in the KC2 context column.
- **Endings.** Nothing is stemmed: prefix matching finds `deployment` from `deploy`, but `policies` never finds `policy`. Porter stemming is English only and the product serves French too; see decision D2.
- **Diacritics.** `chunks_fts` uses the `unicode61` default, while the chat index uses `remove_diacritics 2` ([0091_agent_chat_search.sql:8](../../crates/storage/migrations/0091_agent_chat_search.sql#L8)). Align them when the table is rebuilt for KC2.
- **Typos.** A misspelled word finds no passage. An FTS5 `trigram` table over titles, paths and symbol names only (small) gives fuzzy name matches and "did you mean", and feeds KR4.

### KC4. A matched passage loses its surroundings (S, no AI)

Chunks do not overlap, and Ask and CAIRN read only the matched passage. A sentence whose subject is in the previous chunk loses its meaning.

**Proposal.** Expand passages after ranking: add the neighbours with the same heading path (`chunk_index ± 1`) within the token budget. The matched passage is still the one cited; the reader of the answer sees the wider text. No migration.

### KC5. Kinds that never occur, and no tags on evidence (M; deterministic first, optional AI suggestion)

`ArtifactType` has `Decision`, `Incident`, `Runbook` and `ApiSpec` ([domain/src/lib.rs:1281](../../crates/domain/src/lib.rs#L1281)). Templates, ranking profiles, the map and the brief's digest name them. No ingestion path assigns them: pasted text becomes a Markdown document, note, file or code file ([api/src/lib.rs:302](../../crates/api/src/lib.rs#L302)), and uploads a Markdown document, file, image or code file. So a template's boost for decisions never fires. Labels exist for tasks only (migration 0073).

**Proposal.** Classify at index time from front matter (`type: decision`), path conventions (`adr/`, `decisions/`, `NNNN-title.md`, `runbooks/`, `postmortems/`, `openapi.yaml`, `swagger.json`) and title patterns, with the rule that matched shown on the file. People can change the kind. Optionally, the text model suggests a kind for files no rule matched, shown as a suggestion to confirm. Evidence labels reuse the task-label model (names, colours, merge) and become a search filter and a ranking rule.

---

## 4. Retrieval and ranking

### KR1. CAIRN searches with every word (S, no AI, quick win)

`search_workspace` runs `hybrid_search` in `KeywordMode::AllTerms` ([api/src/lib.rs:894](../../crates/api/src/lib.rs#L894)). CAIRN's `search_evidence` ([atoms.rs:474](../../crates/api/src/agent/tools/atoms.rs#L474)) and every MCP agent go through it. Ask uses `AnyTerm` with stopwords removed. A model often writes a question ("how do we rotate the signing keys"), and every word, `how`, `do` and `we` included, must then match. Without embeddings the result is empty and the model spends a step rephrasing.

**Proposal.** Search with every word first. When that returns fewer than a few passages, run the any-word query and fuse the two, marking broadened hits so the model knows. The Retrieval page keeps its precise default.

### KR2. Memory cards have the weakest retrieval (M; embeddings need the existing provider)

- `query_memory_cards` matches `lower(title || ' ' || body) LIKE '%' || query || '%'` ([memory.rs:292](../../crates/storage/src/memory.rs#L292)): the whole query as one substring.
- `team_memory` loads every card of the workspace (and of the knowledge workspace) and ranks them by word overlap in memory ([team_memory.rs:89](../../crates/api/src/agent/team_memory.rs#L89)).
- Cards have no full-text index and no embeddings, do not appear in search results, and outside agents cannot read them: MCP offers five read tools, none for memory ([run.rs:1551](../../crates/api/src/agent/run.rs#L1551)).

**Proposal.** Index cards as first-class retrievable units: a `memory_cards_fts` table (title, body, titles of the cited files) and card vectors in their own table or the workspace vector index with a kind. Search them hybrid, as passages are. Show matching cards in search results as a labelled *Team memory* group above passages, and give Ask and CAIRN the best current cards before passages. Add `recall_memory` to MCP. A card that needs review keeps its flag everywhere.

### KR3. One file can fill the whole list (S, no AI)

Fusion and ranking work per passage ([retrieval/src/lib.rs:344](../../crates/retrieval/src/lib.rs#L344)), with no limit per file. A long file whose passages all match takes all 12 places of a CAIRN search and all 8 of Ask, and other files are never seen.

**Proposal.** Keep at most two or three passages per file in a result page (a per-file cap, or maximal marginal relevance once the vectors are at hand), and say "N more passages in this file" so the model can call `read_file`.

### KR4. Names and symbols are separate searches (S–M, no AI)

`search_symbols` is a substring match ([search.rs:66](../../crates/storage/src/search.rs#L66)) reached only through `find_symbol`; file names only through `list_files`. The main search does not know that `ledger.rs` or `post_refund` is an exact name.

**Proposal.** Add a third list to the rank fusion: exact and prefix matches on titles, paths and symbol names (fuzzy through the KC3 trigram table). A query that names a file or a function then puts the file or the definition first.

### KR5. A dedicated reranker (M, needs a model)

Only Ask reranks, through the text model, listwise, when it has more than 8 candidates. CAIRN's search and the Retrieval page do not.

**Proposal.** A `rerank` purpose in the model catalog for a cross-encoder. Several local and hosted servers expose a rerank endpoint (Text Embeddings Inference, llama.cpp's server and vLLM among them), and the multilingual `bge-reranker-v2-m3` pairs with the `bge-m3` the guide already suggests. Rerank the top 30 to 50 fused passages, then apply KR3. The same allowlist, cloud confirmation and budgets apply as for any model.

### KR6. A workspace vocabulary (M, no AI at query time)

Nothing expands a query. A team that writes "PSP" and "payment provider" interchangeably finds one or the other. The brief already drafts a *vocabulary* section (ADR 0009), and some cards are glossary entries.

**Proposal.** A reviewed glossary per workspace (a term, its synonyms and expansions), seeded from the brief's vocabulary and from cards whose title is a term. It is applied as OR-expansion in any-word mode and given to CAIRN as orientation. An administrator edits it like the brief.

### KR7. Ranking signals to add (S each, no AI)

Profiles weigh verified, type, kind, path and recency. Add, under the same 1.5× cap:

- cited by a current memory card or an approved one (the team said it matters);
- the number of inbound links once KL1 exists;
- a small penalty for *needs review*;
- for near-duplicates (the same content hash, or very close centroids), the current version first.

---

## 5. Links and the knowledge graph

Today the relations between things are stored in six places and computed in two more:

| Relation | Where | How it is made |
|---|---|---|
| card → passage or file (`cites`) | `links` | stored by a person |
| issue or pull request → file, symbol, commit, item | `artifact_mentions` | extracted, **connector items only** |
| task → evidence or card | `task_references` | stored by a person |
| project → evidence or card | `project_references` | stored by a person |
| file → newer file | `artifact_lifecycle.superseded_by` | stored by a person or a health action |
| folder ⊃ file | `artifacts.folder_id` | stored |
| file ↔ similar file | `meaning.rs` centroids | computed per request, cached |
| file names a retired file | `health.rs` | computed per check |
| imported page → page (Markdown links) | rewritten in the text only ([directory_import.rs:421](../../apps/server/src/directory_import.rs#L421)) | **not stored** |

### KL1. Extract links from every document (M, no AI)

`refresh_workspace_mentions` ([mentions.rs:372](../../crates/api/src/mentions.rs#L372)) reads connector items only. Notes, Markdown files, uploads, extracted documents and repository docs are never read for links. Their Markdown and wiki links, the app addresses the directory and Confluence imports write, paths, symbols in backticks, task keys (`T-12`) and item numbers create no edge.

**Proposal.** Run the existing `find_mentions` and a Markdown link parser over every text artifact inside `index_artifact_inner`. It is deterministic and cheap, and the file is already in memory. Add the kinds `link` and `task` (a task target needs its own column or table, since `artifact_mentions.to_artifact_id` references artifacts). This gives:

- **backlinks** on every file page (*Linked from*);
- a **broken link** health detector (a link to a missing or retired file), next to `outdated_evidence_referenced`;
- an input for KR7 ranking, the KA2 tools and the map.

Untrusted sources keep their edges, marked as such.

### KL2. One read model for relations (M, no AI)

**Proposal.** A `knowledge_edges` read model of `(workspace, from kind and id, to kind and id, relation, origin, confidence, made by, at)` over the stores above, with an origin tier on every edge:

- **stated**: a person made it (card citations, references, typed links, supersedes);
- **extracted**: parsed from the text (KL1);
- **computed**: similarity, with its score;
- **proposed**: suggested by a model and waiting for review.

The `links` table already has `relation_type`, `confidence` and `created_by` and is used only for `cites`. An edge is shown only when the reader can read both ends: closed folders, quarantine and restricted workspaces apply. Whether this is a view or a table is decision D3.

### KL3. The map draws two relations (M, client)

The knowledge map draws *similar* and *cites* ([knowledge_map.rs:1](../../crates/api/src/knowledge_map.rs#L1)). With KL2 it can draw every relation, with toggles per kind and origin, tasks and projects as optional nodes, and entity nodes (KL4). A file page gets a one-hop neighbourhood: what it links to, what links to it, what is similar, which cards and tasks cite it.

### KL4. An entity layer (L; deterministic first, AI-proposed later)

The only named things today are symbols, code owners ([codeowners.rs](../../crates/api/src/codeowners.rs)) and repository authors (`repo_files.last_author`).

- **Deterministic first:** services and components from repository structure, people from authorship, owners, reviewers and assignees (linked to accounts, so anonymization removes them), environments, hosts and addresses, task and item keys, and glossary terms (KR6).
- **AI-proposed later:** per file, the named things it is about (a name, a kind, a one-line definition, the passages that mention it). They are stored as generated data, merged by name, and reviewed like brief sections before they steer CAIRN.

An **entity page** gathers everything that mentions it: files, cards, tasks, issues. Storage: `entities` plus `entity_mentions(entity, artifact, chunk, origin)`.

### KL5. Typed relations people state (S–M, no AI)

**Proposal.** Let people link two files, or a card and a file, with a type: `supersedes`, `amends`, `depends on`, `implements`, `decides`, `contradicts`, `see also`. This is a *Link to…* action on file and card pages, plus front matter (`supersedes: 0003-…`). The ADRs already write "amended by ADR 0008" in their status line, which KL1 can offer as a candidate. These rows go in `links`, which was designed for them.

### KL6. Topics (M–L; clustering without AI, labels with AI)

**Proposal.** Group files into topics by community detection over the KL2 edges, weighted with centroid similarity. A model proposes a label for each topic, and an administrator reviews it. Topics feed the brief's *structure* section, the map's grouping, folder suggestions and CAIRN's orientation ("this workspace has seven topics; billing has 42 files and 6 decisions").

---

## 6. Derived knowledge and the AI context

### KD1. Keep file digests (M–L, needs the text model)

`summarize_artifact` ([api/src/lib.rs:1066](../../crates/api/src/lib.rs#L1066)) generates a summary on each request and stores nothing. CAIRN summarizes the same file again in every chat.

**Proposal.** A background **digest** per file: a summary of three to five sentences, key terms, entities (KL4) and the questions the file answers. It is keyed by content hash and model, made again only when the file changes, and budgeted like embeddings (the workspace's daily allowance, origin `digest`). It is labelled generated, and it is indexed as a separate representation (images already use `visual_description` and `image_metadata`) that retrieval can hit. A hit resolves to the file, and the model is told to cite passages, never the digest. A file in a closed folder gets no digest that CAIRN can read, and the digest of untrusted content is untrusted.

### KD2. Folder and topic digests (M, needs the text model)

**Proposal.** Roll file digests up into folder digests and topic digests (KL6). The result is a tree that the brief reads instead of the raw digest, and that CAIRN reads through a `describe_folder` tool. ADR 0009 already names "a per-folder searchable index" as the stronger design for large workspaces.

### KD3. Questions each passage answers (M, needs the text model, opt-in)

**Proposal.** For each passage, two or three questions it answers, embedded beside it (sometimes called doc2query). It raises recall for question-shaped queries, at a cost per passage. It is opt-in per workspace and becomes a default only if KE1 shows the gain.

### KD4. Context in every embedded passage (S without AI, M with it)

**Deterministic:** extend the embedding input from `title > heading` to the folder path, the document kind and the KI1 locator. **With AI:** one situating sentence per passage written by the model (which document, which part, what it is about), prepended before embedding. The AI part overlaps with KD1 and should come after it.

### KA1. Give the model whole passages (S, no AI)

CAIRN's search shows a snippet: 24 tokens around a keyword hit, or the first 360 characters of a passage found by meaning ([search.rs:288](../../crates/storage/src/search.rs#L288)), capped at 600 characters ([atoms.rs:22](../../crates/api/src/agent/tools/atoms.rs#L22)). For a passage found by meaning, those first characters may not be the part that matched. The model then calls `read_file`, costing a step per file.

**Proposal.** Give the top three passages in full (bounded, and expanded by KC4) and snippets for the rest.

### KA2. Graph and memory tools for CAIRN and MCP (S–M, no AI)

**Proposal.**

- `related`: for a file, card or entity, what links to it, what it links to, similar files, citing cards, tasks and projects, each with a handle and its origin.
- `recall_memory` and `find_symbol` over MCP.
- `describe_folder` and `topic` once KD2 and KL6 exist.

The same rules apply: closed folders and quarantine are filtered, and untrusted labels are kept. The approved brief stays inside CAIRN, since ADR 0009 shows it only to people who can sign it off.

### KA3. Provenance beside each passage (S, no AI)

Ask gives the model numbered passages. Add a one-line header to each: title, path, locator, kind, state (verified, needs review), last change and author when known, and the untrusted label when it applies. The model can then prefer verified and recent evidence, and say when it relies on something else.

### KA4. Learn from answers people judged (S, no AI)

An Ask answer saved as a card, a `wrong_answer` report (migration 0085) and a CAIRN correction are signals the product already stores.

**Proposal.** After review, reports and corrections become KE1 cases. Passages cited by approved cards get the KR7 boost. Nothing is trained.

### KA5. The brief notices drift (S, no AI)

A brief is refreshed when an administrator asks. **Proposal:** show administrators "the brief may be out of date" when the workspace's content has changed by more than a set share since approval (files added or retired, topics changed). The approval rule is unchanged.

---

## 7. Storage and scale

- **KS1. Vector memory (M).** Half precision is planned at V0.11.52, and an approximate index or vector service is the 2.0 scale-out milestone ([polish review](2026-11-25-polish-review.md), ADR 0004). A step between them: a first pass over int8 or binary vectors, then rescoring the best `4 × limit` at full precision. That keeps the index in memory well past a million passages. Do it only once KE1 exists.
- **KS2. A model change without a gap (M).** `chunk_embeddings.chunk_id` is the primary key ([0002_chunk_embeddings.sql:2](../../crates/storage/migrations/0002_chunk_embeddings.sql#L2)), so a passage has one vector. Changing the embedding model re-embeds everything, and meaning search covers only what is done. **Proposal:** key by `(chunk_id, model)`, keep reading the old model until the new one covers every passage, then switch and delete the old vectors.
- **KS3. Representation as a column (S).** Images already mark `representation` in chunk metadata. KI1 locators, KD1 digests and KD3 questions add more. **Proposal:** a `chunks.representation` column (`text`, `visual_description`, `image_metadata`, `digest`, `question`) with an index. Filters, weights and the citation rule ("cite only `text` passages") then live in SQL, not in JSON. Ship it with KI1's migration.
- **KS4. Archives.** Archives already drop the passage index and embeddings and rebuild them on import. Digests, model-proposed entities and topics follow the same rule. Stated links (KL5), the reviewed glossary and reviewed entities are exported, with an archive format bump.

---

## 8. Evaluation and observability

### KE1. A retrieval benchmark before any ranking change (M, no AI in CI)

[`ask-eval-v1`](../../docs/evaluation/ask-eval-v1.json) has six cases (known, absent, conflicting, stale, hostile, inaccessible). They check safety, not ranking quality.

**Proposal.** A `retrieval-eval-v1` set:

- **Workspace:** a fixture of about 150 files: Markdown, notes, PDF, Word, Excel, slides, code in three languages, and issues.
- **Queries:** about 120 labelled queries in groups: exact term, paraphrase, identifier, file name, French and English, question-shaped, multi-hop (needs a link) and stale trap.
- **Metrics:** recall at 5 and 10, MRR, nDCG at 10 and the zero-result rate.
- **Runs:** keyword only, and with recorded vectors committed beside the fixture, so CI needs no provider.

Record a baseline first. Each KC and KR row then ships only when its target group improves and no group gets worse, as V0.11.52 is already gated on the evaluation set.

### KE2. What people look for and do not find (M)

**Proposal.** Per workspace, aggregated: the zero-result rate, CAIRN searches followed by another search, a search followed by `read_file`, and queries nobody cited from. Administrators see "looked for, not found", which feeds the existing search-feedback requests (migration 0063). Query text is kept only within the retention rules that already govern chats and traces.

### KE3. Coverage beyond passages (S, once KL2 exists)

**Proposal.** Per kind of file, the share with structure, vectors, inbound and outbound links, and a digest. List isolated files, which have no edge of any kind. This extends the map's coverage panel and the `unconnected` health check to every relation.

---

## 9. Guardrails every item keeps

- **Works without AI.** Phases A and B are deterministic. AI layers (phase C) are optional per workspace, and each says when it is off.
- **Stored and generated stay apart.** Digests, questions, entities and topic labels a model wrote are labelled generated, never cited as evidence and never shown as a file's content. A hit on them resolves to the file's passages.
- **Review before steering.** What a model proposes about a workspace (entities, topic labels, glossary) steers CAIRN only after review, as the brief does (ADR 0009). Deterministic extractions need no review but always show their origin.
- **Access.** An edge, an entity mention, a digest or a topic member is shown only to a reader who can read the artifact behind it. Closed folders (V0.9.93), quarantine (V0.8.2) and restricted workspaces apply to derived data as they do to passages.
- **Untrusted text stays data.** Links, digests and entities derived from issues, pull requests, mail and guest uploads inherit the untrusted mark (ADR 0006 §5).
- **Budgets.** Every AI enrichment runs in the background queue within the workspace's daily allowance and the organization's CAIRN budget, with its origin recorded, as `init` is.
- **One re-index per release.** Each chunking change bumps `INDEXER_VERSION` once. KC1, KI1, KI2, KC2, KC3 and KS3 should share one bump if they ship close together.
- **Migrations and archives.** Each new table comes with its migration lock entry, its archive handling (exported or rebuilt) and its anonymization handling.

---

## 10. Proposed order

**Phase A: measure, then fix the misses.** Deterministic and mostly small. Each row shows on the KE1 numbers.

**Phase B: structure and links.** Deterministic. The index learns parts, kinds and context, and the workspace becomes a graph.

**Phase C: AI-derived understanding.** Opt-in, budgeted and reviewed. CAIRN gets a standing picture per file, folder and topic.

**Phase D: scale.** Only when a measured ceiling asks for it.

| ID | Item | Phase | Size | AI | Migration | Index bump |
|---|---|---|---|---|---|---|
| KE1 | Retrieval benchmark and baseline | A | M | no | no | no |
| KC1 | Size cap on line windows | A | S | no | no | yes |
| KC3a | Split query words on inner punctuation | A | S | no | no | no |
| KR1 | Any-word fallback for CAIRN and MCP search | A | S | no | no | no |
| KR3 | At most two or three passages per file | A | S | no | no | no |
| KA1 | Whole top passages to the model | A | S | no | no | no |
| KA3 | Provenance header per passage | A | S | no | no | no |
| KC4 | Neighbouring passages at answer time | A | S | no | no | no |
| KI1 | Structured extraction with locators | B | M | no | yes (with KS3) | yes |
| KI2 | Spreadsheet headers in every chunk | B | S | no | no | yes |
| KI3 | Document metadata and front matter | B | S–M | no | no | yes |
| KC2, KC3b | Context and identifier column, diacritics aligned | B | M | no | yes (FTS rebuild) | yes |
| KS3 | Representation column | B | S | no | yes | with KI1 |
| KC5 | Kinds assigned and evidence labels | B | M | optional | yes | yes |
| KL1 | Links from every document, backlinks, broken links | B | M | no | yes | yes |
| KL2 | One read model for relations | B | M | no | maybe (D3) | no |
| KR2 | Memory cards indexed, searched and on MCP | B | M | embeddings | yes | no |
| KR4 | Names and symbols in the fusion | B | S–M | no | yes (trigram) | no |
| KR7 | Ranking signals: cards, links, review, versions | B | S | no | no | no |
| KA2 | `related` tool; memory and symbols over MCP | B | S–M | no | no | no |
| KL3 | Map with every relation; file neighbourhood | B | M | no | no | no |
| KL5 | Typed relations people state | B | S–M | no | no | no |
| KE3 | Coverage beyond passages | B | S | no | no | no |
| KD1 | File digests | C | M–L | yes | yes | no |
| KD4 | Context in embedded passages | C | S–M | optional | no | re-embed |
| KD2 | Folder and topic digests | C | M | yes | yes | no |
| KL4 | Entity layer | C | L | stage 2 | yes | no |
| KL6 | Topics | C | M–L | labels | yes | no |
| KR5 | Reranker purpose | C | M | yes | catalog | no |
| KR6 | Reviewed workspace vocabulary | C | M | seed only | yes | no |
| KD3 | Questions per passage | C | M | yes | yes | no |
| KA4 | Judged answers feed the evaluation and the ranking | C | S | no | no | no |
| KA5 | Brief drift notice | C | S | no | no | no |
| KE2 | Looked for, not found | C | M | no | yes | no |
| KS2 | Embedding model change without a gap | D | M | no | yes | no |
| KS1 | Quantized first pass with rescoring | D | M | no | no | no |

**What each phase should change** (to be confirmed by KE1, not promised here):

- **A:** fewer empty CAIRN searches in workspaces without embeddings, answers that see more than one file, and identifiers and dotted names that match.
- **B:** citations to a page, slide or sheet; files found by their name and folder; backlinks and broken links; team memory found by meaning; a map that shows how the workspace is put together.
- **C:** CAIRN starts a chat knowing what each file, folder and topic is about, and finds a file by its gist even when no single passage matches.

---

## 11. Decisions to agree before any row

| # | Decision | Options | Proposed |
|---|---|---|---|
| D1 | Where this work goes | (a) a 0.13 line, "knowledge depth", after 0.12's security rows; (b) phase A as rows inside 0.11; (c) after 1.0 | (a), with phase A first. KE1 opens the line, since every later row is judged by it |
| D2 | Stemming | None (prefix matching and embeddings); Porter on a second, English-only column; per-workspace language | None in phase A. Add the Porter column only if KE1's English paraphrase group gains and the French group does not lose |
| D3 | How relations are stored | A SQL view over today's tables; a `knowledge_edges` table kept on write | A view for stated and extracted edges; a table only for computed similarity, with stamps as `meaning.rs` already keeps |
| D4 | AI-derived representations in search | On by default where an embedding provider exists; opt-in per workspace | Opt-in, with the cost shown before it is turned on, as the embedding rebuild plan already does |
| D5 | Entity scope | Deterministic only; AI-proposed with review | Deterministic in phase B, AI-proposed in phase C behind the same review as the brief |
| D6 | Memory cards in ordinary search | Only in CAIRN and Ask; also on the Retrieval page | Also on the Retrieval page, as a labelled group above passages |

---

## 12. Code read for this study

- Extraction: [ingestion/src/lib.rs](../../crates/ingestion/src/lib.rs), [ingestion/src/documents.rs](../../crates/ingestion/src/documents.rs)
- Chunking and symbols: [indexer/src/lib.rs](../../crates/indexer/src/lib.rs)
- Keyword and vector search, ranking: [retrieval/src/lib.rs](../../crates/retrieval/src/lib.rs), [storage/src/search.rs](../../crates/storage/src/search.rs), [storage/src/vectors.rs](../../crates/storage/src/vectors.rs), [storage/src/lib.rs](../../crates/storage/src/lib.rs), [api/src/embeddings.rs](../../crates/api/src/embeddings.rs)
- Memory: [storage/src/memory.rs](../../crates/storage/src/memory.rs), [agent/team_memory.rs](../../crates/api/src/agent/team_memory.rs), [agent/memory.rs](../../crates/api/src/agent/memory.rs)
- Relations: [api/src/mentions.rs](../../crates/api/src/mentions.rs), [api/src/knowledge_map.rs](../../crates/api/src/knowledge_map.rs), [api/src/meaning.rs](../../crates/api/src/meaning.rs), [api/src/health.rs](../../crates/api/src/health.rs), migrations [0001](../../crates/storage/migrations/0001_init.sql), [0035](../../crates/storage/migrations/0035_artifact_mentions.sql), [0065](../../crates/storage/migrations/0065_project_references.sql), [0068](../../crates/storage/migrations/0068_task_references.sql)
- CAIRN and MCP: [agent/run.rs](../../crates/api/src/agent/run.rs), [agent/tools/atoms.rs](../../crates/api/src/agent/tools/atoms.rs), [agent/init_digest.rs](../../crates/api/src/agent/init_digest.rs), [agent/init_brief.rs](../../crates/api/src/agent/init_brief.rs), [apps/server/src/mcp.rs](../../apps/server/src/mcp.rs)
- Imports: [apps/server/src/directory_import.rs](../../apps/server/src/directory_import.rs), [apps/server/src/confluence_import.rs](../../apps/server/src/confluence_import.rs)
