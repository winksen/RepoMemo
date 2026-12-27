// CAIRN: chats, runs, administration, abilities, routines and shared conversations.

import type { AgentRoutine, RecurringSchedule, SharedConversation } from "../../generated/domain";
import type {
  CairnBriefStatus,
  CairnSetupRow,
  CairnAdminView,
  CairnBudget,
  AvailableCairnModel,
  CairnConnection,
  ModelPrices, CairnModel,
  CairnModelTest,
  CairnAbility,
  CairnAbilityInput,
  CairnPreferences,
  CairnPlaybook,
  CairnTool,
  CairnBackgroundUsage,
  CairnUsageRow,
  Guardrails,
  Welcome,
  OrganizationCairnSettings,
  WorkspaceCairnView,
  CairnConnectionInput,
  CairnConnectionTest,
  AgentCapabilities,
  AgentConversation,
  AgentConversationDetail,
  AgentMessage,
  AgentRun,
  AgentStep,
  AgentTurn,
  AgentTurnResponse,
} from "../../types";
import { request } from "./core";
import { openSharedEventStream } from "./repositories";

export function getSharedAgentCapabilities(accessToken: string, workspaceId: string): Promise<AgentCapabilities> {
  return request<AgentCapabilities>(`/v1/workspaces/${workspaceId}/agent/capabilities`, {}, accessToken);
}

/** Sends a message; without `conversationId` the server starts a new conversation. */
export function sendSharedAgentMessage(accessToken: string, workspaceId: string, message: AgentMessage, conversationId?: string, allWorkspaces = false): Promise<AgentTurnResponse> {
  return request<AgentTurnResponse>(`/v1/workspaces/${workspaceId}/agent/messages`, {
    method: "POST",
    body: JSON.stringify({ ...message, conversation_id: conversationId, all_workspaces: allWorkspaces }),
  }, accessToken);
}

/** Records a file uploaded in the chat as a turn, once the upload has stored it (V0.9.12). */
export function attachSharedAgentFile(accessToken: string, workspaceId: string, artifactId: string, conversationId?: string): Promise<AgentTurnResponse> {
  return request<AgentTurnResponse>(`/v1/workspaces/${workspaceId}/agent/attachments`, {
    method: "POST",
    body: JSON.stringify({ artifact_id: artifactId, conversation_id: conversationId }),
  }, accessToken);
}

/** Starts answering a message in the background (V0.9.43). The run is followed with `streamSharedAgentRun`. */
export function startSharedAgentRun(accessToken: string, workspaceId: string, message: AgentMessage, conversationId?: string, allWorkspaces = false): Promise<{ run_id: string }> {
  return request<{ run_id: string }>(`/v1/workspaces/${workspaceId}/agent/runs`, {
    method: "POST",
    body: JSON.stringify({ message: message.message, capability: message.capability ?? null, artifact_id: message.artifact_id ?? null, artifact_ids: message.artifact_ids ?? [], conversation_id: conversationId ?? null, all_workspaces: allWorkspaces }),
  }, accessToken);
}

/** Asks a live run to stop; it ends as cancelled at its next step. */
export function cancelSharedAgentRun(accessToken: string, runId: string): Promise<void> {
  return request<void>(`/v1/agent/runs/${runId}/cancel`, { method: "POST", body: "{}" }, accessToken);
}

/** Follows a live run: `onStep` for each step as it is taken, and the stored turn when it is done. Fails with the run's own message. */
export async function streamSharedAgentRun(accessToken: string, runId: string, onStep: (step: AgentStep) => void, signal: AbortSignal): Promise<AgentTurnResponse> {
  const response = await openSharedEventStream(`/v1/agent/runs/${runId}/events`, accessToken, signal);
  if (!response.ok || !response.body) throw new Error("The live run could not be followed.");
  const reader = response.body.getReader();
  const decoder = new TextDecoder();
  let buffer = "";
  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    buffer += decoder.decode(value, { stream: true });
    let end = buffer.indexOf("\n\n");
    while (end >= 0) {
      const block = buffer.slice(0, end);
      buffer = buffer.slice(end + 2);
      const name = /^event: ?(.*)$/m.exec(block)?.[1];
      const data = /^data: ?(.*)$/m.exec(block)?.[1];
      if (name && data) {
        const payload = JSON.parse(data);
        if (name === "step") onStep(payload as AgentStep);
        else if (name === "done") return payload as AgentTurnResponse;
        else if (name === "error") throw new Error(String(payload.message ?? "CAIRN could not reply."));
      }
      end = buffer.indexOf("\n\n");
    }
  }
  throw new Error("The live run ended without an answer.");
}

