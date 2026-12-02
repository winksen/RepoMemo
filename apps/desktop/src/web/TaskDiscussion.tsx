import { ChatCircle as MessageCircle, PencilSimple as Pencil, Trash } from "@phosphor-icons/react";
import { type FormEvent, useState } from "react";
import { MentionTextarea } from "../components/MentionTextarea";
import { Button } from "../components/ui/button";
import { useConfirm } from "../components/ui/confirm-dialog";
import { EmptyState } from "../components/ui/empty-state";
import { Field } from "../components/ui/field";
import { ICON_SIZE } from "../components/ui/icon";
import { PanelHeading } from "../components/ui/panel-heading";
import { Textarea } from "../components/ui/textarea";
import { showToast } from "../components/ui/toast";
import { invalidateKeys, workspaceKeys } from "../lib/queryClient";
import { addSharedTaskComment, deleteSharedTaskComment, getSharedTaskWatch, listSharedTaskComments, setSharedTaskWatch, updateSharedTaskComment, type TaskComment, type TaskWatchMode } from "../lib/sharedApi";
import { submitHint } from "../lib/submitShortcut";
import { useServerState } from "../lib/useServerState";
import { apiMessage, formatTime } from "./format";

/** What *Watch* means in words, for the line under the button. */
export function watchSummary(mode: TaskWatchMode): string {
  if (mode === "watching") return "You are watching this task: you are told about every new comment.";
  if (mode === "muted") return "You muted this task: you are not told about new comments. Being assigned it or mentioned in it still reaches you.";
  return "You follow this task if you created it or were given it. Watch it to hear about every new comment.";
}

/**
 * The discussion of a task (V0.11.10): comments with `@` mentions (a person is told once), edit and delete (your own; an
 * administrator may delete any), and *Watch* / *Unwatch*, which turn the optional notices on and off for you alone.
 */
