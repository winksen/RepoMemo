import type { ReactNode } from "react";
import { Badge } from "./ui/badge";
import { ActionMenu } from "./ui/action-menu";
import { useEffect, useState } from "react";
import { FilterTiles } from "./blocks";
import { CircleDashedIcon as Unconnected, CodeIcon as Code, CopyIcon as Copy, FileXIcon as FileAlert, LinkBreakIcon as LinkOff, ArrowsClockwiseIcon as Refresh, StethoscopeIcon as Stethoscope, StackSimpleIcon as Versions } from "@phosphor-icons/react";
import { applySharedHealthAction, getSharedWorkspaceHealth, SharedApiError } from "../lib/sharedApi";
import type { HealthAction, HealthDetector, HealthEvidence, HealthFinding, WorkspaceHealth } from "../types";
import { Button } from "./ui/button";
import { Table } from "./ui/table";
import { PanelHeading } from "./ui/panel-heading";
import { useLiveRefresh } from "../lib/liveEvents";
import { showToast } from "./ui/toast";
import { ICON_SIZE } from "./ui/icon";
import { apiMessage, formatTime } from "../web/format";
import { RetryIndexButton } from "./RetryIndexButton";
import { formatNumber } from "../lib/locale";

const DETECTORS: Record<HealthDetector, { label: string; looksFor: string; icon: ReactNode }> = {
  older_version_active: { label: "Older versions", looksFor: "An earlier upload of a file still active next to the latest one.", icon: <Versions size={ICON_SIZE.md} /> },
  duplicate_content: { label: "Duplicates", looksFor: "Files with byte-for-byte identical content.", icon: <Copy size={ICON_SIZE.md} /> },
  removed_symbol_mentioned: { label: "Removed code", looksFor: "Documents naming a function or type the latest version of its file no longer defines.", icon: <Code size={ICON_SIZE.md} /> },
  broken_link: { label: "Broken links", looksFor: "Documents with a link to no file, or to a file marked outdated or superseded.", icon: <LinkOff size={ICON_SIZE.md} /> },
  outdated_evidence_referenced: { label: "Outdated references", looksFor: "Files naming a file marked outdated or superseded.", icon: <LinkOff size={ICON_SIZE.md} /> },
  stale_memory_citation: { label: "Stale memory", looksFor: "Memory cards whose cited passages changed, disappeared or were retired.", icon: <LinkOff size={ICON_SIZE.md} /> },
  index_failed: { label: "Indexing failures", looksFor: "Files search cannot see because indexing failed.", icon: <FileAlert size={ICON_SIZE.md} /> },
  stale_evidence: { label: "Stale evidence", looksFor: "Files nobody has changed or marked verified for as long as this workspace's template allows.", icon: <Versions size={ICON_SIZE.md} /> },
  unconnected: { label: "Unconnected", looksFor: "Files close in meaning to nothing else and cited by no memory. Information only.", icon: <Unconnected size={ICON_SIZE.md} /> },
};

/** Activity that can change what Health reports. */
const HEALTH_ACTIONS = /^(evidence_|artifact_|memory_|repository_|workspace_health_|folder_)/;

const ACTION_LABEL: Record<HealthAction, string> = {
  supersede: "Supersede the others",
  needs_review: "Flag for review",
  mark_outdated: "Mark outdated",
  create_task: "Create task",
  dismiss: "Dismiss",
};

const ACTION_DONE: Record<HealthAction, string> = {
  supersede: "Marked the other files superseded.",
  needs_review: "Flagged for review.",
  mark_outdated: "Marked outdated.",
  create_task: "Task created.",
  dismiss: "Finding dismissed.",
};

function lineLabel(start: number | null, end: number | null) {
  if (start === null) return "";
  return end !== null && end > start ? `lines ${start}–${end}` : `line ${start}`;
}

/** The passage's place, naming its file only when the finding has others. */
function evidenceLabel(item: HealthEvidence, finding: HealthFinding) {
  const lines = lineLabel(item.start_line, item.end_line);
  const onlyFile = finding.files.length === 1 && finding.files[0].artifact_id === item.artifact_id;
  if (onlyFile) return lines ? lines.charAt(0).toUpperCase() + lines.slice(1) : "Open passage";
  return lines ? `${item.title} · ${lines}` : item.title;
}

/** Workspace Health: deterministic checks over stored files, with
 *  reversible actions for workspace administrators. */
