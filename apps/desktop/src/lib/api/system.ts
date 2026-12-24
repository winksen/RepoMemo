// System administration, setup, the console, backups and mail.

import type { Instance } from "./auth";
import type {
  ServerSetupStatus,
  SetupCheck,
  ConsoleResponse,
  ConsoleWelcome,
  SystemAuditEvent,
  SystemJob,
  SystemLogFiles,
  SystemLogs,
  SystemOverview,
  SystemSettings,
  SystemUsage,
  SystemUser,
  BackupsOverview,
  MaintenanceStatus,
} from "../../types";
import { API_URL, SharedApiError, type ReadOnlyMode, type TokenResponse, authFetch, request, storeTokens } from "./core";

export function getSystemOverview(accessToken: string): Promise<SystemOverview> {
  return request<SystemOverview>("/v1/system/overview", {}, accessToken);
}

/** What a server says of itself for support (V0.12.185), as a file: figures and settings, no names, addresses or secrets. */
export async function getSupportBundle(accessToken: string): Promise<Blob> {
  const bundle = await request<Record<string, unknown>>("/v1/system/support-bundle", {}, accessToken);
  return new Blob([JSON.stringify(bundle, null, 2)], { type: "application/json" });
}

/** A statement of the database that was slow today (V0.12.189), without the values it ran with. */
export interface SlowStatement { sql: string; count: number; total_ms: number; longest_ms: number; plan: string[] }

export function getSlowStatements(accessToken: string): Promise<SlowStatement[]> {
  return request<SlowStatement[]>("/v1/system/slow-statements", {}, accessToken);
}

export function getSystemUsage(accessToken: string, days: number): Promise<SystemUsage> {
  return request<SystemUsage>(`/v1/system/usage?days=${days}`, {}, accessToken);
}

export function listSystemUsers(accessToken: string): Promise<SystemUser[]> {
  return request<SystemUser[]>("/v1/system/users", {}, accessToken);
}

/** The end of the address of an account made for a program (V0.12.179); `SERVICE_ADDRESS_SUFFIX` on the server. */
export const isProgram = (user: { email: string }) => user.email.endsWith("@service.invalid");

/** Makes an account for a program, or another token for one (`userId`). The token itself is in the answer once. */
export function createProgramToken(accessToken: string, token: { name: string; scope: string; expires_in_days: number }, userId?: string): Promise<{ user: { display_name: string; email: string }; secret: string }> {
  const path = userId ? `/v1/system/service-accounts/${encodeURIComponent(userId)}/tokens` : "/v1/system/service-accounts";
  return request(path, { method: "POST", body: JSON.stringify(token) }, accessToken);
}

export function setAppAdmin(accessToken: string, userId: string, enabled: boolean): Promise<void> {
  return request<void>(`/v1/system/users/${encodeURIComponent(userId)}/app-admin`, {
    method: "PUT",
    body: JSON.stringify({ enabled }),
  }, accessToken);
}

export function setSystemAdmin(accessToken: string, userId: string, enabled: boolean): Promise<void> {
  return request<void>(`/v1/system/users/${encodeURIComponent(userId)}/system-admin`, {
    method: "PUT",
    body: JSON.stringify({ enabled }),
  }, accessToken);
}

export function endSystemUserSessions(accessToken: string, userId: string): Promise<void> {
  return request<void>(`/v1/system/users/${encodeURIComponent(userId)}/sessions/end`, { method: "POST" }, accessToken);
}

export function unlockSystemUser(accessToken: string, userId: string): Promise<{ cleared: number }> {
  return request<{ cleared: number }>(`/v1/system/users/${encodeURIComponent(userId)}/unlock`, { method: "POST" }, accessToken);
}

export function deactivateSystemUser(accessToken: string, userId: string): Promise<{ personal_tokens_revoked: number; invitations_withdrawn: number }> {
  return request<{ personal_tokens_revoked: number; invitations_withdrawn: number }>(`/v1/system/users/${encodeURIComponent(userId)}/deactivate`, { method: "POST" }, accessToken);
}

export function anonymizeSystemUser(accessToken: string, userId: string, confirm: string): Promise<{ memberships_removed: number; notices_removed: number; conversations_removed: number; summaries_rewritten: number }> {
  return request<{ memberships_removed: number; notices_removed: number; conversations_removed: number; summaries_rewritten: number }>(`/v1/system/users/${encodeURIComponent(userId)}/anonymize`, { method: "POST", body: JSON.stringify({ confirm }) }, accessToken);
}

