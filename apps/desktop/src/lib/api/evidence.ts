// Evidence: files, folders, versions, comments, archives, indexing, jobs, search and the trash.

import type {
  ArchiveImportReport,
  ArtifactDetail,
  ArtifactMentions,
  RepoFileAtCommit,
  ArtifactComment,
  ArtifactKind, ArtifactLifecycle,
  ArtifactLifecycleEvent,
  ArtifactSummary,
  ArtifactType,
  Chunk,
  IndexingJobStatus,
  ArtifactIndexFailure,
  DocumentPreview,
  FileLink,
  Folder,
  SearchResult,
  CollaborationTask,
  SymbolSearchResult,
  SymbolUsage,
} from "../../types";
import { API_URL, SharedApiError, authFetch, request } from "./core";

export function listSharedIndexFailures(accessToken: string, workspaceId: string): Promise<ArtifactIndexFailure[]> {
  return request<ArtifactIndexFailure[]>(`/v1/workspaces/${workspaceId}/artifacts/index-failures`, {}, accessToken);
}

/** How many of a workspace's newest files a page holds; the others are reached by searching. The server pages at 500 at most. */
export const ARTIFACT_WINDOW = 500;

/** The newest files of a workspace: one page of the paged list, with the number of files in all. */
export function listSharedArtifactWindow(accessToken: string, workspaceId: string): Promise<{ items: ArtifactSummary[]; total: number }> {
  return listSharedArtifactsPage(accessToken, workspaceId, { limit: ARTIFACT_WINDOW, offset: 0 });
}

/** One server-side page of the artifact list, with the total across all pages. */
export async function listSharedArtifactsPage(accessToken: string, workspaceId: string, page: { limit: number; offset: number }): Promise<{ items: ArtifactSummary[]; total: number }> {
  const response = await authFetch(`${API_URL}/v1/workspaces/${workspaceId}/artifacts?limit=${page.limit}&offset=${page.offset}`, {
    headers: { Accept: "application/json", Authorization: `Bearer ${accessToken}` },
  });
  if (!response.ok) {
    const payload = await response.json().catch(() => null) as { error?: { message?: string } } | null;
    throw new SharedApiError(response.status, payload?.error?.message ?? `The shared API returned ${response.status}.`);
  }
  const items = await response.json() as ArtifactSummary[];
  const total = Number(response.headers.get("X-Total-Count"));
  return { items, total: Number.isFinite(total) && total > 0 ? total : items.length };
}

/** One kind of file: all of these hold together; several kinds are alternatives. */
export interface ArtifactKindFilter {
  artifact_types?: ArtifactType[];
  not_artifact_types?: ArtifactType[];
  /** The path ends in one of these (letters and digits, no dot). */
  extensions?: string[];
  /** The path ends in none of these. */
  not_extensions?: string[];
}

/**
 * One page of a view of the evidence section, cut by the server: files that match a name, kinds of file, and
 * a folder (`null` for the top level, `undefined` for anywhere), with the number that match in all.
 */
export async function querySharedArtifactPage(accessToken: string, workspaceId: string, input: {
  query: string;
  kinds?: ArtifactKindFilter[];
  folderId?: string | null;
  ledgerOnly?: boolean;
  /** Only the files that carry this label. */
  labelId?: string;
  limit: number;
  offset: number;
  cursor?: string | null;
  /** What the files are ordered by; the newest change first without one. */
  sort?: "title" | "size" | "modified";
  descending?: boolean;
}): Promise<{ items: ArtifactSummary[]; total: number; nextCursor: string | null }> {
  const params = new URLSearchParams({ limit: String(input.limit), offset: String(input.offset) });
  if (input.cursor) params.set("cursor", input.cursor);
  const response = await authFetch(`${API_URL}/v1/workspaces/${workspaceId}/artifacts/query?${params}`, {
    method: "POST",
    headers: { Accept: "application/json", "Content-Type": "application/json", Authorization: `Bearer ${accessToken}` },
    body: JSON.stringify({
      query: input.query,
      kinds: input.kinds ?? [],
      folder_id: typeof input.folderId === "string" ? input.folderId : null,
      top_level: input.folderId === null,
      ledger_only: input.ledgerOnly ?? false,
      label_id: input.labelId || null,
      sort: input.sort ?? null,
      descending: input.descending ?? false,
    }),
  });
  if (!response.ok) {
    const payload = await response.json().catch(() => null) as { error?: { message?: string } } | null;
    throw new SharedApiError(response.status, payload?.error?.message ?? `The shared API returned ${response.status}.`);
  }
  const items = await response.json() as ArtifactSummary[];
  const header = response.headers.get("X-Total-Count");
  return { items, total: header === null || !Number.isFinite(Number(header)) ? items.length : Number(header), nextCursor: response.headers.get("X-Next-Cursor") };
}

export function querySharedArtifacts(accessToken: string, workspaceId: string, input: {
  query: string;
  artifactTypes?: ArtifactType[];
  languages?: string[];
  sourceIds?: string[];
  indexed?: boolean;
  /** At most this many matches (the server allows 500); the newest first. */
  limit?: number;
}): Promise<ArtifactSummary[]> {
  const paging = input.limit ? `?limit=${Math.min(Math.max(Math.floor(input.limit), 1), ARTIFACT_WINDOW)}` : "";
  return request<ArtifactSummary[]>(`/v1/workspaces/${workspaceId}/artifacts/query${paging}`, {
    method: "POST",
    body: JSON.stringify({
      query: input.query,
      artifact_types: input.artifactTypes ?? [],
      languages: input.languages ?? [],
      source_ids: input.sourceIds ?? [],
      indexed: input.indexed ?? null,
    }),
  }, accessToken);
}