export function WorkspaceHealthPanel({
  accessToken,
  canAct,
  onOpenArtifact,
  workspaceId,
}: {
  accessToken: string;
  canAct: boolean;
  onOpenArtifact: (artifactId: string) => void;
  workspaceId: string;
}) {
  const [health, setHealth] = useState<WorkspaceHealth | null>(null);
  const [isRefreshing, setIsRefreshing] = useState(false);
  const [pending, setPending] = useState<string | null>(null);
  const [filter, setFilter] = useState("all");

  async function load() {
    setIsRefreshing(true);
    try {
      setHealth(await getSharedWorkspaceHealth(accessToken, workspaceId));
    } catch (error) {
      showToast("error", apiMessage(error, "Workspace health could not be checked."));
    } finally {
      setIsRefreshing(false);
    }
  }

  useEffect(() => { setHealth(null); void load(); }, [accessToken, workspaceId]);
  // Evidence, memory and lifecycle changes by anyone move the findings.
  useLiveRefresh(() => void load(), HEALTH_ACTIONS);

  async function act(finding: HealthFinding, action: HealthAction, keepArtifactId?: string) {
    setPending(finding.fingerprint);
    try {
      await applySharedHealthAction(accessToken, workspaceId, finding.fingerprint, action, keepArtifactId);
      showToast("success", ACTION_DONE[action]);
    } catch (error) {
      const stale = error instanceof SharedApiError && error.status === 409;
      showToast(stale ? "warning" : "error", apiMessage(error, "The action could not be applied."));
    } finally {
      setPending(null);
      await load();
    }
  }

  if (!health) {
    return <section className="rm-health" aria-busy="true"><p className="shared-muted-copy">Checking workspace health…</p></section>;
  }

  const warnings = health.findings.filter((finding) => finding.severity === "warning");
  const info = health.findings.filter((finding) => finding.severity === "info");

  return <section className="rm-health" aria-busy={isRefreshing}>
    <div className="rm-map-toolbar">
      <span>{health.findings.length ? `${health.findings.length} finding${health.findings.length === 1 ? "" : "s"}` : "No findings"} across {formatNumber(health.checked_file_count)} file{health.checked_file_count === 1 ? "" : "s"} in use</span>
      <Button disabled={isRefreshing} onClick={() => void load()} type="button" variant="secondary"><Refresh size={ICON_SIZE.sm} /> Check again</Button>
    </div>
    <FilterTiles label="Filter the findings" onSelect={(key) => setFilter((current) => (current === key ? "all" : key))} selected={filter} tiles={[
      { key: "all", label: "Findings", value: health.findings.length },
      { key: "warning", label: "Need attention", value: warnings.length },
      { key: "info", label: "For information", value: info.length },
    ]} />
    {!canAct ? <p className="rm-map-notice">You can review findings. Only workspace owners and administrators can act on them.</p> : null}

    {filter !== "info" ? <section className="rm-map-section" aria-labelledby="rm-health-findings-title">
      <PanelHeading icon={Stethoscope} id="rm-health-findings-title" title="Needs attention" />
      {warnings.length
        ? <ul className="rm-health-list">{warnings.map((finding) => <FindingCard accessToken={accessToken} busy={pending === finding.fingerprint} canAct={canAct} finding={finding} key={finding.fingerprint} onAct={act} onOpenArtifact={onOpenArtifact} onRetryFinished={() => void load()} />)}</ul>
        : <p className="shared-muted-copy">Nothing needs attention. Findings you act on or dismiss stay hidden until the files change.</p>}
    </section> : null}

    {info.length && filter !== "warning" ? <section className="rm-map-section" aria-labelledby="rm-health-info-title">
      <PanelHeading icon={Unconnected} id="rm-health-info-title" title="For information" />
      <p className="rm-map-intro">A weak signal: a file unlike the rest can be the most valuable one here. Check that it belongs; nothing is suggested for removal.</p>
      <ul className="rm-health-list">{info.map((finding) => <FindingCard accessToken={accessToken} busy={pending === finding.fingerprint} canAct={canAct} finding={finding} key={finding.fingerprint} onAct={act} onOpenArtifact={onOpenArtifact} onRetryFinished={() => void load()} />)}</ul>
    </section> : null}

    <section className="rm-map-section" aria-labelledby="rm-health-checks-title">
      <PanelHeading icon={FileAlert} id="rm-health-checks-title" title="Checks" />
      <p className="rm-map-intro">Every check reads stored facts only: versions, content hashes, indexed code symbols, lifecycle states and index results. No AI provider is called. Acted-on and dismissed counts show which checks are worth keeping.</p>
      <Table>
        
          <thead><tr><th scope="col">Check</th><th scope="col">Looks for</th><th className="rm-table-number" scope="col">Open</th><th className="rm-table-number" scope="col">Acted on</th><th className="rm-table-number" scope="col">Dismissed</th></tr></thead>
          <tbody>{health.detectors.map((stats) => <tr key={stats.detector}>
            <th scope="row">{DETECTORS[stats.detector].label}</th>
            <td className="rm-health-looks-for">{DETECTORS[stats.detector].looksFor}{stats.detector === "unconnected" && !health.similarity_available ? <span className="rm-map-muted"> Needs an embedding provider.</span> : null}</td>
            <td className="rm-table-number">{stats.open_count}</td>
            <td className="rm-table-number">{stats.acted_count}</td>
            <td className="rm-table-number">{stats.dismissed_count}</td>
          </tr>)}</tbody>
        </Table>
    </section>
  </section>;
}

