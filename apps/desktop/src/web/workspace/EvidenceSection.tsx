import { type FormEvent, useEffect, useMemo, useRef, useState , type ReactNode } from "react";
import * as MenuPrimitive from "@radix-ui/react-dropdown-menu";
import { BreadcrumbTrail, type Crumb } from "../../components/ui/breadcrumb-trail";
import { SkeletonList } from "../../components/ui/skeleton";
import { FilterChips, FilterMenu } from "../../components/ui/filter-menu";
import { SelectionBar } from "../../components/ui/selection-bar";
import { WarningCircleIcon as AlertCircle, LockKeyIcon as LockIcon, BookIcon as Book, FileTextIcon as FileText, FolderIcon, FolderSimplePlusIcon as FolderPlus, FolderSimpleIcon as FolderMove, GridFourIcon as Grid, ListIcon as List, PencilSimpleIcon as Pencil, LockKeyIcon as Shield, TrashIcon as Trash, UploadSimpleIcon as Upload, CaretDownIcon, CheckSquareIcon as SelectIcon, CheckIcon, SortAscendingIcon as SortIcon, RowsIcon as TilesIcon, ArrowLeftIcon as BackIcon, ArrowRightIcon as ForwardIcon, ArrowClockwiseIcon as ReloadIcon } from "@phosphor-icons/react";
import { bulkSharedArtifacts, deleteSharedRepository, syncSharedRepository, type BulkArtifactsResult, moveSharedFolder, createSharedFolder, createSharedTextArtifact, deleteSharedArtifact, deleteSharedFolder, moveSharedArtifact, renameSharedFolder, uploadSharedArtifact } from "../../lib/sharedApi";
import { type ArtifactSummary, type Folder } from "../../types";
import { Button } from "../../components/ui/button";
import { PanelHeading } from "../../components/ui/panel-heading";
import { Checkbox } from "../../components/ui/checkbox";
import { FolderMovePreviewNote } from "../../components/FolderMovePreviewNote";
import { EmptyState } from "../../components/ui/empty-state";
import { Field } from "../../components/ui/field";
import { paginate, Pagination } from "../../components/ui/pagination";
import { ActionMenu } from "../../components/ui/action-menu";
import { Dialog, DialogCancel } from "../../components/ui/dialog";
import { SearchField } from "../../components/ui/search-field";
import { Input } from "../../components/ui/input";
import { Truncate } from "../../components/ui/truncate";
import { DOCUMENT_ACCEPT, isDocumentArtifact } from "../../lib/documents";
import { DocumentViewer, RichNoteEditor } from "../lazy";
import { showToast } from "../../components/ui/toast";
import { undoFailure, undoTrash } from "../../lib/undo";
import { discardDraft, loadDraft, saveDraft } from "../../lib/drafts";
import { sharedApiUrl } from "../../lib/sharedApi";
import { type ArtifactViewMode, type FileCategory, type ItemDialog, MAX_FOLDER_DEPTH, UPLOAD_CONCURRENCY, UPLOAD_EXTENSIONS, type UploadProgress } from "../constants";
import { FolderDigestNote } from "../FileDigestPanel";
import { apiMessage, artifactKindLabel, documentKindLabel, fileCategory, formatBytes } from "../format";
import { type ZipEntry, zipEntries } from "../../lib/unzip";
import { selectUploads } from "../../lib/uploadFilter";
import { useUnsavedChanges } from "../../lib/unsavedChanges";
import { submitHint } from "../../lib/submitShortcut";
import { parseRoute, routePath } from "../router";
import { fileCategoryIcon } from "../common";
import { useEvidencePage, useFolders, useIndexFailures, useTemplate } from "./data";
import { useTaskLabels } from "../TaskLabels";
import { Dropdown } from "../../components/ui/dropdown";
import { defaultLedgerView, orderedFileCategories } from "../templateEvidence";
import { type WorkspacePage, sectionState } from "./page";
import { ICON_SIZE } from "../../components/ui/icon";
import { onNewNoteRequest, takeNewNoteRequest } from "../../lib/assistantBridge";
import { LinkSimpleIcon as LinkFolderIcon, GitBranchIcon as LinkRepositoryIcon } from "@phosphor-icons/react";
import type { RepoSource } from "../../types";
import { useRepositories } from "../repositories/useRepositories";
import { LinkFolderDialog, LinkRepositoryDialog } from "./LinkDialogs";
import { LINKED_ORDERS, LinkedEntries, LinkedFolderCard, useLinkedListing } from "./LinkedFolder";
import { linkedId, linkedLocation } from "../../lib/folderTree";
import { useConfirm } from "../../components/ui/confirm-dialog";
import { useToolbarKeys } from "../../lib/useToolbarKeys";
import { DropHint, useFileDrop } from "../../components/useFileDrop";
import { FilePicker } from "../../components/ui/file-picker";
import { SHORT_NAME_CHARS } from "../../lib/limits";

/** The orders a person can choose for the files; the newest change first is the server's own. */
/** One value, so what is computed from it is not computed again at each render. */
const NO_FILES: ArtifactSummary[] = [];

const ORDERS: Record<string, { label: string; sort?: { by: "title" | "size" | "modified"; descending: boolean } }> = {
  newest: { label: "Newest first" },
  oldest: { label: "Oldest first", sort: { by: "modified", descending: false } },
  name: { label: "Name, A to Z", sort: { by: "title", descending: false } },
  largest: { label: "Largest first", sort: { by: "size", descending: true } },
  smallest: { label: "Smallest first", sort: { by: "size", descending: false } },
};
/** The ways the ledger can be drawn. */
const VIEWS: Record<ArtifactViewMode, { label: string; icon: typeof Grid }> = {
  grid: { label: "Grid", icon: Grid },
  tiles: { label: "Tiles", icon: TilesIcon },
  list: { label: "List", icon: List },
};

const plural = (count: number, one: string, many = `${one}s`) => `${count} ${count === 1 ? one : many}`;

/** The ids of some folders and of everything below them. */
function withSubfolders(from: Folder[], all: Folder[]): Set<string> {
  const below = new Set(from.map((folder) => folder.id));
  for (let size = -1; size !== below.size;) {
    size = below.size;
    for (const folder of all) if (folder.parent_id && below.has(folder.parent_id)) below.add(folder.id);
  }
  return below;
}

/** What an open linked folder holds. `top` is its source at the folder's top, where what the last sync left out is said: it is shown nowhere else. */
function linkedSummary(inside: { files: unknown[]; folders: unknown[] }, search: string, top: RepoSource | undefined): string {
  if (search.trim()) return `${plural(inside.files.length, "file")} matching the search`;
  const left = top?.last_report?.skipped_by_reason ?? [];
  return [
    plural(inside.folders.length, "folder"),
    plural(inside.files.length, "file"),
    ...(left.length ? [`left out: ${left.map((skip) => `${skip.count} ${skip.reason}`).join(", ")}`] : []),
  ].join(" · ");
}