/** The owners `CODEOWNERS` names for a repository file, each with the workspace member it stands for (V0.3.15). */
export function getSharedArtifactCodeOwners(accessToken: string, artifactId: string): Promise<import("../../types").CodeOwnerMatch[]> {
  return request<import("../../types").CodeOwnerMatch[]>(`/v1/artifacts/${artifactId}/code-owners`, {}, accessToken);
}

/** Asks a member that `CODEOWNERS` names for a file to review it: a task is assigned to them (V0.3.15). */
export function requestSharedArtifactReview(accessToken: string, artifactId: string, userId: string, note = ""): Promise<import("../../types").CollaborationTask> {
  return request<import("../../types").CollaborationTask>(`/v1/artifacts/${artifactId}/review-requests`, { method: "POST", body: JSON.stringify({ user_id: userId, note }) }, accessToken);
}

/** A repository file's text as it was at a commit (what a citation names). */
export function getSharedArtifactAtCommit(accessToken: string, artifactId: string, commit: string): Promise<RepoFileAtCommit> {
  return request<RepoFileAtCommit>(`/v1/artifacts/${artifactId}/at/${encodeURIComponent(commit)}`, {}, accessToken);
}

/** The items that name an artifact, and what it names (roadmap F17d). */
export function getSharedArtifactMentions(accessToken: string, artifactId: string): Promise<ArtifactMentions> {
  return request<ArtifactMentions>(`/v1/artifacts/${artifactId}/mentions`, {}, accessToken);
}

export function getSharedArtifact(accessToken: string, artifactId: string): Promise<ArtifactDetail> {
  return request<ArtifactDetail>(`/v1/artifacts/${artifactId}`, {}, accessToken);
}

export function updateSharedArtifact(accessToken: string, artifactId: string, title: string): Promise<ArtifactSummary> {
  return request<ArtifactSummary>(`/v1/artifacts/${artifactId}`, {
    method: "PUT",
    body: JSON.stringify({ title }),
  }, accessToken);
}

export function deleteSharedArtifact(accessToken: string, artifactId: string): Promise<void> {
  return request<void>(`/v1/artifacts/${artifactId}`, { method: "DELETE" }, accessToken);
}

export function getSharedArtifactKind(accessToken: string, artifactId: string): Promise<ArtifactKind> {
  return request<ArtifactKind>(`/v1/artifacts/${artifactId}/kind`, {}, accessToken);
}

export function setSharedArtifactKind(accessToken: string, artifactId: string, kind: string): Promise<ArtifactKind> {
  return request<ArtifactKind>(`/v1/artifacts/${artifactId}/kind`, { method: "PUT", body: JSON.stringify({ kind }) }, accessToken);
}

export function getSharedArtifactLifecycle(accessToken: string, artifactId: string): Promise<ArtifactLifecycle> {
  return request<ArtifactLifecycle>(`/v1/artifacts/${artifactId}/lifecycle`, {}, accessToken);
}

export function updateSharedArtifactLifecycle(accessToken: string, artifactId: string, input: {
  status: ArtifactLifecycle["status"];
  ownerUserId: string | null;
  reviewNote: string;
  supersededByArtifactId: string | null;
}): Promise<ArtifactLifecycle> {
  return request<ArtifactLifecycle>(`/v1/artifacts/${artifactId}/lifecycle`, {
    method: "PUT",
    body: JSON.stringify({
      status: input.status,
      owner_user_id: input.ownerUserId,
      review_note: input.reviewNote,
      superseded_by_artifact_id: input.supersededByArtifactId,
    }),
  }, accessToken);
}

export function listSharedArtifactLifecycleEvents(accessToken: string, artifactId: string): Promise<ArtifactLifecycleEvent[]> {
  return request<ArtifactLifecycleEvent[]>(`/v1/artifacts/${artifactId}/lifecycle/history`, {}, accessToken);
}

export function listSharedArtifactComments(accessToken: string, artifactId: string): Promise<ArtifactComment[]> {
  return request<ArtifactComment[]>(`/v1/artifacts/${artifactId}/comments`, {}, accessToken);
}

export function createSharedArtifactComment(accessToken: string, artifactId: string, body: string): Promise<ArtifactComment> {
  return request<ArtifactComment>(`/v1/artifacts/${artifactId}/comments`, {
    method: "POST",
    body: JSON.stringify({ body }),
  }, accessToken);
}

export function updateSharedArtifactComment(accessToken: string, commentId: string, body: string): Promise<ArtifactComment> {
  return request<ArtifactComment>(`/v1/comments/${commentId}`, {
    method: "PUT",
    body: JSON.stringify({ body }),
  }, accessToken);
}

export function deleteSharedArtifactComment(accessToken: string, commentId: string): Promise<void> {
  return request<void>(`/v1/comments/${commentId}`, { method: "DELETE" }, accessToken);
}

export function getSharedDocumentPreview(accessToken: string, artifactId: string): Promise<DocumentPreview> {
  return request<DocumentPreview>(`/v1/artifacts/${artifactId}/document-preview`, {}, accessToken);
}

export interface ArchiveListing { entries: { name: string; size_bytes: number; opens: boolean }[]; total: number }

export function listSharedArchive(accessToken: string, artifactId: string): Promise<ArchiveListing> {
  return request<ArchiveListing>(`/v1/artifacts/${artifactId}/archive`, {}, accessToken);
}

export function previewSharedArchiveEntry(accessToken: string, artifactId: string, name: string): Promise<DocumentPreview> {
  return request<DocumentPreview>(`/v1/artifacts/${artifactId}/archive-entry?${new URLSearchParams({ name })}`, {}, accessToken);
}

