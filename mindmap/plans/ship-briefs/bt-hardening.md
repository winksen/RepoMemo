# Briefs: BT. Hardening and reliability (V0.11.234 to V0.11.247)

Procedure: [README](README.md). Each security row's finding, with file references as of 2026-12-02: [the audit](../../security/2026-12-02-0.12-security-audit.md). **Every 🔒 row needs a test run.** Its test must show the attack refused, not only the code path.

After each row, update the finding's status column in the audit and the matching row of [The audit's index](../../security/2026-12-02-security-audit-rows.md).

## V0.11.234 Tokens follow the account (SA-12, D10)

- **Read:** `apps/server/src/access.rs` (`create_token`), `apps/server/src/auth.rs` (sign-out-everywhere, password change), `apps/server/src/access_control.rs` (the token path), `components/ApiTokensPanel.tsx`.
- **Do:**
  - Creating an `admin` or `system` scope token requires the current password, plus the two-step code when enrolled, in the request body.
  - After any token is created, send a notification and a mail to the owner (reuse the notice kinds in `profile.rs` and the mail templates in `crates/mail`).
  - *Sign out everywhere* and the password-change dialog gain a checkbox, *Also revoke my 3 personal tokens*, ticked by default, listing what will be kept when unticked.
- **Tests:** a session without the password cannot create an admin token; revoking with the box ticked ends every token.

## V0.11.235 CAIRN runs reserved (SA-18)

- **Read:** `crates/storage/src/cairn_resolution.rs` (budget sums), `apps/server/src/agent.rs` (`run_message`, `record_agent_run`), `crates/api/src/agent/trace.rs` (Jobs mode records zero tokens).
- **Do:**
  - Insert a run row with state `running` and an estimated token reservation before calling the model.
  - Update it in a drop guard, so a disconnect or a timeout still records the tokens used so far.
  - The budget check counts running reservations.
  - Make Jobs mode and the chat-summary call record their tokens.
  - At most one unfinished synchronous run per person: a second gets 429 with a clear code.
- **Watch:** the reservation must be released on every error path. Write a test that drops the future mid-run.

## V0.11.236 Live run streams limited (SA-20)

- **Read:** `apps/server/src/agent_live.rs` and `apps/server/src/load.rs` (which skips `/events`).
- **Do:**
  - Count run streams in the per-person stream limit `streams.rs` already keeps.
  - Keep at most five finished runs per person in memory, evicting the oldest.
  - Charge `start_agent_run` to the heavy quota.

## V0.11.237 Routines keep the token's limit (SA-19)

- **Read:** `apps/server/src/agent_routines.rs` (`create_routine`, `run_routine_message`), `token_reaches`.
- **Do:**
  - Migration: `agent_routines.token_workspaces_json TEXT` (null means no limit), in both dialects.
  - Store the creating token's workspaces when a routine is created with a token.
  - Apply them at run time, including to the knowledge workspace.

## V0.11.238 Outbound clients without proxies (SA-15, rest of SA-14)

- **Do:**
  - Call `.no_proxy()` on every `reqwest::Client` builder for the AI providers (`crates/ai/src/lib.rs` `provider_client`), webhooks (`outbound.rs`), chat destinations and trackers (`crates/api/src/connectors*.rs`), as `identity.rs` already does.
  - Trackers resolve their host and check every address with the same resolver check before connecting.
- **Tests:** with `HTTPS_PROXY` set to an unreachable proxy, an allowed provider is still reached directly. Use a local listener in the test, not a real provider.

## V0.11.239 Signed webhook times (SA-16)

- **Do:**
  - The generic sender's signature covers `timestamp + "." + body`, with header `X-RepoMemo-Timestamp`. Refuse when the time is more than 5 minutes off.
  - Keep accepting the old body-only signature for one minor line behind a setting, `REPOMEMO_WEBHOOK_LEGACY_SIGNATURE=1`, documented as temporary.
  - GitHub and GitLab calls without a delivery id are refused.
- **Docs:** the API guide's webhook section explains each sender's replay protection.

## V0.11.240 CSV cells neutralised (SA-21)

`task_csv.rs` and `audit_export.rs` `csv_cell`: quote every text cell, and prefix `'` when the cell contains `=`, `+`, `-`, `@`, tab or CR at its start **or right after `,`, `;`, `|` or a tab**. Tests cover both separators.

## V0.11.241 Sealed backups bound to their place (SA-22)

- **Read:** `apps/server/src/backup_crypto.rs`, `backup.rs`.
- **Do:**
  - Format version 2:
    - the additional data adds the backup id and the file's relative path;
    - a fresh salt per backup;
    - the manifest is sealed (or MACed with a key derived from the backup key);
    - iteration counts limited to a known list;
    - on restore, each file's hash is checked against the manifest by name.
  - Version 1 backups must still restore. Keep the reader for them, marked as legacy.
- **Tests:** a file swapped between two backups is refused with its name; an edited manifest is refused; a version 1 fixture restores.

## V0.11.242 Checkouts without the token (SA-17)

Add `persist-credentials: false` to every `actions/checkout` step in `.github/workflows/*.yml`. Run zizmor as the sweep does and fix what it reports at medium or above. Extend `scripts/check-container.mjs` (it already reads workflows) to refuse a checkout without the setting, with a test case.

## V0.11.243 Session hardening

These are items from the audit's hardening notes, each with its own test:
- refuse a refresh request carrying two `repomemo_refresh` cookies;
- reusing a rotated refresh token bumps the session version, which ends every access token of that session;
- shared file links re-check membership at download;
- sign-out clears the avatar cache (`apps/server/src/avatars.rs`, client side too) and the refreshed tokens.

## V0.11.244 Server edge hardening (and SA-11's rest)

Each item gets its own test that fails before:
- MCP tool faults answer with a generic error and a request id;
- `hyper` HTTP/2 keep-alive and header-read timeouts, an idle timeout, and a connection limit, as settings with defaults;
- forbidden-address checks also refuse NAT64 (`64:ff9b::/96`), 6to4 (`2002::/16`), IPv4-compatible and site-local (`fec0::/10`) forms;
- tracker page links are compared by origin, not by prefix;
- sharing a task view requires write access;
- a recurring occurrence whose creator left is credited to no one.

## V0.11.245 Deployment hardening

- `Dockerfile`: `setpriv --bounding-set -all` along with the existing drop.
- The web image's Caddy or nginx trusts `X-Forwarded-*` only from the edge's address.
- The examples in `deploy/` and the docs name a version, not `latest`.
- `crates/ingestion` gives LibreOffice a fresh `-env:UserInstallation` per conversion, and warns at start when previews run without the wrapper.
- DESKTOP_ADMIN.md documents a managed lock.
- `freezePrototype: true` in `tauri.conf.json`.
- `npm run container:check` must pass.

## V0.11.246 Jobs that retry

- **Read:** `apps/server/src/indexing.rs` (the runner and its `Semaphore`) and `crates/storage/src/jobs.rs`.
- **Do:**
  - Classify errors as passing (network, timeout, provider 429 and 5xx, disk below the floor) or final.
  - Retry passing ones three times with backoff (30 s, 2 min, 10 min), recording `attempts` and `next_attempt_at` (migration, both dialects).
  - System › Jobs lists failed jobs with their error and a *Retry* row action (V0.11.140's table).

## V0.11.247 Fair indexing queue

Replace first-come order with round-robin across workspaces: one queue per workspace, and the runner takes the next job from the next workspace in turn. Keep the global concurrency. **Test:** with 100 jobs queued for workspace A and 1 for B, B's job starts within the first `concurrency + 1` starts.
