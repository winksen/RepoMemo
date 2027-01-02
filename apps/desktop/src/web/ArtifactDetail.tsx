import { type FormEvent, type ReactNode, useEffect, useRef, useState } from "react";
import { Tabs, useAddressTab } from "../components/blocks";
import { PropertyList } from "../components/ui/property-list";
import { SafeMarkdown } from "../components/SafeMarkdown";
import { ArtifactVersionsPanel } from "../components/ArtifactVersionsPanel";
import { ReviewOwnershipPanel } from "../components/ReviewOwnershipPanel";
import { CodeOwnersHint } from "../components/CodeOwnersHint";
import { MentionTextarea } from "../components/MentionTextarea";
import { ChatCircleIcon as MessageCircle, PencilSimpleIcon as Pencil, LockKeyIcon as Shield, StackIcon as Layers, TrashIcon as Trash, UploadSimpleIcon as Upload } from "@phosphor-icons/react";
import { uploadSharedArtifactVersion, createSharedArtifactComment, deleteSharedArtifact, deleteSharedArtifactComment, getSharedArtifact, getSharedArtifactLifecycle, indexSharedArtifact, listSharedArtifactChunks, waitForSharedJob, listSharedArtifactComments, listSharedArtifactLifecycleEvents, updateSharedArtifact, updateSharedArtifactComment, updateSharedArtifactLifecycle } from "../lib/sharedApi";
import { type ArtifactComment, type ArtifactDetail, type ArtifactLifecycle, type ArtifactLifecycleEvent, type ArtifactLifecycleStatus, type ArtifactSummary, type Chunk, type DocumentFacts, type DocumentReading, type Organization, type SharedSession, type SharedWorkspace } from "../types";
import { Badge, type BadgeTone } from "../components/ui/badge";
import { Button } from "../components/ui/button";
import { CopyButton } from "../components/ui/copy-button";
import { PanelHeading } from "../components/ui/panel-heading";
import { Combobox } from "../components/ui/combobox";
import { useConfirm } from "../components/ui/confirm-dialog";
import { Dropdown } from "../components/ui/dropdown";
import { EmptyState } from "../components/ui/empty-state";
import { Field } from "../components/ui/field";
import { Input } from "../components/ui/input";
import { SkeletonDocument, SkeletonTiles } from "../components/ui/skeleton";
import { Textarea } from "../components/ui/textarea";
import { ImagePreview, imageSearchability } from "../components/ImagePreview";
import { isDocumentArtifact } from "../lib/documents";
import { DocumentViewer, RepositoryDetailView } from "./lazy";
import { Toast, showToast } from "../components/ui/toast";
import { LiveEventsContext, useLiveEventHub, useLiveEvents } from "../lib/liveEvents";
import { invalidateKeys, queryClient, workspaceKeys } from "../lib/queryClient";
import { undoTrash } from "../lib/undo";
import { CitingTasks } from "./TaskReferences";
import { CitingProjects } from "./ProjectBrief";
import { TrackerFollowUps } from "./TrackerFollowUps";
import { PublishFileButton } from "./settings/PublicationsPanel";
import { useServerState } from "../lib/useServerState";
import { INDEX_POLL_ATTEMPTS, INDEX_POLL_INTERVAL_MS, LIVE_FALLBACK_POLL_MS } from "./constants";
import { useArtifactPicker, useGlossaryTerms, useMembers } from "./workspace/data";
import { apiMessage, formatBytes, formatTime, lastChangeLabel } from "./format";
import { ArtifactMentionsPanel } from "./Mentions";
import { ArtifactConnectionsPanel } from "./ArtifactConnections";
import { FileDigestPanel } from "./FileDigestPanel";
import { FindInFile } from "./FindInFile";
import { CitedPassage } from "./CitedPassage";
import { MediaPlayer } from "../components/MediaPlayer";
import { ArchiveView } from "../components/ArchiveView";
import { PreviewFailed } from "../components/PreviewFailed";
import { isRecording } from "../lib/transcript";
import { CodeView } from "../components/CodeView";
import { RelatedItems } from "./RelatedItems";
import { PullReviewSummary } from "./PullReview";
import { SharedRecordLayout } from "./MemoryCardDetail";
import { ArtifactKindRow } from "./ArtifactKind";
import { ArtifactLabelsRow } from "./ArtifactLabels";
import { ArtifactDecisionRow } from "./ArtifactDecision";
import { ICON_SIZE } from "../components/ui/icon";
import { submitHint } from "../lib/submitShortcut";
import { useIndexFailures } from "./workspace/data";
import { RetryIndexButton } from "../components/RetryIndexButton";
import { useOptimisticAction } from "../lib/useOptimisticAction";

/** The tone of the lifecycle badge: evidence that needs a look, or is outdated, shows the warning dot. */
/** How a passage's text came to be, when it is not the file's own (V0.14.24). The server says the same in a citation. */
function readByMachine(metadata: unknown): string {
  const { confidence, representation } = (metadata ?? {}) as { confidence?: number; representation?: string };
  if (representation === "recognized_text") return ` · recognised text${confidence === undefined ? "" : `, ${confidence}% sure`}`;
  return representation === "scan_read_by_model" ? " · read by an AI model" : "";
}

