import { useState } from "react";
import { Disclosure } from "../components/ui/disclosure";
import { Button } from "../components/ui/button";
import { useConfirm } from "../components/ui/confirm-dialog";
import { Dialog, DialogCancel } from "../components/ui/dialog";
import { Dropdown } from "../components/ui/dropdown";
import { Field } from "../components/ui/field";
import { Input } from "../components/ui/input";
import { showToast } from "../components/ui/toast";
import { invalidateKeys, workspaceInvalidation, workspaceKeys } from "../lib/queryClient";
import { actOnSharedRecurringTask, createSharedRecurringTask, listSharedRecurringTasks, type RecurringScheduleView, type RecurringTaskView } from "../lib/sharedApi";
import { useServerState } from "../lib/useServerState";
import type { CollaborationTaskPriority } from "../types";
import { apiMessage } from "./format";
import { TASK_TITLE_CHARS } from "../lib/limits";

const WEEKDAYS = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];

/** A schedule in words: "Every week on Monday from 2026-12-07". */
export function scheduleWords(schedule: RecurringScheduleView): string {
  const every = schedule.interval === 1 ? "" : `${schedule.interval} `;
  const unit = { daily: "day", weekly: "week", monthly: "month" }[schedule.kind];
  const plural = schedule.interval === 1 ? unit : `${unit}s`;
  const on = schedule.kind === "weekly" && schedule.weekday !== null && schedule.weekday !== undefined ? ` on ${WEEKDAYS[schedule.weekday] ?? "a weekday"}` : schedule.kind === "monthly" && schedule.day_of_month ? ` on day ${schedule.day_of_month}` : "";
  return `Every ${every}${plural}${on} from ${schedule.start_date}`;
}

/** What a recurring task's status means for the person looking at it. */
export function recurringStatusWords(task: Pick<RecurringTaskView, "status" | "occurrences_made">): string {
  const made = `${task.occurrences_made} made so far`;
  if (task.status === "stopped") return `Stopped; its history is kept (${made})`;
  if (task.status === "paused") return `Paused: nothing is made until it is resumed (${made})`;
  return `Active (${made})`;
}

/** The schedule the form describes, with only the fields its kind uses. */
export function buildSchedule(form: { kind: RecurringScheduleView["kind"]; interval: number; weekday: number; dayOfMonth: number; startDate: string }): RecurringScheduleView {
  return {
    kind: form.kind,
    interval: form.interval,
    weekday: form.kind === "weekly" ? form.weekday : null,
    day_of_month: form.kind === "monthly" ? form.dayOfMonth : null,
    start_date: form.startDate,
  };
}

/**
 * Recurring tasks (V0.11.21): a task made again on a schedule. The schedule shows its next dates before it runs, each occurrence makes one
 * task however often the server restarts, and a stopped schedule keeps its history.
 */
