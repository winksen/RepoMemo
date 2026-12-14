import * as MenuPrimitive from "@radix-ui/react-dropdown-menu";
import { CaretDown as IconCaret, Check as IconCheck } from "@phosphor-icons/react";
import type { ReactNode } from "react";
import { ICON_SIZE } from "./icon";

export interface PropertyOption {
  value: string;
  label: string;
  icon?: ReactNode;
}

export interface Property {
  label: string;
  /** What is shown; with `options`, the chosen option's label when this is left out. */
  value?: ReactNode;
  /** The choices: the value becomes a button that opens a menu of them. */
  options?: PropertyOption[];
  selected?: string;
  onChange?: (value: string) => void;
  disabled?: boolean;
}

/** Label and value rows for a side column (state, owner, dates, path, size); a value with options changes from its menu. */
export function PropertyList({ items }: { items: Property[] }) {
  return <dl className="rm-property-list">
    {items.map((item) => <div className="rm-property" key={item.label}>
      <dt>{item.label}</dt>
      <dd>{item.options && item.onChange && !item.disabled ? <PropertyMenu item={item} /> : item.value ?? item.options?.find((option) => option.value === item.selected)?.label ?? "—"}</dd>
    </div>)}
  </dl>;
}

function PropertyMenu({ item }: { item: Property }) {
  const chosen = item.options?.find((option) => option.value === item.selected);
  return <MenuPrimitive.Root>
    <MenuPrimitive.Trigger aria-label={`${item.label}: ${chosen?.label ?? "none"}. Change`} className="rm-property-value">
      {item.value ?? <>{chosen?.icon}{chosen?.label ?? "None"}</>}<IconCaret aria-hidden="true" size={ICON_SIZE.sm} />
    </MenuPrimitive.Trigger>
    <MenuPrimitive.Portal>
      <MenuPrimitive.Content align="start" className="rm-action-menu" sideOffset={4}>
        <MenuPrimitive.RadioGroup onValueChange={(value) => item.onChange?.(value)} value={item.selected}>
          {item.options?.map((option) => <MenuPrimitive.RadioItem className="rm-action-item" key={option.value} value={option.value}>
            {option.icon}<span>{option.label}</span><MenuPrimitive.ItemIndicator className="rm-property-check"><IconCheck size={ICON_SIZE.sm} /></MenuPrimitive.ItemIndicator>
          </MenuPrimitive.RadioItem>)}
        </MenuPrimitive.RadioGroup>
      </MenuPrimitive.Content>
    </MenuPrimitive.Portal>
  </MenuPrimitive.Root>;
}