function lifecycleTone(status: ArtifactLifecycleStatus | undefined): BadgeTone {
  return status === "needs_review" || status === "outdated" ? "warning" : "neutral";
}

export function SharedArtifactDetail({
  accessToken,
  apiAvailable,
  artifactId,
  onBack,
  onOpenArtifact,
  organization,
  organizations,
  session,
  signOut,
  workspace,
  workspaces,
}: {
  accessToken: string;
  apiAvailable: boolean | null;
  artifactId: string;
  onBack: () => void;
  onOpenArtifact: (artifactId: string) => void;
  organization?: Organization;
  organizations: Organization[];
  session: SharedSession;
  signOut: () => void;
  workspace: SharedWorkspace;
  workspaces: SharedWorkspace[];
}) {
  // Everything the page shows is in the query cache, under its workspace: shown
  // at once on a later visit, refetched when the page opens, and marked stale
  // by live events and by changes made here.
  const workspaceId = workspace.workspace.id;
  const confirm = useConfirm();
  const [artifact, setArtifact, artifactQuery] = useServerState<ArtifactDetail | null>({
    key: workspaceKeys.artifact(workspaceId, artifactId), fetch: () => getSharedArtifact(accessToken, artifactId), initial: null, staleTime: 0,
  });
  const [comments, setComments, commentsQuery] = useServerState<ArtifactComment[]>({
    key: workspaceKeys.artifactComments(workspaceId, artifactId), fetch: () => listSharedArtifactComments(accessToken, artifactId), initial: [], staleTime: 0,
  });
  const [lifecycle, , lifecycleQuery] = useServerState<ArtifactLifecycle | null>({
    key: workspaceKeys.artifactLifecycle(workspaceId, artifactId), fetch: () => getSharedArtifactLifecycle(accessToken, artifactId), initial: null, staleTime: 0,
  });
  const optimistic = useOptimisticAction();
  const [lifecycleEvents, , lifecycleEventsQuery] = useServerState<ArtifactLifecycleEvent[]>({
    key: workspaceKeys.artifactLifecycleEvents(workspaceId, artifactId), fetch: () => listSharedArtifactLifecycleEvents(accessToken, artifactId), initial: [], staleTime: 0,
  });
  const [workspaceMembers, , membersQuery] = useMembers(accessToken, workspaceId, true);
  const [indexFailures] = useIndexFailures(accessToken, workspaceId);
  const leftOut = (artifact?.metadata?.document as Partial<DocumentFacts> | undefined)?.reading?.left_out ?? [];
  const picker = useArtifactPicker(accessToken, workspaceId);
  const workspaceArtifactsQuery = picker.query;
  const pageQueries = [artifactQuery, commentsQuery, lifecycleQuery, lifecycleEventsQuery, membersQuery, workspaceArtifactsQuery];
  const [isReloading, setIsReloading] = useState(false);
  const isLoading = isReloading || pageQueries.some((query) => query.isLoading);
  const loadError = pageQueries.find((query) => query.error)?.error ?? null;
  const [commentBody, setCommentBody] = useState("");
  const [editingCommentId, setEditingCommentId] = useState<string | null>(null);
  const [editingCommentBody, setEditingCommentBody] = useState("");
  const [error, setError] = useState<string | null>(null);
  useEffect(() => { if (loadError) setError(apiMessage(loadError)); }, [loadError]);
  const [indexingStalled, setIndexingStalled] = useState(false);
  const [isEditing, setIsEditing] = useState(false);
  const [isEditingLifecycle, setIsEditingLifecycle] = useState(false);
  const [isMutating, setIsMutating] = useState(false);
  const [title, setTitle] = useState("");
  const [lifecycleStatus, setLifecycleStatus] = useState<ArtifactLifecycleStatus>("active");
  const [lifecycleOwnerId, setLifecycleOwnerId] = useState("");
  const [lifecycleNote, setLifecycleNote] = useState("");
  const [supersededByArtifactId, setSupersededByArtifactId] = useState("");
  const canWrite = workspace.role !== "viewer";
  const glossary = useGlossaryTerms(accessToken, workspaceId);
  const canModerateComments = workspace.role === "owner" || workspace.role === "admin";
  const canInspectIndex = workspace.role === "owner" || workspace.role === "admin";
  // Repository files, the item that stands for a whole repository and the files of a linked folder
  // change through their source's syncs only.
  const isRepositoryItem = artifact?.summary.artifact_type === "repository";
  const origin = artifact?.metadata?.origin;
  const isFolderFile = origin === "linked_folder";
  const isRepositoryFile = origin === "git_repo" || isRepositoryItem || isFolderFile;
  // Passages only for those who may see stored passages; Versions only for files kept here.
  const fileTabs = (["preview", ...(canInspectIndex ? ["passages"] : []), ...(isRepositoryFile ? [] : ["versions"]), "discussion"] as FileTab[]);
  const [tab, chooseTab] = useAddressTab(fileTabs) as [FileTab, (key: string) => void];
  const passageId = new URLSearchParams(window.location.search).get("passage");
  const [citedPage, setCitedPage] = useState<number | null>(null);
  /** Opens the picture before or after this one in its folder, among the files already listed. */
  function pictureAt(step: number) {
    const here = artifact?.summary;
    if (!here) return undefined;
    const folderOf = (path: string) => path.slice(0, path.lastIndexOf("/") + 1);
    const pictures = picker.known().filter((file) => file.artifact_type === "image" && file.source_id === here.source_id && folderOf(file.path) === folderOf(here.path)).sort((a, b) => a.path.localeCompare(b.path));
    const at = pictures.findIndex((file) => file.id === here.id);
    const next = at < 0 ? undefined : pictures[at + step];
    return next ? () => onOpenArtifact(next.id) : undefined;
  }
  /** The transcript file that stands beside a recording, among the files already listed. */
  function captionsOf(path: string, sourceId: string) {
    const stem = path.replace(/\.[^./]+$/, "").toLowerCase();
    return picker.known().find((file) => file.source_id === sourceId && /\.(vtt|srt)$/i.test(file.path) && file.path.replace(/\.[^./]+$/, "").toLowerCase() === stem);
  }
  const isAwaitingIndex = Boolean(artifact) && !artifact?.summary.indexed_at;

  const versionInput = useRef<HTMLInputElement | null>(null);

  /** The file replaces this artifact's content; comments, folder, state and memory links stay. */
  async function uploadVersion(file: File) {
    setIsMutating(true); setError(null);
    try {
      await uploadSharedArtifactVersion(accessToken, artifactId, file, artifact?.summary.updated_at);
      showToast("success", "New version stored. It is being indexed again.");
      await load();
    } catch (requestError) { setError(apiMessage(requestError)); } finally { setIsMutating(false); }
  }

  /** Marks everything this page shows stale and waits for the refetch (after a change that touches several parts). */
  async function load() {
    setIsReloading(true); setError(null);
    try {
      await invalidateKeys([
        workspaceKeys.artifact(workspaceId, artifactId),
        workspaceKeys.artifactComments(workspaceId, artifactId),
        workspaceKeys.artifactLifecycle(workspaceId, artifactId),
        workspaceKeys.artifactLifecycleEvents(workspaceId, artifactId),
        workspaceKeys.members(workspaceId),
        workspaceKeys.artifacts(workspaceId),
        workspaceKeys.indexFailures(workspaceId),
      ]);
    } finally { setIsReloading(false); }
  }

  useEffect(() => { setTitle(artifact?.summary.title ?? ""); }, [artifact?.summary.title]);
  useEffect(() => {
    setLifecycleStatus(lifecycle?.status ?? "active");
    setLifecycleOwnerId(lifecycle?.owner?.id ?? "");
    setLifecycleNote(lifecycle?.review_note ?? "");
    setSupersededByArtifactId(lifecycle?.superseded_by_artifact_id ?? "");
  }, [lifecycle]);

  // Live updates: indexing finishing, and other people's comments and
  // reviews of this file, arrive on the workspace event stream. The
  // repository page below listens to the same stream for sync progress.
  const liveHub = useLiveEventHub(`/v1/workspaces/${encodeURIComponent(workspace.workspace.id)}/events`, accessToken);
  const isLive = useLiveEvents((event) => {
    if (event.type === "resync") { void load(); return; }
    if (event.type !== "activity" || event.event.subject_id !== artifactId) return;
    const { action, actor } = event.event;
    const byOthers = actor?.id !== session.user.id;
    if (action === "artifact_indexed" || action === "artifact_updated") {
      void invalidateKeys([workspaceKeys.artifact(workspaceId, artifactId)]);
    } else if (action.startsWith("comment_") && byOthers) {
      void invalidateKeys([workspaceKeys.artifactComments(workspaceId, artifactId)]);
    } else if (action === "evidence_lifecycle_updated" && byOthers) {
      void invalidateKeys([workspaceKeys.artifactLifecycle(workspaceId, artifactId), workspaceKeys.artifactLifecycleEvents(workspaceId, artifactId)]);
    }
  }, liveHub);

  // Indexing happens in the background right after the evidence is stored.
  // With the live stream open, the "indexed" event ends the wait and this
  // poll is only a safety net.
  useEffect(() => {
    setIndexingStalled(false);
    if (!isAwaitingIndex) return;
    const interval = isLive ? LIVE_FALLBACK_POLL_MS : INDEX_POLL_INTERVAL_MS;
    const maxAttempts = Math.ceil((INDEX_POLL_ATTEMPTS * INDEX_POLL_INTERVAL_MS) / interval);
    let attempts = 0;
    const timer = window.setInterval(async () => {
      attempts += 1;
      try {
        const nextArtifact = await getSharedArtifact(accessToken, artifactId);
        setArtifact(nextArtifact);
        if (nextArtifact.summary.indexed_at) { window.clearInterval(timer); return; }
      } catch { /* keep the last known state and try again */ }
      if (attempts >= maxAttempts) {
        window.clearInterval(timer);
        setIndexingStalled(true);
      }
    }, interval);
    return () => window.clearInterval(timer);
  }, [accessToken, artifactId, isAwaitingIndex, isLive]);

  async function saveArtifact(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setIsMutating(true); setError(null);
    try { await updateSharedArtifact(accessToken, artifactId, title); setIsEditing(false); await load(); showToast("success", "Evidence renamed."); } catch (requestError) { setError(apiMessage(requestError)); } finally { setIsMutating(false); }
  }

  async function removeArtifact() {
    if (!(await confirm({ action: "Delete", danger: true, description: "Linked memory citations will be removed.", title: `Delete ${artifact?.summary.title ?? "this evidence"}?` }))) return;
    setIsMutating(true); setError(null);
    try { const deletedTitle = artifact?.summary.title ?? ""; await deleteSharedArtifact(accessToken, artifactId); onBack(); showToast("success", "Evidence deleted.", deletedTitle ? undoTrash(accessToken, workspace.workspace.id, "artifact", deletedTitle) : undefined); } catch (requestError) { setError(apiMessage(requestError)); } finally { setIsMutating(false); }
  }

  async function saveLifecycle(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setError(null);
    // The new state shows at once; a refusal puts the old one back and reopens the form with what was typed.
    const key = workspaceKeys.artifactLifecycle(workspaceId, artifactId);
    const before = lifecycle;
    const result = await optimistic({
      apply: () => {
        if (before) queryClient.setQueryData<ArtifactLifecycle>(key, { ...before, status: lifecycleStatus, review_note: lifecycleNote });
        setIsEditingLifecycle(false);
      },
      rollback: () => {
        if (before) queryClient.setQueryData<ArtifactLifecycle>(key, before);
        setIsEditingLifecycle(true);
      },
      send: () => updateSharedArtifactLifecycle(accessToken, artifactId, {
        status: lifecycleStatus,
        ownerUserId: lifecycleOwnerId || null,
        reviewNote: lifecycleNote,
        supersededByArtifactId: supersededByArtifactId || null,
      }),
      failure: "The lifecycle could not be saved.",
      cancel: [key],
    });
    if (!result.ok) return;
    await load();
    showToast("success", "Lifecycle saved.");
  }

  async function addComment(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setIsMutating(true); setError(null);
    try {
      const comment = await createSharedArtifactComment(accessToken, artifactId, commentBody);
      setComments((current) => [...current, comment]);
      setCommentBody("");
      showToast("success", "Comment added.");
    } catch (requestError) { setError(apiMessage(requestError)); } finally { setIsMutating(false); }
  }

  async function saveComment(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!editingCommentId) return;
    setIsMutating(true); setError(null);
    try {
      const updated = await updateSharedArtifactComment(accessToken, editingCommentId, editingCommentBody);
      setComments((current) => current.map((comment) => comment.id === updated.id ? updated : comment));
      setEditingCommentId(null); setEditingCommentBody("");
      showToast("success", "Comment updated.");
    } catch (requestError) { setError(apiMessage(requestError)); } finally { setIsMutating(false); }
  }

  async function removeComment(comment: ArtifactComment) {
    if (!(await confirm({ action: "Delete", danger: true, title: "Delete this evidence comment?" }))) return;
    setIsMutating(true); setError(null);
    try {
      await deleteSharedArtifactComment(accessToken, comment.id);
      setComments((current) => current.filter((entry) => entry.id !== comment.id));
      showToast("success", "Comment deleted.");
    } catch (requestError) { setError(apiMessage(requestError)); } finally { setIsMutating(false); }
  }

  return (
    <LiveEventsContext.Provider value={liveHub}>
    <SharedRecordLayout accessToken={accessToken} activeSection="evidence" apiAvailable={apiAvailable} organization={organization} organizations={organizations} session={session} signOut={signOut} title={artifact?.summary.title ?? "Artifact"} subtitle={artifact?.summary.path ?? "Loading protected evidence…"} workspace={workspace} workspaces={workspaces} aside={<>
        {/* The file's properties in the side column (V0.11.376). */}
        {artifact ? <PropertyList items={[
          { label: "Kind", value: artifact.summary.artifact_type.replace(/_/g, " ") },
          { label: "Language", value: artifact.summary.language ?? "Unspecified" },
          { label: "Size", value: formatBytes(artifact.summary.size_bytes) },
          { label: "Passages", value: artifact.summary.indexed_at ? artifact.chunks.length : indexingStalled ? "Not indexed" : "Indexing…" },
          { label: "Last change", value: formatTime(artifact.summary.updated_at) },
          { label: "Path", value: <span className="rm-property-path"><code>{artifact.summary.path}</code><CopyButton label="Copy the file path" value={artifact.summary.path} /></span> },
        ]} /> : isLoading ? <SkeletonTiles count={4} label="Loading the file" /> : null}
        {artifact ? <EvidenceProvenance artifact={artifact} kind={<><ArtifactKindRow accessToken={accessToken} artifactId={artifactId} canWrite={canWrite} workspaceId={workspaceId} /><ArtifactLabelsRow accessToken={accessToken} artifactId={artifactId} canWrite={canWrite} workspaceId={workspaceId} /><ArtifactDecisionRow accessToken={accessToken} artifactId={artifactId} canWrite={canWrite} workspaceId={workspaceId} /></>} lifecycle={lifecycle} /> : null}
        {artifact ? <ArtifactConnectionsPanel accessToken={accessToken} artifactId={artifactId} canWrite={canWrite} onOpenArtifact={onOpenArtifact} workspaceId={workspaceId} /> : null}
        <section className="shared-record-panel shared-lifecycle-panel"><PanelHeading actions={<Badge className="shared-lifecycle-status" tone={lifecycleTone(lifecycle?.status)}>{lifecycle?.status?.replace(/_/g, " ") ?? "Active"}</Badge>} icon={Shield} title="Evidence lifecycle" />{isEditingLifecycle ? <form className="shared-lifecycle-form" onSubmit={saveLifecycle}><Field label="Status">{(control) => <Dropdown id={control.id} onValueChange={(value) => setLifecycleStatus(value as ArtifactLifecycleStatus)} options={[{ label: "Active", value: "active" }, { label: "Needs review", value: "needs_review" }, { label: "Verified", value: "verified" }, { label: "Outdated", value: "outdated" }, { label: "Superseded", value: "superseded" }]} value={lifecycleStatus} />}</Field><Field label="Review owner">{(control) => <Dropdown id={control.id} onValueChange={(value) => setLifecycleOwnerId(value === "__unassigned__" ? "" : value)} options={[{ label: "Unassigned", value: "__unassigned__" }, ...workspaceMembers.map((member) => ({ label: member.user.display_name, value: member.user.id }))]} value={lifecycleOwnerId || "__unassigned__"} />}</Field>{lifecycleStatus === "superseded" ? <Field label="Replacement evidence">{(control) => <Combobox aria-label="Replacement evidence" emptyLabel="No file matches" id={control.id} onSearch={picker.search} onValueChange={setSupersededByArtifactId} options={picker.files.filter((entry) => entry.id !== artifactId).map((entry) => ({ label: entry.title, value: entry.id }))} placeholder="Choose replacement evidence" value={supersededByArtifactId} />}</Field> : null}<Field className="shared-lifecycle-note" label="Review note"><Textarea onChange={(event) => setLifecycleNote(event.target.value)} placeholder="What should the team know about this evidence?" value={lifecycleNote} /></Field><div className="shared-lifecycle-actions"><Button busy={isMutating} type="submit" variant="main">Save lifecycle</Button><Button disabled={isMutating} onClick={() => setIsEditingLifecycle(false)} variant="secondary">Cancel</Button></div></form> : <div className="shared-lifecycle-summary"><div><strong>{lifecycle?.owner ? `Owned by ${lifecycle.owner.display_name}` : "No review owner"}</strong><span>{lifecycle?.reviewed_at ? `Last updated ${formatTime(lifecycle.reviewed_at)} by ${lifecycle.reviewed_by?.display_name ?? "a member"}` : "No lifecycle review recorded yet."}</span></div>{lifecycle?.review_note ? <p>{lifecycle.review_note}</p> : <p className="shared-muted-copy">Add a review note so the evidence can be trusted in context.</p>}{lifecycle?.superseded_by_artifact_id ? <span className="shared-lifecycle-replacement">Replaced by evidence {lifecycle.superseded_by_artifact_id.slice(0, 8)}</span> : null}{canWrite ? <Button onClick={() => setIsEditingLifecycle(true)} variant="secondary"><Pencil size={ICON_SIZE.sm} /> Update lifecycle</Button> : null}</div>}<div className="shared-lifecycle-history"><strong>History</strong>{lifecycleEvents.length ? lifecycleEvents.map((event) => <p key={event.id}><span>{event.detail}</span><time dateTime={event.created_at}>{event.actor?.display_name ?? "System"} · {formatTime(event.created_at)}</time></p>) : <p className="shared-muted-copy">Lifecycle changes will be recorded here.</p>}</div></section>
        {artifact ? <ReviewOwnershipPanel accessToken={accessToken} canWrite={canWrite} itemId={artifactId} kind="evidence" workspaceId={workspaceId} /> : null}
        {workspace.role === "owner" || workspace.role === "admin" ? <PublishFileButton accessToken={accessToken} artifactId={artifactId} workspaceId={workspace.workspace.id} /> : null}
        <TrackerFollowUps accessToken={accessToken} artifactId={artifactId} canWrite={workspace.role !== "viewer"} workspaceId={workspace.workspace.id} />
        <CitingTasks accessToken={accessToken} kind="evidence" targetId={artifactId} workspaceId={workspace.workspace.id} />
        <CitingProjects accessToken={accessToken} kind="evidence" targetId={artifactId} workspaceId={workspace.workspace.id} />
    </>}>
      <div className="shared-detail-actions">{isFolderFile ? <span className="shared-muted-copy">Read from a linked folder. Change it on disk: it follows at the next sync.</span> : isRepositoryFile ? <span className="shared-muted-copy">{isRepositoryItem ? "Kept in step with the repository, last synced at commit" : "Synced from a repository at commit"} <code>{String(artifact?.metadata?.commit ?? "").slice(0, 7)}</code>{artifact?.metadata?.commit ? <> <CopyButton label="Copy the commit hash" value={String(artifact.metadata.commit)} /></> : null}{artifact?.metadata?.last_author ? <> · last changed by {lastChangeLabel(String(artifact.metadata.last_author), String(artifact.metadata.last_changed_at ?? ""))}{artifact.metadata.last_change_commit ? <> in <code>{String(artifact.metadata.last_change_commit).slice(0, 7)}</code></> : null}</> : null}{Array.isArray(artifact?.metadata?.code_owners) && artifact.metadata.code_owners.length ? <CodeOwnersHint accessToken={accessToken} artifactId={artifactId} canWrite={canWrite} hints={(artifact.metadata.code_owners as unknown[]).map(String)} /> : null}</span> : canWrite ? <><Button disabled={isLoading || isMutating} onClick={() => setIsEditing((value) => !value)} variant="secondary"><Pencil size={ICON_SIZE.md} /> {isEditing ? "Cancel edit" : "Edit"}</Button><Button className="shared-danger-action" disabled={isLoading || isMutating} onClick={() => void removeArtifact()} variant="secondary"><Trash size={ICON_SIZE.md} /> Delete</Button></> : null}{canWrite && !isRepositoryFile ? <><input accept={artifact ? `.${artifact.summary.path.split(".").pop() ?? ""}` : undefined} aria-label="New version of this file" hidden onChange={(event) => { const file = event.target.files?.[0]; event.target.value = ""; if (file) void uploadVersion(file); }} ref={versionInput} type="file" /><Button busy={isMutating} disabled={isLoading || !artifact} onClick={() => versionInput.current?.click()} variant="secondary"><Upload size={ICON_SIZE.md} /> New version</Button></> : null}</div>
      <Toast kind="error" message={error} />
      {/* Preview, Passages, Versions and Discussion as tabs, the open one in the address (V0.11.377). */}
      <Tabs active={tab} className="is-sub" items={fileTabs.map((key) => ({ key, label: FILE_TAB_LABELS[key], name: FILE_TAB_LABELS[key] }))} label="File sections" onSelect={chooseTab} />
      {tab === "preview" ? <>
      {isEditing ? <form className="shared-record-edit-form" onSubmit={saveArtifact}><Field label="Evidence title" required><Input onChange={(event) => setTitle(event.target.value)} value={title} /></Field><Button busy={isMutating} type="submit" variant="main">Save evidence</Button></form> : null}
      {artifact && indexFailures[artifactId] ? <section className="shared-record-panel"><h2>Indexing failed</h2><p>{indexFailures[artifactId].message}</p>{canWrite ? <RetryIndexButton accessToken={accessToken} artifactId={artifactId} onFinished={() => void load()} /> : <p className="shared-muted-copy">A workspace writer can retry this item.</p>}</section> : null}
      {leftOut.length ? <section className="shared-record-panel"><h2>Read in part</h2><p>Search and CAIRN do not see the rest of this file.</p><ul>{leftOut.map((what) => <li key={what}>{what}</li>)}</ul></section> : null}
      {artifact?.summary.artifact_type === "pr" ? <PullReviewSummary metadata={artifact.metadata} /> : null}
      {artifact && passageId ? <CitedPassage accessToken={accessToken} artifactId={artifactId} key={`cited-${passageId}`} onPage={setCitedPage} passageId={passageId} workspaceId={workspaceId} /> : null}
      {artifact && !isRepositoryItem && artifact.summary.indexed_at ? <FindInFile accessToken={accessToken} artifactId={artifactId} key={artifactId} workspaceId={workspaceId} /> : null}
      {artifact ? <FileDigestPanel accessToken={accessToken} artifactId={artifactId} workspaceId={workspaceId} /> : null}
      {artifact ? <RelatedItems accessToken={accessToken} artifactId={artifactId} onOpenArtifact={onOpenArtifact} workspaceId={workspaceId} /> : null}
      {artifact ? <ArtifactMentionsPanel accessToken={accessToken} artifactId={artifactId} onOpenArtifact={onOpenArtifact} /> : null}
      {artifact?.summary.artifact_type === "image" ? <section className="shared-record-panel"><h2>Image</h2><ImagePreview accessToken={accessToken} artifactId={artifact.summary.id} key={artifact.summary.id} onNext={pictureAt(1)} onPrevious={pictureAt(-1)} title={artifact.summary.title} /><p className="shared-muted-copy">{imageSearchability(artifact.chunks).text}</p></section> : null}
      {artifact && isRepositoryItem ? <RepositoryDetailView accessToken={accessToken} canSync={canWrite} key={artifact.summary.source_id} onOpenArtifact={onOpenArtifact} repositoryId={artifact.summary.source_id} /> : artifact && /\.zip$/i.test(artifact.summary.path) ? <section className="shared-record-panel"><h2>Archive</h2><ArchiveView accessToken={accessToken} artifact={artifact.summary} key={artifact.summary.id} /></section> : artifact && isRecording(artifact.summary.path) ? <section className="shared-record-panel"><h2>Recording</h2><MediaPlayer accessToken={accessToken} artifact={artifact.summary} captions={captionsOf(artifact.summary.path, artifact.summary.source_id)} key={artifact.summary.id} /></section> : artifact && isDocumentArtifact(artifact.summary) ? <section className="shared-record-panel"><h2>Document</h2><DocumentViewer accessToken={accessToken} artifact={artifact.summary} key={artifact.summary.id} page={citedPage} /></section> : <section className="shared-record-panel"><h2>Stored content</h2>{artifact?.content_preview ? artifact.summary.artifact_type === "note" ? <div className="shared-content-preview shared-markdown"><SafeMarkdown terms={glossary}>{artifact.content_preview}</SafeMarkdown></div> : artifact.summary.language ? <CodeView key={artifactId} language={artifact.summary.language} text={artifact.content_preview} /> : <pre className="shared-content-preview">{artifact.content_preview}</pre> : artifact ? <PreviewFailed accessToken={accessToken} artifactId={artifactId} filename={artifact.summary.path.split("/").pop() ?? artifact.summary.title} reason="This file has no text preview." /> : <EmptyState title="This artifact has no text preview available" />}</section>}
      </> : null}
      {tab === "passages" && artifact ? <IndexedPassages accessToken={accessToken} artifact={artifact.summary} onReindexed={() => void load()} /> : null}
      {tab === "versions" ? <>
      {artifact && !isRepositoryFile ? <ArtifactVersionsPanel accessToken={accessToken} artifactId={artifactId} canWrite={canWrite} onRestored={() => void load()} updatedAt={artifact.summary.updated_at} /> : null}
      </> : null}
      {tab === "discussion" ? <>
      <section className="shared-record-panel shared-discussion-panel"><PanelHeading description={<>{comments.length} comments</>} icon={MessageCircle} title="Evidence discussion" />{comments.length ? <div className="shared-comment-list">{comments.map((comment) => <article key={comment.id}><div className="shared-comment-author"><span aria-hidden="true">{comment.author.display_name.slice(0, 1).toUpperCase()}</span><div><strong>{comment.author.display_name}</strong><time dateTime={comment.created_at}>{formatTime(comment.created_at)}{comment.updated_at !== comment.created_at ? " · edited" : ""}</time></div></div>{editingCommentId === comment.id ? <form onSubmit={saveComment}><Field hint={submitHint()} label="Edit comment" required><Textarea onChange={(event) => setEditingCommentBody(event.target.value)} value={editingCommentBody} /></Field><div><Button busy={isMutating} type="submit" variant="main">Save comment</Button><Button onClick={() => setEditingCommentId(null)} variant="secondary">Cancel</Button></div></form> : <><p>{comment.body}</p>{comment.author.id === session.user.id || canModerateComments ? <div className="shared-comment-actions">{comment.author.id === session.user.id ? <Button onClick={() => { setEditingCommentId(comment.id); setEditingCommentBody(comment.body); }} variant="secondary"><Pencil size={ICON_SIZE.sm} /> Edit</Button> : null}<Button disabled={isMutating} onClick={() => void removeComment(comment)} variant="secondary"><Trash size={ICON_SIZE.sm} /> Delete</Button></div> : null}</>}</article>)}</div> : <EmptyState description="Add context, ask for a review, or record a decision beside the evidence." title="No discussion yet" />}{canWrite ? <form className="shared-comment-form" onSubmit={addComment}><Field hint={submitHint()} label="New evidence comment" required>{(control) => <MentionTextarea accessToken={accessToken} id={control.id} onValueChange={setCommentBody} placeholder="Add context, or type @ to mention a teammate…" required value={commentBody} workspaceId={workspaceId} />}</Field><Button busy={isMutating} type="submit" variant="main">Add comment</Button></form> : null}</section>
      </> : null}
    </SharedRecordLayout>
    </LiveEventsContext.Provider>
  );
}

