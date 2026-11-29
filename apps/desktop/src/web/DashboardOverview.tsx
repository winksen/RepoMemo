import { useId, useMemo, useState, type CSSProperties, type PointerEvent } from "react";
import { ArrowDown, ArrowUp, DotsThree } from "@phosphor-icons/react";
import type { DashboardWorkspaceFigures } from "../lib/sharedApi";
import type { SharedWorkspace } from "../types";
import { Skeleton } from "../components/ui/skeleton";
import { ICON_SIZE } from "../components/ui/icon";
import { formatDayMonth, formatNumber } from "../lib/locale";
import { changeSincePrevious, evidenceSeries, niceScale, PERIOD } from "./dashboardSeries";
import { workspaceColorKey, workspaceColorProps } from "./workspaceColors";
import { WorkspaceIcon } from "./workspaceIcons";

/** A workspace holding less than this share of the evidence goes into the "Other" slice, so the donut and its list stay readable. */
const MINIMUM_SHARE = 0.05;
const OTHER = "other";

/** One workspace's slice of the evidence, or the slice of all the workspaces under `MINIMUM_SHARE`. */
interface Share {
  id: string;
  label: string;
  value: number;
  /** The workspaces this slice stands for. */
  ids: string[];
  workspace: SharedWorkspace | null;
  /** The slice's colour: the workspace's own when it has one (as in the sidebar), else a chart colour. */
  color: string;
  /** The props that give an element the workspace's own colour, when it has one. */
  tone: ReturnType<typeof workspaceColorProps>;
}

function shares(workspaces: SharedWorkspace[], figures: Record<string, DashboardWorkspaceFigures>): Share[] {
  const rows = workspaces
    .map((entry) => ({ entry, value: figures[entry.workspace.id]?.artifact_count ?? 0 }))
    .sort((left, right) => right.value - left.value || left.entry.workspace.name.localeCompare(right.entry.workspace.name));
  const color = (index: number) => `var(--chart-${(index % 7) + 1})`;
  const total = rows.reduce((sum, row) => sum + row.value, 0);
  // With nothing stored there is no share to speak of; every workspace is named, and the donut says so.
  const big = rows.filter((row) => (total ? row.value / total >= MINIMUM_SHARE : true));
  const named: Share[] = big.map(({ entry, value }, index) => {
    const tone = workspaceColorProps(workspaceColorKey(entry.workspace));
    return { id: entry.workspace.id, label: entry.workspace.name, value, ids: [entry.workspace.id], workspace: entry, color: tone["data-workspace-color"] ? "var(--color-accent)" : color(index), tone };
  });
  const rest = rows.filter((row) => !big.includes(row));
  if (rest.length) named.push({ id: OTHER, label: `Other (${rest.length})`, value: rest.reduce((sum, row) => sum + row.value, 0), ids: rest.map((row) => row.entry.workspace.id), workspace: null, color: "var(--color-text-subtle)", tone: {} });
  return named;
}

const RADIUS = 50;
const CIRCUMFERENCE = 2 * Math.PI * RADIUS;
const GAP = 2;