export function RecurringTasks({ accessToken, canWrite, members, workspaceId }: { accessToken: string; canWrite: boolean; members: Array<{ user: { id: string; display_name: string } }>; workspaceId: string }) {
  const confirm = useConfirm();
  const key = workspaceKeys.recurring(workspaceId);
  const [tasks] = useServerState<RecurringTaskView[]>({ key, fetch: () => listSharedRecurringTasks(accessToken, workspaceId), initial: [] });
  const [creating, setCreating] = useState(false);
  const [title, setTitle] = useState("");
  const [priority, setPriority] = useState<CollaborationTaskPriority>("medium");
  const [assignee, setAssignee] = useState("");
  const [kind, setKind] = useState<RecurringScheduleView["kind"]>("weekly");
  const [interval, setInterval] = useState(1);
  const [weekday, setWeekday] = useState(0);
  const [dayOfMonth, setDayOfMonth] = useState(1);
  const [startDate, setStartDate] = useState("");
  const [dueAfter, setDueAfter] = useState("");
  const [missed, setMissed] = useState<"latest" | "skip">("latest");
  const [paused, setPaused] = useState(false);
  const [busy, setBusy] = useState(false);
  const refresh = () => invalidateKeys([key, ...workspaceInvalidation.tasks(workspaceId)]);

  async function attempt(work: () => Promise<void>, failure: string) {
    setBusy(true);
    try { await work(); await refresh(); } catch (error) { showToast("error", apiMessage(error, failure)); } finally { setBusy(false); }
  }
  const create = () => attempt(async () => {
    await createSharedRecurringTask(accessToken, workspaceId, {
      title: title.trim(), description: "", priority, assigneeUserId: assignee || undefined,
      dueAfterDays: dueAfter ? Number(dueAfter) : undefined,
      schedule: buildSchedule({ kind, interval, weekday, dayOfMonth, startDate }), missedPolicy: missed, paused,
    });
    setCreating(false); setTitle("");
    showToast("success", "Recurring task created.");
  }, "The recurring task could not be created.");
  const act = (task: RecurringTaskView, action: "pause" | "resume" | "stop") => attempt(async () => {
    if (action === "stop" && !(await confirm({ action: "Stop", danger: true, description: "It makes nothing more. Its history and the tasks it made are kept.", title: `Stop “${task.title}”?` }))) return;
    await actOnSharedRecurringTask(accessToken, task.id, action);
    showToast("success", action === "stop" ? "Stopped. Its history is kept." : action === "pause" ? "Paused." : "Resumed.");
  }, "That could not be done.");

  return (
    <details className="shared-task-labels">
      <summary>Recurring tasks ({tasks.filter((task) => task.status !== "stopped").length})</summary>
      {tasks.length ? <ul>{tasks.map((task) => (
        <li key={task.id}>
          <strong>{task.title}</strong> <span className="shared-muted-copy">{scheduleWords(task.schedule)}. {recurringStatusWords(task)}.{task.next_occurrences.length ? ` Next: ${task.next_occurrences.slice(0, 3).join(", ")}.` : ""}</span>
          {canWrite && task.status === "active" ? <Button disabled={busy} onClick={() => void act(task, "pause")} type="button" variant="secondary">Pause</Button> : null}
          {canWrite && task.status === "paused" ? <Button disabled={busy} onClick={() => void act(task, "resume")} type="button" variant="secondary">Resume</Button> : null}
          {canWrite && task.status !== "stopped" ? <Button disabled={busy} onClick={() => void act(task, "stop")} type="button" variant="secondary">Stop</Button> : null}
        </li>
      ))}</ul> : <p className="shared-muted-copy">No recurring tasks. A recurring task makes a task again every day, week or month.</p>}
      {canWrite ? <Button onClick={() => { setStartDate(new Date().toISOString().slice(0, 10)); setCreating(true); }} type="button" variant="secondary">New recurring task</Button> : null}
      <Dialog footer={<><DialogCancel onClick={() => setCreating(false)} /><Button busy={busy} disabled={!title.trim() || !startDate} type="submit" variant="main">Create</Button></>} onClose={() => setCreating(false)} onSubmit={() => void create()} open={creating} size="lg" title="New recurring task">
        {/* The schedule as a sentence above its fields; the rarely changed ones behind More options (V0.11.393). */}
        <p className="shared-recurring-sentence" aria-live="polite">{scheduleWords(buildSchedule({ kind, interval, weekday, dayOfMonth, startDate: startDate || "…" }))}{assignee ? `, assigned to ${members.find((member) => member.user.id === assignee)?.user.display_name ?? "someone"}` : ""}.</p>
        <Field label="Title" required><Input maxLength={TASK_TITLE_CHARS} onChange={(event) => setTitle(event.target.value)} value={title} /></Field>
        <Field label="Repeats">{(control) => <Dropdown id={control.id} onValueChange={(value) => setKind(value as RecurringScheduleView["kind"])} options={[{ label: "Daily", value: "daily" }, { label: "Weekly", value: "weekly" }, { label: "Monthly", value: "monthly" }]} value={kind} />}</Field>
        <Field label="Repeat every"><Input max={60} min={1} onChange={(event) => setInterval(Math.max(1, Math.min(60, Number(event.target.value) || 1)))} suffix={kind === "daily" ? "days" : kind === "weekly" ? "weeks" : "months"} type="number" value={interval} /></Field>
        {kind === "weekly" ? <Field label="On">{(control) => <Dropdown id={control.id} onValueChange={(value) => setWeekday(Number(value))} options={WEEKDAYS.map((name, index) => ({ label: name, value: String(index) }))} value={String(weekday)} />}</Field> : null}
        {kind === "monthly" ? <Field label="On day of the month (1 to 28)"><Input max={28} min={1} onChange={(event) => setDayOfMonth(Math.max(1, Math.min(28, Number(event.target.value) || 1)))} type="number" value={dayOfMonth} /></Field> : null}
        <Field label="Starting" required><Input onChange={(event) => setStartDate(event.target.value)} type="date" value={startDate} /></Field>
        <Disclosure id="recurring.more" title="More options">
          <Field label="Assignee">{(control) => <Dropdown id={control.id} onValueChange={(value) => setAssignee(value === "__none__" ? "" : value)} options={[{ label: "Unassigned", value: "__none__" }, ...members.map((member) => ({ label: member.user.display_name, value: member.user.id }))]} value={assignee || "__none__"} />}</Field>
          <Field label="Priority">{(control) => <Dropdown id={control.id} onValueChange={(value) => setPriority(value as CollaborationTaskPriority)} options={[{ label: "Low", value: "low" }, { label: "Medium", value: "medium" }, { label: "High", value: "high" }, { label: "Urgent", value: "urgent" }]} value={priority} />}</Field>
          <Field label="Each task is due after" optional><Input max={365} min={0} onChange={(event) => setDueAfter(event.target.value)} suffix="days" type="number" value={dueAfter} /></Field>
          <Field label="If occurrences were missed">{(control) => <Dropdown id={control.id} onValueChange={(value) => setMissed(value as "latest" | "skip")} options={[{ label: "Make the newest once", value: "latest" }, { label: "Make none of them", value: "skip" }]} value={missed} />}</Field>
          <Field label="Start paused">{(control) => <Dropdown id={control.id} onValueChange={(value) => setPaused(value === "yes")} options={[{ label: "No", value: "no" }, { label: "Yes", value: "yes" }]} value={paused ? "yes" : "no"} />}</Field>
          <p className="shared-muted-copy">Each occurrence makes one task, however often the server restarts.</p>
        </Disclosure>
      </Dialog>
    </details>
  );
}
