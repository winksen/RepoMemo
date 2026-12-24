import { useState } from "react";
import { Button } from "../../components/ui/button";
import { useConfirm } from "../../components/ui/confirm-dialog";
import { Dialog, DialogCancel } from "../../components/ui/dialog";
import { Dropdown } from "../../components/ui/dropdown";
import { Field } from "../../components/ui/field";
import { Input } from "../../components/ui/input";
import { Switch } from "../../components/ui/switch";
import { showToast } from "../../components/ui/toast";
import { invalidateKeys, workspaceKeys } from "../../lib/queryClient";
import { createSharedTaskView, deleteSharedTaskView, setSharedTaskViewSharing, updateSharedTaskView } from "../../lib/sharedApi";
import type { TaskQuery, TaskView } from "../../types";
import { apiMessage } from "../format";
import { describeTaskQuery, orderTaskViews } from "./taskViews";
import { SHORT_NAME_CHARS } from "../../lib/limits";

const ALL_TASKS = "__all__";

/**
 * The saved views of the Tasks tab (V0.11.8): pick one, save the filters on screen as one, and, for a view of your own, rename,
 * share, replace its filters or delete it. A view keeps filters only, so a shared view shows each reader only what their rights allow.
 */
export function TaskViewsBar({ accessToken, activeViewId, currentQuery, memberName, onPick, userId, views, workspaceId }: {
  accessToken: string;
  activeViewId: string | null;
  /** The filters on screen: the active view's, with the controls that are set replacing its values. */
  currentQuery: TaskQuery;
  memberName: (userId: string) => string;
  onPick: (viewId: string | null) => void;
  userId: string;
  views: TaskView[];
  workspaceId: string;
}) {
  const confirm = useConfirm();
  const [dialog, setDialog] = useState<"save" | "rename" | null>(null);
  const [name, setName] = useState("");
  const [shared, setShared] = useState(false);
  const [busy, setBusy] = useState(false);
  const active = views.find((view) => view.id === activeViewId);
  const mine = active?.owner.id === userId;
  const { own, shared: others } = orderTaskViews(views, userId);
  const refresh = () => invalidateKeys([workspaceKeys.taskViews(workspaceId)]);

  async function attempt(work: () => Promise<void>, failure: string) {
    setBusy(true);
    try { await work(); } catch (error) { showToast("error", apiMessage(error, failure)); } finally { setBusy(false); }
  }

  const save = () => attempt(async () => {
    const created = await createSharedTaskView(accessToken, workspaceId, name.trim(), currentQuery);
    if (shared) await setSharedTaskViewSharing(accessToken, created.id, true);
    await refresh();
    onPick(created.id);
    setDialog(null);
    showToast("success", shared ? `View “${created.name}” saved and shared with the workspace.` : `View “${created.name}” saved. Only you can see it until you share it.`);
  }, "The view could not be saved.");

  const rename = () => attempt(async () => {
    if (!active) return;
    const updated = await updateSharedTaskView(accessToken, active.id, name.trim(), active.query);
    await refresh();
    setDialog(null);
    showToast("success", `View renamed to “${updated.name}”.`);
  }, "The view could not be renamed.");

  const replaceFilters = () => attempt(async () => {
    if (!active) return;
    await updateSharedTaskView(accessToken, active.id, active.name, currentQuery);
    await refresh();
    showToast("success", `View “${active.name}” now has the filters on screen.`);
  }, "The view could not be updated.");

  const toggleSharing = () => attempt(async () => {
    if (!active) return;
    const updated = await setSharedTaskViewSharing(accessToken, active.id, !active.shared);
    await refresh();
    showToast("success", updated.shared ? `“${updated.name}” is shared with the workspace.` : `“${updated.name}” is private again.`);
  }, "Sharing could not be changed.");

  async function remove() {
    if (!active) return;
    if (!(await confirm({ action: "Delete", danger: true, description: active.shared ? "It disappears for everyone it was shared with. No task is changed." : "No task is changed.", title: `Delete the view “${active.name}”?` }))) return;
    await attempt(async () => {
      await deleteSharedTaskView(accessToken, active.id);
      onPick(null);
      await refresh();
      showToast("success", `View “${active.name}” deleted.`);
    }, "The view could not be deleted.");
  }

  const options = [
    { label: "All tasks", value: ALL_TASKS },
    ...own.map((view) => ({ label: view.shared ? `${view.name} (shared)` : view.name, value: view.id })),
    ...others.map((view) => ({ label: `${view.name} · ${view.owner.display_name}`, value: view.id })),
  ];

  return (
    <div className="shared-task-views">
      <div className="shared-task-views-row">
        <Dropdown aria-label="Task view" onValueChange={(value) => onPick(value === ALL_TASKS ? null : value)} options={options} value={active?.id ?? ALL_TASKS} />
        <Button onClick={() => { setName(""); setShared(false); setDialog("save"); }} type="button" variant="secondary">Save as view</Button>
        {active && mine ? <>
          <Button onClick={() => { setName(active.name); setDialog("rename"); }} type="button" variant="secondary">Rename</Button>
          <Button busy={busy} onClick={() => void toggleSharing()} type="button" variant="secondary">{active.shared ? "Stop sharing" : "Share"}</Button>
          <Button busy={busy} onClick={() => void replaceFilters()} type="button" variant="secondary">Use these filters</Button>
          <Button onClick={() => void remove()} type="button" variant="secondary">Delete</Button>
        </> : null}
      </div>
      {active ? <p className="shared-task-views-note">
        {active.name}: {describeTaskQuery(active.query, memberName)}.{" "}
        {mine ? (active.shared ? "Shared with the workspace." : "Only you can see this view.") : `Shared by ${active.owner.display_name}. It shows you only what your rights allow; save it as your own to change it.`}
      </p> : null}
      <Dialog
        description="A view keeps the filters, not the tasks, so it always shows what the person opening it may see."
        footer={<><DialogCancel onClick={() => setDialog(null)} /><Button busy={busy} disabled={!name.trim()} type="submit" variant="main">Save view</Button></>}
        onClose={() => setDialog(null)}
        onSubmit={() => void save()}
        open={dialog === "save"}
        title="Save as a view"
      >
        <Field label="Name" required><Input maxLength={SHORT_NAME_CHARS} onChange={(event) => setName(event.target.value)} placeholder="For example, Blocked for me" value={name} /></Field>
        <p className="shared-task-views-note">{describeTaskQuery(currentQuery, memberName)}.</p>
        <Switch checked={shared} label="Share with the workspace" onCheckedChange={setShared} />
      </Dialog>
      <Dialog
        footer={<><DialogCancel onClick={() => setDialog(null)} /><Button busy={busy} disabled={!name.trim()} type="submit" variant="main">Rename</Button></>}
        onClose={() => setDialog(null)}
        onSubmit={() => void rename()}
        open={dialog === "rename"}
        title="Rename the view"
      >
        <Field label="Name" required><Input maxLength={SHORT_NAME_CHARS} onChange={(event) => setName(event.target.value)} value={name} /></Field>
      </Dialog>
    </div>
  );
}
