import * as PopoverPrimitive from "@radix-ui/react-popover";
import { useEffect, useMemo, useRef, useState, type CSSProperties, type PointerEvent } from "react";
import { ArrowDown, ArrowUp, DotsThree } from "@phosphor-icons/react";
import type { DashboardWorkspaceFigures } from "../lib/sharedApi";
import type { SharedWorkspace } from "../types";
import { Dropdown } from "../components/ui/dropdown";
import { Skeleton } from "../components/ui/skeleton";
import { ICON_SIZE } from "../components/ui/icon";
import { formatDayMonth, formatNumber } from "../lib/locale";
import { formatBytes } from "./format";
import { changeSincePrevious, evidenceSeries, niceScale, PERIOD, PERIODS, storedWithin } from "./dashboardSeries";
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

/** A part of the whole as a percent: under 1 is said as such, so a small workspace is never shown as nothing. */
export function percentText(value: number, total: number): string {
  if (!total || !value) return "0%";
  const percent = (value / total) * 100;
  return percent < 1 ? "<1%" : `${Math.round(percent)}%`;
}

/** The middle of the ring, its thickness, and how far a slice in focus grows on each side. */
export const RADIUS = 60;
export const STROKE = 20;
export const FOCUS = 2;
/** The space between two slices, as an angle. */
export const GAP_ANGLE = 0.045;
/** The rounding of a slice's corners. */
const CORNER = 4;

const polar = (cx: number, cy: number, radius: number, angle: number): [number, number] => [cx + radius * Math.cos(angle), cy + radius * Math.sin(angle)];

/**
 * A slice of a ring with rounded corners, from angle `from` to angle `to` (clockwise, in radians). Each corner is an arc of
 * a circle that touches the straight side and the curved one, so the slice stays one shape however thin it is: the rounding
 * shrinks for a slice too narrow to take it.
 */
