import { SkeletonList } from "../components/ui/skeleton";
import { useEffect, useState } from "react";
import { Bell, CaretRight as ChevronRight } from "@phosphor-icons/react";
import { listSharedNotifications, markAllSharedNotificationsRead, markSharedNotificationRead } from "../lib/sharedApi";
import { type Organization, type SharedNotification, type SharedSession, type SharedWorkspace } from "../types";
import { Button } from "../components/ui/button";
import { OpenInAppLink } from "../components/OpenInAppLink";
import { PageHeader } from "../components/ui/page-header";
import { EmptyState } from "../components/ui/empty-state";
import { Pagination } from "../components/ui/pagination";
import { usePagedList } from "../lib/usePagedList";
import { Toast, showToast } from "../components/ui/toast";
import { accountKeys } from "../lib/queryClient";
import { useServerState } from "../lib/useServerState";
import { SharedLayout } from "../components/SharedLayout";
import { apiMessage, formatTime } from "./format";
import { navigate } from "./router";
import { OrganizationRail } from "./Organization";
import { ICON_SIZE } from "../components/ui/icon";
import { MyWorkPanel } from "../components/MyWorkPanel";
import { KindIcon, kindLabel, notificationKind } from "./notificationKinds";
import { useOptimisticAction } from "../lib/useOptimisticAction";

export function SharedNotifications({
  accessToken,
  apiAvailable,
  organizations,
  session,
  signOut,
  workspaces,
}: {
  accessToken: string;
  apiAvailable: boolean | null;
  organizations: Organization[];
  session: SharedSession;
  signOut: () => void;
  workspaces: SharedWorkspace[];
}) {
  const [notifications, setNotifications, notificationsQuery] = useServerState<SharedNotification[]>({
    key: accountKeys.notifications(session.user.id), fetch: () => listSharedNotifications(accessToken), initial: [], staleTime: 0,
  });
  const [error, setError] = useState<string | null>(null);
  const paging = usePagedList(notifications);
  const isLoading = notificationsQuery.isLoading;
  const [isMutating, setIsMutating] = useState(false);
  const optimistic = useOptimisticAction();
  useEffect(() => { if (notificationsQuery.error) setError(apiMessage(notificationsQuery.error)); }, [notificationsQuery.error]);

  /** Shows the named notices read, and unread again if the server refuses. */
  function readNotices(ids: string[]) {
    const mark = (readAt: string | null) => setNotifications((current) => current.map((entry) => ids.includes(entry.id) ? { ...entry, read_at: readAt } : entry));
    return { apply: () => mark(new Date().toISOString()), rollback: () => mark(null), cancel: [accountKeys.notifications(session.user.id)] };
  }

  async function openNotification(notification: SharedNotification) {
    setError(null);
    if (!notification.read_at) void optimistic({ ...readNotices([notification.id]), send: () => markSharedNotificationRead(accessToken, notification.id), failure: "The notification could not be marked read." });
    navigate(notification.href);
  }

  async function markAllRead() {
    setIsMutating(true); setError(null);
    const unreadIds = notifications.filter((entry) => !entry.read_at).map((entry) => entry.id);
    const result = await optimistic({ ...readNotices(unreadIds), send: () => markAllSharedNotificationsRead(accessToken), failure: "The notifications could not be marked read." });
    if (result.ok) showToast("success", "All notifications are marked read.");
    setIsMutating(false);
  }

  const unreadCount = notifications.filter((notification) => !notification.read_at).length;
  return <SharedLayout apiAvailable={apiAvailable} onNavigate={navigate} session={session} signOut={signOut} sidebar={<OrganizationRail organizations={organizations} workspaces={workspaces} />}>
    <section className="shared-page-content shared-notifications-page" aria-busy={isLoading}>
      <PageHeader actions={<Button disabled={isMutating || unreadCount === 0} onClick={() => void markAllRead()} type="button" variant="secondary">Mark all read</Button>} description={<>Your work, task assignments and direct evidence mentions appear here. Mention a teammate with their email, for example <code>@person@example.com</code>.</>} title="Notifications" />
      <Toast kind="error" message={error} />
      <MyWorkPanel accessToken={accessToken} userId={session.user.id} />
      <section className="shared-notification-list" aria-label="Notifications">{isLoading && !notifications.length ? <SkeletonList label="Loading notifications" rows={5} /> : notifications.length ? paging.rows.map((notification) => <article className={notification.read_at ? "" : "is-unread"} key={notification.id}><Button onClick={() => void openNotification(notification)} type="button" variant="secondary"><KindIcon kind={notificationKind(notification.notification_type)} size={ICON_SIZE.md} /><span><strong>{notification.read_at ? null : <span className="sr-only">Unread: </span>}{kindLabel(notificationKind(notification.notification_type))}</strong><small>{notification.body}</small><time dateTime={notification.created_at}>{formatTime(notification.created_at)}</time></span><ChevronRight size={ICON_SIZE.md} /></Button><OpenInAppLink className="shared-open-in-app" label="Open in the app" path={notification.href} /></article>) : <EmptyState description="Assignments and evidence mentions will appear here when your team needs your attention." icon={<Bell size={25} />} title="No notifications" />}</section>
      <Pagination {...paging.props} />
    </section>
  </SharedLayout>;
}