export function reactivateSystemUser(accessToken: string, userId: string): Promise<void> {
  return request<void>(`/v1/system/users/${encodeURIComponent(userId)}/reactivate`, { method: "POST" }, accessToken);
}

export function saveInstance(accessToken: string, instance: Instance): Promise<Instance> {
  return request<Instance>("/v1/system/instance", { method: "PUT", body: JSON.stringify(instance) }, accessToken);
}

export function getSystemSettings(accessToken: string): Promise<SystemSettings> {
  return request<SystemSettings>("/v1/system/settings", {}, accessToken);
}

export function saveSystemSettings(accessToken: string, values: Record<string, boolean | number | string>): Promise<SystemSettings> {
  return request<SystemSettings>("/v1/system/settings", {
    method: "PUT",
    body: JSON.stringify({ values }),
  }, accessToken);
}

export function resetSystemSetting(accessToken: string, key: string): Promise<SystemSettings> {
  return request<SystemSettings>(`/v1/system/settings/${encodeURIComponent(key)}`, { method: "DELETE" }, accessToken);
}

export function getSystemLogs(accessToken: string, filters: { level?: string; category?: string; workspace?: string; day?: string; q?: string; limit?: number }): Promise<SystemLogs> {
  const params = new URLSearchParams();
  if (filters.level) params.set("level", filters.level);
  if (filters.category) params.set("category", filters.category);
  if (filters.workspace) params.set("workspace", filters.workspace);
  if (filters.day) params.set("day", filters.day);
  if (filters.q) params.set("q", filters.q);
  params.set("limit", String(filters.limit ?? 300));
  return request<SystemLogs>(`/v1/system/logs?${params.toString()}`, {}, accessToken);
}

export function getSystemLogFiles(accessToken: string): Promise<SystemLogFiles> {
  return request<SystemLogFiles>("/v1/system/logs/files", {}, accessToken);
}

/** A day's log file (JSON lines), fetched with the user's session. */
export async function downloadSystemLogFile(accessToken: string, day: string): Promise<Blob> {
  const response = await authFetch(`${API_URL}/v1/system/logs/files/${encodeURIComponent(day)}`, {
    headers: { Authorization: `Bearer ${accessToken}` },
  });
  if (!response.ok) {
    const payload = await response.json().catch(() => null) as { error?: { message?: string } } | null;
    throw new SharedApiError(response.status, payload?.error?.message ?? `The shared API returned ${response.status}.`);
  }
  return response.blob();
}

/** Where the hash chain of the audit trail stands (V0.11.38). */
export interface AuditVerification {
  checked: number;
  /** The newest hash: keep it elsewhere to notice if the newest events are removed. */
  head: string | null;
  first_break: { id: string; created_at: string; reason: "changed" | "missing_before" | "unsealed" } | null;
}

export function verifySystemAuditChain(accessToken: string): Promise<AuditVerification> {
  return request<AuditVerification>("/v1/system/audit/verify", {}, accessToken);
}

/** The audit trail of a date range as a file (full system administrators). The download is itself audited. */
export async function downloadSystemAuditExport(accessToken: string, input: {
  format: "jsonl" | "csv";
  /** A day such as 2026-10-01; empty for the start of the trail. */
  from?: string;
  /** The last day to include; empty for now. */
  to?: string;
  /** Only the provider, linking, sign-in, enforcement and group-mapping events. */
  identityOnly?: boolean;
}): Promise<{ blob: Blob; filename: string; count: number }> {
  const query = new URLSearchParams({ format: input.format });
  if (input.from) query.set("from", input.from);
  if (input.to) query.set("to", input.to);
  if (input.identityOnly) query.set("scope", "identity");
  const response = await authFetch(`${API_URL}/v1/system/audit/export?${query}`, {
    headers: { Authorization: `Bearer ${accessToken}` },
  });
  if (!response.ok) {
    const payload = await response.json().catch(() => null) as { error?: { message?: string } } | null;
    throw new SharedApiError(response.status, payload?.error?.message ?? `The shared API returned ${response.status}.`);
  }
  const named = /filename="([^"]+)"/.exec(response.headers.get("Content-Disposition") ?? "");
  return {
    blob: await response.blob(),
    filename: named?.[1] ?? `repomemo-audit.${input.format}`,
    count: Number(response.headers.get("X-Total-Count") ?? 0),
  };
}

export function listSystemAuditEvents(accessToken: string): Promise<SystemAuditEvent[]> {
  return request<SystemAuditEvent[]>("/v1/system/audit?limit=200", {}, accessToken);
}

export function listSystemJobs(accessToken: string, status?: string): Promise<SystemJob[]> {
  const query = status ? `?status=${encodeURIComponent(status)}&limit=100` : "?limit=100";
  return request<SystemJob[]>(`/v1/system/jobs${query}`, {}, accessToken);
}