function FindingCard({
  accessToken,
  busy,
  canAct,
  finding,
  onAct,
  onOpenArtifact,
  onRetryFinished,
}: {
  accessToken: string;
  busy: boolean;
  canAct: boolean;
  finding: HealthFinding;
  onAct: (finding: HealthFinding, action: HealthAction, keepArtifactId?: string) => Promise<void>;
  onOpenArtifact: (artifactId: string) => void;
  onRetryFinished: () => void;
}) {
  const [keep, setKeep] = useState(finding.keep_artifact_id ?? "");
  const choosesKeeper = finding.actions.includes("supersede");
  const detector = DETECTORS[finding.detector];
  const showDates = finding.detector === "older_version_active" || finding.detector === "duplicate_content";

  return <li className={`rm-health-card ${finding.severity}`}>
    <div className="rm-health-card-head">
      <span className="rm-health-kind">{detector.icon}{detector.label}</span>
      <h3>{finding.title}</h3>
      <p>{finding.detail}</p>
    </div>

    {choosesKeeper ? <fieldset className="rm-health-files" disabled={!canAct || busy}>
      <legend>Choose the file to keep</legend>
      {finding.files.map((file) => <label key={file.artifact_id}>
        <input checked={keep === file.artifact_id} className="rm-health-radio" name={`keep-${finding.fingerprint}`} onChange={() => setKeep(file.artifact_id)} type="radio" />
        <button className="rm-map-link" onClick={() => onOpenArtifact(file.artifact_id)} type="button">{file.title}</button>
        <span className="rm-map-muted">{file.path !== file.title ? `${file.path} · ` : ""}uploaded {formatTime(file.created_at)}</span>
        <Badge tone={keep === file.artifact_id ? "success" : "neutral"}>{keep === file.artifact_id ? "Kept" : "Superseded"}</Badge>
      </label>)}
    </fieldset> : <ul className="rm-health-files">
      {finding.files.map((file) => <li key={file.artifact_id}>
        <button className="rm-map-link" onClick={() => onOpenArtifact(file.artifact_id)} type="button">{file.title}</button>
        {file.path !== file.title || showDates ? <span className="rm-map-muted">{file.path}</span> : null}
        {canAct && finding.detector === "index_failed" ? <RetryIndexButton accessToken={accessToken} artifactId={file.artifact_id} onFinished={onRetryFinished} /> : null}
      </li>)}
    </ul>}

    {finding.evidence.length ? <ul className="rm-health-evidence" aria-label="Evidence">
      {finding.evidence.map((item, index) => <li key={`${item.artifact_id}-${index}`}>
        <button className="rm-map-link" onClick={() => onOpenArtifact(item.artifact_id)} type="button">{evidenceLabel(item, finding)}</button>
        <blockquote>{item.excerpt}</blockquote>
      </li>)}
    </ul> : null}

    {/* One fix per problem, the other choices in its menu (V0.11.399). */}
    {canAct && finding.actions.length ? (() => {
      const fix = finding.actions.find((action) => action !== "dismiss") ?? finding.actions[0];
      const others = finding.actions.filter((action) => action !== fix);
      return <div className="rm-health-actions">
        <Button disabled={busy || (fix === "supersede" && !keep)} onClick={() => void onAct(finding, fix, fix === "supersede" ? keep : undefined)} type="button" variant={fix === "dismiss" ? "secondary" : "main"}>{ACTION_LABEL[fix]}</Button>
        {others.length && !busy ? <ActionMenu items={others.map((action) => ({ label: ACTION_LABEL[action], onSelect: () => void onAct(finding, action, action === "supersede" ? keep : undefined) }))} label={`More for ${finding.title}`} /> : null}
      </div>;
    })() : null}
  </li>;
}
