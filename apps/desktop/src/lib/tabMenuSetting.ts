import { useSyncExternalStore } from "react";

/** Whether this browser draws a tab's sections as a menu on the tab rather than in a row under it: off unless turned on in the
 *  account menu. shortcut: a switch to compare the two, to be removed with the one that loses. */
const KEY = "repomemo.tab-menus";
const watchers = new Set<() => void>();

const read = () => window.localStorage.getItem(KEY) === "on";

export function setTabMenusShown(shown: boolean) {
  window.localStorage.setItem(KEY, shown ? "on" : "off");
  for (const watcher of [...watchers]) watcher();
}

function subscribe(watcher: () => void) {
  watchers.add(watcher);
  return () => { watchers.delete(watcher); };
}

export function useTabMenusShown(): boolean {
  return useSyncExternalStore(subscribe, read);
}
