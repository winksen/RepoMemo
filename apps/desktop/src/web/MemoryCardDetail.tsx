import { type FormEvent, type ReactNode, useEffect, useRef, useState } from "react";
import { PanelHeading } from "../components/ui/panel-heading";
import { PropertyList } from "../components/ui/property-list";
import { DetailLayout } from "../components/ui/detail-layout";
import { SafeMarkdown } from "../components/SafeMarkdown";
import { ArrowLeft, FileText, MarkdownLogo as Markdown, PencilSimple as Pencil, Trash } from "@phosphor-icons/react";
import { deleteSharedMemoryCard, exportSharedMemoryCard, getSharedMemoryCard, SharedApiError, updateSharedMemoryCard } from "../lib/sharedApi";
import { type ArtifactSummary, type MemoryCardDetail, type Organization, type SharedSession, type SharedWorkspace } from "../types";
import { Button } from "../components/ui/button";
import { PageHeader } from "../components/ui/page-header";
import { Combobox } from "../components/ui/combobox";
import { useConfirm } from "../components/ui/confirm-dialog";
import { EmptyState } from "../components/ui/empty-state";
import { Field } from "../components/ui/field";
import { Input } from "../components/ui/input";
import { SkeletonDocument, SkeletonList } from "../components/ui/skeleton";
import { Tabs, useAddressTab } from "../components/blocks";
import { MentionTextarea } from "../components/MentionTextarea";
import { Toast, showToast } from "../components/ui/toast";
import { SharedLayout } from "../components/SharedLayout";
import { workspaceColorKey } from "./workspaceColors";
import { invalidateKeys, queryClient, workspaceKeys } from "../lib/queryClient";
import { undoTrash } from "../lib/undo";
import { CitingTasks } from "./TaskReferences";
import { CitingProjects } from "./ProjectBrief";
import { useLiveEventHub, useLiveEvents } from "../lib/liveEvents";
import { useServerState } from "../lib/useServerState";
import { useArtifactPicker, useGlossaryTerms } from "./workspace/data";
import { useUnsavedChanges } from "../lib/unsavedChanges";
import { LEDGER_ACTIONS, LIVE_REFRESH_DELAY_MS, type WorkspaceSection } from "./constants";
import { apiMessage, citationLines, formatTime } from "./format";
import { navigate, organizationPath, routePath, workspaceHomePath } from "./router";
import { OrganizationRail, WorkspaceTopbar, workspaceSectionLabel } from "./Organization";
import { ICON_SIZE } from "../components/ui/icon";
import { saveBlob } from "../lib/saveBlob";
import { submitHint } from "../lib/submitShortcut";
import { ViewAtCommit } from "./common";
import { MemoryHistoryPanel } from "../components/MemoryHistoryPanel";
import { ReviewOwnershipPanel } from "../components/ReviewOwnershipPanel";
import { MemoryApprovalPanel } from "../components/MemoryApprovalPanel";
import { MemoryChangesPanel } from "../components/MemoryChangesPanel";
import { discardDraft, loadDraft, saveDraft } from "../lib/drafts";
import { sharedApiUrl } from "../lib/sharedApi";

type EditableCitation = {
  artifact_id: string;
  chunk_id: string | null;
  title: string;
  path: string;
  start_line: number | null;
  end_line: number | null;
  confidence: number | null;
  /** The commit the card cited a repository file at; kept when the card is saved again. */
  commit?: string | null;
};