export function slicePath(cx: number, cy: number, inner: number, outer: number, from: number, to: number): string {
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

/** What of the donut is drawn: all of it (the workspace pages), or only the ring or only the list of workspaces (the dashboard draws the list beneath both its cards). */
type DonutPart = "all" | "figure" | "legend";
const wrapperClass = (part: DonutPart) => (part === "legend" ? "shared-overview-donut-legend" : "shared-overview-donut");

/** The shape of the greyed ring that stands in when there is nothing to divide: it keeps the card as tall as with data. */
const MOCK_FRACTIONS = [0.46, 0.27, 0.17, 0.1];

function EmptyDonut({ metric, part, rows }: { metric: Metric; part: DonutPart; rows: Share[] }) {
  let start = 0;
  const slices = MOCK_FRACTIONS.map((fraction) => {
    const slice = { from: start * 2 * Math.PI - Math.PI / 2, to: (start + fraction) * 2 * Math.PI - Math.PI / 2 };
    start += fraction;
    return slice;
  });
  return <div className={`${wrapperClass(part)} is-empty`}>
    {part === "legend" ? null : <figure>
      <svg aria-label={`${metric.empty} stored yet`} role="img" viewBox="-34 -30 208 196">
        {slices.map(({ from, to }) => <path className="shared-overview-mock" d={slicePath(70, 70, RADIUS - STROKE / 2, RADIUS + STROKE / 2, from + GAP_ANGLE / 2, to - GAP_ANGLE / 2)} key={from} />)}
        <text className="shared-overview-donut-value" style={{ fontSize: 15 }} textAnchor="middle" x="70" y="70">Nothing yet</text>
        <text className="shared-overview-donut-unit" textAnchor="middle" x="70" y="86">{metric.empty} stored</text>
      </svg>
    </figure>}
    {part === "figure" ? null : <ul aria-label="Workspaces" className="shared-overview-legend">
      {rows.map((row) => <li key={row.id}>
        <button disabled type="button">
          <Tile part={row} size={ICON_SIZE.lg} />
          <span className="shared-overview-legend-text"><strong>{row.label}</strong><span className="shared-overview-legend-value">{metric.format(0)}</span></span>
        </button>
      </li>)}
    </ul>}
  </div>;
}

/** The share each workspace holds, as a donut; choosing a workspace in the list brings its slice forward, and choosing "Other" opens a menu of the workspaces in it. */
function Donut({ metric, onSelect, part = "all", selected, rows }: { metric: Metric; onSelect: (id: string | null) => void; part?: DonutPart; selected: string | null; rows: Share[] }) {
  const total = rows.reduce((sum, row) => sum + row.value, 0);
  if (!total) return <EmptyDonut metric={metric} part={part} rows={rows} />;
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
  return <div className={wrapperClass(part)}>
    {part === "legend" ? null : <figure>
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
    </figure>}
    {part === "figure" ? null : <ul aria-label="Workspaces" className="shared-overview-legend">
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
    </ul>}
  </div>;
}

/** Bars drawn greyed when nothing was stored in either period, so the card keeps its height. */
const mockCurrent = (period: number) => Array.from({ length: period }, (_, index) => 5 + 3 * Math.sin(index / 3.2) + 1.5 * Math.sin(index / 1.4));
const mockPrevious = (period: number) => Array.from({ length: period }, (_, index) => 4 + 2.5 * Math.sin(index / 2.6 + 1) + Math.sin(index / 1.1));

/** The least height of what a card draws below its title, so a loading card is as tall as a drawn one. */
export const BODY_HEIGHT = 380;

const WIDTH = 640;
const HEIGHT = 290;
const MARGIN = { left: 40, right: 6, top: 12, bottom: 26 };

/** What the trend adds up for each day. Another way to look is one more entry here. */
export interface TrendMetric {
  key: "count" | "bytes";
  label: string;
  /** After the total: "files stored", "of data stored". */
  caption: string;
  format: (value: number) => string;
}

export const TREND_METRICS: TrendMetric[] = [
  { key: "count", label: "Files stored", caption: "files stored", format: (value) => formatNumber(value) },
  { key: "bytes", label: "Data stored", caption: "of data stored", format: formatBytes },
];

/** The unit the axis counts in, so its labels stay short: nothing for a count, KB, MB or GB for sizes. */
function axisUnit(metric: TrendMetric, largest: number): { divisor: number; suffix: string } {
  if (metric.key === "count") return { divisor: 1, suffix: "" };
  const unit = [["GB", 1024 ** 3], ["MB", 1024 ** 2], ["KB", 1024]].find(([, size]) => largest >= (size as number));
  return unit ? { divisor: unit[1] as number, suffix: ` ${unit[0]}` } : { divisor: 1, suffix: " B" };
}

/** A bar with its top corners rounded. */
function barPath(x: number, y: number, width: number, height: number, rounding: number): string {
  const radius = Math.min(rounding, width / 2, height);
  return `M${x},${y + height} V${y + radius} Q${x},${y} ${x + radius},${y} H${x + width - radius} Q${x + width},${y} ${x + width},${y + radius} V${y + height} Z`;
}

/** Each day of the last 30 as a bar, with the same day of the 30 before beside it, and the change between the two. */
export function EvidenceChart({ figures, metric, period = PERIOD, scope }: { figures: DashboardWorkspaceFigures[]; metric: TrendMetric; /** The days in each of the two periods set side by side. */ period?: number; scope: string }) {
  const [hover, setHover] = useState<number | null>(null);
  const series = useMemo(() => evidenceSeries(figures, Date.now(), metric.key, period), [figures, metric.key, period]);
  const change = changeSincePrevious(series);
  const empty = series.currentTotal === 0 && series.previousTotal === 0;
  const current = empty ? mockCurrent(period) : series.current;
  const previous = empty ? mockPrevious(period) : series.previous;
  const { divisor, suffix } = axisUnit(metric, Math.max(...current, ...previous));
  const { top, ticks } = niceScale(Math.max(...current, ...previous) / divisor);
  const plotWidth = WIDTH - MARGIN.left - MARGIN.right;
  const plotHeight = HEIGHT - MARGIN.top - MARGIN.bottom;
  const slot = plotWidth / period;
  const group = slot * 0.74;
  const barWidth = group / 2 - 0.5;
  const slotX = (index: number) => MARGIN.left + index * slot;
  const y = (value: number) => MARGIN.top + plotHeight * (1 - value / divisor / top);
  const labelCount = Math.min(5, period);
  const labelled = Array.from({ length: labelCount }, (_, index) => Math.round((index * (period - 1)) / (labelCount - 1)));

  function track(event: PointerEvent<SVGRectElement>) {
    const box = event.currentTarget.getBoundingClientRect();
    setHover(Math.min(period - 1, Math.max(0, Math.floor(((event.clientX - box.left) / box.width) * period))));
  }

  const summary = `${metric.format(series.currentTotal)} ${metric.caption} in the last ${period} days, ${metric.format(series.previousTotal)} in the ${period} days before`;
  return <div className="shared-overview-trend">
    <div className="shared-overview-trend-top">
      <div className="shared-overview-trend-figure">
        <span className="shared-overview-scope">{scope}</span>
        <strong>{metric.format(series.currentTotal)}</strong>
        <span className="shared-overview-trend-caption">{metric.caption} in the last {period} days</span>
        {change === null
          ? <span className="shared-overview-delta">{series.currentTotal ? `Nothing in the ${period} days before` : "Nothing stored yet"}</span>
          : <span className="shared-overview-delta">{change >= 0 ? <ArrowUp color="var(--color-success)" size={ICON_SIZE.sm} weight="bold" /> : <ArrowDown color="var(--color-danger)" size={ICON_SIZE.sm} weight="bold" />}<b>{Math.abs(change)}%</b> vs. the {period} days before</span>}
      </div>
      <ul aria-hidden="true" className="shared-overview-key">
        <li><span className="shared-overview-swatch is-current" />Last {period} days</li>
        <li><span className="shared-overview-swatch is-previous" />The {period} before</li>
      </ul>
    </div>
    <div className={empty ? "shared-overview-plot is-empty" : "shared-overview-plot"}>
      <svg aria-label={summary} role="img" viewBox={`0 0 ${WIDTH} ${HEIGHT}`}>
        {ticks.map((tick) => <g key={tick}>
          <line className="shared-overview-grid" x1={MARGIN.left} x2={WIDTH - MARGIN.right} y1={MARGIN.top + plotHeight * (1 - tick / top)} y2={MARGIN.top + plotHeight * (1 - tick / top)} />
          {empty ? null : <text className="shared-overview-axis" textAnchor="end" x={MARGIN.left - 8} y={MARGIN.top + plotHeight * (1 - tick / top) + 3}>{metric.key === "count" ? formatNumber(tick, { notation: "compact" }) : `${formatNumber(tick)}${suffix}`}</text>}
        </g>)}
        {hover !== null && !empty ? <rect className="shared-overview-slot" height={plotHeight} rx="6" width={slot} x={slotX(hover)} y={MARGIN.top} /> : null}
        {current.map((value, index) => {
          const left = slotX(index) + (slot - group) / 2;
          const before = previous[index];
          const now = value;
          return <g key={index}>
            {before > 0 ? <path className="shared-overview-bar is-previous" d={barPath(left, y(before), barWidth, y(0) - y(before), 3)} /> : null}
            {now > 0 ? <path className="shared-overview-bar is-current" d={barPath(left + barWidth + 1, y(now), barWidth, y(0) - y(now), 3)} /> : null}
          </g>;
        })}
        {labelled.map((index) => <text className="shared-overview-axis" key={index} textAnchor={index === 0 ? "start" : index === period - 1 ? "end" : "middle"} x={index === 0 ? slotX(index) : index === period - 1 ? slotX(index) + slot : slotX(index) + slot / 2} y={HEIGHT - 6}>{formatDayMonth(`${series.days[index]}T12:00:00Z`)}</text>)}
        <rect fill="transparent" height={plotHeight} onPointerLeave={() => setHover(null)} onPointerMove={empty ? undefined : track} width={plotWidth} x={MARGIN.left} y={MARGIN.top} />
      </svg>
      {empty ? <p className="shared-overview-empty-note">No files stored in the last {period * 2} days</p> : null}
      {hover !== null && !empty ? <div className="shared-overview-tip" style={{ left: `${((slotX(hover) + slot / 2) / WIDTH) * 100}%` }}>
        <strong>{formatDayMonth(`${series.days[hover]}T12:00:00Z`)}</strong>
        <span>{metric.format(series.current[hover])} stored</span>
        <small>{metric.format(series.previous[hover])} the same day {period} days earlier</small>
      </div> : null}
    </div>
  </div>;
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
  const loading = <Skeleton height={BODY_HEIGHT} width="100%" />;
  return <section aria-label="Overview of your workspaces" className="shared-dashboard-overview is-joined">
    <article>
      <div className="shared-overview-head"><h2>Evidence by workspace</h2></div>
      {isLoading ? loading : <div className="shared-overview-body" data-switching={switching ? "true" : undefined}>
        <Donut metric={metric} onSelect={setSelected} part="figure" rows={rows} selected={selected} />
        {switching ? <Switching /> : null}
      </div>}
    </article>
    <article>
      <div className="shared-overview-head"><h2>Evidence added</h2><div className="shared-overview-controls">
        <Dropdown aria-label="Chart both by" className="shared-overview-metric" onValueChange={(key) => { if (key === metricKey) return; setMetricKey(key); setSelected(null); switchCharts(); }} options={METRICS.map((entry) => ({ label: entry.label, value: entry.key }))} value={metric.key} />
        <Dropdown aria-label="Period of both charts" className="shared-overview-metric" onValueChange={(key) => { if (Number(key) === days) return; setDays(Number(key)); switchCharts(); }} options={PERIODS.map((entry) => ({ label: `Last ${entry} days`, value: String(entry) }))} value={String(days)} />
      </div></div>
      {isLoading ? loading : <div className="shared-overview-body" data-switching={switching ? "true" : undefined}>
        <EvidenceChart figures={inScope} metric={trend} period={days} scope={chosen ? chosen.label : "All workspaces"} />
        {switching ? <Switching /> : null}
      </div>}
    </article>
    <footer className="shared-overview-picker">
      {isLoading ? <Skeleton height={56} width="100%" /> : <Donut metric={metric} onSelect={setSelected} part="legend" rows={rows} selected={selected} />}
    </footer>
  </section>;
}
