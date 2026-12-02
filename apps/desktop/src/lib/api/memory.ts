// Memory cards, their revisions and approvals, personal memory and upkeep.

import type { PersonalMemory, PersonalMemoryEntry, UpkeepSettings } from "../../generated/domain";
import type {
  MemoryCard,
  MemoryCardDetail,
  MemoryCardSummary,
} from "../../types";
import { request, requestText } from "./core";

export function listSharedMemoryCards(accessToken: string, workspaceId: string): Promise<MemoryCardSummary[]> {
  return request<MemoryCardSummary[]>(`/v1/workspaces/${workspaceId}/memory-cards`, {}, accessToken);
}

export function searchSharedMemoryCards(accessToken: string, workspaceId: string, query: string): Promise<MemoryCardSummary[]> {
  return request<MemoryCardSummary[]>(`/v1/workspaces/${workspaceId}/memory-cards/search`, {
    method: "POST",
    body: JSON.stringify({ query }),
  }, accessToken);
}

export function createSharedMemoryCard(accessToken: string, workspaceId: string, input: {
  title: string;
  bodyMarkdown: string;
  source: string;
  citations?: Array<{
    artifact_id: string;
    chunk_id: string | null;
    title: string;
    path: string;
    start_line: number | null;
    end_line: number | null;
    confidence: number | null;
  }>;
}): Promise<MemoryCard> {
  return request<MemoryCard>(`/v1/workspaces/${workspaceId}/memory-cards`, {
    method: "POST",
    body: JSON.stringify({
      title: input.title,
      body_markdown: input.bodyMarkdown,
      source: input.source,
      confidence: null,
      citations: input.citations ?? [],
    }),
  }, accessToken);
}

export function getSharedMemoryCard(accessToken: string, cardId: string): Promise<MemoryCardDetail> {
  return request<MemoryCardDetail>(`/v1/memory-cards/${cardId}`, {}, accessToken);
}

export function updateSharedMemoryCard(accessToken: string, cardId: string, input: {
  title: string;
  bodyMarkdown: string;
  source: string;
  confidence?: number | null;
  /** The revision the editor started from; the server refuses the save (409) when the card has a newer one (V0.6.4). */
  expectedRevision?: number;
  /** Replaces the cited evidence; leave out to keep it. */
  citations?: Array<{
    artifact_id: string;
    chunk_id: string | null;
    title: string;
    path: string;
    start_line: number | null;
    end_line: number | null;
    confidence: number | null;
  }>;
}): Promise<MemoryCard> {
  return request<MemoryCard>(`/v1/memory-cards/${cardId}`, {
    method: "PUT",
    body: JSON.stringify({
      title: input.title,
      body_markdown: input.bodyMarkdown,
      source: input.source,
      confidence: input.confidence ?? null,
      ...(input.expectedRevision === undefined ? {} : { expected_revision: input.expectedRevision }),
      ...(input.citations ? { citations: input.citations } : {}),
    }),
  }, accessToken);
}

export function deleteSharedMemoryCard(accessToken: string, cardId: string): Promise<void> {
  return request<void>(`/v1/memory-cards/${cardId}`, { method: "DELETE" }, accessToken);
}

export function exportSharedMemoryCard(accessToken: string, cardId: string): Promise<string> {
  return requestText(`/v1/memory-cards/${cardId}/export`, accessToken);
}

/** One page of a memory card's saved revisions, newest first (V0.6.3, paged in V0.6.19). `before` continues below a revision number. */
export async function listSharedMemoryRevisions(accessToken: string, cardId: string, before?: number): Promise<{ items: import("../../types").MemoryRevision[]; nextBefore: number | null; total: number }> {
  let nextBefore: number | null = null;
  let total = 0;
  const items = await request<import("../../types").MemoryRevision[]>(`/v1/memory-cards/${cardId}/revisions${before === undefined ? "" : `?before=${before}`}`, {}, accessToken, (response) => {
    const cursor = response.headers.get("X-Next-Cursor");
    nextBefore = cursor === null ? null : Number(cursor);
    total = Number(response.headers.get("X-Total-Count") ?? 0);
  });
  return { items, nextBefore, total: total || items.length };
}

export function compareSharedMemoryRevisions(accessToken: string, cardId: string, from: number, to: number): Promise<import("../../types").MemoryRevisionComparison> {
  return request<import("../../types").MemoryRevisionComparison>(`/v1/memory-cards/${cardId}/revisions/compare?from=${from}&to=${to}`, {}, accessToken);
}

/** Brings an earlier revision back as a new revision; history is kept. */
export function restoreSharedMemoryRevision(accessToken: string, cardId: string, revision: number): Promise<import("../../types").MemoryRestoreResult> {
  return request<import("../../types").MemoryRestoreResult>(`/v1/memory-cards/${cardId}/revisions/${revision}/restore`, { method: "POST" }, accessToken);
}

/** Who is accountable for reviewing a file or memory card, and when it is due (V0.6.6). */
export function getSharedReviewAssignment(accessToken: string, workspaceId: string, kind: string, id: string): Promise<import("../../types").ReviewAssignmentView> {
  return request<import("../../types").ReviewAssignmentView>(`/v1/workspaces/${workspaceId}/review-assignment?kind=${encodeURIComponent(kind)}&id=${encodeURIComponent(id)}`, {}, accessToken);
}