/** What was read of a document, such as "12 pages · 34,000 characters" (V0.14.16). */
export function readingText(reading: DocumentReading): string {
  const parts: [number | null, string][] = [[reading.pages, "page"], [reading.slides, "slide"], [reading.sheets, "sheet"], [reading.rows, "row"], [reading.characters, "character"]];
  return parts.flatMap(([count, unit]) => count === null ? [] : [`${count.toLocaleString("en-US")} ${unit}${count === 1 ? "" : "s"}`]).join(" · ");
}

export function EvidenceProvenance({ artifact, lifecycle, kind }: { artifact: ArtifactDetail; lifecycle: ArtifactLifecycle | null; kind?: ReactNode }) {
  const { summary } = artifact;
  const sourceTime = artifact.source_synced_at;
  // What the file's own properties say (V0.11.283): its words, not RepoMemo's.
  const document = (artifact.metadata?.document ?? {}) as Partial<DocumentFacts>;
  const dated = document.modified ?? document.created;
  const reading = document.reading;
  return <section aria-label="Evidence provenance" className="shared-record-panel shared-provenance-panel">
    <h2>Evidence provenance</h2>
    <dl className="shared-provenance-list">
      {kind}
      {reading ? <div><dt>Read</dt><dd>{readingText(reading)}</dd></div> : null}
      {document.title ? <div><dt>Document title</dt><dd>{document.title}</dd></div> : null}
      {document.author ? <div><dt>Written by</dt><dd>{document.author}</dd></div> : null}
      {dated ? <div><dt>Document dated</dt><dd>{dated}</dd></div> : null}
      <div><dt>Source</dt><dd>{summary.source_name} <span className="shared-muted-copy">({summary.source_id})</span></dd></div>
      <div><dt>{sourceTime ? "Source last synced" : "Imported"}</dt><dd><time dateTime={sourceTime ?? summary.created_at}>{formatTime(sourceTime ?? summary.created_at)}</time></dd></div>
      <div><dt>Current content</dt><dd><time dateTime={summary.updated_at}>{formatTime(summary.updated_at)}</time></dd></div>
      <div><dt>Last successful index</dt><dd>{summary.indexed_at ? <time dateTime={summary.indexed_at}>{formatTime(summary.indexed_at)}</time> : "No index for current content"}</dd></div>
      <div><dt>Index version</dt><dd>{summary.indexed_at ? artifact.index_version : "Not indexed"}</dd></div>
      <div><dt>Review state</dt><dd>{lifecycle ? lifecycle.status.replace(/_/g, " ") : "Unavailable"}{lifecycle?.reviewed_at ? <> · reviewed <time dateTime={lifecycle.reviewed_at}>{formatTime(lifecycle.reviewed_at)}</time></> : null}</dd></div>
    </dl>
  </section>;
}

