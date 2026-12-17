import * as PopoverPrimitive from "@radix-ui/react-popover";
import { Bell } from "@phosphor-icons/react";
import { useState } from "react";
import { listSharedNotifications, markAllSharedNotificationsRead, markSharedNotificationRead } from "../lib/sharedApi";
import { useAccountStreamOpen } from "../lib/accountStream";
import { accountKeys } from "../lib/queryClient";
import { useServerState } from "../lib/useServerState";
import type { SharedNotification } from "../types";
import { formatRecentTime } from "../web/format";
import { Button } from "./ui/button";
import { ICON_SIZE } from "./ui/icon";
import { IconButton } from "./ui/icon-button";
import { showToast } from "./ui/toast";
import { KindIcon, kindLabel, notificationKind } from "../web/notificationKinds";
import { useOptimisticAction } from "../lib/useOptimisticAction";

const SHOWN = 8;

/**
 * The bell in the top bar: a dropdown with the latest notifications, not a page. A click opens what a notification points at and
 * marks it read; the full list is one link away. The number of unread ones shows on the bell and updates from the
 * account's event stream, or every minute while that is down.
 */
export function NotificationsMenu({ accessToken, onNavigate, userId }: { accessToken: string; onNavigate: (to: string) => void; userId: string }) {
  const [open, setOpen] = useState(false);
  const streaming = useAccountStreamOpen();
  const optimistic = useOptimisticAction();
  const [notifications, setNotifications] = useServerState<SharedNotification[]>({
    key: accountKeys.notifications(userId), fetch: () => listSharedNotifications(accessToken), initial: [], staleTime: 0, refetchInterval: streaming ? false : 60_000,
  });
  const unread = notifications.filter((notification) => !notification.read_at).length;

  /** Shows the named notices read, and unread again if the server refuses. */
  function readNotices(ids: string[]) {
    const mark = (readAt: string | null) => setNotifications((current) => current.map((entry) => ids.includes(entry.id) ? { ...entry, read_at: readAt } : entry));
    return { apply: () => mark(new Date().toISOString()), rollback: () => mark(null), cancel: [accountKeys.notifications(userId)] };
  }

  async function openNotification(notification: SharedNotification) {
    setOpen(false);
    // The link opens at once; the notice is shown read before the server answers.
    if (!notification.read_at) void optimistic({ ...readNotices([notification.id]), send: () => markSharedNotificationRead(accessToken, notification.id), failure: "The notification could not be marked read." });
    onNavigate(notification.href);
  }

  async function markAllRead() {
    const unreadIds = notifications.filter((entry) => !entry.read_at).map((entry) => entry.id);
    await optimistic({ ...readNotices(unreadIds), send: () => markAllSharedNotificationsRead(accessToken), failure: "The notifications could not be marked read." });
  }

  return (
    <PopoverPrimitive.Root onOpenChange={setOpen} open={open}>
      <PopoverPrimitive.Trigger asChild>
        <IconButton className="shared-notifications-link" label={unread ? `Notifications, ${unread} unread` : "Notifications"} size="sm">
          <Bell size={ICON_SIZE.md} weight={unread ? "fill" : "regular"} />
          {unread ? <span aria-hidden="true" className="shared-notifications-count">{unread > 9 ? "9+" : unread}</span> : null}
        </IconButton>
      </PopoverPrimitive.Trigger>
      <PopoverPrimitive.Portal>
        <PopoverPrimitive.Content align="end" aria-label="Notifications" className="shared-notifications-popover" collisionPadding={12} sideOffset={8}>
          <div className="shared-notifications-popover-head">
            <strong>Notifications</strong>
            <Button disabled={!unread} onClick={() => void markAllRead()} type="button" variant="secondary">Mark all read</Button>
          </div>
          {notifications.length
            ? <ul className="shared-notifications-popover-list">{notifications.slice(0, SHOWN).map((notification) => <li key={notification.id}>
              <button className={notification.read_at ? "shared-notifications-popover-item" : "shared-notifications-popover-item is-unread"} onClick={() => void openNotification(notification)} type="button">
                <KindIcon kind={notificationKind(notification.notification_type)} size={ICON_SIZE.lg} />
                <span><strong>{notification.read_at ? null : <span className="sr-only">Unread: </span>}{kindLabel(notificationKind(notification.notification_type))}</strong><small>{notification.body}</small><time dateTime={notification.created_at}>{formatRecentTime(notification.created_at)}</time></span>
              </button>
            </li>)}</ul>
            : <p className="shared-notifications-popover-empty">Nothing yet. Task assignments and mentions appear here.</p>}
          <Button className="shared-notifications-popover-all" onClick={() => { setOpen(false); onNavigate("/notifications"); }} type="button" variant="secondary">View all notifications</Button>
        </PopoverPrimitive.Content>
      </PopoverPrimitive.Portal>
    </PopoverPrimitive.Root>
  );
}
