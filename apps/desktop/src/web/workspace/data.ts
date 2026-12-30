import {
  getSharedGlossary, getSharedReviewQueue, getSharedRetrievalFacets, getSharedWorkspaceActivityCalendar, getSharedWorkspaceCapabilities, getSharedWorkspaceMetrics,
  getSharedTemplate, getSharedWorkspaceOverview, getSharedWorkspaceTemplate, listSharedArtifactWindow, listSharedCollaborationTasks, listSharedFolders, listSharedIndexFailures,
  listSharedMemoryCards, listSharedSavedSearches, listSharedTemplates, listSharedWorkspaceActivity, listSharedWorkspaceAiProviders,
  listSharedWorkspaceJobs, listSharedWorkspaceMembers, querySharedArtifactPage, querySharedArtifacts, ARTIFACT_WINDOW,
} from "../../lib/sharedApi";
import { DEFAULT_PAGE_SIZE } from "../../components/ui/pagination";
import { categoryKinds, documentCategory, DOCUMENT_KIND } from "../../lib/evidenceView";
import { type FileCategory } from "../constants";
import { useCallback, useEffect, useRef, useState, type SetStateAction } from "react";
import { listSharedTaskPage, listSharedTaskViews, type TaskListFilters, type TaskPageResult } from "../../lib/sharedApi";
import { serverKeys, workspaceKeys } from "../../lib/queryClient";
import { useServerState } from "../../lib/useServerState";
import {
  type ArtifactIndexFailure, type ArtifactSummary, type CollaborationTask, type Folder, type IndexingJobStatus,
  type GlossaryTerm, type MemoryCardSummary, type RetrievalFacets, type ReviewQueue, type SavedSearch, type SharedAiProviderSettings, type TemplateDetail, type TemplateSummary,
  type WorkspaceActivityCalendar, type WorkspaceActivityEvent, type WorkspaceCapabilities, type WorkspaceMember,
  type TaskView, type WorkspaceMetrics, type WorkspaceOverview, type WorkspaceTemplateView,
} from "../../types";

/**
 * The server state of one workspace, as hooks over the query cache. A page and
 * its sections call the same hook with the same arguments and share one entry:
 * the cache fetches once and every reader sees the same data.
 */

/**
 * What waits for the person in the workspace's review queue (V0.3.10), shared by the Review tab's count and the
 * Review page. It is fetched again every minute while a page of the workspace is open; the page also writes its
 * own answer here after it reads or changes the queue. `null` until it arrives.
 */
export function useReviewQueue(accessToken: string, workspaceId: string, enabled = true) {
  return useServerState<ReviewQueue | null>({
    key: workspaceKeys.review(workspaceId), fetch: () => getSharedReviewQueue(accessToken, workspaceId), initial: null, enabled,
    staleTime: 30_000, refetchInterval: 60_000,
  });
}

export function useCapabilities(accessToken: string, workspaceId: string) {
  return useServerState<WorkspaceCapabilities | null>({
    key: workspaceKeys.capabilities(workspaceId), fetch: () => getSharedWorkspaceCapabilities(accessToken, workspaceId), initial: null,
  });
}

/** The template the workspace uses, where it came from and what it asks of the pages (V0.2.169). `null` until it arrives. */
export function useTemplate(accessToken: string, workspaceId: string, enabled = true) {
  return useServerState<WorkspaceTemplateView | null>({
    key: workspaceKeys.template(workspaceId), fetch: () => getSharedWorkspaceTemplate(accessToken, workspaceId), initial: null, enabled,
  });
}

/** A template of the catalogue as a person looks at it before choosing it (V0.2.177); `null` until it arrives. */
export function useTemplateDetail(accessToken: string, templateId: string, enabled = true) {
  return useServerState<TemplateDetail | null>({
    key: serverKeys.template(templateId), fetch: () => getSharedTemplate(accessToken, templateId), initial: null, enabled, staleTime: 5 * 60_000,
  });
}

/** The templates the server offers, `general` first; empty until they arrive. */
export function useTemplateCatalogue(accessToken: string, enabled = true) {
  return useServerState<TemplateSummary[]>({
    key: serverKeys.templates(), fetch: () => listSharedTemplates(accessToken), initial: [], enabled, staleTime: 5 * 60_000,
  });
}

export function useOverview(accessToken: string, workspaceId: string) {
  return useServerState<WorkspaceOverview | null>({
    key: workspaceKeys.overview(workspaceId), fetch: () => getSharedWorkspaceOverview(accessToken, workspaceId), initial: null,
  });
}

export function useMetrics(accessToken: string, workspaceId: string) {
  return useServerState<WorkspaceMetrics | null>({
    key: workspaceKeys.metrics(workspaceId), fetch: () => getSharedWorkspaceMetrics(accessToken, workspaceId), initial: null,
  });
}

/** The newest files of the workspace (one page) and how many files it has in all. */
export type ArtifactWindow = { items: ArtifactSummary[]; total: number; nextCursor?: string | null };

