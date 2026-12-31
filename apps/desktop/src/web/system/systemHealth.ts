import type { SystemOverview } from "../../types";

export type PartKey = "front" | "back" | "database";
export type PartState = "ok" | "warn" | "down" | "idle";

export interface PartHealth {
  state: PartState;
  /** Why it is not healthy, a sentence each. */
  reasons: string[];
}

/** Under this a disk is full, as the server's own "Needs attention" has it. */
const FULL_BELOW_BYTES = 16 * 1024 * 1024;

/**
 * How the three parts of the server are doing, read from the overview. `unreachable` is a refresh that failed: the figures
 * shown are old, so nothing but the back end can be judged.
 */
export function systemHealth(overview: SystemOverview, unreachable: boolean): Record<PartKey, PartHealth> {
  if (unreachable) {
    const unknown: PartHealth = { state: "idle", reasons: ["Not known while the server does not answer."] };
    return { front: unknown, back: { state: "down", reasons: ["The last refresh got no answer."] }, database: unknown };
  }
  const { storage, traffic, background, clients, problems } = overview;
  const serverProblems = problems.filter((problem) => !/disk/i.test(problem));
  const backReasons = [
    ...serverProblems,
    ...(background.paused.length ? [`Paused: ${background.paused.join(", ")}.`] : []),
    ...(traffic.requests && traffic.server_errors / traffic.requests > 0.01 ? ["More than 1% of requests ended in a server error."] : []),
  ];
  const databaseReasons = problems.filter((problem) => /disk/i.test(problem));
  if (storage.database.connections >= storage.database.connection_limit) databaseReasons.push("Every database connection is in use.");
  const full = storage.disk_free_bytes != null && storage.disk_free_bytes < FULL_BELOW_BYTES;
  return {
    front: clients.length ? { state: "ok", reasons: [] } : { state: "idle", reasons: ["No client seen in the last 24 hours."] },
    back: { state: backReasons.length ? "warn" : "ok", reasons: backReasons },
    database: { state: full ? "down" : databaseReasons.length ? "warn" : "ok", reasons: databaseReasons },
  };
}
