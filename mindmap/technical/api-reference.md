# HTTP API reference

> **Branch of:** [TECHNICAL_MINDMAP.md §5](../TECHNICAL_MINDMAP.md#5-http-api-reference-214-operations-under-v1) · **Generated** from the router and the handler signatures by `node scripts/list-routes.mjs --markdown`; the guard column is read from the handler bodies, so check a route's handler before relying on a row · **Status:** kept current by `npm run docs:check`, which fails when a route of the server has no row. For a script, start with [Using the API from scripts](../../docs/API.md).

209 routes of the main router (method and path pairs), plus the platform routes (`/v1/platform/*`, [environment.rs](../../apps/server/src/environment.rs), served before an environment is attached) and the avatar routes (`/v1/users/{id}/avatar`, `/v1/profile/avatar`, [avatars.rs](../../apps/server/src/avatars.rs)).

## Conventions

| | |
|---|---|
| **Audience** | Sections for workspace content (workspaces, evidence, retrieval and memory, collaboration, jobs and events) are for scripts with a token. Administration sections need the `admin` or `system` scope. **Internal, not for scripts:** sign-in, session and cookie routes, profile and notifications (used by the apps), health and setup, `/v1/platform/*`, the System console route, avatars, and webhook receivers (called by Git hosts). Any route can change between minor releases before 1.0; the changelog says when one does. See [docs/API.md](../../docs/API.md#6-which-routes-are-for-scripts) |
| **Base** | JSON over HTTPS, `Content-Type: application/json`. File uploads send the bytes as the body with `X-RepoMemo-Filename` (percent-encoded) and optionally `X-RepoMemo-Folder-Id` |
| **Authentication** | `Authorization: Bearer <access token>` (a JWT from sign-in) or a personal access token (`rmp_…`). The web app also sends `X-RepoMemo-Client: web`, which makes the refresh token travel in an `HttpOnly` cookie |
| **Authentication column** | *public*: none. *auth*: any session or token (read-only tokens only on GET and HEAD). *reading*: like auth, and a read-only token may make this POST because it only reads. *managing*: a signed-in session, or a personal access token with the `admin` scope (V0.2.140): what grants access, deletes, repoints, links or exports. *session*: a signed-in session only, never a token. *signed link*: the link's own token |
| **Guards** | `require_workspace_read/write/admin/owner`, `require_organization_read/admin/owner`: the caller's role in that workspace or organization; `require_system_admin`: system or app administrators; `require_full_system_admin`: system administrators only; `require_system_change`: a session or a `system` token |
| **Errors** | `{"error": {"code": "bad_request \| unauthorized \| invalid_credentials \| forbidden \| not_found \| conflict \| rate_limited \| internal_error", "message": "…"}}`. Quota and limit codes seen since V0.1.74: `workspace_full` (413), `workspace_limit` (409), `disk_low` (507), `rate_limited` (429, with `Retry-After`) |
| **Search budget** | Workspace search: 5 seconds; cross-workspace search: 10 seconds. `X-RepoMemo-Query-State` is `complete` or `timed_out`; a timeout returns no results rather than claiming complete coverage. Query text is capped at 512 characters; retrieval takes at most 12 full-text terms and 100 results. |
| **Paging** | `?limit=&offset=` remains on artifact lists. `?limit=&cursor=` accepts the last returned ID on artifact lists, workspace jobs and System jobs; `X-Next-Cursor` names the next position, and `X-Total-Count` gives the total on artifact lists and System jobs |
| **Body size** | The anonymous endpoints (sign-in, registration, refresh, sign-out, reset, verification, invitations, setup) take at most 64 KiB, the webhook receivers 1 MiB (`413` above), everything else the upload limit (`REPOMEMO_MAX_UPLOAD_MB`); an archive import is streamed and bounded by `REPOMEMO_MAX_IMPORT_MB` and a 100 to 1 expansion limit |
| **Limits** | Every route but the event streams answers within `REPOMEMO_REQUEST_TIMEOUT_SECONDS` (408). Searches, figures, the map, health and the file query are rate limited per person (`REPOMEMO_HEAVY_REQUESTS_PER_MINUTE`) |
| **Live events** | `GET /v1/workspaces/{id}/events`, `GET /v1/system/events` and the account's own `GET /v1/profile/events` (`notification`, `run`, `resync`; names without content): server-sent events (`job`, `activity`, `resync`; a reader who is not an owner or administrator gets `changed` where an owner gets `activity`, with the kind of change and nothing about who made it); a person may hold `REPOMEMO_MAX_EVENT_STREAMS_PER_USER` open |

## Health and setup

| Method | Path | Authentication | Guards | Request body | Response |
|---|---|---|---|---|---|
| GET | `/health` | public | — | — | HealthResponse |
| GET | `/health/ready` | public | — | — | ReadinessResponse; an administrator is told what needs attention in `problems` (V0.12.193) |
| GET | `/v1/setup` | public | — | — | SetupStatus |
| POST | `/v1/setup/verify-code` | public | — | VerifyCodeRequest | status |
| POST | `/v1/setup/admin` | public | — | CreateAdminRequest | TokenResponse |
| GET | `/v1/setup/checks` | auth | finishing administrator | — | Vec<SetupCheck |
| POST | `/v1/setup/complete` | auth | finishing administrator | — | SetupStatus |
| GET | `/v1/local/proof` | public | personal edition only: a page of the app on this computer, a server the app started | query: challenge | Proof |

## Sign-in, sessions and access links

| Method | Path | Authentication | Guards | Request body | Response |
|---|---|---|---|---|---|
| POST | `/v1/auth/register` | public | — | RegisterRequest | TokenResponse (201), or `RegistrationNotice` (202, the same for every address, when mail is set up) |
| POST | `/v1/auth/login` | public | — | LoginRequest | TokenResponse |
| POST | `/v1/auth/refresh` | public | — | RefreshRequest | TokenResponse |
| POST | `/v1/auth/logout` | public | — | RefreshRequest | status |
| POST | `/v1/local/session` | public | personal profile only; 10 a minute | device secret, password with the lock on | TokenResponse |
| GET | `/v1/local/lock` | session | personal profile only | — | LockStatus |
| PUT | `/v1/local/lock` | session | personal profile only | password, current password | LockStatus |
| POST | `/v1/auth/logout-all` | session | — | — | status |
| GET | `/v1/auth/sessions` | session | one's own | — | Vec<SessionView> (id, renewed, expires, current) |
| GET | `/v1/me/export` | session | one's own | — | JSON file (account, sessions, token names, tasks made or held, comments, chats, personal memory; V0.11.463) |
| POST | `/v1/auth/sessions/{session_id}/end` | session | one's own (`404` otherwise) | — | status |
| POST | `/v1/webhooks/repositories/{source_id}` | public | — | raw body, signed | 200 or 202 `{queued, note}`, else 401 |
| POST | `/v1/auth/forgot-password` | public | — | ForgotPasswordRequest | 202 ForgotPasswordAnswer (the same for every address) |
| POST | `/v1/auth/password-reset/preview` | public | — | TokenBody | PasswordResetPreview |
| POST | `/v1/auth/password-reset` | public | — | CompletePasswordReset | TokenResponse |
| POST | `/v1/invitations/preview` | public | — | TokenBody | InvitationPreview |
| POST | `/v1/invitations/accept` | session | — | TokenBody | AcceptedInvitation |
| DELETE | `/v1/invitations/{invitation_id}` | managing | require_workspace_admin, require_organization_admin | — | status |
| GET | `/v1/profile/mfa` | session | own account | — | Whether two-step sign-in is on and how many recovery codes remain |
| POST | `/v1/profile/mfa/start` | session | own account | — | New TOTP secret and `otpauth://` address; not enforced until confirmed |
| POST | `/v1/profile/mfa/confirm` | session | own account, throttled | `{code}` | Turns it on; returns ten recovery codes once |
| POST | `/v1/profile/mfa/disable` | session | own account, throttled | `{password, code}` | Turns it off |
| POST | `/v1/profile/mfa/recovery-codes` | session | own account, throttled | `{password, code}` | Replaces the recovery codes; returned once |
| POST | `/v1/system/users/{user_id}/mfa-reset` | auth | full system administrator, system scope | — | Removes someone's second factor and ends their sessions; audited |
| GET | `/v1/profile/tokens` | session | — | — | Vec<PersonalAccessToken |
| POST | `/v1/profile/tokens` | session | — | CreateTokenRequest | CreatedToken |
| PUT | `/v1/profile/tokens/{token_id}/workspaces` | session | token owner | `{workspace_ids}` | Limits a token to workspaces the owner can open; one way only |
| GET | `/v1/system/tokens` | auth | full system administrator | — | Live tokens across accounts with owner, scope, expiry, last use and workspace limit |
| DELETE | `/v1/system/tokens/{token_id}` | auth | full system administrator, system scope | — | Revokes any token; audited |
| DELETE | `/v1/profile/tokens/{token_id}` | session | — | — | status |
| GET | `/v1/session` | auth | — | — | SharedSession |
| POST | `/v1/auth/verify-email` | public | — | VerifyRequest | VerifiedAnswer (the link in the mail; the address is verified, and a changed address is applied) |

## Profile and notifications

| Method | Path | Authentication | Guards | Request body | Response |
|---|---|---|---|---|---|
| GET | `/v1/profile` | auth | — | — | UserProfileResponse |
| PUT | `/v1/profile` | auth | — | UpdateProfileRequest | SharedUser |
| POST | `/v1/profile/password` | session | — | ChangePasswordRequest | TokenResponse |
| GET | `/v1/profile/tasks` | auth | — | — | Vec<CollaborationTask |
| GET | `/v1/profile/events` | auth | own account | — | server-sent `notification`, `run` and `resync`; a token limited to some workspaces hears only of those |
| GET | `/v1/profile/work` | auth | — | — | MyWork |
| GET | `/v1/notifications` | auth | — | — | Vec<SharedNotification |
| POST | `/v1/notifications/read-all` | auth | — | — | status |
| POST | `/v1/notifications/{notification_id}/read` | auth | — | — | SharedNotification |
| POST | `/v1/profile/email/verify` | auth | — | — | ResendAnswer (sends the verification link again; a few an hour) |
| PUT | `/v1/profile/email` | session | — | ChangeEmailRequest (with the current password) | SharedUser (the new address is unverified until its link is used) |
| GET | `/v1/profile/notification-preferences` | auth | — | — | Vec<NotificationPreference> (per kind: in the app, by mail, both or none) |
| PUT | `/v1/profile/notification-preferences` | auth | — | SetNotificationPreference | Vec<NotificationPreference> |

## System administration

| Method | Path | Authentication | Guards | Request body | Response |
|---|---|---|---|---|---|
| GET | `/v1/system/overview` | auth | require_system_admin | — | — |
| GET | `/v1/system/support-bundle` | auth | require_full_system_admin | — | A JSON file (V0.12.185) |
| GET | `/v1/system/slow-statements` | auth | require_system_admin | — | SlowStatement[], at most 20 (V0.12.189) |
| GET | `/v1/system/usage` | auth | require_system_admin | — | UsageResponse |
| GET | `/v1/system/users` | auth | require_system_admin | — | Vec<SystemUser; `?limit=&cursor=` for pages (V0.12.173) |
| POST | `/v1/system/service-accounts` | session | require_full_system_admin | CreateServiceAccountRequest (V0.12.179) | CreatedServiceAccount, with the token once |
| POST | `/v1/system/service-accounts/{user_id}/tokens` | session | require_full_system_admin | ServiceTokenRequest | CreatedServiceAccount, with the token once |
| PUT | `/v1/system/users/{user_id}/system-admin` | session | require_full_system_admin | SystemAdminRequest | status |
| PUT | `/v1/system/users/{user_id}/app-admin` | session | require_full_system_admin | SystemAdminRequest | status |
| PUT | `/v1/system/users/{user_id}/cairn-admin` | session | require_full_system_admin | SystemAdminRequest | status |
| GET | `/v1/cairn/admin` | auth | require_cairn_reader, or an owner or admin of an organization | — | CairnAdminView |
| PUT | `/v1/cairn/admin/budgets` | auth (write token needs the system scope) | require_cairn_admin | `{values, reset}` | Vec<CairnBudget> |
| GET | `/v1/cairn/built-in-model` | auth | require_cairn_reader | — | BuiltInModelView |
| POST | `/v1/cairn/built-in-model` | auth | require_cairn_admin | — | BuiltInModelView |
| DELETE | `/v1/cairn/built-in-model` | auth | require_cairn_admin | — | BuiltInModelView |
| GET | `/v1/cairn/connections` | auth | require_cairn_reader | — | Vec<CairnConnection> (no key) |
| POST | `/v1/cairn/connections` | auth | require_cairn_admin | ConnectionRequest | CairnConnection |
| PUT | `/v1/cairn/connections/{connection_id}` | auth | require_cairn_admin | ConnectionRequest with `expected_version` | CairnConnection |
| DELETE | `/v1/cairn/connections/{connection_id}` | auth | require_cairn_admin | — | status |
| POST | `/v1/cairn/connections/{connection_id}/test` | auth | require_cairn_admin | — | ConnectionTest (reachable, key_accepted, model_count) |
| PUT | `/v1/cairn/connections/{connection_id}/acknowledgement` | auth | require_cairn_admin | `{acknowledged}` | CairnConnection |
| GET | `/v1/cairn/connections/{connection_id}/available-models` | auth | require_cairn_admin | — | Vec<AvailableModel> |
| GET | `/v1/cairn/models` | auth | require_cairn_reader | `?connection_id` | Vec<ModelView> |
| POST | `/v1/cairn/models` | auth | require_cairn_admin | AddModelRequest | ModelView |
| PUT | `/v1/cairn/models/{model_id}` | auth | require_cairn_admin | ChangeModelRequest with `expected_version` | ModelView |
| DELETE | `/v1/cairn/models/{model_id}` | auth | require_cairn_admin | — | status |
| POST | `/v1/cairn/models/{model_id}/test` | auth | require_cairn_admin | — | ModelTest |
| PUT | `/v1/cairn/models/{model_id}/evaluation` | auth (write token needs the system scope) | require_cairn_admin | EvaluationRequest | ModelView |
| POST | `/v1/system/users/{user_id}/sessions/end` | auth | require_full_system_admin, require_system_change | — | status |
| POST | `/v1/system/users/{user_id}/unlock` | auth | require_full_system_admin, require_system_change | — | Value |
| GET | `/v1/system/users/{user_id}/offboarding` | session | full system administrator | — | What the account owns and holds (owned places, open tasks and reviews, sessions, tokens, sent invitations) and whether it is the last system administrator |
| POST | `/v1/system/users/{user_id}/offboard` | session | full system administrator, system scope | `{transfer_to}` | Checks first, then transfers ownership, reassigns open tasks, deactivates and verifies revocation; audited |
| POST | `/v1/system/users/{user_id}/deactivate` | auth | require_full_system_admin, require_system_change | — | Value |
| POST | `/v1/system/users/{user_id}/anonymize` | auth | require_full_system_admin, require_system_change | AnonymizeRequest | Value |
| POST | `/v1/system/users/{user_id}/reactivate` | auth | require_full_system_admin, require_system_change | — | status |
| POST | `/v1/system/users/{user_id}/password-reset` | session | require_full_system_admin | — | IssuedPasswordReset |
| GET | `/v1/system/settings` | auth | require_system_admin | — | SettingsResponse |
| PUT | `/v1/system/settings` | session | require_full_system_admin | UpdateSettingsRequest | SettingsResponse |
| DELETE | `/v1/system/settings/{key}` | session | require_full_system_admin | — | SettingsResponse |
| GET | `/v1/instance` | public | — | — | Branding (name, description, logo) |
| GET | `/v1/openapi.json` | auth | — | — | The OpenAPI 3.1 description of this API (V0.12.157); the client shows it at `/docs/api` |
| PUT | `/v1/system/instance` | session | require_full_system_admin | Branding | Branding |
| POST | `/v1/system/environment/detach` | session | require_full_system_admin | — | status |
| GET | `/v1/system/logs` | auth | require_system_admin | — | LogsResponse |
| GET | `/v1/system/logs/files` | auth | require_system_admin | — | LogFilesResponse |
| GET | `/v1/system/logs/files/{day}` | auth | require_full_system_admin | — | — |
| GET | `/v1/system/audit` | auth | require_system_admin | — | Vec<SystemAuditEvent |
| GET | `/v1/system/audit/verify` | auth | require_full_system_admin, require_system_change | — | AuditVerification (checked, head, first break) |
| GET | `/v1/system/audit/export` | auth | require_full_system_admin, require_system_change | `format`, `from`, `to`, `scope=identity` query | file stream; `scope=identity` returns only identity, sign-in and break-glass events |
| POST | `/v1/system/jobs/{job_id}/retry` | auth | require_system_admin | — | status |
| GET | `/v1/system/jobs` | auth | require_system_admin | — | Vec<SystemJob |
| PUT | `/v1/system/read-only` | session | require_full_system_admin | { on, reason, until? } | { read_only }; while it is on, everything that changes data answers 503 `read_only` with the reason, and `/health` carries it |
| GET | `/v1/system/maintenance` | auth | require_system_admin | — | MaintenanceStatus |
| POST | `/v1/system/maintenance/run` | auth | require_system_admin, require_system_change | — | MaintenanceStatus |
| GET | `/v1/system/backups` | auth | require_system_admin | — | BackupsResponse |
| POST | `/v1/system/backups` | auth | require_full_system_admin, require_system_change | — | BackupsResponse |
| POST | `/v1/system/backups/copy` | auth | require_full_system_admin, require_system_change | — | BackupsResponse |
| DELETE | `/v1/system/backups/{name}` | auth | require_full_system_admin, require_system_change | — | status |
| POST | `/v1/system/backups/{name}/restore` | auth | require_full_system_admin, require_system_change | RestoreRequest | BackupsResponse |
| POST | `/v1/system/backups/{name}/reseal` | auth | require_full_system_admin, require_system_change | — | BackupsResponse |
| GET | `/v1/system/metrics` | auth | require_full_system_admin | — | — |
| GET | `/v1/system/console` | auth | require_system_admin | — | WelcomeResponse |
| POST | `/v1/system/console` | reading | require_system_admin (+ require_system_change for --yes) | — | — |
| GET | `/v1/system/events` | auth | require_system_admin | — | — |
| GET | `/v1/system/mail` | auth | require_system_admin | — | MailOverview (settings without the password, a readiness line, the outbox counts) |
| PUT | `/v1/system/mail` | session | require_full_system_admin | MailSettingsRequest | MailOverview (the password is stored encrypted and never returned) |
| GET | `/v1/system/mail/outbox` | auth | require_system_admin | `limit` query | Vec<MailOutboxEntry> (recipient, subject, kind, state, attempts; never the body or a link) |
| POST | `/v1/system/mail/test` | auth | require_full_system_admin, require_system_change | TestMailRequest | MailOutboxEntry (queued; refused while 50 are waiting) |
| GET | `/v1/system/identity` | session | system administrator | — | Redacted provider settings and callback URL |
| GET | `/v1/auth/identity` | public | — | — | Enabled provider display name, whether it is required and its end-session address |
| POST | `/v1/auth/identity/start` | public | sign-in quota | — | Authorization URL and initiating-client proof; five-minute expiry |
| POST | `/v1/auth/identity/backchannel-logout` | public | provider-signed logout token | form `logout_token` | Ends every session of the linked account; single-use `jti`, audited, no body |
| GET | `/v1/auth/identity/callback` | public | state, PKCE, nonce, signature | Callback | Completes a single-use provider response; no session tokens in the page |
| POST | `/v1/auth/identity/complete` | public | initiating-client proof + confirmation code | Complete | 202 pending or `confirm`, 409 wrong code, or the existing session once the eight-digit `code` from the return page is given; result consumed once |
| GET | `/v1/profile/identity` | session | own account | — | Linked issuer and date; no provider subject or secret |
| POST | `/v1/profile/identity` | session | own account | — | Start explicit identity linking with session-version proof |
| PUT | `/v1/system/identity` | session | system administrator | ProviderRequest | Save sealed credentials; enabled providers require fresh discovery/key checks; `enforced` needs a linked administrator and 1–5 break-glass system administrators |
| POST | `/v1/system/identity/groups/preview` | session | system administrator | GroupPreview | Plan of memberships a set of provider groups would add, change, remove or keep for one person (email optional), and the group-granted memberships the mapping would release; changes nothing |
| POST | `/v1/system/identity/check` | session | system administrator | ProviderRequest | Bounded discovery and signing-key reachability; does not save or prove sign-in |

## Organizations

| Method | Path | Authentication | Guards | Request body | Response |
|---|---|---|---|---|---|
| GET | `/v1/organizations` | auth | — | — | Vec<Organization |
| POST | `/v1/organizations` | auth | — | CreateOrganizationRequest (name, description, icon) | Organization |
| GET | `/v1/workspaces/{workspace_id}/cairn` | auth | require_workspace_admin | — | WorkspaceCairnView |
| PUT | `/v1/workspaces/{workspace_id}/cairn` | session or admin token | require_workspace_admin | `{offered_model_ids, default_model_id, expected_version}` | WorkspaceCairnSettings |
| PUT | `/v1/workspaces/{workspace_id}/cairn/models/{purpose}` | session or admin token | require_workspace_admin | `{model_id, confirm_rebuild}` | WorkspaceCairnView |
| GET | `/v1/cairn/admin/usage` | auth | require_cairn_reader, or an owner or admin of an organization | `?days=7|30` | UsageView |
| GET | `/v1/cairn/admin/setup` | auth | require_cairn_reader, or an owner or admin of an organization | — | Vec<SetupRow> |
| GET | `/v1/cairn/admin/memory` | auth | require_cairn_reader, or an owner or admin of an organization | — | Vec<MemoryRow> |
| GET | `/v1/cairn/admin/routines` | auth | require_cairn_reader, or an owner or admin of an organization | — | Vec<RoutineFigures> |
| POST | `/v1/cairn/admin/routines/{routine_id}/pause` | managing | change access to the routine's organization | — | AgentRoutine |
| POST | `/v1/cairn/admin/routines/{routine_id}/resume` | managing | change access to the routine's organization | — | AgentRoutine |
| GET | `/v1/cairn/admin/history` | auth | require_cairn_reader, or an owner or admin of an organization | — | Vec<HistoryEntry> |
| GET | `/v1/profile/cairn` | auth | — | — | PreferencesView |
| PUT | `/v1/profile/cairn` | managing | — | CairnPreferences | PreferencesView |
| GET | `/v1/profile/ai-keys` | auth | — | — | OwnKeys (allowed, connections; no key) |
| PUT | `/v1/profile/ai-keys/{connection_id}` | managing | — | `{api_key}` | status |
| DELETE | `/v1/profile/ai-keys/{connection_id}` | managing | — | — | status |
| GET | `/v1/cairn/tools` | auth | any signed-in person | — | Vec<SwitchableTool> |
| GET | `/v1/cairn/inbox` | auth | the person's own chats | — | InboxSummary (`pending`, `chats`: workspace, chat, count) |
| GET | `/v1/cairn/chats` | auth | the person's own chats in workspaces they may read | `limit` (≤200), `offset` | ChatPage (`chats`, `next_offset`) |
| GET | `/v1/organizations/{organization_id}/cairn` | auth | organization member, or require_cairn_reader | — | OrganizationCairnSettings |
| GET | `/v1/organizations/{organization_id}/cairn/abilities` | auth | organization member, or require_cairn_reader | — | Vec<CairnAbility> |
| POST | `/v1/organizations/{organization_id}/cairn/abilities` | auth | organization owner or admin, or require_cairn_admin | AbilityRequest | CairnAbility |
| GET | `/v1/workspaces/{workspace_id}/cairn/abilities` | auth | workspace admin | — | Vec<CairnAbility> |
| POST | `/v1/workspaces/{workspace_id}/cairn/abilities` | auth | workspace admin | AbilityRequest | CairnAbility |
| PUT | `/v1/cairn/abilities/{ability_id}` | auth | as the ability's scope | AbilityRequest (+ expected_version) | CairnAbility |
| DELETE | `/v1/cairn/abilities/{ability_id}` | auth | as the ability's scope | — | { deleted } |
| PUT | `/v1/cairn/abilities/{ability_id}/enabled` | auth | as the ability's scope | { enabled } | CairnAbility |
| GET | `/v1/workspaces/{workspace_id}/cairn/abilities/organization` | auth | workspace admin | — | Vec<OrganizationAbilityView> |
| PUT | `/v1/workspaces/{workspace_id}/cairn/abilities/organization/{ability_id}` | auth | workspace admin | { enabled } | { enabled } |
| GET | `/v1/workspaces/{workspace_id}/cairn/playbooks` | auth | workspace admin | — | Vec<PlaybookView> |
| POST | `/v1/workspaces/{workspace_id}/cairn/playbooks/{artifact_id}/ability` | auth | workspace admin | { command? } | CairnAbility |
| GET | `/v1/workspaces/{workspace_id}/cairn/brief` | auth | workspace member (sections for owner or admin) | — | BriefStatus |
| POST | `/v1/workspaces/{workspace_id}/cairn/brief/prepare` | auth | workspace member; owner or admin once a brief is in force | — | BriefStatus |
| PUT | `/v1/workspaces/{workspace_id}/cairn/brief/sections/{key}` | auth | workspace admin | { body: string | null } | BriefStatus |
| POST | `/v1/workspaces/{workspace_id}/cairn/brief/approve` | auth | workspace admin | — | BriefStatus |
| POST | `/v1/workspaces/{workspace_id}/cairn/brief/reject` | auth | workspace admin | — | BriefStatus |
| GET | `/v1/cairn/abilities/{ability_id}/versions` | auth | as the ability's scope | — | Vec<AbilityVersion> |
| POST | `/v1/organizations/{organization_id}/cairn/retention-preview` | auth | organization owner or admin, or require_cairn_admin | Guardrails | RetentionCounts |
| GET | `/v1/organizations/{organization_id}/cairn/models` | auth | organization owner or admin, or require_cairn_admin | — | Vec<ModelView> |
| PUT | `/v1/organizations/{organization_id}/cairn` | session or admin token | organization owner or admin, or require_cairn_admin | `{enabled_model_ids, default_model_id, agent_mode, expected_version}` | OrganizationCairnSettings |
| PUT | `/v1/organizations/{organization_id}` | managing | require_organization_owner | UpdateOrganizationRequest (name, description, icon) | Organization |
| GET | `/v1/organizations/{organization_id}/overview` | auth | require_organization_read | — | OrganizationOverviewResponse |
| GET | `/v1/organizations/{organization_id}/members` | auth | require_organization_read | — | Vec<OrganizationMember; `?limit=&cursor=` for pages (V0.12.166) |
| PUT | `/v1/organizations/{organization_id}/members` | managing | require_organization_admin | UpsertOrganizationMemberRequest | OrganizationMember |
| GET | `/v1/organizations/{organization_id}/invitations` | auth | require_organization_admin | — | Vec<Invitation |
| POST | `/v1/organizations/{organization_id}/invitations` | managing | require_organization_admin | CreateInvitationRequest | CreatedInvitation |
| DELETE | `/v1/organizations/{organization_id}/members/{user_id}` | managing | require_organization_admin | — | status |
| POST | `/v1/organizations/{organization_id}/transfer-ownership` | session | require_organization_owner | TransferOwnershipRequest | status |

## Dashboard and workspaces

| Method | Path | Authentication | Guards | Request body | Response |
|---|---|---|---|---|---|
| GET | `/v1/dashboard` | auth | — | — | DashboardResponse |
| GET | `/v1/workspaces` | auth | — | — | Vec<SharedWorkspace |
| POST | `/v1/workspaces` | auth | — | CreateWorkspaceRequest | SharedWorkspace |
| PUT | `/v1/workspaces/{workspace_id}` | managing | require_workspace_owner | UpdateWorkspaceRequest | Workspace |
| DELETE | `/v1/workspaces/{workspace_id}` | managing | require_workspace_owner | — | status |
| PUT | `/v1/workspaces/{workspace_id}/icon` | managing | require_workspace_admin | UpdateWorkspaceIconRequest | WorkspaceIconResponse |
| PUT | `/v1/workspaces/{workspace_id}/archive` | managing | require_workspace_owner | ArchiveWorkspaceRequest | ArchiveWorkspaceResponse |
| POST | `/v1/workspaces/{workspace_id}/cleanup` | managing | require_workspace_owner | CleanUpWorkspaceRequest | status |
| PUT | `/v1/workspaces/{workspace_id}/color` | managing | require_workspace_admin | UpdateWorkspaceColorRequest | WorkspaceColorResponse |
| GET | `/v1/templates` | auth | — | — | Vec<TemplateSummary> |
| GET | `/v1/templates/{template_id}` | auth | — | — | TemplateDetail |
| GET | `/v1/organizations/{organization_id}/templates` | auth | require_organization_read | — | Vec<OrganizationTemplateView> |
| PUT | `/v1/organizations/{organization_id}/templates` | auth | require_organization_admin | SaveOrganizationTemplate | OrganizationTemplateView |
| GET | `/v1/organizations/{organization_id}/templates/{template_id}/versions` | auth | require_organization_admin | — | Vec<OrganizationTemplateVersion> |
| GET | `/v1/workspaces/{workspace_id}/template` | auth | require_workspace_read | — | WorkspaceTemplateView |
| PUT | `/v1/workspaces/{workspace_id}/template` | managing | require_workspace_admin | UpdateWorkspaceTemplateRequest | WorkspaceTemplateView |
| GET | `/v1/workspaces/{workspace_id}/template/file` | auth | require_workspace_admin | query: id, name | a template file (JSON download) |

## Evidence, folders and files

| Method | Path | Authentication | Guards | Request body | Response |
|---|---|---|---|---|---|
| GET | `/v1/workspaces/{workspace_id}/artifacts` | auth | require_workspace_read | — | Vec<SharedArtifactSummary |
| GET | `/v1/workspaces/{workspace_id}/folders` | auth | require_workspace_read | — | Vec<Folder; `?limit=&cursor=` for pages (V0.12.167) |
| POST | `/v1/workspaces/{workspace_id}/folders` | auth | require_workspace_write | CreateFolderRequest | Folder |
| PUT | `/v1/artifacts/{artifact_id}/folder` | auth | require_workspace_write | MoveArtifactRequest | SharedArtifactSummary |
| GET | `/v1/artifacts/{artifact_id}/file` | auth | require_workspace_read | — | — |
| GET | `/v1/artifacts/{artifact_id}/document-preview` | auth | require_workspace_read | — | DocumentPreview |
| GET | `/v1/artifacts/{artifact_id}/table-rows` | auth | require_workspace_read | TableRowsQuery | TableRowsView |
| GET | `/v1/artifacts/{artifact_id}/archive` | auth | require_workspace_read | — | ArchiveView |
| GET | `/v1/artifacts/{artifact_id}/archive-entry` | auth | require_workspace_read | ArchiveEntryQuery | DocumentPreview |
| GET | `/v1/artifacts/{artifact_id}/rendered-preview/status` | auth | require_workspace_read | — | RenderStatusResponse |
| GET | `/v1/artifacts/{artifact_id}/rendered-preview` | auth | require_workspace_read | — | — |
| POST | `/v1/artifacts/{artifact_id}/open-link` | auth | require_workspace_read | — | FileLinkResponse |
| GET | `/v1/shared-files/{token}/{filename}` | signed link | link token, first client only | — | — |
| GET | `/v1/workspaces/{workspace_id}/artifacts/index-failures` | auth | require_workspace_read | — | Vec<ArtifactIndexFailure |
| POST | `/v1/workspaces/{workspace_id}/artifacts/query` | reading | require_workspace_read | QueryArtifactsRequest | Vec<SharedArtifactSummary |
| POST | `/v1/workspaces/{workspace_id}/artifacts/text` | auth | require_workspace_write | CreateTextArtifactRequest | SharedArtifactSummary |
| POST | `/v1/workspaces/{workspace_id}/artifacts/upload` | auth | require_workspace_write | — | SharedArtifactSummary |
| POST | `/v1/workspaces/{workspace_id}/uploads` | auth | require_workspace_write | BeginUploadRequest | UploadProgress |
| GET | `/v1/workspaces/{workspace_id}/uploads/{upload_id}` | auth | require_workspace_write (own upload) | — | UploadProgress |
| PUT | `/v1/workspaces/{workspace_id}/uploads/{upload_id}` | auth | require_workspace_write (own upload) | the bytes, `?offset=` | UploadProgress |
| DELETE | `/v1/workspaces/{workspace_id}/uploads/{upload_id}` | auth | require_workspace_write (own upload) | — | 204 |
| POST | `/v1/workspaces/{workspace_id}/uploads/{upload_id}/finish` | auth | require_workspace_write (own upload) | FinishUploadRequest | SharedArtifactSummary |
| GET | `/v1/artifacts/{artifact_id}` | auth | require_workspace_read | — | ArtifactDetail |
| PUT | `/v1/artifacts/{artifact_id}` | auth | require_workspace_write | UpdateArtifactRequest | ArtifactSummary |
| PATCH | `/v1/artifacts/{artifact_id}` | auth | require_workspace_write | only the fields to change: title, folder_id (V0.12.175) | ArtifactSummary |
| DELETE | `/v1/artifacts/{artifact_id}` | auth | require_workspace_write | — | status |
| GET | `/v1/artifacts/{artifact_id}/passages` | auth | require_workspace_read | — | ReadPassage[] |
| GET | `/v1/artifacts/{artifact_id}/chunks` | auth | require_workspace_admin | — | Vec<Chunk; `?limit=&cursor=` for pages (V0.12.174) |
| GET | `/v1/artifacts/{artifact_id}/comments` | auth | require_workspace_read | — | Vec<ArtifactComment; `?limit=&cursor=` for pages (V0.12.168) |
| POST | `/v1/artifacts/{artifact_id}/comments` | auth | require_workspace_write | SaveArtifactCommentRequest | ArtifactComment |
| GET | `/v1/workspaces/{workspace_id}/mention-suggestions` | auth | require_workspace_write | `q` query | Vec<SharedUser> |
| GET | `/v1/workspaces/{workspace_id}/export` | managing | require_workspace_admin | — | `application/gzip` stream |
| POST | `/v1/workspaces/import` | managing | create-workspace role check in storage | raw archive; `organization_id` (or `workspace_id`, whose admins can add an archive to it, V0.12.138), `dry_run`, `name`, `background` query | ArchiveImportReport, or `202` `{job_id}` with `background=true` |
| GET | `/v1/workspaces/import/jobs/{job_id}` | the person who started the import (or a system administrator) | job held in memory; begun again after a restart (V0.12.137) | | ImportJobStatus (`status`, `stage`, `progress_current`, `progress_total`, `report`, `error`) |
| GET | `/v1/artifacts/{artifact_id}/lifecycle` | auth | require_workspace_read | — | ArtifactLifecycle |
| PUT | `/v1/artifacts/{artifact_id}/lifecycle` | auth | require_workspace_write | SaveArtifactLifecycleRequest | ArtifactLifecycle |
| GET | `/v1/artifacts/{artifact_id}/lifecycle/history` | auth | require_workspace_read | — | Vec<ArtifactLifecycleEvent |
| POST | `/v1/artifacts/{artifact_id}/index` | auth | require_workspace_write | — | 202 IndexingJobStatus (running; done in the background) |
| POST | `/v1/workspaces/{workspace_id}/index` | auth | require_workspace_admin | — | 202 IndexingJobStatus (running; 409 while one runs) |
| POST | `/v1/workspaces/{workspace_id}/artifacts/bulk` | auth | require_workspace_write | BulkArtifactsRequest | BulkArtifactsResponse |
| GET | `/v1/workspaces/{workspace_id}/folders/{folder_id}/move-preview` | auth | require_workspace_write | — (`?parent_id=`) | FolderMovePreview |
| POST | `/v1/workspaces/{workspace_id}/folders/{folder_id}/move` | auth | require_workspace_write | MoveFolderRequest | Folder |
| POST | `/v1/artifacts/{artifact_id}/versions` | auth | require_workspace_write | — | SharedArtifactSummary |
| GET | `/v1/artifacts/{artifact_id}/versions` | auth | require_workspace_read (via the artifact) | — | Vec<ArtifactVersion> |
| GET | `/v1/artifacts/{artifact_id}/versions/{version}` | auth | require_workspace_read (via the artifact) | — | ArtifactVersionText |
| POST | `/v1/artifacts/{artifact_id}/versions/{version}/restore` | auth | require_workspace_write (via the artifact) | — | SharedArtifactSummary |
| GET | `/v1/artifacts/{artifact_id}/code-owners` | auth | require_workspace_read (via the artifact) | — | Vec<CodeOwnerMatch> |
| POST | `/v1/artifacts/{artifact_id}/review-requests` | auth | require_workspace_write (via the artifact) | — | CollaborationTask |
| GET | `/v1/artifacts/{artifact_id}/compare` | auth | require_workspace_read (via the artifact) | `from`, `to` query | VersionComparison |
| GET | `/v1/artifacts/{artifact_id}/labels` | auth | require_workspace_read (via the artifact) | — | Vec<TaskLabelTag> |
| PUT | `/v1/artifacts/{artifact_id}/labels` | auth | require_workspace_write (via the artifact) | SetTaskLabelsRequest | Vec<TaskLabelTag> |
| GET | `/v1/artifacts/{artifact_id}/kind` | auth | require_workspace_read (via the artifact) | — | ArtifactKind |
| PUT | `/v1/artifacts/{artifact_id}/kind` | auth | require_workspace_write (via the artifact) | SetArtifactKindRequest | ArtifactKind |
| GET | `/v1/artifacts/{artifact_id}/decision` | auth | require_workspace_read (via the artifact) | — | DecisionRecord or `null` |
| PUT | `/v1/artifacts/{artifact_id}/decision` | auth | require_workspace_write (via the artifact) | SetDecisionRequest | DecisionRecord |
| GET | `/v1/workspaces/{workspace_id}/decisions` | auth | require_workspace_read | — | Vec<DecisionEntry>; `?limit=&cursor=` for pages (V0.12.171) |
| GET | `/v1/workspaces/{workspace_id}/connections` | auth | require_workspace_read | query: kind, id | Vec<Connection> |
| POST | `/v1/workspaces/{workspace_id}/typed-links` | auth | require_workspace_write | TypedLinkRequest | Vec<Connection> |
| DELETE | `/v1/workspaces/{workspace_id}/typed-links` | auth | require_workspace_write | query: the fields of TypedLinkRequest | Vec<Connection> |

## Retrieval, memory and assistant

| Method | Path | Authentication | Guards | Request body | Response |
|---|---|---|---|---|---|
| POST | `/v1/workspaces/{workspace_id}/ai-overview` | auth | require_workspace_read, authorize_ai_use | — | WorkspaceAiOverview |
| POST | `/v1/workspaces/{workspace_id}/ask` | reading | require_workspace_read, authorize_ai_use | AskWorkspaceRequest | AskAnswer |
| GET | `/v1/workspaces/{workspace_id}/knowledge-map` | auth | require_workspace_read | — | KnowledgeMap |
| GET | `/v1/workspaces/{workspace_id}/review` | auth | require_workspace_read | — | ReviewQueue |
| GET | `/v1/workspaces/{workspace_id}/onboarding` | auth | require_workspace_read | — | WorkspaceOnboarding |
| PUT | `/v1/workspaces/{workspace_id}/onboarding` | auth | require_workspace_read | DismissRequest | status |
| GET | `/v1/workspaces/{workspace_id}/review-assignment` | auth | require_workspace_read | — | ReviewAssignmentView |
| PUT | `/v1/workspaces/{workspace_id}/review-assignment` | auth | require_workspace_write | AssignRequest | ReviewAssignmentView |
| POST | `/v1/workspaces/{workspace_id}/review-assignment/complete` | auth | require_workspace_write | CompleteRequest | ReviewAssignmentView |
| GET | `/v1/workspaces/{workspace_id}/search-checks` | auth | require_workspace_admin | — | Vec<SearchCheck> |
| POST | `/v1/workspaces/{workspace_id}/search-checks` | auth | require_workspace_admin | NewSearchCheck | Vec<SearchCheck> |
| POST | `/v1/workspaces/{workspace_id}/search-checks/run` | auth | require_workspace_admin | — | Vec<SearchCheck> |
| DELETE | `/v1/workspaces/{workspace_id}/search-checks/{check_id}` | auth | require_workspace_admin | — | — |
| GET | `/v1/workspaces/{workspace_id}/embedding` | auth | require_workspace_admin | — | EmbeddingProgress |
| PUT | `/v1/workspaces/{workspace_id}/embedding` | auth | require_workspace_admin | StopEmbeddingRequest | EmbeddingProgress |
| GET | `/v1/workspaces/{workspace_id}/digests` | auth | require_workspace_admin | — | DigestSettings |
| PUT | `/v1/workspaces/{workspace_id}/digests` | auth | require_workspace_admin | DigestSettingsRequest | DigestSettings |
| GET | `/v1/artifacts/{artifact_id}/digest` | auth | require_workspace_read | — | FileDigest, or null |
| GET | `/v1/workspaces/{workspace_id}/folders/{folder_id}/digest` | auth | require_workspace_read | — | FileDigest, or null |
| GET | `/v1/workspaces/{workspace_id}/names` | auth | require_workspace_read | — | Vec<NameInFiles> |
| GET | `/v1/artifacts/{artifact_id}/related` | auth | require_workspace_read | — | Vec<RelatedItem> |
| GET | `/v1/workspaces/{workspace_id}/search-pins` | auth | require_workspace_admin, require_workspace_read | query: q | Vec<SearchPin> |
| POST | `/v1/workspaces/{workspace_id}/search-pins` | auth | require_workspace_admin | NewSearchPin | — |
| DELETE | `/v1/workspaces/{workspace_id}/search-pins/{pin_id}` | auth | require_workspace_admin | — | — |
| POST | `/v1/workspaces/{workspace_id}/search-pins/{pin_id}/open` | reading | require_workspace_read | — | — |
| GET | `/v1/workspaces/{workspace_id}/search-feedback` | auth | require_workspace_read | — (`?status=`) | Vec<SearchFeedback> |
| POST | `/v1/workspaces/{workspace_id}/search-feedback` | auth | require_workspace_read | SubmitFeedback | SearchFeedback |
| POST | `/v1/workspaces/{workspace_id}/search-feedback/{feedback_id}/resolve` | auth | require_workspace_admin | ResolveFeedback | SearchFeedback |
| GET | `/v1/workspaces/{workspace_id}/trash` | auth | require_workspace_write | — | TrashItem[] |
| DELETE | `/v1/workspaces/{workspace_id}/trash/{trash_id}` | auth | require_workspace_admin | — | — |
| POST | `/v1/workspaces/{workspace_id}/trash/{trash_id}/restore` | auth | require_workspace_write | — | TrashRestoreResult |
| PUT | `/v1/workspaces/{workspace_id}/review/snoozes` | auth | require_workspace_read | — | — |
| DELETE | `/v1/workspaces/{workspace_id}/review/snoozes` | auth | require_workspace_read | — | — |
| GET | `/v1/workspaces/{workspace_id}/health` | auth | require_workspace_read | — | WorkspaceHealth |
| POST | `/v1/workspaces/{workspace_id}/health/actions` | auth | require_workspace_admin | HealthActionRequest | HealthActionResult |
| GET | `/v1/workspaces/{workspace_id}/agent/capabilities` | auth | require_workspace_read | — | AgentCapabilitiesResponse (capabilities, provider_name, model) |
| POST | `/v1/workspaces/{workspace_id}/agent/messages` | auth | require_workspace_read, consume_ai_quota | AgentMessageRequest | AgentTurnResponse |
| POST | `/v1/workspaces/{workspace_id}/agent/attachments` | auth | require_workspace_read (the upload route did the write check) | AgentAttachmentRequest (artifact_id, conversation_id) | AgentTurnResponse |
| GET | `/v1/workspaces/{workspace_id}/agent/conversations` | auth | require_workspace_read | — | Vec<AgentConversation |
| GET | `/v1/agent/conversations/{conversation_id}` | auth | require_workspace_read | — | AgentConversationDetail |
| GET | `/v1/agent/conversations/{conversation_id}/usage` | auth | the caller's own conversation, require_workspace_read | — | tokens used and limit, context percent |
| POST | `/v1/workspaces/{workspace_id}/agent/runs` | auth | require_workspace_read | AgentMessageRequest | 202 { run_id }; one unfinished run per person |
| GET | `/v1/agent/runs/{run_id}/events` | auth | the run's owner, require_workspace_read (rechecked every 30 s) | — | server-sent `step`, then `done` (AgentTurnResponse) or `error` |
| POST | `/v1/agent/runs/{run_id}/cancel` | auth | the run's owner | — | 204; the run ends cancelled |
| GET | `/v1/agent/turns/{turn_id}/run` | auth | the caller's own conversation, require_workspace_read | — | AgentRun (steps, duration, tokens; 404 when none was kept) |
| GET | `/v1/agent/turns/{turn_id}/sent` | auth | the caller's own conversation, require_workspace_read | — | Vec<SentMessage> (role, text after masking; 404 when none was kept) |
| POST | `/v1/agent/turns/{turn_id}/changeset/confirm` | auth | the caller's own conversation, require_workspace_write | { proposal_ids, confirm_counts } | AgentTurn (ticked actions applied in order, stopping at the first failure; 409 when already answered) |
| POST | `/v1/agent/turns/{turn_id}/changeset/dismiss` | auth | the caller's own conversation | — | AgentTurn |
| POST | `/v1/agent/turns/{turn_id}/proposals/{proposal_id}/confirm` | auth | the caller's own conversation, require_workspace_write | — | AgentTurn (the proposal applied, with its outcome) |
| POST | `/v1/agent/turns/{turn_id}/proposals/{proposal_id}/dismiss` | auth | the caller's own conversation | — | AgentTurn |
| PUT | `/v1/agent/conversations/{conversation_id}` | auth | require_workspace_read | RenameConversationRequest | AgentConversation |
| DELETE | `/v1/agent/conversations/{conversation_id}` | auth | require_workspace_read | — | status |
| GET | `/v1/workspaces/{workspace_id}/agent/upkeep` | auth | require_workspace_read | — | UpkeepSettings |
| PUT | `/v1/workspaces/{workspace_id}/agent/upkeep` | auth | require_workspace_admin | UpkeepRequest | UpkeepSettings |
| POST | `/v1/workspaces/{workspace_id}/agent/upkeep/findings/{finding_id}/resolve` | auth | require_workspace_write | — | status |
| POST | `/v1/agent/conversations/{conversation_id}/share` | auth | the caller's own conversation (refuses a chat across workspaces and the inbox) | — | status |
| DELETE | `/v1/agent/conversations/{conversation_id}/share` | auth | the caller's own conversation | — | status |
| GET | `/v1/workspaces/{workspace_id}/agent/shared-conversations` | auth | require_workspace_read | — | Vec<SharedConversation |
| GET | `/v1/workspaces/{workspace_id}/agent/shared-conversations/{conversation_id}` | auth | require_workspace_read | — | AgentConversationDetail |
| POST | `/v1/workspaces/{workspace_id}/agent/shared-conversations/{conversation_id}/continue` | auth | require_workspace_read | — | AgentConversation |
| GET | `/v1/workspaces/{workspace_id}/agent/routines` | auth | require_workspace_read | — | Vec<AgentRoutine |
| POST | `/v1/workspaces/{workspace_id}/agent/routines` | auth | require_workspace_write | RoutineRequest | AgentRoutine |
| DELETE | `/v1/workspaces/{workspace_id}/agent/routines/{routine_id}` | auth | its owner, or a workspace administrator | — | status |
| POST | `/v1/workspaces/{workspace_id}/agent/routines/{routine_id}/pause` | auth | its owner, or a workspace administrator | — | AgentRoutine |
| POST | `/v1/workspaces/{workspace_id}/agent/routines/{routine_id}/resume` | auth | its owner, or a workspace administrator | — | AgentRoutine |
| POST | `/v1/workspaces/{workspace_id}/agent/routines/{routine_id}/run` | auth | its owner only | — | AgentRoutine |
| GET | `/v1/agent/personal-memory` | auth | — | — | PersonalMemory |
| DELETE | `/v1/agent/personal-memory` | managing | — | — | { deleted } |
| GET | `/v1/agent/personal-memory/export` | auth | — | — | { exported_at, enabled, entries } |
| POST | `/v1/agent/personal-memory` | managing | — | EntryRequest | PersonalMemoryEntry |
| PUT | `/v1/agent/personal-memory/settings` | managing | — | EnabledRequest | status |
| PUT | `/v1/agent/personal-memory/{entry_id}` | managing | — | EntryRequest | status |
| DELETE | `/v1/agent/personal-memory/{entry_id}` | managing | — | — | status |
| POST | `/v1/agent/turns/{turn_id}/playbook` | auth | require_workspace_write | — | AgentTurn |
| POST | `/v1/mcp` | reading | a token with the `mcp` scope only; require_workspace_read for each workspace a tool call names; consume_heavy_quota | JSON-RPC request (initialize, ping, tools/list, tools/call) | JSON-RPC reply (see [MCP](../../docs/MCP.md)) |
| GET | `/v1/workspaces/{workspace_id}/retrieval-facets` | auth | require_workspace_read | — | RetrievalFacetsResponse |
| POST | `/v1/search` | reading | effective_workspace_role (per workspace) | SearchAllRequest | CrossSearchResponse |
| POST | `/v1/workspaces/{workspace_id}/search` | reading | require_workspace_read | SearchWorkspaceRequest | Vec<SearchResult |
| GET | `/v1/workspaces/{workspace_id}/search/reading` | auth | require_workspace_read | query: q | SearchReading |
| POST | `/v1/workspaces/{workspace_id}/search/obstacles` | reading | require_workspace_read | SearchWorkspaceRequest | SearchObstacles |
| POST | `/v1/workspaces/{workspace_id}/search/counts` | reading | require_workspace_read | SearchWorkspaceRequest | SearchCounts |
| GET | `/v1/workspaces/{workspace_id}/search/history` | auth | require_workspace_read | — | SearchHistory |
| GET | `/v1/workspaces/{workspace_id}/search/health` | auth | require_workspace_admin | — | SearchHealth |
| DELETE | `/v1/workspaces/{workspace_id}/search/history` | auth | require_workspace_read | — | — |
| GET | `/v1/workspaces/{workspace_id}/search/suggestion` | auth | require_workspace_read | query: q | SearchSuggestion |
| GET | `/v1/workspaces/{workspace_id}/glossary` | auth | require_workspace_read | — | Vec<GlossaryTerm>; `?limit=&cursor=` for pages (V0.12.170) |
| POST | `/v1/workspaces/{workspace_id}/glossary` | auth | require_workspace_write | GlossaryTermRequest | GlossaryTerm |
| POST | `/v1/workspaces/{workspace_id}/glossary/suggest` | auth | require_workspace_write | — | Vec<GlossaryTerm> |
| POST | `/v1/workspaces/{workspace_id}/glossary/{term_id}/approve` | auth | require_workspace_write | — | GlossaryTerm |
| GET | `/v1/workspaces/{workspace_id}/symbols` | auth | require_workspace_read | — | Vec<repomemo_domain::SymbolSearchResult |
| GET | `/v1/workspaces/{workspace_id}/symbols/usages` | auth | require_workspace_read | — | Vec<repomemo_domain::SymbolUsage> |
| GET | `/v1/workspaces/{workspace_id}/memory-cards` | auth | require_workspace_read | — | Vec<MemoryCardSummary; `?limit=&cursor=` for pages (V0.12.163) |
| POST | `/v1/workspaces/{workspace_id}/memory-cards` | auth | require_workspace_write | CreateMemoryCardBody | MemoryCard |
| POST | `/v1/workspaces/{workspace_id}/memory-cards/search` | reading | require_workspace_read | SearchMemoryCardsRequest | Vec<MemoryCardSummary |
| GET | `/v1/memory-cards/{card_id}` | auth | require_workspace_read | — | MemoryCardDetail |
| PUT | `/v1/memory-cards/{card_id}` | auth | require_workspace_write | UpdateMemoryCardBody | MemoryCard |
| PATCH | `/v1/memory-cards/{card_id}` | auth | require_workspace_write | only the fields to change: any field of UpdateMemoryCardBody (V0.12.175) | MemoryCard |
| DELETE | `/v1/memory-cards/{card_id}` | auth | require_workspace_write | — | status |
| GET | `/v1/memory-cards/{card_id}/export` | auth | require_workspace_read | — | — |
| GET | `/v1/memory-cards/{card_id}/approval` | auth | require_workspace_read | — | MemoryApprovalStatus |
| POST | `/v1/memory-cards/{card_id}/approval` | auth | require_workspace_write | ApproveRequest | MemoryApprovalStatus |
| DELETE | `/v1/memory-cards/{card_id}/approval` | auth | require_workspace_write | — | MemoryApprovalStatus |
| GET | `/v1/workspaces/{workspace_id}/approval-policy` | auth | require_workspace_read | — | Policy |
| PUT | `/v1/workspaces/{workspace_id}/approval-policy` | auth | require_workspace_admin | Policy | Policy |
| GET | `/v1/memory-cards/{card_id}/changes` | auth | — | — | MemoryChanges |
| GET | `/v1/memory-cards/{card_id}/revisions/{revision}/source` | auth | — | — | CitedSource |
| GET | `/v1/memory-cards/{card_id}/revisions` | auth | — | — | Vec<MemoryRevision |
| GET | `/v1/memory-cards/{card_id}/revisions/compare` | auth | — | — | MemoryRevisionComparison |
| POST | `/v1/memory-cards/{card_id}/revisions/{revision}/restore` | auth | — | — | MemoryRestoreResult |

## Repositories

| Method | Path | Authentication | Guards | Request body | Response |
|---|---|---|---|---|---|
| GET | `/v1/workspaces/{workspace_id}/repositories` | auth | require_workspace_read | — | — |
| POST | `/v1/workspaces/{workspace_id}/repositories` | managing | require_workspace_admin | RepositoryLinkRequest | RepositorySyncResponse |
| POST | `/v1/workspaces/{workspace_id}/repositories/check` | managing | require_workspace_admin | RepositoryLinkRequest | RepoAccessCheck |
| GET | `/v1/repositories/{source_id}` | auth | require_workspace_read | — | RepoSource |
| PUT | `/v1/repositories/{source_id}` | managing | require_workspace_admin | UpdateRepositoryRequest | RepoSource |
| DELETE | `/v1/repositories/{source_id}` | managing | require_workspace_admin | — | status |
| POST | `/v1/connectors/{source_id}/webhook` | managing | require_workspace_admin | — | WebhookCreated |
| DELETE | `/v1/connectors/{source_id}/webhook` | managing | require_workspace_admin | — | status |
| POST | `/v1/webhooks/connectors/{source_id}` | public | — | raw body, signed | 200 or 202 `{queued, note}`, else 401 |
| GET | `/v1/connectors/{source_id}/webhook/deliveries` | auth | require_workspace_write | — | WebhookDelivery[] |
| POST | `/v1/connectors/{source_id}/webhook/deliveries/{delivery_id}/resend` | auth | require_workspace_write | — | 202 `{queued, note, delivery}` |
| GET | `/v1/workspaces/{workspace_id}/connectors` | auth | require_workspace_read | — | ConnectorsResponse |
| POST | `/v1/workspaces/{workspace_id}/connectors` | managing | require_workspace_admin | ConnectorLinkRequest (`link`, `provider?`, `name?`, `token?`, `approve_sharing` required true) | ConnectorSyncResponse (201); 400 without approval, 409 when refused |
| POST | `/v1/workspaces/{workspace_id}/connectors/check` | managing | require_workspace_admin | ConnectorLinkRequest | ConnectorAccessCheck |
| GET | `/v1/connectors/{source_id}` | auth | require_workspace_read | — | ConnectorSource |
| DELETE | `/v1/connectors/{source_id}` | managing | require_workspace_admin | — | status |
| POST | `/v1/connectors/{source_id}/sync` | auth | require_workspace_write | — | ConnectorSyncResponse |
| GET | `/v1/workspaces/{workspace_id}/outbound-endpoints` | managing | require_workspace_admin | — | EndpointsResponse (`endpoints`, `events`, `available`) |
| POST | `/v1/workspaces/{workspace_id}/outbound-endpoints` | managing | require_workspace_admin | EndpointRequest (`name`, `url`, `events`) | EndpointCreated (201; the secret once) |
| PUT | `/v1/outbound-endpoints/{endpoint_id}` | managing | require_workspace_admin | EndpointUpdate (`name?`, `events?`, `enabled?`) | OutboundEndpoint |
| DELETE | `/v1/outbound-endpoints/{endpoint_id}` | managing | require_workspace_admin | — | status |
| POST | `/v1/outbound-endpoints/{endpoint_id}/secret` | managing | require_workspace_admin | — | SecretResponse (the new secret once) |
| GET | `/v1/outbound-endpoints/{endpoint_id}/deliveries` | managing | require_workspace_admin | `limit?` | OutboundDelivery[] |
| POST | `/v1/outbound-endpoints/{endpoint_id}/test` | managing | require_workspace_admin | — | 202 `{event_id}`; 409 when off |
| GET | `/v1/artifacts/{artifact_id}/follow-ups` | auth | require_workspace_read | — | ItemFollowUps (the tracker's state as `remote`, the local `tasks` and `projects` that cite the item); 400 for a file that is not mirrored, 404 when held back |
| POST | `/v1/artifacts/{artifact_id}/follow-up` | auth | require_workspace_write | FollowUpRequest (all optional: `title`, `description`, `priority`, `assignee_user_id`, `project_id`, `due_at`, `allow_another`) | CollaborationTask (201); 409 while another follow-up is open |
| GET | `/v1/workspaces/{workspace_id}/chat-destinations` | managing | require_workspace_admin | — | DestinationsResponse (`destinations`, `digests`, `available`; never the address) |
| POST | `/v1/workspaces/{workspace_id}/chat-destinations` | managing | require_workspace_admin | DestinationRequest (`name`, `url` a Slack incoming webhook, `digests`) | ChatDestination (201) |
| PUT | `/v1/chat-destinations/{id}` | managing | require_workspace_admin | DestinationUpdate (`name?`, `digests?`, `enabled?`) | ChatDestination |
| DELETE | `/v1/chat-destinations/{id}` | managing | require_workspace_admin | — | status |
| POST | `/v1/chat-destinations/{id}/test` | managing | require_workspace_admin | — | `{delivered, error?}` |
| POST | `/v1/chat-destinations/{id}/digest` | managing | require_workspace_admin | — | `{sent}`; 409 when off |
| GET | `/v1/workspaces/{workspace_id}/ai-usage` | managing | require_workspace_admin | `days?` | AiUsage (limit and its source, spent, refused and remaining today, the days by kind, stored files, passages and vectors, providers by purpose, what still works) |
| PUT | `/v1/workspaces/{workspace_id}/ai-limit` | managing | require_workspace_admin | `{daily_calls}` (0 none, null the server's default) | `{daily_calls}` |
| POST | `/v1/workspaces/{workspace_id}/imports/confluence` | auth | require_workspace_write | ConfluenceImportRequest (`source_key`, `space_key?`, `files`, `dry_run` default true, `skip_invalid`, `acknowledge_restrictions`) | DirectoryImportReport with `notes`; 409 without the acknowledgement |
| POST | `/v1/workspaces/{workspace_id}/imports/directory` | auth | require_workspace_write | DirectoryImportRequest (`source_key`, `files[{path, text\|base64}]`, `dry_run` default true, `skip_invalid`) | DirectoryImportReport (200; 409 with the report when a file has a problem and `skip_invalid` is not set) |
| POST | `/v1/artifacts/{artifact_id}/publication-preview` | managing | require_workspace_admin | — | SnapshotPreview (`body_markdown`, `removed`, `review_token`); 404 when publishing is off |
| POST | `/v1/artifacts/{artifact_id}/publication` | managing | require_workspace_admin | `{review_token, title?}` | Publication (201); 409 when the file changed since the preview or is already published |
| GET | `/v1/workspaces/{workspace_id}/publications` | managing | require_workspace_admin | — | Publication[]; `?limit=&cursor=` for pages (V0.12.169) |
| GET | `/v1/publications/{id}/public-preview` | managing | require_workspace_admin | — | PublicPreview (what readers are served now, its version and the cache time) |
| POST | `/v1/publications/{id}/withdraw` | managing | require_workspace_admin | — | PublicationView (status `withdrawn`, version raised) |
| POST | `/v1/publications/{id}/republish` | managing | require_workspace_admin | `{review_token}` | PublicationView (live again with the newly reviewed text) |
| GET | `/public` | pub | publishing on | — | HTML index of live snapshots (404 when off) |
| GET | `/public/p/{slug}` | pub | publishing on | — | HTML page of one live snapshot, `ETag`, 60 s cache; the same 404 for everything not served |
| GET | `/public/search` | pub | publishing on | `q` | HTML list of live snapshots matching in title or text, not cached |
| POST | `/v1/connectors/{source_id}/release` | managing | require_workspace_admin | — | ConnectorSource; 409 when not held or still denied |
| PUT | `/v1/connectors/{source_id}/token` | managing | require_workspace_admin | ConnectorTokenRequest | ConnectorSource |
| GET | `/v1/artifacts/{artifact_id}/mentions` | auth | require_workspace_read | — | ArtifactMentions |
| GET | `/v1/artifacts/{artifact_id}/at/{commit}` | auth | require_workspace_read | — | RepoFileAtCommit |
| POST | `/v1/repositories/{source_id}/webhook` | managing | require_workspace_admin | — | WebhookCreated |
| DELETE | `/v1/repositories/{source_id}/webhook` | managing | require_workspace_admin | — | status |
| GET | `/v1/repositories/{source_id}/webhook/deliveries` | auth | require_workspace_write | — | WebhookDelivery[] |
| POST | `/v1/repositories/{source_id}/webhook/deliveries/{delivery_id}/resend` | auth | require_workspace_write | — | 202 `{queued, note, delivery}` |
| PUT | `/v1/repositories/{source_id}/deploy-key` | managing | require_workspace_admin | RepositoryDeployKeyRequest | RepoSource |
| PUT | `/v1/repositories/{source_id}/token` | managing | require_workspace_admin | RepositoryTokenRequest | RepoSource |
| DELETE | `/v1/repositories/{source_id}/token` | managing | require_workspace_admin | — | status |
| POST | `/v1/repositories/{source_id}/sync` | auth | require_workspace_write | — | RepositorySyncResponse |
| GET | `/v1/repositories/{source_id}/files` | auth | require_workspace_read | — | Vec<RepoFile; `?limit=&cursor=` for pages (V0.12.162) |
| GET | `/v1/repositories/{source_id}/detail` | auth | require_workspace_read | — | RepositoryDetailResponse |
| POST | `/v1/repositories/{source_id}/summary` | auth | require_workspace_write, authorize_ai_use | — | RepoSummary |

## Jobs and events

| Method | Path | Authentication | Guards | Request body | Response |
|---|---|---|---|---|---|
| GET | `/v1/workspaces/{workspace_id}/jobs` | auth | require_workspace_read | — | Vec<IndexingJobStatus |
| GET | `/v1/jobs/{job_id}` | auth | require_workspace_read | — | IndexingJobStatus |
| POST | `/v1/jobs/{job_id}/cancel` | auth | require_workspace_write | — | IndexingJobStatus |
| GET | `/v1/workspaces/{workspace_id}/events` | auth | require_workspace_read | — | — |

## Collaboration

| Method | Path | Authentication | Guards | Request body | Response |
|---|---|---|---|---|---|
| GET | `/v1/workspaces/{workspace_id}/activity` | auth | require_workspace_admin | — | Vec<WorkspaceActivityEvent |
| POST | `/v1/workspaces/{workspace_id}/bulk-read` | reading | require_workspace_read | files, memory_cards, tasks: up to 200 ids in all (V0.12.176) | BulkReadResponse |
| GET | `/v1/workspaces/{workspace_id}/changes` | auth | require_workspace_read | — (`?cursor=&limit=`, V0.12.177) | WorkspaceChanges |
| GET | `/v1/workspaces/{workspace_id}/activity/calendar` | auth | require_workspace_admin | — | WorkspaceActivityCalendarResponse |
| GET | `/v1/workspaces/{workspace_id}/projects` | auth | require_workspace_read | — (`?status=`) | Vec<Project>; `?limit=&cursor=` for pages (V0.12.164) |
| POST | `/v1/workspaces/{workspace_id}/projects` | auth | require_workspace_write | SaveProjectRequest | Project |
| GET | `/v1/projects/{project_id}` | auth | require_workspace_read | — | Project |
| PUT | `/v1/projects/{project_id}` | auth | require_workspace_write | SaveProjectRequest | Project |
| PATCH | `/v1/projects/{project_id}` | auth | require_workspace_write | only the fields to change: any field of SaveProjectRequest (V0.12.175) | Project |
| POST | `/v1/projects/{project_id}/archive` | auth | require_workspace_write | — | Project |
| POST | `/v1/projects/{project_id}/restore` | auth | require_workspace_write | — | Project |
| GET | `/v1/projects/{project_id}/brief` | auth | require_workspace_read | — | ProjectBrief |
| POST | `/v1/projects/{project_id}/references` | auth | require_workspace_write | AddProjectReferenceRequest | ProjectReference |
| DELETE | `/v1/projects/{project_id}/references/{reference_id}` | auth | require_workspace_write | — | — |
| GET | `/v1/workspaces/{workspace_id}/projects/citing` | auth | require_workspace_read | — (`?kind=&target_id=`) | Vec<Project> |
| GET | `/v1/workspaces/{workspace_id}/tasks/{task_ref}` | auth | require_workspace_read | — (`T-12`, `12` or an id) | TaskDetail (`410` when deleted) |
| GET | `/v1/tasks/{task_id}/comments` | auth | require_workspace_read | — | Vec<TaskComment>; `?limit=&cursor=` for pages (V0.12.174) |
| POST | `/v1/tasks/{task_id}/comments` | auth | require_workspace_write | SaveTaskCommentRequest | TaskComment |
| PUT | `/v1/task-comments/{comment_id}` | auth | require_workspace_write (author) | SaveTaskCommentRequest | TaskComment |
| DELETE | `/v1/task-comments/{comment_id}` | auth | require_workspace_write (author or admin) | — | — |
| GET | `/v1/tasks/{task_id}/watch` | auth | require_workspace_read | — | TaskWatch |
| PUT | `/v1/tasks/{task_id}/watch` | auth | require_workspace_read | SetTaskWatchRequest | TaskWatch |
| GET | `/v1/tasks/{task_id}/references` | auth | require_workspace_read | — | Vec<TaskReference> |
| POST | `/v1/tasks/{task_id}/references` | auth | require_workspace_write | TaskReferenceInput | TaskReference |
| DELETE | `/v1/tasks/{task_id}/references/{reference_id}` | auth | require_workspace_write | — | — |
| GET | `/v1/projects/{project_id}/milestones` | auth | require_workspace_read | — | Vec<Milestone> |
| POST | `/v1/projects/{project_id}/milestones` | auth | require_workspace_write | SaveMilestoneRequest | Milestone |
| GET | `/v1/milestones/{milestone_id}` | auth | require_workspace_read | — | Milestone |
| PUT | `/v1/milestones/{milestone_id}` | auth | require_workspace_write | SaveMilestoneRequest | Milestone |
| DELETE | `/v1/milestones/{milestone_id}` | auth | require_workspace_write | — | — |
| POST | `/v1/milestones/{milestone_id}/complete` | auth | require_workspace_write | — | Milestone (`409` unless the rule is `manual`) |
| POST | `/v1/milestones/{milestone_id}/reopen` | auth | require_workspace_write | — | Milestone |
| GET | `/v1/tasks/{task_id}/children` | auth | require_workspace_read | — | Vec<CollaborationTask> |
| GET | `/v1/tasks/{task_id}/dependencies` | auth | require_workspace_read | — | TaskDependencies |
| POST | `/v1/tasks/{task_id}/dependencies` | auth | require_workspace_write | AddTaskDependencyRequest | TaskDependency |
| DELETE | `/v1/task-dependencies/{dependency_id}` | auth | require_workspace_write | — | — |
| GET | `/v1/workspaces/{workspace_id}/task-labels` | auth | require_workspace_read | — | Vec<TaskLabel> |
| POST | `/v1/workspaces/{workspace_id}/task-labels` | auth | require_workspace_write | SaveTaskLabelRequest | TaskLabel |
| PUT | `/v1/task-labels/{label_id}` | auth | require_workspace_write | SaveTaskLabelRequest | TaskLabel |
| DELETE | `/v1/task-labels/{label_id}` | auth | require_workspace_admin | — | — |
| POST | `/v1/task-labels/{label_id}/merge` | auth | require_workspace_admin | MergeTaskLabelRequest | TaskLabel |
| PUT | `/v1/tasks/{task_id}/labels` | auth | require_workspace_write | SetTaskLabelsRequest | Vec<TaskLabelTag> |
| GET | `/v1/workspaces/{workspace_id}/workflow` | auth | require_workspace_read | — | Vec<WorkflowState> |
| POST | `/v1/workspaces/{workspace_id}/workflow/states` | auth | require_workspace_admin | SaveWorkflowStateRequest | WorkflowState |
| PUT | `/v1/workflow-states/{state_id}` | auth | require_workspace_admin | SaveWorkflowStateRequest | WorkflowState |
| DELETE | `/v1/workflow-states/{state_id}` | auth | require_workspace_admin | — (`?move_to=`) | — (`409` until tasks have a place) |
| GET | `/v1/workspaces/{workspace_id}/task-list` | auth | require_workspace_read | — (`?project_id=&milestone_id=&assignee=&priority=&status=&label=&due_before=&due_after=&overdue=&q=&sort=&limit=&offset=&view=`) | TaskPage |
| GET | `/v1/workspaces/{workspace_id}/task-views` | auth | require_workspace_read | — | Vec<TaskView> |
| POST | `/v1/workspaces/{workspace_id}/task-views` | auth | require_workspace_read | SaveTaskViewRequest | TaskView |
| PUT | `/v1/task-views/{view_id}` | auth | require_workspace_read (owner) | SaveTaskViewRequest | TaskView |
| DELETE | `/v1/task-views/{view_id}` | auth | require_workspace_read (owner) | — | — |
| PUT | `/v1/task-views/{view_id}/sharing` | auth | require_workspace_read (owner) | SetViewSharingRequest | TaskView |
| GET | `/v1/workspaces/{workspace_id}/task-board` | auth | require_workspace_read | — (the list's filters, `?column_limit=`) | TaskBoard |
| POST | `/v1/tasks/{task_id}/move` | auth | require_workspace_write | MoveTaskRequest | CollaborationTask (`409` with the current task when stale) |
| POST | `/v1/workspaces/{workspace_id}/tasks/bulk` | auth | require_workspace_write | BulkTasksRequest | BulkResult |
| GET | `/v1/workspaces/{workspace_id}/tasks/citing` | auth | require_workspace_read | `kind` (`evidence` or `memory_card`), `target_id` | Vec<FollowUpTask> (newest first) |
| GET | `/v1/workspaces/{workspace_id}/recurring-tasks` | auth | require_workspace_read | — | Vec<RecurringTask>; `?limit=&cursor=` for pages (V0.12.172) |
| POST | `/v1/workspaces/{workspace_id}/recurring-tasks` | auth | require_workspace_write | SaveRecurringTaskRequest | RecurringTask |
| GET | `/v1/recurring-tasks/{recurring_id}` | auth | require_workspace_read | — | RecurringDetail |
| PUT | `/v1/recurring-tasks/{recurring_id}` | auth | require_workspace_write | SaveRecurringTaskRequest | RecurringTask (`409` when stopped) |
| POST | `/v1/recurring-tasks/{recurring_id}/pause` | auth | require_workspace_write | — | RecurringTask |
| POST | `/v1/recurring-tasks/{recurring_id}/resume` | auth | require_workspace_write | — | RecurringTask |
| POST | `/v1/recurring-tasks/{recurring_id}/stop` | auth | require_workspace_write | — | RecurringTask |
| GET | `/v1/projects/{project_id}/updates` | auth | require_workspace_read | — (`?include=retracted`) | Vec<ProjectUpdate> |
| POST | `/v1/projects/{project_id}/updates` | auth | require_workspace_write | SaveProjectUpdateRequest | ProjectUpdate |
| GET | `/v1/projects/{project_id}/update-draft` | auth | require_workspace_read | — | ProjectUpdateDraft |
| GET | `/v1/project-updates/{update_id}` | auth | require_workspace_read | — | ProjectUpdate |
| POST | `/v1/project-updates/{update_id}/retract` | auth | require_workspace_write (author or admin) | — | ProjectUpdate |
| GET | `/v1/workspaces/{workspace_id}/tasks/export.csv` | auth | require_workspace_read | — (the list's filters) | `text/csv` |
| POST | `/v1/workspaces/{workspace_id}/tasks/import` | auth | require_workspace_write | ImportTasksRequest | CsvImportReport (`409` when refused) |
| GET | `/v1/workspaces/{workspace_id}/tasks` | auth | require_workspace_read | — (`?label=`) | Vec<CollaborationTask; `?limit=&cursor=` for pages (V0.12.174) |
| POST | `/v1/workspaces/{workspace_id}/tasks` | auth | require_workspace_write | SaveCollaborationTaskRequest | CollaborationTask |
| GET | `/v1/workspaces/{workspace_id}/saved-searches` | auth | require_workspace_read | — | Vec<SavedSearch |
| POST | `/v1/workspaces/{workspace_id}/saved-searches` | auth | require_workspace_write | SaveSearchRequest | SavedSearch |
| GET | `/v1/tasks/{task_id}` | auth | require_workspace_read | — | CollaborationTask |
| PUT | `/v1/tasks/{task_id}` | auth | require_workspace_write | SaveCollaborationTaskRequest | CollaborationTask |
| PATCH | `/v1/tasks/{task_id}` | auth | require_workspace_write | only the fields to change: any field of SaveCollaborationTaskRequest (V0.12.175) | CollaborationTask |
| DELETE | `/v1/tasks/{task_id}` | auth | require_workspace_write | — | status |
| GET | `/v1/tasks/{task_id}/checklist` | auth | require_workspace_read | — | Vec<TaskChecklistItem |
| POST | `/v1/tasks/{task_id}/checklist` | auth | require_workspace_write | CreateChecklistItemRequest | TaskChecklistItem |
| PUT | `/v1/task-checklist/{item_id}` | auth | require_workspace_write | ToggleChecklistItemRequest | TaskChecklistItem |
| DELETE | `/v1/task-checklist/{item_id}` | auth | require_workspace_write | — | status |
| DELETE | `/v1/saved-searches/{search_id}` | auth | require_workspace_write | — | status |
| PUT | `/v1/saved-searches/{search_id}/sharing` | auth | require_workspace_owner | ShareSavedSearchRequest | SavedSearch |
| PUT | `/v1/saved-searches/{search_id}/alert` | auth | require_workspace_read | SearchAlertRequest | — |
| GET | `/v1/workspaces/{workspace_id}/search-alerts` | auth | require_workspace_read | — | String[] |
| GET | `/v1/workspaces/{workspace_id}/members` | auth | require_workspace_admin | — | Vec<WorkspaceMember; `?limit=&cursor=` for pages (V0.12.165) |
| PUT | `/v1/workspaces/{workspace_id}/members` | managing | require_workspace_admin | UpsertWorkspaceMemberRequest | WorkspaceMember |
| GET | `/v1/workspaces/{workspace_id}/invitations` | auth | require_workspace_admin | — | Vec<Invitation |
| POST | `/v1/workspaces/{workspace_id}/invitations` | managing | require_workspace_admin | CreateInvitationRequest | CreatedInvitation |
| DELETE | `/v1/workspaces/{workspace_id}/members/{user_id}` | managing | require_workspace_admin | — | status |
| PUT | `/v1/comments/{comment_id}` | auth | require_workspace_write | SaveArtifactCommentRequest | ArtifactComment |
| DELETE | `/v1/comments/{comment_id}` | auth | require_workspace_write | — | status |

## Workspace settings and AI

| Method | Path | Authentication | Guards | Request body | Response |
|---|---|---|---|---|---|
| GET | `/v1/workspaces/{workspace_id}/overview` | auth | require_workspace_read | — | WorkspaceOverview |
| GET | `/v1/workspaces/{workspace_id}/metrics` | auth | require_workspace_read | — | WorkspaceMetricsResponse |
| GET | `/v1/workspaces/{workspace_id}/capabilities` | auth | require_workspace_read | — | WorkspaceCapabilities |
| GET | `/v1/workspaces/{workspace_id}/ai-providers` | auth | require_workspace_admin | — | Vec<SharedAiProviderSettings |
| PUT | `/v1/workspaces/{workspace_id}/ai-providers` | managing | require_workspace_admin | SaveAiProviderRequest | `410 Gone` since V0.9.90: models are chosen from the catalog (see the `/cairn` routes) |
| GET | `/v1/workspaces/{workspace_id}/ai-policy` | auth | require_workspace_read | — | AiPolicyResponse |
| PUT | `/v1/workspaces/{workspace_id}/ai-policy` | managing | require_workspace_admin | UpdateAiPolicyRequest | AiPolicyResponse |
| GET | `/v1/workspaces/{workspace_id}/text-recognition` | auth | require_workspace_read | — | TextRecognitionView |
| PUT | `/v1/workspaces/{workspace_id}/text-recognition` | managing | require_workspace_admin | UpdateTextRecognitionRequest | TextRecognitionView |
| GET | `/v1/workspaces/{workspace_id}/search-language` | auth | require_workspace_read | — | SearchLanguageView |
| GET | `/v1/workspaces/{workspace_id}/index-exclusions` | auth | require_workspace_read | — | IndexExclusionsView |
| PUT | `/v1/workspaces/{workspace_id}/index-exclusions` | managing | require_workspace_admin | UpdateIndexExclusionsRequest | IndexExclusionsView |
| PUT | `/v1/workspaces/{workspace_id}/search-language` | managing | require_workspace_admin | UpdateSearchLanguageRequest | SearchLanguageView |
| POST | `/v1/workspaces/{workspace_id}/ai-providers/{provider_id}/test` | auth | require_workspace_admin | — | ProviderTestResult |
| GET | `/v1/workspaces/{workspace_id}/access-policy` | auth | workspace reader | — | `shared` or `restricted` |
| GET | `/v1/workspaces/{workspace_id}/guests` | auth | workspace administrator | — | Guests (members outside the organization) with end date and whether it passed |
| PUT | `/v1/workspaces/{workspace_id}/guests/{user_id}/expiry` | session | workspace administrator | `{expires_at}` (day, RFC 3339 or null) | Sets, renews or removes a guest end date (future, within a year); audited |
| GET | `/v1/workspaces/{workspace_id}/effective-access` | auth | workspace administrator | — | Each membership with role and origin (direct, organization, provider group), policy, and system administrators who can open it without membership |
| POST | `/v1/workspaces/{workspace_id}/access-policy/preview` | auth | workspace administrator | `{policy}` | Counts and people a policy change affects; changes nothing |
| PUT | `/v1/workspaces/{workspace_id}/access-policy` | session | workspace owner | `{policy}` | Changes who joins by default; adds and removes nobody; recorded in activity and system audit |
| POST | `/v1/workspaces/{workspace_id}/transfer-ownership` | session | require_workspace_owner | TransferOwnershipRequest | status |
