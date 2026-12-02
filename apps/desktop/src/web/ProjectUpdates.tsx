import { useState } from "react";
import { Button } from "../components/ui/button";
import { Checkbox } from "../components/ui/checkbox";
import { useConfirm } from "../components/ui/confirm-dialog";
import { Dialog, DialogCancel } from "../components/ui/dialog";
import { Dropdown } from "../components/ui/dropdown";
import { EmptyState } from "../components/ui/empty-state";
import { Field } from "../components/ui/field";
import { PanelHeading } from "../components/ui/panel-heading";
import { Switch } from "../components/ui/switch";
import { Textarea } from "../components/ui/textarea";
import { showToast } from "../components/ui/toast";
import { invalidateKeys, workspaceKeys } from "../lib/queryClient";
import { getSharedProjectUpdateDraft, listSharedProjectUpdates, publishSharedProjectUpdate, retractSharedProjectUpdate, type ProjectHealth, type ProjectUpdate, type ProjectUpdateDraft, type ProjectSnapshot } from "../lib/sharedApi";
import { useServerState } from "../lib/useServerState";
import { apiMessage, formatTime } from "./format";
import { listSharedMilestones, type Milestone } from "../lib/sharedApi";

const HEALTHS: Array<{ label: string; value: ProjectHealth }> = [{ label: "On track", value: "on_track" }, { label: "At risk", value: "at_risk" }, { label: "Blocked", value: "blocked" }];

export function healthLabel(health: string): string {
  return HEALTHS.find((entry) => entry.value === health)?.label ?? health;
}

/** The counts an update was written against, in one line. */
export function snapshotLine(snapshot: ProjectSnapshot): string {
  return `${snapshot.done_count} of ${snapshot.task_count} tasks done, ${snapshot.open_count} open, ${snapshot.blocked_count} blocked, ${snapshot.overdue_count} overdue`;
}

/**
 * Project updates (V0.11.20). The product offers counts, the open blockers and the previous update to start from, and never picks the
 * health: the person who writes the update chooses on track, at risk or blocked and says why. Readers see who wrote it, the counts as
 * they were and what differs from the update before; a retracted update stays on record, marked.
 */
