import { useSyncExternalStore } from "react";

/** Whether this browser draws breadcrumbs (V0.14.208): off unless turned on in the account menu. */
const KEY = "repomemo.breadcrumbs";
const watchers = new Set<() => void>();

const read = () => window.localStorage.getItem(KEY) === "on";

export function setBreadcrumbsShown(shown: boolean) {
  window.localStorage.setItem(KEY, shown ? "on" : "off");
  for (const watcher of [...watchers]) watcher();
}

function subscribe(watcher: () => void) {
  watchers.add(watcher);
  return () => { watchers.delete(watcher); };
}

export function useBreadcrumbsShown(): boolean {
  return useSyncExternalStore(subscribe, read);
}