export function SharedMemoryCardDetail({
  accessToken,
  apiAvailable,
  cardId,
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
  cardId: string;
  onBack: () => void;
  onOpenArtifact: (artifactId: string) => void;
  organization?: Organization;
  organizations: Organization[];
  session: SharedSession;
  signOut: () => void;
  workspace: SharedWorkspace;
  workspaces: SharedWorkspace[];
}) {
  const [tab, chooseTab] = useAddressTab(["history", "changes"]);
  // The card is in the query cache under its workspace: shown at once on a
  // later visit, refetched when the page opens, and marked stale by live events.
  const workspaceId = workspace.workspace.id;
  const glossary = useGlossaryTerms(accessToken, workspaceId);
  const confirm = useConfirm();
  const cardKey = workspaceKeys.memoryCard(workspaceId, cardId);
  const [card, , cardQuery] = useServerState<MemoryCardDetail | null>({
    key: cardKey, fetch: () => getSharedMemoryCard(accessToken, cardId), initial: null, staleTime: 0,
  });
  const [error, setError] = useState<string | null>(null);
  const [isReloading, setIsReloading] = useState(false);
  const isLoading = isReloading || cardQuery.isLoading;
  const [isExporting, setIsExporting] = useState(false);
  const [isEditing, setIsEditing] = useState(false);
  const [isMutating, setIsMutating] = useState(false);
  const [title, setTitle] = useState("");
  const [bodyMarkdown, setBodyMarkdown] = useState("");
  const [source, setSource] = useState("");
  // Evidence being edited: what the card will cite once saved.
  const [citations, setCitations] = useState<EditableCitation[]>([]);
  const [addArtifactId, setAddArtifactId] = useState("");
  // The revision the editor started from, and whether a save found a newer one (V0.6.4).
  const draftScope = { server: sharedApiUrl, userId: session.user.id };
  const [draft, setDraft] = useState(() => loadDraft<{ title: string; bodyMarkdown: string; source: string }>(draftScope, "memory-card", cardId));
  const [baseRevision, setBaseRevision] = useState(0);
  const [hasConflict, setHasConflict] = useState(false);
  const canWrite = workspace.role !== "viewer";
  // The evidence the card cites now, which editing starts from.
  const citedEvidence: EditableCitation[] = (card?.evidence ?? []).filter((entry) => entry.artifact_id && entry.exists).map((entry) => ({
    artifact_id: entry.artifact_id!,
    chunk_id: entry.chunk_id,
    title: entry.title ?? "Untitled evidence",
    path: entry.path ?? "",
    start_line: entry.start_line,
    end_line: entry.end_line,
    confidence: null,
    commit: entry.commit,
  }));
  const citationKey = (list: EditableCitation[]) => list.map((entry) => `${entry.artifact_id}:${entry.chunk_id ?? ""}`).join("|");
  const isDirty = isEditing && Boolean(card) && (
    title !== card!.card.title || bodyMarkdown !== card!.card.body_markdown || source !== card!.card.source || citationKey(citations) !== citationKey(citedEvidence)
  );
  const canLeave = useUnsavedChanges(isDirty, { subject: "your edits to this memory card" });
  // An interrupted edit is kept in this tab (V0.6.5) and offered back; it is never saved by itself.
  useEffect(() => {
    if (!isEditing || !isDirty) return;
    const timer = window.setTimeout(() => saveDraft(draftScope, "memory-card", cardId, { title, bodyMarkdown, source }, baseRevision), 400);
    return () => window.clearTimeout(timer);
  }, [isEditing, isDirty, title, bodyMarkdown, source, baseRevision]);
  // Access that ended takes the draft with it.
  useEffect(() => {
    const status = (cardQuery.error as { status?: number } | null)?.status;
    if (status === 403 || status === 404) { discardDraft(draftScope, "memory-card", cardId); setDraft(null); }
  }, [cardQuery.error]);
  // The evidence a card can cite is the workspace's newest files, read when editing starts.
  const picker = useArtifactPicker(accessToken, workspaceId, isEditing);

  async function load() {
    setIsReloading(true); setError(null);
    try { await invalidateKeys([cardKey]); } finally { setIsReloading(false); }
  }
  useEffect(() => { if (cardQuery.error) setError(apiMessage(cardQuery.error)); }, [cardQuery.error]);

  // Live updates: another person editing this card, or evidence it cites
  // changing (which can make it need review), refreshes it once per burst.
  const liveHub = useLiveEventHub(`/v1/workspaces/${encodeURIComponent(workspaceId)}/events`, accessToken);
  const refreshTimer = useRef<number | null>(null);
  useEffect(() => () => { if (refreshTimer.current !== null) window.clearTimeout(refreshTimer.current); }, []);
  useLiveEvents((event) => {
    const affectsCard = event.type === "resync"
      || (event.type === "activity" && (
        (event.event.action === "memory_updated" && event.event.subject_id === cardId && event.event.actor?.id !== session.user.id)
        || LEDGER_ACTIONS.has(event.event.action)));
    if (!affectsCard || refreshTimer.current !== null) return;
    refreshTimer.current = window.setTimeout(() => {
      refreshTimer.current = null;
      void queryClient.invalidateQueries({ queryKey: cardKey });
    }, LIVE_REFRESH_DELAY_MS);
  }, liveHub);
  useEffect(() => {
    // Text typed into the form is never replaced by someone else's save arriving meanwhile.
    if (isEditing) return;
    setTitle(card?.card.title ?? "");
    setBodyMarkdown(card?.card.body_markdown ?? "");
    setSource(card?.card.source ?? "");
  }, [card?.card.body_markdown, card?.card.source, card?.card.title, isEditing]);

  /** Opens the editor with the text of the interrupted edit; the revision it was based on is kept, so a conflict still shows. */
  function restoreDraft() {
    if (!draft) return;
    startEditing();
    setTitle(draft.value.title);
    setBodyMarkdown(draft.value.bodyMarkdown);
    setSource(draft.value.source);
    if (draft.base !== null) setBaseRevision(draft.base);
    setDraft(null);
  }

  function dropDraft() {
    discardDraft(draftScope, "memory-card", cardId);
    setDraft(null);
  }

  function startEditing() {
    setTitle(card?.card.title ?? "");
    setBodyMarkdown(card?.card.body_markdown ?? "");
    setSource(card?.card.source ?? "");
    setCitations(citedEvidence);
    setBaseRevision(card?.revision ?? 0);
    setHasConflict(false);
    setIsEditing(true);
  }

  /** The newer version is taken as it is and the person's unsaved text is dropped. */
  function useTheirs() {
    setTitle(card?.card.title ?? "");
    setBodyMarkdown(card?.card.body_markdown ?? "");
    setSource(card?.card.source ?? "");
    setCitations(citedEvidence);
    setBaseRevision(card?.revision ?? 0);
    setHasConflict(false);
  }

  /** The person's text stays, based on the newer revision: the next save replaces it knowingly. */
  function keepMine() {
    setBaseRevision(card?.revision ?? 0);
    setHasConflict(false);
  }

  function addCitation() {
    const artifact = picker.find(addArtifactId);
    if (!artifact || citations.some((entry) => entry.artifact_id === artifact.id && entry.chunk_id === null)) return;
    setCitations((current) => [...current, { artifact_id: artifact.id, chunk_id: null, title: artifact.title, path: artifact.path, start_line: null, end_line: null, confidence: null }]);
    setAddArtifactId("");
  }

  /** Saves the card as it is: its evidence is still what it says, so it stops asking for review. */
  async function confirmCard() {
    if (!card) return;
    setIsMutating(true); setError(null);
    try {
      await updateSharedMemoryCard(accessToken, cardId, { title: card.card.title, bodyMarkdown: card.card.body_markdown, source: card.card.source });
      await load();
      showToast("success", "Memory card confirmed.");
    } catch (requestError) { setError(apiMessage(requestError)); } finally { setIsMutating(false); }
  }

  async function exportCard() {
    setIsExporting(true); setError(null);
    try {
      const markdown = await exportSharedMemoryCard(accessToken, cardId);
      const file = new Blob([markdown], { type: "text/markdown;charset=utf-8" });
      await saveBlob(file, `${(card?.card.title ?? "repomemo-memory").replace(/[^a-z0-9-_]+/gi, "-").toLowerCase()}.md`);
    } catch (requestError) { setError(apiMessage(requestError)); } finally { setIsExporting(false); }
  }

  async function saveCard(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setIsMutating(true); setError(null);
    try {
      await updateSharedMemoryCard(accessToken, cardId, { title, bodyMarkdown, source, citations, expectedRevision: baseRevision });
      discardDraft(draftScope, "memory-card", cardId);
      setIsEditing(false);
      await load();
      showToast("success", "Memory card saved.");
    } catch (requestError) {
      if (requestError instanceof SharedApiError && requestError.status === 409) {
        // Not saved, and nothing typed is lost: the form keeps the text while the newer version is fetched.
        setHasConflict(true);
        await load();
      } else setError(apiMessage(requestError));
    } finally { setIsMutating(false); }
  }

  /** Removes the citation that no longer holds (all of a file's citations, or the missing ones), as a new revision. */
  async function dropCitation(artifactId: string | null) {
    if (!card) return;
    setIsMutating(true); setError(null);
    try {
      const kept = citedEvidence.filter((entry) => artifactId === null || entry.artifact_id !== artifactId);
      await updateSharedMemoryCard(accessToken, cardId, { title: card.card.title, bodyMarkdown: card.card.body_markdown, source: card.card.source, citations: kept, expectedRevision: card.revision });
      await load();
      showToast("success", "Citation removed. The card keeps the rest of its evidence.");
    } catch (requestError) { setError(apiMessage(requestError)); } finally { setIsMutating(false); }
  }

  async function removeCard() {
    if (!(await confirm({ action: "Delete", danger: true, description: "It moves to the trash, where it stays for 30 days.", title: `Delete ${card?.card.title ?? "this memory card"}?` }))) return;
    setIsMutating(true); setError(null);
    try { const deletedTitle = card?.card.title ?? ""; await deleteSharedMemoryCard(accessToken, cardId); onBack(); showToast("success", "Memory card deleted.", deletedTitle ? undoTrash(accessToken, workspace.workspace.id, "memory_card", deletedTitle) : undefined); } catch (requestError) { setError(apiMessage(requestError)); } finally { setIsMutating(false); }
  }

  return (
    <SharedRecordLayout accessToken={accessToken} activeSection="memory" apiAvailable={apiAvailable} organization={organization} organizations={organizations} session={session} signOut={signOut} title={card?.card.title ?? "Memory card"} subtitle={card ? `Source: ${card.card.source}` : "Loading durable team memory…"} workspace={workspace} workspaces={workspaces} aside={<>
        {/* The card's state, sources and review beside its text (V0.11.381). */}
        {card ? <section className="shared-record-panel"><PanelHeading icon={FileText} level={3} title="Properties" /><PropertyList items={[
          { label: "State", value: card.review.length ? "Needs review" : "Current" },
          { label: "Source", value: card.card.source },
          { label: "Revision", value: card.revision },
          { label: "Last change", value: formatTime(card.card.updated_at) },
        ]} /></section> : isLoading ? <SkeletonList label="Loading the memory card" rows={4} /> : null}
  <section className="shared-record-panel"><h2>Linked evidence</h2>{card?.evidence.length ? <div className="shared-evidence-links">{card.evidence.map((evidence) => <article key={evidence.link_id}>{evidence.artifact_id && evidence.exists ? <button className="shared-assistant-citation shared-evidence-link-title" onClick={() => onOpenArtifact(evidence.artifact_id!)} type="button"><strong>{evidence.title ?? "Untitled evidence"}</strong></button> : <strong>{evidence.title ?? "Untitled evidence"}{evidence.exists ? "" : " (missing)"}</strong>}<span>{evidence.path ?? evidence.target_id}{citationLines(evidence)}</span>{evidence.artifact_id && evidence.exists ? <ViewAtCommit accessToken={accessToken} citation={{ artifact_id: evidence.artifact_id, commit: evidence.commit, end_line: evidence.end_line, path: evidence.path ?? "", start_line: evidence.start_line }} /> : null}</article>)}</div> : <EmptyState title="This memory card currently has no linked evidence" />}</section>
  {card ? <ReviewOwnershipPanel accessToken={accessToken} canWrite={canWrite} itemId={cardId} kind="memory_card" workspaceId={workspaceId} /> : null}
  {card ? <MemoryApprovalPanel accessToken={accessToken} cardId={cardId} isAdmin={workspace.role === "owner" || workspace.role === "admin"} updatedAt={card.card.updated_at} workspaceId={workspaceId} /> : null}
  {card ? <CitingTasks accessToken={accessToken} kind="memory_card" targetId={cardId} workspaceId={workspaceId} /> : null}
  {card ? <CitingProjects accessToken={accessToken} kind="memory_card" targetId={cardId} workspaceId={workspaceId} /> : null}
      </>}>
      <div className="shared-detail-actions">{canWrite ? <><Button disabled={isLoading || isMutating} onClick={() => { if (!isEditing) startEditing(); else void canLeave().then((leave) => { if (leave) setIsEditing(false); }); }} variant="secondary"><Pencil size={ICON_SIZE.md} /> {isEditing ? "Cancel edit" : "Edit"}</Button><Button className="shared-danger-action" disabled={isLoading || isMutating} onClick={() => void removeCard()} variant="secondary"><Trash size={ICON_SIZE.md} /> Delete</Button></> : null}<Button busy={isExporting} disabled={isLoading || isMutating} onClick={() => void exportCard()} variant="main"><FileText size={ICON_SIZE.md} /> Export Markdown</Button></div>
      <Toast kind="error" message={error} />
      {!card && isLoading ? <SkeletonDocument label="Loading the card text" /> : null}
      {card?.review.length ? <section className="shared-record-panel shared-review-panel"><h2>Needs review</h2><p className="shared-muted-copy">Cited evidence changed. Check the card, edit it or its evidence, or confirm it as it is.</p><ul>{card.review.map((reason, index) => <li key={`${reason.kind}-${index}`}>{reason.detail}{reason.artifact_id ? <> <button className="shared-assistant-citation" onClick={() => onOpenArtifact(reason.artifact_id!)} type="button">Open</button></> : null}</li>)}</ul>{canWrite ? <Button busy={isMutating} onClick={() => void confirmCard()} variant="secondary">Confirm as it is</Button> : null}</section> : null}
      {!isEditing && draft && canWrite ? <section aria-live="polite" className="shared-record-panel" role="status"><h2>Unsaved edit found</h2><p className="shared-muted-copy">An edit of this card from {new Date(draft.savedAt).toLocaleString(undefined, { dateStyle: "medium", timeStyle: "short" })} was not saved. It is kept in this browser tab only and nothing has been published.</p><div className="shared-detail-actions"><Button onClick={restoreDraft} type="button" variant="main">Continue editing</Button><Button onClick={dropDraft} type="button" variant="secondary">Discard it</Button></div></section> : null}
      {isEditing && hasConflict && card ? <section aria-live="polite" className="shared-record-panel shared-review-panel" role="alert"><h2>Someone else saved this card</h2><p className="shared-muted-copy">Your changes were not saved. The card is now at revision {card.revision}; you started from {baseRevision}. Your text is still below.</p><details open><summary>Their version</summary><p><strong>{card.card.title}</strong></p><pre className="shared-version-text">{card.card.body_markdown}</pre></details><div className="shared-detail-actions"><Button onClick={useTheirs} type="button" variant="secondary">Use their version</Button><Button onClick={keepMine} type="button" variant="secondary">Keep mine and save over theirs</Button></div></section> : null}
      <section className="shared-record-panel"><h2>Durable statement</h2>{isEditing ? <form className="shared-record-edit-form" onSubmit={saveCard}><Field label="Title" required><Input onChange={(event) => setTitle(event.target.value)} value={title} /></Field><Field label="Source" required><Input onChange={(event) => setSource(event.target.value)} value={source} /></Field><Field hint={submitHint("saves")} label="Statement" required><MentionTextarea accessToken={accessToken} onValueChange={setBodyMarkdown} value={bodyMarkdown} workspaceId={workspaceId} /></Field><fieldset className="shared-memory-citations"><legend>Evidence this card cites</legend>{citations.length ? <ul>{citations.map((citation, index) => <li key={`${citation.artifact_id}-${citation.chunk_id ?? "file"}-${index}`}><span>{citation.title}{citation.chunk_id ? citationLines(citation) : " (whole file)"}</span><Button onClick={() => setCitations((current) => current.filter((_, position) => position !== index))} variant="secondary">Remove</Button></li>)}</ul> : <EmptyState title="No evidence is cited" />}<div className="shared-memory-citation-add"><Field label="Evidence to add">{(control) => <Combobox aria-label="Evidence to add" emptyLabel="No file matches" id={control.id} onSearch={picker.search} onValueChange={setAddArtifactId} options={picker.files.filter((artifact) => !artifact.repository_id).map((artifact) => ({ label: artifact.title, value: artifact.id }))} placeholder="Add a file…" value={addArtifactId} />}</Field><Button disabled={!addArtifactId} onClick={addCitation} variant="secondary">Add</Button></div></fieldset><Button busy={isMutating} type="submit" variant="main">Save memory</Button></form> : <div className="shared-markdown shared-memory-body"><SafeMarkdown terms={glossary}>{card?.card.body_markdown ?? ""}</SafeMarkdown></div>}</section>
      {/* History and Changes as tabs instead of stacked panels (V0.11.381). */}
      {card ? <Tabs active={tab} className="is-sub" items={[{ key: "history", label: "History", name: "History" }, ...(card.review.length ? [{ key: "changes", label: "Changes", name: "Changes" }] : [])]} label="Memory card sections" onSelect={chooseTab} /> : null}
      {tab === "history" ? card ? <MemoryHistoryPanel accessToken={accessToken} canWrite={canWrite} cardId={cardId} onRestored={() => void load()} updatedAt={card.card.updated_at} /> : null : null}
      {tab === "changes" ? card?.review.length ? <MemoryChangesPanel accessToken={accessToken} canWrite={canWrite} cardId={cardId} isBusy={isMutating} onOpenArtifact={onOpenArtifact} onRemoveCitation={(artifactId) => void dropCitation(artifactId)} updatedAt={card.card.updated_at} /> : null : null}
    </SharedRecordLayout>
  );
}

