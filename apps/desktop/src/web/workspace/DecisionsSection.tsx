import { ScalesIcon as Scales } from "@phosphor-icons/react";
import { SearchField } from "../../components/ui/search-field";
import { DataTable } from "../../components/blocks";
import { useMemo, useState } from "react";
import { Badge, type BadgeTone } from "../../components/ui/badge";
import { Button } from "../../components/ui/button";
import { EmptyState } from "../../components/ui/empty-state";
import { PanelHeading } from "../../components/ui/panel-heading";
import { SegmentedControl } from "../../components/ui/segmented-control";
import { workspaceKeys } from "../../lib/queryClient";
import { getSharedDecisions } from "../../lib/sharedApi";
import { useServerState } from "../../lib/useServerState";
import type { DecisionEntry } from "../../types";
import { type WorkspacePage } from "./page";
import { WriteDecisionDialog } from "./WriteDecision";
import { invalidateKeys } from "../../lib/queryClient";

export type DecisionFilter = "all" | "proposed" | "accepted" | "superseded" | "rejected";

const STATUS_LABEL: Record<string, string> = { proposed: "Proposed", accepted: "Accepted", superseded: "Superseded", rejected: "Rejected" };
const STATUS_TONE: Record<string, BadgeTone> = { proposed: "info", accepted: "success", superseded: "warning", rejected: "danger" };

/** A decision with the ones it replaced, the nearest first. */
export interface DecisionGroup { decision: DecisionEntry; earlier: DecisionEntry[] }

/**
 * The decisions as the page lists them (V0.11.298). With every status, each current decision is followed, folded, by the ones it
 * replaced. With one status the decisions of that status are listed on their own, none folded.
 */
export function groupDecisions(decisions: DecisionEntry[], filter: DecisionFilter): DecisionGroup[] {
  if (filter !== "all") return decisions.filter((entry) => entry.status === filter).map((decision) => ({ decision, earlier: [] }));
  const byId = new Map(decisions.map((entry) => [entry.artifact_id, entry]));
  const earlierOf = (entry: DecisionEntry, seen: Set<string>): DecisionEntry[] => entry.replaces.flatMap((ref) => {
    const found = byId.get(ref.id);
    if (!found || seen.has(found.artifact_id)) return [];
    seen.add(found.artifact_id);
    return [found, ...earlierOf(found, seen)];
  });
  const groups = decisions.filter((entry) => !entry.superseded_by).map((decision) => ({ decision, earlier: earlierOf(decision, new Set([decision.artifact_id])) }));
  // Replacements that loop back have no current decision; each is still listed once.
  const covered = new Set(groups.flatMap((group) => [group.decision.artifact_id, ...group.earlier.map((entry) => entry.artifact_id)]));
  for (const entry of decisions) {
    if (covered.has(entry.artifact_id)) continue;
    const earlier = earlierOf(entry, new Set([entry.artifact_id]));
    groups.push({ decision: entry, earlier });
    covered.add(entry.artifact_id);
    for (const other of earlier) covered.add(other.artifact_id);
  }
  return groups;
}

function citing(entry: DecisionEntry): string {
  const parts = [
    entry.tasks ? `${entry.tasks} ${entry.tasks === 1 ? "task" : "tasks"}` : "",
    entry.projects ? `${entry.projects} ${entry.projects === 1 ? "project" : "projects"}` : "",
    entry.cards ? `${entry.cards} memory ${entry.cards === 1 ? "card" : "cards"}` : "",
  ].filter(Boolean);
  return parts.length ? `Cited by ${parts.join(", ")}` : "Not cited yet";
}


/**
 * The Decisions tab (V0.11.298): the files that hold a decision record, with their status, date and deciders, and how many tasks,
 * projects and memory cards name each. A decision that was replaced is folded under the one that replaced it.
 */
