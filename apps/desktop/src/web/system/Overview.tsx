import { useState, type ReactNode } from "react";
import { PulseIcon as Activity, DatabaseIcon as Database, HardDrivesIcon as Server, ShieldCheckIcon as ShieldCheck, LayoutIcon as Template, GlobeIcon as World } from "@phosphor-icons/react";
import { getSupportBundle, getSystemOverview } from "../../lib/sharedApi";
import { saveBlob } from "../../lib/saveBlob";
import type { MaintenanceStatus, SystemOverview, SystemTemplateFiles } from "../../types";
import { Badge } from "../../components/ui/badge";
import { Table } from "../../components/ui/table";
import { PanelHeading } from "../../components/ui/panel-heading";
import { SkeletonList, SkeletonTiles } from "../../components/ui/skeleton";
import { FigureTiles } from "../../components/blocks";
import { Button } from "../../components/ui/button";
import { showToast } from "../../components/ui/toast";
import { apiMessage, formatBytes, formatDuration, formatTime } from "../format";
import { useSystemData, count, RefreshButton, Facts, BarStrip } from "./shared";
import { MaintenancePanel } from "./Maintenance";
import { ReadOnlyPanel } from "./ReadOnly";
import { SlowStatements } from "./SlowStatements";
import { SystemDiagram, type DiagramPart } from "./SystemDiagram";
import { systemHealth, type PartKey } from "./systemHealth";
import { Dialog, DialogCancel } from "../../components/ui/dialog";
import { systemKeys } from "../../lib/queryClient";

/** What System › Overview says about the Office previews: working, off, refused or absent. */
function officePreviewsText(previews: SystemOverview["background"]["office_previews"]): string {
  if (previews.available) return `${previews.version ?? "version not read yet"} · ${previews.sandboxed ? "in a sandbox" : "no sandbox"}`;
  if (previews.refused) return `refused: ${previews.refused}`;
  if (!previews.installed) return previews.requested ? "turned on, but not found" : "not installed";
  return previews.requested ? "turned on, release being checked" : "installed, previews off (REPOMEMO_OFFICE_PREVIEWS)";
}

/** Where the stored files are, and how far moving them is. */
function bucketText(bucket: SystemOverview["storage"]["bucket"]): string {
  if (!bucket) return "the files folder";
  const place = bucket.leaving ? `the files folder; leaving ${bucket.url}` : bucket.url;
  const moving = bucket.moving.left ? ` · ${count(bucket.moving.left)} to move` : "";
  return `${place}${moving}${bucket.moving.damaged ? ` · ${count(bucket.moving.damaged)} damaged, not moved` : ""}`;
}

/** What a template says about where it came from, in words. */
function templateSource(template: SystemTemplateFiles["templates"][number]): string {
  if (template.source === "custom") return `Custom · ${template.file ?? "a file"}`;
  return template.source === "code" ? "Built into the server (code)" : "Built into the server";
}

/** The place of a problem: where in the template, and where in the file when the JSON reader knows. */
function issuePlace(issue: SystemTemplateFiles["problems"][number]["issues"][number]): string {
  const inFile = issue.line ? `line ${issue.line}${issue.column ? `, column ${issue.column}` : ""}` : "";
  return [issue.path, inFile].filter(Boolean).join(" · ") || "the file";
}