/** Confirms what CAIRN proposed: the action runs as the person, and the turn comes back with its outcome (V0.9.10). */
export function confirmSharedAgentProposal(accessToken: string, turnId: string, proposalId: string, confirmCount?: number): Promise<AgentTurn> {
  return request<AgentTurn>(`/v1/agent/turns/${turnId}/proposals/${proposalId}/confirm`, { method: "POST", body: JSON.stringify(confirmCount === undefined ? {} : { confirm_count: confirmCount }) }, accessToken);
}

/** Applies the ticked actions of a changeset, in order, as the person; it stops at the first one that fails (V0.9.44). */
export function confirmSharedAgentChangeset(accessToken: string, turnId: string, proposalIds: string[], confirmCounts: Record<string, number> = {}): Promise<AgentTurn> {
  return request<AgentTurn>(`/v1/agent/turns/${turnId}/changeset/confirm`, { method: "POST", body: JSON.stringify({ proposal_ids: proposalIds, confirm_counts: confirmCounts }) }, accessToken);
}

export function dismissSharedAgentChangeset(accessToken: string, turnId: string): Promise<AgentTurn> {
  return request<AgentTurn>(`/v1/agent/turns/${turnId}/changeset/dismiss`, { method: "POST", body: "{}" }, accessToken);
}

/** Offers to keep how an answer was reached as a playbook (V0.9.55); the offer joins the turn's proposals and waits for confirmation. */
export function offerSharedAgentPlaybook(accessToken: string, turnId: string): Promise<AgentTurn> {
  return request<AgentTurn>(`/v1/agent/turns/${turnId}/playbook`, { method: "POST", body: "{}" }, accessToken);
}

export function dismissSharedAgentProposal(accessToken: string, turnId: string, proposalId: string): Promise<AgentTurn> {
  return request<AgentTurn>(`/v1/agent/turns/${turnId}/proposals/${proposalId}/dismiss`, { method: "POST", body: "{}" }, accessToken);
}

export function listSharedAgentConversations(accessToken: string, workspaceId: string): Promise<AgentConversation[]> {
  return request<AgentConversation[]>(`/v1/workspaces/${workspaceId}/agent/conversations`, {}, accessToken);
}

export function getSharedAgentConversation(accessToken: string, conversationId: string): Promise<AgentConversationDetail> {
  return request<AgentConversationDetail>(`/v1/agent/conversations/${conversationId}`, {}, accessToken);
}

/** What CAIRN did for one answer; 404 for an older answer or one whose trace expired (V0.9.39). */
export function getSharedAgentRun(accessToken: string, turnId: string): Promise<AgentRun> {
  return request<AgentRun>(`/v1/agent/turns/${turnId}/run`, {}, accessToken);
}

export function renameSharedAgentConversation(accessToken: string, conversationId: string, title: string): Promise<AgentConversation> {
  return request<AgentConversation>(`/v1/agent/conversations/${conversationId}`, { method: "PUT", body: JSON.stringify({ title }) }, accessToken);
}

/** What a chat has used (V0.11.322): its tokens against its limit, and how full its context is. */
export interface AgentChatUsage {
  tokens_used: number;
  tokens_limit: number | null;
  context_percent: number | null;
}

export function getAgentChatUsage(accessToken: string, conversationId: string): Promise<AgentChatUsage> {
  return request<AgentChatUsage>(`/v1/agent/conversations/${conversationId}/usage`, {}, accessToken);
}

