// Workspaces: creation, settings, overview, members, activity, health, review queue and AI providers.

import type {
  AiMinRole,
  AiPolicy,
  Connection,
  DecisionEntry,
  DecisionRecord,
  GlossaryTerm,
  KnowledgeMap,
  HealthAction,
  HealthActionResult,
  WorkspaceHealth,
  ProviderTestResult,
  SharedAiProviderSettings,
  SharedUser,
  WorkspaceMember,
  WorkspaceRole,
  WorkspaceActivityEvent,
  WorkspaceActivityCalendar,
  WorkspaceCapabilities,
  SharedWorkspace,
  TemplateDetail,
  TemplateSummary,
  WorkspaceTemplateView,
  WorkspaceOverview,
  WorkspaceMetrics,
} from "../../types";
import { API_URL, SharedApiError, authFetch, request } from "./core";

export function listSharedWorkspaces(accessToken: string): Promise<SharedWorkspace[]> {
  return request<SharedWorkspace[]>("/v1/workspaces", {}, accessToken);
}

/** Creates a workspace. With a template id the workspace starts with that template and its folders (`general` and no id start with none). */
export function createSharedWorkspace(
  accessToken: string,
  organizationId: string,
  name: string,
  templateId?: string,
  restricted = false,
): Promise<SharedWorkspace> {
  return request<SharedWorkspace>("/v1/workspaces", {
    method: "POST",
    body: JSON.stringify({ organization_id: organizationId, name, ...(templateId ? { template_id: templateId } : {}), ...(restricted ? { access_policy: "restricted" } : {}) }),
  }, accessToken);
}

/** The templates this server offers, `general` first. */
export function listSharedTemplates(accessToken: string): Promise<TemplateSummary[]> {
  return request<TemplateSummary[]>("/v1/templates", {}, accessToken);
}

/** The template the workspace uses and where it came from. */
export function getSharedWorkspaceTemplate(accessToken: string, workspaceId: string): Promise<WorkspaceTemplateView> {
  return request<WorkspaceTemplateView>(`/v1/workspaces/${workspaceId}/template`, {}, accessToken);
}

/** A template of the catalogue as a person looks at it before choosing it. */
export function getSharedTemplate(accessToken: string, templateId: string): Promise<TemplateDetail> {
  return request<TemplateDetail>(`/v1/templates/${encodeURIComponent(templateId)}`, {}, accessToken);
}

/**
 * Chooses the workspace's template (`null` for the default). `overrides` are the adjustments saved on it
 * (`landing`, `more`, `suggestions`): left out they stay, an empty object clears them. Administrators and owners only.
 */
export function saveSharedWorkspaceTemplate(accessToken: string, workspaceId: string, templateId: string | null, overrides?: Record<string, unknown>): Promise<WorkspaceTemplateView> {
  return request<WorkspaceTemplateView>(`/v1/workspaces/${workspaceId}/template`, {
    method: "PUT",
    body: JSON.stringify({ template_id: templateId, ...(overrides === undefined ? {} : { overrides }) }),
  }, accessToken);
}

/**
 * The workspace's setup as a template file (V0.2.191): the template in force with its adjustments, under the id and
 * name given, ready for the folder an operator names in REPOMEMO_TEMPLATES_DIR. Nothing of the workspace's content is
 * in it. Administrators and owners only.
 */
export async function downloadSharedWorkspaceTemplateFile(accessToken: string, workspaceId: string, input: { id: string; name: string }): Promise<{ blob: Blob; filename: string }> {
  const query = new URLSearchParams({ id: input.id, name: input.name });
  const response = await authFetch(`${API_URL}/v1/workspaces/${workspaceId}/template/file?${query}`, {
    headers: { Authorization: `Bearer ${accessToken}` },
  });
  if (!response.ok) {
    const payload = await response.json().catch(() => null) as { error?: { message?: string } } | null;
    throw new SharedApiError(response.status, payload?.error?.message ?? `The shared API returned ${response.status}.`);
  }
  const named = /filename="([^"]+)"/.exec(response.headers.get("Content-Disposition") ?? "");
  return { blob: await response.blob(), filename: named?.[1] ?? `${input.id}.json` };
}

export function updateSharedWorkspace(accessToken: string, workspaceId: string, name: string) {
  return request<SharedWorkspace["workspace"]>(`/v1/workspaces/${workspaceId}`, {
    method: "PUT",
    body: JSON.stringify({ name }),
  }, accessToken);
}

