import * as PopoverPrimitive from "@radix-ui/react-popover";
import { useEffect, useId, useMemo, useRef, useState, type CSSProperties, type PointerEvent } from "react";
import { ArrowDown, ArrowUp, DotsThree } from "@phosphor-icons/react";
import type { DashboardWorkspaceFigures } from "../lib/sharedApi";
import type { SharedWorkspace } from "../types";
import { Dropdown } from "../components/ui/dropdown";
import { Skeleton } from "../components/ui/skeleton";
import { ICON_SIZE } from "../components/ui/icon";
import { formatDayMonth, formatNumber } from "../lib/locale";
import { formatBytes } from "./format";
import { changeSincePrevious, evidenceSeries, niceScale, PERIOD } from "./dashboardSeries";
import { workspaceColorKey, workspaceColorProps } from "./workspaceColors";
import { WorkspaceIcon } from "./workspaceIcons";

/** A workspace holding less than this share is counted in the "Other" slice, so the donut and its list stay readable. */
const MINIMUM_SHARE = 0.05;
/** How long the loading ring shows when the way of charting changes. */
const SWITCH_MS = 600;
const OTHER = "other";

/** What the donut divides between the workspaces. Another way to look at them is one more entry here. */
interface Metric {
  key: string;
  /** In the menu that chooses it. */
  label: string;
  /** Under the total, in the middle of the ring. */
  unit: string;
  /** In the middle of the greyed ring, when there is nothing to divide. */
  empty: string;
  of: (figures: DashboardWorkspaceFigures) => number;
  format: (value: number) => string;
}

