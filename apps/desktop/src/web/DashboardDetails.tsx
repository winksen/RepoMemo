import { CodeIcon as Code, FilesIcon as Files, InfoIcon as Info, ListChecksIcon as ListChecks, MagnifyingGlassIcon as MagnifyingGlass, SealCheckIcon as SealCheck, type Icon } from "@phosphor-icons/react";
import type { DashboardBreakdown, DashboardWorkspaceFigures } from "../lib/sharedApi";
import type { ArtifactType } from "../types";
import * as PopoverPrimitive from "@radix-ui/react-popover";
import { IconButton } from "../components/ui/icon-button";
import { SkeletonList } from "../components/ui/skeleton";
import { percentText } from "../components/blocks";
import { formatNumber } from "../lib/locale";
import { ICON_SIZE } from "../components/ui/icon";
import { artifactTypeLabel } from "./format";

/** The types listed by name; the rest are counted together. */
const NAMED_TYPES = 6;
const REVIEW = [["verified", "Verified"], ["active", "Not reviewed"], ["needs_review", "Needs review"], ["outdated", "Outdated"], ["superseded", "Superseded"]] as const;
const PRIORITIES = [["urgent", "Urgent"], ["high", "High"], ["medium", "Medium"], ["low", "Low"]] as const;

/** A button beside a card's title that says how its figures are counted. */
function CountedHow({ children, label }: { children: string; label: string }) {
  return <PopoverPrimitive.Root>
    <PopoverPrimitive.Trigger asChild><IconButton appearance="plain" className="shared-details-info" label={label} size="sm" type="button"><Info size={ICON_SIZE.md} /></IconButton></PopoverPrimitive.Trigger>
    <PopoverPrimitive.Portal>
      <PopoverPrimitive.Content align="end" aria-label={label} className="shared-overview-other" sideOffset={6}><p className="shared-muted-copy">{children}</p></PopoverPrimitive.Content>
    </PopoverPrimitive.Portal>
  </PopoverPrimitive.Root>;
}

/** The breakdowns of every workspace added up. */
export function sumBreakdowns(figures: DashboardWorkspaceFigures[]): DashboardBreakdown {
  const total: DashboardBreakdown = { files_by_type: {}, code_by_language: {}, files_by_review: {}, tasks_by_priority: {}, indexed_files: 0, overdue_tasks: 0, blocked_tasks: 0, done_tasks: 0 };
  for (const { breakdown } of figures) {
    if (!breakdown) continue;
    for (const key of ["files_by_type", "code_by_language", "files_by_review", "tasks_by_priority"] as const) {
      for (const [name, count] of Object.entries(breakdown[key] ?? {})) total[key][name] = (total[key][name] ?? 0) + count;
    }
    total.indexed_files += breakdown.indexed_files ?? 0;
    total.overdue_tasks += breakdown.overdue_tasks;
    total.blocked_tasks += breakdown.blocked_tasks;
    total.done_tasks += breakdown.done_tasks;
  }
  return total;
}

/** The names with the most files first, the small ones together. */
export function ranked(counts: Record<string, number>, labelOf: (name: string) => string = (name) => name): Array<{ label: string; value: number }> {
  const rows = Object.entries(counts).sort(([a, left], [b, right]) => right - left || a.localeCompare(b)).map(([name, value]) => ({ label: labelOf(name), value }));
  const rest = rows.slice(NAMED_TYPES);
  return rest.length ? [...rows.slice(0, NAMED_TYPES), { label: "Other", value: rest.reduce((sum, row) => sum + row.value, 0) }] : rows;
}