/** Chooses the workspace's icon (`null` for the default). Administrators and owners only. */
export function saveSharedWorkspaceIcon(accessToken: string, workspaceId: string, icon: string | null) {
  return request<{ icon: string | null }>(`/v1/workspaces/${workspaceId}/icon`, {
    method: "PUT",
    body: JSON.stringify({ icon }),
  }, accessToken);
}

/** Chooses the workspace's main colour (`null` for the default). Administrators and owners only. */
export function saveSharedWorkspaceColor(accessToken: string, workspaceId: string, color: string | null) {
  return request<{ color: string | null }>(`/v1/workspaces/${workspaceId}/color`, {
    method: "PUT",
    body: JSON.stringify({ color }),
  }, accessToken);
}

/** Archives a workspace or restores it (owner only). */
export function setSharedWorkspaceArchived(accessToken: string, workspaceId: string, archived: boolean) {
  return request<{ archived_at: string | null }>(`/v1/workspaces/${workspaceId}/archive`, {
    method: "PUT",
    body: JSON.stringify({ archived }),
  }, accessToken);
}

/** Removes everything stored in a workspace and keeps the workspace (owner only). */
export function cleanUpSharedWorkspace(accessToken: string, workspaceId: string, confirmName: string): Promise<void> {
  return request<void>(`/v1/workspaces/${workspaceId}/cleanup`, {
    method: "POST",
    body: JSON.stringify({ confirm_name: confirmName }),
  }, accessToken);
}

export function deleteSharedWorkspace(accessToken: string, workspaceId: string): Promise<void> {
  return request<void>(`/v1/workspaces/${workspaceId}`, { method: "DELETE" }, accessToken);
}

export function getSharedWorkspaceOverview(accessToken: string, workspaceId: string): Promise<WorkspaceOverview> {
  return request<WorkspaceOverview>(`/v1/workspaces/${workspaceId}/overview`, {}, accessToken);
}

/** What names a workspace's template on its card; absent for General. */
export interface DashboardTemplate {
  id: string;
  name: string;
  /** The one figure the template puts on the card (a pulse card and its count), when it names one. */
  headline: { card: string; value: number } | null;
}

/** The dashboard's figures for every workspace the person can open. */
export interface DashboardWorkspaceFigures {
  workspace_id: string;
  artifact_count: number;
  /** Tasks that are open or in progress. */
  active_task_count: number;
  memory_card_count: number;
  /** The size in bytes of the files stored. */
  artifact_bytes: number;
  /** Files stored per UTC day over the last 60 days; a day with none is left out. */
  evidence_by_day: Array<{ day: string; count: number; bytes: number }>;
  template: DashboardTemplate | null;
  /** How the files and tasks divide; a server before V0.14.172 does not send it. */
  breakdown?: DashboardBreakdown;
}

export interface DashboardBreakdown {
  files_by_type: Record<string, number>;
  /** Code files by language. */
  code_by_language: Record<string, number>;
  /** A file nobody marked is `active`. */
  files_by_review: Record<string, number>;
  /** Open and in-progress tasks. */
  tasks_by_priority: Record<string, number>;
  /** Files whose text is indexed, out of all that `files_by_review` counts. */
  indexed_files: number;
  overdue_tasks: number;
  blocked_tasks: number;
  /** Completed in the last 30 days. */
  done_tasks: number;
}

/** The figures of an organization's Overview tab. */
export function getSharedOrganizationOverview(accessToken: string, organizationId: string): Promise<import("../../types").OrganizationOverview> {
  return request<import("../../types").OrganizationOverview>(`/v1/organizations/${organizationId}/overview`, {}, accessToken);
}

export function getSharedDashboard(accessToken: string): Promise<{ workspaces: DashboardWorkspaceFigures[] }> {
  return request<{ workspaces: DashboardWorkspaceFigures[] }>("/v1/dashboard", {}, accessToken);
}

export function getSharedWorkspaceMetrics(accessToken: string, workspaceId: string): Promise<WorkspaceMetrics> {
  return request<WorkspaceMetrics>(`/v1/workspaces/${workspaceId}/metrics`, {}, accessToken);
}

export function getSharedWorkspaceCapabilities(accessToken: string, workspaceId: string): Promise<WorkspaceCapabilities> {
  return request<WorkspaceCapabilities>(`/v1/workspaces/${workspaceId}/capabilities`, {}, accessToken);
}

export function getSharedKnowledgeMap(accessToken: string, workspaceId: string): Promise<KnowledgeMap> {
  return request<KnowledgeMap>(`/v1/workspaces/${workspaceId}/knowledge-map`, {}, accessToken);
}