export function deleteSharedAgentConversation(accessToken: string, conversationId: string): Promise<void> {
  return request<void>(`/v1/agent/conversations/${conversationId}`, { method: "DELETE" }, accessToken);
}

export function getSharedCairnBrief(accessToken: string, workspaceId: string): Promise<CairnBriefStatus> {
  return request<CairnBriefStatus>(`/v1/workspaces/${encodeURIComponent(workspaceId)}/cairn/brief`, {}, accessToken);
}

export function prepareSharedCairnBrief(accessToken: string, workspaceId: string): Promise<CairnBriefStatus> {
  return request<CairnBriefStatus>(`/v1/workspaces/${encodeURIComponent(workspaceId)}/cairn/brief/prepare`, { method: "POST", body: "{}" }, accessToken);
}

export function editSharedCairnBriefSection(accessToken: string, workspaceId: string, key: string, body: string | null): Promise<CairnBriefStatus> {
  return request<CairnBriefStatus>(`/v1/workspaces/${encodeURIComponent(workspaceId)}/cairn/brief/sections/${encodeURIComponent(key)}`, { method: "PUT", body: JSON.stringify({ body }) }, accessToken);
}

export function approveSharedCairnBrief(accessToken: string, workspaceId: string): Promise<CairnBriefStatus> {
  return request<CairnBriefStatus>(`/v1/workspaces/${encodeURIComponent(workspaceId)}/cairn/brief/approve`, { method: "POST", body: "{}" }, accessToken);
}

export function rejectSharedCairnBrief(accessToken: string, workspaceId: string): Promise<CairnBriefStatus> {
  return request<CairnBriefStatus>(`/v1/workspaces/${encodeURIComponent(workspaceId)}/cairn/brief/reject`, { method: "POST", body: "{}" }, accessToken);
}

export function getCairnSetup(accessToken: string): Promise<CairnSetupRow[]> {
  return request<CairnSetupRow[]>("/v1/cairn/admin/setup", {}, accessToken);
}

export function getCairnAdmin(accessToken: string): Promise<CairnAdminView> {
  return request<CairnAdminView>("/v1/cairn/admin", {}, accessToken);
}

/** The embedding model that runs in the server itself. */
export interface BuiltInModel { name: string; bytes: number; ready: boolean }

/** Reads its state, downloads it (`POST`) or removes it (`DELETE`). */
export function builtInModel(accessToken: string, method: "GET" | "POST" | "DELETE" = "GET"): Promise<BuiltInModel> {
  return request<BuiltInModel>("/v1/cairn/built-in-model", { method }, accessToken);
}

export function listCairnConnections(accessToken: string): Promise<CairnConnection[]> {
  return request<CairnConnection[]>("/v1/cairn/connections", {}, accessToken);
}

export function createCairnConnection(accessToken: string, input: CairnConnectionInput): Promise<CairnConnection> {
  return request<CairnConnection>("/v1/cairn/connections", { method: "POST", body: JSON.stringify(input) }, accessToken);
}

export function updateCairnConnection(accessToken: string, id: string, input: CairnConnectionInput): Promise<CairnConnection> {
  return request<CairnConnection>(`/v1/cairn/connections/${encodeURIComponent(id)}`, { method: "PUT", body: JSON.stringify(input) }, accessToken);
}

export function setCairnConnectionAcknowledgement(accessToken: string, id: string, acknowledged: boolean): Promise<CairnConnection> {
  return request<CairnConnection>(`/v1/cairn/connections/${encodeURIComponent(id)}/acknowledgement`, { method: "PUT", body: JSON.stringify({ acknowledged }) }, accessToken);
}

export function deleteCairnConnection(accessToken: string, id: string): Promise<void> {
  return request<void>(`/v1/cairn/connections/${encodeURIComponent(id)}`, { method: "DELETE" }, accessToken);
}

