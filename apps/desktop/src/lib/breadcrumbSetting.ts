import { useSyncExternalStore } from "react";
import { flushSync } from "react-dom";

/** Whether this browser draws breadcrumbs (V0.14.208): off unless turned on in the account menu. */
const KEY = "repomemo.breadcrumbs";
const watchers = new Set<() => void>();

const read = () => window.localStorage.getItem(KEY) === "on";

export function setBreadcrumbsShown(shown: boolean) {
  window.localStorage.setItem(KEY, shown ? "on" : "off");
  const redraw = () => { for (const watcher of [...watchers]) watcher(); };
  // The top bar moves from one layout to the other (V0.14.212); where the browser cannot, or motion is unwanted, it just changes.
  if (!document.startViewTransition || window.matchMedia?.("(prefers-reduced-motion: reduce)").matches) redraw();
  else document.startViewTransition(() => flushSync(redraw));
}

function subscribe(watcher: () => void) {
  watchers.add(watcher);
  return () => { watchers.delete(watcher); };
}

export function useBreadcrumbsShown(): boolean {
  return useSyncExternalStore(subscribe, read);
}
