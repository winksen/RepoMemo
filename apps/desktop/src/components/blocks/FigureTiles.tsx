import type { Icon } from "@phosphor-icons/react";
import type { ReactNode } from "react";
import { Skeleton } from "../ui/skeleton";
import { formatNumber } from "../../lib/locale";

/** One figure: an icon, a name and a number. A figure that is not known yet (`null` or `undefined`) shows a skeleton. */
export interface FigureTile {
  /** Names the figure under its number. */
  label: string;
  /** The icon in front, drawn filled at 28 px. A row whose tiles have no icon is laid out with the number first and a `note` under it. */
  icon?: Icon;
  /** A muted line under the figure ("12 active this week"). */
  note?: ReactNode;
  /** A number is formatted for the reader; a string is shown as it is. */
  value: ReactNode | null | undefined;
}

/** The row of counts at the top of a dashboard, an organization or a workspace. */
export function FigureTiles({ tiles }: { tiles: FigureTile[] }) {
  if (!tiles.length) return null;
  // The row is laid out for five; a row of another length shares the width evenly (the styles key on data-count, so the narrow-screen rule still wins).
  return <dl className={tiles.some((tile) => tile.note) ? "shared-dashboard-summary" : "shared-dashboard-summary is-counts"} data-count={tiles.length === 5 ? undefined : tiles.length}>
    {tiles.map(({ icon: Icon, label, note, value }) => <div key={label}>
      {Icon ? <span aria-hidden="true" className="shared-org-card-mark"><Icon size={28} weight="fill" /></span> : null}
      <dt>{label}</dt>
      <dd>{value === null || value === undefined ? <Skeleton height={22} width={48} /> : typeof value === "number" ? formatNumber(value) : value}</dd>
      {note ? <span>{note}</span> : null}
    </div>)}
  </dl>;
}
