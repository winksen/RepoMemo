import { useEffect, useMemo, useRef, useState, type CSSProperties } from "react";
import { DotsThree } from "@phosphor-icons/react";
import type { DashboardWorkspaceFigures } from "../lib/sharedApi";
import type { SharedWorkspace } from "../types";
import { Dropdown } from "../components/ui/dropdown";
import { Skeleton, SkeletonChart, SkeletonDonut } from "../components/ui/skeleton";
import { ICON_SIZE } from "../components/ui/icon";
import { BODY_HEIGHT, DonutCard, FOCUS, GAP_ANGLE, OTHER_ROW, PeriodMenu, percentText, RADIUS, slicePath, STROKE, TrendCard, type DonutMetric, type DonutPart, type DonutRow, type TrendMetric } from "../components/blocks";
import { formatNumber } from "../lib/locale";
import { formatBytes } from "./format";
import { evidenceSeries, PERIOD, PERIODS, storedWithin } from "./dashboardSeries";
import { workspaceColorKey, workspaceColorProps } from "./workspaceColors";
import { WorkspaceIcon } from "./workspaceIcons";

// The geometry and the blocks live in components/blocks; these names stay exported from here for the pages that import them.
export { BODY_HEIGHT, FOCUS, GAP_ANGLE, percentText, RADIUS, slicePath, STROKE };
export type { TrendMetric };

/** A workspace holding less than this share is counted in the "Other" slice, so the donut and its list stay readable. */
const MINIMUM_SHARE = 0.05;
/** How long the loading ring shows when the way of charting changes. */
const SWITCH_MS = 600;
const OTHER = OTHER_ROW;

/** What the donut divides between the workspaces. Another way to look at them is one more entry here. */
interface Metric {
  key: string;
  /** What "Evidence added" adds up when this is chosen, so one menu drives both charts. */
  trend: "count" | "bytes";
  /** In the menu that chooses it. */
  label: string;
  /** Under the total, in the middle of the ring. */
  unit: string;
  /** In the middle of the greyed ring, when there is nothing to divide. */
  empty: string;
  format: (value: number) => string;
}

const METRICS: Metric[] = [
  { key: "artifacts", trend: "count", label: "Files stored", unit: "files added", empty: "No files", format: (value) => formatNumber(value) },
  { key: "size", trend: "bytes", label: "Data stored", unit: "added", empty: "No data", format: formatBytes },
];

/** A workspace's part of the whole. */
interface Part {
  id: string;
  label: string;
  value: number;
  workspace: SharedWorkspace | null;
  /** The slice's colour: the workspace's own when it has one (as in the sidebar), else a chart colour. */
  color: string;
  /** The props that give an element the workspace's own colour, when it has one. */
  tone: ReturnType<typeof workspaceColorProps>;
}

/** One slice: a workspace, or the workspaces under `MINIMUM_SHARE` together. */
interface Share extends Part {
  /** The workspaces this slice stands for. */
  ids: string[];
  /** The workspaces gathered in "Other", largest first; empty for any other slice. */
  members: Part[];
}

function shares(workspaces: SharedWorkspace[], figures: Record<string, DashboardWorkspaceFigures>, valueOf: (figures: DashboardWorkspaceFigures) => number): Share[] {
  const rows = workspaces
    .map((entry) => ({ entry, value: figures[entry.workspace.id] ? valueOf(figures[entry.workspace.id]) : 0 }))
    .sort((left, right) => right.value - left.value || left.entry.workspace.name.localeCompare(right.entry.workspace.name));
  const total = rows.reduce((sum, row) => sum + row.value, 0);
  // With nothing to divide there is no share to speak of; every workspace is named, and the donut says so.
  const big = rows.filter((row) => (total ? row.value / total >= MINIMUM_SHARE : true));
  const color = (index: number) => `var(--chart-${(index % 7) + 1})`;
  const part = ({ entry, value }: (typeof rows)[number], index: number): Part => {
    const tone = workspaceColorProps(workspaceColorKey(entry.workspace));
    return { id: entry.workspace.id, label: entry.workspace.name, value, workspace: entry, color: tone["data-workspace-color"] ? "var(--color-accent)" : color(index), tone };
  };
  const named: Share[] = big.map((row, index) => ({ ...part(row, index), ids: [row.entry.workspace.id], members: [] }));
  const rest = rows.filter((row) => !big.includes(row));
  if (rest.length) named.push({ id: OTHER, label: `Other (${rest.length})`, value: rest.reduce((sum, row) => sum + row.value, 0), workspace: null, color: "var(--color-text-subtle)", tone: {}, ids: rest.map((row) => row.entry.workspace.id), members: rest.map((row, index) => part(row, index)) });
  return named;
}

