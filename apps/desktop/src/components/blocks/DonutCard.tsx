import * as PopoverPrimitive from "@radix-ui/react-popover";
import type { CSSProperties, ReactNode } from "react";
import { ICON_SIZE } from "../ui/icon";
import { FOCUS, GAP_ANGLE, percentText, RADIUS, slicePath, STROKE } from "./chartGeometry";

/** The id of the row that gathers the small ones; choosing it opens a menu of its members. */
export const OTHER_ROW = "other";

/** One part of the whole: a workspace, a file type, a language. */
export interface DonutRow {
  id: string;
  label: string;
  value: number;
  /** A short note before the value in the list ("12 files"). */
  detail?: string;
  /** The slice's colour. */
  color: string;
  /** Props that give the slice and its mark an element's own colour, when it has one (a workspace's). */
  tone?: { style?: CSSProperties; [attribute: `data-${string}`]: string | undefined };
  /** For the row that gathers the small ones: the rows it stands for, largest first. */
  members?: DonutRow[];
}

/** What the ring divides, and how it speaks. */
export interface DonutMetric {
  /** Names the ring to a screen reader. */
  label: string;
  /** Under the total, in the middle of the ring. */
  unit: string;
  /** Said when there is nothing to divide (for a screen reader). */
  empty: string;
  /** Under "Nothing yet", in the middle of the greyed ring. */
  emptyUnit?: string;
  format: (value: number) => string;
}

/** What of the card is drawn: all of it, or only the ring or only the list (the dashboard draws the list beneath both its cards). */
export type DonutPart = "all" | "figure" | "legend";
const wrapperClass = (part: DonutPart) => (part === "legend" ? "shared-overview-donut-legend" : "shared-overview-donut");

/** The shape of the greyed ring that stands in when there is nothing to divide: it keeps the card as tall as with data. */
const MOCK_FRACTIONS = [0.46, 0.27, 0.17, 0.1];

interface Props {
  metric: DonutMetric;
  onSelect: (id: string | null) => void;
  part?: DonutPart;
  rows: DonutRow[];
  selected: string | null;
  /** The mark in front of a row in the list: a workspace's tile, a type's glyph. */
  mark: (row: DonutRow, size: number, filled: boolean) => ReactNode;
  /** Names the list to a screen reader. */
  legendLabel: string;
  /** Says a part as a percent; the card's own rounds to a whole number. */
  percent?: (value: number, total: number) => string;
  /** With nothing to divide, still list the rows with zero beside them (the dashboard does, a breakdown does not). */
  listWhenEmpty?: boolean;
}

function EmptyRing({ metric, part }: { metric: DonutMetric; part: DonutPart }) {
  let start = 0;
  const slices = MOCK_FRACTIONS.map((fraction) => {
    const slice = { from: start * 2 * Math.PI - Math.PI / 2, to: (start + fraction) * 2 * Math.PI - Math.PI / 2 };
    start += fraction;
    return slice;
  });
  return part === "legend" ? null : <figure>
    <svg aria-label={metric.empty} role="img" viewBox="-34 -30 208 196">
      {slices.map(({ from, to }) => <path className="shared-overview-mock" d={slicePath(70, 70, RADIUS - STROKE / 2, RADIUS + STROKE / 2, from + GAP_ANGLE / 2, to - GAP_ANGLE / 2)} key={from} />)}
      <text className="shared-overview-donut-value" style={{ fontSize: 15 }} textAnchor="middle" x="70" y="70">Nothing yet</text>
      <text className="shared-overview-donut-unit" textAnchor="middle" x="70" y="86">{metric.emptyUnit ?? metric.unit}</text>
    </svg>
  </figure>;
}

/**
 * How a whole divides between its parts, as a ring with its list. Choosing a part in the list or on the ring brings its slice
 * forward; a row that gathers the small ones opens a menu of what is in it. With nothing to divide a greyed ring stands in.
 */
