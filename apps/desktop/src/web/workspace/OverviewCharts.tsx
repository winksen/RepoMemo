import { useMemo, useState, type CSSProperties } from "react";
import type { Icon } from "@phosphor-icons/react";
import type { DashboardWorkspaceFigures } from "../../lib/sharedApi";
import type { WorkspaceMetricBreakdown } from "../../types";
import { Dropdown } from "../../components/ui/dropdown";
import { Skeleton } from "../../components/ui/skeleton";
import { ICON_SIZE } from "../../components/ui/icon";
import { formatNumber } from "../../lib/locale";
import { BODY_HEIGHT, EvidenceChart, FOCUS, GAP_ANGLE, percentText, RADIUS, slicePath, STROKE, Switching, TREND_METRICS, useBriefSwitch, type TrendMetric } from "../DashboardOverview";

/** The slices a breakdown shows before the rest are gathered in "Other", so the ring and its list stay readable. */
const MAX_SLICES = 5;
const OTHER = "other";

/** One way of dividing a workspace's evidence: by type, by size, by language. Another way is one more entry in the list the card gets. */
export interface Breakdown {
  key: string;
  /** In the menu that chooses it. */
  label: string;
  /** Under the total, in the middle of the ring. */
  unit: string;
  /** What the ring says when there is nothing to divide. */
  empty: string;
  items: WorkspaceMetricBreakdown[];
  format: (value: number) => string;
  icon: Icon;
}

interface Slice {
  id: string;
  label: string;
  value: number;
  color: string;
}

function slices(items: WorkspaceMetricBreakdown[]): Slice[] {
  const sorted = items.filter((item) => item.value > 0).sort((left, right) => right.value - left.value || left.label.localeCompare(right.label));
  const named: Slice[] = sorted.slice(0, MAX_SLICES).map((item, index) => ({ id: item.label, label: item.label, value: item.value, color: `var(--chart-${(index % 7) + 1})` }));
  const rest = sorted.slice(MAX_SLICES);
  if (rest.length) named.push({ id: OTHER, label: `Other (${rest.length})`, value: rest.reduce((sum, item) => sum + item.value, 0), color: "var(--color-text-subtle)" });
  return named;
}

/** The shape of the greyed ring that stands in when there is nothing to divide, so the card keeps its height. */
const MOCK_FRACTIONS = [0.46, 0.27, 0.17, 0.1];

function BreakdownDonut({ breakdown, onSelect, selected }: { breakdown: Breakdown; onSelect: (id: string | null) => void; selected: string | null }) {
  const parts = useMemo(() => slices(breakdown.items), [breakdown.items]);
  const total = parts.reduce((sum, part) => sum + part.value, 0);
  const Glyph = breakdown.icon;
  let start = 0;
  const arcs = (total ? parts.map((part) => part.value / total) : MOCK_FRACTIONS).map((fraction) => {
    const arc = { fraction, from: start * 2 * Math.PI - Math.PI / 2, to: (start + fraction) * 2 * Math.PI - Math.PI / 2 };
    start += fraction;
    return arc;
  });
  const chosen = parts.find((part) => part.id === selected) ?? null;
  const shown = breakdown.format(chosen ? chosen.value : total);
  const toggle = (id: string) => onSelect(chosen?.id === id ? null : id);
  const description = parts.map((part) => `${part.label} ${breakdown.format(part.value)} (${percentText(part.value, total)})`).join(", ");

  if (!total) {
    return <div className="shared-overview-donut is-empty">
      <figure>
        <svg aria-label={breakdown.empty} role="img" viewBox="-34 -30 208 196">
          {arcs.map(({ from, to }) => <path className="shared-overview-mock" d={slicePath(70, 70, RADIUS - STROKE / 2, RADIUS + STROKE / 2, from + GAP_ANGLE / 2, to - GAP_ANGLE / 2)} key={from} />)}
          <text className="shared-overview-donut-value" style={{ fontSize: 15 }} textAnchor="middle" x="70" y="70">Nothing yet</text>
          <text className="shared-overview-donut-unit" textAnchor="middle" x="70" y="86">{breakdown.empty}</text>
        </svg>
      </figure>
    </div>;
  }

  return <div className="shared-overview-donut">
    <figure>
      <svg aria-label={`${breakdown.label}: ${description}`} role="img" viewBox="-34 -30 208 196">
        {parts.map((part, index) => {
          const { fraction, from, to } = arcs[index];
          const focus = chosen?.id === part.id ? FOCUS : 0;
          const className = chosen && chosen.id !== part.id ? "is-dimmed" : undefined;
          return fraction > 0.999
            ? <circle className={className} cx="70" cy="70" fill="none" key={part.id} onClick={() => toggle(part.id)} r={RADIUS} stroke={part.color} strokeWidth={STROKE + focus * 2}><title>{part.label}</title></circle>
            : <path className={className} d={slicePath(70, 70, RADIUS - STROKE / 2 - focus, RADIUS + STROKE / 2 + focus, from + GAP_ANGLE / 2, to - GAP_ANGLE / 2)} fill={part.color} key={part.id} onClick={() => toggle(part.id)}><title>{part.label}</title></path>;
        })}
        {parts.map((part, index) => {
          const { fraction, from, to } = arcs[index];
          const angle = (from + to) / 2;
          const cos = Math.cos(angle);
          const sin = Math.sin(angle);
          const begin = RADIUS + STROKE / 2 + FOCUS + 1;
          const edge = begin + 6;
          const place = edge + 4;
          return <g aria-hidden="true" className={chosen && chosen.id !== part.id ? "is-dimmed" : undefined} key={part.id} pointerEvents="none">
            <line className="shared-overview-leader" x1={70 + begin * cos} x2={70 + edge * cos} y1={70 + begin * sin} y2={70 + edge * sin} />
            <text className="shared-overview-percent" textAnchor={cos > 0.25 ? "start" : cos < -0.25 ? "end" : "middle"} x={70 + place * cos + (cos > 0.25 ? 2 : cos < -0.25 ? -2 : 0)} y={70 + place * sin + (sin > 0.25 ? 7 : sin < -0.25 ? -2 : 3)}>{Math.round(fraction * 100)}%</text>
          </g>;
        })}
        <text className="shared-overview-donut-value" style={{ fontSize: shown.length <= 4 ? 27 : shown.length <= 6 ? 21 : 16 }} textAnchor="middle" x="70" y="72">{shown}</text>
        <text className="shared-overview-donut-unit" textAnchor="middle" x="70" y="88">{chosen ? `${percentText(chosen.value, total)} of all` : breakdown.unit}</text>
      </svg>
    </figure>
    <ul aria-label={breakdown.label} className="shared-overview-legend">
      {parts.map((part) => <li key={part.id}>
        <button aria-pressed={chosen?.id === part.id} onClick={() => toggle(part.id)} type="button">
          <span aria-hidden="true" className="shared-overview-legend-icon" style={{ "--chip": part.color } as CSSProperties}><Glyph size={ICON_SIZE.lg} weight={chosen?.id === part.id ? "fill" : "regular"} /></span>
          <span className="shared-overview-legend-text"><strong>{part.label}</strong><span className="shared-overview-legend-value">{breakdown.format(part.value)}</span></span>
        </button>
      </li>)}
    </ul>
  </div>;
}

