import { type ChangeEvent, useRef, useState } from "react";
import { ArrowSquareIn as PackageImport } from "@phosphor-icons/react";
import { importSharedWorkspaceArchive } from "../lib/sharedApi";
import type { ArchiveImportProgress, ArchiveImportReport, SharedWorkspace } from "../types";
import { Button } from "./ui/button";
import { PanelHeading } from "./ui/panel-heading";
import { Field } from "./ui/field";
import { FilePicker } from "./ui/file-picker";
import { Input } from "./ui/input";
import { showToast } from "./ui/toast";
import { apiMessage, formatBytes, formatDate } from "../web/format";
import { LearnMore } from "./ui/learn-more";
import { formatNumber } from "../lib/locale";

/** What the archive holds, as a sentence. */
export function describeArchive(report: ArchiveImportReport): string {
  const { counts } = report;
  const part = (count: number, one: string, many: string) => `${formatNumber(count)} ${count === 1 ? one : many}`;
  return [
    part(counts.artifacts, "file", "files"),
    part(counts.folders, "folder", "folders"),
    part(counts.memory_cards, "memory card", "memory cards"),
    part(counts.tasks, "task", "tasks"),
    part(counts.comments, "comment", "comments"),
    // Archives of format 2 (V0.3.19) also carry earlier file versions and saved searches; older ones do not say.
    ...(counts.versions ? [part(counts.versions, "earlier version", "earlier versions")] : []),
    ...(counts.saved_searches ? [part(counts.saved_searches, "saved search", "saved searches")] : []),
  ].join(", ");
}

const STAGE_LABEL: Record<ArchiveImportProgress["stage"], string> = {
  uploading: "Sending the archive",
  checking: "Checking the archive",
  storing_files: "Storing the files",
  writing_records: "Writing the workspace",
  finished: "Done",
};

/** What the progress bar says: the stage, and the share of the files stored while that is counted. */
export function describeImportProgress(progress: ArchiveImportProgress): string {
  const label = STAGE_LABEL[progress.stage];
  return progress.stage === "storing_files" && progress.total > 0
    ? `${label}: ${Math.min(100, Math.floor((progress.current / progress.total) * 100))}% of ${formatBytes(progress.total)}`
    : `${label}…`;
}

/**
 * Brings a workspace archive into a new workspace of the organization. The
 * file is checked first (nothing is written), and imported only when the
 * person has seen what is in it.
 */
export function WorkspaceImport({ accessToken, onImported, organizationId }: {
  accessToken: string;
  onImported: (workspace: SharedWorkspace) => void;
  organizationId: string;
}) {
  const input = useRef<HTMLInputElement>(null);
  const [file, setFile] = useState<File | null>(null);
  const [name, setName] = useState("");
  const [report, setReport] = useState<ArchiveImportReport | null>(null);
  const [isBusy, setIsBusy] = useState(false);
  const [progress, setProgress] = useState<ArchiveImportProgress | null>(null);

  function choose(event: ChangeEvent<HTMLInputElement>) {
    setFile(event.target.files?.[0] ?? null);
    setReport(null);
    setName("");
  }

  function reset() {
    setFile(null); setReport(null); setName("");
    if (input.current) input.current.value = "";
  }

  async function run(dryRun: boolean) {
    if (!file) return;
    setIsBusy(true);
    try {
      const answer = await importSharedWorkspaceArchive(accessToken, { organizationId, archive: file, dryRun, name, onProgress: setProgress });
      if (dryRun) {
        setReport(answer);
        if (!name) setName(answer.workspace_name);
      } else if (answer.workspace) {
        showToast("success", `Imported ${answer.workspace.workspace.name}.`);
        onImported(answer.workspace);
        reset();
      }
    } catch (error) {
      showToast("error", apiMessage(error, "The archive could not be imported."));
    } finally { setIsBusy(false); setProgress(null); }
  }

  return (
    <section className="shared-settings-group shared-import-workspace">
      <PanelHeading description="from an archive" icon={PackageImport} title="Import a workspace" />
      <p className="shared-muted-copy">Imports an exported workspace as a new one. Nothing is written until you confirm. <LearnMore topic="importing-a-workspace-archive" /></p>
      <div className="shared-import-row">
        <FilePicker accept=".gz,.tgz,application/gzip" aria-label="Workspace archive" disabled={isBusy} hint={file ? formatBytes(file.size) : "An exported workspace (.gz or .tgz)"} onChange={choose} ref={input} title={file?.name ?? "Choose an archive"} />
        <Button disabled={!file || isBusy} onClick={() => void run(true)} type="button" variant="secondary">{isBusy && !report ? "Checking…" : "Check the archive"}</Button>
      </div>
      {progress ? <div className="shared-import-progress" role="status">
        <span>{describeImportProgress(progress)}</span>
        <progress aria-label="Import progress" max={progress.stage === "storing_files" && progress.total > 0 ? progress.total : undefined} value={progress.stage === "storing_files" && progress.total > 0 ? progress.current : undefined} />
      </div> : null}
      {report ? <div className="shared-import-report" role="status">
        <strong>{report.workspace_name}</strong>
        <span>{describeArchive(report)} · {formatBytes(report.total_bytes)} · exported {formatDate(report.exported_at)} by RepoMemo {report.source_version}</span>
        {report.problems.length ? <ul aria-label="Problems">{report.problems.map((problem) => <li key={problem}>{problem}</li>)}</ul> : null}
        {report.warnings.length ? <ul aria-label="Warnings">{report.warnings.map((warning) => <li key={warning}>{warning}</li>)}</ul> : null}
        {report.ok ? <>
          <Field label="Name of the new workspace"><Input onChange={(event) => setName(event.target.value)} value={name} /></Field>
          <div><Button disabled={isBusy || !name.trim()} onClick={() => void run(false)} type="button" variant="main">{isBusy ? "Importing…" : "Import workspace"}</Button></div>
        </> : <span>This archive cannot be imported.</span>}
      </div> : null}
    </section>
  );
}