export interface TableRows { sheets: string[]; columns: string[]; rows: string[][]; total: number }

export function getSharedTableRows(accessToken: string, artifactId: string, query: { sheet: number; offset: number; sort?: number; descending?: boolean; filter?: string }): Promise<TableRows> {
  const params = new URLSearchParams({ sheet: String(query.sheet), offset: String(query.offset) });
  if (query.sort !== undefined) { params.set("sort", String(query.sort)); params.set("descending", String(Boolean(query.descending))); }
  if (query.filter) params.set("filter", query.filter);
  return request<TableRows>(`/v1/artifacts/${artifactId}/table-rows?${params}`, {}, accessToken);
}

export interface RenderStatus {
  state: "ready" | "converting" | "failed" | "disabled" | "unsupported";
  message: string | null;
}

/** Asks for the layout-accurate preview; the server starts the conversion if needed. */
export function getSharedRenderStatus(accessToken: string, artifactId: string): Promise<RenderStatus> {
  return request<RenderStatus>(`/v1/artifacts/${artifactId}/rendered-preview/status`, {}, accessToken);
}

export async function downloadSharedRenderedPreview(accessToken: string, artifactId: string): Promise<Blob> {
  const response = await authFetch(`${API_URL}/v1/artifacts/${artifactId}/rendered-preview`, {
    headers: { Authorization: `Bearer ${accessToken}` },
  });
  if (!response.ok) {
    const payload = await response.json().catch(() => null) as { error?: { message?: string } } | null;
    throw new SharedApiError(response.status, payload?.error?.message ?? `The shared API returned ${response.status}.`);
  }
  return response.blob();
}

export function createSharedFileLink(accessToken: string, artifactId: string): Promise<FileLink> {
  return request<FileLink>(`/v1/artifacts/${artifactId}/open-link`, { method: "POST", body: JSON.stringify({}) }, accessToken);
}

/** The stored original file, fetched with the user's session. */
export async function downloadSharedArtifactFile(accessToken: string, artifactId: string): Promise<Blob> {
  const response = await authFetch(`${API_URL}/v1/artifacts/${artifactId}/file`, {
    headers: { Authorization: `Bearer ${accessToken}` },
  });
  if (!response.ok) {
    const payload = await response.json().catch(() => null) as { error?: { message?: string } } | null;
    throw new SharedApiError(response.status, payload?.error?.message ?? `The shared API returned ${response.status}.`);
  }
  return response.blob();
}

/** A file the server builds for the caller. The name comes from its `Content-Disposition`. */
async function downloadBuiltFile(path: string, accessToken: string, fallbackName: string): Promise<{ blob: Blob; filename: string }> {
  const response = await authFetch(`${API_URL}${path}`, {
    headers: { Authorization: `Bearer ${accessToken}` },
  });
  if (!response.ok) {
    const payload = await response.json().catch(() => null) as { error?: { message?: string } } | null;
    throw new SharedApiError(response.status, payload?.error?.message ?? `The shared API returned ${response.status}.`);
  }
  const named = /filename="([^"]+)"/.exec(response.headers.get("Content-Disposition") ?? "");
  return { blob: await response.blob(), filename: named?.[1] ?? fallbackName };
}

/** The workspace as one archive file (owners and administrators). */
export function downloadSharedWorkspaceArchive(accessToken: string, workspaceId: string) {
  return downloadBuiltFile(`/v1/workspaces/${workspaceId}/export`, accessToken, "repomemo-workspace.tar.gz");
}

/** Everything the server holds about the signed-in person, as one JSON file (V0.11.464). */
export function downloadMyData(accessToken: string) {
  return downloadBuiltFile("/v1/me/export", accessToken, "repomemo-my-data.json");
}

/** Reads a workspace archive into a new workspace of the organization, or only checks it (`dryRun`). */
/** How often a background import is asked how far it has got. */
export const IMPORT_POLL_MS = 700;

/**
 * Sends a workspace archive and follows the import to its end (V0.3.20). The archive goes as the request body, which
 * the browser reads from the file as it sends and does not keep in memory; the server answers when it has it, and the
 * checking and the writing run as a job that is asked about until it is done. `onProgress` hears the stages and, while
 * the files are stored, how many bytes are done. A server that answers the request with the result itself (an older
 * one) is understood too.
 */
export async function importSharedWorkspaceArchive(accessToken: string, input: {
  /** Where the new workspace goes, or the workspace the archive is added to. */
  organizationId?: string;
  workspaceId?: string;
  archive: Blob;
  dryRun: boolean;
  name?: string;
  onProgress?: (progress: import("../../types").ArchiveImportProgress) => void;
}): Promise<ArchiveImportReport> {
  const query = new URLSearchParams({ background: "true" });
  if (input.workspaceId) query.set("workspace_id", input.workspaceId);
  else query.set("organization_id", input.organizationId ?? "");
  if (input.dryRun) query.set("dry_run", "true");
  if (input.name?.trim()) query.set("name", input.name.trim());
  input.onProgress?.({ stage: "uploading", current: 0, total: 0 });
  const response = await authFetch(`${API_URL}/v1/workspaces/import?${query}`, {
    method: "POST",
    headers: { Authorization: `Bearer ${accessToken}`, "Content-Type": "application/gzip", Accept: "application/json" },
    body: input.archive,
    credentials: "include",
  });
  const payload = await response.json().catch(() => null) as { error?: { message?: string } } | { job_id?: string } | ArchiveImportReport | null;
  if (!response.ok) {
    const message = payload && "error" in payload ? payload.error?.message : null;
    throw new SharedApiError(response.status, message ?? `The shared API returned ${response.status}.`);
  }
  if (response.status !== 202 || !payload || !("job_id" in payload) || !payload.job_id) return payload as ArchiveImportReport;

  const jobPath = `/v1/workspaces/import/jobs/${payload.job_id}`;
  for (;;) {
    let job: import("../../types").ArchiveImportJob;
    try {
      job = await request<import("../../types").ArchiveImportJob>(jobPath, {}, accessToken);
    } catch (error) {
      if (error instanceof SharedApiError && error.status === 404) {
        throw new SharedApiError(404, "The import is no longer known to the server. Look whether it is there before you try again.");
      }
      throw error;
    }
    input.onProgress?.({ stage: job.stage, current: job.progress_current, total: job.progress_total });
    if (job.status === "failed") throw new SharedApiError(400, job.error ?? "The archive could not be imported.");
    if (job.status === "done" && job.report) return job.report;
    await new Promise((resolve) => window.setTimeout(resolve, IMPORT_POLL_MS));
  }
}

