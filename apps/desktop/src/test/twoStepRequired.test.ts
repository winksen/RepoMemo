import { describe, expect, it } from "vitest";
import { reminderWords } from "../components/TwoStepReminder";

const NOW = Date.parse("2026-12-05T10:00:00Z");

describe("the reminder to set up two-step sign-in", () => {
  it("says how many days are left", () => {
    expect(reminderWords({ enabled: false, deadline: "2026-12-12T10:00:00Z" }, NOW)).toContain("within 7 days");
    expect(reminderWords({ enabled: false, deadline: "2026-12-05T12:00:00Z" }, NOW)).toContain("within 1 day.");
  });
  it("says nothing once it is set up, not required, or overdue (the gate takes over)", () => {
    expect(reminderWords({ enabled: true, deadline: "2026-12-12T10:00:00Z" }, NOW)).toBeNull();
    expect(reminderWords({ enabled: false, deadline: null }, NOW)).toBeNull();
    expect(reminderWords({ enabled: false, deadline: "2026-12-01T10:00:00Z" }, NOW)).toBeNull();
  });
});
