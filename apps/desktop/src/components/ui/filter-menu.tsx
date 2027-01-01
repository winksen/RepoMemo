import * as PopoverPrimitive from "@radix-ui/react-popover";
import { CaretDownIcon as IconCaret, FunnelIcon as IconFilter, XIcon as IconX } from "@phosphor-icons/react";
import type { ReactNode } from "react";
import { Button } from "./button";
import { ICON_SIZE } from "./icon";
import { IconButton } from "./icon-button";

/** A filter that is on: what it shows in its chip, and how to turn it off. */
export interface ActiveFilter {
  key: string;
  /** "Priority: high". */
  label: string;
  onRemove: () => void;
}

/**
 * The filters a list does not keep in its toolbar: a *Filters* button with the number that are on,
 * opening a popover of fields (the children). Pair it with `FilterChips` under the toolbar.
 */
export function FilterMenu({ active, children }: { active: ActiveFilter[]; children: ReactNode }) {
  return <PopoverPrimitive.Root>
    <PopoverPrimitive.Trigger asChild>
      <Button aria-label={active.length ? `Filters, ${active.length} on` : "Filters"} className="rm-filter-menu-trigger" type="button" variant="secondary">
        <IconFilter size={ICON_SIZE.md} />Filters{active.length ? <span className="rm-filter-menu-count">{active.length}</span> : null}<IconCaret aria-hidden="true" size={ICON_SIZE.sm} />
      </Button>
    </PopoverPrimitive.Trigger>
    <PopoverPrimitive.Portal>
      <PopoverPrimitive.Content align="start" className="rm-filter-menu-content" collisionPadding={8} sideOffset={6}>{children}</PopoverPrimitive.Content>
    </PopoverPrimitive.Portal>
  </PopoverPrimitive.Root>;
}

/** The filters that are on, as chips that each turn one off, and *Clear all*. Nothing while none is on. */
export function FilterChips({ active, onClearAll }: { active: ActiveFilter[]; onClearAll: () => void }) {
  if (!active.length) return null;
  return <div aria-label="Filters on" className="rm-filter-chips" role="group">
    {active.map((filter) => <span className="rm-filter-chip" key={filter.key}>
      {filter.label}
      <IconButton appearance="plain" className="rm-filter-chip-remove" label={`Remove filter ${filter.label}`} onClick={filter.onRemove} size="sm"><IconX size={ICON_SIZE.sm} /></IconButton>
    </span>)}
    <Button className="rm-filter-chips-clear" onClick={onClearAll} type="button" variant="secondary">Clear all</Button>
  </div>;
}
