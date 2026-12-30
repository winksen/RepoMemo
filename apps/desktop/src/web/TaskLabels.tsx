import { TagIcon as Tag } from "@phosphor-icons/react";
import { useState } from "react";
import { Button } from "../components/ui/button";
import { Checkbox } from "../components/ui/checkbox";
import { useConfirm } from "../components/ui/confirm-dialog";
import { Dropdown } from "../components/ui/dropdown";
import { Field } from "../components/ui/field";
import { Input } from "../components/ui/input";
import { PanelHeading } from "../components/ui/panel-heading";
import { showToast } from "../components/ui/toast";
import { invalidateKeys, workspaceInvalidation, workspaceKeys } from "../lib/queryClient";
import { createSharedTaskLabel, deleteSharedTaskLabel, LABEL_COLOR_NAMES, listSharedTaskLabels, mergeSharedTaskLabels, setSharedTaskLabels, updateSharedTaskLabel, type TaskLabel } from "../lib/sharedApi";
import { useServerState } from "../lib/useServerState";
import { apiMessage } from "./format";
import { LABEL_CHARS } from "../lib/limits";

/** The labels of a workspace (V0.11.13). */
export function useTaskLabels(accessToken: string, workspaceId: string) {
  return useServerState<TaskLabel[]>({ key: workspaceKeys.taskLabels(workspaceId), fetch: () => listSharedTaskLabels(accessToken, workspaceId), initial: [] });
}

/** A label is always its name, in its colour: the colour is never the only signal. */
export function LabelChip({ label }: { label: { name: string; background_color: string; text_color: string } }) {
  return <span className="shared-label-chip" style={{ background: label.background_color, color: label.text_color }}>{label.name}</span>;
}

/** The label colour names with a capital, for a menu. */
export function colorLabel(name: string): string {
  return name.charAt(0).toUpperCase() + name.slice(1);
}

/**
 * Create, rename, colour, merge and delete the workspace's labels (V0.11.13). Anyone who can edit creates and renames; merging and
 * deleting are for administrators. A merge keeps every task's label: the tasks of the label that goes carry the one that stays.
 */