/** Every template the server offers and where it came from, and the files of REPOMEMO_TEMPLATES_DIR it left out, each with why (V0.2.189, V0.2.190). */
export function TemplatesPanel({ files }: { files: SystemTemplateFiles }) {
  const custom = files.templates.filter((template) => template.source === "custom").length;
  return <section className="shared-settings-group">
    <PanelHeading description={`${files.templates.length} available · ${custom} custom${files.problems.length ? ` · ${files.problems.length} file${files.problems.length === 1 ? "" : "s"} left out` : ""}`} icon={Template} title="Templates" />
    <Facts items={[["Folder for custom templates", files.folder ? <code key="folder">{files.folder}</code> : "not set (REPOMEMO_TEMPLATES_DIR)"]]} />
    <Table>
      <thead><tr><th scope="col">Template</th><th scope="col">Id</th><th scope="col">Version</th><th scope="col">Source</th></tr></thead>
      <tbody>{files.templates.map((template) => <tr key={template.id}>
        <th scope="row">{template.name}{template.source === "custom" ? <Badge>Custom</Badge> : null}</th><td><code>{template.id}</code></td><td>{template.version}</td><td>{templateSource(template)}</td>
      </tr>)}</tbody>
    </Table>
    {files.problems.length ? <>
      <Table>
        <thead><tr><th scope="col">File left out</th><th scope="col">Where</th><th scope="col">What is wrong</th></tr></thead>
        <tbody>{files.problems.flatMap((problem) => problem.issues.map((issue, index) => <tr key={`${problem.file}-${index}`}>
          <th scope="row">{problem.file}</th><td>{issuePlace(issue)}</td><td>{issue.message}</td>
        </tr>))}</tbody>
      </Table>
      <p className="shared-muted-copy">A file that is left out never stops the server. Fix it and it is read again; <code>repomemo-console templates validate &lt;file&gt;</code> shows the same messages on your machine.</p>
    </> : files.folder ? <p className="shared-muted-copy">Every file in the folder was loaded. A changed file is read again within 15 seconds.</p> : null}
  </section>;
}

/** One file for the people who help, to read before it is sent. */
function SupportBundleButton({ accessToken }: { accessToken: string }) {
  const [isBusy, setIsBusy] = useState(false);
  async function make() {
    setIsBusy(true);
    try {
      const saved = await saveBlob(await getSupportBundle(accessToken), `repomemo-support-${new Date().toISOString().slice(0, 10)}.json`);
      if (saved) showToast("success", "The bundle is saved. Read it before you send it.");
    } catch (error) { showToast("error", apiMessage(error, "The bundle could not be made.")); }
    finally { setIsBusy(false); }
  }
  return <Button busy={isBusy} onClick={() => void make()} type="button" variant="secondary">Support bundle</Button>;
}