export function testCairnConnection(accessToken: string, id: string): Promise<CairnConnectionTest> {
  return request<CairnConnectionTest>(`/v1/cairn/connections/${encodeURIComponent(id)}/test`, { method: "POST", body: "{}" }, accessToken);
}

export function getOrganizationCairn(accessToken: string, organizationId: string): Promise<OrganizationCairnSettings> {
  return request<OrganizationCairnSettings>(`/v1/organizations/${encodeURIComponent(organizationId)}/cairn`, {}, accessToken);
}

export function listOrganizationCairnModels(accessToken: string, organizationId: string): Promise<CairnModel[]> {
  return request<CairnModel[]>(`/v1/organizations/${encodeURIComponent(organizationId)}/cairn/models`, {}, accessToken);
}

export function saveOrganizationCairn(accessToken: string, organizationId: string, change: { enabled_model_ids: string[]; default_model_id: string | null; agent_mode: string; model_roles: Record<string, string[]>; guardrails: Guardrails; instructions?: string; knowledge_workspace_id?: string | null; preference_defaults?: { language?: string | null; length?: string | null; steps_open?: boolean | null; mode?: string | null }; welcome?: Welcome; expected_version: number }): Promise<OrganizationCairnSettings> {
  return request<OrganizationCairnSettings>(`/v1/organizations/${encodeURIComponent(organizationId)}/cairn`, { method: "PUT", body: JSON.stringify(change) }, accessToken);
}

export function getWorkspaceCairn(accessToken: string, workspaceId: string): Promise<WorkspaceCairnView> {
  return request<WorkspaceCairnView>(`/v1/workspaces/${encodeURIComponent(workspaceId)}/cairn`, {}, accessToken);
}

export function saveWorkspaceCairn(accessToken: string, workspaceId: string, change: { offered_model_ids: string[]; default_model_id: string | null; model_roles: Record<string, string[]>; guardrails: Guardrails; welcome?: Welcome; expected_version: number }): Promise<void> {
  return request<void>(`/v1/workspaces/${encodeURIComponent(workspaceId)}/cairn`, { method: "PUT", body: JSON.stringify(change) }, accessToken);
}

export function chooseWorkspaceModel(accessToken: string, workspaceId: string, purpose: "embedding" | "vision", choice: { model_id: string | null; confirm_rebuild?: boolean }): Promise<WorkspaceCairnView> {
  return request<WorkspaceCairnView>(`/v1/workspaces/${encodeURIComponent(workspaceId)}/cairn/models/${purpose}`, { method: "PUT", body: JSON.stringify(choice) }, accessToken);
}

export function previewCairnRetention(accessToken: string, organizationId: string, guardrails: Guardrails): Promise<{ run_histories: number; chats: number; personal_memories: number }> {
  return request(`/v1/organizations/${encodeURIComponent(organizationId)}/cairn/retention-preview`, { method: "POST", body: JSON.stringify(guardrails) }, accessToken);
}

export interface OwnAiKeys { allowed: boolean; connections: { id: string; name: string; has_own_key: boolean }[] }

export function getOwnAiKeys(accessToken: string): Promise<OwnAiKeys> {
  return request<OwnAiKeys>("/v1/profile/ai-keys", {}, accessToken);
}

export function saveOwnAiKey(accessToken: string, connectionId: string, apiKey: string): Promise<void> {
  return request<void>(`/v1/profile/ai-keys/${encodeURIComponent(connectionId)}`, { method: "PUT", body: JSON.stringify({ api_key: apiKey }) }, accessToken);
}

export function deleteOwnAiKey(accessToken: string, connectionId: string): Promise<void> {
  return request<void>(`/v1/profile/ai-keys/${encodeURIComponent(connectionId)}`, { method: "DELETE" }, accessToken);
}

/** What the last request behind an answer sent to the model, after masking (V0.13.69). */
export function getSentMessages(accessToken: string, turnId: string): Promise<{ role: string; text: string }[]> {
  return request(`/v1/agent/turns/${encodeURIComponent(turnId)}/sent`, {}, accessToken);
}