export function EvidenceSection({ page }: { page: WorkspacePage }) {
  const { accessToken, workspace, workspaceId, canWrite, isSubmitting, setIsSubmitting, setError, load, onOpenArtifact, indexingStalled, liveStatus } = page;
  const { section } = page;
  // The note and the upload each open in a dialog.
  const [adding, setAdding] = useState<"note" | "upload" | null>(null);
  // Linking a folder or a repository; a repository may come with the path the folder's check found.
  const [linking, setLinking] = useState<"folder" | { repository: string } | null>(null);
  const confirm = useConfirm();
  const linked = useRepositories(accessToken, workspaceId, () => void load());
  const afterLink = (repository: RepoSource, jobId: string | undefined) => {
    linked.track(repository.id, jobId);
    setLinking(null);
    showToast("success", `Linked ${repository.name}. The first sync has started.`);
    void linked.load();
  };
  const bulkToolbar = useToolbarKeys<HTMLDivElement>();
  // "New note" from the command palette opens the note's dialog, its title ready (V0.3.13).
  useEffect(() => {
    if (section !== "evidence" || !canWrite) return;
    const openEditor = () => {
      if (!takeNewNoteRequest(workspaceId)) return;
      setAdding("note");
    };
    openEditor();
    return onNewNoteRequest(openEditor);
  }, [section, canWrite, workspaceId]);
  const isEvidenceView = page.section === "evidence";
  const isDocumentsView = page.section === "documents";
  const useS = sectionState(page.store, "evidence");
  const [artifactQuery, setArtifactQuery] = useS("artifactQuery", "");
  const [artifactTypes, setArtifactTypes] = useS<FileCategory[]>("artifactTypes", []);
  const [artifactPage, setArtifactPage] = useS("artifactPage", 0);
  const [artifactViewMode, setArtifactViewMode] = useS<ArtifactViewMode>("artifactViewMode", "grid");
  const [noteTitle, setNoteTitle] = useS("noteTitle", "");
  const [noteContent, setNoteContent] = useS("noteContent", "");
  // The note draft stays while the person moves between sections of this workspace.
  useUnsavedChanges(Boolean(noteTitle.trim() || noteContent.trim()), {
    keepsOn: (to) => { const route = parseRoute(to.split("?")[0]); return route.name === "workspace" && route.workspaceId === page.workspaceId; },
    subject: "the note you are writing",
  });
  // A note being written survives a reload or a failed save in this tab (V0.6.5); storing it is still the person's act.
  const noteDraftScope = { server: sharedApiUrl, userId: page.session.user.id };
  const noteDraftId = page.workspaceId;
  useEffect(() => {
    const draft = loadDraft<{ title: string; content: string }>(noteDraftScope, "note", noteDraftId);
    if (draft && !noteTitle.trim() && !noteContent.trim()) {
      setNoteTitle(draft.value.title);
      setNoteContent(draft.value.content);
      showToast("success", "Restored the note you were writing. It has not been stored.");
    }
  }, [noteDraftId]);
  useEffect(() => {
    if (!noteTitle.trim() && !noteContent.trim()) { discardDraft(noteDraftScope, "note", noteDraftId); return; }
    const timer = window.setTimeout(() => saveDraft(noteDraftScope, "note", noteDraftId, { title: noteTitle, content: noteContent }), 400);
    return () => window.clearTimeout(timer);
  }, [noteTitle, noteContent, noteDraftId]);
  const [uploadFiles, setUploadFiles] = useS<File[]>("uploadFiles", []);
  const [uploadProgress, setUploadProgress] = useS<UploadProgress | null>("uploadProgress", null);
  const [selectedDocumentId, setSelectedDocumentId] = useS<string | null>("selectedDocumentId", null);
  const [currentFolderId, setCurrentFolderId] = useS<string | null>("currentFolderId", null);
  // Inside a linked folder the same value names the source and the path, so Back and Forward go through both.
  const sources = isEvidenceView ? (linked.repositories ?? []).filter((source) => source.folder) : [];
  const linkedAt = isEvidenceView ? linkedLocation(currentFolderId) : null;
  const linkedSource = linkedAt ? sources.find((source) => source.id === linkedAt.sourceId) : undefined;
  const ownFolderId = linkedAt ? null : currentFolderId;
  const [newFolderOpen, setNewFolderOpen] = useS("newFolderOpen", false);
  const [newFolderName, setNewFolderName] = useS("newFolderName", "");
  const [itemDialog, setItemDialog] = useS<ItemDialog | null>("itemDialog", null);
  const [renameValue, setRenameValue] = useS("renameValue", "");
  const [moveTarget, setMoveTarget] = useS<string | null>("moveTarget", null);
  // Several files at once: pick them, then move, change their state or delete them together.
  const [selecting, setSelecting] = useS("selecting", false);
  const [selectedIds, setSelectedIds] = useS<Set<string>>("selectedIds", new Set());
  const [reviewIntent, setReviewIntent] = useState<{ status: "verified" | "needs_review" | "outdated"; artifacts: ArtifactSummary[] } | null>(null);
  const [reviewResult, setReviewResult] = useState<{ result: BulkArtifactsResult; artifacts: ArtifactSummary[] } | null>(null);
  // The server cuts the page on screen: the files of the folder open (or of the whole ledger while a name or a
  // file type is chosen), the name typed (after a short pause), the types and the page.
  const [artifactLabel, setArtifactLabel] = useS("artifactLabel", "");
  const [labels] = useTaskLabels(accessToken, workspaceId);
  // A label that was deleted or merged away stops filtering.
  const labelId = labels.some((label) => label.id === artifactLabel) ? artifactLabel : "";
  const hasArtifactFilters = Boolean(artifactQuery.trim() || artifactTypes.length || labelId);
  const [searchedText, setSearchedText] = useState("");
  useEffect(() => {
    const timer = window.setTimeout(() => setSearchedText(artifactQuery.trim()), 250);
    return () => window.clearTimeout(timer);
  }, [artifactQuery]);
  // The order of the files, sorted by the server so it holds across pages (V0.11.365).
  const [artifactOrder, setArtifactOrder] = useS<keyof typeof ORDERS>("artifactOrder", "newest");
  const [evidencePage, , evidenceQuery] = useEvidencePage(accessToken, workspaceId, {
    query: searchedText,
    categories: artifactTypes,
    folderId: isEvidenceView && !(searchedText || artifactTypes.length || labelId) ? ownFolderId : undefined,
    labelId,
    documentsOnly: isDocumentsView,
    sort: ORDERS[artifactOrder]?.sort,
    page: artifactPage,
  });
  const pagedArtifacts = linkedAt ? NO_FILES : evidencePage.items;
  const artifactTotal = linkedAt ? 0 : evidencePage.total;
  // Files met on any page, so a selection that spans pages can still be acted on.
  const seenArtifacts = useRef(new Map<string, ArtifactSummary>());
  for (const artifact of pagedArtifacts) seenArtifacts.current.set(artifact.id, artifact);
  const selectedArtifacts = () => [...selectedIds].map((id) => seenArtifacts.current.get(id)).filter((artifact): artifact is ArtifactSummary => Boolean(artifact));
  const [indexFailures] = useIndexFailures(accessToken, workspaceId);
  const [template] = useTemplate(accessToken, workspaceId);
  const typeLabels = template?.labels.artifact_types;
  // The ledger opens in the template's view until the person picks one themselves; their choice then stays.
  const [viewChosen, setViewChosen] = useS("artifactViewChosen", false);
  const templateView = defaultLedgerView(template?.evidence);
  useEffect(() => { if (!viewChosen) setArtifactViewMode(templateView); }, [setArtifactViewMode, templateView, viewChosen]);
  const chooseViewMode = (mode: ArtifactViewMode) => { setViewChosen(true); setArtifactViewMode(mode); };
  const fileCategories = orderedFileCategories(template?.evidence);
  // The filters behind *Filters* that are on, each a chip that turns it off (V0.11.364).
  const evidenceFilters = [
    ...artifactTypes.map((type) => ({ key: `type:${type}`, label: `Type: ${fileCategories.find((option) => option.value === type)?.label ?? type}`, onRemove: () => setArtifactTypes(artifactTypes.filter((other) => other !== type)) })),
    ...(labelId ? [{ key: "label", label: `Label: ${labels.find((label) => label.id === labelId)?.name ?? "a label"}`, onRemove: () => setArtifactLabel("") }] : []),
  ];
  const [folders, setFolders, foldersQuery] = useFolders(accessToken, workspaceId);
  // The folders visited, for *Back* and *Forward*, as a file browser keeps them.
  const [visited, setVisited] = useS<{ back: Array<string | null>; forward: Array<string | null> }>("visitedFolders", { back: [], forward: [] });
  // A search belongs to where it was typed: it does not follow into or out of a linked folder.
  const showFolder = (id: string | null) => {
    if (linkedAt || linkedLocation(id)) setArtifactQuery("");
    setCurrentFolderId(id);
  };
  const openFolder = (id: string | null) => {
    if (id === currentFolderId) return;
    setVisited({ back: [...visited.back, currentFolderId], forward: [] });
    showFolder(id);
  };
  // A folder deleted since it was visited is stepped over.
  const stillThere = (id: string | null) => id === null || folders.some((folder) => folder.id === id) || sources.some((source) => source.id === linkedLocation(id)?.sourceId);
  const backTo = visited.back.filter(stillThere);
  const forwardTo = visited.forward.filter(stillThere);
  const goBack = () => {
    setVisited({ back: backTo.slice(0, -1), forward: [...forwardTo, currentFolderId] });
    showFolder(backTo[backTo.length - 1]);
  };
  const goForward = () => {
    setVisited({ back: [...backTo, currentFolderId], forward: forwardTo.slice(0, -1) });
    showFolder(forwardTo[forwardTo.length - 1]);
  };
  // What the open folder holds, everything below it counted; repositories are not counted as files.
  const [everything] = useEvidencePage(accessToken, workspaceId, { query: "", categories: [], folderId: undefined, documentsOnly: isDocumentsView, page: 0 });
  // shortcut: below the top level the repositories are told apart among the first page of them only; count them on the server past that.
  const [repositories] = useEvidencePage(accessToken, workspaceId, { query: "", categories: ["repository"], folderId: undefined, documentsOnly: false, page: 0 });
  const linkedOrder = LINKED_ORDERS.find((order) => order === artifactOrder) ?? "name";
  const inside = useLinkedListing(accessToken, linkedSource, linkedAt?.path ?? "", linkedAt ? artifactQuery : "", linkedOrder);
  // A linked folder that has been unlinked is left for the top of the ledger.
  const linkIsGone = Boolean(linkedAt && linked.repositories && !linkedSource);
  useEffect(() => { if (linkIsGone) setCurrentFolderId(null); }, [linkIsGone, setCurrentFolderId]);
  const syncLinked = async (source: RepoSource) => {
    try {
      const { job } = await syncSharedRepository(accessToken, source.id);
      linked.track(source.id, job?.id);
      await linked.load();
    } catch (error) { showToast("error", apiMessage(error, "The sync could not be started.")); }
  };
  const unlink = async (source: RepoSource) => {
    if (!await confirm({ title: `Unlink ${source.name}?`, description: "What RepoMemo indexed from it leaves the workspace, comments on those files included. Nothing on disk is touched.", action: "Unlink", danger: true })) return;
    try {
      await deleteSharedRepository(accessToken, source.id);
      showToast("success", `Unlinked ${source.name}.`);
      await linked.load();
      await load();
    } catch (error) { showToast("error", apiMessage(error, "The folder could not be unlinked.")); }
  };
  const reload = () => { void evidenceQuery.refetch(); void foldersQuery.refetch(); void linked.load(); if (linkedSource) void inside.query.refetch(); };
  useEffect(() => { setArtifactPage(0); }, [artifactQuery, artifactTypes, labelId, currentFolderId, section, workspace.workspace.id]);
  const hasFolderFilters = !linkedAt && Boolean(artifactQuery.trim() || artifactTypes.length || labelId);
  const folderById = useMemo(() => new Map(folders.map((folder) => [folder.id, folder])), [folders]);
  const folderPath = useMemo(() => {
    const path: Folder[] = [];
    let cursor = ownFolderId ? folderById.get(ownFolderId) : undefined;
    while (cursor) {
      path.unshift(cursor);
      cursor = cursor.parent_id ? folderById.get(cursor.parent_id) : undefined;
    }
    return path;
  }, [ownFolderId, folderById]);
  const isOwnListing = isEvidenceView && !linkedAt && !hasFolderFilters;
  const visibleFolders = useMemo(
    () => isOwnListing ? folders.filter((folder) => (folder.parent_id ?? null) === currentFolderId) : [],
    [currentFolderId, folders, isOwnListing],
  );
  const folderItemCounts = useMemo(() => {
    const counts = new Map<string, number>();
    // A folder's items: the files directly in it (counted by the server) and its subfolders.
    for (const folder of folders) {
      counts.set(folder.id, (counts.get(folder.id) ?? 0) + folder.file_count);
      if (folder.parent_id) counts.set(folder.parent_id, (counts.get(folder.parent_id) ?? 0) + 1);
    }
    return counts;
  }, [folders]);
  const activeFolderId = isEvidenceView ? ownFolderId : null;
  // Repository files are browsed in the Repositories section, not the ledger.
  const documentArtifacts = useMemo(() => isDocumentsView ? pagedArtifacts : [], [isDocumentsView, pagedArtifacts]);
  const selectedDocument = documentArtifacts.find((artifact) => artifact.id === selectedDocumentId) ?? null;
  useEffect(() => {
    if (!isDocumentsView) {
      return;
    }

    setSelectedDocumentId((current) =>
      current && documentArtifacts.some((artifact) => artifact.id === current)
        ? current
        : documentArtifacts[0]?.id ?? null,
    );
  }, [documentArtifacts, isDocumentsView]);

  async function addNote(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!noteContent.trim()) { setError("Write something in the note body before storing it."); return; }
    setIsSubmitting(true); setError(null);
    try {
      await createSharedTextArtifact(accessToken, workspace.workspace.id, {
        title: noteTitle,
        content: noteContent,
        language: "Note",
        folder_id: activeFolderId,
      });
      setNoteTitle(""); setNoteContent("");
      discardDraft(noteDraftScope, "note", noteDraftId);
      setAdding(null);
      await load();
      showToast("success", "Note stored. It is indexed in the background.");
    } catch (requestError) { setError(apiMessage(requestError)); } finally { setIsSubmitting(false); }
  }

  /** Keeps the files the upload accepts and says why the others are left out.
   *  Files from a chosen folder keep their folder path (`webkitRelativePath`). */
  async function chooseUploadFiles(list: FileList | null) {
    setUploadFiles(await acceptedUploads(Array.from(list ?? [])));
  }

  /** A ZIP archive gives the files it holds, in a folder of its name (V0.14.57). */
  async function acceptedUploads(chosen: File[]): Promise<File[]> {
    const list: Array<File | ZipEntry> = [];
    for (const file of chosen) {
      if (!/\.zip$/i.test(file.name)) { list.push(file); continue; }
      try { list.push(...await zipEntries(file)); } catch (zipError) { showToast("error", (zipError as Error).message); }
    }
    const { kept, unsupported, tooLarge, ignored } = selectUploads(list, isDocumentsView);
    const notes = [
      unsupported ? `${unsupported} of an unsupported type` : "",
      tooLarge ? `${tooLarge} over 10 MiB` : "",
      ignored ? `${ignored} in hidden, dependency or build folders` : "",
    ].filter(Boolean);
    if (notes.length) showToast("warning", `${notes.join(", ")} left out.`);
    const files: File[] = [];
    for (const file of kept) {
      try { files.push("open" in file ? await file.open() : file); } catch (zipError) { showToast("error", (zipError as Error).message); }
    }
    return files;
  }

  /** Dropped files go through the same filters, limits and progress as chosen ones, into the folder named or the one open. */
  async function dropFiles(list: File[], folderId?: string) {
    if (isSubmitting) { showToast("warning", "Wait for the current upload to finish."); return; }
    const files = await acceptedUploads(list);
    if (files.length) void uploadAll(files, folderId);
  }

  /** Finds or creates the folder chain for a file chosen inside a folder,
   *  below the folder being viewed. Deeper levels than allowed go into the
   *  deepest folder that fits. */
  async function uploadFolderFor(file: File, created: Map<string, string>, known: Folder[], into: string | null): Promise<string | null> {
    const segments = (file.webkitRelativePath || "").split("/").slice(0, -1);
    let parentId = into;
    const room = MAX_FOLDER_DEPTH - (activeFolderId ? folderPath.length : 0);
    for (let index = 0; index < Math.min(segments.length, Math.max(0, room)); index += 1) {
      const key = segments.slice(0, index + 1).join("/");
      const cached = created.get(key);
      if (cached) { parentId = cached; continue; }
      const name = segments[index].slice(0, 80);
      const existing = known.find((folder) => (folder.parent_id ?? null) === parentId && folder.name === name);
      const folder = existing ?? await createSharedFolder(accessToken, workspace.workspace.id, { name, parentId });
      if (!existing) known.push(folder);
      created.set(key, folder.id);
      parentId = folder.id;
    }
    return parentId;
  }

  async function submitUpload(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const form = event.currentTarget;
    if (!uploadFiles.length) return;
    if (await uploadAll(uploadFiles)) {
      setUploadFiles([]);
      form.reset();
      setAdding(null);
    }
  }

  /** Uploads `files` below `folderId` (the open folder when not given). Resolves to false when it could not start. */
  async function uploadAll(files: File[], folderId?: string): Promise<boolean> {
    let finished = false;
    setIsSubmitting(true); setError(null);
    setUploadProgress({ done: 0, total: files.length, failed: 0 });
    const failures: string[] = [];
    let lastDocument: ArtifactSummary | null = null;
    let uploaded = 0;
    try {
      // Folders are created one at a time first, so parallel uploads never
      // race to create the same one.
      const created = new Map<string, string>();
      const known = [...folders];
      const targets: Array<{ file: File; folderId: string | null }> = [];
      for (const file of files) targets.push({ file, folderId: await uploadFolderFor(file, created, known, folderId ?? activeFolderId) });
      if (created.size) setFolders(known);
      let next = 0;
      const worker = async () => {
        while (next < targets.length) {
          const { file, folderId } = targets[next++];
          try {
            const artifact = await uploadSharedArtifact(accessToken, workspace.workspace.id, file, folderId);
            uploaded += 1;
            if (isDocumentArtifact(artifact)) lastDocument = artifact;
          } catch (requestError) {
            failures.push(`${file.name}: ${apiMessage(requestError)}`);
          }
          setUploadProgress({ done: uploaded + failures.length, total: targets.length, failed: failures.length });
        }
      };
      await Promise.all(Array.from({ length: Math.min(UPLOAD_CONCURRENCY, targets.length) }, worker));
      const uploadedDocument = lastDocument as ArtifactSummary | null;
      if (isDocumentsView && uploadedDocument) setSelectedDocumentId(uploadedDocument.id);
      finished = true;
      await load();
      if (uploaded) showToast("success", uploaded === 1 ? "File uploaded. It is indexed in the background." : `${uploaded} files uploaded. They are indexed in the background.`);
      if (failures.length) setError(failures.length === 1 ? failures[0] : `${failures.length} files were not uploaded. ${failures.slice(0, 3).join(" · ")}${failures.length > 3 ? " …" : ""}`);
    } catch (requestError) { setError(apiMessage(requestError)); } finally { setIsSubmitting(false); setUploadProgress(null); }
    return finished;
  }

  function toggleArtifactType(type: FileCategory) {
    setArtifactTypes((current) => current.includes(type)
      ? current.filter((currentType) => currentType !== type)
      : [...current, type]);
  }

  async function addFolder(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setIsSubmitting(true); setError(null);
    try {
      const folder = await createSharedFolder(accessToken, workspace.workspace.id, { name: newFolderName, parentId: currentFolderId });
      setFolders((current) => [...current, folder]);
      setNewFolderName(""); setNewFolderOpen(false);
      showToast("success", `Folder "${folder.name}" created.`);
    } catch (requestError) { setError(apiMessage(requestError)); } finally { setIsSubmitting(false); }
  }

  function openItemDialog(next: ItemDialog) {
    setError(null);
    if (next.kind === "rename-folder") setRenameValue(next.folder.name);
    if (next.kind === "move-file") setMoveTarget(next.artifact.folder_id ?? null);
    if (next.kind === "move-folder") setMoveTarget(next.folder.parent_id ?? null);
    if (next.kind === "move-files") setMoveTarget(null);
    setItemDialog(next);
  }

  /** The folder and everything below it, with the number of files inside. */
  function folderSubtree(rootId: string) {
    const ids = new Set([rootId]);
    let grew = true;
    while (grew) {
      grew = false;
      for (const folder of folders) {
        if (folder.parent_id && ids.has(folder.parent_id) && !ids.has(folder.id)) { ids.add(folder.id); grew = true; }
      }
    }
    const files = folders.filter((folder) => ids.has(folder.id)).reduce((sum, folder) => sum + folder.file_count, 0);
    return { ids, files, subfolders: ids.size - 1 };
  }

  async function runItemAction(action: () => Promise<void>) {
    setIsSubmitting(true); setError(null);
    try { await action(); setItemDialog(null); } catch (requestError) { setError(apiMessage(requestError)); } finally { setIsSubmitting(false); }
  }

  const renameFolderAction = (folder: Folder) => runItemAction(async () => {
    const renamed = await renameSharedFolder(accessToken, workspace.workspace.id, folder.id, renameValue);
    setFolders((current) => current.map((entry) => entry.id === renamed.id ? renamed : entry));
    showToast("success", "Folder renamed.");
  });

  const deleteFolderAction = (folder: Folder) => runItemAction(async () => {
    const { ids } = folderSubtree(folder.id);
    await deleteSharedFolder(accessToken, workspace.workspace.id, folder.id);
    if (currentFolderId && ids.has(currentFolderId)) setCurrentFolderId(folder.parent_id);
    await load();
    showToast("success", `Folder "${folder.name}" deleted.`);
  });

  const deleteFileAction = (artifact: ArtifactSummary) => runItemAction(async () => {
    await deleteSharedArtifact(accessToken, artifact.id);
    if (selectedDocumentId === artifact.id) setSelectedDocumentId(null);
    await load();
    showToast("success", `"${artifact.title}" deleted.`, undoTrash(accessToken, workspace.workspace.id, "artifact", artifact.title));
  });

  const moveFileAction = (artifact: ArtifactSummary) => runItemAction(async () => {
    const previousFolder = artifact.folder_id ?? null;
    await moveSharedArtifact(accessToken, artifact.id, moveTarget);
    await load();
    showToast("success", moveTarget ? `Moved to ${folderById.get(moveTarget)?.name ?? "folder"}.` : "Moved to the top level.", {
      label: "Undo",
      run: async () => {
        try {
          await moveSharedArtifact(accessToken, artifact.id, previousFolder);
          await load();
          showToast("success", "Moved back.");
        } catch (error) {
          showToast("error", undoFailure(error));
        }
      },
    });
  });

  const moveFolderAction = (folder: Folder) => runItemAction(async () => {
    const moved = await moveSharedFolder(accessToken, workspace.workspace.id, folder.id, moveTarget);
    setFolders((current) => current.map((entry) => entry.id === moved.id ? moved : entry));
    showToast("success", moveTarget ? `Moved to ${folderById.get(moveTarget)?.name ?? "folder"}.` : "Moved to the top level.", {
      label: "Undo",
      run: async () => {
        try {
          const back = await moveSharedFolder(accessToken, workspace.workspace.id, folder.id, folder.parent_id ?? null);
          setFolders((current) => current.map((entry) => entry.id === back.id ? back : entry));
          showToast("success", "Moved back.");
        } catch (error) {
          showToast("error", undoFailure(error));
        }
      },
    });
  });

  /** One action over the selected files; those that could not be handled are reported, the rest done. */
  const bulkAction = (input: { action: "move" | "delete" | "lifecycle"; folderId?: string | null; status?: "active" | "needs_review" | "verified" | "outdated" }) => runItemAction(async () => {
    const result = await bulkSharedArtifacts(accessToken, workspace.workspace.id, { ...input, artifactIds: [...selectedIds] });
    if (result.failed.length) {
      showToast("warning", `${result.done.length} done, ${result.failed.length} left alone: ${result.failed[0].message}`);
    } else {
      showToast("success", `${result.done.length} ${result.done.length === 1 ? "file" : "files"} updated.`);
    }
    setSelectedIds(new Set());
    setSelecting(false);
    await load();
  });

  const reviewStatusLabel = (status: "verified" | "needs_review" | "outdated") => status.replace(/_/g, " ");
  const previewReview = (status: "verified" | "needs_review" | "outdated") => {
    setReviewResult(null);
    setReviewIntent({ status, artifacts: selectedArtifacts() });
  };
  const applyReview = () => {
    if (!reviewIntent) return;
    const { status, artifacts } = reviewIntent;
    void runItemAction(async () => {
      const result = await bulkSharedArtifacts(accessToken, workspaceId, { action: "lifecycle", status, artifactIds: [...new Set(artifacts.map((artifact) => artifact.id))] });
      setReviewResult({ result, artifacts });
      setSelectedIds(new Set(result.failed.map((failure) => failure.artifact_id)));
      setSelecting(result.failed.length > 0);
      setReviewIntent(null);
      await load();
      showToast(result.failed.length ? "warning" : "success", `${result.done.length} reviewed; ${result.failed.length} failed.`);
    });
  };

  function toggleSelected(artifactId: string) {
    setSelectedIds((current) => {
      const next = new Set(current);
      if (!next.delete(artifactId)) next.add(artifactId);
      return next;
    });
  }

  const folderPickerRows = (() => {
    const hidden = itemDialog?.kind === "move-folder" ? folderSubtree(itemDialog.folder.id).ids : new Set<string>();
    const rows: Array<{ folder: Folder; depth: number }> = [];
    const walk = (parentId: string | null, depth: number) => {
      for (const folder of folders.filter((entry) => (entry.parent_id ?? null) === parentId && !hidden.has(entry.id))) {
        rows.push({ folder, depth });
        walk(folder.id, depth + 1);
      }
    };
    walk(null, 0);
    return rows;
  })();

  const itemDialogs = (() => {
    if (!itemDialog) return null;
    const busy = isSubmitting;
    if (itemDialog.kind === "rename-folder") {
      const { folder } = itemDialog;
      return <Dialog footer={<><DialogCancel onClick={() => setItemDialog(null)} /><Button busy={busy} disabled={!renameValue.trim()} type="submit" variant="main">Rename</Button></>} onClose={() => setItemDialog(null)} onSubmit={() => { if (renameValue.trim()) void renameFolderAction(folder); }} open title="Rename folder">
        <Field label="Folder name"><Input maxLength={SHORT_NAME_CHARS} onChange={(event) => setRenameValue(event.target.value)} value={renameValue} /></Field>
      </Dialog>;
    }
    if (itemDialog.kind === "delete-folder") {
      const { folder } = itemDialog;
      const { files, subfolders } = folderSubtree(folder.id);
      const contents = files || subfolders
        ? `This also permanently deletes ${files} ${files === 1 ? "file" : "files"} and ${subfolders} ${subfolders === 1 ? "subfolder" : "subfolders"} inside it.`
        : "The folder is empty.";
      return <Dialog description={<>Delete the folder <strong>{folder.name}</strong>? {contents} This cannot be undone.</>} footer={<><DialogCancel onClick={() => setItemDialog(null)} /><Button busy={busy} onClick={() => void deleteFolderAction(folder)} variant="danger">Delete folder</Button></>} onClose={() => setItemDialog(null)} open title="Delete folder" />;
    }
    if (itemDialog.kind === "delete-file") {
      const { artifact } = itemDialog;
      return <Dialog description={<>Permanently delete <strong>{artifact.title}</strong> and its index? Links to it from memory cards are removed too. This cannot be undone.</>} footer={<><DialogCancel onClick={() => setItemDialog(null)} /><Button busy={busy} onClick={() => void deleteFileAction(artifact)} variant="danger">Delete file</Button></>} onClose={() => setItemDialog(null)} open title="Delete file" />;
    }
    if (itemDialog.kind === "delete-files") {
      const { artifacts: chosen } = itemDialog;
      return <Dialog description={<>Permanently delete <strong>{chosen.length} {chosen.length === 1 ? "file" : "files"}</strong> and their indexes? Links to them from memory cards are removed too. This cannot be undone.</>} footer={<><DialogCancel onClick={() => setItemDialog(null)} /><Button busy={busy} onClick={() => void bulkAction({ action: "delete" })} variant="danger">Delete {chosen.length} {chosen.length === 1 ? "file" : "files"}</Button></>} onClose={() => setItemDialog(null)} open title="Delete files" />;
    }
    const subject = itemDialog.kind === "move-folder" ? itemDialog.folder : itemDialog.kind === "move-files" ? null : itemDialog.artifact;
    const unchanged = itemDialog.kind === "move-folder"
      ? moveTarget === (itemDialog.folder.parent_id ?? null)
      : itemDialog.kind === "move-files" ? false : moveTarget === (itemDialog.artifact.folder_id ?? null);
    const run = () => itemDialog.kind === "move-folder"
      ? moveFolderAction(itemDialog.folder)
      : itemDialog.kind === "move-files" ? bulkAction({ action: "move", folderId: moveTarget }) : moveFileAction(itemDialog.artifact);
    const name = subject ? ("title" in subject ? subject.title : subject.name) : `${selectedIds.size} selected files`;
    return <Dialog description={<>Choose where to put <strong>{name}</strong>.</>} footer={<><DialogCancel onClick={() => setItemDialog(null)} /><Button busy={busy} disabled={unchanged} onClick={() => void run()} variant="main">Move here</Button></>} onClose={() => setItemDialog(null)} open title="Move to folder">
      <div className="rm-option-list rm-option-list-box" role="group" aria-label="Destination folder">
        <button aria-pressed={moveTarget === null} className="rm-option" onClick={() => setMoveTarget(null)} type="button"><FolderIcon size={ICON_SIZE.md} /> All evidence (top level)</button>
        {folderPickerRows.map(({ folder, depth }) => <button aria-pressed={moveTarget === folder.id} className="rm-option" key={folder.id} onClick={() => setMoveTarget(folder.id)} style={{ paddingLeft: 10 + (depth + 1) * 16 }} type="button"><FolderIcon size={ICON_SIZE.md} /> {folder.name}</button>)}
      </div>
      {itemDialog.kind === "move-folder" ? <FolderMovePreviewNote accessToken={accessToken} folderId={itemDialog.folder.id} parentId={moveTarget} workspaceId={workspace.workspace.id} /> : null}
    </Dialog>;
  })();

  const fileDrop = useFileDrop(canWrite && !linkedAt, (list) => void dropFiles(list));

  // Where the ledger is: the folders down to the open one, each step opening its own.
  const ledger = routePath({ name: "workspace", workspaceId, section: isDocumentsView ? "documents" : "evidence" });
  const pathCrumbs: Crumb[] = [
    { label: isDocumentsView ? "All documents" : "All evidence", href: ledger, onClick: () => openFolder(null) },
    ...(isEvidenceView && !hasFolderFilters ? folderPath.map((folder) => ({ label: folder.name, href: ledger, onClick: () => openFolder(folder.id) })) : []),
    ...(linkedAt && linkedSource ? [
      { label: linkedSource.name, href: ledger, onClick: () => openFolder(linkedId(linkedSource.id)) },
      ...linkedAt.path.split("/").filter(Boolean).map((name, index, names) => ({ label: name, href: ledger, onClick: () => openFolder(linkedId(linkedSource.id, names.slice(0, index + 1).join("/"))) })),
    ] : []),
    ...(hasFolderFilters ? [{ label: "Search results" }] : []),
  ];

  const ViewIcon = VIEWS[artifactViewMode].icon;
  // The linked folders stand with the folders at the top of the ledger.
  const linkedHere = currentFolderId === null && !hasFolderFilters ? sources : [];
  const summary = (() => {
    if (linkedAt) return linkedSummary(inside, artifactQuery, linkedAt.path ? undefined : linkedSource);
    if (!isEvidenceView || hasFolderFilters) return `${plural(artifactTotal, "file")}${hasArtifactFilters ? " matching filters" : ""}`;
    const below = withSubfolders(visibleFolders, folders);
    const repositoryCount = currentFolderId === null ? repositories.total : repositories.items.filter((item) => item.folder_id === currentFolderId || below.has(item.folder_id ?? "")).length;
    const all = currentFolderId === null ? everything.total : artifactTotal + folders.filter((folder) => below.has(folder.id)).reduce((sum, folder) => sum + folder.file_count, 0);
    return [
      `${plural(visibleFolders.length, "folder")}${below.size > visibleFolders.length ? ` (${below.size} with subfolders)` : ""}`,
      plural(Math.max(all - repositoryCount, 0), "file"),
      ...(repositoryCount ? [plural(repositoryCount, "repository", "repositories")] : []),
      ...(linkedHere.length ? [plural(linkedHere.length, "linked folder")] : []),
    ].join(" · ");
  })();

  return (
          <section className="shared-detail-panel rm-drop-zone" {...fileDrop.props}>
            {fileDrop.dragging ? <DropHint>{isDocumentsView ? "Drop to upload documents" : "Drop to upload files"}</DropHint> : null}
            <div className="shared-artifact-browser">
              {itemDialogs}
              {reviewIntent ? <Dialog description={<>Review the selection before marking it <strong>{reviewStatusLabel(reviewIntent.status)}</strong>. Each item keeps its review history.</>} footer={<><DialogCancel onClick={() => setReviewIntent(null)} /><Button busy={isSubmitting} onClick={applyReview} variant="main">Mark {reviewIntent.artifacts.length} {reviewIntent.artifacts.length === 1 ? "item" : "items"} {reviewStatusLabel(reviewIntent.status)}</Button></>} onClose={() => setReviewIntent(null)} open title="Review selected evidence"><ul className="shared-bulk-review-list">{reviewIntent.artifacts.map((artifact) => <li key={artifact.id}><strong>{artifact.title}</strong><span>{artifact.path}</span></li>)}</ul></Dialog> : null}
              {/* Laid out as a file browser: where you are and the search, then what you can do, then how many there are. */}
              <div className="shared-browser-bar">
                <div className="shared-browser-line">
                  <Button aria-label="Back" className="shared-browser-step" disabled={!isEvidenceView || hasFolderFilters || !backTo.length} onClick={goBack} type="button" variant="secondary"><BackIcon size={ICON_SIZE.md} /></Button>
                  <Button aria-label="Forward" className="shared-browser-step" disabled={!isEvidenceView || hasFolderFilters || !forwardTo.length} onClick={goForward} type="button" variant="secondary"><ForwardIcon size={ICON_SIZE.md} /></Button>
                  <Button aria-label="Reload" busy={evidenceQuery.isFetching} className="shared-browser-step" onClick={reload} type="button" variant="secondary">{evidenceQuery.isFetching ? null : <ReloadIcon size={ICON_SIZE.md} />}</Button>
                  <div className="shared-header-trail"><BreadcrumbTrail crumbs={pathCrumbs} key={pathCrumbs.map((crumb) => crumb.label).join("/")} label="Folder path" /></div>
                  <SearchField aria-label="Search evidence files" className="shared-browser-search" data-list-search onValueChange={setArtifactQuery} placeholder="Search file name or path" value={artifactQuery} />
                </div>
                <div aria-label="Evidence filters" className="shared-browser-line" role="group">
                  {canWrite && isEvidenceView && !linkedAt ? <>
                    <Button disabled={folderPath.length >= MAX_FOLDER_DEPTH} onClick={() => setNewFolderOpen(true)} type="button" variant="secondary"><FolderPlus size={ICON_SIZE.md} /> New folder</Button>
                    <Button data-list-new onClick={() => setAdding("note")} type="button" variant="secondary"><Pencil size={ICON_SIZE.md} /> Add note</Button>
                  </> : null}
                  {canWrite && !linkedAt ? <Button onClick={() => setAdding("upload")} type="button" variant="secondary"><Upload size={ICON_SIZE.md} /> Upload</Button> : null}
                  {page.isWorkspaceAdmin && isEvidenceView && !linkedAt ? <>
                    <Button onClick={() => setLinking("folder")} type="button" variant="secondary"><LinkFolderIcon size={ICON_SIZE.md} /> Link folder</Button>
                    <Button onClick={() => setLinking({ repository: "" })} type="button" variant="secondary"><LinkRepositoryIcon size={ICON_SIZE.md} /> Link repository</Button>
                  </> : null}
                  {canWrite && isEvidenceView && !linkedAt ? <MenuPrimitive.Root modal={false}>
                    <MenuPrimitive.Trigger asChild><Button disabled={!selecting && !pagedArtifacts.length} type="button" variant="secondary"><SelectIcon size={ICON_SIZE.md} /> Select <CaretDownIcon aria-hidden="true" size={ICON_SIZE.sm} /></Button></MenuPrimitive.Trigger>
                    <MenuPrimitive.Portal>
                      <MenuPrimitive.Content align="start" className="rm-action-menu" sideOffset={4}>
                        {selecting ? null : <MenuPrimitive.Item className="rm-action-item" onSelect={() => setSelecting(true)}><span>Select files</span></MenuPrimitive.Item>}
                        <MenuPrimitive.Item className="rm-action-item" onSelect={() => { setSelecting(true); setSelectedIds(new Set(pagedArtifacts.filter((artifact) => !artifact.repository_id).map((artifact) => artifact.id))); }}><span>Select all on this page</span></MenuPrimitive.Item>
                        {selecting ? <MenuPrimitive.Item className="rm-action-item" onSelect={() => { setSelecting(false); setSelectedIds(new Set()); }}><span>Stop selecting</span></MenuPrimitive.Item> : null}
                      </MenuPrimitive.Content>
                    </MenuPrimitive.Portal>
                  </MenuPrimitive.Root> : null}
                  {linkedAt ? null : <FilterMenu active={evidenceFilters}>
                  <fieldset className="shared-artifact-type-menu-panel"><legend className="rm-field-label">File types</legend>
                      <Checkbox checked={artifactTypes.length === 0} label="All types" onCheckedChange={() => setArtifactTypes([])} />
                      {fileCategories.map((option) => {
                        const isSelected = artifactTypes.includes(option.value);
                        return <Checkbox checked={isSelected} key={option.value} label={<>{fileCategoryIcon(option.value, ICON_SIZE.sm)}<span>{option.label}</span></>} onCheckedChange={() => toggleArtifactType(option.value)} />;
                      })}
                  </fieldset>
                  {labels.length ? <Field label="Label">{(control) => <Dropdown aria-label="Label" id={control.id} onValueChange={setArtifactLabel} options={[{ label: "All labels", value: "" }, ...labels.map((label) => ({ label: label.name, value: label.id }))]} value={labelId} />}</Field> : null}
                </FilterMenu>}
                  <MenuButton icon={<SortIcon size={ICON_SIZE.md} />} label="Sort" onChange={(value) => { setArtifactOrder(value as keyof typeof ORDERS); setArtifactPage(0); }} options={Object.entries(ORDERS).filter(([value]) => !linkedAt || LINKED_ORDERS.some((order) => order === value)).map(([value, order]) => ({ label: order.label, value }))} value={linkedAt ? linkedOrder : artifactOrder} />
                  <MenuButton className="shared-browser-view" icon={<ViewIcon size={ICON_SIZE.md} />} label="View" onChange={(value) => chooseViewMode(value as ArtifactViewMode)} options={Object.entries(VIEWS).map(([value, view]) => ({ label: view.label, value }))} value={artifactViewMode} />
                </div>
                <p className="shared-browser-count">{summary}</p>
              </div>
              <FilterChips active={evidenceFilters} onClearAll={() => { setArtifactTypes([]); setArtifactLabel(""); }} />
              {activeFolderId ? <FolderDigestNote accessToken={accessToken} folderId={activeFolderId} workspaceId={workspaceId} /> : null}
              {isEvidenceView && !linkedAt && newFolderOpen ? <form className="shared-folder-form" onSubmit={addFolder}><Field label="Folder name" required><Input autoFocus maxLength={SHORT_NAME_CHARS} onChange={(event) => setNewFolderName(event.target.value)} placeholder={folderPath.length ? `New folder in ${folderPath[folderPath.length - 1].name}` : "New folder name"} value={newFolderName} /></Field><Button busy={isSubmitting} type="submit" variant="main">Create</Button><Button onClick={() => { setNewFolderOpen(false); setNewFolderName(""); }} variant="secondary">Cancel</Button></form> : null}
              {!linkedAt && evidenceQuery?.isLoading ? <SkeletonList label={isDocumentsView ? "Loading documents" : "Loading evidence"} /> : null}{!linkedAt && evidenceQuery?.error ? <EmptyState action={<Button onClick={() => void evidenceQuery?.refetch()} type="button" variant="secondary">Try again</Button>} description={apiMessage(evidenceQuery?.error)} title={isDocumentsView ? "Documents could not be loaded" : "Evidence could not be loaded"} /> : null}{liveStatus}
              {canWrite && isEvidenceView && !linkedAt && selecting ? <div aria-label="Select several files" aria-orientation="horizontal" className="shared-bulk-bar" onFocus={bulkToolbar.onFocus} onKeyDown={bulkToolbar.onKeyDown} ref={bulkToolbar.ref} role="toolbar"><SelectionBar clearLabel="Done" count={selectedIds.size} label="Change the selected files" onClear={() => { setSelecting(false); setSelectedIds(new Set()); }}><Button disabled={isSubmitting || !selectedIds.size} onClick={() => openItemDialog({ kind: "move-files", artifacts: selectedArtifacts() })} type="button" variant="secondary"><FolderMove size={ICON_SIZE.sm} /> Move…</Button><Button disabled={isSubmitting || !selectedIds.size} onClick={() => previewReview("verified")} type="button" variant="secondary">Mark verified</Button><Button disabled={isSubmitting || !selectedIds.size} onClick={() => previewReview("needs_review")} type="button" variant="secondary">Needs review</Button><Button disabled={isSubmitting || !selectedIds.size} onClick={() => previewReview("outdated")} type="button" variant="secondary">Mark outdated</Button><Button disabled={isSubmitting || !selectedIds.size} onClick={() => openItemDialog({ kind: "delete-files", artifacts: selectedArtifacts() })} type="button" variant="secondary"><Trash size={ICON_SIZE.sm} /> Delete</Button></SelectionBar></div> : null}
              {reviewResult ? <section aria-label="Bulk review results" aria-live="polite" className="shared-bulk-review-results"><div><strong>Review results</strong><Button onClick={() => setReviewResult(null)} type="button" variant="secondary">Dismiss</Button></div><ul>{reviewResult.artifacts.map((artifact) => { const failure = reviewResult.result.failed.find((entry) => entry.artifact_id === artifact.id); return <li key={artifact.id}><span>{artifact.title}</span><span>{failure ? `Failed: ${failure.message}` : "Updated"}</span></li>; })}</ul></section> : null}
              {linkedAt ? inside.query.isLoading || !linkedSource ? <SkeletonList label="Loading the linked folder" />
                : inside.query.error ? <EmptyState action={<Button onClick={() => void inside.query.refetch()} type="button" variant="secondary">Try again</Button>} description={apiMessage(inside.query.error)} title="The linked folder could not be loaded" />
                : inside.folders.length || inside.files.length ? <div className={`shared-artifact-manager ${artifactViewMode}`}><LinkedEntries files={paginate(inside.files, artifactPage)} folders={inside.folders} onOpenArtifact={onOpenArtifact} onOpenFolder={(name) => openFolder(linkedId(linkedAt.sourceId, linkedAt.path ? `${linkedAt.path}/${name}` : name))} typeLabels={typeLabels} /></div>
                : <EmptyState description={artifactQuery.trim() ? "No file matches the search." : linkedSource.active_job ? "The first sync is still reading the folder." : linkedSource.last_error ?? "Nothing in this folder was read."} icon={<FileText size={25} />} title={artifactQuery.trim() ? "No files match" : "No files here"} />
              : pagedArtifacts.length || visibleFolders.length || linkedHere.length ? <div className={`shared-artifact-manager ${artifactViewMode}`}>{visibleFolders.map((folder) => <FolderDrop enabled={canWrite} key={folder.id} name={folder.name} onFiles={(files) => dropFiles(files, folder.id)}><Button className="shared-artifact-entry shared-folder-entry" onClick={() => openFolder(folder.id)} type="button" variant="secondary"><span className="shared-artifact-file-icon category-folder"><FolderIcon size={20} /></span><span className="shared-artifact-entry-copy"><Truncate as="strong" text={folder.name} /></span><span className="shared-artifact-entry-meta"><span>{folderItemCounts.get(folder.id) ?? 0} {(folderItemCounts.get(folder.id) ?? 0) === 1 ? "item" : "items"}</span>{folder.closed_to_cairn ? <span aria-label="Closed to CAIRN" role="img" title="Closed to CAIRN: a workspace administrator keeps CAIRN from reading what is in this folder."><LockIcon size={ICON_SIZE.sm} /></span> : null}</span></Button>{canWrite ? <div className="shared-item-actions"><ActionMenu items={[{ label: "Rename", icon: <Pencil size={ICON_SIZE.sm} />, onSelect: () => openItemDialog({ kind: "rename-folder", folder }) }, { label: "Move to folder…", icon: <FolderMove size={ICON_SIZE.sm} />, onSelect: () => openItemDialog({ kind: "move-folder", folder }) }, { label: "Delete folder", icon: <Trash size={ICON_SIZE.sm} />, destructive: true, onSelect: () => openItemDialog({ kind: "delete-folder", folder }) }]} label={`Actions for folder ${folder.name}`} /></div> : null}</FolderDrop>)}{linkedHere.map((source) => <LinkedFolderCard key={source.id} onOpen={() => openFolder(linkedId(source.id))} onSync={canWrite ? () => void syncLinked(source) : undefined} onUnlink={page.isWorkspaceAdmin ? () => void unlink(source) : undefined} source={source} />)}{pagedArtifacts.map((artifact) => <article key={artifact.id}>{selecting && canWrite ? <Checkbox checked={selectedIds.has(artifact.id)} className="shared-select-box" disabled={Boolean(artifact.repository_id)} label={<span className="sr-only">Select {artifact.title}</span>} onCheckedChange={() => toggleSelected(artifact.id)} /> : null}<Button data-prefetch={isDocumentsView || selecting ? undefined : routePath({ name: "artifact", workspaceId, artifactId: artifact.id })} className={isDocumentsView && artifact.id === selectedDocument?.id ? "shared-artifact-entry selected" : "shared-artifact-entry"} onClick={() => selecting && canWrite ? (artifact.repository_id ? undefined : toggleSelected(artifact.id)) : isDocumentsView ? setSelectedDocumentId(artifact.id) : onOpenArtifact(artifact.id)} type="button" variant="secondary"><span className={`shared-artifact-file-icon category-${fileCategory(artifact)}`}>{fileCategoryIcon(fileCategory(artifact), 20)}</span><span className="shared-artifact-entry-copy"><Truncate as="strong" text={artifact.title} /><Truncate text={artifact.path} /></span><span className="shared-artifact-entry-meta"><span>{artifactKindLabel(artifact, typeLabels)}</span><span>{formatBytes(artifact.size_bytes)}</span></span>{artifact.indexed_at ? null : indexFailures[artifact.id] || indexingStalled ? <span aria-label="Not indexed" className="shared-artifact-status failed" role="img" title={indexFailures[artifact.id] ? `Indexing failed: ${indexFailures[artifact.id].message}` : "Indexing problem: this file is not indexed"}><AlertCircle size={ICON_SIZE.md} /></span> : <span aria-label="Indexing" className="shared-artifact-status" role="img" title="Indexing…"><span aria-hidden="true" className="rm-indexing"><i /><i /><i /></span></span>}</Button>{canWrite ? <div className="shared-item-actions"><ActionMenu items={[{ label: "Move to folder…", icon: <FolderMove size={ICON_SIZE.sm} />, onSelect: () => openItemDialog({ kind: "move-file", artifact }) }, ...(artifact.artifact_type === "repository" ? [] : [{ label: "Delete file", icon: <Trash size={ICON_SIZE.sm} />, destructive: true, onSelect: () => openItemDialog({ kind: "delete-file", artifact }) }])]} label={`Actions for ${artifact.title}`} /></div> : null}</article>)}</div> : <EmptyState description={isEvidenceView && currentFolderId && !hasFolderFilters ? "Add a note or upload a file below, or create a folder inside it." : hasArtifactFilters ? "No file matches the search and filters." : isDocumentsView ? "Upload a Word, Excel, PowerPoint, PDF, OneNote or Outlook file to preview it here." : "Add a pasted note below, then index it when you are ready to search."} icon={<FileText size={25} />} action={hasArtifactFilters ? <Button onClick={() => { setArtifactQuery(""); setArtifactTypes([]); setArtifactLabel(""); }} type="button" variant="secondary">Clear filters</Button> : null} title={isEvidenceView && currentFolderId && !hasFolderFilters ? "This folder is empty" : hasArtifactFilters ? "No files match these filters" : isDocumentsView ? "No documents yet" : "No shared evidence yet"} />}
              <Pagination onPageChange={setArtifactPage} page={artifactPage} total={linkedAt ? inside.files.length : artifactTotal} />
            </div>
            {isDocumentsView ? <section className="shared-document-preview" aria-live="polite"><PanelHeading description={selectedDocument ? documentKindLabel(selectedDocument) : `${artifactTotal} documents`} icon={Book} title="Preview" />{selectedDocument ? <DocumentViewer accessToken={accessToken} artifact={selectedDocument} key={selectedDocument.id} /> : <EmptyState description="Choose a document above to preview it." icon={<FileText size={25} />} title="No document selected" />}</section> : null}
            {canWrite ? null : <p className="shared-readonly-note"><Shield size={ICON_SIZE.sm} /> Your viewer membership can inspect shared evidence but cannot change it.</p>}
            <Dialog footer={<DialogCancel label="Close" onClick={() => setAdding(null)} />} onClose={() => setAdding(null)} open={adding === "note" && canWrite && isEvidenceView} size="lg" title={`Add shared note${activeFolderId ? ` in ${folderPath.map((folder) => folder.name).join(" / ")}` : ""}`}>
              <form className="shared-note-form is-dialog" onSubmit={addNote}><Field label="Note title" required><Input onChange={(event) => setNoteTitle(event.target.value)} placeholder="Decision or implementation note" value={noteTitle} /></Field><RichNoteEditor onChange={setNoteContent} placeholder="Write a note. Use the toolbar or Markdown for formatting…" value={noteContent} /><small className="rm-field-hint">{submitHint("stores the note")}</small><Button busy={isSubmitting} type="submit" variant="main">Store evidence</Button></form>
            </Dialog>
            <Dialog footer={<DialogCancel label="Close" onClick={() => setAdding(null)} />} onClose={() => setAdding(null)} open={adding === "upload" && canWrite} size="lg" title={`${isDocumentsView ? "Upload documents" : "Upload files"}${activeFolderId ? ` in ${folderPath.map((folder) => folder.name).join(" / ")}` : ""}`}>
              <form className="shared-upload-form is-dialog" onSubmit={submitUpload}><div><span>{isDocumentsView ? "Word, Excel, PowerPoint, PDF, OneNote, Outlook · up to 10 MiB each · text is extracted locally for search" : "Markdown, text, code, image, or business document · up to 10 MiB each · choose several files, a ZIP archive or a whole folder"}</span></div><FilePicker accept={isDocumentsView ? `${DOCUMENT_ACCEPT},.zip` : `.zip,${UPLOAD_EXTENSIONS.map((extension) => `.${extension}`).join(",")},${DOCUMENT_ACCEPT}`} aria-label={isDocumentsView ? "Upload documents" : "Upload shared files"} disabled={isSubmitting} multiple onChange={(event) => void chooseUploadFiles(event.target.files)} hint={uploadProgress ? `Uploading ${uploadProgress.done} of ${uploadProgress.total}${uploadProgress.failed ? ` · ${uploadProgress.failed} failed` : ""}…` : uploadFiles.length ? `${formatBytes(uploadFiles.reduce((total, file) => total + file.size, 0))} · ready to upload` : isDocumentsView ? "Word, Excel, PowerPoint, PDF, OneNote or Outlook" : "Markdown, text, code, image, or business document"} title={uploadFiles.length === 1 ? uploadFiles[0].name : uploadFiles.length ? `${uploadFiles.length} files selected` : isDocumentsView ? "Choose documents" : "Choose shared files"} />{uploadProgress ? <progress aria-label="Upload progress" className="shared-upload-progress" max={uploadProgress.total} value={uploadProgress.done} /> : null}<div className="shared-upload-actions">{isEvidenceView ? <label className="rm-button rm-button-secondary shared-upload-folder"><FolderIcon size={ICON_SIZE.md} /> Choose a folder<input {...({ webkitdirectory: "", directory: "" } as Record<string, string>)} aria-label="Upload a folder" className="shared-upload-native-input" disabled={isSubmitting} onChange={(event) => void chooseUploadFiles(event.target.files)} type="file" /></label> : null}<Button busy={Boolean(uploadProgress)} disabled={isSubmitting || !uploadFiles.length} type="submit" variant="secondary"><Upload size={ICON_SIZE.md} /> {uploadFiles.length > 1 ? `Upload ${uploadFiles.length} files` : "Upload"}</Button></div></form>
            </Dialog>
            <LinkFolderDialog accessToken={accessToken} onClose={() => setLinking(null)} onLinked={afterLink} onLinkRepository={(link) => setLinking({ repository: link })} open={linking === "folder"} workspaceId={workspaceId} />
            <LinkRepositoryDialog accessToken={accessToken} initialLink={typeof linking === "object" ? linking?.repository ?? "" : ""} onClose={() => setLinking(null)} onLinked={afterLink} open={linking !== null && linking !== "folder"} workspaceId={workspaceId} />
          </section>
  );
}

