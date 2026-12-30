import { FolderOpenIcon as FolderOpen } from "@phosphor-icons/react";
import { useState } from "react";
import { Button } from "../../components/ui/button";
import { Dropdown } from "../../components/ui/dropdown";
import { Field } from "../../components/ui/field";
import { FilePicker } from "../../components/ui/file-picker";
import { Input } from "../../components/ui/input";
import { PanelHeading } from "../../components/ui/panel-heading";
import { Switch } from "../../components/ui/switch";
import { showToast } from "../../components/ui/toast";
import { invalidateKeys, workspaceInvalidation } from "../../lib/queryClient";
import { importSharedConfluence, importSharedDirectory, type ImportFileInput, type ImportReportView } from "../../lib/sharedApi";
import { apiMessage } from "../format";
import { LearnMore } from "../../components/ui/learn-more";

/** The most files and bytes one import takes (the server's limits), so the page can say so before sending. */
export const IMPORT_MAX_FILES = 500;
export const IMPORT_MAX_BYTES = 25 * 1024 * 1024;

const BINARY = /\.(png|jpe?g|gif|webp|pdf)$/i;

/** A path inside the chosen folder: the folder's own name is dropped, so the files land in the workspace as they sit in the folder. */
export function relativeImportPath(path: string): string {
  const parts = path.split("/").filter(Boolean);
  return parts.length > 1 ? parts.slice(1).join("/") : parts.join("/");
}

/** Whether what was chosen fits in one import, in words when it does not. */
export function importLimitProblem(count: number, bytes: number): string | null {
  if (count === 0) return "No file was chosen.";
  if (count > IMPORT_MAX_FILES) return `${count} files is too many: an import takes at most ${IMPORT_MAX_FILES}. Import the folder in parts.`;
  if (bytes > IMPORT_MAX_BYTES) return `${Math.ceil(bytes / (1024 * 1024))} MB is too much: an import takes at most 25 MB.`;
  return null;
}

/** The report in a sentence, for a preview or a finished import. */
export function importSummary(report: ImportReportView): string {
  return `${report.files} files: ${report.create} new, ${report.replace} replaced, ${report.unchanged} unchanged, ${report.skipped} refused; ${report.links_resolved} links kept, ${report.links_broken} broken`;
}

async function toInput(file: File, path: string): Promise<ImportFileInput> {
  if (BINARY.test(path)) {
    const bytes = new Uint8Array(await file.arrayBuffer());
    let binary = "";
    for (let i = 0; i < bytes.length; i += 0x8000) binary += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
    return { path, base64: btoa(binary) };
  }
  return { path, text: await file.text() };
}

/** The files under a dropped folder, read recursively (the browser's entry API). */
export async function filesOfDrop(items: DataTransferItemList): Promise<Array<{ file: File; path: string }>> {
  const found: Array<{ file: File; path: string }> = [];
  async function walk(entry: FileSystemEntry, base: string): Promise<void> {
    if (entry.isFile) {
      const file = await new Promise<File>((resolve, reject) => (entry as FileSystemFileEntry).file(resolve, reject));
      found.push({ file, path: `${base}${entry.name}` });
    } else if (entry.isDirectory) {
      const reader = (entry as FileSystemDirectoryEntry).createReader();
      for (;;) {
        const batch = await new Promise<FileSystemEntry[]>((resolve, reject) => reader.readEntries(resolve, reject));
        if (!batch.length) break;
        for (const child of batch) await walk(child, `${base}${entry.name}/`);
      }
    }
  }
  for (const item of Array.from(items)) {
    const entry = item.webkitGetAsEntry?.();
    if (entry) await walk(entry, "");
  }
  return found;
}

/**
 * Bring a folder of notes, or an unzipped Confluence HTML export, into the workspace (V0.11.26), for administrators. The preview comes
 * first and explains every file: what would be made, replaced, left alone or refused and why, and which links would break. Sending the
 * same folder again updates its files instead of duplicating them.
 */
