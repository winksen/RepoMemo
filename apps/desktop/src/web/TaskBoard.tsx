import { useEffect, useRef, useState } from "react";
import { Dropdown } from "../components/ui/dropdown";
import { EmptyState } from "../components/ui/empty-state";
import { showToast } from "../components/ui/toast";
import { invalidateKeys, queryClient, workspaceInvalidation, workspaceKeys } from "../lib/queryClient";
import { getSharedTaskBoard, moveSharedTask, type TaskBoardView, type TaskListFilters } from "../lib/sharedApi";
import { useServerState } from "../lib/useServerState";
import { apiMessage } from "./format";
import { LabelChip } from "./TaskLabels";
import { navigate, taskPath } from "./router";

/** The board with a card moved to another column: the same filtered work, the card in exactly one place. */
export function moveCard(board: TaskBoardView, taskId: string, toStateId: string): TaskBoardView {
  const from = board.columns.find((column) => column.tasks.some((task) => task.id === taskId));
  const to = board.columns.find((column) => column.state.id === toStateId);
  const card = from?.tasks.find((task) => task.id === taskId);
  if (!from || !to || !card || from === to) return board;
  return {
    ...board,
    columns: board.columns.map((column) => {
      if (column === from) return { ...column, tasks: column.tasks.filter((task) => task.id !== taskId), total: column.total - 1 };
      if (column === to) return { ...column, tasks: [{ ...card, state_id: to.state.id, state_name: to.state.name, status: to.state.category }, ...column.tasks], total: column.total + 1 };
      return column;
    }),
  };
}

/** What a refused move says, in words: the task changed under the person, or they may not edit it. */
export function moveRefusal(error: unknown, title: string): string {
  const status = (error as { status?: number } | null)?.status;
  if (status === 409) return `“${title}” was changed by someone else, so it was not moved. It is back where it was, as it now is.`;
  if (status === 403) return `You may not move “${title}”: it was put back.`;
  return `${apiMessage(error, "The move failed.")} “${title}” was put back.`;
}

/**
 * The Board view of the Tasks tab (V0.11.15): one column for each workflow state over the same filtered work as the list. A card moves
 * by dragging it or from its *Move to* menu, which works from the keyboard and keeps focus on the card. The move shows at once; a
 * refusal puts the card back and says why.
 */
export function TaskBoard({ accessToken, canWrite, filters, workspaceId }: { accessToken: string; canWrite: boolean; filters: TaskListFilters; workspaceId: string }) {
  const key = [...workspaceKeys.tasks(workspaceId), "board", filters] as const;
  const [board, , query] = useServerState<TaskBoardView>({ key, fetch: () => getSharedTaskBoard(accessToken, workspaceId, filters), initial: { columns: [], total: 0 }, keepPrevious: true });
  const [dragging, setDragging] = useState<string | null>(null);
  const focusAfter = useRef<string | null>(null);
  useEffect(() => {
    if (!focusAfter.current) return;
    const control = document.querySelector<HTMLElement>(`[data-task-move="${focusAfter.current}"]`);
    focusAfter.current = null;
    control?.focus();
  }, [board]);

  async function move(taskId: string, toStateId: string) {
    const current = queryClient.getQueryData<TaskBoardView>([...key]) ?? board;
    const card = current.columns.flatMap((column) => column.tasks).find((task) => task.id === taskId);
    if (!card || card.state_id === toStateId) return;
    focusAfter.current = taskId;
    queryClient.setQueryData<TaskBoardView>([...key], moveCard(current, taskId, toStateId));
    try {
      await moveSharedTask(accessToken, taskId, toStateId, card.version);
      await invalidateKeys([...workspaceInvalidation.tasks(workspaceId), ...workspaceInvalidation.metrics(workspaceId)]);
    } catch (error) {
      focusAfter.current = taskId;
      queryClient.setQueryData<TaskBoardView>([...key], current);
      showToast("error", moveRefusal(error, card.title));
      await invalidateKeys([...workspaceInvalidation.tasks(workspaceId)]);
    }
  }

  if (!board.columns.length) return query.isLoading ? null : <EmptyState title="No board yet" />;
  const options = board.columns.map((column) => ({ label: column.state.name, value: column.state.id }));
  return (
    <div aria-label="Task board" className="shared-task-board" role="list" tabIndex={0}>
      {board.columns.map((column) => (
        <section
          aria-label={`${column.state.name}, ${column.total} tasks`}
          className="shared-task-column"
          key={column.state.id}
          onDragOver={(event) => { if (canWrite && dragging) event.preventDefault(); }}
          onDrop={(event) => { event.preventDefault(); if (dragging) void move(dragging, column.state.id); setDragging(null); }}
          role="listitem"
        >
          <div className="shared-task-column-heading"><h3>{column.state.name}</h3><span>{column.total}</span></div>
          <div className="shared-task-column-list">
            {column.tasks.map((task) => (
              <article
                className={`shared-task-card priority-${task.priority}`}
                draggable={canWrite}
                key={task.id}
                onDragEnd={() => setDragging(null)}
                onDragStart={() => setDragging(task.id)}
              >
                <div className="shared-task-card-heading"><span>{task.key} · {task.priority}</span></div>
                <h4><a className="shared-task-link" href={taskPath(workspaceId, task.key)} onClick={(event) => { if (event.button === 0 && !event.metaKey && !event.ctrlKey && !event.shiftKey) { event.preventDefault(); navigate(taskPath(workspaceId, task.key)); } }}>{task.title}</a></h4>
                <div className="shared-task-context">
                  <span>{task.assignee?.display_name ?? "Unassigned"}</span>
                  {task.labels.map((label) => <LabelChip key={label.id} label={label} />)}
                  {task.open_blocker_count > 0 ? <span>Blocked by {task.open_blocker_count}</span> : null}
                </div>
                {canWrite ? <Dropdown aria-label={`Move ${task.key} to`} data-task-move={task.id} onValueChange={(value) => void move(task.id, value)} options={options} value={column.state.id} /> : null}
              </article>
            ))}
            {column.tasks.length === 0 ? <p className="shared-muted-copy">No tasks here.</p> : null}
            {column.next_offset !== null ? <p className="shared-muted-copy">{column.total - column.tasks.length} more: see them in the list.</p> : null}
          </div>
        </section>
      ))}
    </div>
  );
}
