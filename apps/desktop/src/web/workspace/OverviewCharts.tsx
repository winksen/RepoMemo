import { useMemo, useState, type CSSProperties } from "react";
import type { Icon } from "@phosphor-icons/react";
import type { DashboardWorkspaceFigures } from "../../lib/sharedApi";
import type { WorkspaceMetricBreakdown } from "../../types";
import { Dropdown } from "../../components/ui/dropdown";
import { SkeletonChart, SkeletonDonut } from "../../components/ui/skeleton";
import { formatNumber } from "../../lib/locale";
import { BODY_HEIGHT, EvidenceChart, Switching, TREND_METRICS, useBriefSwitch } from "../DashboardOverview";
import { DonutCard, OTHER_ROW, PeriodMenu, type DonutRow } from "../../components/blocks";
import { PERIOD, PERIODS } from "../dashboardSeries";
import { formatBytes } from "../format";

/** A part holding less than this share is counted in "Other", as on the dashboard, so the ring and its list stay readable. */
const MINIMUM_SHARE = 0.05;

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

/** The parts of a breakdown, largest first, with everything under `MINIMUM_SHARE` gathered in "Other". */
export function breakdownRows(items: WorkspaceMetricBreakdown[]): DonutRow[] {
  const sorted = items.filter((item) => item.value > 0).sort((left, right) => right.value - left.value || left.label.localeCompare(right.label));
  const total = sorted.reduce((sum, item) => sum + item.value, 0);
  const row = (item: WorkspaceMetricBreakdown, index: number): DonutRow => ({ id: item.label, label: item.label, value: item.value, color: `var(--chart-${(index % 7) + 1})` });
  const named = sorted.filter((item) => item.value / total >= MINIMUM_SHARE).map(row);
  const rest = sorted.slice(named.length).map(row);
  if (rest.length) named.push({ id: OTHER_ROW, label: `Other (${rest.length})`, value: rest.reduce((sum, member) => sum + member.value, 0), color: "var(--color-text-subtle)", members: rest });
  return named;
}

/**
 * The card at the top of a workspace's Overview, joined as the dashboard's: how the evidence divides (by type, by size, by
 * language) beside how much was stored lately set against the period before, with the list of parts under both. One menu
 * chooses the division and the bars follow it in files or in data. The breakdowns come from the metrics the page already holds,
 * which are totals, so the period is the bars' alone; the bars come from the dashboard's figures for this workspace.
 */
export function WorkspaceEvidenceCards({ breakdowns, figures, loadingBreakdowns, loadingFigures }: {
  breakdowns: Breakdown[];
  figures: DashboardWorkspaceFigures | null;
  loadingBreakdowns: boolean;
  loadingFigures: boolean;
}) {
  const [breakdownKey, setBreakdownKey] = useState(breakdowns[0].key);
  const [selected, setSelected] = useState<string | null>(null);
  const [days, setDays] = useState<number>(PERIOD);
  const [switching, switchCharts] = useBriefSwitch();
  const breakdown = breakdowns.find((entry) => entry.key === breakdownKey) ?? breakdowns[0];
  const trend = TREND_METRICS.find((entry) => entry.key === (breakdown.format === formatBytes ? "bytes" : "count")) ?? TREND_METRICS[0];
  const rows = useMemo(() => breakdownRows(breakdown.items), [breakdown.items]);
  const trendFigures = useMemo(() => (figures ? [figures] : []), [figures]);
  const Glyph = breakdown.icon;
  const donut = (part: "figure" | "legend") => <DonutCard
    legendLabel={breakdown.label}
    mark={(row, size, filled) => <span aria-hidden="true" className="shared-overview-legend-icon" style={{ "--chip": row.color } as CSSProperties}><Glyph size={size} weight={filled ? "fill" : "regular"} /></span>}
    metric={{ label: breakdown.label, unit: breakdown.unit, empty: breakdown.empty, emptyHint: "Files you add appear here.", format: breakdown.format }}
    onSelect={setSelected}
    part={part}
    rows={rows}
    selected={selected}
  />;
  return <section aria-label="Overview of this workspace's evidence" className="shared-dashboard-overview is-joined">
    <article>
      <div className="shared-overview-head"><h2>Evidence breakdown</h2></div>
      {loadingBreakdowns ? <SkeletonDonut height={BODY_HEIGHT} label="Loading the evidence breakdown" /> : <div className="shared-overview-body" data-switching={switching ? "true" : undefined}>
        {donut("figure")}
        {switching ? <Switching /> : null}
      </div>}
    </article>
    <article>
      <div className="shared-overview-head"><h2>Evidence added</h2><div className="shared-overview-controls">
        <Dropdown aria-label="Divide the evidence by" className="shared-overview-metric" onValueChange={(key) => { if (key === breakdownKey) return; setBreakdownKey(key); setSelected(null); switchCharts(); }} options={breakdowns.map((entry) => ({ label: entry.label, value: entry.key }))} value={breakdown.key} />
        <PeriodMenu label="Period of the evidence added" onChange={(next) => { setDays(next); switchCharts(); }} periods={PERIODS} value={days} />
      </div></div>
      {loadingFigures ? <SkeletonChart height={BODY_HEIGHT} label="Loading evidence added" /> : <div className="shared-overview-body" data-switching={switching ? "true" : undefined}>
        <EvidenceChart figures={trendFigures} metric={trend} period={days} scope="This workspace" />
        {switching ? <Switching /> : null}
      </div>}
    </article>
    {loadingBreakdowns || !rows.length ? null : <footer className="shared-overview-picker">{donut("legend")}</footer>}
  </section>;
}

/** Keeps the number formatting of the cards in one place for the tiles above them. */
export const count = (value: number | undefined | null) => (value === undefined || value === null ? "—" : formatNumber(value));