/** A second look under the dashboard's charts: what the evidence is, what its code is written in, how much of it was reviewed, how the action items stand and how much is indexed for search. */
export function DashboardDetails({ figures, isLoading }: { figures: DashboardWorkspaceFigures[]; isLoading: boolean }) {
  if (!isLoading && !figures.some((entry) => entry.breakdown)) return null;
  const total = sumBreakdowns(figures);
  const types = ranked(total.files_by_type, (type) => artifactTypeLabel(type as ArtifactType));
  const languages = ranked(total.code_by_language);
  const review = REVIEW.map(([key, label]) => ({ key, label, value: total.files_by_review[key] ?? 0 }));
  const files = review.reduce((sum, row) => sum + row.value, 0);
  const priorities = PRIORITIES.map(([key, label]) => ({ key, label, value: total.tasks_by_priority[key] ?? 0 }));
  const tallest = Math.max(1, ...priorities.map((row) => row.value));
  const bars = (rows: Array<{ label: string; value: number }>) => {
    const largest = Math.max(1, ...rows.map((row) => row.value));
    return <ul className="shared-details-ranked">
      {rows.map((row) => <li key={row.label}><span>{row.label}</span><div aria-hidden="true" className="shared-metric-bar-track"><i style={{ width: `${(row.value / largest) * 100}%` }} /></div><b>{formatNumber(row.value)}</b></li>)}
    </ul>;
  };
  const card = (title: string, Mark: Icon, body: React.ReactNode, info?: React.ReactNode) => <article>
    <header><span aria-hidden="true" className="shared-org-card-mark"><Mark size={24} weight="fill" /></span><h2>{title}</h2>{info}</header>
    {isLoading ? <SkeletonList label={`Loading ${title.toLowerCase()}`} /> : body}
  </article>;
  return <section aria-label="Details of your workspaces" className="shared-dashboard-details">
    {card("Evidence by type", Files, types.length ? bars(types) : <p className="shared-muted-copy">No files stored yet.</p>, <CountedHow label="How evidence is counted">Code is one count for every code file, uploaded or tracked in a linked repository; a repository is not counted as one more. Files a sync skips (such as those over 1 MB) and files since removed from a repository are not counted.</CountedHow>)}
    {card("Code by language", Code, languages.length ? bars(languages) : <p className="shared-muted-copy">No code files yet.</p>)}
    {card("Review status", SealCheck, files ? <>
      <div aria-hidden="true" className="shared-details-stack">{review.filter((row) => row.value).map((row) => <i data-status={row.key} key={row.key} style={{ flexGrow: row.value }} />)}</div>
      <ul className="shared-details-legend">{review.map((row) => <li key={row.key}><i aria-hidden="true" data-status={row.key} /><span>{row.label}</span><b>{formatNumber(row.value)}</b><small>{percentText(row.value, files)}</small></li>)}</ul>
    </> : <p className="shared-muted-copy">No files to review yet.</p>)}
    {card("Action items", ListChecks, <>
      <dl className="shared-details-stats">
        {[["Overdue", total.overdue_tasks], ["Blocked", total.blocked_tasks], ["Done in 30 days", total.done_tasks]].map(([label, value]) => <div key={label}><dt>{label}</dt><dd>{formatNumber(value as number)}</dd></div>)}
      </dl>
      <ul aria-label="Open and in-progress action items by priority" className="shared-details-columns">
        {priorities.map((row) => <li key={row.key}><b>{formatNumber(row.value)}</b><span aria-hidden="true"><i style={{ height: `${(row.value / tallest) * 100}%` }} /></span><small>{row.label}</small></li>)}
      </ul>
    </>)}
    {card("Search indexing", MagnifyingGlass, files ? <div className="shared-details-ring">
      <svg aria-hidden="true" viewBox="0 0 100 100"><circle cx="50" cy="50" r="42" /><circle cx="50" cy="50" pathLength={100} r="42" strokeDasharray={`${(total.indexed_files / files) * 100} 100`} /></svg>
      <strong>{percentText(total.indexed_files, files)}</strong>
      <dl className="shared-details-stats">
        {[["Indexed", total.indexed_files], ["Not indexed", files - total.indexed_files]].map(([label, value]) => <div key={label}><dt>{label}</dt><dd>{formatNumber(value as number)}</dd></div>)}
      </dl>
    </div> : <p className="shared-muted-copy">No files to index yet.</p>)}
  </section>;
}
