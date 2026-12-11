import { describe, expect, it } from "vitest";
import { DECISION_TEMPLATE, decisionDocument } from "../web/workspace/WriteDecision";

describe("decisionDocument", () => {
  it("makes a proposed decision with its title and the sections written", () => {
    const text = decisionDocument("  Use Postgres ", `${DECISION_TEMPLATE}`, "2026-03-01");
    expect(text.startsWith("---\ntype: decision\nstatus: proposed\ndate: 2026-03-01\n---\n\n# Use Postgres\n")).toBe(true);
    for (const heading of ["## Context", "## Decision", "## Consequences", "## Alternatives"]) expect(text).toContain(heading);
  });

  it("leaves no placeholder prose in the template: only headings", () => {
    expect(DECISION_TEMPLATE.split("\n").filter((line) => line.trim() && !line.startsWith("## "))).toEqual([]);
  });
});
