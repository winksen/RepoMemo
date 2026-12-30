import { useState } from "react";
import { ArrowsClockwiseIcon as ArrowsClockwise, ChatCircleIcon as ChatCircle, CpuIcon as Cpu, CurrencyDollarIcon as CurrencyDollar, DownloadSimpleIcon as DownloadSimple, LightningIcon as Lightning, WarningCircleIcon as WarningCircle } from "@phosphor-icons/react";
import { getCairnUsage } from "../../lib/sharedApi";
import { cairnAdminKeys } from "../../lib/queryClient";
import { saveBlob } from "../../lib/saveBlob";
import type { CairnUsageRow } from "../../types";
import { Button } from "../../components/ui/button";
import { Dropdown } from "../../components/ui/dropdown";
import { EmptyState } from "../../components/ui/empty-state";
import { PanelHeading } from "../../components/ui/panel-heading";
import { SkeletonTable, SkeletonTiles } from "../../components/ui/skeleton";
import { DonutCard, FigureTiles, type DonutRow } from "../../components/blocks";
import { formatDollars, formatNumber } from "../../lib/locale";
import { Table } from "../../components/ui/table";
import { showToast } from "../../components/ui/toast";
import { apiMessage } from "../format";
import { useSystemData } from "../system/shared";

const HEADERS = ["Organization", "Workspace", "Model", "People", "Runs", "Tokens", "Cost (US$)", "Runs without a price", "Failures", "Fallbacks", "Said to be wrong", "Steps per run", "Seconds per run"];

const WORK: Record<string, string> = { embedding: "Search vectors", vision: "Image descriptions", cairn_init: "Workspace briefs" };

function cells(row: CairnUsageRow): (string | number)[] {
  const figure = (value: number | null, digits = 0) => (value === null ? "" : digits ? value.toFixed(digits) : value);
  return [row.organization, row.workspace, row.model || "no model", row.people, figure(row.runs), figure(row.tokens), row.cost_micros === null ? "" : (row.cost_micros / 1_000_000).toFixed(4), figure(row.unpriced), figure(row.failures), figure(row.fallbacks), figure(row.corrected), figure(row.average_steps, 1), figure(row.average_seconds, 1)];
}

/** Where the tokens went: CAIRN's runs, and each kind of work the server does on its own. A group too small to show its figures counts as nothing. */
function tokenShares(usage: { total: CairnUsageRow; background?: { kind: string; tokens: number }[] | null }): DonutRow[] {
  const rows: DonutRow[] = [{ id: "runs", label: "CAIRN runs", value: usage.total.tokens ?? 0, color: "var(--chart-1)" }];
  (usage.background ?? []).forEach((row) => {
    const existing = rows.find((entry) => entry.id === row.kind);
    if (existing) existing.value += row.tokens;
    else rows.push({ id: row.kind, label: WORK[row.kind] ?? row.kind, value: row.tokens, color: `var(--chart-${(rows.length % 7) + 1})` });
  });
  return rows.filter((row) => row.value > 0);
}

/** CAIRN's usage and health over 7 or 30 days (V0.9.102): figures only, with no message, chat name or person, and nothing for a group of fewer than five people. */
export function UsagePanel({ accessToken }: { accessToken: string }) {
  const [days, setDays] = useState("7");
  const [chosenKind, setChosenKind] = useState<string | null>(null);
  const [usage, isLoading] = useSystemData(cairnAdminKeys.usage(Number(days)), () => getCairnUsage(accessToken, Number(days)), { failure: "The usage could not be loaded." });
  function download() {
    if (!usage) return;
    const escape = (value: string | number) => `"${String(value).replace(/"/g, '""')}"`;
    const lines = [HEADERS, ...[...usage.rows, usage.total].map(cells)].map((line) => line.map(escape).join(","));
    void saveBlob(new Blob([lines.join("\n")], { type: "text/csv" }), `cairn-usage-${days}-days.csv`)
      .catch((error) => showToast("error", apiMessage(error, "The file could not be saved.")));
  }
  return <section className="shared-settings-group">
    <div className="rm-system-toolbar">
      <Dropdown aria-label="Period" onValueChange={setDays} options={[{ label: "Last 7 days", value: "7" }, { label: "Last 30 days", value: "30" }]} value={days} />
      <Button disabled={!usage} onClick={download} type="button" variant="secondary"><DownloadSimple /> Export CSV</Button>
    </div>
    {usage ? <FigureTiles tiles={[
      ...(usage.total.runs !== null ? [{ icon: ChatCircle, label: "Runs", value: usage.total.runs }] : []),
      ...(usage.total.tokens !== null ? [{ icon: Lightning, label: "Tokens", value: usage.total.tokens }] : []),
      ...(usage.total.cost_micros ? [{ icon: CurrencyDollar, label: usage.total.unpriced ? "Known cost" : "Cost", value: formatDollars(usage.total.cost_micros) }] : []),
      ...(usage.total.failures !== null ? [{ icon: WarningCircle, label: "Failures", value: usage.total.failures }] : []),
      ...(usage.total.fallbacks !== null ? [{ icon: ArrowsClockwise, label: "Fallbacks", value: usage.total.fallbacks }] : []),
    ]} /> : isLoading ? <SkeletonTiles count={4} label="Loading usage figures" /> : null}
    {usage && tokenShares(usage).length ? <DonutCard
      legendLabel="Kinds of work"
      mark={(row) => <span aria-hidden="true" className="rm-language-swatch" style={{ background: row.color }} />}
      metric={{ label: "Tokens by kind of work", unit: "tokens", empty: "No tokens", format: (value) => formatNumber(value) }}
      onSelect={setChosenKind}
      rows={tokenShares(usage)}
      selected={chosenKind}
    /> : null}
    {usage ? usage.rows.length ? <Table className="rm-dense-table">
      <thead><tr>{HEADERS.map((header) => <th key={header} scope="col">{header}</th>)}</tr></thead>
      <tbody>{[...usage.rows, usage.total].map((row, index) => <tr key={`${row.organization}-${row.workspace}-${row.model}-${index}`}>
        {cells(row).map((value, column) => column === 0 ? <th key={column} scope="row">{value}</th> : <td key={column}>{value === "" ? <span className="shared-muted-copy">{column === 4 ? "Fewer than 5 people" : "—"}</span> : value}</td>)}
      </tr>)}</tbody>
    </Table> : <EmptyState title="No CAIRN run in this period" /> : isLoading ? <SkeletonTable label="Loading usage" /> : null}
    {usage?.background?.length ? <>
      <PanelHeading description="Work the server does on its own" icon={Cpu} title="Background AI" />
      <Table className="rm-dense-table">
        <thead><tr><th scope="col">Organization</th><th scope="col">Workspace</th><th scope="col">Work</th><th scope="col">Calls</th><th scope="col">Held back</th><th scope="col">Tokens (estimated)</th></tr></thead>
        <tbody>{usage.background.map((row) => <tr key={`${row.organization_name}-${row.workspace_name}-${row.kind}`}>
          <th scope="row">{row.organization_name}</th><td>{row.workspace_name}</td><td>{WORK[row.kind] ?? row.kind}</td><td>{row.calls}</td><td>{row.refused}</td><td>{row.tokens}</td>
        </tr>)}</tbody>
      </Table>
    </> : null}
    <p className="shared-muted-copy">Figures only: no message, chat name or person. A group of fewer than five people shows its size and nothing else.</p>
  </section>;
}
