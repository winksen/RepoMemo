import { type FormEvent } from "react";
import { useState } from "react";
import { Checkbox } from "../../components/ui/checkbox";
import { FilterChips, FilterMenu } from "../../components/ui/filter-menu";
import { Toolbar } from "../../components/ui/toolbar";
import { MagnifyingGlass as Search, LockKey as Shield } from "@phosphor-icons/react";
import { createSharedMemoryCard, searchSharedMemoryCards } from "../../lib/sharedApi";
import { type MemoryCardSummary } from "../../types";
import { Badge } from "../../components/ui/badge";
import { Button } from "../../components/ui/button";
import { PanelHeading } from "../../components/ui/panel-heading";
import { EmptyState } from "../../components/ui/empty-state";
import { Pagination } from "../../components/ui/pagination";
import { usePagedList } from "../../lib/usePagedList";
import { Combobox } from "../../components/ui/combobox";
import { Field } from "../../components/ui/field";
import { Input } from "../../components/ui/input";
import { SearchField } from "../../components/ui/search-field";
import { MentionTextarea } from "../../components/MentionTextarea";
import { Tooltip } from "../../components/ui/tooltip";
import { showToast } from "../../components/ui/toast";
import { apiMessage, artifactCitation } from "../format";
import { useArtifactPicker, useMemoryCards } from "./data";
import { type WorkspacePage, sectionState } from "./page";
import { submitHint } from "../../lib/submitShortcut";
import { SegmentedControl } from "../../components/ui/segmented-control";
import { GlossaryView } from "./GlossaryView";
import { NamesInFiles } from "./NamesInFiles";

