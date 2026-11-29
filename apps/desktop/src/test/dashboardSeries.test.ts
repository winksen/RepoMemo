import { describe, expect, it } from "vitest";
import { changeSincePrevious, evidenceSeries, niceScale, PERIOD } from "../web/dashboardSeries";
import type { DashboardWorkspaceFigures } from "../lib/sharedApi";

const NOW = Date.UTC(2026, 10, 29, 15, 0, 0);
const figures = (days: Array<[string, number, number?]>): DashboardWorkspaceFigures => ({
  workspace_id: "w", artifact_count: 0, active_task_count: 0, memory_card_count: 0, artifact_bytes: 0, template: null,
  evidence_by_day: days.map(([day, count, bytes]) => ({ day, count, bytes: bytes ?? 0 })),
});

describe("the evidence trend of the dashboard", () => {
  it("lines up the last 30 days and the 30 before, with zero for a day nothing was stored", () => {
    const series = evidenceSeries([figures([["2026-11-29", 4], ["2026-11-01", 1], ["2026-10-30", 2], ["2026-10-31", 5]])], NOW);
    expect(series.days).toHaveLength(PERIOD);
    expect(series.days[PERIOD - 1]).toBe("2026-11-29");
    expect(series.days[0]).toBe("2026-10-31");
    expect(series.current[PERIOD - 1]).toBe(4);
    expect(series.current[0]).toBe(5);
    expect(series.previous[PERIOD - 1]).toBe(2);
    expect(series.currentTotal).toBe(10);
    expect(series.previousTotal).toBe(2);
  });

  it("adds the workspaces together and ignores a day outside the two periods", () => {
    const series = evidenceSeries([figures([["2026-11-29", 1]]), figures([["2026-11-29", 2], ["2026-01-01", 9]])], NOW);
    expect(series.current[PERIOD - 1]).toBe(3);
    expect(series.currentTotal + series.previousTotal).toBe(3);
  });

  it("adds up the bytes instead of the files when asked", () => {
    const series = evidenceSeries([figures([["2026-11-29", 2, 4096]]), figures([["2026-11-29", 1, 1024]])], NOW, "bytes");
    expect(series.current[PERIOD - 1]).toBe(5120);
    expect(series.currentTotal).toBe(5120);
  });

  it("says the change in whole percent, and nothing when there was nothing before", () => {
    expect(changeSincePrevious({ currentTotal: 15, previousTotal: 10 })).toBe(50);
    expect(changeSincePrevious({ currentTotal: 5, previousTotal: 10 })).toBe(-50);
    expect(changeSincePrevious({ currentTotal: 5, previousTotal: 0 })).toBeNull();
  });

  it("rounds the top of the axis to a clean number", () => {
    expect(niceScale(0).top).toBeGreaterThan(0);
    expect(niceScale(7)).toEqual({ top: 10, ticks: [0, 5, 10] });
    expect(niceScale(46)).toEqual({ top: 60, ticks: [0, 20, 40, 60] });
    expect(niceScale(1000).top).toBe(1000);
  });
});