export function ImportPanel({ accessToken, workspaceId }: { accessToken: string; workspaceId: string }) {
  const [kind, setKind] = useState<"directory" | "confluence">("directory");
  const [chosen, setChosen] = useState<Array<{ file: File; path: string }>>([]);
  const [sourceKey, setSourceKey] = useState("");
  const [spaceKey, setSpaceKey] = useState("");
  const [skipInvalid, setSkipInvalid] = useState(false);
  const [acknowledged, setAcknowledged] = useState(false);
  const [report, setReport] = useState<ImportReportView | null>(null);
  const [busy, setBusy] = useState(false);
  const bytes = chosen.reduce((sum, entry) => sum + entry.file.size, 0);
  const problem = importLimitProblem(chosen.length, bytes);

  function choose(files: Array<{ file: File; path: string }>) {
    setChosen(files);
    setReport(null);
    if (!sourceKey && files.length) setSourceKey(files[0].path.split("/")[0] || "import");
  }
  async function run(dryRun: boolean) {
    if (problem || !sourceKey.trim()) return;
    setBusy(true);
    try {
      const files = await Promise.all(chosen.map((entry) => toInput(entry.file, relativeImportPath(entry.path))));
      const answer = kind === "directory"
        ? await importSharedDirectory(accessToken, workspaceId, { sourceKey: sourceKey.trim(), files, dryRun, skipInvalid })
        : await importSharedConfluence(accessToken, workspaceId, { sourceKey: sourceKey.trim(), spaceKey: spaceKey.trim(), files, dryRun, skipInvalid, acknowledgeRestrictions: acknowledged });
      setReport(answer);
      if (!dryRun) {
        await invalidateKeys([...workspaceInvalidation.ledger(workspaceId), ...workspaceInvalidation.metrics(workspaceId)]);
        showToast("success", `Imported: ${importSummary(answer)}.`);
      }
    } catch (error) { showToast("error", apiMessage(error, "The import could not be done.")); } finally { setBusy(false); }
  }

  return (
    <section className="shared-settings-group">
      <PanelHeading icon={FolderOpen} title="Import a folder or a wiki" />
      <p className="shared-muted-copy">Imports a folder of notes or a Confluence export. The preview writes nothing. <LearnMore topic="importing-a-markdown-directory" /></p>
      <Field label="What you are importing">{(control) => <Dropdown id={control.id} onValueChange={(value) => { setKind(value as "directory" | "confluence"); setReport(null); }} options={[{ label: "A folder of notes", value: "directory" }, { label: "A Confluence export (HTML)", value: "confluence" }]} value={kind} />}</Field>
      <div
        onDragOver={(event) => event.preventDefault()}
        onDrop={(event) => { event.preventDefault(); void filesOfDrop(event.dataTransfer.items).then(choose); }}
      >
        <FilePicker
          aria-label="Choose a folder"
          hint="Or drop a folder here"
          multiple
          onChange={(event) => choose(Array.from(event.target.files ?? []).map((file) => ({ file, path: (file as File & { webkitRelativePath?: string }).webkitRelativePath || file.name })))}
          ref={(element) => { element?.setAttribute("webkitdirectory", ""); }}
          title={chosen.length ? `${chosen.length} files selected` : "Choose a folder"}
        />
      </div>
      {chosen.length ? <p className="shared-muted-copy">{chosen.length} files, {Math.ceil(bytes / 1024)} KB chosen.{problem ? ` ${problem}` : ""}</p> : null}
      <Field label="Name of this import (the same name sent again updates it)"><Input maxLength={80} onChange={(event) => { setSourceKey(event.target.value); setReport(null); }} value={sourceKey} /></Field>
      {kind === "confluence" ? <>
        <Field label="The space's key"><Input maxLength={40} onChange={(event) => setSpaceKey(event.target.value)} value={spaceKey} /></Field>
        <Switch checked={acknowledged} label="I know an HTML export carries no page restrictions: every page will be readable by everyone who can read this workspace" onCheckedChange={setAcknowledged} />
      </> : null}
      <Switch checked={skipInvalid} label="Import the files without a problem even if some have one" onCheckedChange={(value) => { setSkipInvalid(value); setReport(null); }} />
      <Button busy={busy} disabled={Boolean(problem) || !sourceKey.trim()} onClick={() => void run(true)} type="button" variant="secondary">Preview</Button>
      <Button busy={busy} disabled={!report || !report.dry_run || (kind === "confluence" && !acknowledged)} onClick={() => void run(false)} type="button" variant="main">Import</Button>
      {report ? (
        <div aria-live="polite" role="status">
          <p>{report.dry_run ? "Preview: " : "Done: "}{importSummary(report)}.</p>
          {report.notes.map((note) => <p className="shared-muted-copy" key={note}>{note}</p>)}
          <ul>{report.entries.filter((entry) => entry.action === "skip" || entry.problems.length || entry.broken_links.length).slice(0, 200).map((entry) => (
            <li key={entry.path}>{entry.path}: {entry.action}{entry.problems.length ? `, ${entry.problems.join(" ")}` : ""}{entry.broken_links.length ? ` Broken links: ${entry.broken_links.join(", ")}.` : ""}</li>
          ))}</ul>
        </div>
      ) : null}
    </section>
  );
}
