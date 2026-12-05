import { useSyncExternalStore } from "react";
import { accountKeys, queryClient, workspaceKeys } from "./queryClient";
import type { LiveEvent } from "../types";

/** Whether the account's event stream (V0.11.45) is open. While it is not, what it feeds is polled instead. */
let open = false;
const watchers = new Set<() => void>();

export function setAccountStreamOpen(next: boolean) {
  if (open === next) return;
  open = next;
  for (const watcher of [...watchers]) watcher();
}

export function useAccountStreamOpen(): boolean {
  return useSyncExternalStore((watcher) => {
    watchers.add(watcher);
    return () => { watchers.delete(watcher); };
  }, () => open);
}

/** The cached answers an event of the account's stream makes old. A `resync` may have missed anything. */
export function staleKeys(event: LiveEvent, userId: string): ReadonlyArray<readonly unknown[]> {
  const notices = [accountKeys.notifications(userId), accountKeys.myWork(userId)];
  if (event.type === "notification") return event.kind === "cairn_proposal" ? [...notices, workspaceKeys.cairnInbox, workspaceKeys.cairnChats] : notices;
  if (event.type === "run") return [workspaceKeys.cairnChats];
  if (event.type === "resync") return [...notices, workspaceKeys.cairnInbox, workspaceKeys.cairnChats];
  return [];
}

export function refreshFor(event: LiveEvent, userId: string) {
  for (const queryKey of staleKeys(event, userId)) void queryClient.invalidateQueries({ queryKey });
}
