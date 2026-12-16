# API test report, 2026-12-15

**What was tested:** about 300 checks over HTTP against a throwaway server (debug build, fresh data, no AI provider, port 3099), before and after the fixes below. Scripts are in [e2e/api-checks](../../e2e/api-checks): start a **fresh** server, run `bootstrap-admin.mjs`, then the suites (`lib.mjs` holds the address and the administrator's login). `sweep.mjs` calls every route of the Postman collection with random ids and reports 5xx; `matrix.mjs` and `matrix2.mjs` test permissions by role; `token-scopes.mjs` shows what each token scope reaches in the System area. Wait a minute between scripts: sign-in is limited to 30 a minute per address.

Not tested: the web client, MFA, mail, repositories and connectors, CAIRN with a model, backup restore, load. The fixes are built (`cargo build -p repomemo-server`) but `cargo test`, clippy and fmt were not run, and nothing is committed.

## Fixed

| # | Finding | Fix |
|---|---|---|
| B1 | A missing id gave `500` on 45 routes (artifacts, tasks, memory cards, comments, checklist items, saved searches). Cause: `fetch_one` on a missing row. | A missing row is now a `404` for every route: `is_row_not_found` in [helpers.rs](../../crates/storage/src/helpers.rs), used by `map_storage_error` in [errors.rs](../../apps/server/src/errors.rs). The sweep went from 45 server errors to 0. |
| E1 | A member creating a workspace got `400`. | New `Forbidden` error kind ([error.rs](../../crates/domain/src/error.rs)); now `403`. |
| E2 | A token limited to some workspaces could list the organization's members. | `403` ([organizations.rs](../../apps/server/src/organizations.rs)). |
| E7 | Control characters (BEL, line breaks) accepted in titles. | Refused with `400` in `require_title`. |
| N1 (new) | **A read-scope or write-scope token of a system administrator could read the System area** (users, audit, token list, backups, jobs, maintenance, CAIRN administration), against [docs/API.md](../../docs/API.md) ("only with admin or system scope"). | Reading System and CAIRN administration with a token now needs the `admin` or `system` scope ([system.rs](../../apps/server/src/system.rs)). |
| E3 | Registering with an invitation token does not use the invitation. | Documented in [docs/API.md](../../docs/API.md): call `POST /v1/invitations/accept` afterwards. Behavior unchanged. |

## Left as they are, on purpose

| # | Why |
|---|---|
| B2 | A hidden artifact answers `403` and a non-existent one `404`. Ids are random UUIDs, so this only matters for an id someone already knows. Making both `404` would change every access check and the web client's handling of `403`. |
| E4 | Task updates without `expected_version` still overwrite. Requiring it would break any client that does not send it; with it, a stale write correctly gets `409`. |
| E5 | `environment/detach` has no confirmation field. Changing it would break the web console. |
| E6 | Sign-in throttling per address is `REPOMEMO_AUTH_REQUESTS_PER_MINUTE` (30). Behind a proxy, set the proxy-trust option so the real client address is used. |
| E8 | `409` on a reused refresh token is the grace window for two tabs. |

## Who can do what

`✓` allowed, `·` refused. Columns: **SYS** system administrator · **OWN** organization owner (and owner of the workspaces they made) · **ADM** organization admin (admin of shared workspaces) · **MEM** organization member (member of shared workspaces) · **VIEW** organization member with the *viewer* role in the workspace · **GUEST** invited to one restricted workspace only · **APP** app administrator · **OUT** member of another organization only · **ANON** no sign-in. Result of `matrix.mjs` against a shared workspace W and a restricted workspace R, both in organization O. Every cell matched the intended rules (0 mismatches).

| Action | SYS | OWN | ADM | MEM | VIEW | GUEST | APP | OUT | ANON |
|---|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|
| **Read in workspace W** | | | | | | | | | |
| list/open files, search, tasks, cards, map, health, review queue | ✓ | ✓ | ✓ | ✓ | ✓ | · | · | · | · |
| file chunks (index view) | ✓ | ✓ | ✓ | · | · | · | · | · | · |
| **Write in W** | | | | | | | | | |
| create/rename/delete files, comment, tasks, cards, folders, trash list | ✓ | ✓ | ✓ | ✓ | · | · | · | · | · |
| **Manage W** | | | | | | | | | |
| list members, re-index, export, colour, invite to workspace | ✓ | ✓ | ✓ | · | · | · | · | · | · |
| rename, archive, delete the workspace, assign the admin role | · | ✓ | · | · | · | · | · | · | · |
| **Organization O** | | | | | | | | | |
| list members, overview | ✓ | ✓ | ✓ | ✓ | ✓ | · | · | · | · |
| invite members, list invitations, create workspaces, change roles, templates | ✓ | ✓ | ✓ | · | · | · | · | · | · |
| invite an *administrator* | ✓ | ✓ | · | · | · | · | · | · | · |
| rename the organization, transfer ownership | · | ✓ | · | · | · | · | · | · | · |
| **Restricted workspace R** | | | | | | | | | |
| list/open files, create notes | ✓ | ✓ | · | · | · | ✓ | · | · | · |
| list its members | ✓ | ✓ | · | · | · | · | · | · | · |
| **System** | | | | | | | | | |
| users, overview, audit, run maintenance | ✓ | · | · | · | · | · | ✓ | · | · |
| token inventory, make a system or app administrator | ✓ | · | · | · | · | · | · | · | · |
| CAIRN administration view (organization scope for OWN and ADM) | ✓ | ✓ | ✓ | · | · | · | ✓ | · | · |
| **Account** | | | | | | | | | |
| own profile, own tokens | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | · |

Notes:
- A system administrator opens every workspace as an *administrator*, not as owner, so SYS cannot rename, archive or delete a workspace or the organization, or transfer ownership. An owner can.
- An organization admin is **not** in a restricted workspace and sees nothing of it.
- An app administrator has the System tooling but no access to workspace content, and cannot change CAIRN.
- Only system administrators create organizations on this server by default; a regular user's request gets `403`.
- Global search and the workspace list return only what the caller may open, for everyone.

## Also checked (all as intended)

- **Escalation:** a workspace admin cannot assign the admin role, demote, remove or replace the owner, or make themself owner; an organization admin cannot demote, remove or replace the owner or invite administrators; a member cannot promote themself. A removed member loses access at once, even with an access token already issued. A deactivated user's token stops and sign-in is refused.
- **Tokens:** `read` cannot write; `write` cannot invite, export or do anything under *managing*; `admin` can invite and delete but cannot use System unless the owner is a system administrator; an `admin` or `system` token needs the owner's current password to be created; a token cannot mint tokens or change a password; a workspace-limited token sees only its workspaces in lists, search and dashboard.
- **Archived workspace:** reads work, writes answer `409` read-only.
- **Earlier results still hold:** authentication, input handling, uploads, concurrency, export and import (see the first run: no 5xx on any of them).

## Next

1. Run `cargo test`, `cargo clippy` and `cargo fmt --all` for the fixes (not run), and add unit tests: a missing id is `404`; a read token is refused on System routes.
2. If you want B2, E4 or E5 changed, each needs a decision on the client.
3. Add a release row and changelog entry for these fixes (not written).

## Addendum (V0.11.439): project work

`e2e/api-checks/matrix-projects.mjs` adds projects, milestones, recurring tasks, task views, labels, workflow states and outbound webhooks to the matrix, for the owner, a workspace admin, member and viewer, an outsider, no session, and the owner's read, write and admin tokens. The rules it expects are read from the handlers: reading needs the workspace, writing a writer, deleting a label and changing workflow states a workspace admin, and outbound webhooks a workspace admin with, of tokens, only an `admin` one; a read token only reads and a write token manages nothing. Sharing a view is the view owner's (a workspace admin's override is not expected). It runs in CI's compose job (V0.11.438) and with `npm run api:checks`; it has not been run yet, so any cell that differs will be named here with its reason once it has.