/** What a file, card, task, project or folder is connected to (V0.11.293). */
export function getSharedConnections(accessToken: string, workspaceId: string, kind: string, id: string): Promise<Connection[]> {
  return request<Connection[]>(`/v1/workspaces/${workspaceId}/connections?${new URLSearchParams({ kind, id })}`, {}, accessToken);
}

/** The workspace's glossary, proposed terms included (V0.11.301). */
export function getSharedGlossary(accessToken: string, workspaceId: string): Promise<GlossaryTerm[]> {
  return request<GlossaryTerm[]>(`/v1/workspaces/${workspaceId}/glossary`, {}, accessToken);
}

export interface GlossaryTermInput { term: string; synonyms: string[]; definition: string }

/** Adds a term; it is approved at once. */
export function createSharedGlossaryTerm(accessToken: string, workspaceId: string, input: GlossaryTermInput): Promise<GlossaryTerm> {
  return request<GlossaryTerm>(`/v1/workspaces/${workspaceId}/glossary`, { method: "POST", body: JSON.stringify(input) }, accessToken);
}

export function updateSharedGlossaryTerm(accessToken: string, workspaceId: string, termId: string, input: GlossaryTermInput): Promise<GlossaryTerm> {
  return request<GlossaryTerm>(`/v1/workspaces/${workspaceId}/glossary/${termId}`, { method: "PATCH", body: JSON.stringify(input) }, accessToken);
}

export function approveSharedGlossaryTerm(accessToken: string, workspaceId: string, termId: string): Promise<GlossaryTerm> {
  return request<GlossaryTerm>(`/v1/workspaces/${workspaceId}/glossary/${termId}/approve`, { method: "POST", body: "{}" }, accessToken);
}

export function deleteSharedGlossaryTerm(accessToken: string, workspaceId: string, termId: string): Promise<void> {
  return request<void>(`/v1/workspaces/${workspaceId}/glossary/${termId}`, { method: "DELETE" }, accessToken);
}

/** Proposes terms from the brief's vocabulary and from cards titled like a name; answers with the glossary. */
export function suggestSharedGlossary(accessToken: string, workspaceId: string): Promise<GlossaryTerm[]> {
  return request<GlossaryTerm[]>(`/v1/workspaces/${workspaceId}/glossary/suggest`, { method: "POST", body: "{}" }, accessToken);
}

/** The decisions of a workspace, each with its status, date, deciders and what it replaced (V0.11.297). */
export function getSharedDecisions(accessToken: string, workspaceId: string): Promise<DecisionEntry[]> {
  return request<DecisionEntry[]>(`/v1/workspaces/${workspaceId}/decisions`, {}, accessToken);
}

/** What a file says as a decision, if it holds a record. */
export function getSharedArtifactDecision(accessToken: string, artifactId: string): Promise<DecisionRecord | null> {
  return request<DecisionRecord | null>(`/v1/artifacts/${artifactId}/decision`, {}, accessToken);
}

/** A writer sets a file's decision record. Marking it superseded names the decision that replaces it. */
export function setSharedArtifactDecision(accessToken: string, artifactId: string, body: { status: string; decided_on: string | null; deciders: string[]; superseded_by_artifact_id?: string | null }): Promise<DecisionRecord> {
  return request<DecisionRecord>(`/v1/artifacts/${artifactId}/decision`, { method: "PUT", body: JSON.stringify(body) }, accessToken);
}

/** The words of a typed link: how one thing relates to another (V0.11.296). */
export const TYPED_RELATIONS = [
  { value: "supersedes", label: "Replaces" },
  { value: "amends", label: "Amends" },
  { value: "depends_on", label: "Depends on" },
  { value: "implements", label: "Implements" },
  { value: "decides", label: "Decides" },
  { value: "contradicts", label: "Contradicts" },
  { value: "see_also", label: "See also" },
] as const;

export interface TypedLinkEnds { from_kind: string; from_id: string; to_kind: string; to_id: string; relation: string }

/** States a typed link; answers with the source's connections. */
export function addSharedTypedLink(accessToken: string, workspaceId: string, ends: TypedLinkEnds): Promise<Connection[]> {
  return request<Connection[]>(`/v1/workspaces/${workspaceId}/typed-links`, { method: "POST", body: JSON.stringify(ends) }, accessToken);
}