/**
 * The files a workspace page holds: the newest `ARTIFACT_WINDOW`, one request, which a live event
 * fetches again as one page. `[files, setFiles, query, total]`: when `total` is more than the files,
 * the others are reached with `useArtifactSearch`. The setter changes the files only.
 */
export function useArtifacts(accessToken: string, workspaceId: string, enabled = true) {
  const [held, setHeld, query] = useServerState<ArtifactWindow>({
    key: workspaceKeys.artifacts(workspaceId), fetch: () => listSharedArtifactWindow(accessToken, workspaceId), initial: { items: [], total: 0 }, enabled,
  });
  const setItems = useCallback((next: SetStateAction<ArtifactSummary[]>) => {
    setHeld((current) => ({ items: typeof next === "function" ? next(current.items) : next, total: current.total }));
  }, [setHeld]);
  return [held.items, setItems, query, held.total] as const;
}

/** What the evidence section shows: one page of a folder, or of the whole ledger when a name or a type is chosen. */
export interface EvidenceView {
  query: string;
  categories: FileCategory[];
  /** A folder, `null` for the top level, `undefined` for anywhere. */
  folderId: string | null | undefined;
  documentsOnly: boolean;
  /** Only the files that carry this label; empty for every file. */
  labelId?: string;
  /** The list's order (V0.11.365); the newest change first without one. */
  sort?: { by: "title" | "size" | "modified"; descending: boolean };
  page: number;
}

/** One page (24 files) of an evidence view, cut by the server. Any change to the workspace's files refetches it. */
export function useEvidencePage(accessToken: string, workspaceId: string, view: EvidenceView) {
  const documentCategories = view.categories.filter((category) => documentCategory(category));
  // The documents view with only file types that are not documents shows nothing; the server is not asked.
  const empty = view.documentsOnly && view.categories.length > 0 && documentCategories.length === 0;
  const chosen = view.documentsOnly ? documentCategories : view.categories;
  const kinds = chosen.length ? chosen.flatMap(categoryKinds) : view.documentsOnly ? [DOCUMENT_KIND] : [];
  const filterKey = JSON.stringify([workspaceId, view.query, chosen, view.folderId, view.documentsOnly, view.labelId ?? "", view.sort ?? null]);
  const [cursorState, setCursorState] = useState<{ key: string; values: (string | null)[] }>({ key: filterKey, values: [null] });
  const cursor = cursorState.key === filterKey ? cursorState.values[view.page] ?? null : null;
  const response = useServerState<ArtifactWindow>({
    key: [...workspaceKeys.artifacts(workspaceId), "evidence", { ...view, categories: chosen }],
    fetch: () => querySharedArtifactPage(accessToken, workspaceId, {
      query: view.query, kinds, folderId: view.folderId, labelId: view.labelId, ledgerOnly: true, limit: DEFAULT_PAGE_SIZE, offset: cursor ? 0 : view.page * DEFAULT_PAGE_SIZE, cursor, sort: view.sort?.by, descending: view.sort?.descending,
    }),
    initial: { items: [], total: 0 },
    enabled: !empty,
  });
  useEffect(() => {
    const nextCursor = response[0].nextCursor;
    if (!nextCursor) return;
    setCursorState((current) => {
      const values = current.key === filterKey ? current.values : [null];
      if (values[view.page + 1] === nextCursor) return current;
      const updated = values.slice(0, view.page + 1);
      updated[view.page + 1] = nextCursor;
      return { key: filterKey, values: updated };
    });
  }, [filterKey, response[0].nextCursor, view.page]);
  return response;
}

/** The files whose name or path holds `text`, from the server, newest first: how a workspace with more files than a page is searched. */
export function useArtifactSearch(accessToken: string, workspaceId: string, text: string, enabled: boolean) {
  return useServerState<ArtifactSummary[]>({
    key: [...workspaceKeys.artifacts(workspaceId), "search", text],
    fetch: () => querySharedArtifacts(accessToken, workspaceId, { query: text, limit: ARTIFACT_WINDOW }),
    initial: [],
    enabled: enabled && text.length > 0,
    keepPrevious: true,
  });
}

/**
 * The files a picker offers: the newest ones while nothing is typed, and the server's matches for what
 * is typed, so a file of any age can be chosen. `find` and `known` also answer for files chosen earlier
 * and no longer listed. `[search]` goes to the picker's `onSearch`.
 */
export function useArtifactPicker(accessToken: string, workspaceId: string, enabled = true) {
  const [newest, , query] = useArtifacts(accessToken, workspaceId, enabled);
  const [text, search] = useState("");
  const [matches] = useArtifactSearch(accessToken, workspaceId, text, enabled && text.length > 0);
  const seen = useRef(new Map<string, ArtifactSummary>());
  for (const artifact of [...newest, ...matches]) seen.current.set(artifact.id, artifact);
  const files = text ? matches : newest;
  const find = useCallback((id: string) => seen.current.get(id), []);
  const known = useCallback(() => [...seen.current.values()], []);
  return { files, search, find, known, query };
}