export function TaskLabelManager({ accessToken, canWrite, isAdmin, workspaceId }: { accessToken: string; canWrite: boolean; isAdmin: boolean; workspaceId: string }) {
  const confirm = useConfirm();
  const [labels] = useTaskLabels(accessToken, workspaceId);
  const [name, setName] = useState("");
  const [color, setColor] = useState("gray");
  const [editing, setEditing] = useState<TaskLabel | null>(null);
  const [editName, setEditName] = useState("");
  const [editColor, setEditColor] = useState("gray");
  const [mergeInto, setMergeInto] = useState("");
  const [busy, setBusy] = useState(false);
  const refresh = () => invalidateKeys([workspaceKeys.taskLabels(workspaceId), ...workspaceInvalidation.tasks(workspaceId)]);

  async function attempt(work: () => Promise<void>, failure: string) {
    setBusy(true);
    try { await work(); await refresh(); } catch (error) { showToast("error", apiMessage(error, failure)); } finally { setBusy(false); }
  }

  const colorOptions = LABEL_COLOR_NAMES.map((value) => ({ label: colorLabel(value), value }));
  const create = () => attempt(async () => {
    await createSharedTaskLabel(accessToken, workspaceId, name.trim(), color);
    setName("");
    showToast("success", "Label created.");
  }, "The label could not be created.");
  const save = () => attempt(async () => {
    if (!editing) return;
    await updateSharedTaskLabel(accessToken, editing.id, editName.trim(), editColor);
    setEditing(null);
    showToast("success", "Label saved.");
  }, "The label could not be saved.");
  const merge = () => attempt(async () => {
    if (!editing || !mergeInto) return;
    const target = labels.find((entry) => entry.id === mergeInto);
    if (!(await confirm({ action: "Merge", description: `The ${editing.task_count} tasks labelled “${editing.name}” keep a label: they get “${target?.name ?? "the other one"}”, and so do its files. “${editing.name}” is removed.`, title: `Merge “${editing.name}” into “${target?.name ?? ""}”?` }))) return;
    await mergeSharedTaskLabels(accessToken, editing.id, mergeInto);
    setEditing(null);
    setMergeInto("");
    showToast("success", "Labels merged. Every task kept its label.");
  }, "The labels could not be merged.");
  const remove = async (label: TaskLabel) => {
    if (!(await confirm({ action: "Delete", danger: true, description: `It is taken off its ${label.task_count} tasks and any files that carry it. No task or file is deleted.`, title: `Delete the label “${label.name}”?` }))) return;
    await attempt(async () => {
      await deleteSharedTaskLabel(accessToken, label.id);
      setEditing(null);
      showToast("success", "Label deleted.");
    }, "The label could not be deleted.");
  };

  return (
    <details className="shared-task-labels">
      <summary><Tag size={16} /> Labels ({labels.length})</summary>
      {labels.length ? <ul>{labels.map((label) => (
        <li key={label.id}>
          <LabelChip label={label} /> <span className="shared-muted-copy">{label.task_count} {label.task_count === 1 ? "task" : "tasks"}</span>
          {canWrite ? <Button onClick={() => { setEditing(label); setEditName(label.name); setEditColor(label.color); setMergeInto(""); }} type="button" variant="secondary">Edit</Button> : null}
        </li>
      ))}</ul> : <p className="shared-muted-copy">No labels yet. A label names a kind of work, such as Bug or Docs.</p>}
      {editing ? (
        <div className="shared-task-label-edit">
          <Field label="Name"><Input maxLength={LABEL_CHARS} onChange={(event) => setEditName(event.target.value)} value={editName} /></Field>
          <Field label="Colour">{(control) => <Dropdown id={control.id} onValueChange={setEditColor} options={colorOptions} value={editColor} />}</Field>
          <Button busy={busy} disabled={!editName.trim()} onClick={() => void save()} type="button" variant="main">Save label</Button>
          <Button onClick={() => setEditing(null)} type="button" variant="secondary">Cancel</Button>
          {isAdmin ? <>
            <Field label="Merge into">{(control) => <Dropdown id={control.id} onValueChange={setMergeInto} options={[{ label: "Choose a label", value: "" }, ...labels.filter((entry) => entry.id !== editing.id).map((entry) => ({ label: entry.name, value: entry.id }))]} value={mergeInto} />}</Field>
            <Button busy={busy} disabled={!mergeInto} onClick={() => void merge()} type="button" variant="secondary">Merge</Button>
            <Button disabled={busy} onClick={() => void remove(editing)} type="button" variant="secondary">Delete</Button>
          </> : null}
        </div>
      ) : null}
      {canWrite ? (
        <div className="shared-task-label-edit">
          <Field label="New label"><Input maxLength={LABEL_CHARS} onChange={(event) => setName(event.target.value)} placeholder="For example, Bug" value={name} /></Field>
          <Field label="Colour">{(control) => <Dropdown id={control.id} onValueChange={setColor} options={colorOptions} value={color} />}</Field>
          <Button busy={busy} disabled={!name.trim()} onClick={() => void create()} type="button" variant="secondary">Create label</Button>
        </div>
      ) : null}
    </details>
  );
}

/** The labels of one task, ticked from the workspace's list and saved together (V0.11.13). */
export function TaskLabelPicker({ accessToken, canWrite, current, taskId, workspaceId }: { accessToken: string; canWrite: boolean; current: Array<{ id: string }>; taskId: string; workspaceId: string }) {
  const [labels] = useTaskLabels(accessToken, workspaceId);
  const [chosen, setChosen] = useState<string[] | null>(null);
  const [busy, setBusy] = useState(false);
  const ticked = chosen ?? current.map((entry) => entry.id);
  const toggle = (id: string) => setChosen(ticked.includes(id) ? ticked.filter((entry) => entry !== id) : [...ticked, id]);
  async function save() {
    setBusy(true);
    try {
      await setSharedTaskLabels(accessToken, taskId, ticked);
      setChosen(null);
      await invalidateKeys([workspaceKeys.taskLabels(workspaceId), ...workspaceInvalidation.tasks(workspaceId)]);
      showToast("success", "Labels saved.");
    } catch (error) {
      showToast("error", apiMessage(error, "The labels could not be saved."));
    } finally { setBusy(false); }
  }
  if (!labels.length) return null;
  return (
    <section className="shared-record-panel">
      <PanelHeading icon={Tag} title="Labels" />
      <div className="shared-task-label-pick">{labels.map((label) => (
        <Checkbox checked={ticked.includes(label.id)} disabled={!canWrite || busy} key={label.id} label={<LabelChip label={label} />} onCheckedChange={() => toggle(label.id)} />
      ))}</div>
      {canWrite && chosen !== null ? <div className="shared-detail-actions"><Button busy={busy} onClick={() => void save()} type="button" variant="main">Save labels</Button><Button onClick={() => setChosen(null)} type="button" variant="secondary">Cancel</Button></div> : null}
    </section>
  );
}