/** Administrator-only inspection of the chunks stored for one artifact. */
type FileTab = "preview" | "passages" | "versions" | "discussion";
const FILE_TAB_LABELS: Record<FileTab, string> = { preview: "Preview", passages: "Passages", versions: "Versions", discussion: "Discussion" };

/** The passages a file was indexed into, and *Re-index*: the Passages tab of a file's page (V0.11.377, a dialog before). */
export function IndexedPassages({
  accessToken,
  artifact,
  onReindexed,
}: {
  accessToken: string;
  artifact: ArtifactSummary;
  onReindexed: () => void;
}) {
  const chunksKey = workspaceKeys.artifactChunks(artifact.workspace_id, artifact.id);
  const [chunks, , chunksQuery] = useServerState<Chunk[] | null>({
    key: chunksKey, fetch: () => listSharedArtifactChunks(accessToken, artifact.id), initial: null, staleTime: 0,
  });
  const [reindexError, setError] = useState<string | null>(null);
  const error = reindexError ?? (chunksQuery.error ? apiMessage(chunksQuery.error) : null);
  const [isReindexing, setIsReindexing] = useState(false);
  const mounted = useRef(true);
  useEffect(() => () => { mounted.current = false; }, []);

  async function reindex() {
    setIsReindexing(true); setError(null);
    try {
      // The server accepts the re-index and does it in the background: follow its job.
      const job = await waitForSharedJob(accessToken, await indexSharedArtifact(accessToken, artifact.id), () => !mounted.current);
      if (!mounted.current) return;
      if (job.status !== "completed") throw new Error(job.error_message ?? "Indexing did not finish.");
      await queryClient.invalidateQueries({ queryKey: chunksKey });
      onReindexed();
    } catch (requestError) { setError(apiMessage(requestError)); } finally { setIsReindexing(false); }
  }

  return (
    <section className="shared-record-panel shared-passages-panel">
      <PanelHeading actions={<Button busy={isReindexing} onClick={() => void reindex()} variant="secondary"><Layers size={ICON_SIZE.md} /> Re-index</Button>} description={<>{artifact.path}{chunks ? ` · ${chunks.length} ${chunks.length === 1 ? "chunk" : "chunks"}` : ""}</>} icon={Layers} title="Passages" />
      <div>
        <Toast kind="error" message={error} />
        {chunks === null && !error ? <SkeletonDocument label="Loading chunks" /> : null}
        {chunks && chunks.length === 0 ? <EmptyState description="It may still be indexing, or it has no extractable text." title="No chunks are stored for this artifact" /> : null}
        {chunks && chunks.length ? <div className="shared-chunk-list">{chunks.map((chunk) => <article key={chunk.id}><span>{`#${chunk.chunk_index + 1}`}{chunk.start_line ? ` · Lines ${chunk.start_line}${chunk.end_line && chunk.end_line !== chunk.start_line ? `–${chunk.end_line}` : ""}` : ""}{chunk.heading_path ? ` · ${chunk.heading_path}` : ""}{readByMachine(chunk.metadata)}{chunk.token_count ? ` · ${chunk.token_count} tokens` : ""}</span><p>{chunk.text}</p></article>)}</div> : null}
      </div>
      <p className="shared-muted-copy">Only workspace owners and administrators can see stored chunks.</p>
    </section>
  );
}
