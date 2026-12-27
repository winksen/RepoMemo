import { describe, expect, it } from "vitest";
import type { DashboardWorkspaceFigures } from "../lib/sharedApi";
import { rankedTypes, sumBreakdowns } from "../web/DashboardDetails";

const figures = (notes: number, overdue: number) => ({ breakdown: { files_by_type: { note: notes }, files_by_review: {}, tasks_by_priority: {}, overdue_tasks: overdue, blocked_tasks: 0, done_tasks: 0 } }) as unknown as DashboardWorkspaceFigures;

describe("dashboard details", () => {
  it("adds up the workspaces, passing over one without a breakdown", () => {
    const total = sumBreakdowns([figures(2, 1), {} as DashboardWorkspaceFigures, figures(3, 4)]);
    expect([total.files_by_type.note, total.overdue_tasks]).toEqual([5, 5]);
  });

  it("ranks the types and counts the small ones together", () => {
    const rows = rankedTypes({ note: 1, markdown_doc: 9, code_file: 8, file: 7, image: 6, issue: 5, pr: 4 });
    expect(rows.map((row) => row.label).slice(0, 2)).toEqual(["Markdown", "Code"]);
    expect(rows[rows.length - 1]).toEqual({ label: "Other", value: 1 });
  });
});
