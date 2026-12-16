import { useState } from "react";
import { SearchField } from "../../components/ui/search-field";
import { Toolbar } from "../../components/ui/toolbar";
import { useAddressFlag, useAddressState } from "../../lib/useAddressState";
import { DownloadSimple as Download } from "@phosphor-icons/react";
import { downloadSystemAuditExport, listSystemAuditEvents, verifySystemAuditChain, type AuditVerification } from "../../lib/sharedApi";
import type { SystemAuditEvent } from "../../types";
import { Button } from "../../components/ui/button";
import { Table } from "../../components/ui/table";
import { Pagination } from "../../components/ui/pagination";
import { usePagedList } from "../../lib/usePagedList";
import { PanelHeading } from "../../components/ui/panel-heading";
import { Dropdown } from "../../components/ui/dropdown";
import { EmptyState } from "../../components/ui/empty-state";
import { Field } from "../../components/ui/field";
import { Input } from "../../components/ui/input";
import { SkeletonTable } from "../../components/ui/skeleton";
import { showToast } from "../../components/ui/toast";
import { ICON_SIZE } from "../../components/ui/icon";
import { apiMessage, formatTime } from "../format";
import { useSystemData, count, RefreshButton } from "./shared";
import { saveBlob } from "../../lib/saveBlob";
import { systemKeys } from "../../lib/queryClient";
import { LearnMore } from "../../components/ui/learn-more";
import { formatNumber } from "../../lib/locale";

/** What checking the chain found, in words. */
export function chainWords(found: AuditVerification): string {
  if (!found.first_break) return `The chain holds over ${found.checked} events.`;
  const what = found.first_break.reason === "missing_before" ? "an event before it is missing" : "it was changed";
  return `The chain breaks at the event of ${found.first_break.created_at}: ${what}.`;
}

export function AuditSection({ accessToken, canExport }: { accessToken: string; canExport: boolean }) {
  const [events, isLoading, reload] = useSystemData<SystemAuditEvent[]>(systemKeys.audit(), () => listSystemAuditEvents(accessToken));
  const [search, setSearch] = useState("");
  const needle = search.trim().toLowerCase();
  const shown = (events ?? []).filter((event) => !needle || [event.action, event.actor?.display_name ?? "System", JSON.stringify(event)].some((text) => text.toLowerCase().includes(needle)));
  const paging = usePagedList(shown, needle);
  const [format, setFormat] = useState<"jsonl" | "csv">("jsonl");
  const [from, setFrom] = useAddressState("from", "");
  const [to, setTo] = useAddressState("to", "");
  const [isExporting, setIsExporting] = useState(false);
  const [identityOnly, setIdentityOnly] = useAddressFlag("identity", false);

  async function checkChain() {
    try {
      const found = await verifySystemAuditChain(accessToken);
      showToast(found.first_break ? "error" : "success", chainWords(found));
    } catch (error) { showToast("error", apiMessage(error, "The chain could not be checked.")); }
  }

  async function exportTrail() {
    setIsExporting(true);
    try {
      const { blob, filename, count } = await downloadSystemAuditExport(accessToken, { format, from, to, identityOnly });
      // The export is recorded by the server when it is sent; the toast says so only once the file is saved.
      if (await saveBlob(blob, filename)) showToast("success", `Downloaded ${formatNumber(count)} audit event${count === 1 ? "" : "s"}. The download is recorded in the trail.`);
      void reload();
    } catch (error) { showToast("error", apiMessage(error, "The audit trail could not be exported.")); }
    finally { setIsExporting(false); }
  }

  return <>
    {canExport ? <section className="shared-settings-group rm-audit-export">
      <PanelHeading description="JSON lines or CSV" icon={Download} title="Export the audit trail" />
      <p className="shared-muted-copy">Every event of a range of days (UTC), oldest first. Leave both empty for the whole trail. <LearnMore topic="audit-export-detail" /></p>
      <div className="rm-system-toolbar">
        <Field label="Format">{(control) => <Dropdown id={control.id} onValueChange={(value) => setFormat(value === "csv" ? "csv" : "jsonl")} options={[{ label: "JSON lines", value: "jsonl" }, { label: "CSV", value: "csv" }]} value={format} />}</Field>
        <Field label="From"><Input max={to || undefined} onChange={(event) => setFrom(event.target.value)} type="date" value={from} /></Field>
        <Field label="To"><Input min={from || undefined} onChange={(event) => setTo(event.target.value)} type="date" value={to} /></Field>
        <Field label="Events">{(control) => <Dropdown id={control.id} onValueChange={(value) => setIdentityOnly(value === "identity")} options={[{ label: "Every event", value: "all" }, { label: "Identity and sign-in events", value: "identity" }]} value={identityOnly ? "identity" : "all"} />}</Field>
        <Button busy={isExporting} onClick={() => void exportTrail()} variant="secondary"><Download size={ICON_SIZE.md} /> Download</Button>
        <Button onClick={() => void checkChain()} variant="secondary">Check the chain</Button>
      </div>
    </section> : null}
    <Toolbar end={<RefreshButton isLoading={isLoading} onClick={() => void reload()} />} label="Audit filters" search={<SearchField aria-label="Search the audit trail" onValueChange={setSearch} placeholder="Search who, action or detail" value={search} />} />
    <p className="shared-muted-copy">The 200 most recent events. Sign-in and other security events are under Logs › Security events only.</p>
    {shown.length ? <>
    <Table>
      <thead><tr><th scope="col">When</th><th scope="col">Who</th><th scope="col">Action</th><th scope="col">Detail</th></tr></thead>
      <tbody>{paging.rows.map((event) => <tr key={event.id}><td>{formatTime(event.created_at)}</td><td>{event.actor ? event.actor.display_name : "System"}</td><th scope="row">{event.action.replace(/_/g, " ")}</th><td>{event.detail}</td></tr>)}</tbody>
    </Table>
    <Pagination {...paging.props} />
    </> : events?.length ? <EmptyState action={<Button onClick={() => setSearch("")} type="button" variant="secondary">Clear the search</Button>} title="No event matches" /> : events ? <EmptyState description="Changes to the server's settings, users and workspaces are recorded here." title="Nothing recorded yet" /> : <SkeletonTable label="Loading the audit trail" />}
  </>;
}
