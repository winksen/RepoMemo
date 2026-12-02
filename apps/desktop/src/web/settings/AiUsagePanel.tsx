import { Gauge } from "@phosphor-icons/react";
import { useState } from "react";
import { Button } from "../../components/ui/button";
import { Field } from "../../components/ui/field";
import { Input } from "../../components/ui/input";
import { PanelHeading } from "../../components/ui/panel-heading";
import { showToast } from "../../components/ui/toast";
import { invalidateKeys, workspaceKeys } from "../../lib/queryClient";
import { getSharedAiUsage, setSharedAiLimit, type AiDayUsage, type AiUsage } from "../../lib/sharedApi";
import { useServerState } from "../../lib/useServerState";
import { apiMessage } from "../format";

/** Calls and refused calls over the days listed, by kind, most calls first: the same numbers the server holds, added up. */
export function totalsByKind(days: AiDayUsage[]): Array<{ kind: string; calls: number; refused: number }> {
  const totals = new Map<string, { kind: string; calls: number; refused: number }>();
  for (const day of days) for (const row of day.kinds) {
    const entry = totals.get(row.kind) ?? { kind: row.kind, calls: 0, refused: 0 };
    entry.calls += row.calls;
    entry.refused += row.refused;
    totals.set(row.kind, entry);
  }
  return [...totals.values()].sort((a, b) => b.calls - a.calls || a.kind.localeCompare(b.kind));
}

/** The limit in words, with where it comes from. */
export function limitWords(usage: Pick<AiUsage, "limit" | "limit_source">): string {
  if (usage.limit === 0 || usage.limit_source === "none") return "No daily limit.";
  return usage.limit_source === "workspace" ? `Limit set for this workspace: ${usage.limit} calls a day.` : `The server's default limit: ${usage.limit} calls a day.`;
}

/** What a typed limit means: a whole number of calls (0 for none), or nothing at all for the server's default. */
export function parseLimit(text: string): number | null | "invalid" {
  const trimmed = text.trim();
  if (trimmed === "") return null;
  if (!/^\d+$/.test(trimmed)) return "invalid";
  const value = Number(trimmed);
  return value > 1_000_000 ? "invalid" : value;
}

/**
 * AI use of a workspace (V0.11.27), for administrators: the calls the server made on its own today and over the last 30 days by kind, what
 * is left of the daily limit, and a field to set the limit, which applies at once. Keyword search never calls a provider and keeps working at the limit.
 */
export function AiUsagePanel({ accessToken, workspaceId }: { accessToken: string; workspaceId: string }) {
  const key = workspaceKeys.aiUsage(workspaceId);
  const [usage] = useServerState<AiUsage | null>({ key, fetch: () => getSharedAiUsage(accessToken, workspaceId, 30), initial: null });
  const [text, setText] = useState("");
  const [busy, setBusy] = useState(false);
  const parsed = parseLimit(text);

  async function save(value: number | null) {
    setBusy(true);
    try {
      await setSharedAiLimit(accessToken, workspaceId, value);
      setText("");
      await invalidateKeys([key]);
      showToast("success", value === null ? "The workspace follows the server's limit again." : value === 0 ? "The daily limit is removed." : `The daily limit is ${value} calls.`);
    } catch (error) { showToast("error", apiMessage(error, "The limit could not be set.")); } finally { setBusy(false); }
  }

  const kinds = usage ? totalsByKind(usage.days) : [];
  return (
    <section className="shared-settings-group">
      <PanelHeading description="administrators" icon={Gauge} title="AI use and limit" />
      {usage ? <>
        <p>Today: {usage.spent_today} calls{usage.refused_today ? `, ${usage.refused_today} refused at the limit` : ""}{usage.remaining !== null ? `, ${usage.remaining} left` : ""}. {limitWords(usage)}</p>
        {kinds.length ? <table className="shared-task-conflict"><thead><tr><th scope="col">Last 30 days, by kind</th><th scope="col">Calls</th><th scope="col">Refused</th></tr></thead><tbody>{kinds.map((row) => <tr key={row.kind}><th scope="row">{row.kind.replace(/_/g, " ")}</th><td>{row.calls}</td><td>{row.refused}</td></tr>)}</tbody></table> : <p className="shared-muted-copy">No AI calls were made on the server's own in the last 30 days.</p>}
        <p className="shared-muted-copy">Stored: {usage.stored.files} files, {usage.stored.passages} passages, {usage.stored.vectors} embeddings. Providers on: {usage.providers.filter((provider) => provider.enabled).map((provider) => `${provider.name} (${provider.purpose})`).join(", ") || "none"}.</p>
        <p className="shared-muted-copy">{usage.when_unavailable}</p>
        <Field hint="Calls a day the server makes on its own for this workspace. Leave empty to follow the server's default; 0 is no limit." label="Daily limit">
          <Input inputMode="numeric" onChange={(event) => setText(event.target.value)} placeholder={usage.limit ? String(usage.limit) : "No limit"} value={text} />
        </Field>
        <Button busy={busy} disabled={parsed === "invalid"} onClick={() => void save(parsed === "invalid" ? null : parsed)} type="button" variant="main">{parsed === null ? "Follow the server's limit" : "Set the limit"}</Button>
        {parsed === "invalid" ? <p className="shared-muted-copy" role="status">Type a whole number of calls, up to 1,000,000.</p> : null}
      </> : <p className="shared-muted-copy">Loading…</p>}
    </section>
  );
}