/** The share of the evidence each workspace holds, as a donut; choosing a workspace in the list brings its slice forward. */
function Donut({ onSelect, selected, rows }: { onSelect: (id: string | null) => void; selected: string | null; rows: Share[] }) {
  const total = rows.reduce((sum, row) => sum + row.value, 0);
  if (!total) return <p className="shared-muted-copy">Nothing stored yet.</p>;
  const named = rows.filter((row) => row.value > 0);
  let start = 0;
  const slices = named.map((row) => {
    const fraction = row.value / total;
    const slice = { row, fraction, start, length: Math.max(0, fraction * CIRCUMFERENCE - (named.length > 1 ? GAP : 0)) };
    start += fraction;
    return slice;
  });
  const chosen = rows.find((row) => row.id === selected) ?? null;
  const description = slices.map(({ row, fraction }) => `${row.label} ${formatNumber(row.value)} (${Math.round(fraction * 100)}%)`).join(", ");
  return <div className="shared-overview-donut">
    <figure>
      <svg aria-label={`Evidence by workspace: ${description}`} role="img" viewBox="-22 -22 184 184">
        <g fill="none" transform="rotate(-90 70 70)">
          {slices.map(({ row, length, start: from }) => <circle className={chosen && chosen.id !== row.id ? "is-dimmed" : undefined} cx="70" cy="70" key={row.id} onClick={() => onSelect(chosen?.id === row.id ? null : row.id)} r={RADIUS} {...row.tone} style={{ ...row.tone.style, stroke: row.color }} strokeDasharray={`${length} ${CIRCUMFERENCE - length}`} strokeDashoffset={-from * CIRCUMFERENCE} strokeWidth={chosen?.id === row.id ? 24 : 20}><title>{row.label}</title></circle>)}
        </g>
        {slices.map(({ row, fraction, start: from }) => {
          const angle = (from + fraction / 2) * 2 * Math.PI - Math.PI / 2;
          const cos = Math.cos(angle);
          const sin = Math.sin(angle);
          const edge = RADIUS + 12;
          const place = edge + 5;
          return <g aria-hidden="true" className={chosen && chosen.id !== row.id ? "is-dimmed" : undefined} key={row.id} pointerEvents="none">
            <line className="shared-overview-leader" x1={70 + (RADIUS + 11) * cos} x2={70 + edge * cos} y1={70 + (RADIUS + 11) * sin} y2={70 + edge * sin} />
            <text className="shared-overview-percent" textAnchor={cos > 0.25 ? "start" : cos < -0.25 ? "end" : "middle"} x={70 + place * cos + (cos > 0.25 ? 2 : cos < -0.25 ? -2 : 0)} y={70 + place * sin + (sin > 0.25 ? 7 : sin < -0.25 ? -2 : 3)}>{Math.round(fraction * 100)}%</text>
          </g>;
        })}
        <text className="shared-overview-donut-value" textAnchor="middle" x="70" y="69">{formatNumber(chosen ? chosen.value : total)}</text>
        <text className="shared-overview-donut-unit" textAnchor="middle" x="70" y="86">{chosen ? `${Math.round((chosen.value / total) * 100)}% of all` : "artifacts"}</text>
      </svg>
    </figure>
    <ul aria-label="Workspaces" className="shared-overview-legend">
      {rows.map((row) => <li key={row.id}>
        <button aria-pressed={chosen?.id === row.id} className={chosen && chosen.id !== row.id ? "is-dimmed" : undefined} onClick={() => onSelect(chosen?.id === row.id ? null : row.id)} type="button">
          <span aria-hidden="true" className="shared-overview-legend-icon" {...row.tone} style={{ ...row.tone.style, "--chip": row.color } as CSSProperties}>{row.workspace ? <WorkspaceIcon size={ICON_SIZE.lg} weight={chosen?.id === row.id ? "fill" : "regular"} workspace={row.workspace.workspace} /> : <DotsThree size={ICON_SIZE.lg} />}</span>
          <span className="shared-overview-legend-text"><strong>{row.label}</strong><span className="shared-overview-legend-value">{formatNumber(row.value)}</span></span>
        </button>
      </li>)}
    </ul>
  </div>;
}

const WIDTH = 640;
const HEIGHT = 230;
const MARGIN = { left: 34, right: 8, top: 12, bottom: 26 };

/** A smooth path through the points: control points are kept between their neighbours, so a curve never dips below a zero day. */
function smoothPath(points: Array<[number, number]>): string {
  if (points.length < 2) return "";
  let path = `M${points[0][0]},${points[0][1]}`;
  for (let index = 0; index < points.length - 1; index += 1) {
    const [x0, y0] = points[index];
    const [x1, y1] = points[index + 1];
    const middle = (x0 + x1) / 2;
    path += ` C${middle},${y0} ${middle},${y1} ${x1},${y1}`;
  }
  return path;
}