/** Organization › Workspace › Section › the page itself, each crumb before the last opening its page (V0.11.343). */
function recordBreadcrumb(organization: Organization | undefined, workspace: SharedWorkspace, section: WorkspaceSection, title: string) {
  const crumb = (label: string, href: string) => ({ href, label, onClick: () => navigate(href) });
  return [
    ...(organization ? [crumb(organization.name, organizationPath(organization.id))] : []),
    crumb(workspace.workspace.name, workspaceHomePath(workspace.workspace.id)),
    crumb(workspaceSectionLabel(section), routePath({ name: "workspace", workspaceId: workspace.workspace.id, section })),
    { label: title },
  ];
}

export function SharedRecordLayout({
  accessToken,
  activeSection,
  apiAvailable,
  children,
  organization,
  organizations,
  session,
  signOut,
  subtitle,
  title,
  workspace,
  workspaces,
  aside,
  actions,
}: {
  accessToken: string;
  activeSection: WorkspaceSection;
  apiAvailable: boolean | null;
  children: ReactNode;
  organization?: Organization;
  organizations: Organization[];
  session: SharedSession;
  signOut: () => void;
  subtitle: string;
  title: string;
  workspace: SharedWorkspace;
  workspaces: SharedWorkspace[];
  /** The page's properties, beside its content (V0.11.376); without it the page is one column. */
  aside?: ReactNode;
  /** The page's actions, in its header (V0.11.379). */
  actions?: ReactNode;
}) {
  return (
    <SharedLayout accent={workspaceColorKey(workspace.workspace)} apiAvailable={apiAvailable} onNavigate={navigate} session={session} signOut={signOut} sidebar={<OrganizationRail organizations={organizations} workspaceId={workspace.workspace.id} workspaces={workspaces} />} workspaceNavigation={<WorkspaceTopbar accessToken={accessToken} activeSection={activeSection} onNavigate={(section) => navigate(`/spaces/${encodeURIComponent(workspace.workspace.id)}/${section}`)} workspace={workspace} />}>
      <section className="shared-detail-shell">
        <DetailLayout aside={aside} header={<PageHeader actions={actions} breadcrumb={recordBreadcrumb(organization, workspace, activeSection, title)} description={subtitle} title={title} />}>
          <div className="shared-record-content">{children}</div>
        </DetailLayout>
      </section>
    </SharedLayout>
  );
}

