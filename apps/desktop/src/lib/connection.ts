import { useSyncExternalStore } from "react";

/**
 * What has gone wrong with the connection while the app is in use (V0.14.227): no network, a server that does not answer, or a
 * session that has ended. A first load has screens of its own.
 */
export type ConnectionProblem = "offline" | "server" | "session" | null;

let problem: "server" | "session" | null = null;
const watchers = new Set<() => void>();
const tell = () => { for (const watcher of [...watchers]) watcher(); };

/** The server stopped or started answering. An ended session stays ended. */
export function reportServer(down: boolean) {
  if (problem === "session") return;
  problem = down ? "server" : null;
  tell();
}

/** Says so on screen; `false` when nothing is there to say it, so the caller goes to sign-in instead. */
export function reportSessionEnded(): boolean {
  if (!watchers.size) return false;
  problem = "session";
  tell();
  return true;
}

/** A server on this same computer answers with or without a network. */
const local = () => ["localhost", "127.0.0.1"].includes(window.location.hostname);

function subscribe(watcher: () => void) {
  watchers.add(watcher);
  window.addEventListener("online", watcher);
  window.addEventListener("offline", watcher);
  return () => {
    watchers.delete(watcher);
    window.removeEventListener("online", watcher);
    window.removeEventListener("offline", watcher);
    if (!watchers.size) problem = null;
  };
}

const read = (): ConnectionProblem => problem === "session" || navigator.onLine || local() ? problem : "offline";

export function useConnectionProblem(): ConnectionProblem {
  return useSyncExternalStore(subscribe, read);
}