export function getCairnUsage(accessToken: string, days: number): Promise<{ days: number; rows: CairnUsageRow[]; total: CairnUsageRow; background?: CairnBackgroundUsage[] }> {
  return request(`/v1/cairn/admin/usage?days=${days}`, {}, accessToken);
}

export function getCairnHistory(accessToken: string): Promise<{ id: string; at: string; who: string; action: string; detail: string }[]> {
  return request(`/v1/cairn/admin/history`, {}, accessToken);
}

function abilityBase(scope: "organization" | "workspace", id: string): string {
  return `/v1/${scope === "organization" ? "organizations" : "workspaces"}/${encodeURIComponent(id)}/cairn/abilities`;
}

export function listCairnAbilities(accessToken: string, scope: "organization" | "workspace", id: string): Promise<CairnAbility[]> {
  return request<CairnAbility[]>(abilityBase(scope, id), {}, accessToken);
}

export function createCairnAbility(accessToken: string, scope: "organization" | "workspace", id: string, input: CairnAbilityInput): Promise<CairnAbility> {
  return request<CairnAbility>(abilityBase(scope, id), { method: "POST", body: JSON.stringify(input) }, accessToken);
}

export function publishCairnAbility(accessToken: string, abilityId: string, input: CairnAbilityInput & { expected_version: number }): Promise<CairnAbility> {
  return request<CairnAbility>(`/v1/cairn/abilities/${encodeURIComponent(abilityId)}`, { method: "PUT", body: JSON.stringify(input) }, accessToken);
}

export function setCairnAbilityEnabled(accessToken: string, abilityId: string, enabled: boolean): Promise<CairnAbility> {
  return request<CairnAbility>(`/v1/cairn/abilities/${encodeURIComponent(abilityId)}/enabled`, { method: "PUT", body: JSON.stringify({ enabled }) }, accessToken);
}

export function deleteCairnAbility(accessToken: string, abilityId: string): Promise<void> {
  return request<void>(`/v1/cairn/abilities/${encodeURIComponent(abilityId)}`, { method: "DELETE" }, accessToken);
}

export function listOrganizationAbilitiesForWorkspace(accessToken: string, workspaceId: string): Promise<{ ability: CairnAbility; on: boolean }[]> {
  return request(`/v1/workspaces/${encodeURIComponent(workspaceId)}/cairn/abilities/organization`, {}, accessToken);
}

export function setWorkspaceAbility(accessToken: string, workspaceId: string, abilityId: string, enabled: boolean): Promise<{ enabled: boolean }> {
  return request(`/v1/workspaces/${encodeURIComponent(workspaceId)}/cairn/abilities/organization/${encodeURIComponent(abilityId)}`, { method: "PUT", body: JSON.stringify({ enabled }) }, accessToken);
}

export function listCairnPlaybooks(accessToken: string, workspaceId: string): Promise<CairnPlaybook[]> {
  return request<CairnPlaybook[]>(`/v1/workspaces/${encodeURIComponent(workspaceId)}/cairn/playbooks`, {}, accessToken);
}

export function makeAbilityFromPlaybook(accessToken: string, workspaceId: string, artifactId: string, command = ""): Promise<CairnAbility> {
  return request<CairnAbility>(`/v1/workspaces/${encodeURIComponent(workspaceId)}/cairn/playbooks/${encodeURIComponent(artifactId)}/ability`, { method: "POST", body: JSON.stringify({ command }) }, accessToken);
}

export function getCairnMemory(accessToken: string): Promise<{ organization_id: string; organization_name: string; workspace_id: string; workspace_name: string; cards: number; needing_review: number; last_written: string | null; playbooks: number; knowledge: boolean }[]> {
  return request(`/v1/cairn/admin/memory`, {}, accessToken);
}

export interface CairnRoutineRow {
  id: string;
  organization_id: string;
  organization_name: string;
  workspace_id: string;
  workspace_name: string;
  title: string;
  owner_name: string;
  runs: string;
  state: "active" | "paused";
  pause_reason: string | null;
  failures: number;
  last_run_at: string | null;
  next_run_date: string;
}