/** The tile of a workspace, as the sidebar draws it: its colour, its outlined icon (filled when it has the focus). */
function Tile({ filled = false, part, size }: { filled?: boolean; part: Part; size: number }) {
  return <span aria-hidden="true" className="shared-overview-legend-icon" {...part.tone} style={{ ...part.tone.style, "--chip": part.color } as CSSProperties}>
    {part.workspace ? <WorkspaceIcon size={size} weight={filled ? "fill" : "regular"} workspace={part.workspace.workspace} /> : <DotsThree size={size} />}
  </span>;
}

/** What of the donut is drawn: all of it (the workspace pages), or only the ring or only the list of workspaces (the dashboard draws the list beneath both its cards). */
const workspaceRow = (row: Share): DonutRow => ({ id: row.id, label: row.label, value: row.value, color: row.color, tone: row.tone, members: row.members.length ? row.members.map((member) => ({ id: member.id, label: member.label, value: member.value, color: member.color, tone: member.tone })) : undefined });

/** The share each workspace holds, as a donut; choosing a workspace in the list brings its slice forward, and choosing "Other" opens a menu of the workspaces in it. */
function Donut({ metric, onSelect, part = "all", selected, rows }: { metric: Metric; onSelect: (id: string | null) => void; part?: DonutPart; selected: string | null; rows: Share[] }) {
  const byId = new Map<string, Part>();
  for (const row of rows) { byId.set(row.id, row); for (const member of row.members) byId.set(member.id, member); }
  const donutMetric: DonutMetric = { label: metric.label, unit: metric.unit, empty: `${metric.empty} stored yet`, emptyHint: "Files you add appear here.", format: metric.format };
  return <DonutCard legendLabel="Workspaces" listWhenEmpty mark={(row, size, filled) => { const part = byId.get(row.id); return part ? <Tile filled={filled} part={part} size={size} /> : null; }} metric={donutMetric} onSelect={onSelect} part={part} rows={rows.map(workspaceRow)} selected={selected} />;
}


export const TREND_METRICS: TrendMetric[] = [
  { key: "count", label: "Files stored", caption: "files stored", format: (value) => formatNumber(value) },
  { key: "bytes", label: "Data stored", caption: "of data stored", format: formatBytes },
];

/** Each day of the last 30 as a bar, with the same day of the 30 before beside it, and the change between the two. */
export function EvidenceChart({ figures, metric, period = PERIOD, scope }: { figures: DashboardWorkspaceFigures[]; metric: TrendMetric; /** The days in each of the two periods set side by side. */ period?: number; scope: string }) {
  const series = useMemo(() => evidenceSeries(figures, Date.now(), metric.key, period), [figures, metric.key, period]);
  return <TrendCard emptyNote={`No files stored in the last ${period * 2} days`} metric={metric} period={period} scope={scope} series={series} />;
}

/** The loading ring over a card: what is under it stays in place, so the card keeps its height. */
export function Switching() {
  return <div aria-label="Loading" className="shared-overview-switching" role="status"><svg aria-hidden="true" viewBox="0 0 100 100"><circle cx="50" cy="50" fill="none" r="38" strokeWidth="9" /><circle className="shared-overview-spin" cx="50" cy="50" fill="none" r="38" strokeDasharray="60 180" strokeLinecap="round" strokeWidth="9" /></svg></div>;
}