export function listSharedFolders(accessToken: string, workspaceId: string): Promise<Folder[]> {
  return request<Folder[]>(`/v1/workspaces/${workspaceId}/folders`, {}, accessToken);
}

export function createSharedFolder(accessToken: string, workspaceId: string, input: {
  name: string;
  parentId: string | null;
}): Promise<Folder> {
  return request<Folder>(`/v1/workspaces/${workspaceId}/folders`, {
    method: "POST",
    body: JSON.stringify({ name: input.name, parent_id: input.parentId }),
  }, accessToken);
}

export function renameSharedFolder(accessToken: string, workspaceId: string, folderId: string, name: string): Promise<Folder> {
  return request<Folder>(`/v1/workspaces/${workspaceId}/folders/${folderId}`, {
    method: "PATCH",
    body: JSON.stringify({ name }),
  }, accessToken);
}

export function deleteSharedFolder(accessToken: string, workspaceId: string, folderId: string): Promise<void> {
  return request<void>(`/v1/workspaces/${workspaceId}/folders/${folderId}`, { method: "DELETE" }, accessToken);
}

export function moveSharedArtifact(accessToken: string, artifactId: string, folderId: string | null): Promise<ArtifactSummary> {
  return request<ArtifactSummary>(`/v1/artifacts/${artifactId}/folder`, {
    method: "PUT",
    body: JSON.stringify({ folder_id: folderId }),
  }, accessToken);
}

export function createSharedTextArtifact(accessToken: string, workspaceId: string, input: {
  title: string;
  content: string;
  language?: string;
  folder_id?: string | null;
}): Promise<ArtifactSummary> {
  return request<ArtifactSummary>(`/v1/workspaces/${workspaceId}/artifacts/text`, {
    method: "POST",
    body: JSON.stringify(input),
  }, accessToken);
}

/** Files above this arrive in parts of this size (V0.12.150). */
const PART_BYTES = 8 * 1024 * 1024;
/** Attempts in a row that bring nothing before an upload is given up; the waits between them add up to a minute. */
const PART_ATTEMPTS = 7;

/** Sends a large file in parts: after a dropped connection it asks how much has arrived and goes on from there. */
async function uploadInParts(accessToken: string, workspaceId: string, file: File, folderId?: string | null): Promise<ArtifactSummary> {
  type Progress = { id: string; received_bytes: number };
  const { id } = await request<Progress>(`/v1/workspaces/${workspaceId}/uploads`, {
    method: "POST",
    body: JSON.stringify({ filename: file.name, size_bytes: file.size, folder_id: folderId ?? null }),
  }, accessToken);
  let received = 0;
  let failures = 0;
  while (received < file.size) {
    try {
      if (failures) received = (await request<Progress>(`/v1/workspaces/${workspaceId}/uploads/${id}`, {}, accessToken)).received_bytes;
      if (received >= file.size) break;
      const response = await authFetch(`${API_URL}/v1/workspaces/${workspaceId}/uploads/${id}?offset=${received}`, {
        method: "PUT",
        headers: { Accept: "application/json", Authorization: `Bearer ${accessToken}`, "Content-Type": "application/octet-stream" },
        body: file.slice(received, received + PART_BYTES),
      });
      const payload = await response.json().catch(() => null) as { received_bytes?: number; error?: { message?: string } } | null;
      if (!response.ok || payload?.received_bytes === undefined) throw new SharedApiError(response.status, payload?.error?.message ?? `The shared API returned ${response.status}.`);
      received = payload.received_bytes;
      failures = 0;
    } catch (error) {
      // A refusal stays one; a lost connection, a busy server and a part that is still arriving pass.
      const passing = !(error instanceof SharedApiError) || error.status >= 500 || [0, 408, 409, 429].includes(error.status);
      failures += 1;
      if (!passing || failures >= PART_ATTEMPTS) throw error;
      await new Promise((resolve) => setTimeout(resolve, 1000 * 2 ** (failures - 1)));
    }
  }
  return request<ArtifactSummary>(`/v1/workspaces/${workspaceId}/uploads/${id}/finish`, { method: "POST", body: "{}" }, accessToken);
}

export async function uploadSharedArtifact(accessToken: string, workspaceId: string, file: File, folderId?: string | null): Promise<ArtifactSummary> {
  if (file.size > PART_BYTES) return uploadInParts(accessToken, workspaceId, file, folderId);
  const response = await authFetch(`${API_URL}/v1/workspaces/${workspaceId}/artifacts/upload`, {
    method: "POST",
    headers: {
      Accept: "application/json",
      Authorization: `Bearer ${accessToken}`,
      "Content-Type": file.type || "application/octet-stream",
      // Percent-encoded so names outside ASCII survive the header.
      "X-RepoMemo-Filename": encodeURIComponent(file.name),
      ...(folderId ? { "X-RepoMemo-Folder-Id": folderId } : {}),
    },
    body: file,
  });
  const payload = await response.json().catch(() => null) as { error?: { message?: string } } | ArtifactSummary | null;
  if (!response.ok) {
    const message = payload && typeof payload === "object" && "error" in payload
      ? payload.error?.message
      : null;
    throw new SharedApiError(response.status, message ?? `The shared API returned ${response.status}.`);
  }
  return payload as ArtifactSummary;
}