export async function listSystemJobsPage(accessToken: string, status: string | undefined, cursor: string | null, limit = 24): Promise<{ items: SystemJob[]; total: number; nextCursor: string | null }> {
  const params = new URLSearchParams({ limit: String(limit) });
  if (status) params.set("status", status);
  if (cursor) params.set("cursor", cursor);
  const response = await authFetch(`${API_URL}/v1/system/jobs?${params}`, { headers: { Accept: "application/json", Authorization: `Bearer ${accessToken}` } });
  if (!response.ok) {
    const payload = await response.json().catch(() => null) as { error?: { message?: string } } | null;
    throw new SharedApiError(response.status, payload?.error?.message ?? `The shared API returned ${response.status}.`);
  }
  const items = await response.json() as SystemJob[];
  const total = Number(response.headers.get("X-Total-Count"));
  return { items, total: Number.isFinite(total) ? total : items.length, nextCursor: response.headers.get("X-Next-Cursor") };
}

/** Runs a failed indexing job again; the answer is the new job. */
export function retrySystemJob(accessToken: string, jobId: string): Promise<unknown> {
  return request(`/v1/system/jobs/${encodeURIComponent(jobId)}/retry`, { method: "POST" }, accessToken);
}

export function getSystemMaintenance(accessToken: string): Promise<MaintenanceStatus> {
  return request<MaintenanceStatus>("/v1/system/maintenance", {}, accessToken);
}

/** Read-only mode: `null` turns it off. */
export function setReadOnlyMode(accessToken: string, mode: ReadOnlyMode | null): Promise<{ read_only: ReadOnlyMode | null }> {
  return request<{ read_only: ReadOnlyMode | null }>("/v1/system/read-only", { method: "PUT", body: JSON.stringify({ on: mode !== null, ...mode }) }, accessToken);
}

export function runSystemMaintenance(accessToken: string): Promise<MaintenanceStatus> {
  return request<MaintenanceStatus>("/v1/system/maintenance/run", { method: "POST" }, accessToken);
}

/** What the mail page of System › Settings needs to save. `password`: absent keeps it, `""` removes it. */
export interface MailSettingsInput {
  enabled: boolean;
  host: string;
  port: number;
  security: string;
  username: string;
  password?: string;
  from_address: string;
  from_name: string;
}

export function getSystemMail(accessToken: string): Promise<import("../../types").MailOverview> {
  return request<import("../../types").MailOverview>("/v1/system/mail", {}, accessToken);
}

export function saveSystemMail(accessToken: string, input: MailSettingsInput): Promise<import("../../types").MailOverview> {
  return request<import("../../types").MailOverview>("/v1/system/mail", { method: "PUT", body: JSON.stringify(input) }, accessToken);
}

/** Queues a test message (to the caller when `to` is absent) and answers at once with its outbox entry. */
export function sendSystemTestMail(accessToken: string, to?: string): Promise<import("../../types").MailOutboxEntry> {
  return request<import("../../types").MailOutboxEntry>("/v1/system/mail/test", { method: "POST", body: JSON.stringify(to ? { to } : {}) }, accessToken);
}

export function getSystemBackups(accessToken: string): Promise<BackupsOverview> {
  return request<BackupsOverview>("/v1/system/backups", {}, accessToken);
}

export function createSystemBackup(accessToken: string): Promise<BackupsOverview> {
  return request<BackupsOverview>("/v1/system/backups", { method: "POST", body: JSON.stringify({}) }, accessToken);
}

/** Copies the backups that have no checked second copy yet. */
export function copySystemBackups(accessToken: string): Promise<BackupsOverview> {
  return request<BackupsOverview>("/v1/system/backups/copy", { method: "POST", body: JSON.stringify({}) }, accessToken);
}

export function deleteSystemBackup(accessToken: string, name: string): Promise<void> {
  return request<void>(`/v1/system/backups/${encodeURIComponent(name)}`, { method: "DELETE" }, accessToken);
}

/** Seals a backup made with REPOMEMO_BACKUP_KEY_PREVIOUS again with the current key (V0.3.24). */
export function resealSystemBackup(accessToken: string, name: string): Promise<BackupsOverview> {
  return request<BackupsOverview>(`/v1/system/backups/${encodeURIComponent(name)}/reseal`, { method: "POST", body: JSON.stringify({}) }, accessToken);
}