export function getCairnRoutines(accessToken: string): Promise<CairnRoutineRow[]> {
  return request<CairnRoutineRow[]>(`/v1/cairn/admin/routines`, {}, accessToken);
}

export function pauseCairnRoutine(accessToken: string, routineId: string): Promise<unknown> {
  return request(`/v1/cairn/admin/routines/${encodeURIComponent(routineId)}/pause`, { method: "POST", body: "{}" }, accessToken);
}

export function resumeCairnRoutine(accessToken: string, routineId: string): Promise<unknown> {
  return request(`/v1/cairn/admin/routines/${encodeURIComponent(routineId)}/resume`, { method: "POST", body: "{}" }, accessToken);
}

export function getCairnPreferences(accessToken: string): Promise<CairnPreferences> {
  return request<CairnPreferences>("/v1/profile/cairn", {}, accessToken);
}

export function saveCairnPreferences(accessToken: string, preferences: Omit<CairnPreferences, "updated_at">): Promise<CairnPreferences> {
  return request<CairnPreferences>("/v1/profile/cairn", { method: "PUT", body: JSON.stringify(preferences) }, accessToken);
}

export function listCairnTools(accessToken: string): Promise<CairnTool[]> {
  return request<CairnTool[]>("/v1/cairn/tools", {}, accessToken);
}

export function listCairnModels(accessToken: string): Promise<CairnModel[]> {
  return request<CairnModel[]>("/v1/cairn/models", {}, accessToken);
}

export function findCairnModels(accessToken: string, connectionId: string): Promise<AvailableCairnModel[]> {
  return request<AvailableCairnModel[]>(`/v1/cairn/connections/${encodeURIComponent(connectionId)}/available-models`, {}, accessToken);
}

export function addCairnModel(accessToken: string, input: { connection_id: string; model_id: string; purpose: string; display_name?: string; tool_mode?: string; context_tokens?: number; vision?: boolean; prices?: ModelPrices }): Promise<CairnModel> {
  return request<CairnModel>("/v1/cairn/models", { method: "POST", body: JSON.stringify(input) }, accessToken);
}

export function changeCairnModel(accessToken: string, id: string, input: { display_name: string; tool_mode: string; context_tokens: number; vision: boolean; enabled: boolean; fallback_model_id: string | null; prices: ModelPrices; expected_version: number }): Promise<CairnModel> {
  return request<CairnModel>(`/v1/cairn/models/${encodeURIComponent(id)}`, { method: "PUT", body: JSON.stringify(input) }, accessToken);
}

export function deleteCairnModel(accessToken: string, id: string): Promise<void> {
  return request<void>(`/v1/cairn/models/${encodeURIComponent(id)}`, { method: "DELETE" }, accessToken);
}

export function testCairnModel(accessToken: string, id: string): Promise<CairnModelTest> {
  return request<CairnModelTest>(`/v1/cairn/models/${encodeURIComponent(id)}/test`, { method: "POST", body: "{}" }, accessToken);
}

export function updateCairnBudgets(accessToken: string, change: { values?: Record<string, number>; reset?: string[] }): Promise<CairnBudget[]> {
  return request<CairnBudget[]>("/v1/cairn/admin/budgets", { method: "PUT", body: JSON.stringify(change) }, accessToken);
}

export function setCairnAdmin(accessToken: string, userId: string, enabled: boolean): Promise<void> {
  return request<void>(`/v1/system/users/${encodeURIComponent(userId)}/cairn-admin`, {
    method: "PUT",
    body: JSON.stringify({ enabled }),
  }, accessToken);
}

/** Chats shared with the workspace (V0.9.57): the owner shares and unshares; readers list, open and continue them in a chat of their own. */
export function shareSharedAgentConversation(accessToken: string, conversationId: string, shared: boolean): Promise<void> {
  return request<void>(`/v1/agent/conversations/${encodeURIComponent(conversationId)}/share`, { method: shared ? "POST" : "DELETE", body: shared ? "{}" : undefined }, accessToken);
}

