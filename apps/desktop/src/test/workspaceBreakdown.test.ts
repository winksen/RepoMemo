import { describe, expect, it } from "vitest";
import { breakdownRows } from "../web/workspace/OverviewCharts";

const item = (label: string, value: number) => ({ label, value });

describe("a workspace's breakdown", () => {
  it("gathers every part under 5% in Other, and keeps one of exactly 5% by name", () => {
    const rows = breakdownRows([item("Code", 90), item("Notes", 5), item("Image", 3), item("PDF", 2), item("None", 0)]);
    expect(rows.map((row) => [row.id, row.value])).toEqual([["Code", 90], ["Notes", 5], ["other", 5]]);
    expect(rows[2].members?.map((row) => row.id)).toEqual(["Image", "PDF"]);
  });
});
