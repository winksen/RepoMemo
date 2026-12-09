import { useState, type PointerEvent } from "react";
import { ArrowDown, ArrowUp } from "@phosphor-icons/react";
import { ICON_SIZE } from "../ui/icon";
import { formatDayMonth, formatNumber } from "../../lib/locale";
import { changeSincePrevious, niceScale, type EvidenceSeries } from "../../web/dashboardSeries";
import { barPath } from "./chartGeometry";

/** The least height of what a card draws below its title, so a loading card is as tall as a drawn one. */
export const BODY_HEIGHT = 380;

const WIDTH = 640;
const HEIGHT = 290;
const MARGIN = { left: 40, right: 6, top: 12, bottom: 26 };

/** Bars drawn greyed when nothing happened in either period, so the card keeps its height. */
const mockCurrent = (period: number) => Array.from({ length: period }, (_, index) => 5 + 3 * Math.sin(index / 3.2) + 1.5 * Math.sin(index / 1.4));
const mockPrevious = (period: number) => Array.from({ length: period }, (_, index) => 4 + 2.5 * Math.sin(index / 2.6 + 1) + Math.sin(index / 1.1));

/** What the trend adds up for each day. Another way to look is one more entry here. */
export interface TrendMetric {
  key: "count" | "bytes";
  label: string;
  /** After the total: "files stored", "of data stored". */
  caption: string;
  format: (value: number) => string;
}

/** The unit the axis counts in, so its labels stay short: nothing for a count, KB, MB or GB for sizes. */
function axisUnit(metric: Pick<TrendMetric, "key">, largest: number): { divisor: number; suffix: string } {
  if (metric.key === "count") return { divisor: 1, suffix: "" };
  const unit = [["GB", 1024 ** 3], ["MB", 1024 ** 2], ["KB", 1024]].find(([, size]) => largest >= (size as number));
  return unit ? { divisor: unit[1] as number, suffix: ` ${unit[0]}` } : { divisor: 1, suffix: " B" };
}

interface Props {
  metric: TrendMetric;
  period: number;
  scope: string;
  series: EvidenceSeries;
  /** Said under the greyed bars when there is nothing in either period. */
  emptyNote?: string;
  /** Said once, when there is nothing at all behind the figure. */
  emptyDelta?: string;
  /** In the tip over a day: "stored". */
  verb?: string;
}

/** Each day of a period as a bar, with the same day of the period before beside it, and the change between the two. */
export function TrendCard({ emptyDelta = "Nothing stored yet", emptyNote, metric, period, scope, series, verb = "stored" }: Props) {
  const [hover, setHover] = useState<number | null>(null);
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
          ? <span className="shared-overview-delta">{series.currentTotal ? `Nothing in the ${period} days before` : emptyDelta}</span>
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
          return <g key={index}>
            {before > 0 ? <path className="shared-overview-bar is-previous" d={barPath(left, y(before), barWidth, y(0) - y(before), 3)} /> : null}
            {value > 0 ? <path className="shared-overview-bar is-current" d={barPath(left + barWidth + 1, y(value), barWidth, y(0) - y(value), 3)} /> : null}
          </g>;
        })}
        {labelled.map((index) => <text className="shared-overview-axis" key={index} textAnchor={index === 0 ? "start" : index === period - 1 ? "end" : "middle"} x={index === 0 ? slotX(index) : index === period - 1 ? slotX(index) + slot : slotX(index) + slot / 2} y={HEIGHT - 6}>{formatDayMonth(`${series.days[index]}T12:00:00Z`)}</text>)}
        <rect fill="transparent" height={plotHeight} onPointerLeave={() => setHover(null)} onPointerMove={empty ? undefined : track} width={plotWidth} x={MARGIN.left} y={MARGIN.top} />
      </svg>
      {empty && emptyNote ? <p className="shared-overview-empty-note">{emptyNote}</p> : null}
      {hover !== null && !empty ? <div className="shared-overview-tip" style={{ left: `${((slotX(hover) + slot / 2) / WIDTH) * 100}%` }}>
        <strong>{formatDayMonth(`${series.days[hover]}T12:00:00Z`)}</strong>
        <span>{metric.format(series.current[hover])} {verb}</span>
        <small>{metric.format(series.previous[hover])} the same day {period} days earlier</small>
      </div> : null}
    </div>
  </div>;
}