/** `header` draws the page's title with this section's actions in it, so nothing sits between the title and the diagram. */
export function OverviewSection({ accessToken, header }: { accessToken: string; header: (actions?: ReactNode) => ReactNode }) {
  const [openPart, setOpenPart] = useState<PartKey | null>(null);
  const [overview, isLoading, reload, setOverview, error] = useSystemData<SystemOverview>(systemKeys.overview(), () => getSystemOverview(accessToken), { refreshMs: 30_000 });
  const setMaintenance = (next: MaintenanceStatus) => setOverview((current) => current ? { ...current, background: { ...current.background, maintenance: next } } : current);
  if (!overview) return <>{header()}{isLoading ? <><SkeletonTiles label="Loading the system overview" /><SkeletonList label="Loading the system details" /></> : <p className="shared-muted-copy">The overview is not available.</p>}</>;
  const { instance, statistics, storage, background, traffic, protection } = overview;
  const minuteBars = traffic.requests_per_minute_last_hour.map((value, index, all) => ({ label: `${all.length - 1 - index} min ago`, value }));
  const health = systemHealth(overview, error !== null);
  const parts: DiagramPart[] = [
    { key: "front", name: "Front end", detail: `${count(overview.clients.length)} client${overview.clients.length === 1 ? "" : "s"} in 24 hours`, health: health.front },
    { key: "back", name: "Back end", detail: `${instance.version} · up ${formatDuration(instance.uptime_seconds)}`, health: health.back },
    { key: "database", name: "Database", detail: `${storage.database.backend} · ${formatBytes(storage.database_bytes)}`, health: health.database },
  ];
  return <>
    {header(<><SupportBundleButton accessToken={accessToken} /><RefreshButton isLoading={isLoading} onClick={() => void reload()} /></>)}
    <SystemDiagram onOpen={setOpenPart} parts={parts} />
    <FigureTiles tiles={[
      { label: "Users", value: count(statistics.user_count), note: `${count(statistics.users_active_last_7_days)} active this week` },
      { label: "Organizations", value: count(statistics.organization_count), note: `${count(statistics.workspace_count)} workspaces` },
      { label: "Evidence", value: count(statistics.artifact_count), note: `${formatBytes(statistics.artifact_bytes)} · ${count(statistics.indexed_artifact_count)} indexed` },
      { label: "Sessions", value: count(statistics.active_session_count), note: "signed in, any device" },
      { label: "Requests", value: count(traffic.requests_last_hour), note: "in the last hour" },
    ]} />
    <Dialog className="rm-system-part" footer={<DialogCancel label="Close" onClick={() => setOpenPart(null)} />} onClose={() => setOpenPart(null)} open={openPart !== null} size="lg" title={parts.find((part) => part.key === openPart)?.name ?? ""}>
      {openPart && health[openPart].reasons.length ? <ul>{health[openPart].reasons.map((reason) => <li key={reason}>{reason}</li>)}</ul> : null}
      {openPart === "front" ? <>
        <section className="shared-settings-group">
          <PanelHeading description="seen in the last 24 hours" icon={World} title="Front-end clients" />
          {overview.clients.length ? <Table>
            <thead><tr><th scope="col">Client</th><th scope="col">Origin</th><th scope="col">Last address</th><th scope="col">Requests</th><th scope="col">First seen</th><th scope="col">Last seen</th></tr></thead>
            <tbody>{overview.clients.map((client) => <tr key={`${client.origin}-${client.client}-${client.agent}`}>
              <th scope="row">{client.agent}{client.client ? <Badge>{client.client}</Badge> : null}</th>
              <td>{client.origin ?? "no origin (tool or direct link)"}</td><td><code>{client.last_address}</code></td><td>{count(client.requests)}</td><td>{formatTime(client.first_seen_at)}</td><td>{formatTime(client.last_seen_at)}</td>
            </tr>)}</tbody>
          </Table> : <p className="shared-muted-copy">No clients seen yet.</p>}
        </section>
      </> : null}
      {openPart === "back" ? <>
        <section className="shared-settings-group">
          <PanelHeading description={<>up {formatDuration(instance.uptime_seconds)}</>} icon={Server} title="Back end" />
          <Facts items={[
            ["Service", `${instance.service_name} ${instance.version}`],
            ...(overview.newer_version ? [["Newer version", <a href={`https://github.com/winksen/RepoMemo/releases/tag/v${overview.newer_version}`} key="newer" rel="noreferrer" target="_blank">{overview.newer_version} is out: what changed</a>] satisfies [string, ReactNode]] : []),
            ["Host", `${instance.host_name} · ${instance.operating_system}/${instance.architecture}`],
            ["Process", String(instance.process_id)],
            ["Listening on", instance.bind_address],
            ["Data folder", <code key="dir">{instance.data_dir}</code>],
            ["Started", formatTime(instance.started_at)],
            ["System administrators", count(instance.system_admin_count)],
            ["Log capture", overview.logs.capturing ? `${count(overview.logs.buffered)} events held` : "off"],
          ]} />
        </section>
        <section className="shared-settings-group">
          <PanelHeading description={background.paused.length ? `paused: ${background.paused.join(", ")}` : background.indexing_queued + background.repository_syncs_running ? "busy" : "idle"} icon={Activity} title="Background work" />
          <Facts items={[
            ["Running now", background.running ? count(background.running) : "nothing"],
            ["Files waiting for indexing", count(background.indexing_queued)],
            ["Oldest indexing wait", background.indexing_oldest_queue_seconds === null ? "—" : `${count(background.indexing_oldest_queue_seconds)} seconds`],
            ["Index retries waiting", count(background.indexing_retries_waiting)],
            ["Index retries since start", count(background.indexing_retries_scheduled)],
            ["Workspaces waiting for vectors", count(background.embedding_workspaces_waiting)],
            ["Oldest vector wait", background.embedding_oldest_queue_seconds === null ? "—" : `${count(background.embedding_oldest_queue_seconds)} seconds`],
            ["Repository syncs", count(background.repository_syncs_running)],
            ["Preview conversions", count(background.preview_conversions_running)],
            ["LibreOffice", officePreviewsText(background.office_previews)],
            ["Jobs", statistics.jobs_by_status.map((entry) => `${count(entry.count)} ${entry.label}`).join(" · ") || "none"],
            ["Live event streams", `${count(background.open_event_streams)} open · ${count(background.event_channels)} workspaces watched`],
            ["AI providers", `${count(statistics.enabled_provider_count)} enabled · ${count(statistics.cloud_provider_count)} cloud`],
          ]} />
        </section>
        <section className="shared-settings-group">
          <PanelHeading description="since start" icon={ShieldCheck} title="Traffic and protection" />
          <Facts items={[
            ["Requests", count(traffic.requests)],
            ["Client errors · server errors", `${count(traffic.client_errors)} · ${count(traffic.server_errors)}`],
            ["Refused sign-ins and tokens (401)", count(traffic.unauthorized)],
            ["Refused access (403)", count(traffic.forbidden)],
            ["Rate limited (429)", count(traffic.rate_limited)],
            ["Locked sign-ins", count(protection.locked_sign_in_keys)],
          ]} />
          <div className="rm-system-chart"><p className="rm-system-chart-title">Requests per minute, last hour</p><BarStrip label="Requests per minute over the last hour" values={minuteBars} /></div>
        </section>
      </> : null}
      {openPart === "database" ? <>
        <section className="shared-settings-group">
          <PanelHeading description={formatBytes(storage.database_bytes + storage.write_ahead_log_bytes + storage.blob_bytes + storage.preview_bytes)} icon={Database} title="Storage" />
          <Facts items={[
            ["Database", `${storage.database.backend} ${storage.database.version} · ${formatBytes(storage.database_bytes)}`],
            ["Database connections", `${count(storage.database.connections)} open · at most ${count(storage.database.connection_limit)}`],
            ...(storage.database.backend === "SQLite"
              ? [["Write-ahead log", formatBytes(storage.write_ahead_log_bytes)] satisfies [string, string]]
              : [["Tables most read in full", storage.database.scanned_tables.map((table) => `${table.name} (${count(table.rows_read)} rows)`).join(" · ") || "none"] satisfies [string, string]]),
            ["Stored files", `${count(statistics.blob_count)} · ${formatBytes(storage.blob_bytes)}`],
            ["Kept in", bucketText(storage.bucket)],
            ["Cached previews", `${count(storage.preview_count)} · ${formatBytes(storage.preview_bytes)}`],
            ["Free disk", storage.disk_free_bytes == null ? "unknown" : `${formatBytes(storage.disk_free_bytes)}${storage.disk_floor_bytes ? ` · uploads stop below ${formatBytes(storage.disk_floor_bytes)}` : ""}`],
            ["Storage per workspace", storage.workspace_storage_bytes ? formatBytes(storage.workspace_storage_bytes) : "unlimited"],
            ["Remote repository copies", `${count(storage.remote_clones.length)} · ${formatBytes(storage.remote_clone_bytes)}${storage.remote_clone_limit_bytes ? ` · each stops at ${formatBytes(storage.remote_clone_limit_bytes)}` : ""}`],
            ...storage.remote_clones.slice(0, 5).map((clone): [string, string] => [`  ${clone.name}`, formatBytes(clone.bytes)]),
            ["Passages", count(statistics.chunk_count)],
            ["Search vectors", count(statistics.embedding_count)],
            ["Memory cards · tasks · comments", `${count(statistics.memory_card_count)} · ${count(statistics.task_count)} · ${count(statistics.comment_count)}`],
            ["Repositories", count(statistics.repository_count)],
            ["Linked folders", count(statistics.linked_folder_count)],
          ]} />
        </section>
        <SlowStatements accessToken={accessToken} />
      </> : null}
    </Dialog>
    <TemplatesPanel files={overview.template_files} />
    <MaintenancePanel accessToken={accessToken} onChanged={setMaintenance} status={background.maintenance} />
    <ReadOnlyPanel accessToken={accessToken} />
  </>;
}