/** A button of the bar that opens a short list, one of them chosen. */
function MenuButton({ className, icon, label, onChange, options, value }: { className?: string; icon: ReactNode; label: string; onChange: (value: string) => void; options: Array<{ label: string; value: string }>; value: string }) {
  return <MenuPrimitive.Root modal={false}>
    <MenuPrimitive.Trigger asChild><Button aria-label={`${label}: ${options.find((option) => option.value === value)?.label ?? ""}`} className={className} type="button" variant="secondary">{icon} {label} <CaretDownIcon aria-hidden="true" size={ICON_SIZE.sm} /></Button></MenuPrimitive.Trigger>
    <MenuPrimitive.Portal>
      <MenuPrimitive.Content align="start" className="rm-action-menu" sideOffset={4}>
        <MenuPrimitive.RadioGroup onValueChange={onChange} value={value}>
          {options.map((option) => <MenuPrimitive.RadioItem className="rm-action-item" key={option.value} value={option.value}><span>{option.label}</span><MenuPrimitive.ItemIndicator><CheckIcon aria-hidden="true" size={ICON_SIZE.sm} /></MenuPrimitive.ItemIndicator></MenuPrimitive.RadioItem>)}
        </MenuPrimitive.RadioGroup>
      </MenuPrimitive.Content>
    </MenuPrimitive.Portal>
  </MenuPrimitive.Root>;
}

/** A folder in the browser: files dropped on it are uploaded into it. */
function FolderDrop({ children, enabled, name, onFiles }: { children: ReactNode; enabled: boolean; name: string; onFiles: (files: File[]) => void }) {
  const drop = useFileDrop(enabled, onFiles);
  return <article className="rm-drop-zone" {...drop.props}>{children}{drop.dragging ? <DropHint>{`Drop into ${name}`}</DropHint> : null}</article>;
}