/** Takes a typed link away; answers with the source's connections. */
export function removeSharedTypedLink(accessToken: string, workspaceId: string, ends: TypedLinkEnds): Promise<Connection[]> {
  return request<Connection[]>(`/v1/workspaces/${workspaceId}/typed-links?${new URLSearchParams({ ...ends })}`, { method: "DELETE" }, accessToken);
}

/** What waits for a person in the workspace: files to review, stale memory cards and open health findings. */
export function getSharedReviewQueue(accessToken: string, workspaceId: string): Promise<import("../../types").ReviewQueue> {
  return request<import("../../types").ReviewQueue>(`/v1/workspaces/${workspaceId}/review`, {}, accessToken);
}

/** Hides an item of the review queue from the person's list until a time, when it comes back (V0.3.10). */
export async function snoozeSharedReviewItem(accessToken: string, workspaceId: string, item: { kind: import("../../types").ReviewItemKind; id: string }, until: string): Promise<void> {
  await request<void>(`/v1/workspaces/${workspaceId}/review/snoozes`, { method: "PUT", body: JSON.stringify({ kind: item.kind, id: item.id, until }) }, accessToken);
}

/** Brings a snoozed item back to the person's list now. */
export async function bringBackSharedReviewItem(accessToken: string, workspaceId: string, item: { kind: import("../../types").ReviewItemKind; id: string }): Promise<void> {
  await request<void>(`/v1/workspaces/${workspaceId}/review/snoozes?kind=${encodeURIComponent(item.kind)}&id=${encodeURIComponent(item.id)}`, { method: "DELETE" }, accessToken);
}

export function getSharedWorkspaceHealth(accessToken: string, workspaceId: string): Promise<WorkspaceHealth> {
  return request<WorkspaceHealth>(`/v1/workspaces/${workspaceId}/health`, {}, accessToken);
}

/** Workspace administrators only. `keepArtifactId` picks the file kept by `supersede`. */
export function applySharedHealthAction(accessToken: string, workspaceId: string, fingerprint: string, action: HealthAction, keepArtifactId?: string): Promise<HealthActionResult> {
  return request<HealthActionResult>(`/v1/workspaces/${workspaceId}/health/actions`, {
    method: "POST",
    body: JSON.stringify({ fingerprint, action, keep_artifact_id: keepArtifactId ?? null }),
  }, accessToken);
}

export function listSharedWorkspaceAiProviders(accessToken: string, workspaceId: string): Promise<SharedAiProviderSettings[]> {
  return request<SharedAiProviderSettings[]>(`/v1/workspaces/${workspaceId}/ai-providers`, {}, accessToken);
}

export function saveSharedWorkspaceAiProvider(accessToken: string, workspaceId: string, input: {
  id?: string;
  providerType: "ollama" | "openrouter" | "openai_compatible";
  name: string;
  baseUrl?: string;
  model: string;
  apiKey?: string;
  enabled: boolean;
  cloudContentAcknowledged: boolean;
  purpose: "text" | "vision" | "embedding";
  toolMode?: "native" | "json" | "none";
  contextTokens?: number;
  cairnMode?: "jobs" | "agent";
}): Promise<SharedAiProviderSettings> {
  return request<SharedAiProviderSettings>(`/v1/workspaces/${workspaceId}/ai-providers`, {
    method: "PUT",
    body: JSON.stringify({
      id: input.id ?? null,
      provider_type: input.providerType,
      name: input.name,
      base_url: input.baseUrl || null,
      model: input.model,
      api_key: input.apiKey || null,
      enabled: input.enabled,
      cloud_content_acknowledged: input.cloudContentAcknowledged,
      purpose: input.purpose,
      tool_mode: input.toolMode ?? null,
      context_tokens: input.contextTokens ?? null,
      cairn_mode: input.cairnMode ?? null,
    }),
  }, accessToken);
}

export function getSharedAiPolicy(accessToken: string, workspaceId: string): Promise<AiPolicy> {
  return request<AiPolicy>(`/v1/workspaces/${workspaceId}/ai-policy`, {}, accessToken);
}

export function saveSharedAiPolicy(accessToken: string, workspaceId: string, minRole: AiMinRole): Promise<AiPolicy> {
  return request<AiPolicy>(`/v1/workspaces/${workspaceId}/ai-policy`, {
    method: "PUT",
    body: JSON.stringify({ min_role: minRole }),
  }, accessToken);
}

/** The languages this server reads scans in, and those the workspace chose. */
export interface TextRecognition { available: string[]; languages: string[] }

