import type { CSSProperties } from "react";
import { cn } from "../../lib/utils";

/**
 * Grey placeholders that stand where content will be, shimmering until it arrives, so a page keeps its shape while it
 * loads instead of showing a spinner on an empty area. They are decoration: each group says what is loading once, as
 * a `status`, and the blocks are hidden from assistive technology. With reduced motion the shimmer is switched off.
 */
export function Skeleton({ className, height, width }: { className?: string; height?: number | string; width?: number | string }) {
  const style: CSSProperties = { width, height };
  return <span aria-hidden="true" className={cn("rm-skeleton", className)} style={style} />;
}

/** Lines of text, the last one shorter. */
export function SkeletonText({ lines = 3 }: { lines?: number }) {
  return <span aria-hidden="true" className="rm-skeleton-text">{Array.from({ length: lines }, (_, index) => <Skeleton height={12} key={index} width={index === lines - 1 && lines > 1 ? "62%" : "100%"} />)}</span>;
}

/** The label is read once ("Loading jobs…"); the rows are what the list will look like: a square icon and two lines. */
export function SkeletonList({ className, label, rows = 4 }: { className?: string; label: string; rows?: number }) {
  return <div aria-busy="true" className={cn("rm-skeleton-list", className)} role="status">
    <span className="sr-only">{label}…</span>
    {Array.from({ length: rows }, (_, index) => <div aria-hidden="true" className="rm-skeleton-row" key={index}>
      <Skeleton height={32} width={32} />
      <span><Skeleton height={13} width={`${52 + ((index * 17) % 30)}%`} /><Skeleton height={11} width={`${30 + ((index * 23) % 28)}%`} /></span>
    </div>)}
  </div>;
}

/** A row of figures' worth of cards. */
export function SkeletonCards({ count = 3, label }: { count?: number; label: string }) {
  return <div aria-busy="true" className="rm-skeleton-cards" role="status">
    <span className="sr-only">{label}…</span>
    {Array.from({ length: count }, (_, index) => <div aria-hidden="true" className="rm-skeleton-card" key={index}><Skeleton height={12} width="45%" /><Skeleton height={26} width="35%" /><Skeleton height={11} width="70%" /></div>)}
  </div>;
}

/** The row of figure tiles of a dashboard or an Overview, as placeholders: an icon, a figure and a name in each. */
export function SkeletonTiles({ count = 5, label }: { count?: number; label: string }) {
  return <div aria-busy="true" className="rm-skeleton-tiles" role="status">
    <span className="sr-only">{label}…</span>
    {Array.from({ length: count }, (_, index) => <div aria-hidden="true" className="rm-skeleton-tile" key={index}><Skeleton className="rm-skeleton-mark" height={46} width={46} /><span><Skeleton height={22} width="40%" /><Skeleton height={12} width="65%" /></span></div>)}
  </div>;
}

/** A chart card before its figures: a title line and bars of different heights. */
export function SkeletonChart({ height = 220, label }: { height?: number; label: string }) {
  return <div aria-busy="true" className="rm-skeleton-chart" role="status" style={{ minHeight: height }}>
    <span className="sr-only">{label}…</span>
    <span aria-hidden="true"><Skeleton height={14} width="32%" /></span>
    <span aria-hidden="true" className="rm-skeleton-bars">{Array.from({ length: 12 }, (_, index) => <Skeleton height={`${28 + ((index * 37) % 62)}%`} key={index} />)}</span>
  </div>;
}

/** A record's text before it arrives: a heading and a paragraph in its panel. */
export function SkeletonDocument({ label, lines = 6 }: { label: string; lines?: number }) {
  return <div aria-busy="true" className="rm-skeleton-document" role="status">
    <span className="sr-only">{label}…</span>
    <span aria-hidden="true"><Skeleton height={17} width="28%" /></span>
    <SkeletonText lines={lines} />
  </div>;
}

/** A table: a header line, then rows of cells. */
export function SkeletonTable({ columns = 4, label, rows = 5 }: { columns?: number; label: string; rows?: number }) {
  return <div aria-busy="true" className="rm-skeleton-table" role="status">
    <span className="sr-only">{label}…</span>
    {Array.from({ length: rows + 1 }, (_, row) => <div aria-hidden="true" className="rm-skeleton-table-row" key={row}>
      {Array.from({ length: columns }, (_, column) => <Skeleton height={row ? 13 : 10} key={column} width={row ? `${45 + ((row * 19 + column * 31) % 45)}%` : "40%"} />)}
    </div>)}
  </div>;
}