/** Whether a card shows its loading ring, and how to show it: for a moment, and not at all when the system asks for reduced motion. */
export function useBriefSwitch(): [boolean, () => void] {
  const [on, setOn] = useState(false);
  const timer = useRef<number | undefined>(undefined);
  useEffect(() => () => window.clearTimeout(timer.current), []);
  return [on, () => {
    setOn(true);
    window.clearTimeout(timer.current);
    timer.current = window.setTimeout(() => setOn(false), window.matchMedia?.("(prefers-reduced-motion: reduce)").matches ? 0 : SWITCH_MS);
  }];
}

/**
 * A first look at every workspace the person can open: where the evidence sits, and how much was stored lately set against the
 * period before. Choosing a workspace in the donut's list brings its slice forward and narrows the bars to it. Each card has a
 * menu for what it charts. The figures are the ones the dashboard fetches in its one request, so this adds no request.
 */
export function DashboardOverview({ figures, isLoading, workspaces }: {
  figures: Record<string, DashboardWorkspaceFigures>;
  isLoading: boolean;
  workspaces: SharedWorkspace[];
}) {
  const [selected, setSelected] = useState<string | null>(null);
  const [metricKey, setMetricKey] = useState(METRICS[0].key);
  const [days, setDays] = useState<number>(PERIOD);
  const [switching, switchCharts] = useBriefSwitch();
  const metric = METRICS.find((entry) => entry.key === metricKey) ?? METRICS[0];
  const trend = TREND_METRICS.find((entry) => entry.key === metric.trend) ?? TREND_METRICS[0];
  const rows = useMemo(() => {
    const now = Date.now();
    return shares(workspaces, figures, (entry) => storedWithin(entry, metric.trend, days, now));
  }, [workspaces, figures, metric, days]);
  const chosen = rows.find((row) => row.id === selected) ?? null;
  const inScope = useMemo(() => {
    const ids = new Set(chosen ? chosen.ids : workspaces.map((entry) => entry.workspace.id));
    return Object.values(figures).filter((entry) => ids.has(entry.workspace_id));
  }, [chosen, figures, workspaces]);
  if (!workspaces.length) return null;
  return <section aria-label="Overview of your workspaces" className="shared-dashboard-overview is-joined">
    <article>
      <div className="shared-overview-head"><h2>Evidence by workspace</h2></div>
      {isLoading ? <SkeletonDonut height={BODY_HEIGHT} label="Loading evidence by workspace" /> : <div className="shared-overview-body" data-switching={switching ? "true" : undefined}>
        <Donut metric={metric} onSelect={setSelected} part="figure" rows={rows} selected={selected} />
        {switching ? <Switching /> : null}
      </div>}
    </article>
    <article>
      <div className="shared-overview-head"><h2>Evidence added</h2><div className="shared-overview-controls">
        <Dropdown aria-label="Chart both by" className="shared-overview-metric" onValueChange={(key) => { if (key === metricKey) return; setMetricKey(key); setSelected(null); switchCharts(); }} options={METRICS.map((entry) => ({ label: entry.label, value: entry.key }))} value={metric.key} />
        <PeriodMenu label="Period of both charts" onChange={(next) => { setDays(next); switchCharts(); }} periods={PERIODS} value={days} />
      </div></div>
      {isLoading ? <SkeletonChart height={BODY_HEIGHT} label="Loading evidence added" /> : <div className="shared-overview-body" data-switching={switching ? "true" : undefined}>
        <EvidenceChart figures={inScope} metric={trend} period={days} scope={chosen ? chosen.label : "All workspaces"} />
        {switching ? <Switching /> : null}
      </div>}
    </article>
    <footer className="shared-overview-picker">
      {isLoading ? <Skeleton height={56} width="100%" /> : <Donut metric={metric} onSelect={setSelected} part="legend" rows={rows} selected={selected} />}
    </footer>
  </section>;
}
