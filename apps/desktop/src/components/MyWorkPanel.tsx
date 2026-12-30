import { useEffect } from "react";
import { CaretRightIcon as ChevronRight, ListChecksIcon as Checklist } from "@phosphor-icons/react";
import { getSharedMyWork } from "../lib/sharedApi";
import { accountKeys } from "../lib/queryClient";
import { useAccountStreamOpen } from "../lib/accountStream";
import { useServerState } from "../lib/useServerState";
import type { MyWork } from "../types";
import { Button } from "./ui/button";
import { PanelHeading } from "./ui/panel-heading";
import { ICON_SIZE } from "./ui/icon";
import { apiMessage, formatTaskDueDate } from "../web/format";
import { KindIcon } from "../web/notificationKinds";
import { t } from "../lib/messages";
import { showToast } from "./ui/toast";
import { navigate } from "../web/router";

const EMPTY: MyWork = { tasks: [], reviews: [], mentions: [], overdue_task_count: 0, total_count: 0 };

/**
 * What waits for the signed-in person across the workspaces they can open (V0.6.2), shown on the Notifications page: assigned
 * tasks and files they own that need review, each with the icon of its kind. Unread mentions are not repeated here, since the
 * notification list below shows them. The server filters by current access, so work in a workspace the person lost is neither
 * shown nor counted. Nothing is drawn when nothing waits: the page says "Nothing new" itself.
 */
export function MyWorkPanel({ accessToken, userId }: { accessToken: string; userId: string }) {
  const streaming = useAccountStreamOpen();
  const [work, , query] = useServerState<MyWork>({
    key: accountKeys.myWork(userId), fetch: () => getSharedMyWork(accessToken), initial: EMPTY, staleTime: 0, refetchInterval: streaming ? false : 60_000,
  });
  // A failed read is said, not shown as an empty list: "nothing is waiting" would be a claim the page cannot back up.
  useEffect(() => { if (query.isError) showToast("error", apiMessage(query.error, t("myWork.readFailed"))); }, [query.isError, query.error]);
  const waiting = work.tasks.length + work.reviews.length;
  if (query.isLoading || waiting === 0) return null;
  return (
    <section aria-labelledby="my-work-heading" className="rm-my-work">
      <PanelHeading description={work.overdue_task_count ? t("myWork.waitingOverdue", { total: waiting, overdue: work.overdue_task_count }) : t("myWork.waiting", { total: waiting })} icon={Checklist} id="my-work-heading" title={t("myWork.title")} />
      <div className="shared-notification-list rm-my-work-list">
        {work.tasks.map((task) => <article key={`task-${task.id}`}><Button className="rm-my-work-item" onClick={() => navigate(`/spaces/${encodeURIComponent(task.workspace_id)}/tasks`)} type="button" variant="secondary"><KindIcon kind={task.due_at && Date.parse(task.due_at) < Date.now() ? "due" : "task"} size={ICON_SIZE.md} /><span><strong>{task.title}</strong><small>{task.due_at ? t("myWork.taskDue", { priority: task.priority, due: formatTaskDueDate(task.due_at) }) : t("myWork.task", { priority: task.priority })}</small></span><ChevronRight size={ICON_SIZE.md} /></Button></article>)}
        {work.reviews.map((review) => <article key={`review-${review.artifact_id}`}><Button className="rm-my-work-item" onClick={() => navigate(`/spaces/${encodeURIComponent(review.workspace_id)}/review`)} type="button" variant="secondary"><KindIcon kind="review" size={ICON_SIZE.md} /><span><strong>{review.title}</strong><small>{review.reason ? t("myWork.reviewReason", { workspace: review.workspace_name, reason: review.reason }) : t("myWork.review", { workspace: review.workspace_name })}</small></span><ChevronRight size={ICON_SIZE.md} /></Button></article>)}
      </div>
    </section>
  );
}
