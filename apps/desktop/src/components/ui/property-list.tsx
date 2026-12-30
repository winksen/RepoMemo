import * as MenuPrimitive from "@radix-ui/react-dropdown-menu";
import { CaretDownIcon as IconCaret, CheckIcon as IconCheck } from "@phosphor-icons/react";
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
      <dd>{item.options && item.onChange && !item.disabled ? <ValueMenu label={item.label} onChange={item.onChange} options={item.options} selected={item.selected} value={item.value} /> : item.value ?? item.options?.find((option) => option.value === item.selected)?.label ?? "—"}</dd>
    </div>)}
  </dl>;
}

/**
 * A value that changes from a menu of its choices: compact text with a caret, by mouse or keyboard. A property's value, or a
 * row's state, assignee or priority instead of a full dropdown (V0.11.361).
 */
export function ValueMenu({ className, label, onChange, options, selected, value }: { className?: string; label: string; onChange: (value: string) => void; options: PropertyOption[]; selected?: string; value?: ReactNode }) {
  const chosen = options.find((option) => option.value === selected);
  return <MenuPrimitive.Root>
    <MenuPrimitive.Trigger aria-label={`${label}: ${chosen?.label ?? "none"}. Change`} className={className ? `rm-property-value ${className}` : "rm-property-value"}>
      {value ?? <>{chosen?.icon}{chosen?.label ?? "None"}</>}<IconCaret aria-hidden="true" size={ICON_SIZE.sm} />
    </MenuPrimitive.Trigger>
    <MenuPrimitive.Portal>
      <MenuPrimitive.Content align="start" className="rm-action-menu" sideOffset={4}>
        <MenuPrimitive.RadioGroup onValueChange={onChange} value={selected}>
          {options.map((option) => <MenuPrimitive.RadioItem className="rm-action-item" key={option.value} value={option.value}>
            {option.icon}<span>{option.label}</span><MenuPrimitive.ItemIndicator className="rm-property-check"><IconCheck size={ICON_SIZE.sm} /></MenuPrimitive.ItemIndicator>
          </MenuPrimitive.RadioItem>)}
        </MenuPrimitive.RadioGroup>
      </MenuPrimitive.Content>
    </MenuPrimitive.Portal>
  </MenuPrimitive.Root>;
}