/** Makes an earlier version of a file its current content again, as a new version (V0.3.8). */
export function restoreSharedArtifactVersion(accessToken: string, artifactId: string, version: number): Promise<ArtifactSummary> {
  return request<ArtifactSummary>(`/v1/artifacts/${artifactId}/versions/${version}/restore`, { method: "POST", body: "{}" }, accessToken);
}

/** A new version of a file, into the same artifact (comments, folder and memory links stay). */
/** Every version of an uploaded file, the current one first. */
export function listSharedArtifactVersions(accessToken: string, artifactId: string): Promise<import("../../types").ArtifactVersion[]> {
  return request<import("../../types").ArtifactVersion[]>(`/v1/artifacts/${artifactId}/versions`, {}, accessToken);
}

/** The text of one version, current or earlier. */
export function getSharedArtifactVersionText(accessToken: string, artifactId: string, version: number): Promise<import("../../types").ArtifactVersionText> {
  return request<import("../../types").ArtifactVersionText>(`/v1/artifacts/${artifactId}/versions/${version}`, {}, accessToken);
}

/** Two versions of a file compared line by line. */
export function compareSharedArtifactVersions(accessToken: string, artifactId: string, from: number, to: number): Promise<import("../../types").VersionComparison> {
  return request<import("../../types").VersionComparison>(`/v1/artifacts/${artifactId}/compare?from=${from}&to=${to}`, {}, accessToken);
}

export async function uploadSharedArtifactVersion(accessToken: string, artifactId: string, file: File, expectedUpdatedAt?: string): Promise<ArtifactSummary> {
  const response = await authFetch(`${API_URL}/v1/artifacts/${artifactId}/versions`, {
    method: "POST",
    headers: {
      Accept: "application/json",
      Authorization: `Bearer ${accessToken}`,
      // The state of the file the person started from; a changed file is refused instead of overwritten (V0.6.4).
      ...(expectedUpdatedAt ? { "X-RepoMemo-Expected-Updated-At": expectedUpdatedAt } : {}),
      "Content-Type": file.type || "application/octet-stream",
      "X-RepoMemo-Filename": encodeURIComponent(file.name),
    },
    body: file,
  });
  const payload = await response.json().catch(() => null) as { error?: { message?: string } } | ArtifactSummary | null;
  if (!response.ok) {
    const message = payload && typeof payload === "object" && "error" in payload ? payload.error?.message : null;
    throw new SharedApiError(response.status, message ?? `The shared API returned ${response.status}.`);
  }
  return payload as ArtifactSummary;
}

export function moveSharedFolder(accessToken: string, workspaceId: string, folderId: string, parentId: string | null): Promise<Folder> {
  return request<Folder>(`/v1/workspaces/${workspaceId}/folders/${folderId}/move`, {
    method: "POST",
    body: JSON.stringify({ parent_id: parentId }),
  }, accessToken);
}

/** What moving a folder would do, before it is done (V0.6.24). */
export function previewSharedFolderMove(accessToken: string, workspaceId: string, folderId: string, parentId: string | null): Promise<import("../../types").FolderMovePreview> {
  const query = parentId === null ? "" : `?parent_id=${encodeURIComponent(parentId)}`;
  return request<import("../../types").FolderMovePreview>(`/v1/workspaces/${workspaceId}/folders/${folderId}/move-preview${query}`, {}, accessToken);
}

export interface BulkArtifactsResult {
  done: string[];
  failed: Array<{ artifact_id: string; message: string }>;
}

/** One action over many files; each is handled on its own and the answer lists what was left alone. */
export function bulkSharedArtifacts(accessToken: string, workspaceId: string, input: {
  action: "move" | "delete" | "lifecycle";
  artifactIds: string[];
  folderId?: string | null;
  status?: "active" | "needs_review" | "verified" | "outdated";
}): Promise<BulkArtifactsResult> {
  return request<BulkArtifactsResult>(`/v1/workspaces/${workspaceId}/artifacts/bulk`, {
    method: "POST",
    body: JSON.stringify({
      action: input.action,
      artifact_ids: input.artifactIds,
      folder_id: input.folderId ?? null,
      status: input.status ?? null,
    }),
  }, accessToken);
}

/** Starts re-indexing a workspace (administrators). The server answers `202` with the running job: follow it with `getSharedJob`, or on the event stream. */
export function indexSharedWorkspace(accessToken: string, workspaceId: string): Promise<IndexingJobStatus> {
  return request<IndexingJobStatus>(`/v1/workspaces/${workspaceId}/index`, { method: "POST" }, accessToken);
}

/** Starts re-indexing one file. Answers `202` with the running job, as `indexSharedWorkspace` does. */
export function indexSharedArtifact(accessToken: string, artifactId: string): Promise<IndexingJobStatus> {
  return request<IndexingJobStatus>(`/v1/artifacts/${artifactId}/index`, { method: "POST" }, accessToken);
}

export function getSharedJob(accessToken: string, jobId: string): Promise<IndexingJobStatus> {
  return request<IndexingJobStatus>(`/v1/jobs/${jobId}`, {}, accessToken);
}

const JOB_POLL_MS = 800;

