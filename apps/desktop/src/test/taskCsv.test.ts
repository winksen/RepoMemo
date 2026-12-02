import { describe, expect, it } from "vitest";
import type { CsvImportReportView } from "../lib/sharedApi";
import { csvHeaders, mappingToSend, reportSummary } from "../web/TaskCsv";

describe("the columns of a file", () => {
  it("reads the header row, with quoted cells and a byte order mark", () => {
    expect(csvHeaders("﻿Summary,Owner email,Due\r\nA,b@example.com,2026-12-01")).toEqual(["Summary", "Owner email", "Due"]);
    expect(csvHeaders('"Title, long","say ""hi""",Status\nrow')).toEqual(["Title, long", 'say "hi"', "Status"]);
  });
  it("is empty for an empty file", () => {
    expect(csvHeaders("")).toEqual([]);
  });
});

describe("the mapping that is sent", () => {
  it("holds only the fields matched to a column", () => {
    expect(mappingToSend({ title: "Summary", assignee: "__none__", status: "" })).toEqual({ title: "Summary" });
  });
});

describe("the report in words", () => {
  const report = (over: Partial<CsvImportReportView>): CsvImportReportView => ({ dry_run: true, committed: false, rows: 10, valid: 7, invalid: 2, duplicates: 1, created: 0, mapping: {}, unknown_assignees: [], items: [], note: "", ...over });
  it("says what is fine and what is not before anything is written", () => {
    expect(reportSummary(report({}))).toBe("10 rows, 7 fine, 2 with problems, 1 already imported");
  });
  it("says how many tasks were made once it is imported", () => {
    expect(reportSummary(report({ dry_run: false, committed: true, created: 7, invalid: 0, duplicates: 0 }))).toBe("10 rows, 7 fine, 0 with problems, 7 tasks created");
  });
});
