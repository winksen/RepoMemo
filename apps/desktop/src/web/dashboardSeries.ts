import type { DashboardWorkspaceFigures } from "../lib/sharedApi";

/** The days the evidence chart shows: the last `PERIOD` and the `PERIOD` before them, to set the two side by side. */
export const PERIOD = 30;

export interface EvidenceSeries {
  /** The last `PERIOD` days, oldest first, as `YYYY-MM-DD` (UTC, as the server counts them). */
  days: string[];
  /** What was stored on each of those days: files, or bytes. */
  current: number[];
  /** Files stored on each of the `PERIOD` days before, lined up on the same index. */
  previous: number[];
  currentTotal: number;
  previousTotal: number;
}

const DAY_MS = 24 * 60 * 60 * 1000;
const dayOf = (time: number) => new Date(time).toISOString().slice(0, 10);

/** What the workspaces named stored per day (`count` of files, or their `bytes`), the last two periods ending on `now`. A day nobody stored on is zero. */
export function evidenceSeries(figures: DashboardWorkspaceFigures[], now: number = Date.now(), measure: "count" | "bytes" = "count"): EvidenceSeries {
  const counts = new Map<string, number>();
  for (const entry of figures) for (const stored of entry.evidence_by_day ?? []) counts.set(stored.day, (counts.get(stored.day) ?? 0) + (stored[measure] ?? 0));
  const axis = Array.from({ length: PERIOD * 2 }, (_, index) => dayOf(now - (PERIOD * 2 - 1 - index) * DAY_MS));
  const values = axis.map((day) => counts.get(day) ?? 0);
  const previous = values.slice(0, PERIOD);
  const current = values.slice(PERIOD);
  const sum = (list: number[]) => list.reduce((total, value) => total + value, 0);
  return { days: axis.slice(PERIOD), current, previous, currentTotal: sum(current), previousTotal: sum(previous) };
}

/** How much the last period differs from the one before, as a whole percent; `null` when the one before was empty. */
export function changeSincePrevious(series: Pick<EvidenceSeries, "currentTotal" | "previousTotal">): number | null {
  if (series.previousTotal === 0) return null;
  return Math.round(((series.currentTotal - series.previousTotal) / series.previousTotal) * 100);
}

/** A round top for the axis (1, 2, 5 or 10 times a power of ten) and the lines up to it, so the labels read cleanly. */
export function niceScale(max: number, lines = 3): { top: number; ticks: number[] } {
  if (max <= 0) return { top: lines, ticks: Array.from({ length: lines + 1 }, (_, index) => index) };
  const rough = max / lines;
  const power = 10 ** Math.floor(Math.log10(rough));
  const step = [1, 2, 5, 10].map((factor) => factor * power).find((candidate) => candidate >= rough) ?? 10 * power;
  const top = step * Math.ceil(max / step);
  return { top, ticks: Array.from({ length: Math.round(top / step) + 1 }, (_, index) => index * step) };
}