export function DonutCard({ legendLabel, listWhenEmpty = false, mark, metric, onSelect, part = "all", percent, rows, selected }: Props) {
  const total = rows.reduce((sum, row) => sum + row.value, 0);
  if (!total) {
    return <div className={`${wrapperClass(part)} is-empty`}>
      <EmptyRing metric={metric} part={part} />
      {part === "figure" || !listWhenEmpty ? null : <ul aria-label={legendLabel} className="shared-overview-legend">
        {rows.map((row) => <li key={row.id}>
          <button disabled type="button">
            {mark(row, ICON_SIZE.lg, false)}
            <span className="shared-overview-legend-text"><strong>{row.label}</strong><span className="shared-overview-legend-value">{metric.format(0)}</span></span>
          </button>
        </li>)}
      </ul>}
    </div>;
  }
  const say = percent ?? ((value: number, whole: number) => `${Math.round((value / whole) * 100)}%`);
  const named = rows.filter((row) => row.value > 0);
  let start = 0;
  const slices = named.map((row) => {
    const fraction = row.value / total;
    const slice = { row, fraction, from: start * 2 * Math.PI - Math.PI / 2, to: (start + fraction) * 2 * Math.PI - Math.PI / 2 };
    start += fraction;
    return slice;
  });
  const chosen = rows.find((row) => row.id === selected) ?? null;
  const other = rows.find((row) => row.id === OTHER_ROW && row.members?.length) ?? null;
  const shown = metric.format(chosen ? chosen.value : total);
  const description = slices.map(({ row, fraction }) => `${row.label} ${metric.format(row.value)} (${say(fraction, 1)})`).join(", ");
  const toggle = (id: string) => onSelect(chosen?.id === id ? null : id);
  return <div className={wrapperClass(part)}>
    {part === "legend" ? null : <figure>
      <svg aria-label={`${metric.label}: ${description}`} role="img" viewBox="-34 -30 208 196">
        {slices.map(({ row, fraction, from, to }) => {
          const focus = chosen?.id === row.id ? FOCUS : 0;
          const shape = { className: chosen && chosen.id !== row.id ? "is-dimmed" : undefined, onClick: () => toggle(row.id), ...row.tone, style: { ...row.tone?.style, fill: row.color } };
          return fraction > 0.999
            ? <circle {...shape} cx="70" cy="70" fill="none" key={row.id} r={RADIUS} style={{ ...row.tone?.style, stroke: row.color }} strokeWidth={STROKE + focus * 2}><title>{row.label}</title></circle>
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
    {part === "figure" ? null : <ul aria-label={legendLabel} className="shared-overview-legend">
      {rows.map((row) => {
        const isOther = row.id === OTHER_ROW;
        const button = <button aria-expanded={isOther ? chosen?.id === OTHER_ROW : undefined} aria-haspopup={isOther ? "dialog" : undefined} aria-pressed={chosen?.id === row.id} onClick={() => toggle(row.id)} type="button">
          {mark(row, ICON_SIZE.lg, chosen?.id === row.id)}
          <span className="shared-overview-legend-text"><strong>{row.label}</strong><span className="shared-overview-legend-value">{row.detail ? `${row.detail} · ` : ""}{metric.format(row.value)}</span></span>
        </button>;
        if (!isOther || !other) return <li key={row.id}>{button}</li>;
        return <li key={row.id}>
          <PopoverPrimitive.Root onOpenChange={(open) => { if (!open) onSelect(null); }} open={chosen?.id === OTHER_ROW}>
            <PopoverPrimitive.Anchor asChild><div>{button}</div></PopoverPrimitive.Anchor>
            <PopoverPrimitive.Portal>
              <PopoverPrimitive.Content
                align="end"
                aria-label={`${legendLabel} in Other`}
                className="shared-overview-other"
                collisionPadding={12}
                onInteractOutside={(event) => { if ((event.target as HTMLElement | null)?.closest(".shared-overview-legend")) event.preventDefault(); }}
                onOpenAutoFocus={(event) => event.preventDefault()}
                side="right"
                sideOffset={8}
              >
                <strong>Other</strong>
                <ul>{other.members?.map((member) => <li key={member.id}>{mark(member, ICON_SIZE.md, false)}<span>{member.label}</span><b>{percentText(member.value, total)}</b></li>)}</ul>
              </PopoverPrimitive.Content>
            </PopoverPrimitive.Portal>
          </PopoverPrimitive.Root>
        </li>;
      })}
    </ul>}
  </div>;
}