export function getTextRecognition(accessToken: string, workspaceId: string): Promise<TextRecognition> {
  return request<TextRecognition>(`/v1/workspaces/${workspaceId}/text-recognition`, {}, accessToken);
}

export function saveTextRecognition(accessToken: string, workspaceId: string, languages: string[]): Promise<TextRecognition> {
  return request<TextRecognition>(`/v1/workspaces/${workspaceId}/text-recognition`, { method: "PUT", body: JSON.stringify({ languages }) }, accessToken);
}

/** The language a workspace writes in, and those whose word endings are known. */
export interface IndexExclusions { patterns: string[]; changed: number }

export function getIndexExclusions(accessToken: string, workspaceId: string): Promise<IndexExclusions> {
  return request<IndexExclusions>(`/v1/workspaces/${workspaceId}/index-exclusions`, {}, accessToken);
}

export function saveIndexExclusions(accessToken: string, workspaceId: string, patterns: string[]): Promise<IndexExclusions> {
  return request<IndexExclusions>(`/v1/workspaces/${workspaceId}/index-exclusions`, { method: "PUT", body: JSON.stringify({ patterns }) }, accessToken);
}

export interface SearchLanguage { available: string[]; language: string }

export function getSearchLanguage(accessToken: string, workspaceId: string): Promise<SearchLanguage> {
  return request<SearchLanguage>(`/v1/workspaces/${workspaceId}/search-language`, {}, accessToken);
}

export function saveSearchLanguage(accessToken: string, workspaceId: string, language: string): Promise<SearchLanguage> {
  return request<SearchLanguage>(`/v1/workspaces/${workspaceId}/search-language`, { method: "PUT", body: JSON.stringify({ language }) }, accessToken);
}

export function testSharedWorkspaceAiProvider(accessToken: string, workspaceId: string, providerId: string): Promise<ProviderTestResult> {
  return request<ProviderTestResult>(`/v1/workspaces/${workspaceId}/ai-providers/${providerId}/test`, {
    method: "POST",
  }, accessToken);
}

export function listSharedWorkspaceActivity(accessToken: string, workspaceId: string): Promise<WorkspaceActivityEvent[]> {
  return request<WorkspaceActivityEvent[]>(`/v1/workspaces/${workspaceId}/activity`, {}, accessToken);
}

export function getSharedWorkspaceActivityCalendar(accessToken: string, workspaceId: string): Promise<WorkspaceActivityCalendar> {
  return request<WorkspaceActivityCalendar>(`/v1/workspaces/${workspaceId}/activity/calendar`, {}, accessToken);
}

/** Members of the workspace a comment can mention that match what was typed after the `@` (people who can comment only). */
export function listSharedMentionSuggestions(accessToken: string, workspaceId: string, typed: string): Promise<SharedUser[]> {
  return request<SharedUser[]>(`/v1/workspaces/${workspaceId}/mention-suggestions?q=${encodeURIComponent(typed)}`, {}, accessToken);
}

export function listSharedWorkspaceMembers(accessToken: string, workspaceId: string): Promise<WorkspaceMember[]> {
  return request<WorkspaceMember[]>(`/v1/workspaces/${workspaceId}/members`, {}, accessToken);
}

export function upsertSharedWorkspaceMember(
  accessToken: string,
  workspaceId: string,
  input: { email: string; role: WorkspaceRole },
): Promise<WorkspaceMember> {
  return request<WorkspaceMember>(`/v1/workspaces/${workspaceId}/members`, {
    method: "PUT",
    body: JSON.stringify(input),
  }, accessToken);
}

export function removeSharedWorkspaceMember(accessToken: string, workspaceId: string, userId: string): Promise<void> {
  return request<void>(`/v1/workspaces/${workspaceId}/members/${userId}`, { method: "DELETE" }, accessToken);
}

/** Hands a workspace to another member (owners only). */
export function transferSharedWorkspaceOwnership(accessToken: string, workspaceId: string, userId: string): Promise<void> {
  return request<void>(`/v1/workspaces/${workspaceId}/transfer-ownership`, {
    method: "POST",
    body: JSON.stringify({ user_id: userId }),
  }, accessToken);
}

/** Hands an organization to another member (owners only). */
export function transferSharedOrganizationOwnership(accessToken: string, organizationId: string, userId: string): Promise<void> {
  return request<void>(`/v1/organizations/${organizationId}/transfer-ownership`, {
    method: "POST",
    body: JSON.stringify({ user_id: userId }),
  }, accessToken);
}
