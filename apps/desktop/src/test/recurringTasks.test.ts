import { describe, expect, it } from "vitest";
import { buildSchedule, recurringStatusWords, scheduleWords } from "../web/RecurringTasks";

describe("a schedule in words", () => {
  it("says daily, weekly on a weekday and monthly on a day", () => {
    expect(scheduleWords({ kind: "daily", interval: 1, start_date: "2026-12-07" })).toBe("Every day from 2026-12-07");
    expect(scheduleWords({ kind: "weekly", interval: 2, weekday: 0, start_date: "2026-12-07" })).toBe("Every 2 weeks on Monday from 2026-12-07");
    expect(scheduleWords({ kind: "monthly", interval: 1, day_of_month: 15, start_date: "2026-12-15" })).toBe("Every month on day 15 from 2026-12-15");
  });
});

describe("the schedule the form sends", () => {
  it("holds only the fields its kind uses", () => {
    const base = { interval: 1, weekday: 4, dayOfMonth: 9, startDate: "2026-12-07" };
    expect(buildSchedule({ ...base, kind: "daily" })).toEqual({ kind: "daily", interval: 1, weekday: null, day_of_month: null, start_date: "2026-12-07" });
    expect(buildSchedule({ ...base, kind: "weekly" })).toMatchObject({ weekday: 4, day_of_month: null });
    expect(buildSchedule({ ...base, kind: "monthly" })).toMatchObject({ weekday: null, day_of_month: 9 });
  });
});

describe("what a status means", () => {
  it("says a paused schedule makes nothing and a stopped one keeps its history", () => {
    expect(recurringStatusWords({ status: "active", occurrences_made: 3 })).toBe("Active (3 made so far)");
    expect(recurringStatusWords({ status: "paused", occurrences_made: 3 })).toContain("nothing is made until it is resumed");
    expect(recurringStatusWords({ status: "stopped", occurrences_made: 3 })).toContain("history is kept");
  });
});
