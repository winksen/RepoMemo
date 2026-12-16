import type { Icon } from "@phosphor-icons/react";
import { cn } from "../../lib/utils";
import { formatNumber } from "../../lib/locale";

export interface FilterTile {
  key: string;
  label: string;
  /** How many the filter holds. */
  value: number;
  icon?: Icon;
}

/**
 * Count tiles that filter the list under them: each is a button (`aria-pressed`), and the one pressed shows only its own
 * part of the list. Pressing it again, or the first tile, shows everything. The tile pressed is told apart by its border
 * and weight, never by a colour.
 */
export function FilterTiles({ label, onSelect, selected, tiles }: { label: string; onSelect: (key: string) => void; selected: string; tiles: FilterTile[] }) {
  return <div aria-label={label} className="rm-filter-tiles" role="group">
    {tiles.map(({ icon: Icon, key, label: name, value }) => <button aria-pressed={selected === key} className={cn("rm-filter-tile", selected === key && "is-pressed")} key={key} onClick={() => onSelect(key)} type="button">
      {Icon ? <span aria-hidden="true" className="shared-org-card-mark"><Icon size={24} weight="fill" /></span> : null}
      <span><strong>{formatNumber(value)}</strong><span>{name}</span></span>
    </button>)}
  </div>;
}