export function ProjectUpdates({ accessToken, canWrite, canModerate, projectId, userId, workspaceId }: { accessToken: string; canWrite: boolean; canModerate: boolean; projectId: string; userId: string; workspaceId: string }) {
  const confirm = useConfirm();
  const [showRetracted, setShowRetracted] = useState(false);
  const key = workspaceKeys.projectUpdates(workspaceId, projectId, showRetracted);
  const [updates, , query] = useServerState<ProjectUpdate[]>({ key, fetch: () => listSharedProjectUpdates(accessToken, projectId, showRetracted), initial: [], keepPrevious: true });
  const [draft, setDraft] = useState<ProjectUpdateDraft | null>(null);
  const [milestones, setMilestones] = useState<Milestone[]>([]);
  const [writing, setWriting] = useState(false);
  const [health, setHealth] = useState("");
  const [summary, setSummary] = useState("");
  const [reason, setReason] = useState("");
  const [milestoneIds, setMilestoneIds] = useState<string[]>([]);
  const [taskIds, setTaskIds] = useState<string[]>([]);
  const [busy, setBusy] = useState(false);
  const refresh = () => invalidateKeys([["workspace", workspaceId, "projects", "updates", projectId], workspaceKeys.project(workspaceId, projectId), ["workspace", workspaceId, "projects", "open"]]);

  async function start() {
    setBusy(true);
    try {
      const [offered, ms] = await Promise.all([getSharedProjectUpdateDraft(accessToken, projectId), listSharedMilestones(accessToken, projectId)]);
      setDraft(offered); setMilestones(ms);
      setHealth(""); setSummary(""); setReason(""); setMilestoneIds([]); setTaskIds(offered.open_blockers.map((blocker) => blocker.id));
      setWriting(true);
    } catch (error) { showToast("error", apiMessage(error, "The update could not be started.")); } finally { setBusy(false); }
  }
  async function publish() {
    if (!health) return;
    setBusy(true);
    try {
      await publishSharedProjectUpdate(accessToken, projectId, { health: health as ProjectHealth, summary: summary.trim(), reason: reason.trim(), milestoneIds, taskIds });
      setWriting(false);
      await refresh();
      showToast("success", "Update published.");
    } catch (error) { showToast("error", apiMessage(error, "The update could not be published.")); } finally { setBusy(false); }
  }
  async function retract(update: ProjectUpdate) {
    if (!(await confirm({ action: "Retract", danger: true, description: "It stays on record, marked as retracted, and no longer counts as the project's health.", title: "Retract this update?" }))) return;
    setBusy(true);
    try { await retractSharedProjectUpdate(accessToken, update.id); await refresh(); showToast("success", "Update retracted."); } catch (error) { showToast("error", apiMessage(error, "The update could not be retracted.")); } finally { setBusy(false); }
  }
  const toggle = (list: string[], set: (next: string[]) => void, id: string) => set(list.includes(id) ? list.filter((entry) => entry !== id) : [...list, id]);

  return (
    <section className="shared-record-panel">
      <PanelHeading actions={<>
        <Switch checked={showRetracted} label="Show retracted" onCheckedChange={setShowRetracted} />
        {canWrite ? <Button busy={busy} onClick={() => void start()} type="button" variant="secondary">Write an update</Button> : null}
      </>} description={<>{updates.length} {updates.length === 1 ? "update" : "updates"}</>} title="Updates" />
      {updates.length ? (
        <div className="shared-comment-list">{updates.map((update) => (
          <article key={update.id}>
            <div className="shared-comment-author">
              <span aria-hidden="true">{(update.author?.display_name ?? "?").slice(0, 1).toUpperCase()}</span>
              <div><strong>{update.author?.display_name ?? "Someone who left"}</strong><time dateTime={update.created_at}>{formatTime(update.created_at)}</time></div>
            </div>
            <p><strong>{healthLabel(update.health)}</strong>{update.retracted_at ? " (retracted)" : ""}. {update.summary}</p>
            <p className="shared-muted-copy">Why: {update.reason}</p>
            <p className="shared-muted-copy">Counts then: {snapshotLine(update.snapshot)}.</p>
            {update.changes.length ? <ul>{update.changes.map((change) => <li key={change}>{change}</li>)}</ul> : null}
            {update.links.length ? <p className="shared-muted-copy">Points at: {update.links.map((link) => link.available ? (link.title ?? link.label) : `${link.label} (no longer there)`).join(", ")}.</p> : null}
            {!update.retracted_at && canWrite && (update.author?.id === userId || canModerate) ? <Button disabled={busy} onClick={() => void retract(update)} type="button" variant="secondary">Retract</Button> : null}
          </article>
        ))}</div>
      ) : query.isLoading ? null : <EmptyState description="An update says how the project is going, in a person's words." title="No updates yet" />}
      <Dialog footer={<><DialogCancel onClick={() => setWriting(false)} /><Button busy={busy} disabled={!health || !summary.trim() || !reason.trim()} type="submit" variant="main">Publish</Button></>} onClose={() => setWriting(false)} onSubmit={() => void publish()} open={writing} size="lg" title="Write an update">
        {draft ? <>
          <p className="shared-muted-copy">{draft.note} Counts now: {snapshotLine(draft.snapshot)}.</p>
          {draft.previous ? <p className="shared-muted-copy">The update before said {healthLabel(draft.previous.health)}: {draft.previous.summary}</p> : null}
          <Field label="Health (your choice)" required>{(control) => <Dropdown id={control.id} onValueChange={setHealth} options={[{ label: "Choose one", value: "" }, ...HEALTHS]} value={health} />}</Field>
          <Field label="What changed" required><Textarea onChange={(event) => setSummary(event.target.value)} value={summary} /></Field>
          <Field label="Why you chose this health" required><Textarea onChange={(event) => setReason(event.target.value)} value={reason} /></Field>
          {draft.open_blockers.length ? <fieldset><legend>Open blockers to point at</legend>{draft.open_blockers.map((blocker) => <Checkbox checked={taskIds.includes(blocker.id)} key={blocker.id} label={`${blocker.key} ${blocker.title}`} onCheckedChange={() => toggle(taskIds, setTaskIds, blocker.id)} />)}</fieldset> : null}
          {milestones.length ? <fieldset><legend>Milestones to point at</legend>{milestones.map((milestone) => <Checkbox checked={milestoneIds.includes(milestone.id)} key={milestone.id} label={milestone.name} onCheckedChange={() => toggle(milestoneIds, setMilestoneIds, milestone.id)} />)}</fieldset> : null}
        </> : null}
      </Dialog>
    </section>
  );
}
