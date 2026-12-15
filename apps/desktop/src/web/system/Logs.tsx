import { useEffect, useState } from "react";
import { FilterChips, FilterMenu } from "../../components/ui/filter-menu";
import { Toolbar } from "../../components/ui/toolbar";
import { useAddressState } from "../../lib/useAddressState";
import type { ReactNode } from "react";
import { SlidersHorizontal as Adjustments, DownloadSimple as Download, HardDrives as Server } from "@phosphor-icons/react";
import { downloadSystemLogFile, getSystemLogFiles, getSystemLogs } from "../../lib/sharedApi";
import type { SharedWorkspace, SystemLogFiles, SystemLogs } from "../../types";
import { Button } from "../../components/ui/button";
import { PanelHeading } from "../../components/ui/panel-heading";
import { Dropdown } from "../../components/ui/dropdown";
import { EmptyState } from "../../components/ui/empty-state";
import { Field } from "../../components/ui/field";
import { SearchField } from "../../components/ui/search-field";
import { SkeletonTable } from "../../components/ui/skeleton";
import { Switch } from "../../components/ui/switch";
import { showToast } from "../../components/ui/toast";
import { ICON_SIZE } from "../../components/ui/icon";
import { apiMessage, formatBytes } from "../format";
import { Facts, useSystemData } from "./shared";
import { saveBlob } from "../../lib/saveBlob";
import { systemKeys } from "../../lib/queryClient";

const LIVE_SOURCE = "live";
const LEVEL_LABELS: Record<string, string> = { off: "off", error: "errors", warn: "warnings", info: "information", debug: "debug", trace: "trace" };