export function MemorySection({ page }: { page: WorkspacePage }) {
  const { accessToken, workspace, workspaceId, canWrite, isSubmitting, setIsSubmitting, setError, load, onOpenMemoryCard } = page;
  const useS = sectionState(page.store, "memory");
  const [memoryQuery, setMemoryQuery] = useS("memoryQuery", "");
  const [memoryResults, setMemoryResults] = useS<MemoryCardSummary[] | null>("memoryResults", null);
  const [memoryTitle, setMemoryTitle] = useS("memoryTitle", "");
  const [memoryBody, setMemoryBody] = useS("memoryBody", "");
  const [memoryArtifactIds, setMemoryArtifactIds] = useS<string[]>("memoryArtifactIds", []);
  const picker = useArtifactPicker(accessToken, workspaceId);
  const [memoryCards] = useMemoryCards(accessToken, workspaceId);
  // Only the cards whose evidence changed, from Filters (V0.11.368).
  const [needsReviewOnly, setNeedsReviewOnly] = useState(false);
  const shownCards = (memoryResults ?? memoryCards).filter((card) => !needsReviewOnly || card.needs_review);
  const paging = usePagedList(shownCards, `${memoryResults ? "found" : "all"}:${needsReviewOnly}`);
  const memoryFilters = needsReviewOnly ? [{ key: "review", label: "Needs review", onRemove: () => setNeedsReviewOnly(false) }] : [];
  const [view, setView] = useS<"cards" | "glossary" | "names">("view", "cards");
  async function addMemory(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setIsSubmitting(true); setError(null);
    try {
      await createSharedMemoryCard(accessToken, workspace.workspace.id, {
        title: memoryTitle,
        bodyMarkdown: memoryBody,
        source: "Team note",
        citations: memoryArtifactIds.flatMap((artifactId) => artifactCitation(picker.known(), artifactId)),
      });
      setMemoryTitle(""); setMemoryBody(""); setMemoryArtifactIds([]);
      await load();
      showToast("success", "Saved.");
    } catch (requestError) { setError(apiMessage(requestError)); } finally { setIsSubmitting(false); }
  }

  async function runMemorySearch(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const nextQuery = memoryQuery.trim();
    if (!nextQuery) { setMemoryResults(null); return; }
    setIsSubmitting(true); setError(null);
    try { setMemoryResults(await searchSharedMemoryCards(accessToken, workspace.workspace.id, nextQuery)); } catch (requestError) { setError(apiMessage(requestError)); } finally { setIsSubmitting(false); }
  }

  return (<>
    {/* The search first, Filters, and the view switch at the end, as on every list (V0.11.368). */}
    <Toolbar end={<SegmentedControl aria-label="Memory view" onValueChange={setView} options={[{ label: "Cards", value: "cards" }, { label: "Glossary", value: "glossary" }, { label: "Names", value: "names" }]} value={view} />} label="Memory filters" search={view !== "cards" ? undefined : <form className="shared-search-form shared-memory-search" onSubmit={runMemorySearch}><SearchField data-list-search aria-label="Search team memory" onValueChange={setMemoryQuery} placeholder="Search team memory" value={memoryQuery} /><Button busy={isSubmitting} type="submit" variant="secondary">Search</Button></form>}>
      {view !== "cards" ? null : <FilterMenu active={memoryFilters}><Checkbox checked={needsReviewOnly} label="Only cards that need review" onCheckedChange={setNeedsReviewOnly} /></FilterMenu>}
    </Toolbar>
    {view !== "cards" ? null : <FilterChips active={memoryFilters} onClearAll={() => setNeedsReviewOnly(false)} />}
    {view === "names" ? <NamesInFiles accessToken={accessToken} onOpenArtifact={page.onOpenArtifact} workspaceId={workspaceId} /> :
    view === "glossary" ? <GlossaryView accessToken={accessToken} canWrite={canWrite} workspaceId={workspaceId} /> :
            <div className="shared-memory-section"><PanelHeading description={shownCards.length} icon={Shield} title="Team memory" />{shownCards.length ? <div className="shared-memory-list">{paging.rows.map((card) => <article key={card.id}><Button className="shared-record-link" onClick={() => onOpenMemoryCard(card.id)} variant="secondary"><strong>{card.title}{card.needs_review ?  <Tooltip content="Evidence this card cites changed, disappeared or was retired"><Badge tone="warning">Needs review</Badge></Tooltip> : null}</strong><span>{card.body_excerpt}</span></Button></article>)}<Pagination {...paging.props} /></div> : memoryResults || needsReviewOnly ? <EmptyState description={needsReviewOnly ? "No card needs review now." : "Try other words, or clear the search."} icon={<Shield size={25} />} title="No memory cards match" /> : <EmptyState description="Save a fact the team should keep, with links to the evidence behind it." icon={<Shield size={25} />} title="No durable memory cards yet" />}{canWrite ? <form className="shared-memory-form" data-list-new onSubmit={addMemory}><Field label="Title" required><Input onChange={(event) => setMemoryTitle(event.target.value)} placeholder="Memory title" value={memoryTitle} /></Field><Field hint={submitHint("saves")} label="Statement" required><MentionTextarea accessToken={accessToken} onValueChange={setMemoryBody} placeholder="A concise durable fact… (type @ to mention a teammate)" value={memoryBody} workspaceId={workspaceId} /></Field><Field className="shared-memory-evidence" label="Evidence links">{(control) => <>{memoryArtifactIds.length ? <ul aria-label="Linked evidence">{memoryArtifactIds.map((artifactId) => { const linked = picker.find(artifactId); return <li key={artifactId}><span>{linked?.title ?? "Missing evidence"}</span><button aria-label={`Remove ${linked?.title ?? "evidence"}`} onClick={() => setMemoryArtifactIds((current) => current.filter((id) => id !== artifactId))} type="button">×</button></li>; })}</ul> : null}<Combobox aria-label="Add an evidence link" emptyLabel="No file matches" id={control.id} onSearch={picker.search} onValueChange={(value) => { if (value) setMemoryArtifactIds((current) => current.includes(value) ? current : [...current, value]); }} options={picker.files.filter((artifact) => !memoryArtifactIds.includes(artifact.id)).map((artifact) => ({ label: artifact.title, value: artifact.id }))} placeholder={memoryArtifactIds.length ? "Add another evidence link" : "Add an evidence link (optional)"} value="" /></>}</Field><Button busy={isSubmitting} type="submit" variant="secondary">Save memory</Button></form> : null}</div>}
  </>);
}