/** Waits for a job the server accepted to leave `running`, polling its row. Resolves with the finished job. */
export async function waitForSharedJob(
  accessToken: string,
  job: IndexingJobStatus,
  isCancelled: () => boolean = () => false,
): Promise<IndexingJobStatus> {
  let current = job;
  while ((current.status === "running" || current.status === "pending") && !isCancelled()) {
    await new Promise((resolve) => setTimeout(resolve, JOB_POLL_MS));
    current = await getSharedJob(accessToken, current.id);
  }
  return current;
}

/** Administrator-only view of the stored index chunks of one artifact. */
export function listSharedArtifactChunks(accessToken: string, artifactId: string): Promise<Chunk[]> {
  return request<Chunk[]>(`/v1/artifacts/${artifactId}/chunks`, {}, accessToken);
}

export function getSharedRetrievalFacets(accessToken: string, workspaceId: string): Promise<import("../../types").RetrievalFacets> {
  return request<import("../../types").RetrievalFacets>(`/v1/workspaces/${workspaceId}/retrieval-facets`, {}, accessToken);
}

export interface WorkspaceSearch {
  query: string;
  artifactTypes?: ArtifactType[];
  languages?: string[];
  sourceIds?: string[];
  limit?: number;
  /** Evidence states to search; empty hides outdated and superseded evidence. */
  lifecycleStatuses?: string[];
  folderId?: string | null;
  /** `YYYY-MM-DD` */
  modifiedAfter?: string | null;
  modifiedBefore?: string | null;
  /** Part of the author's name in the document's own properties. */
  author?: string | null;
  /** `YYYY-MM-DD`, by the document's own properties. */
  documentAfter?: string | null;
  documentBefore?: string | null;
  /** Only files that carry this label. */
  labelId?: string | null;
  /** Part of the title or the path. */
  name?: string | null;
  /** `comments`, `tasks` or `cards`: only files that have some. */
  has?: string | null;
  /** Every passage of this file that matches. */
  artifactId?: string;
  /** Correct no word. */
  exact?: boolean;
  /** First results while someone types: by words only. */
  typing?: boolean;
  /** `relevance` (the default), `date` or `name`. */
  sort?: string;
  /** A search made on purpose, kept in the person's history. */
  remember?: boolean;
  /** The query is a text to find the neighbours of, leaving out the file it is from. */
  similar?: boolean;
  exceptArtifactId?: string;
  signal?: AbortSignal;
}

function searchBody(input: WorkspaceSearch) {
  return JSON.stringify({
    query: input.query,
    artifact_types: input.artifactTypes ?? [],
    languages: input.languages ?? [],
    source_ids: input.sourceIds ?? [],
    limit: input.limit ?? 20,
    lifecycle_statuses: input.lifecycleStatuses ?? [],
    folder_id: input.folderId || null,
    modified_after: input.modifiedAfter || null,
    modified_before: input.modifiedBefore || null,
    author: input.author?.trim() || null,
    document_after: input.documentAfter || null,
    document_before: input.documentBefore || null,
    label_id: input.labelId || null,
    name: input.name?.trim() || null,
    has: input.has || null,
    exact: input.exact ?? false,
    typing: input.typing ?? false,
    artifact_id: input.artifactId ?? null,
    sort: input.sort ?? null,
    remember: input.remember ?? false,
    similar: input.similar ?? false,
    except_artifact_id: input.exceptArtifactId ?? null,
  });
}

/** The caller's own recent and frequent searches of a workspace. */
export function getSharedSearchHistory(accessToken: string, workspaceId: string): Promise<import("../../types").SearchHistory> {
  return request<import("../../types").SearchHistory>(`/v1/workspaces/${workspaceId}/search/history`, {}, accessToken);
}

export function getSharedSearchHealth(accessToken: string, workspaceId: string): Promise<import("../../types").SearchHealth> {
  return request<import("../../types").SearchHealth>(`/v1/workspaces/${workspaceId}/search/health`, {}, accessToken);
}

export function clearSharedSearchHistory(accessToken: string, workspaceId: string): Promise<void> {
  return request<void>(`/v1/workspaces/${workspaceId}/search/history`, { method: "DELETE" }, accessToken);
}

/** How many results each file type, language and source (by name) would give. */
export function getSharedSearchCounts(accessToken: string, workspaceId: string, input: WorkspaceSearch): Promise<import("../../types").SearchCounts> {
  return request<import("../../types").SearchCounts>(`/v1/workspaces/${workspaceId}/search/counts`, { method: "POST", signal: input.signal, body: searchBody(input) }, accessToken);
}

/** The filters and words that, dropped alone, give a search without results some. */
export function getSharedSearchObstacles(accessToken: string, workspaceId: string, input: WorkspaceSearch): Promise<{ filters: string[]; words: string[] }> {
  return request<{ filters: string[]; words: string[] }>(`/v1/workspaces/${workspaceId}/search/obstacles`, { method: "POST", signal: input.signal, body: searchBody(input) }, accessToken);
}

export function searchSharedWorkspace(accessToken: string, workspaceId: string, input: WorkspaceSearch): Promise<{ results: SearchResult[]; semanticAvailable: boolean | null; timedOut: boolean; searchedFor: string | null }> {
  let semanticAvailable: boolean | null = null;
  let timedOut = false;
  let searchedFor: string | null = null;
  return request<SearchResult[]>(`/v1/workspaces/${workspaceId}/search`, {
    method: "POST",
    signal: input.signal,
    body: searchBody(input),
  }, accessToken, (response) => {
    const state = response.headers.get("x-repomemo-semantic-search");
    semanticAvailable = state === "available" ? true : state === "unavailable" ? false : null;
    timedOut = response.headers.get("x-repomemo-query-state") === "timed_out";
    // JSON, since a header holds no accents.
    searchedFor = JSON.parse(response.headers.get("x-repomemo-searched-for") ?? "null") as string | null;
  }).then((results) => ({ results, semanticAvailable, timedOut, searchedFor }));
}

