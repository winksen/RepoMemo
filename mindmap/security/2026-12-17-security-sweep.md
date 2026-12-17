# Security sweep: closing the review block (V0.11.465)

> **Date:** 2026-12-17 · **Code:** V0.11.465 reviewed · **Line:** [RELEASES_0.11](../RELEASES_0.11.md) · **Plan row:** V0.11.466 · **Before it:** [the sweep of 2026-12-10](2026-12-10-security-sweep.md)

## Scope and method

The changes of V0.11.413 to V0.11.465 (46 server, storage and workflow files since V0.11.412), with the routes of V0.11.450 in
depth. **Deep layer:** authorization and tenant isolation (B), taken through the 41 routes that carry no authorization call of
their own, and the new route that gives a person their data.

**This is a review by reading the code.** No server was started, no test was run and nothing was attacked or
penetration-tested. For the 41 routes, the check was made on the ones that take an id from the path or the body (an import job, a
CAIRN run, a conversation's sharing, a token, a session, a notification: each reads or changes only a record of the caller's user
id) and on the lists (by the caller's user id, or through `readable_workspace_ids`); the others were read as one-line handlers
that pass the session's user id to storage. Also read: the time zone routes, the version rule of task saves, the character
counts and the hidden-character rule, the Windows installer checks of the workflow, and the export route.

| Scanner | Outcome |
|---|---|
| cargo-deny (advisories, sources) | Passed |
| npm audit, production at *high* | Passed |
| npm audit, development tools at *moderate* | 1: `vite` 8.3.5, see SW-10 |
| osv-scanner over both lockfiles | 25 entries: the accepted ones of `deny.toml` (`zip`, `rsa`, `crypto-bigint`, `curve25519-dalek`, `chrono`), notices of unmaintained crates deep in the desktop app, and `vite` |
| gitleaks over history | **Not covered**: not installed on this machine |
| zizmor, Semgrep, Trivy, released images | **Not covered**: they run in the weekly workflow |

## Findings

| # | Severity | Finding | Status |
|---|---|---|---|
| SW-8 | Low | **A profile save that fails still keeps the time zone.** `update_profile` writes the zone (`apps/server/src/profile.rs:121-128`) before it checks the display name, so a request with a good zone and a bad name answers `400` and has changed the zone. Only the caller's own record | Open: V0.11.468 |
| SW-9 | Low | **The export of a person's data holds all their chats in memory.** `personal_data` reads every chat and every turn of the person in one request (`crates/storage/src/personal_export.rs`, `list_agent_conversations_across` with no page). Only a session may ask, only for its own records, and the heavy-request limit applies, but a person with years of chats makes the server build a very large document | Open: V0.11.469 |
| SW-10 | Low | **`vite` 8.3.5 has an advisory for a network-exposed development server** (GHSA-p4f5-76q4-ffq7, marked critical by npm). `npm run dev` binds `127.0.0.1` (`apps/desktop/package.json:7`), the production build uses no dev server, so it is not reachable as the project runs it | Open: V0.11.470 (lockfile to 8.3.7) |
| SW-11 | Info | The rule that a browser save of a task needs `expected_version` trusts the `X-RepoMemo-Client` header (`apps/server/src/collaboration.rs`, `from_the_app`). It protects against overwriting by accident, not against anyone, and says so; a script that claims to be the app gets `428` and nothing else | No row |

Closed since the last sweep: SW-1 and SW-3 now have a check in the Windows workflow (V0.11.447), SW-7 is fixed (V0.11.453: the
bills of materials are made in a read-only job), and the body-only webhook signature that could be replayed is gone (V0.11.451).

## Reviewed with no finding (by reading)

- **The 41 routes of V0.11.450.** Each lists the caller's own records by the session's user id, or changes one by an id that
  storage filters on that user id (`revoke_personal_token`, `end_refresh_session`, `mark_shared_notification_read`,
  `unshare_agent_conversation`, `run_of`, `status_for`); the catalogues (CAIRN's tools, templates) carry no workspace data and the
  template list is limited to the organizations the caller belongs to. `GET /v1/cairn/chats` and `GET /v1/profile/tasks` narrow to
  the workspaces the caller may read now and to a limited token's workspaces.
- **`GET /v1/me/export`.** A browser session only (`SessionSubject`): a token, whatever its scope, is refused. Every query is
  filtered on the caller's user id and, for workspace records, on the workspaces they still belong to. The password hash and
  token hashes are not selected; a task they only hold gives its title and dates, not the description a colleague wrote; chats
  give questions and answers without their citations. A reply may quote a file the person could read when they asked, and
  they can still read it now.
- **Time zones.** The name is checked against the bundled database only (`tzdb-bundle-always`, no file read from a name), is at
  most 64 characters, and the sign-in sets a zone only while there is none, after the password and the second step.
- **Task fields.** Due dates are normalized before they are stored; a value already held is kept so an old task can be saved.
  Limits count characters, so the byte size of a field can be four times the limit; the request body limit still applies.
  Titles, names and items refuse control and text-direction characters.
- **Windows installer checks.** The new workflow step creates a standard user, removes it in `finally`, and fails when a
  planted folder, a planted settings file or a `PORT` with a quote is accepted, or is refused for another reason.
- **The release workflow.** The bills of materials job reads only; the job that writes compiles no tool.

## Not covered

- gitleaks, and the weekly workflow's Semgrep, Trivy, zizmor and released-image results.
- Running anything: the export on a server with a second account, the version rule from a browser, the installers.
- The 41 routes were not each traced through a running server; a route whose handler hands the user id to a storage function
  that does not filter on it would not be caught by reading the handler alone, and that was checked for the id-taking ones only.
- The visual changes of V0.11.456 to V0.11.462 (style tokens) have no security surface and were not reviewed.

## Rows

V0.11.468 (SW-8), V0.11.469 (SW-9) and V0.11.470 (SW-10) in [RELEASES_0.11](../RELEASES_0.11.md). No finding is high or medium.