/** Restores a backup as a new environment; a PostgreSQL one goes into the empty database at `databaseUrl`. */
export function restoreSystemBackup(accessToken: string, name: string, environment: string, databaseUrl?: string): Promise<BackupsOverview> {
  return request<BackupsOverview>(`/v1/system/backups/${encodeURIComponent(name)}/restore`, {
    method: "POST",
    body: JSON.stringify({ environment, database_url: databaseUrl }),
  }, accessToken);
}

/** What the admin console shows when it opens: logo, greeting and the commands, for help and completion. */
export function getConsoleWelcome(accessToken: string): Promise<ConsoleWelcome> {
  return request<ConsoleWelcome>("/v1/system/console", {}, accessToken);
}

/** Runs one admin console line, such as `jobs list --status failed`. */
export function runConsoleCommand(accessToken: string, command: string): Promise<ConsoleResponse> {
  return request<ConsoleResponse>("/v1/system/console", {
    method: "POST",
    body: JSON.stringify({ command }),
  }, accessToken);
}

// Profile pictures. <img> cannot send the bearer token, so pictures are fetched
// and shown through object URLs, remembered per user until the session ends.
export { avatarCache } from "./avatarCache";

/** Public: whether this server still has to be set up. */
export function getServerSetup(): Promise<ServerSetupStatus> {
  return request<ServerSetupStatus>("/v1/setup");
}

/** Public, new server only: checks the one-time setup code from the server console. */
export function verifySetupCode(code: string): Promise<void> {
  return request<void>("/v1/setup/verify-code", { method: "POST", body: JSON.stringify({ code }) });
}

/** Public, new server only: creates the first system administrator and signs them in. */
export async function createSetupAdmin(input: { code: string; email: string; displayName: string; password: string }): Promise<TokenResponse> {
  const response = await request<TokenResponse>("/v1/setup/admin", {
    method: "POST",
    body: JSON.stringify({ code: input.code, email: input.email, display_name: input.displayName, password: input.password }),
  });
  storeTokens(response);
  return response;
}

export function getSetupChecks(accessToken: string): Promise<SetupCheck[]> {
  return request<SetupCheck[]>("/v1/setup/checks", {}, accessToken);
}

/** Completes the setup for good. */
export function completeServerSetup(accessToken: string): Promise<ServerSetupStatus> {
  return request<ServerSetupStatus>("/v1/setup/complete", { method: "POST" }, accessToken);
}

// Platform: which environment folder the server is attached to

export interface PlatformStatus {
  attached: boolean;
  environment: string | null;
  /** The only folder environments may live in, such as "workspace-data". */
  folder: string;
  /** The environment every start attaches (`REPOMEMO_SERVER_DATA_DIR`). Null: the
   *  environment chosen in the web app is remembered and attached again at startup. */
  pinned_environment: string | null;
  /** The step of the database update an environment being attached waits for. */
  progress?: string | null;
}

export interface EnvironmentEntry {
  name: string;
  status: "valid" | "empty" | "invalid";
  detail: string;
}

/** Public: whether the server has an environment attached. */
export function getPlatformStatus(): Promise<PlatformStatus> {
  return request<PlatformStatus>("/v1/platform");
}

/** The folders of the environments directory with their verification; the code proves access to the server console. */
export function listEnvironments(code: string): Promise<EnvironmentEntry[]> {
  return request<EnvironmentEntry[]>("/v1/platform/environments/list", { method: "POST", body: JSON.stringify({ code }) });
}

/** Creates an environment; `databaseUrl` keeps its data in that PostgreSQL database instead of a SQLite file in the folder. */
export function createEnvironment(code: string, name: string, databaseUrl?: string): Promise<PlatformStatus> {
  return request<PlatformStatus>("/v1/platform/environments/create", { method: "POST", body: JSON.stringify({ code, name, database_url: databaseUrl }) });
}

/** Connects to a PostgreSQL database and says what it lacks for a new environment; changes nothing. */
export function testEnvironmentDatabase(code: string, databaseUrl: string): Promise<{ database: string; missing: string[] }> {
  return request<{ database: string; missing: string[] }>("/v1/platform/environments/database", { method: "POST", body: JSON.stringify({ code, database_url: databaseUrl }) });
}

export function attachEnvironment(code: string, name: string): Promise<PlatformStatus> {
  return request<PlatformStatus>("/v1/platform/environments/attach", { method: "POST", body: JSON.stringify({ code, name }) });
}

/** System administrators: ends every session and detaches the environment; the server then waits for one to be chosen. */
export async function detachEnvironment(accessToken: string): Promise<void> {
  await request<void>("/v1/system/environment/detach", { method: "POST" }, accessToken);
}

// Invitations, password reset links and personal access tokens
