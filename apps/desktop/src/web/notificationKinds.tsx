import { AtIcon as At, BellIcon as Bell, CheckSquareIcon as CheckSquare, ChatCircleIcon as ChatCircle, ClockIcon as Clock, KeyIcon as Key, MagnifyingGlassIcon as MagnifyingGlass, RobotIcon as Robot, SealCheckIcon as SealCheck, type Icon } from "@phosphor-icons/react";

/** The kind of line a notification or a piece of work is, so a reader can tell them apart before reading. */
export type NotificationKind = "task" | "due" | "review" | "approval" | "mention" | "comment" | "security" | "assistant" | "other";

const KIND_LABELS: Record<NotificationKind, string> = {
  task: "Task", due: "Due date", review: "Review", approval: "Approval", mention: "Mention", comment: "Comment", security: "Account", assistant: "CAIRN", other: "Notification",
};

const KIND_ICONS: Record<NotificationKind, Icon> = {
  task: CheckSquare, due: Clock, review: MagnifyingGlass, approval: SealCheck, mention: At, comment: ChatCircle, security: Key, assistant: Robot, other: Bell,
};

/** Maps the server's `notification_type` to a kind; a type this client does not know is a plain notification. */
export function notificationKind(type: string): NotificationKind {
  if (type === "task_due" || type === "task_overdue") return "due";
  if (type === "task_comment") return "comment";
  if (type.startsWith("task_")) return "task";
  if (type === "review_due") return "review";
  if (type.endsWith("_mention")) return "mention";
  if (type.includes("approval") || type.startsWith("memory_approv")) return "approval";
  if (type.startsWith("password_")) return "security";
  if (type.startsWith("cairn_")) return "assistant";
  return "other";
}

export function KindIcon({ kind, size }: { kind: NotificationKind; size: number }) {
  const Glyph = KIND_ICONS[kind];
  return <span aria-label={KIND_LABELS[kind]} className={`shared-notification-icon is-${kind}`} role="img" title={KIND_LABELS[kind]}><Glyph size={size} /></span>;
}

export function kindLabel(kind: NotificationKind): string { return KIND_LABELS[kind]; }
