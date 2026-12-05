import { describe, expect, it } from "vitest";
import { isTimed, routineSchedule } from "../components/RoutinesPanel";

describe("a routine's schedule", () => {
  it("runs daily, weekly on a weekday or monthly on a day, with only that kind's fields", () => {
    expect(routineSchedule("daily", 3, 9, "2026-12-05")).toEqual({ kind: "daily", interval: 1, weekday: null, day_of_month: null, start_date: "2026-12-05" });
    expect(routineSchedule("weekly", 3, 9, "2026-12-05")).toMatchObject({ kind: "weekly", weekday: 3, day_of_month: null });
    expect(routineSchedule("monthly", 3, 9, "2026-12-05")).toMatchObject({ kind: "monthly", weekday: null, day_of_month: 9 });
  });
  it("knows an event routine is not on the calendar", () => {
    expect(isTimed("daily")).toBe(true);
    expect(isTimed("files_indexed")).toBe(false);
    expect(routineSchedule("files_indexed", 0, 1, "2026-12-05").kind).toBe("weekly");
  });
});
