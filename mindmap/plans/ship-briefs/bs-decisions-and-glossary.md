# Briefs: BS. Decisions and glossary (V0.11.226 to V0.11.233)

Procedure: [README](README.md). The product description: [ship plan §4](../2026-12-09-0.11-ship.md#4-the-two-new-capabilities). Decisions D6 (Decisions is its own tab that templates can hide) and D7 (Glossary is a view of Memory).

**Both features build on rows that come before them:**
- kinds from rules (V0.11.211);
- the relations view (V0.11.217);
- team memory search (V0.11.213 and V0.11.214);
- the settings and page blocks (BN).

Read those rows' changelog entries first. Migrations go in both dialects.

## V0.11.226 Typed links (KL5)

- **Read:** migration `0001_init.sql`'s `links` table (it already has `relation_type`, `confidence`, `created_by`), and where `cites` is written (`crates/storage/src/memory.rs`).
- **Do:**
  - Allow `relation_type` values: `supersedes`, `amends`, `depends_on`, `implements`, `decides`, `contradicts`, `see_also`.
  - Add routes to create and delete a typed link between two files, or between a card and a file, both readable by the person, with write access to the source.
  - Add *Link to…* on the file and card pages: a dialog with the relation and a file or card picker (reuse the `Combobox` evidence picker of `MemorySection.tsx`).
  - Read front matter `supersedes:` and `amends:` (V0.11.206) into stated links with origin `front_matter`.
  - Include the links in the relations view and in archives.
- **Watch:** `supersedes` must also set `artifact_lifecycle.superseded_by` the way the health action does, so the existing lifecycle and stale-evidence logic follow it. Reuse that code path; do not write a second one.

## V0.11.227 Decision records

- **Do:**
  - Store decision fields in `artifacts.metadata_json.decision`: `status` (proposed, accepted, superseded, rejected), `decided_on`, `deciders` (names as text).
  - Read them from front matter (`status:`, `date:`, `deciders:`) or from an ADR's `Status:` line, the format `docs/decisions/` uses, and let a writer set them on the file page.
  - Marking a decision superseded asks for its successor and creates the `supersedes` link (V0.11.226).
  - Add the route `GET /v1/workspaces/{id}/decisions`: decisions with status, date, deciders, the chain of supersedes, and the counts of citing tasks, projects and cards (from `edges_for`).
  - Add the route to `scripts/check-routes.mjs`' client calls in the next row.
- **Tests:** front matter, the ADR line and a manual status give the same record; a chain of three lists in order.

## V0.11.228 Decisions tab

- **Do:**
  - Add `decisions` to the section list in `crates/templates/src/sections.rs`. Templates control visibility, so `npm run templates:check` must pass and the engineering template shows it.
  - Create `web/workspace/DecisionsSection.tsx`:
    - the page header with a status filter (`SegmentedControl`);
    - decisions as cards (title, status badge, date, deciders, counts of citing tasks, projects and cards);
    - superseded decisions folded under their successor with *Show 2 earlier decisions*.
  - Add an empty state with *Write a decision* when the reader can write.
- **Tests:** in `apps/desktop/src/test/decisionsSection.test.tsx`, filters, folding and the empty state.
- **Docs:** a *Decisions* section in USER_GUIDE.md.

## V0.11.229 Write a decision

- **Do:**
  - *Write a decision* opens the note editor (`components/RichNoteEditor.tsx`) with an ADR template: Title, Status, Context, Decision, Consequences, Alternatives.
  - The note is saved in the `decisions/` folder, created if missing, with kind decision and status proposed.
  - *Accept* on the file page sets status accepted, with an activity entry naming who accepted it.
- **Watch:** the template's words follow D8, and nothing in the template is placeholder prose a person must delete.

## V0.11.230 CAIRN knows decisions

- **Do:**
  - Add `list_decisions` to `crates/api/src/agent/tools/`: status filter and a text match, returning handles CAIRN can cite.
  - Add one line to CAIRN's system guidance: prefer the accepted decision, and name the decision it superseded when relevant.
  - Show the decision's status in the provenance header (V0.11.200).
  - Add a Health detector: an approved memory card cites a superseded decision.
- **Tests:** an evidence-tools test where two decisions exist (old superseded, new accepted) and the tool lists the accepted one first.

## V0.11.231 Glossary terms (KR6)

- **Do:**
  - Add a table `glossary_terms(id, workspace_id, term, synonyms_json, definition, evidence_json, state, proposed_by, approved_by, approved_at, created_at, updated_at)` with a unique `(workspace_id, lower(term))`, in both dialects.
  - States are `proposed` and `approved`.
  - Seed proposals from the approved brief's vocabulary section (`crates/api/src/agent/init_brief.rs`) and from memory cards whose title is two to four words with no verb. A heuristic is enough; proposals are reviewed.
  - Archives export approved terms only, and anonymization clears `proposed_by` and `approved_by`.
- **Routes:** list, create, edit, approve, delete.

## V0.11.232 Glossary in Memory

- **Do:**
  - Add a *Glossary* view to the Memory tab (`web/workspace/MemorySection.tsx`), beside *Cards*, with a `SegmentedControl`.
  - The view has an A to Z list, a search, and add and edit in a dialog. Proposals sit under their own heading with Approve and Dismiss.
  - **Hover definitions:** in `SafeMarkdown.tsx` and the card body, wrap approved terms (whole-word, case-insensitive, first occurrence per paragraph) in a `Tooltip` showing the definition.
- **Watch:**
  - Do the wrapping on rendered text nodes only, never inside code, links or headings.
  - With many terms, build one regular expression per render, memoised on the term list.

## V0.11.233 Glossary in search and CAIRN

- **Do:**
  - In any-word mode, expand a query word that matches an approved term or synonym to all its forms, as OR.
  - CAIRN gets the approved glossary, capped at 60 terms by recent use, in its orientation block next to the brief.
  - MCP `recall_memory` returns matching terms with their definitions.
- **Gate:** the paraphrase group of the benchmark must not drop. Add four glossary queries to the benchmark's fixture in this row.