/**
 * The two cards at the top of a workspace's Overview, in the layout of the dashboard's: how the evidence divides (by type, by
 * size, by language; each way is a choice in the card's menu) and how much was stored lately set against the period before.
 * The breakdowns come from the metrics the page already holds; the bars from the dashboard's figures for this workspace.
 */
export function WorkspaceEvidenceCards({ breakdowns, figures, loadingBreakdowns, loadingFigures }: {
  breakdowns: Breakdown[];
  figures: DashboardWorkspaceFigures | null;
  loadingBreakdowns: boolean;
  loadingFigures: boolean;
}) {
  const [breakdownKey, setBreakdownKey] = useState(breakdowns[0].key);
  const [selected, setSelected] = useState<string | null>(null);
  const [trendKey, setTrendKey] = useState<TrendMetric["key"]>(TREND_METRICS[0].key);
  const [switchingDonut, switchDonut] = useBriefSwitch();
  const [switchingTrend, switchTrend] = useBriefSwitch();
  const breakdown = breakdowns.find((entry) => entry.key === breakdownKey) ?? breakdowns[0];
  const trend = TREND_METRICS.find((entry) => entry.key === trendKey) ?? TREND_METRICS[0];
  const loading = <Skeleton height={BODY_HEIGHT} width="100%" />;
  const trendFigures = useMemo(() => (figures ? [figures] : []), [figures]);
  return <section aria-label="Overview of this workspace's evidence" className="shared-dashboard-overview">
    <article>
      <div className="shared-overview-head"><h2>Evidence breakdown</h2><Dropdown aria-label="Divide the evidence by" className="shared-overview-metric" onValueChange={(key) => { if (key === breakdownKey) return; setBreakdownKey(key); setSelected(null); switchDonut(); }} options={breakdowns.map((entry) => ({ label: entry.label, value: entry.key }))} value={breakdown.key} /></div>
      {loadingBreakdowns ? loading : <div className="shared-overview-body" data-switching={switchingDonut ? "true" : undefined}>
        <BreakdownDonut breakdown={breakdown} onSelect={setSelected} selected={selected} />
        {switchingDonut ? <Switching /> : null}
      </div>}
    </article>
    <article>
      <div className="shared-overview-head"><h2>Evidence added</h2><Dropdown aria-label="Chart the evidence added by" className="shared-overview-metric" onValueChange={(key) => { if (key === trendKey) return; setTrendKey(key as TrendMetric["key"]); switchTrend(); }} options={TREND_METRICS.map((entry) => ({ label: entry.label, value: entry.key }))} value={trend.key} /></div>
      {loadingFigures ? loading : <div className="shared-overview-body" data-switching={switchingTrend ? "true" : undefined}>
        <EvidenceChart figures={trendFigures} metric={trend} scope="This workspace" />
        {switchingTrend ? <Switching /> : null}
      </div>}
    </article>
  </section>;
}

/** Keeps the number formatting of the cards in one place for the tiles above them. */
export const count = (value: number | undefined | null) => (value === undefined || value === null ? "—" : formatNumber(value));