export function setSharedReviewAssignment(accessToken: string, workspaceId: string, input: { kind: string; id: string; reviewer_user_id: string | null; next_review_at: string | null }): Promise<import("../../types").ReviewAssignmentView> {
  return request<import("../../types").ReviewAssignmentView>(`/v1/workspaces/${workspaceId}/review-assignment`, { method: "PUT", body: JSON.stringify(input) }, accessToken);
}

/** Records that the item was reviewed now, and sets or clears its next date. */
export function completeSharedReview(accessToken: string, workspaceId: string, input: { kind: string; id: string; next_review_at: string | null }): Promise<import("../../types").ReviewAssignmentView> {
  return request<import("../../types").ReviewAssignmentView>(`/v1/workspaces/${workspaceId}/review-assignment/complete`, { method: "POST", body: JSON.stringify(input) }, accessToken);
}

/** Whether the newest revision of a memory card is approved, and who may decide (V0.6.8). */
export function getSharedMemoryApproval(accessToken: string, cardId: string): Promise<import("../../types").MemoryApprovalStatus> {
  return request<import("../../types").MemoryApprovalStatus>(`/v1/memory-cards/${cardId}/approval`, {}, accessToken);
}

/** Approves the revision the reviewer read; refused when the card has moved on. */
export function approveSharedMemoryCard(accessToken: string, cardId: string, revision: number, note = ""): Promise<import("../../types").MemoryApprovalStatus> {
  return request<import("../../types").MemoryApprovalStatus>(`/v1/memory-cards/${cardId}/approval`, { method: "POST", body: JSON.stringify({ revision, note }) }, accessToken);
}

export function withdrawSharedMemoryApproval(accessToken: string, cardId: string): Promise<import("../../types").MemoryApprovalStatus> {
  return request<import("../../types").MemoryApprovalStatus>(`/v1/memory-cards/${cardId}/approval`, { method: "DELETE" }, accessToken);
}

export function getSharedApprovalPolicy(accessToken: string, workspaceId: string): Promise<{ independent_review: boolean }> {
  return request<{ independent_review: boolean }>(`/v1/workspaces/${workspaceId}/approval-policy`, {}, accessToken);
}

export function setSharedApprovalPolicy(accessToken: string, workspaceId: string, independentReview: boolean): Promise<{ independent_review: boolean }> {
  return request<{ independent_review: boolean }>(`/v1/workspaces/${workspaceId}/approval-policy`, { method: "PUT", body: JSON.stringify({ independent_review: independentReview }) }, accessToken);
}

/** The evidence changes behind a memory card's "needs review" flag, with earlier and current text when kept (V0.6.9). */
export function getSharedMemoryChanges(accessToken: string, cardId: string): Promise<import("../../types").MemoryChanges> {
  return request<import("../../types").MemoryChanges>(`/v1/memory-cards/${cardId}/changes`, {}, accessToken);
}

/** What CAIRN remembers about the caller (V0.9.51): theirs alone. */
export function getPersonalMemory(accessToken: string): Promise<PersonalMemory> {
  return request<PersonalMemory>("/v1/agent/personal-memory", {}, accessToken);
}

export function addPersonalMemory(accessToken: string, text: string): Promise<PersonalMemoryEntry> {
  return request<PersonalMemoryEntry>("/v1/agent/personal-memory", { method: "POST", body: JSON.stringify({ text }) }, accessToken);
}

export function updatePersonalMemory(accessToken: string, entryId: string, text: string): Promise<void> {
  return request<void>(`/v1/agent/personal-memory/${encodeURIComponent(entryId)}`, { method: "PUT", body: JSON.stringify({ text }) }, accessToken);
}

export function deletePersonalMemory(accessToken: string, entryId: string): Promise<void> {
  return request<void>(`/v1/agent/personal-memory/${encodeURIComponent(entryId)}`, { method: "DELETE" }, accessToken);
}

export function exportPersonalMemory(accessToken: string): Promise<{ exported_at: string; enabled: boolean; entries: PersonalMemoryEntry[] }> {
  return request("/v1/agent/personal-memory/export", {}, accessToken);
}

export function deleteAllPersonalMemory(accessToken: string): Promise<{ deleted: number }> {
  return request("/v1/agent/personal-memory", { method: "DELETE" }, accessToken);
}

export function setPersonalMemoryEnabled(accessToken: string, enabled: boolean): Promise<void> {
  return request<void>("/v1/agent/personal-memory/settings", { method: "PUT", body: JSON.stringify({ enabled }) }, accessToken);
}

/** The weekly memory upkeep of a workspace (V0.9.56): whether it is on, set by an owner or administrator. */
export function getSharedUpkeep(accessToken: string, workspaceId: string): Promise<UpkeepSettings> {
  return request<UpkeepSettings>(`/v1/workspaces/${encodeURIComponent(workspaceId)}/agent/upkeep`, {}, accessToken);
}

export function setSharedUpkeep(accessToken: string, workspaceId: string, enabled: boolean): Promise<UpkeepSettings> {
  return request<UpkeepSettings>(`/v1/workspaces/${encodeURIComponent(workspaceId)}/agent/upkeep`, { method: "PUT", body: JSON.stringify({ enabled }) }, accessToken);
}

export function resolveSharedUpkeepFinding(accessToken: string, workspaceId: string, findingId: string): Promise<void> {
  return request<void>(`/v1/workspaces/${encodeURIComponent(workspaceId)}/agent/upkeep/findings/${encodeURIComponent(findingId)}/resolve`, { method: "POST", body: "{}" }, accessToken);
}