export function listSharedWithWorkspace(accessToken: string, workspaceId: string): Promise<SharedConversation[]> {
  return request<SharedConversation[]>(`/v1/workspaces/${encodeURIComponent(workspaceId)}/agent/shared-conversations`, {}, accessToken);
}

export function continueSharedConversation(accessToken: string, workspaceId: string, conversationId: string): Promise<AgentConversation> {
  return request<AgentConversation>(`/v1/workspaces/${encodeURIComponent(workspaceId)}/agent/shared-conversations/${encodeURIComponent(conversationId)}/continue`, { method: "POST", body: "{}" }, accessToken);
}

/** CAIRN routines (V0.9.63): prompts run on a schedule as their owner, with read tools only. */
const routinePath = (workspaceId: string) => `/v1/workspaces/${encodeURIComponent(workspaceId)}/agent/routines`;

export function listSharedRoutines(accessToken: string, workspaceId: string): Promise<AgentRoutine[]> {
  return request<AgentRoutine[]>(routinePath(workspaceId), {}, accessToken);
}

export function createSharedRoutine(accessToken: string, workspaceId: string, input: { title: string; prompt: string; schedule: RecurringSchedule; event_kind?: string | null; event_folder_id?: string | null }): Promise<AgentRoutine> {
  return request<AgentRoutine>(routinePath(workspaceId), { method: "POST", body: JSON.stringify(input) }, accessToken);
}

export function deleteSharedRoutine(accessToken: string, workspaceId: string, routineId: string): Promise<void> {
  return request<void>(`/v1/workspaces/${encodeURIComponent(workspaceId)}/agent/routines/${encodeURIComponent(routineId)}`, { method: "DELETE" }, accessToken);
}

export function pauseSharedRoutine(accessToken: string, workspaceId: string, routineId: string): Promise<AgentRoutine> {
  return request<AgentRoutine>(`/v1/workspaces/${encodeURIComponent(workspaceId)}/agent/routines/${encodeURIComponent(routineId)}/pause`, { method: "POST", body: "{}" }, accessToken);
}

export function resumeSharedRoutine(accessToken: string, workspaceId: string, routineId: string): Promise<AgentRoutine> {
  return request<AgentRoutine>(`/v1/workspaces/${encodeURIComponent(workspaceId)}/agent/routines/${encodeURIComponent(routineId)}/resume`, { method: "POST", body: "{}" }, accessToken);
}

export function runSharedRoutine(accessToken: string, workspaceId: string, routineId: string): Promise<AgentRoutine> {
  return request<AgentRoutine>(`/v1/workspaces/${encodeURIComponent(workspaceId)}/agent/routines/${encodeURIComponent(routineId)}/run`, { method: "POST", body: "{}" }, accessToken);
}

/** The inbox chats that hold proposals from outside agents waiting for the person to confirm (V0.11.29). */
export interface CairnInboxSummary {
  pending: number;
  chats: Array<{ workspace_id: string; conversation_id: string; pending: number }>;
}

export function getCairnInbox(accessToken: string): Promise<CairnInboxSummary> {
  return request<CairnInboxSummary>(`/v1/cairn/inbox`, {}, accessToken);
}

/** Every chat of the person across their workspaces, newest first (V0.11.44): one paged request instead of one per workspace. */
export async function listSharedCairnChats(accessToken: string): Promise<AgentConversation[]> {
  const chats: AgentConversation[] = [];
  let offset: number | null = 0;
  // A bound on the pages, so a server that always says there is more cannot loop the page.
  for (let page = 0; offset !== null && page < 20; page += 1) {
    const answer: { chats: AgentConversation[]; next_offset: number | null } = await request<{ chats: AgentConversation[]; next_offset: number | null }>(`/v1/cairn/chats?limit=200&offset=${offset}`, {}, accessToken);
    chats.push(...answer.chats);
    offset = answer.next_offset;
  }
  return chats;
}
