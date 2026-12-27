# Security sweep, closing the 0.14 line (V0.14.167)

> **Date:** 2026-12-27 · **Code:** V0.14.166 reviewed · **Line:** [RELEASES_0.14](../RELEASES_0.14.md) · **Before it:** [the review of 0.13](2026-12-25-0.13-security-review.md)

## Scope and method

What 0.14 added that reads files, takes a query or runs a program: ZIP listing and preview, table rows, the speech program, the
typed filters of the search route, search alerts, folders left out of the index, and CAIRN's digest, table and comparison tools.
**Deep layer:** files, parsers and import/export (C).

**Reviewed by reading the code, by the assistant that wrote it.** No server was started, nothing was built, tested or attacked.

| Scanner | Outcome |
|---|---|
| cargo-deny (advisories, sources) | Passed |
| npm audit, production at *high* | Passed |
| osv-scanner over both lockfiles | 11 packages, one medium (`rsa`, already known) and no high; 0.14 added no new finding of note |
| gitleaks over history | **Not covered**: not installed on this machine |
| zizmor, Semgrep, Trivy, released images | **Not covered**: they run in the weekly workflow |

## Findings

| # | Severity | Finding | Status |
|---|---|---|---|
| SW-25 | Medium | **One search could ask the database thousands of times.** Typed filters were read before the query's length was checked, and each `from:`, `in:` or `label:` listed the workspace again (`apps/server/src/query_language.rs`, `apps/server/src/retrieval.rs`). Any reader of a workspace could send it | Fixed in V0.14.167: the length is checked first and each list is read once |
| SW-26 | Low | **A digest of outside content reached CAIRN and outside agents unquoted** (`crates/api/src/agent/tools/atoms.rs`, `file_facts`) | Fixed in V0.14.167: quoted like the rest of such a file |
| SW-27 | Low | **A recording set aside for the speech program could be read by other users of the machine** on Unix, in the shared temporary folder (`crates/api/src/transcribe.rs`) | Fixed in V0.14.167: a new file of mode 0600 |
| SW-28 | Info | **The speech program runs with no memory limit** and its output has no size limit. It is the operator's own program reading a member's file | No row: set only a program you trust with such files |
| SW-29 | Info | **The table rows route takes no heavy-request quota.** A reader can ask for a large sheet sorted again and again; rows are bounded | No row |

Also corrected while reading, not security: a PDF inside an archive showed no text, a comparison of very long documents was cut
without saying so, and the table and comparison tools cited every file as *active*.

## Reviewed with no finding

- Archive routes apply the workspace right and the quota; held connector files are not reachable by id; members are read into memory,
  bounded at 64 MiB, and nothing is written to disk; documents go to the isolated reader.
- `table-rows` and `index-exclusions` check the right of the workspace of the file; changing exclusions needs an administrator.
- Search alerts run by words only, under the person's current role, and tell nothing to one who lost it.
- `query_table` and `compare_documents` name files through `tool_file`, which leaves closed folders out, and quote outside content.
- The new previews in the web client have no HTML sink.

## Not covered

Anything that needs a run; the synonym expansion on PostgreSQL; layers D to G.

## Rows

None open: no high or medium finding is left.
