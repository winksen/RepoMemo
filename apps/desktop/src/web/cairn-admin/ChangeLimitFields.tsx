import type { Guardrails } from "../../types";
import { limitRule } from "./limitRule";
import { Field } from "../../components/ui/field";
import { Input } from "../../components/ui/input";
import { formatNumber } from "../../lib/locale";

/** Parses a limit typed in a field: empty keeps the default. */
function limit(text: string): number | null {
  const value = Number(text);
  return text.trim() !== "" && Number.isInteger(value) && value > 0 ? value : null;
}

/**
 * How much CAIRN may change at once (V0.9.92): the most changes one confirmation may make, and the number above which the person types
 * it to confirm. A workspace can only be stricter than its organization.
 */
export function ChangeLimitFields({ disabled, guardrails, onChange, ceiling }: { disabled?: boolean; guardrails: Guardrails; onChange: (next: Guardrails) => void; ceiling?: { max_changes?: number | null; type_to_confirm_from?: number | null } }) {
  return <>
    <Field hint={limitRule(guardrails.max_changes, (n) => `One confirmation makes at most ${n} changes.`, `One confirmation makes at most ${formatNumber(ceiling?.max_changes ?? 200)} changes.`, `Files moved or trashed, tasks created, cards changed; from 1 to ${ceiling?.max_changes ?? 200}.`)} label="Most changes in one confirmation">
      <Input disabled={disabled} inputMode="numeric" max={ceiling?.max_changes ?? 200} min={1} onChange={(event) => onChange({ ...guardrails, max_changes: limit(event.target.value) })} suffix="changes" type="number" value={guardrails.max_changes ?? ""} />
    </Field>
    <Field hint={limitRule(guardrails.type_to_confirm_from, (n) => `Past ${n} changes, the person types the number to confirm.`, "Only content read from outside the workspace asks for the number.", ceiling?.type_to_confirm_from ? `Your organization asks from ${ceiling.type_to_confirm_from}; choose that or less.` : undefined)} label="Type the number to confirm from">
      <Input disabled={disabled} inputMode="numeric" max={ceiling?.type_to_confirm_from ?? undefined} min={1} onChange={(event) => onChange({ ...guardrails, type_to_confirm_from: limit(event.target.value) })} suffix="changes" type="number" value={guardrails.type_to_confirm_from ?? ""} />
    </Field>
  </>;
}