/** Searches every workspace the account can read; results are merged by score and name their workspace. */
export function searchAllWorkspaces(accessToken: string, input: {
  query: string;
  workspaceIds?: string[];
  limit?: number;
  /** Only these kinds of file (V0.3.12). */
  artifactTypes?: string[];
  /** Only files in these languages or formats. */
  languages?: string[];
  /** Only evidence updated on or after this day (YYYY-MM-DD) … */
  modifiedAfter?: string;
  /** … and on or before this one. */
  modifiedBefore?: string;
  /** Also look in memory cards; they are left out when a type or a language is given. */
  memoryCards?: boolean;
}): Promise<import("../../types").CrossSearchResponse> {
  return request<import("../../types").CrossSearchResponse>("/v1/search", {
    method: "POST",
    body: JSON.stringify({
      query: input.query,
      workspace_ids: input.workspaceIds ?? [],
      limit: input.limit ?? 20,
      artifact_types: input.artifactTypes ?? [],
      languages: input.languages ?? [],
      modified_after: input.modifiedAfter || null,
      modified_before: input.modifiedBefore || null,
      memory_cards: input.memoryCards ?? true,
    }),
  }, accessToken);
}

/** The closest file or symbol name to a search that found nothing. */
export function getSharedSearchSuggestion(accessToken: string, workspaceId: string, query: string): Promise<{ did_you_mean: string | null }> {
  return request<{ did_you_mean: string | null }>(`/v1/workspaces/${workspaceId}/search/suggestion?q=${encodeURIComponent(query)}`, {}, accessToken);
}

/** The files that name a symbol outside its definition. */
export function getSharedSymbolUsages(accessToken: string, workspaceId: string, name: string): Promise<SymbolUsage[]> {
  return request<SymbolUsage[]>(`/v1/workspaces/${workspaceId}/symbols/usages?q=${encodeURIComponent(name)}`, {}, accessToken);
}

/** Where code symbols whose name or comment holds `query` are defined. */
export function searchSharedSymbols(accessToken: string, workspaceId: string, query: string): Promise<SymbolSearchResult[]> {
  return request<SymbolSearchResult[]>(`/v1/workspaces/${workspaceId}/symbols?q=${encodeURIComponent(query)}`, {}, accessToken);
}

/** The text a revision's citation pointed at, or the exact reason it cannot be shown (V0.6.10). */
export function getSharedCitedSource(accessToken: string, cardId: string, revision: number, index: number): Promise<import("../../types").CitedSource> {
  return request<import("../../types").CitedSource>(`/v1/memory-cards/${cardId}/revisions/${revision}/source?index=${index}`, {}, accessToken);
}

/** Deleted memory cards and uploaded files that can still be put back (V0.6.15). */
export function listSharedTrash(accessToken: string, workspaceId: string): Promise<import("../../types").TrashItem[]> {
  return request<import("../../types").TrashItem[]>(`/v1/workspaces/${workspaceId}/trash`, {}, accessToken);
}

export function restoreSharedTrashItem(accessToken: string, workspaceId: string, trashId: string): Promise<import("../../types").TrashRestoreResult> {
  return request<import("../../types").TrashRestoreResult>(`/v1/workspaces/${workspaceId}/trash/${trashId}/restore`, { method: "POST" }, accessToken);
}

/** Removes an item for good; administrators only. */
export function purgeSharedTrashItem(accessToken: string, workspaceId: string, trashId: string): Promise<void> {
  return request<void>(`/v1/workspaces/${workspaceId}/trash/${trashId}`, { method: "DELETE" }, accessToken);
}

/** How a search is read: its words, its signs, and what the workspace adds. */
export function getSharedSearchReading(accessToken: string, workspaceId: string, query: string): Promise<import("../../types").SearchReading> {
  return request<import("../../types").SearchReading>(`/v1/workspaces/${workspaceId}/search/reading?q=${encodeURIComponent(query)}`, {}, accessToken);
}

/** How far the vectors of search by meaning are; administrators only. */
export function getSharedEmbeddingProgress(accessToken: string, workspaceId: string): Promise<import("../../types").EmbeddingProgress> {
  return request<import("../../types").EmbeddingProgress>(`/v1/workspaces/${workspaceId}/embedding`, {}, accessToken);
}

/** Stops embedding, or lets it go on. */
export function stopSharedEmbedding(accessToken: string, workspaceId: string, stopped: boolean): Promise<import("../../types").EmbeddingProgress> {
  return request<import("../../types").EmbeddingProgress>(`/v1/workspaces/${workspaceId}/embedding`, { method: "PUT", body: JSON.stringify({ stopped }) }, accessToken);
}

/** Whether files are described in a few sentences, and how far that is; administrators only. */
export function getSharedDigestSettings(accessToken: string, workspaceId: string): Promise<import("../../types").DigestSettings> {
  return request<import("../../types").DigestSettings>(`/v1/workspaces/${workspaceId}/digests`, {}, accessToken);
}

export function setSharedDigests(accessToken: string, workspaceId: string, enabled: boolean): Promise<import("../../types").DigestSettings> {
  return request<import("../../types").DigestSettings>(`/v1/workspaces/${workspaceId}/digests`, { method: "PUT", body: JSON.stringify({ enabled }) }, accessToken);
}

/** The files and memory cards on the subject of a file, with what they share. */
export function getSharedRelated(accessToken: string, artifactId: string): Promise<import("../../types").RelatedItem[]> {
  return request<import("../../types").RelatedItem[]>(`/v1/artifacts/${artifactId}/related`, {}, accessToken);
}

