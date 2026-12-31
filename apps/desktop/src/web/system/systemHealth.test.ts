import { describe, expect, it } from "vitest";
import type { SystemOverview } from "../../types";
import { systemHealth } from "./systemHealth";

const overview = {
  problems: [],
  clients: [],
  background: { paused: [] },
  traffic: { requests: 100, server_errors: 0 },
  storage: { disk_free_bytes: 1 << 30, database: { connections: 1, connection_limit: 8 } },
} as unknown as SystemOverview;

describe("systemHealth", () => {
  it("is healthy, with an idle front end while nobody has called", () => {
    const health = systemHealth(overview, false);
    expect([health.front.state, health.back.state, health.database.state]).toEqual(["idle", "ok", "ok"]);
  });

  it("puts a disk problem on the database and the rest on the back end", () => {
    const health = systemHealth({ ...overview, problems: ["The disk of the data folder has 1 MB left.", "The clock is wrong."] }, false);
    expect(health.database.reasons).toHaveLength(1);
    expect(health.back.reasons).toEqual(["The clock is wrong."]);
  });

  it("says the back end is down when a refresh got no answer", () => {
    expect(systemHealth(overview, true).back.state).toBe("down");
  });
});