/** The files stored each day over the last 30 days, the 30 days before them dashed behind, with the change between the two. */
function EvidenceChart({ figures, scope }: { figures: DashboardWorkspaceFigures[]; scope: string }) {
  const gradient = useId();
  const [hover, setHover] = useState<number | null>(null);
  const series = useMemo(() => evidenceSeries(figures), [figures]);
  const change = changeSincePrevious(series);
  const { top, ticks } = niceScale(Math.max(...series.current, ...series.previous));
  const plotWidth = WIDTH - MARGIN.left - MARGIN.right;
  const plotHeight = HEIGHT - MARGIN.top - MARGIN.bottom;
  const x = (index: number) => MARGIN.left + (index / (PERIOD - 1)) * plotWidth;
  const y = (value: number) => MARGIN.top + plotHeight * (1 - value / top);
  const line = (values: number[]) => smoothPath(values.map((value, index) => [x(index), y(value)]));
  const currentLine = line(series.current);
  const area = `${currentLine} L${x(PERIOD - 1)},${y(0)} L${x(0)},${y(0)} Z`;
  const labelled = [0, 7, 14, 21, PERIOD - 1];

  function track(event: PointerEvent<SVGRectElement>) {
    const box = event.currentTarget.getBoundingClientRect();
    const ratio = (event.clientX - box.left) / box.width;
    setHover(Math.min(PERIOD - 1, Math.max(0, Math.round(ratio * (PERIOD - 1)))));
  }

  const summary = `${series.currentTotal} files stored in the last ${PERIOD} days, ${series.previousTotal} in the ${PERIOD} days before`;
  return <div className="shared-overview-trend">
    <div className="shared-overview-trend-figure">
      <span className="shared-overview-scope">{scope}</span>
      <strong>{formatNumber(series.currentTotal)}</strong>
      <span className="shared-overview-trend-caption">files stored in the last {PERIOD} days</span>
      {change === null
        ? <span className="shared-overview-delta">{series.currentTotal ? `Nothing in the ${PERIOD} days before` : "Nothing stored yet"}</span>
        : <span className="shared-overview-delta">{change >= 0 ? <ArrowUp color="var(--color-success)" size={ICON_SIZE.sm} weight="bold" /> : <ArrowDown color="var(--color-danger)" size={ICON_SIZE.sm} weight="bold" />}<b>{Math.abs(change)}%</b> vs. the {PERIOD} days before</span>}
    </div>
    <div className="shared-overview-plot">
      <svg aria-label={summary} role="img" viewBox={`0 0 ${WIDTH} ${HEIGHT}`}>
        <defs>
          <linearGradient id={gradient} x1="0" x2="0" y1="0" y2="1"><stop offset="0%" stopColor="var(--chart-1)" stopOpacity="0.28" /><stop offset="100%" stopColor="var(--chart-1)" stopOpacity="0" /></linearGradient>
        </defs>
        {ticks.map((tick) => <g key={tick}>
          <line className="shared-overview-grid" x1={MARGIN.left} x2={WIDTH - MARGIN.right} y1={y(tick)} y2={y(tick)} />
          <text className="shared-overview-axis" textAnchor="end" x={MARGIN.left - 8} y={y(tick) + 3}>{formatNumber(tick, { notation: "compact" })}</text>
        </g>)}
        {labelled.map((index) => <text className="shared-overview-axis" key={index} textAnchor={index === 0 ? "start" : index === PERIOD - 1 ? "end" : "middle"} x={x(index)} y={HEIGHT - 6}>{formatDayMonth(`${series.days[index]}T12:00:00Z`)}</text>)}
        <path className="shared-overview-previous" d={line(series.previous)} fill="none" />
        <path d={area} fill={`url(#${gradient})`} />
        <path className="shared-overview-current" d={currentLine} fill="none" />
        {hover !== null ? <g pointerEvents="none"><line className="shared-overview-guide" x1={x(hover)} x2={x(hover)} y1={MARGIN.top} y2={y(0)} /><circle className="shared-overview-dot" cx={x(hover)} cy={y(series.current[hover])} r="4" /></g> : null}
        <rect fill="transparent" height={plotHeight} onPointerLeave={() => setHover(null)} onPointerMove={track} width={plotWidth} x={MARGIN.left} y={MARGIN.top} />
      </svg>
      {hover !== null ? <div className="shared-overview-tip" style={{ left: `${(x(hover) / WIDTH) * 100}%` }}>
        <strong>{formatDayMonth(`${series.days[hover]}T12:00:00Z`)}</strong>
        <span>{formatNumber(series.current[hover])} stored</span>
        <small>{formatNumber(series.previous[hover])} the same day {PERIOD} days earlier</small>
      </div> : null}
    </div>
  </div>;
}

/**
 * A first look at every workspace the person can open: how much evidence was stored lately, set against the period before,
 * and where the evidence sits. Choosing a workspace in the donut's list brings its slice forward and narrows the trend to it.
 * The figures are the ones the dashboard fetches in its one request, so this adds no request.
 */
export function DashboardOverview({ figures, isLoading, workspaces }: {
  figures: Record<string, DashboardWorkspaceFigures>;
  isLoading: boolean;
  workspaces: SharedWorkspace[];
}) {
  const [selected, setSelected] = useState<string | null>(null);
  const rows = useMemo(() => shares(workspaces, figures), [workspaces, figures]);
  const chosen = rows.find((row) => row.id === selected) ?? null;
  const inScope = useMemo(() => {
    const ids = new Set(chosen ? chosen.ids : workspaces.map((entry) => entry.workspace.id));
    return Object.values(figures).filter((entry) => ids.has(entry.workspace_id));
  }, [chosen, figures, workspaces]);
  if (!workspaces.length) return null;
  const loading = <Skeleton height={200} width="100%" />;
  return <section aria-label="Overview of your workspaces" className="shared-dashboard-overview">
    <article><h2>Evidence by workspace</h2>{isLoading ? loading : <Donut onSelect={setSelected} rows={rows} selected={selected} />}</article>
    <article><h2>Evidence added</h2>{isLoading ? loading : <EvidenceChart figures={inScope} scope={chosen ? chosen.label : "All workspaces"} />}</article>
  </section>;
}