/** The names that several files are about, with those files. */
export function getSharedNames(accessToken: string, workspaceId: string): Promise<import("../../types").NameInFiles[]> {
  return request<import("../../types").NameInFiles[]>(`/v1/workspaces/${workspaceId}/names`, {}, accessToken);
}

/** What a folder holds, in a few sentences; null when it has not been described. */
export function getSharedFolderDigest(accessToken: string, workspaceId: string, folderId: string): Promise<import("../../types").FileDigest | null> {
  return request<import("../../types").FileDigest | null>(`/v1/workspaces/${workspaceId}/folders/${folderId}/digest`, {}, accessToken);
}

/** What a file says in a few sentences; null when it has not been described. */
export function getSharedFileDigest(accessToken: string, artifactId: string): Promise<import("../../types").FileDigest | null> {
  return request<import("../../types").FileDigest | null>(`/v1/artifacts/${artifactId}/digest`, {}, accessToken);
}

/** What the index read in a file, or a passage of it with the ones beside it. */
export function readSharedPassages(accessToken: string, artifactId: string, around?: string): Promise<import("../../types").ReadPassage[]> {
  return request<import("../../types").ReadPassage[]>(`/v1/artifacts/${artifactId}/passages${around ? `?around=${encodeURIComponent(around)}` : ""}`, {}, accessToken);
}

/** What comes first for a search; every pinned result without one, for administrators. */
export function listSharedSearchPins(accessToken: string, workspaceId: string, query = ""): Promise<import("../../types").SearchPin[]> {
  return request<import("../../types").SearchPin[]>(`/v1/workspaces/${workspaceId}/search-pins?q=${encodeURIComponent(query)}`, {}, accessToken);
}

/** Puts a file or a memory card first for a search; administrators only. */
export function addSharedSearchPin(accessToken: string, workspaceId: string, query: string, target: { artifact_id: string } | { memory_card_id: string }): Promise<void> {
  return request<void>(`/v1/workspaces/${workspaceId}/search-pins`, { method: "POST", body: JSON.stringify({ query, ...target }) }, accessToken);
}

export function deleteSharedSearchPin(accessToken: string, workspaceId: string, pinId: string): Promise<void> {
  return request<void>(`/v1/workspaces/${workspaceId}/search-pins/${pinId}`, { method: "DELETE" }, accessToken);
}

/** Counts that a pinned result was opened. */
export function openSharedSearchPin(accessToken: string, workspaceId: string, pinId: string): Promise<void> {
  return request<void>(`/v1/workspaces/${workspaceId}/search-pins/${pinId}/open`, { method: "POST" }, accessToken);
}

/** The questions the workspace checks its search with; administrators only, as are the three below. */
export function listSharedSearchChecks(accessToken: string, workspaceId: string): Promise<import("../../types").SearchCheck[]> {
  return request<import("../../types").SearchCheck[]>(`/v1/workspaces/${workspaceId}/search-checks`, {}, accessToken);
}

export function addSharedSearchCheck(accessToken: string, workspaceId: string, query: string, artifactId: string): Promise<import("../../types").SearchCheck[]> {
  return request<import("../../types").SearchCheck[]>(`/v1/workspaces/${workspaceId}/search-checks`, { method: "POST", body: JSON.stringify({ query, artifact_id: artifactId }) }, accessToken);
}

export function deleteSharedSearchCheck(accessToken: string, workspaceId: string, checkId: string): Promise<void> {
  return request<void>(`/v1/workspaces/${workspaceId}/search-checks/${checkId}`, { method: "DELETE" }, accessToken);
}

export function runSharedSearchChecks(accessToken: string, workspaceId: string): Promise<import("../../types").SearchCheck[]> {
  return request<import("../../types").SearchCheck[]>(`/v1/workspaces/${workspaceId}/search-checks/run`, { method: "POST" }, accessToken);
}

/** Tells the workspace's owners that a question went unanswered or a result did not help (V0.6.25). The search on the page is not touched. */
export function submitSharedSearchFeedback(accessToken: string, workspaceId: string, input: { kind: "no_answer" | "unhelpful_result"; query: string; artifactId?: string; note?: string }): Promise<import("../../types").SearchFeedback> {
  return request<import("../../types").SearchFeedback>(`/v1/workspaces/${workspaceId}/search-feedback`, {
    method: "POST",
    body: JSON.stringify({ kind: input.kind, query: input.query, artifact_id: input.artifactId ?? null, note: input.note ?? "" }),
  }, accessToken);
}

/** The requests the caller may see: all of them for an owner or administrator, their own for anyone else. */
export function listSharedSearchFeedback(accessToken: string, workspaceId: string, status?: "open" | "resolved" | "declined"): Promise<import("../../types").SearchFeedback[]> {
  return request<import("../../types").SearchFeedback[]>(`/v1/workspaces/${workspaceId}/search-feedback${status ? `?status=${status}` : ""}`, {}, accessToken);
}

/** Answers a request with a memory card or a file, or declines it; administrators only. */
export function resolveSharedSearchFeedback(accessToken: string, workspaceId: string, feedbackId: string, input: { resolution: "evidence" | "memory_card" | "declined"; targetId?: string; note?: string }): Promise<import("../../types").SearchFeedback> {
  return request<import("../../types").SearchFeedback>(`/v1/workspaces/${workspaceId}/search-feedback/${feedbackId}/resolve`, {
    method: "POST",
    body: JSON.stringify({ resolution: input.resolution, target_id: input.targetId ?? null, note: input.note ?? "" }),
  }, accessToken);
}