const METRICS: Metric[] = [
  { key: "artifacts", label: "Number of artifacts", unit: "artifacts", empty: "No artifacts", of: (figures) => figures.artifact_count, format: (value) => formatNumber(value) },
  { key: "size", label: "Workspace size", unit: "in total", empty: "No files", of: (figures) => figures.artifact_bytes ?? 0, format: formatBytes },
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

function shares(workspaces: SharedWorkspace[], figures: Record<string, DashboardWorkspaceFigures>, metric: Metric): Share[] {
  const rows = workspaces
    .map((entry) => ({ entry, value: figures[entry.workspace.id] ? metric.of(figures[entry.workspace.id]) : 0 }))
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

/** A part of the whole as a percent: under 1 is said as such, so a small workspace is never shown as nothing. */
function percentText(value: number, total: number): string {
  if (!total || !value) return "0%";
  const percent = (value / total) * 100;
  return percent < 1 ? "<1%" : `${Math.round(percent)}%`;
}

/** The middle of the ring, its thickness, and how far a slice in focus grows on each side. */
const RADIUS = 60;
const STROKE = 20;
const FOCUS = 2;
/** The space between two slices, as an angle. */
const GAP_ANGLE = 0.045;
/** The rounding of a slice's corners. */
const CORNER = 4;

const polar = (cx: number, cy: number, radius: number, angle: number): [number, number] => [cx + radius * Math.cos(angle), cy + radius * Math.sin(angle)];

/**
 * A slice of a ring with rounded corners, from angle `from` to angle `to` (clockwise, in radians). Each corner is an arc of
 * a circle that touches the straight side and the curved one, so the slice stays one shape however thin it is: the rounding
 * shrinks for a slice too narrow to take it.
 */
function slicePath(cx: number, cy: number, inner: number, outer: number, from: number, to: number): string {
  const rounding = Math.max(0, Math.min(CORNER, (outer - inner) / 2 - 0.1, ((to - from) * inner) / 2 - 0.1));
  const outerTurn = Math.asin(rounding / (outer - rounding));
  const innerTurn = Math.asin(rounding / (inner + rounding));
  const outerEdge = (outer - rounding) * Math.cos(outerTurn);
  const innerEdge = (inner + rounding) * Math.cos(innerTurn);
  const point = ([x, y]: [number, number]) => `${x.toFixed(2)},${y.toFixed(2)}`;
  const corner = `A${rounding.toFixed(2)},${rounding.toFixed(2)} 0 0 1 `;
  const wide = to - outerTurn - (from + outerTurn) > Math.PI ? 1 : 0;
  const narrow = to - innerTurn - (from + innerTurn) > Math.PI ? 1 : 0;
  return [
    `M${point(polar(cx, cy, outerEdge, from))}`,
    `${corner}${point(polar(cx, cy, outer, from + outerTurn))}`,
    `A${outer},${outer} 0 ${wide} 1 ${point(polar(cx, cy, outer, to - outerTurn))}`,
    `${corner}${point(polar(cx, cy, outerEdge, to))}`,
    `L${point(polar(cx, cy, innerEdge, to))}`,
    `${corner}${point(polar(cx, cy, inner, to - innerTurn))}`,
    `A${inner},${inner} 0 ${narrow} 0 ${point(polar(cx, cy, inner, from + innerTurn))}`,
    `${corner}${point(polar(cx, cy, innerEdge, from))}`,
    "Z",
  ].join(" ");
}

/** The tile of a workspace, as the sidebar draws it: its colour, its outlined icon (filled when it has the focus). */
function Tile({ filled = false, part, size }: { filled?: boolean; part: Part; size: number }) {
  return <span aria-hidden="true" className="shared-overview-legend-icon" {...part.tone} style={{ ...part.tone.style, "--chip": part.color } as CSSProperties}>
    {part.workspace ? <WorkspaceIcon size={size} weight={filled ? "fill" : "regular"} workspace={part.workspace.workspace} /> : <DotsThree size={size} />}
  </span>;
}

/** The shape of the greyed ring that stands in when there is nothing to divide: it keeps the card as tall as with data. */
const MOCK_FRACTIONS = [0.46, 0.27, 0.17, 0.1];

function EmptyDonut({ metric, rows }: { metric: Metric; rows: Share[] }) {
  let start = 0;
  const slices = MOCK_FRACTIONS.map((fraction) => {
    const slice = { from: start * 2 * Math.PI - Math.PI / 2, to: (start + fraction) * 2 * Math.PI - Math.PI / 2 };
    start += fraction;
    return slice;
  });
  return <div className="shared-overview-donut is-empty">
    <figure>
      <svg aria-label={`${metric.empty} stored yet`} role="img" viewBox="-34 -30 208 196">
        {slices.map(({ from, to }) => <path className="shared-overview-mock" d={slicePath(70, 70, RADIUS - STROKE / 2, RADIUS + STROKE / 2, from + GAP_ANGLE / 2, to - GAP_ANGLE / 2)} key={from} />)}
        <text className="shared-overview-donut-value" style={{ fontSize: 15 }} textAnchor="middle" x="70" y="70">Nothing yet</text>
        <text className="shared-overview-donut-unit" textAnchor="middle" x="70" y="86">{metric.empty} stored</text>
      </svg>
    </figure>
    <ul aria-label="Workspaces" className="shared-overview-legend">
      {rows.map((row) => <li key={row.id}>
        <button disabled type="button">
          <Tile part={row} size={ICON_SIZE.lg} />
          <span className="shared-overview-legend-text"><strong>{row.label}</strong><span className="shared-overview-legend-value">{metric.format(0)}</span></span>
        </button>
      </li>)}
    </ul>
  </div>;
}

/** The share each workspace holds, as a donut; choosing a workspace in the list brings its slice forward, and choosing "Other" opens a menu of the workspaces in it. */
function Donut({ metric, onSelect, selected, rows }: { metric: Metric; onSelect: (id: string | null) => void; selected: string | null; rows: Share[] }) {
  const total = rows.reduce((sum, row) => sum + row.value, 0);
  if (!total) return <EmptyDonut metric={metric} rows={rows} />;
  const named = rows.filter((row) => row.value > 0);
  let start = 0;
  const slices = named.map((row) => {
    const fraction = row.value / total;
    const slice = { row, fraction, from: start * 2 * Math.PI - Math.PI / 2, to: (start + fraction) * 2 * Math.PI - Math.PI / 2 };
    start += fraction;
    return slice;
  });
  const chosen = rows.find((row) => row.id === selected) ?? null;
  const other = rows.find((row) => row.id === OTHER) ?? null;
  const shown = metric.format(chosen ? chosen.value : total);
  const description = slices.map(({ row, fraction }) => `${row.label} ${metric.format(row.value)} (${Math.round(fraction * 100)}%)`).join(", ");
  const toggle = (id: string) => onSelect(chosen?.id === id ? null : id);
  return <div className="shared-overview-donut">
    <figure>
      <svg aria-label={`${metric.label}: ${description}`} role="img" viewBox="-34 -30 208 196">
        {slices.map(({ row, fraction, from, to }) => {
          const focus = chosen?.id === row.id ? FOCUS : 0;
          const shape = { className: chosen && chosen.id !== row.id ? "is-dimmed" : undefined, onClick: () => toggle(row.id), ...row.tone, style: { ...row.tone.style, fill: row.color } };
          return fraction > 0.999
            ? <circle {...shape} cx="70" cy="70" fill="none" key={row.id} r={RADIUS} style={{ ...row.tone.style, stroke: row.color }} strokeWidth={STROKE + focus * 2}><title>{row.label}</title></circle>
            : <path {...shape} d={slicePath(70, 70, RADIUS - STROKE / 2 - focus, RADIUS + STROKE / 2 + focus, from + GAP_ANGLE / 2, to - GAP_ANGLE / 2)} key={row.id}><title>{row.label}</title></path>;
        })}
        {slices.map(({ row, fraction, from, to }) => {
          const angle = (from + to) / 2;
          const cos = Math.cos(angle);
          const sin = Math.sin(angle);
          const begin = RADIUS + STROKE / 2 + FOCUS + 1;
          const edge = begin + 6;
          const place = edge + 4;
          return <g aria-hidden="true" className={chosen && chosen.id !== row.id ? "is-dimmed" : undefined} key={row.id} pointerEvents="none">
            <line className="shared-overview-leader" x1={70 + begin * cos} x2={70 + edge * cos} y1={70 + begin * sin} y2={70 + edge * sin} />
            <text className="shared-overview-percent" textAnchor={cos > 0.25 ? "start" : cos < -0.25 ? "end" : "middle"} x={70 + place * cos + (cos > 0.25 ? 2 : cos < -0.25 ? -2 : 0)} y={70 + place * sin + (sin > 0.25 ? 7 : sin < -0.25 ? -2 : 3)}>{Math.round(fraction * 100)}%</text>
          </g>;
        })}
        <text className="shared-overview-donut-value" style={{ fontSize: shown.length <= 4 ? 27 : shown.length <= 6 ? 21 : 16 }} textAnchor="middle" x="70" y="72">{shown}</text>
        <text className="shared-overview-donut-unit" textAnchor="middle" x="70" y="88">{chosen ? `${percentText(chosen.value, total)} of all` : metric.unit}</text>
      </svg>
    </figure>
    <ul aria-label="Workspaces" className="shared-overview-legend">
      {rows.map((row) => {
        const button = <button aria-expanded={row.id === OTHER ? chosen?.id === OTHER : undefined} aria-haspopup={row.id === OTHER ? "dialog" : undefined} aria-pressed={chosen?.id === row.id} onClick={() => toggle(row.id)} type="button">
          <Tile filled={chosen?.id === row.id} part={row} size={ICON_SIZE.lg} />
          <span className="shared-overview-legend-text"><strong>{row.label}</strong><span className="shared-overview-legend-value">{metric.format(row.value)}</span></span>
        </button>;
        if (row.id !== OTHER || !other) return <li key={row.id}>{button}</li>;
        return <li key={row.id}>
          <PopoverPrimitive.Root onOpenChange={(open) => { if (!open) onSelect(null); }} open={chosen?.id === OTHER}>
            <PopoverPrimitive.Anchor asChild><div>{button}</div></PopoverPrimitive.Anchor>
            <PopoverPrimitive.Portal>
              <PopoverPrimitive.Content
                align="end"
                aria-label="Workspaces in Other"
                className="shared-overview-other"
                collisionPadding={12}
                onInteractOutside={(event) => { if ((event.target as HTMLElement | null)?.closest(".shared-overview-legend")) event.preventDefault(); }}
                onOpenAutoFocus={(event) => event.preventDefault()}
                side="right"
                sideOffset={8}
              >
                <strong>Other</strong>
                <ul>{other.members.map((member) => <li key={member.id}><Tile part={member} size={ICON_SIZE.md} /><span>{member.label}</span><b>{percentText(member.value, total)}</b></li>)}</ul>
              </PopoverPrimitive.Content>
            </PopoverPrimitive.Portal>
          </PopoverPrimitive.Root>
        </li>;
      })}
    </ul>
  </div>;
}

/** A gentle wave drawn greyed when nothing was stored in either period, so the card keeps its height. */
const MOCK_CURRENT = Array.from({ length: PERIOD }, (_, index) => 5 + 3 * Math.sin(index / 3.2) + 1.5 * Math.sin(index / 1.4));
const MOCK_PREVIOUS = Array.from({ length: PERIOD }, (_, index) => 4 + 2.5 * Math.sin(index / 2.6 + 1) + Math.sin(index / 1.1));

/** The least height of what a card draws below its title, so a loading card is as tall as a drawn one. */
const BODY_HEIGHT = 380;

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
  const empty = series.currentTotal === 0 && series.previousTotal === 0;
  const current = empty ? MOCK_CURRENT : series.current;
  const previous = empty ? MOCK_PREVIOUS : series.previous;
  const { top, ticks } = niceScale(Math.max(...current, ...previous));
  const plotWidth = WIDTH - MARGIN.left - MARGIN.right;
  const plotHeight = HEIGHT - MARGIN.top - MARGIN.bottom;
  const x = (index: number) => MARGIN.left + (index / (PERIOD - 1)) * plotWidth;
  const y = (value: number) => MARGIN.top + plotHeight * (1 - value / top);
  const line = (values: number[]) => smoothPath(values.map((value, index) => [x(index), y(value)]));
  const currentLine = line(current);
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
    <div className={empty ? "shared-overview-plot is-empty" : "shared-overview-plot"}>
      <svg aria-label={summary} role="img" viewBox={`0 0 ${WIDTH} ${HEIGHT}`}>
        <defs>
          <linearGradient id={gradient} x1="0" x2="0" y1="0" y2="1"><stop offset="0%" stopColor="var(--chart-1)" stopOpacity="0.28" /><stop offset="100%" stopColor="var(--chart-1)" stopOpacity="0" /></linearGradient>
        </defs>
        {ticks.map((tick) => <g key={tick}>
          <line className="shared-overview-grid" x1={MARGIN.left} x2={WIDTH - MARGIN.right} y1={y(tick)} y2={y(tick)} />
          {empty ? null : <text className="shared-overview-axis" textAnchor="end" x={MARGIN.left - 8} y={y(tick) + 3}>{formatNumber(tick, { notation: "compact" })}</text>}
        </g>)}
        {labelled.map((index) => <text className="shared-overview-axis" key={index} textAnchor={index === 0 ? "start" : index === PERIOD - 1 ? "end" : "middle"} x={x(index)} y={HEIGHT - 6}>{formatDayMonth(`${series.days[index]}T12:00:00Z`)}</text>)}
        <path className="shared-overview-previous" d={line(previous)} fill="none" />
        <path d={area} fill={`url(#${gradient})`} />
        <path className="shared-overview-current" d={currentLine} fill="none" />
        {hover !== null ? <g pointerEvents="none"><line className="shared-overview-guide" x1={x(hover)} x2={x(hover)} y1={MARGIN.top} y2={y(0)} /><circle className="shared-overview-dot" cx={x(hover)} cy={y(current[hover])} r="4" /></g> : null}
        <rect fill="transparent" height={plotHeight} onPointerLeave={() => setHover(null)} onPointerMove={empty ? undefined : track} width={plotWidth} x={MARGIN.left} y={MARGIN.top} />
      </svg>
      {empty ? <p className="shared-overview-empty-note">No files stored in the last {PERIOD * 2} days</p> : null}
      {hover !== null && !empty ? <div className="shared-overview-tip" style={{ left: `${(x(hover) / WIDTH) * 100}%` }}>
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
  const [metricKey, setMetricKey] = useState(METRICS[0].key);
  const [switching, setSwitching] = useState(false);
  const timer = useRef<number | undefined>(undefined);
  useEffect(() => () => window.clearTimeout(timer.current), []);
  function chooseMetric(key: string) {
    if (key === metricKey) return;
    setMetricKey(key);
    setSelected(null);
    setSwitching(true);
    window.clearTimeout(timer.current);
    timer.current = window.setTimeout(() => setSwitching(false), window.matchMedia?.("(prefers-reduced-motion: reduce)").matches ? 0 : SWITCH_MS);
  }
  const metric = METRICS.find((entry) => entry.key === metricKey) ?? METRICS[0];
  const rows = useMemo(() => shares(workspaces, figures, metric), [workspaces, figures, metric]);
  const chosen = rows.find((row) => row.id === selected) ?? null;
  const inScope = useMemo(() => {
    const ids = new Set(chosen ? chosen.ids : workspaces.map((entry) => entry.workspace.id));
    return Object.values(figures).filter((entry) => ids.has(entry.workspace_id));
  }, [chosen, figures, workspaces]);
  if (!workspaces.length) return null;
  const loading = <Skeleton height={BODY_HEIGHT} width="100%" />;
  return <section aria-label="Overview of your workspaces" className="shared-dashboard-overview">
    <article>
      <div className="shared-overview-head"><h2>Evidence by workspace</h2><Dropdown aria-label="Chart the workspaces by" className="shared-overview-metric" onValueChange={chooseMetric} options={METRICS.map((entry) => ({ label: entry.label, value: entry.key }))} value={metric.key} /></div>
      {isLoading ? loading : <div className="shared-overview-body" data-switching={switching ? "true" : undefined}>
        <Donut metric={metric} onSelect={setSelected} rows={rows} selected={selected} />
        {switching ? <div aria-label="Loading" className="shared-overview-switching" role="status"><svg aria-hidden="true" viewBox="0 0 100 100"><circle cx="50" cy="50" fill="none" r="38" strokeWidth="9" /><circle className="shared-overview-spin" cx="50" cy="50" fill="none" r="38" strokeDasharray="60 180" strokeLinecap="round" strokeWidth="9" /></svg></div> : null}
      </div>}
    </article>
    <article><h2>Evidence added</h2>{isLoading ? loading : <EvidenceChart figures={inScope} scope={chosen ? chosen.label : "All workspaces"} />}</article>
  </section>;
}