export function useIndexFailures(accessToken: string, workspaceId: string) {
  return useServerState<Record<string, ArtifactIndexFailure>>({
    key: workspaceKeys.indexFailures(workspaceId),
    fetch: async () => Object.fromEntries((await listSharedIndexFailures(accessToken, workspaceId)).map((failure) => [failure.artifact_id, failure])),
    initial: {},
  });
}

export function useFolders(accessToken: string, workspaceId: string) {
  return useServerState<Folder[]>({
    key: workspaceKeys.folders(workspaceId), fetch: () => listSharedFolders(accessToken, workspaceId), initial: [],
  });
}

/** The workspace's approved glossary terms, for the pages that show definitions on hover (V0.11.302). */
export function useGlossaryTerms(accessToken: string, workspaceId: string): GlossaryTerm[] {
  const [terms] = useServerState<GlossaryTerm[]>({
    key: workspaceKeys.glossary(workspaceId), fetch: () => getSharedGlossary(accessToken, workspaceId), initial: [], staleTime: 60_000,
  });
  return terms;
}

export function useMemoryCards(accessToken: string, workspaceId: string) {
  return useServerState<MemoryCardSummary[]>({
    key: workspaceKeys.memoryCards(workspaceId), fetch: () => listSharedMemoryCards(accessToken, workspaceId), initial: [],
  });
}

export function useRetrievalFacets(accessToken: string, workspaceId: string) {
  return useServerState<RetrievalFacets | null>({
    key: workspaceKeys.facets(workspaceId), fetch: () => getSharedRetrievalFacets(accessToken, workspaceId), initial: null,
  });
}

/** Running jobs seed the live progress; the stream keeps them current. */
export function useRunningJobs(accessToken: string, workspaceId: string) {
  return useServerState<IndexingJobStatus[]>({
    key: workspaceKeys.runningJobs(workspaceId),
    fetch: () => listSharedWorkspaceJobs(accessToken, workspaceId, "running").catch(() => [] as IndexingJobStatus[]),
    initial: [],
  });
}

export function useMembers(accessToken: string, workspaceId: string, enabled: boolean) {
  return useServerState<WorkspaceMember[]>({
    key: workspaceKeys.members(workspaceId), fetch: () => listSharedWorkspaceMembers(accessToken, workspaceId), initial: [], enabled,
  });
}

export function useAiProviders(accessToken: string, workspaceId: string, enabled: boolean) {
  return useServerState<SharedAiProviderSettings[]>({
    key: workspaceKeys.aiProviders(workspaceId), fetch: () => listSharedWorkspaceAiProviders(accessToken, workspaceId), initial: [], enabled,
  });
}

export function useActivity(accessToken: string, workspaceId: string, enabled: boolean) {
  return useServerState<WorkspaceActivityEvent[]>({
    key: workspaceKeys.activity(workspaceId), fetch: () => listSharedWorkspaceActivity(accessToken, workspaceId), initial: [], enabled,
  });
}

export function useActivityCalendar(accessToken: string, workspaceId: string, enabled: boolean) {
  return useServerState<WorkspaceActivityCalendar | null>({
    key: workspaceKeys.activityCalendar(workspaceId), fetch: () => getSharedWorkspaceActivityCalendar(accessToken, workspaceId), initial: null, enabled,
  });
}

export function useTasks(accessToken: string, workspaceId: string, enabled: boolean) {
  return useServerState<CollaborationTask[]>({
    key: workspaceKeys.tasks(workspaceId), fetch: () => listSharedCollaborationTasks(accessToken, workspaceId), initial: [], enabled,
  });
}

/** One page of the Tasks tab (V0.11.7): the filters and the page are part of the key, so each page is cached on its own and a change to any task refreshes the ones on screen. */
export function useTaskPage(accessToken: string, workspaceId: string, filters: TaskListFilters, pageIndex: number) {
  const empty: TaskPageResult = { tasks: [], total: 0, limit: DEFAULT_PAGE_SIZE, offset: 0, next_offset: null };
  return useServerState<TaskPageResult>({
    key: [...workspaceKeys.tasks(workspaceId), "page", filters, pageIndex],
    fetch: () => listSharedTaskPage(accessToken, workspaceId, filters, { limit: DEFAULT_PAGE_SIZE, offset: pageIndex * DEFAULT_PAGE_SIZE }),
    initial: empty,
    keepPrevious: true,
  });
}

/** The task views the person may use (V0.11.8): their own and the workspace's shared ones. */
export function useTaskViews(accessToken: string, workspaceId: string) {
  return useServerState<TaskView[]>({
    key: workspaceKeys.taskViews(workspaceId), fetch: () => listSharedTaskViews(accessToken, workspaceId), initial: [],
  });
}

export function useSavedSearches(accessToken: string, workspaceId: string, enabled: boolean) {
  return useServerState<SavedSearch[]>({
    key: workspaceKeys.savedSearches(workspaceId), fetch: () => listSharedSavedSearches(accessToken, workspaceId), initial: [], enabled,
  });
}
