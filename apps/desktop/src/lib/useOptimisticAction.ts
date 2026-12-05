import { type QueryClient, type QueryKey } from "@tanstack/react-query";
import { useCallback } from "react";
import { showToast } from "../components/ui/toast";
import { apiMessage } from "../web/format";
import { queryClient } from "./queryClient";

/**
 * A quick change shown before the server answers (V0.11.50): `apply` changes what is on screen, `send` asks the server,
 * and a refusal runs `rollback` and says why in a toast. `apply` and `rollback` change only the item concerned, so two
 * quick changes do not undo each other.
 */
export interface OptimisticChange<T> {
  apply: () => void;
  rollback: () => void;
  send: () => Promise<T>;
  /** Said when the server gives no reason of its own. */
  failure: string;
  /** Cached answers being fetched that could overwrite the change are cancelled first. */
  cancel?: readonly QueryKey[];
}

export type OptimisticResult<T> = { ok: true; value: T } | { ok: false };

export async function runOptimistic<T>(change: OptimisticChange<T>, client: QueryClient = queryClient): Promise<OptimisticResult<T>> {
  for (const queryKey of change.cancel ?? []) void client.cancelQueries({ queryKey });
  change.apply();
  try {
    return { ok: true, value: await change.send() };
  } catch (error) {
    change.rollback();
    // What was cancelled is asked for again.
    for (const queryKey of change.cancel ?? []) void client.invalidateQueries({ queryKey });
    showToast("error", apiMessage(error, change.failure));
    return { ok: false };
  }
}

export function useOptimisticAction() {
  return useCallback(<T,>(change: OptimisticChange<T>) => runOptimistic(change), []);
}
