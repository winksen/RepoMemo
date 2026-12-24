import { useState } from "react";
import { Button } from "../components/ui/button";
import { Field } from "../components/ui/field";
import { Input } from "../components/ui/input";
import { showToast } from "../components/ui/toast";
import { invalidateKeys, workspaceInvalidation, workspaceKeys } from "../lib/queryClient";
import { createSharedFollowUp, getSharedItemFollowUps, type ItemFollowUps } from "../lib/sharedApi";
import { useServerState } from "../lib/useServerState";
import { apiMessage, formatTime } from "./format";
import { navigate, taskPath } from "./router";
import { TASK_TITLE_CHARS } from "../lib/limits";

/** The tracker's state, said as the tracker's: the task's own status is a different thing. */
export function trackerStateWords(remote: { state: string; source_name: string; synced_at: string }): string {
  return `${remote.source_name} says this is ${remote.state} (as of ${formatTime(remote.synced_at)}). That state belongs to the tracker.`;
}

/**
 * The local work about an issue or pull request mirrored from a tracker (V0.11.24). *Make a follow-up task* creates a normal task that cites
 * it, with its own owner and status; nothing is written to the tracker, and the tracker's state is shown as the tracker's. It renders
 * nothing for a file that is not a tracker item.
 */
export function TrackerFollowUps({ accessToken, artifactId, canWrite, workspaceId }: { accessToken: string; artifactId: string; canWrite: boolean; workspaceId: string }) {
  const key = workspaceKeys.followUps(artifactId);
  const [data, , query] = useServerState<ItemFollowUps | null>({ key, fetch: () => getSharedItemFollowUps(accessToken, artifactId), initial: null });
  const [title, setTitle] = useState("");
  const [busy, setBusy] = useState(false);
  if (!data || query.error) return null;
  const open = data.tasks.filter((task) => task.status !== "done");

  async function make() {
    setBusy(true);
    try {
      const made = await createSharedFollowUp(accessToken, artifactId, { title: title.trim() || undefined, allowAnother: open.length > 0 });
      setTitle("");
      await invalidateKeys([key, ...workspaceInvalidation.tasks(workspaceId)]);
      showToast("success", `Follow-up ${made.key} created. Nothing was written to the tracker.`);
    } catch (error) { showToast("error", apiMessage(error, "The follow-up could not be made.")); } finally { setBusy(false); }
  }

  return (
    <section className="shared-record-panel">
      <h2>Follow-ups</h2>
      <p className="shared-muted-copy">{trackerStateWords(data.remote)} {data.remote.url ? <a href={data.remote.url} rel="noreferrer" target="_blank">Open it in the tracker</a> : null}</p>
      {data.tasks.length ? <ul className="shared-task-references">{data.tasks.map((task) => (
        <li key={task.task_id}>
          <a href={taskPath(workspaceId, task.key)} onClick={(event) => { if (event.button === 0 && !event.metaKey && !event.ctrlKey && !event.shiftKey) { event.preventDefault(); navigate(taskPath(workspaceId, task.key)); } }}>{task.key} {task.title}</a>
          <span className="shared-muted-copy"> task status: {task.status.replace("_", " ")}{task.assignee_name ? `, ${task.assignee_name}` : ""}</span>
        </li>
      ))}</ul> : <p className="shared-muted-copy">No local task follows this item up yet.</p>}
      {data.projects.length ? <p className="shared-muted-copy">Cited by projects: {data.projects.map((project) => project.name).join(", ")}.</p> : null}
      {canWrite ? (
        <div className="shared-task-reference-add">
          <Field label="Title of the follow-up" optional><Input maxLength={TASK_TITLE_CHARS} onChange={(event) => setTitle(event.target.value)} value={title} /></Field>
          <Button busy={busy} onClick={() => void make()} type="button" variant="main">{open.length ? "Make another follow-up task" : "Make a follow-up task"}</Button>
        </div>
      ) : null}
    </section>
  );
}