export function TaskDiscussion({ accessToken, canModerate, canWrite, task, userId, workspaceId }: {
  accessToken: string;
  /** An owner or an administrator of the workspace: they may delete anyone's comment. */
  canModerate: boolean;
  canWrite: boolean;
  task: { id: string; key: string };
  userId: string;
  workspaceId: string;
}) {
  const confirm = useConfirm();
  const commentsKey = workspaceKeys.taskComments(workspaceId, task.id);
  const watchKey = workspaceKeys.taskWatch(workspaceId, task.id);
  const [comments, , commentsQuery] = useServerState<TaskComment[]>({ key: commentsKey, fetch: () => listSharedTaskComments(accessToken, task.id), initial: [] });
  const [watch] = useServerState<{ mode: TaskWatchMode }>({ key: watchKey, fetch: () => getSharedTaskWatch(accessToken, task.id), initial: { mode: "default" } });
  const [body, setBody] = useState("");
  const [editingId, setEditingId] = useState<string | null>(null);
  const [editingBody, setEditingBody] = useState("");
  const [busy, setBusy] = useState(false);
  // The comment count shown on the page's header comes with the task, so a change refreshes it too.
  const refresh = () => invalidateKeys([commentsKey, workspaceKeys.taskDetail(workspaceId, task.key)]);

  async function attempt(work: () => Promise<void>, failure: string) {
    setBusy(true);
    try { await work(); } catch (error) { showToast("error", apiMessage(error, failure)); } finally { setBusy(false); }
  }

  async function add(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!body.trim()) return;
    await attempt(async () => {
      await addSharedTaskComment(accessToken, task.id, body.trim());
      setBody("");
      await refresh();
      showToast("success", "Comment added.");
    }, "The comment could not be added.");
  }

  async function save(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!editingId || !editingBody.trim()) return;
    await attempt(async () => {
      await updateSharedTaskComment(accessToken, editingId, editingBody.trim());
      setEditingId(null);
      await refresh();
      showToast("success", "Comment saved.");
    }, "The comment could not be saved.");
  }

  async function remove(comment: TaskComment) {
    if (!(await confirm({ action: "Delete", danger: true, description: "The comment is removed for everyone.", title: "Delete this comment?" }))) return;
    await attempt(async () => {
      await deleteSharedTaskComment(accessToken, comment.id);
      await refresh();
      showToast("success", "Comment deleted.");
    }, "The comment could not be deleted.");
  }

  async function changeWatch(mode: TaskWatchMode) {
    await attempt(async () => {
      await setSharedTaskWatch(accessToken, task.id, mode);
      await invalidateKeys([watchKey]);
      showToast("success", mode === "watching" ? `You are watching ${task.key}.` : mode === "muted" ? `${task.key} is muted.` : `${task.key} is back to the default.`);
    }, "That could not be changed.");
  }

  return (
    <section className="shared-record-panel shared-discussion-panel">
      <PanelHeading
        actions={<>
          {watch.mode === "watching"
            ? <Button busy={busy} onClick={() => void changeWatch("muted")} type="button" variant="secondary">Unwatch</Button>
            : <Button busy={busy} onClick={() => void changeWatch("watching")} type="button" variant="secondary">Watch</Button>}
          {watch.mode === "default" ? <Button busy={busy} onClick={() => void changeWatch("muted")} type="button" variant="secondary">Mute</Button> : null}
          {watch.mode === "muted" ? <Button busy={busy} onClick={() => void changeWatch("default")} type="button" variant="secondary">Back to default</Button> : null}
        </>}
        description={<>{comments.length} {comments.length === 1 ? "comment" : "comments"}</>}
        icon={MessageCircle}
        title="Discussion"
      />
      <p className="shared-muted-copy">{watchSummary(watch.mode)}</p>
      {comments.length ? (
        <div className="shared-comment-list">{comments.map((comment) => {
          const mine = comment.author?.id === userId;
          const name = comment.author?.display_name ?? "Someone who left";
          return (
            <article key={comment.id}>
              <div className="shared-comment-author">
                <span aria-hidden="true">{name.slice(0, 1).toUpperCase()}</span>
                <div>
                  <strong>{name}</strong>
                  <time dateTime={comment.created_at}>{formatTime(comment.created_at)}{comment.updated_at !== comment.created_at ? " · edited" : ""}</time>
                </div>
              </div>
              {editingId === comment.id ? (
                <form onSubmit={(event) => void save(event)}>
                  <Field hint={submitHint()} label="Edit comment" required><Textarea onChange={(event) => setEditingBody(event.target.value)} value={editingBody} /></Field>
                  <div>
                    <Button busy={busy} type="submit" variant="main">Save comment</Button>
                    <Button onClick={() => setEditingId(null)} type="button" variant="secondary">Cancel</Button>
                  </div>
                </form>
              ) : (
                <>
                  <p>{comment.body}</p>
                  {canWrite && (mine || canModerate) ? (
                    <div className="shared-comment-actions">
                      {mine ? <Button onClick={() => { setEditingId(comment.id); setEditingBody(comment.body); }} type="button" variant="secondary"><Pencil size={ICON_SIZE.sm} /> Edit</Button> : null}
                      <Button disabled={busy} onClick={() => void remove(comment)} type="button" variant="secondary"><Trash size={ICON_SIZE.sm} /> Delete</Button>
                    </div>
                  ) : null}
                </>
              )}
            </article>
          );
        })}</div>
      ) : commentsQuery.isLoading ? null : <EmptyState description="Ask a question, record a decision or mention a teammate with @." title="No discussion yet" />}
      {canWrite ? (
        <form className="shared-comment-form" onSubmit={(event) => void add(event)}>
          <Field hint={submitHint()} label="New comment" required>{(control) => <MentionTextarea accessToken={accessToken} id={control.id} onValueChange={setBody} placeholder="Add context, or type @ to mention a teammate…" required value={body} workspaceId={workspaceId} />}</Field>
          <Button busy={busy} type="submit" variant="main"><MessageCircle size={ICON_SIZE.md} /> Add comment</Button>
        </form>
      ) : null}
    </section>
  );
}