export function SharedRouteNotFound({
  apiAvailable,
  onBack,
  organization,
  organizations,
  session,
  signOut,
  workspace,
  workspaces,
}: {
  apiAvailable: boolean | null;
  onBack: () => void;
  organization?: Organization;
  organizations: Organization[];
  session: SharedSession;
  signOut: () => void;
  workspace?: SharedWorkspace;
  workspaces?: SharedWorkspace[];
}) {
  return (
    <SharedLayout accent={workspace ? workspaceColorKey(workspace.workspace) : null} apiAvailable={apiAvailable} onNavigate={navigate} session={session} signOut={signOut} sidebar={<OrganizationRail organizations={organizations} workspaceId={workspace?.workspace.id} workspaces={workspaces} />} workspaceNavigation={workspace ? <WorkspaceTopbar workspace={workspace} /> : undefined}>
      <section className="shared-page-content shared-route-page" aria-label="Unknown shared route">
        <p className="shared-eyebrow">Shared workspace</p>
        <h1>This address has no shared view.</h1>
        <p className="shared-intro-copy">The requested route is not available, or the workspace is not in your current signed-in membership.</p>
        <Button className="shared-route-action" onClick={onBack} type="button" variant="main"><ArrowLeft size={ICON_SIZE.md} /> Go to workspaces</Button>
      </section>
    </SharedLayout>
  );
}
