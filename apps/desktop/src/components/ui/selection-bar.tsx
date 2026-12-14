import type { ReactNode } from "react";
import { Button } from "./button";

/**
 * What can be done to the items selected in a list (V0.11.363): how many, the actions, and *Clear*. It stands in place of the
 * list's toolbar while something is selected; tasks and evidence use it.
 */
export function SelectionBar({ children, clearLabel = "Clear", count, label, onClear }: {
  /** The actions on the selection, and anything they report. */
  children: ReactNode;
  clearLabel?: string;
  count: number;
  /** What the bar acts on, for screen readers ("Change the selected tasks"). */
  label: string;
  onClear: () => void;
}) {
  return <section aria-label={label} className="rm-selection-bar">
    <strong aria-live="polite" className="rm-selection-bar-count">{count} selected</strong>
    {children}
    <Button className="rm-selection-bar-clear" onClick={onClear} type="button" variant="secondary">{clearLabel}</Button>
  </section>;
}
