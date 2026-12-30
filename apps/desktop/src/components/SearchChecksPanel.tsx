import { useState, type FormEvent } from "react";
import { TargetIcon as Target, TrashIcon as Trash } from "@phosphor-icons/react";
import { workspaceKeys } from "../lib/queryClient";
import { addSharedSearchCheck, deleteSharedSearchCheck, listSharedSearchChecks, runSharedSearchChecks } from "../lib/sharedApi";
import { useErrorToast } from "../lib/useErrorToast";
import { useServerState } from "../lib/useServerState";
import { formatDateValue } from "../lib/locale";
import type { SearchCheck } from "../types";
import { useArtifactPicker } from "../web/workspace/data";
import { apiMessage } from "../web/format";
import { Button } from "./ui/button";
import { Combobox } from "./ui/combobox";
import { Field } from "./ui/field";
import { ICON_SIZE } from "./ui/icon";
import { IconButton } from "./ui/icon-button";
import { Input } from "./ui/input";
import { PanelHeading } from "./ui/panel-heading";
import { showToast } from "./ui/toast";

function placeText(place: number | null | undefined) {
  return place == null ? "not run yet" : place === 0 ? "not found" : place === 1 ? "found first" : `found at place ${place}`;
}

/** How many of the questions that were run found their file, for the heading. */
export function scoreText(checks: SearchCheck[]) {
  const run = checks.filter((check) => check.place != null);
  if (!run.length) return "";
  const first = run.filter((check) => check.place === 1).length;
  return `${run.filter((check) => check.place).length} of ${run.length} found, ${first} first`;
}

/** Test questions (V0.14.7): what an administrator expects search to find, run again after a change to see whether it still does. */
export function SearchChecksPanel({ accessToken, workspaceId }: { accessToken: string; workspaceId: string }) {
  const [checks, setChecks, state] = useServerState<SearchCheck[]>({ key: workspaceKeys.searchChecks(workspaceId), fetch: () => listSharedSearchChecks(accessToken, workspaceId), initial: [] });
  useErrorToast(state.error, "The test questions could not be read.");
  const picker = useArtifactPicker(accessToken, workspaceId);
  const [question, setQuestion] = useState("");
  const [file, setFile] = useState("");
  const [busy, setBusy] = useState<string | null>(null);

  async function change(name: string, work: () => Promise<SearchCheck[]>, said?: (after: SearchCheck[]) => string) {
    setBusy(name);
    try {
      const after = await work();
      setChecks(after);
      if (said) showToast("success", said(after));
      return true;
    } catch (error) {
      showToast("error", apiMessage(error, "That could not be done."));
      return false;
    } finally { setBusy(null); }
  }

  async function add(event: FormEvent) {
    event.preventDefault();
    if (!question.trim() || !file) return;
    if (await change("add", () => addSharedSearchCheck(accessToken, workspaceId, question.trim(), file))) { setQuestion(""); setFile(""); }
  }

  const checkedAt = checks.find((check) => check.checked_at)?.checked_at;
  return (
    <section aria-labelledby="search-checks-title" className="shared-settings-group">
      <PanelHeading actions={checks.length ? <Button busy={busy === "run"} disabled={busy !== null} onClick={() => void change("run", () => runSharedSearchChecks(accessToken, workspaceId), scoreText)} type="button" variant="secondary">Run all</Button> : null} description={scoreText(checks)} icon={Target} id="search-checks-title" title="Test questions" />
      <p className="shared-muted-copy">Questions with the file that answers each. Run them after a change to see if search still finds it.{checkedAt ? ` Last run ${formatDateValue(checkedAt)}.` : ""}</p>
      {checks.length ? <ul aria-label="Test questions" className="shared-version-list">
        {checks.map((check) => <li key={check.id}>
          <div><strong>{check.query}</strong><small>{check.artifact_title} · {placeText(check.place)}</small></div>
          <div className="shared-version-actions"><IconButton disabled={busy !== null} label={`Remove “${check.query}”`} onClick={() => void change(check.id, () => deleteSharedSearchCheck(accessToken, workspaceId, check.id).then(() => checks.filter((other) => other.id !== check.id)))}><Trash size={ICON_SIZE.sm} /></IconButton></div>
        </li>)}
      </ul> : null}
      <form className="shared-save-search-form" onSubmit={(event) => void add(event)}>
        <Field label="Question" required><Input maxLength={512} onChange={(event) => setQuestion(event.target.value)} value={question} /></Field>
        <Field label="File it should find">{(control) => <Combobox aria-label="File it should find" emptyLabel="No file matches" id={control.id} onSearch={picker.search} onValueChange={setFile} options={picker.files.map((entry) => ({ label: entry.title, value: entry.id }))} placeholder="Choose a file" value={file} />}</Field>
        <Button busy={busy === "add"} disabled={busy !== null || !question.trim() || !file} type="submit" variant="secondary">Add question</Button>
      </form>
    </section>
  );
}
