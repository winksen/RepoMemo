import type { Guardrails } from "../../types";
import { limitRule } from "./limitRule";
import { Checkbox } from "../../components/ui/checkbox";
import { Field, FieldRow } from "../../components/ui/field";
import { Input } from "../../components/ui/input";
import { Dropdown } from "../../components/ui/dropdown";

function parse(text: string): number | null {
  const value = Number(text);
  return text.trim() !== "" && Number.isInteger(value) && value > 0 ? value : null;
}

/** Each person's daily CAIRN budgets (V0.9.96), counted from the stored runs since midnight UTC, and the limit of one chat. A workspace can only lower them. */
export function BudgetFields({ canExempt, disabled, guardrails, onChange }: { canExempt?: boolean; disabled?: boolean; guardrails: Guardrails; onChange: (next: Guardrails) => void }) {
  return <>
    <FieldRow>
    <Field hint={limitRule(guardrails.daily_runs_per_person, (n) => `At most ${n} runs a day per person.`, "No limit on runs a day.", "The composer says what is left below a fifth.")} label="Runs per person and day">
      <Input disabled={disabled} inputMode="numeric" min={1} onChange={(event) => onChange({ ...guardrails, daily_runs_per_person: parse(event.target.value) })} suffix="runs" type="number" value={guardrails.daily_runs_per_person ?? ""} />
    </Field>
    <Field hint={limitRule(guardrails.daily_tokens_per_person, (n) => `At most ${n} tokens a day per person.`, "No limit on tokens a day.")} label="Tokens per person and day">
      <Input disabled={disabled} inputMode="numeric" min={1} onChange={(event) => onChange({ ...guardrails, daily_tokens_per_person: parse(event.target.value) })} suffix="tokens" type="number" value={guardrails.daily_tokens_per_person ?? ""} />
    </Field>
    </FieldRow>
    <Field hint={limitRule(guardrails.tokens_per_chat, (n) => `A chat takes at most ${n} tokens, then asks for a new one.`, "No limit on a chat's tokens.")} label="Tokens per chat">
      <Input disabled={disabled} inputMode="numeric" min={1} onChange={(event) => onChange({ ...guardrails, tokens_per_chat: parse(event.target.value) })} suffix="tokens" type="number" value={guardrails.tokens_per_chat ?? ""} />
    </Field>
    {canExempt ? <>
      <Field hint={limitRule(guardrails.monthly_token_budget, (n) => `At most ${n} tokens a calendar month for the organization.`, "No monthly budget.", "Owners and admins are told at 80% and 100%.")} label="Tokens per month for the organization">
        <Input disabled={disabled} inputMode="numeric" min={1} onChange={(event) => onChange({ ...guardrails, monthly_token_budget: parse(event.target.value) })} suffix="tokens" type="number" value={guardrails.monthly_token_budget ?? ""} />
      </Field>
      <Field hint={limitRule(guardrails.monthly_cost_budget, (n) => `At most ${n} dollars a calendar month for the organization.`, "No monthly amount.", "Counts answers whose model has a price.")} label="Dollars per month for the organization">
        <Input disabled={disabled} inputMode="numeric" min={1} onChange={(event) => onChange({ ...guardrails, monthly_cost_budget: parse(event.target.value) })} suffix="$" type="number" value={guardrails.monthly_cost_budget ?? ""} />
      </Field>
      <Field label="At the monthly budget">
        <Dropdown aria-label="At the monthly budget" disabled={disabled} onValueChange={(mode) => onChange({ ...guardrails, at_budget: mode as "stop" | "local_only" })} options={[{ label: "CAIRN stops", value: "stop" }, { label: "Only models on our network answer", value: "local_only" }]} value={guardrails.at_budget ?? "stop"} />
      </Field>
    </> : null}
    {canExempt ? <Checkbox checked={Boolean(guardrails.budget_exempt_admins)} disabled={disabled} label="Owners and admins are not stopped by these budgets" onCheckedChange={(on) => onChange({ ...guardrails, budget_exempt_admins: on })} /> : null}
  </>;
}
