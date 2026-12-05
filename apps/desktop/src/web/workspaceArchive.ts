import type { Workspace } from "../types";

/** When the workspace was archived, or `null` while it is in use. An archived workspace is kept whole and read-only. */
export function archivedAt(workspace: Workspace): string | null {
  const value = (workspace.settings as { archived_at?: unknown } | null)?.archived_at;
  return typeof value === "string" ? value : null;
}
