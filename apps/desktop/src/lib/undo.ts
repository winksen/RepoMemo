import { showToast, type ToastAction } from "../components/ui/toast";
import { invalidateKeys, workspaceInvalidation } from "./queryClient";
import { SharedApiError, listSharedTrash, restoreSharedTrashItem } from "./sharedApi";
import type { TrashRestoreResult } from "../types";

/**
 * Puts back what was just moved to the trash (V0.11.5): the newest trash item of that kind with that title. A delete answers with
 * nothing, so the trash list is how its item is found; the newest match is the one that was just deleted.
 */
export async function restoreLastTrashed(
  accessToken: string,
  workspaceId: string,
  kind: "artifact" | "memory_card",
  title: string,
): Promise<TrashRestoreResult> {
  const items = await listSharedTrash(accessToken, workspaceId);
  const item = items
    .filter((entry) => entry.kind === kind && entry.title === title)
    .sort((a, b) => Date.parse(b.deleted_at) - Date.parse(a.deleted_at))[0];
  if (!item) throw new Error("It is no longer in the trash.");
  return restoreSharedTrashItem(accessToken, workspaceId, item.id);
}

/** What an Undo that failed says: the server's reason when it gave one. */
export function undoFailure(error: unknown): string {
  const reason = error instanceof SharedApiError || error instanceof Error ? error.message : "";
  return reason ? `That could not be undone. ${reason}` : "That could not be undone.";
}

/** The Undo of a toast that says a file or a memory card was deleted: it puts the item back and refreshes what shows it. */
export function undoTrash(accessToken: string, workspaceId: string, kind: "artifact" | "memory_card", title: string): ToastAction {
  return {
    label: "Undo",
    run: async () => {
      try {
        await restoreLastTrashed(accessToken, workspaceId, kind, title);
        await invalidateKeys([...workspaceInvalidation.ledger(workspaceId), ...workspaceInvalidation.memory(workspaceId), ...workspaceInvalidation.metrics(workspaceId)]);
        showToast("success", `"${title}" is back.`);
      } catch (error) {
        showToast("error", undoFailure(error));
      }
    },
  };
}
