import { useMemo } from "react";
import type { DashboardWorkspaceFigures } from "../lib/sharedApi";
import type { Organization, SharedWorkspace } from "../types";
import { Skeleton } from "../components/ui/skeleton";
import { formatNumber } from "../lib/locale";

const RADIUS = 52;
const CIRCUMFERENCE = 2 * Math.PI * RADIUS;
const GAP = 1.5;
/** Workspaces named in a chart before the rest are gathered, so a long list stays readable. */
const SHOWN = 6;

type Row = { id: string; label: string; value: number };

/** Rows with the largest first, the rows past `SHOWN` gathered in one "Other" row when `gather` is set. */
function rank(rows: Row[], gather: boolean): Row[] {
  const sorted = [...rows].sort((left, right) => right.value - left.value || left.label.localeCompare(right.label));
  if (sorted.length <= SHOWN) return sorted;
  const head = sorted.slice(0, SHOWN);
  if (!gather) return head;
  const rest = sorted.slice(SHOWN);
  return [...head, { id: "other", label: `Other (${rest.length})`, value: rest.reduce((sum, row) => sum + row.value, 0) }];
}

function Donut({ label, rows, unit }: { label: string; rows: Row[]; unit: string }) {
  const total = rows.reduce((sum, row) => sum + row.value, 0);
  if (!total) return <p className="shared-muted-copy">Nothing stored yet.</p>;
  const named = rows.filter((row) => row.value > 0);
  let offset = 0;
  const slices = named.map((row, index) => {
    const fraction = row.value / total;
    const length = Math.max(0, fraction * CIRCUMFERENCE - (named.length > 1 ? GAP : 0));
    const slice = { row, fraction, length, offset, color: row.id === "other" ? "var(--color-text-subtle)" : `var(--chart-${(index % 7) + 1})` };
    offset += fraction * CIRCUMFERENCE;
    return slice;
  });
  const description = slices.map(({ row }) => `${row.label} ${formatNumber(row.value)}`).join(", ");
  return <figure className="shared-overview-donut">
    <svg aria-label={`${label}: ${description}`} role="img" viewBox="0 0 140 140">
      <g fill="none" strokeWidth="18" transform="rotate(-90 70 70)">
        {slices.map(({ row, color, length, offset: start }) => <circle cx="70" cy="70" key={row.id} r={RADIUS} stroke={color} strokeDasharray={`${length} ${CIRCUMFERENCE - length}`} strokeDashoffset={-start}><title>{row.label}</title></circle>)}
      </g>
      <text className="shared-overview-donut-value" textAnchor="middle" x="70" y="70">{formatNumber(total)}</text>
      <text className="shared-overview-donut-unit" textAnchor="middle" x="70" y="86">{unit}</text>
    </svg>
    <figcaption>
      <ul className="shared-overview-legend">
        {slices.map(({ row, color }) => <li key={row.id}>
          <span aria-hidden="true" className="shared-overview-swatch" style={{ background: color }} />
          <strong>{row.label}</strong>
          <span>{formatNumber(row.value)}</span>
        </li>)}
      </ul>
    </figcaption>
  </figure>;
}

function Bars({ label, onOpen, rows }: { label: string; onOpen?: (id: string) => void; rows: Row[] }) {
  const max = Math.max(...rows.map((row) => row.value), 0);
  if (!max) return <p className="shared-muted-copy">Nothing here yet.</p>;
  return <ul aria-label={label} className="shared-overview-bars">
    {rows.map((row) => {
      const body = <>
        <span className="shared-overview-bar-name">{row.label}</span>
        <span aria-hidden="true" className="shared-overview-bar-track"><span style={{ width: `${Math.max(row.value ? 3 : 0, (row.value / max) * 100)}%` }} /></span>
        <span className="shared-overview-bar-value">{formatNumber(row.value)}</span>
      </>;
      return <li key={row.id}>{onOpen ? <button onClick={() => onOpen(row.id)} type="button">{body}</button> : <div>{body}</div>}</li>;
    })}
  </ul>;
}

/**
 * A first look at every workspace the person can open, before the figures: where the evidence is, where the open tasks are,
 * where the memory is and how the workspaces spread over the organizations. It draws only what the dashboard already
 * fetched, so it adds no request, and every row is a count a reader can verify against the cards below.
 */
export function DashboardOverview({ figures, isLoading, onOpenWorkspace, organizations, workspaces }: {
  figures: Record<string, DashboardWorkspaceFigures>;
  isLoading: boolean;
  onOpenWorkspace: (workspace: SharedWorkspace) => void;
  organizations: Organization[];
  workspaces: SharedWorkspace[];
}) {
  const byId = useMemo(() => new Map(workspaces.map((entry) => [entry.workspace.id, entry])), [workspaces]);
  const measure = (pick: (entry: DashboardWorkspaceFigures) => number): Row[] => workspaces.map((entry) => ({ id: entry.workspace.id, label: entry.workspace.name, value: figures[entry.workspace.id] ? pick(figures[entry.workspace.id]) : 0 }));
  const evidence = useMemo(() => rank(measure((entry) => entry.artifact_count), true), [figures, workspaces]);
  const tasks = useMemo(() => rank(measure((entry) => entry.active_task_count), false), [figures, workspaces]);
  const memory = useMemo(() => rank(measure((entry) => entry.memory_card_count), false), [figures, workspaces]);
  const perOrganization = useMemo(() => rank(organizations.map((organization) => ({ id: organization.id, label: organization.name, value: workspaces.filter((entry) => entry.organization_id === organization.id).length })), false), [organizations, workspaces]);
  if (!workspaces.length) return null;
  const open = (id: string) => { const entry = byId.get(id); if (entry) onOpenWorkspace(entry); };
  const loading = <Skeleton height={140} width="100%" />;
  return <section aria-label="Overview of your workspaces" className="shared-dashboard-overview">
    <article><h2>Evidence by workspace</h2>{isLoading ? loading : <Donut label="Evidence by workspace" rows={evidence} unit="artifacts" />}</article>
    <article><h2>Active tasks</h2>{isLoading ? loading : <Bars label="Active tasks by workspace" onOpen={open} rows={tasks} />}</article>
    <article><h2>Memory cards</h2>{isLoading ? loading : <Bars label="Memory cards by workspace" onOpen={open} rows={memory} />}</article>
    <article><h2>Workspaces by organization</h2><Bars label="Workspaces by organization" rows={perOrganization} /></article>
  </section>;
}