/** A form: each field is its name over its box, with the button under them. */
export function SkeletonForm({ fields = 3, label }: { fields?: number; label: string }) {
  return <div aria-busy="true" className="rm-skeleton-form" role="status">
    <span className="sr-only">{label}…</span>
    {Array.from({ length: fields }, (_, index) => <span aria-hidden="true" key={index}><Skeleton height={12} width={96 + ((index * 29) % 60)} /><Skeleton height={38} width="100%" /></span>)}
    <span aria-hidden="true"><Skeleton height={36} width={120} /></span>
  </div>;
}

/** A donut chart with its legend. */
export function SkeletonDonut({ height, label }: { height: number; label: string }) {
  return <div aria-busy="true" className="rm-skeleton-donut" role="status" style={{ height }}>
    <span className="sr-only">{label}…</span>
    <span aria-hidden="true" className="rm-skeleton rm-skeleton-ring" />
    <span aria-hidden="true" className="rm-skeleton-legend">{[72, 56, 64, 48].map((width) => <Skeleton height={12} key={width} width={width} />)}</span>
  </div>;
}

/** A graph: points and the lines between them. */
export function SkeletonGraph({ label }: { label: string }) {
  const points = [[60, 50], [190, 110], [120, 190], [330, 60], [320, 180], [470, 120], [540, 40], [560, 200]];
  const links = [[0, 1], [1, 2], [1, 3], [1, 4], [3, 5], [4, 5], [5, 6], [5, 7]];
  return <div aria-busy="true" className="rm-skeleton-graph" role="status">
    <span className="sr-only">{label}…</span>
    <svg aria-hidden="true" viewBox="0 0 600 240">
      {links.map(([from, to]) => <line key={`${from}-${to}`} x1={points[from][0]} x2={points[to][0]} y1={points[from][1]} y2={points[to][1]} />)}
      {points.map(([x, y], index) => <rect height={28} key={index} rx={7} width={44} x={x - 22} y={y - 14} />)}
    </svg>
  </div>;
}

/** A whole page before its content: a heading, a line under it, and the shape of the body. */
export function PageSkeleton({ label = "Loading the page", variant = "list" }: { label?: string; variant?: "list" | "cards" }) {
  return <section aria-busy="true" className="shared-page-content rm-skeleton-page" role="status">
    <span className="sr-only">{label}…</span>
    <div aria-hidden="true" className="rm-skeleton-heading"><Skeleton height={26} width={220} /><Skeleton height={13} width="min(420px, 70%)" /></div>
    <div aria-hidden="true" className="rm-skeleton-body">
      {variant === "cards" ? <div className="rm-skeleton-cards">{Array.from({ length: 4 }, (_, index) => <div className="rm-skeleton-card" key={index}><Skeleton height={12} width="45%" /><Skeleton height={26} width="35%" /><Skeleton height={11} width="70%" /></div>)}</div> : null}
      <div className="rm-skeleton-list">{Array.from({ length: 6 }, (_, index) => <div className="rm-skeleton-row" key={index}>
        <Skeleton height={32} width={32} />
        <span><Skeleton height={13} width={`${52 + ((index * 17) % 30)}%`} /><Skeleton height={11} width={`${30 + ((index * 23) % 28)}%`} /></span>
      </div>)}</div>
    </div>
  </section>;
}

/** The whole signed-in frame as placeholders, while the session and the lists are fetched: the bar, the rail and a page. */
export function AppSkeleton({ label }: { label: string }) {
  return <div aria-busy="true" className="shared-home" role="status">
    <span className="sr-only">{label}…</span>
    <header aria-hidden="true" className="shared-home-header"><img alt="" className="shared-brand-full" src="/RM-logofull.svg" /><span className="rm-skeleton-bar-actions"><Skeleton height={32} width={32} /><Skeleton height={32} width={32} /><Skeleton height={32} width={92} /></span></header>
    <div aria-hidden="true" className="shared-home-frame">
      <aside className="shared-home-rail"><Skeleton height={13} width={96} /><div className="rm-skeleton-rail">{Array.from({ length: 6 }, (_, index) => <Skeleton height={28} key={index} width={`${70 + ((index * 11) % 26)}%`} />)}</div></aside>
      <main className="shared-home-content"><PageSkeleton label={label} variant="cards" /></main>
    </div>
  </div>;
}
