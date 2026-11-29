import { useMemo } from "react";
import type { DashboardWorkspaceFigures } from "../lib/sharedApi";
import type { SharedWorkspace } from "../types";
import { Skeleton } from "../components/ui/skeleton";
import { formatNumber } from "../lib/locale";

const RADIUS = 52;
const CIRCUMFERENCE = 2 * Math.PI * RADIUS;
const GAP = 1.5;
/** Workspaces named in a chart before the rest are gathered, so a long list stays readable. */
const SHOWN = 6;

type Row = { id: string; label: string; value: number };
type Pair = { id: string; label: string; tasks: number; memory: number };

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

/** One row per workspace with two bars, the open tasks and the memory cards, on one scale so the rows compare. */
function GroupedBars({ onOpen, rows }: { onOpen: (id: string) => void; rows: Pair[] }) {
  const max = Math.max(...rows.flatMap((row) => [row.tasks, row.memory]), 0);
  if (!max) return <p className="shared-muted-copy">No open tasks or memory cards yet.</p>;
  const width = (value: number) => `${value ? Math.max(3, (value / max) * 100) : 0}%`;
  return <>
    <ul aria-hidden="true" className="shared-overview-key">
      <li><span className="shared-overview-swatch" style={{ background: "var(--chart-1)" }} />Active tasks</li>
      <li><span className="shared-overview-swatch" style={{ background: "var(--chart-2)" }} />Memory cards</li>
    </ul>
    <ul aria-label="Active tasks and memory cards by workspace" className="shared-overview-bars">
      {rows.map((row) => <li key={row.id}>
        <button aria-label={`${row.label}: ${row.tasks} active tasks, ${row.memory} memory cards`} onClick={() => onOpen(row.id)} type="button">
          <span className="shared-overview-bar-name">{row.label}</span>
          <span className="shared-overview-bar-pair">
            <span className="shared-overview-bar-line"><span aria-hidden="true" className="shared-overview-bar-track"><span style={{ width: width(row.tasks), background: "var(--chart-1)" }} /></span><span className="shared-overview-bar-value">{formatNumber(row.tasks)}</span></span>
            <span className="shared-overview-bar-line"><span aria-hidden="true" className="shared-overview-bar-track"><span style={{ width: width(row.memory), background: "var(--chart-2)" }} /></span><span className="shared-overview-bar-value">{formatNumber(row.memory)}</span></span>
          </span>
        </button>
      </li>)}
    </ul>
  </>;
}

/**
 * A first look at every workspace the person can open, before the figures: where the evidence is, and where the open tasks
 * and the memory are. It draws only what the dashboard already fetched, so it adds no request, and every row is a count a
 * reader can verify against the cards below.
 */
export function DashboardOverview({ figures, isLoading, onOpenWorkspace, workspaces }: {
  figures: Record<string, DashboardWorkspaceFigures>;
  isLoading: boolean;
  onOpenWorkspace: (workspace: SharedWorkspace) => void;
  workspaces: SharedWorkspace[];
}) {
  const byId = useMemo(() => new Map(workspaces.map((entry) => [entry.workspace.id, entry])), [workspaces]);
  const measure = (pick: (entry: DashboardWorkspaceFigures) => number): Row[] => workspaces.map((entry) => ({ id: entry.workspace.id, label: entry.workspace.name, value: figures[entry.workspace.id] ? pick(figures[entry.workspace.id]) : 0 }));
  const evidence = useMemo(() => rank(measure((entry) => entry.artifact_count), true), [figures, workspaces]);
  const pairs = useMemo<Pair[]>(() => {
    const memory = new Map(measure((entry) => entry.memory_card_count).map((row) => [row.id, row.value]));
    return rank(measure((entry) => entry.active_task_count), false).map((row) => ({ id: row.id, label: row.label, tasks: row.value, memory: memory.get(row.id) ?? 0 }));
  }, [figures, workspaces]);
  if (!workspaces.length) return null;
  const open = (id: string) => { const entry = byId.get(id); if (entry) onOpenWorkspace(entry); };
  const loading = <Skeleton height={140} width="100%" />;
  return <section aria-label="Overview of your workspaces" className="shared-dashboard-overview">
    <article><h2>Evidence by workspace</h2>{isLoading ? loading : <Donut label="Evidence by workspace" rows={evidence} unit="artifacts" />}</article>
    <article><h2>Tasks and memory by workspace</h2>{isLoading ? loading : <GroupedBars onOpen={open} rows={pairs} />}</article>
  </section>;
}