export function LogsSection({ accessToken, canDownload, onOpenSettings, workspaces }: { accessToken: string; canDownload: boolean; onOpenSettings: () => void; workspaces: SharedWorkspace[] }) {
  const [source, setSource] = useAddressState("source", LIVE_SOURCE);
  const [level, setLevel] = useAddressState("level", "info");
  const [category, setCategory] = useAddressState("category", "all");
  const [workspace, setWorkspace] = useAddressState("workspace", "all");
  const [query, setQuery] = useAddressState("q", "");
  const [follow, setFollow] = useState(true);
  const isLive = source === LIVE_SOURCE;
  // The search is sent a moment after the last key, not on every key.
  const [searched, setSearched] = useState("");
  useEffect(() => {
    const timer = window.setTimeout(() => setSearched(query.trim()), query ? 300 : 0);
    return () => window.clearTimeout(timer);
  }, [query]);
  const filter = {
    level,
    category: category === "all" ? undefined : category,
    workspace: workspace === "all" ? undefined : workspace,
    day: isLive ? undefined : source,
    q: searched || undefined,
  };
  const [files] = useSystemData<SystemLogFiles>(systemKeys.logFiles(), () => getSystemLogFiles(accessToken), { failure: "The log files could not be listed." });
  const [logs] = useSystemData<SystemLogs>(systemKeys.logs(filter), () => getSystemLogs(accessToken, filter), { failure: "Logs could not be loaded.", keepPrevious: true, refreshMs: follow && isLive ? 5_000 : undefined });

  async function download() {
    try {
      const blob = await downloadSystemLogFile(accessToken, source);
      await saveBlob(blob, `repomemo-${source}.jsonl`);
    } catch (error) { showToast("error", apiMessage(error, "The log file could not be downloaded.")); }
  }

  const sourceOptions = [{ label: "Live: recent events", value: LIVE_SOURCE }, ...(files?.files ?? []).map((file) => ({ label: `${file.day} · ${formatBytes(file.bytes)}`, value: file.day }))];
  const categoryOptions = [{ label: "All sources", value: "all" }, ...(files?.categories ?? []).map((entry) => ({ label: entry.label, value: entry.key })), { label: "Server and other", value: "server" }];
  const workspaceOptions = [{ label: "All workspaces", value: "all" }, ...workspaces.map((entry) => ({ label: entry.workspace.name, value: entry.workspace.id }))];
  // The filters behind *Filters* that are on, each a chip that turns it off.
  const optionLabel = (options: { label: string; value: string }[], value: string) => options.find((option) => option.value === value)?.label ?? value;
  const logFilters = [
    ...(source !== LIVE_SOURCE ? [{ key: "source", label: `Source: ${optionLabel(sourceOptions, source)}`, onRemove: () => setSource(LIVE_SOURCE) }] : []),
    ...(category !== "all" ? [{ key: "category", label: `Category: ${optionLabel(categoryOptions, category)}`, onRemove: () => setCategory("all") }] : []),
    ...(workspace !== "all" ? [{ key: "workspace", label: `Workspace: ${optionLabel(workspaceOptions, workspace)}`, onRemove: () => setWorkspace("all") }] : []),
  ];
  return <>
    {files ? <section className="shared-settings-group">
      <PanelHeading actions={<Button onClick={onOpenSettings} type="button" variant="secondary"><Adjustments size={ICON_SIZE.sm} /> Logging settings</Button>} icon={Adjustments} title="What is recorded" />
      {files.environment_filter
        ? <p className="shared-muted-copy">The server's RUST_LOG filter is in force: <code>{files.effective_filter}</code>. Choosing levels in Settings replaces it.</p>
        : <Facts items={[
          ["Server and other", LEVEL_LABELS[files.default_level] ?? files.default_level],
          ...files.categories.map((entry): [string, ReactNode] => [entry.label, LEVEL_LABELS[entry.level] ?? entry.level]),
        ]} />}
      <p className="shared-muted-copy">Console: {files.console_format === "json" ? "JSON lines" : `${files.console_format} text`} · Files: {files.writing_files ? `daily, kept ${files.retention_days ? `${files.retention_days} days` : "forever"}` : "off"}</p>
    </section> : null}
    {/* Jobs, Logs and Audit share one toolbar: search, the main filter, the rest behind Filters, actions at the end (V0.11.373). */}
    <Toolbar end={<div className="rm-system-actions">
        {isLive ? <Switch checked={follow} label="Follow" onCheckedChange={setFollow} /> : canDownload ? <Button onClick={() => void download()} variant="secondary"><Download size={ICON_SIZE.sm} /> Download {source}</Button> : null}
      </div>} label="Log filters" search={<SearchField aria-label="Search logs" onValueChange={setQuery} placeholder="Search message, source or fields" value={query} />}>
      <Field label="Level">{(control) => <Dropdown id={control.id} onValueChange={setLevel} options={[{ label: "Errors", value: "error" }, { label: "Warnings and up", value: "warn" }, { label: "Information and up", value: "info" }, { label: "Everything kept", value: "trace" }]} value={level} />}</Field>
      <FilterMenu active={logFilters}>
        <Field label="Source">{(control) => <Dropdown id={control.id} onValueChange={setSource} options={sourceOptions} value={source} />}</Field>
        <Field label="Category">{(control) => <Dropdown id={control.id} onValueChange={setCategory} options={categoryOptions} value={category} />}</Field>
        <Field label="Workspace">{(control) => <Dropdown id={control.id} onValueChange={setWorkspace} options={workspaceOptions} value={workspace} />}</Field>
      </FilterMenu>
    </Toolbar>
    <FilterChips active={logFilters} onClearAll={() => { setSource(LIVE_SOURCE); setCategory("all"); setWorkspace("all"); }} />
    {logs && !logs.capturing ? <p className="shared-muted-copy">This server is not capturing logs in memory; read them from its console or log collector.</p> : null}
    {logs?.records.length ? <ol className="rm-system-log" aria-label="Log events, newest first">{logs.records.map((record) => <li className={`level-${record.level}`} key={`${record.sequence}-${record.timestamp}`}>
      <time dateTime={record.timestamp}>{isLive ? new Date(record.timestamp).toLocaleTimeString() : new Date(record.timestamp).toLocaleString()}</time>
      <span className="rm-system-log-level">{record.level}</span>
      <span className="rm-system-log-target">{record.target}</span>
      <span className="rm-system-log-message">{record.message}{record.fields ? <small>{record.fields}</small> : null}</span>
    </li>)}</ol> : logs ? <EmptyState action={<Button onClick={() => { setQuery(""); setSource(LIVE_SOURCE); setCategory("all"); setWorkspace("all"); }} type="button" variant="secondary">Clear filters</Button>} description="Lower the level or clear the search and filters." title="No log events match" /> : <SkeletonTable label="Loading logs" />}
  </>;
}
