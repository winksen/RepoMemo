import { useRef, useState } from "react";
import { Button } from "../components/ui/button";
import { Dropdown } from "../components/ui/dropdown";
import { Field } from "../components/ui/field";
import { FilePicker } from "../components/ui/file-picker";
import { Switch } from "../components/ui/switch";
import { showToast } from "../components/ui/toast";
import { invalidateKeys, workspaceInvalidation } from "../lib/queryClient";
import { CSV_TASK_FIELDS, exportSharedTasksCsv, importSharedTasksCsv, type CsvImportReportView, type CsvTaskField, type TaskListFilters } from "../lib/sharedApi";
import { saveBlob } from "../lib/saveBlob";
import { apiMessage } from "./format";
import { LearnMore } from "../components/ui/learn-more";

const NO_COLUMN = "__none__";
const FIELD_LABELS: Record<CsvTaskField, string> = { title: "Title", description: "Description", status: "Status", priority: "Priority", assignee: "Assignee (email)", due_at: "Due date", project: "Project", labels: "Labels", external_id: "Id in the other tool" };

/** The header cells of a CSV: the first record, with quoted cells (commas, doubled quotes) read as the format says. */
export function csvHeaders(csv: string): string[] {
  const text = csv.replace(/^﻿/, "");
  const cells: string[] = [];
  let cell = "";
  let quoted = false;
  for (let i = 0; i < text.length; i += 1) {
    const char = text[i];
    if (quoted) {
      if (char === '"' && text[i + 1] === '"') { cell += '"'; i += 1; }
      else if (char === '"') quoted = false;
      else cell += char;
    } else if (char === '"') quoted = true;
    else if (char === ",") { cells.push(cell.trim()); cell = ""; }
    else if (char === "\n" || char === "\r") break;
    else cell += char;
  }
  cells.push(cell.trim());
  return cells.filter((name, index) => name !== "" || index < cells.length - 1);
}

/** The mapping to send: only the fields the person matched to a column. */
export function mappingToSend(chosen: Partial<Record<CsvTaskField, string>>): Partial<Record<CsvTaskField, string>> {
  return Object.fromEntries(Object.entries(chosen).filter(([, column]) => column && column !== NO_COLUMN)) as Partial<Record<CsvTaskField, string>>;
}

/** A report in words: what would be made, what is wrong and who is not a member, so nothing is a surprise. */
export function reportSummary(report: CsvImportReportView): string {
  const parts = [`${report.rows} rows`, `${report.valid} fine`, `${report.invalid} with problems`];
  if (report.duplicates) parts.push(`${report.duplicates} already imported`);
  if (report.committed) parts.push(`${report.created} tasks created`);
  return parts.join(", ");
}

/**
 * Export and import of tasks as CSV (V0.11.22). The export is the list on screen, in a file a spreadsheet opens safely. The import
 * matches the file's columns to a task's fields and shows a report that explains every row, and who is not a member, before anything is
 * written; a retry never makes a task twice.
 */
export function TaskCsv({ accessToken, canWrite, filters, workspaceId }: { accessToken: string; canWrite: boolean; filters: TaskListFilters; workspaceId: string }) {
  const [csv, setCsv] = useState<string | null>(null);
  const [fileName, setFileName] = useState("");
  const [headers, setHeaders] = useState<string[]>([]);
  const [mapping, setMapping] = useState<Partial<Record<CsvTaskField, string>>>({});
  const [report, setReport] = useState<CsvImportReportView | null>(null);
  const [skipInvalid, setSkipInvalid] = useState(false);
  const [busy, setBusy] = useState(false);
  const input = useRef<HTMLInputElement>(null);

  async function exportNow() {
    setBusy(true);
    try {
      const blob = await exportSharedTasksCsv(accessToken, workspaceId, filters);
      await saveBlob(blob, "tasks.csv");
    } catch (error) { showToast("error", apiMessage(error, "The tasks could not be exported.")); } finally { setBusy(false); }
  }
  async function pick(file: File | undefined) {
    if (!file) return;
    const text = await file.text();
    setCsv(text); setFileName(file.name); setHeaders(csvHeaders(text)); setMapping({}); setReport(null);
  }
  async function run(dryRun: boolean) {
    if (csv === null) return;
    setBusy(true);
    try {
      const answer = await importSharedTasksCsv(accessToken, workspaceId, { csv, mapping: mappingToSend(mapping), dryRun, skipInvalid });
      setReport(answer);
      if (!dryRun) {
        await invalidateKeys([...workspaceInvalidation.tasks(workspaceId), ...workspaceInvalidation.metrics(workspaceId)]);
        showToast("success", `${answer.created} tasks imported.`);
      }
    } catch (error) { showToast("error", apiMessage(error, "The file could not be read.")); } finally { setBusy(false); }
  }

  return (
    <details className="shared-task-labels">
      <summary>Import and export (CSV)</summary>
      <p className="shared-muted-copy">Exports the tasks you are looking at as a CSV a spreadsheet opens safely. <LearnMore topic="task-csv-detail" /></p>
      <Button busy={busy} onClick={() => void exportNow()} type="button" variant="secondary">Export the list as CSV</Button>
      {canWrite ? <>
        <p className="shared-muted-copy">To bring tasks in, choose a CSV, match its columns and read the preview first.</p>
        <FilePicker accept=".csv,text/csv" aria-label="Choose a CSV file" hint="A header row, then one task per row" onChange={(event) => void pick(event.target.files?.[0])} ref={input} title={fileName || "Choose a CSV file"} />
        {csv !== null ? <>
          <p className="shared-muted-copy">{fileName}: {headers.length} columns. Fields you leave unmatched are found by their usual names.</p>
          <div className="shared-task-label-edit">{CSV_TASK_FIELDS.map((field) => (
            <Field key={field} label={FIELD_LABELS[field]}>{(control) => <Dropdown id={control.id} onValueChange={(value) => { setMapping({ ...mapping, [field]: value }); setReport(null); }} options={[{ label: "Find it", value: NO_COLUMN }, ...headers.map((header) => ({ label: header, value: header }))]} value={mapping[field] ?? NO_COLUMN} />}</Field>
          ))}</div>
          <Switch checked={skipInvalid} label="Import the valid rows even if some have problems" onCheckedChange={(value) => { setSkipInvalid(value); setReport(null); }} />
          <Button busy={busy} onClick={() => void run(true)} type="button" variant="secondary">Preview</Button>
          <Button busy={busy} disabled={!report || !report.dry_run || (report.invalid > 0 && !skipInvalid) || report.valid === 0} onClick={() => void run(false)} type="button" variant="main">Import</Button>
        </> : null}
        {report ? (
          <div aria-live="polite" role="status">
            <p>{report.dry_run ? "Preview: " : "Done: "}{reportSummary(report)}.</p>
            {report.note ? <p className="shared-muted-copy">{report.note}</p> : null}
            {report.unknown_assignees.length ? <p>Not members of this workspace: {report.unknown_assignees.join(", ")}.</p> : null}
            {report.invalid > 0 && !skipInvalid ? <p>One bad row stops the whole import unless you choose to import the valid ones.</p> : null}
            <ul>{report.items.filter((item) => item.problems.length || !report.dry_run).slice(0, 200).map((item) => <li key={item.row}>Row {item.row} “{item.title}”: {item.outcome}{item.problems.length ? `, ${item.problems.join(" ")}` : ""}{item.task_key ? ` (${item.task_key})` : ""}</li>)}</ul>
          </div>
        ) : null}
      </> : null}
    </details>
  );
}