export function DecisionsSection({ page }: { page: WorkspacePage }) {
  const { accessToken, workspaceId, canWrite, onOpenArtifact } = page;
  const [writing, setWriting] = useState(false);
  const [filter, setFilter] = useState<DecisionFilter>("all");
  const [open, setOpen] = useState<Set<string>>(new Set());
  const [decisions, , query] = useServerState<DecisionEntry[]>({ key: workspaceKeys.decisions(workspaceId), fetch: () => getSharedDecisions(accessToken, workspaceId), initial: [] });
  const groups = useMemo(() => groupDecisions(decisions, filter), [decisions, filter]);
  const [search, setSearch] = useState("");
  const words = search.trim().toLowerCase();
  // Each group's newest decision, then its earlier ones while it is open; a search keeps the groups whose decision matches.
  const rows = groups.filter(({ decision }) => !words || decision.title.toLowerCase().includes(words)).flatMap(({ decision, earlier }) => [{ decision, earlier, folded: false }, ...(open.has(decision.artifact_id) ? earlier.map((entry) => ({ decision: entry, earlier: [] as DecisionEntry[], folded: true })) : [])]);
  const toggle = (id: string) => setOpen((current) => { const next = new Set(current); if (!next.delete(id)) next.add(id); return next; });
  return (
    <div className="shared-task-workspace">
      <PanelHeading
        actions={<>{canWrite ? <Button onClick={() => setWriting(true)} type="button" variant="main">Write a decision</Button> : null}</>}
        description={<>{decisions.length} {decisions.length === 1 ? "decision" : "decisions"}</>}
        icon={Scales}
        title="Decisions"
      />
      <div className="shared-glossary-toolbar"><SearchField aria-label="Search decisions" onValueChange={setSearch} placeholder="Search decisions by title" value={search} /><SegmentedControl aria-label="Show decisions by status" onValueChange={setFilter} options={[{ label: "All", value: "all" }, { label: "Accepted", value: "accepted" }, { label: "Proposed", value: "proposed" }, { label: "Superseded", value: "superseded" }, { label: "Rejected", value: "rejected" }]} value={filter} /></div>
      {/* A table of decisions, a replaced one folded under the one that replaced it (V0.11.369). */}
      {rows.length ? <DataTable
        columns={[
          { header: "Decision", key: "title", render: ({ decision, earlier, folded }) => <><button className="rm-map-link" onClick={() => onOpenArtifact(decision.artifact_id)} type="button">{folded ? "↳ " : ""}{decision.title}</button>{decision.superseded_by ? <small className="shared-muted-copy"> · replaced by {decision.superseded_by.title}</small> : null}{earlier.length ? <> <Button aria-expanded={open.has(decision.artifact_id)} onClick={() => toggle(decision.artifact_id)} type="button" variant="secondary">{open.has(decision.artifact_id) ? "Hide" : "Show"} {earlier.length} earlier</Button></> : null}</>, rowHeader: true },
          { header: "Status", key: "status", render: ({ decision }) => <Badge tone={STATUS_TONE[decision.status] ?? "neutral"}>{STATUS_LABEL[decision.status] ?? decision.status}</Badge> },
          { header: "Decided", key: "date", render: ({ decision }) => decision.decided_on ?? "" },
          { header: "By", key: "deciders", render: ({ decision }) => decision.deciders.join(", ") },
          { header: "Cited", key: "cited", render: ({ decision }) => citing(decision) },
        ]}
        empty={{ title: "No decision to show" }}
        pageKey={`${filter}:${search}`}
        rowClassName={({ folded }) => folded ? "is-earlier" : undefined}
        rowKey={({ decision }) => decision.artifact_id}
        rows={rows}
      />
        : query.isLoading ? null : <EmptyState action={decisions.length ? <Button onClick={() => { setFilter("all"); setSearch(""); }} type="button" variant="secondary">Clear filters</Button> : canWrite ? <Button onClick={() => setWriting(true)} type="button" variant="main">Write a decision</Button> : null} description={decisions.length ? "No decision matches the search and status." : "A file of the kind decision, such as an architecture decision record in a decisions folder, is listed here with its status, date and deciders."} icon={<Scales size={25} />} title={decisions.length ? "No decisions to show" : "No decisions yet"} />}
      <WriteDecisionDialog accessToken={accessToken} onClose={() => setWriting(false)} onSaved={(id) => { setWriting(false); void invalidateKeys([workspaceKeys.decisions(workspaceId)]); onOpenArtifact(id); }} open={writing} workspaceId={workspaceId} />
    </div>
  );
}
