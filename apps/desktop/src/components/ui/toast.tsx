import { useEffect, useSyncExternalStore } from "react";
import { WarningCircleIcon as IconAlertCircle, WarningIcon as IconAlertTriangle, CheckCircleIcon as IconCircleCheck, InfoIcon as IconInfoCircle, XIcon as IconX } from "@phosphor-icons/react";
import { ICON_SIZE } from "./icon";

export type ToastKind = "error" | "success" | "warning" | "info";

/** The one thing a toast can offer to do, for example "Undo" after a deletion (V0.11.5). */
export interface ToastAction {
  label: string;
  /** Runs when the button is pressed; the toast closes first. A failure should be reported by the action itself. */
  run: () => void | Promise<void>;
}

interface ToastItem {
  action?: ToastAction;
  id: number;
  kind: ToastKind;
  message: string;
}

const DISMISS_MS: Record<ToastKind, number> = { error: 7000, success: 4500, warning: 6000, info: 4500 };
/** A toast with an action stays longer: there is something to decide. */
const ACTION_MS = 8000;
const dismissAfter = (item: { action?: ToastAction; kind: ToastKind }) => (item.action ? ACTION_MS : DISMISS_MS[item.kind]);

let toasts: ToastItem[] = [];
let nextId = 1;
const listeners = new Set<() => void>();
const timers = new Map<number, number>();

function emit() {
  toasts = [...toasts];
  listeners.forEach((listener) => listener());
}

function startTimer(id: number, delay: number) {
  window.clearTimeout(timers.get(id));
  timers.set(id, window.setTimeout(() => dismissToast(id), delay));
}

export function dismissToast(id: number) {
  window.clearTimeout(timers.get(id));
  timers.delete(id);
  toasts = toasts.filter((item) => item.id !== id);
  emit();
}

/** Closes every toast at once. */
export function clearToasts() {
  for (const id of [...timers.keys()]) window.clearTimeout(timers.get(id));
  timers.clear();
  toasts = [];
  emit();
}

/** A server error's message ends with `Reference <id>.` (V0.11.6): the id of the request, which System › Logs can find. */
const REFERENCE = /Reference ([A-Za-z0-9._-]{1,64})\.$/;

/** The request reference a message ends with, if it has one. */
export function referenceIn(message: string): string | null {
  return REFERENCE.exec(message)?.[1] ?? null;
}

/**
 * Shows a toast, with at most one action (V0.11.5). An identical visible toast is refreshed instead of duplicated; a toast with an
 * action is never merged with another, so each Undo undoes its own change.
 */
export function showToast(kind: ToastKind, message: string, given?: ToastAction): number {
  // An error that carries a request reference offers to copy it.
  const reference = kind === "error" && !given ? referenceIn(message) : null;
  const action = given ?? (reference ? copyReference(reference) : undefined);
  const existing = action ? undefined : toasts.find((item) => item.kind === kind && item.message === message && !item.action);
  if (existing) {
    startTimer(existing.id, dismissAfter(existing));
    return existing.id;
  }
  const id = nextId++;
  toasts = [...toasts, { action, id, kind, message }].slice(-4);
  emit();
  startTimer(id, dismissAfter({ action, kind }));
  return id;
}

/** How long an action toast stays (milliseconds); what an Undo may still stop lasts as long. */
export const TOAST_ACTION_MS = ACTION_MS;

function copyReference(reference: string): ToastAction {
  return {
    label: "Copy reference",
    run: async () => {
      try {
        await navigator.clipboard.writeText(reference);
        showToast("info", "Reference copied.");
      } catch {
        showToast("warning", `Copy is not available here. The reference is ${reference}.`);
      }
    },
  };
}

function runAction(item: ToastItem) {
  dismissToast(item.id);
  void Promise.resolve().then(() => item.action?.run());
}

function subscribe(listener: () => void) {
  listeners.add(listener);
  return () => { listeners.delete(listener); };
}

/** Declarative bridge: shows a toast whenever `message` becomes a non-empty value. */
export function Toast({ kind, message }: { kind: ToastKind; message: string | null | undefined }) {
  useEffect(() => {
    if (message) showToast(kind, message);
  }, [kind, message]);
  return null;
}

const ICONS = { error: IconAlertCircle, success: IconCircleCheck, warning: IconAlertTriangle, info: IconInfoCircle } as const;

/** Mount once near the app root. Renders the bottom-right toast stack. */
export function ToastViewport() {
  const items = useSyncExternalStore(subscribe, () => toasts);
  return (
    <div aria-label="Notifications" className="rm-toast-viewport" role="region">
      {items.map((item) => {
        const Icon = ICONS[item.kind];
        return (
          <div
            className={`rm-toast rm-toast-${item.kind}${item.action ? " rm-toast-with-action" : ""}`}
            key={item.id}
            onBlur={() => startTimer(item.id, 2500)}
            onFocus={() => window.clearTimeout(timers.get(item.id))}
            onKeyDown={(event) => { if (event.key === "Escape") dismissToast(item.id); }}
            onMouseEnter={() => window.clearTimeout(timers.get(item.id))}
            onMouseLeave={() => startTimer(item.id, 2500)}
            role={item.kind === "error" ? "alert" : "status"}
          >
            <Icon className="rm-toast-icon" size={ICON_SIZE.lg} />
            <p>{item.message}{item.action ? <span className="sr-only">. {item.action.label} is available.</span> : null}</p>
            {item.action ? <button className="rm-toast-action" onClick={() => runAction(item)} type="button">{item.action.label}</button> : null}
            <button aria-label="Dismiss notification" className="rm-toast-close" onClick={() => dismissToast(item.id)} type="button"><IconX size={ICON_SIZE.sm} /></button>
          </div>
        );
      })}
    </div>
  );
}
