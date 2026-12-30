import * as PopoverPrimitive from "@radix-ui/react-popover";
import { CalendarBlankIcon as CalendarBlank, CaretDoubleLeftIcon as CaretDoubleLeft, CaretDoubleRightIcon as CaretDoubleRight, CaretLeftIcon as CaretLeft, CaretRightIcon as CaretRight } from "@phosphor-icons/react";
import { useEffect, useId, useRef, useState, type KeyboardEvent } from "react";
import { currentLocale, formatDateValue } from "../../lib/locale";
import { cn } from "../../lib/utils";
import { Button } from "./button";
import { ICON_SIZE } from "./icon";
import { IconButton } from "./icon-button";

// A day is "YYYY-MM-DD", as a native date field gives it; all arithmetic is in UTC so no time zone can move it.
const toDay = (date: Date) => date.toISOString().slice(0, 10);
const fromDay = (day: string) => new Date(`${day}T00:00:00Z`);
const today = () => { const now = new Date(); return toDay(new Date(Date.UTC(now.getFullYear(), now.getMonth(), now.getDate()))); };
const addDays = (day: string, days: number) => { const date = fromDay(day); date.setUTCDate(date.getUTCDate() + days); return toDay(date); };
/** The same day of another month, or that month's last day when it is shorter. */
function addMonths(day: string, months: number) {
  const date = fromDay(day);
  const last = new Date(Date.UTC(date.getUTCFullYear(), date.getUTCMonth() + months + 1, 0));
  last.setUTCDate(Math.min(date.getUTCDate(), last.getUTCDate()));
  return toDay(last);
}
const words = (day: string, options: Intl.DateTimeFormatOptions) => formatDateValue(fromDay(day), { ...options, timeZone: "UTC" });
/** The day a week starts on in the person's locale, 0 for Sunday; Sunday where the browser does not say. */
function firstWeekday() {
  const locale = new Intl.Locale(currentLocale() ?? "en-US") as Intl.Locale & { getWeekInfo?: () => { firstDay: number }; weekInfo?: { firstDay: number } };
  return ((locale.getWeekInfo?.() ?? locale.weekInfo)?.firstDay ?? 7) % 7;
}

export interface DatePickerProps {
  "aria-describedby"?: string;
  className?: string;
  id?: string;
  max?: string;
  min?: string;
  onValueChange: (value: string) => void;
  placeholder?: string;
  /** "YYYY-MM-DD", or "" for no day. */
  value: string;
}

/** A date chosen from a calendar, drawn like a dropdown. Arrow keys move by day and week, Page Up and Page Down by month. */
export function DatePicker({ "aria-describedby": describedBy, className, id, max, min, onValueChange, placeholder = "Any date", value }: DatePickerProps) {
  const [open, setOpen] = useState(false);
  const [focused, setFocused] = useState(today);
  const grid = useRef<HTMLDivElement>(null);
  const moved = useRef(false);
  const valueId = useId();

  const clamp = (day: string) => (min && day < min ? min : max && day > max ? max : day);
  const outside = (day: string) => clamp(day) !== day;
  const focusDay = () => grid.current?.querySelector<HTMLElement>("[tabindex='0']")?.focus();

  useEffect(() => { if (moved.current) { moved.current = false; focusDay(); } }, [focused]);

  function move(day: string) {
    moved.current = true;
    setFocused(clamp(day));
  }
  function choose(day: string) {
    onValueChange(day);
    setOpen(false);
  }
  function onKeyDown(event: KeyboardEvent) {
    const days = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -7, ArrowDown: 7 }[event.key];
    const months = { PageUp: -1, PageDown: 1 }[event.key];
    if (days === undefined && months === undefined) return;
    event.preventDefault();
    move(days === undefined ? addMonths(focused, months!) : addDays(focused, days));
  }

  const month = focused.slice(0, 7);
  const start = firstWeekday();
  const first = `${month}-01`;
  const gridStart = addDays(first, -((fromDay(first).getUTCDay() - start + 7) % 7));
  // Six weeks always, so the calendar keeps its height from month to month.
  const days = Array.from({ length: 42 }, (_, index) => addDays(gridStart, index));
  const jump = (months: number, label: string, Icon: typeof CaretLeft) => <IconButton appearance="plain" label={label} onClick={() => setFocused(clamp(addMonths(focused, months)))} size="sm" type="button"><Icon size={ICON_SIZE.sm} /></IconButton>;

  return <PopoverPrimitive.Root onOpenChange={(next) => { setOpen(next); if (next) setFocused(clamp(value || today())); }} open={open}>
    <PopoverPrimitive.Trigger aria-describedby={[valueId, describedBy].filter(Boolean).join(" ")} className={cn("rm-dropdown-trigger", className)} id={id} type="button">
      <span className={value ? undefined : "rm-date-placeholder"} id={valueId}>{value ? words(value, { dateStyle: "medium" }) : placeholder}</span>
      <span className="rm-dropdown-icon"><CalendarBlank size={ICON_SIZE.md} /></span>
    </PopoverPrimitive.Trigger>
    <PopoverPrimitive.Portal>
      <PopoverPrimitive.Content align="start" aria-label="Choose a date" className="rm-date-content" onOpenAutoFocus={(event) => { event.preventDefault(); focusDay(); }} sideOffset={6}>
        <div className="rm-date-head">
          {jump(-12, "Previous year", CaretDoubleLeft)}
          {jump(-1, "Previous month", CaretLeft)}
          <strong aria-live="polite">{words(first, { month: "long", year: "numeric" })}</strong>
          {jump(1, "Next month", CaretRight)}
          {jump(12, "Next year", CaretDoubleRight)}
        </div>
        <div className="rm-date-grid" onKeyDown={onKeyDown} ref={grid} role="group">
          {days.slice(0, 7).map((day) => <span aria-hidden="true" className="rm-date-weekday" key={`weekday-${day}`}>{words(day, { weekday: "narrow" })}</span>)}
          {days.map((day) => <button
            aria-current={day === today() ? "date" : undefined}
            aria-label={words(day, { dateStyle: "long" })}
            aria-pressed={day === value}
            className="rm-date-day"
            data-other={day.startsWith(month) ? undefined : ""}
            disabled={outside(day)}
            key={day}
            onClick={() => choose(day)}
            tabIndex={day === focused ? 0 : -1}
            type="button"
          >{Number(day.slice(8))}</button>)}
        </div>
        <div className="rm-date-foot">
          <Button disabled={!value} onClick={() => choose("")} type="button" variant="secondary">Clear</Button>
          <Button disabled={outside(today())} onClick={() => choose(today())} type="button" variant="secondary">Today</Button>
        </div>
      </PopoverPrimitive.Content>
    </PopoverPrimitive.Portal>
  </PopoverPrimitive.Root>;
}
