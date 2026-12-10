import { describe, expect, it } from "vitest";
import { backupTime } from "../lib/backupName";

describe("backupTime", () => {
  it("reads the time out of a backup's name", () => {
    expect(backupTime("backup-20261210-101500")).toContain("2026");
  });

  it("shows a name it cannot read as it is", () => {
    expect(backupTime("backup-by-hand")).toBe("backup-by-hand");
  });
});
