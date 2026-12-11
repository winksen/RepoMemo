import { describe, expect, it } from "vitest";
import { groupGlossary } from "../web/workspace/GlossaryView";
import type { GlossaryTerm } from "../types";

const term = (name: string, state = "approved", definition = "", synonyms: string[] = []): GlossaryTerm => ({ id: name, term: name, synonyms, definition, evidence: [], state, approved_at: null, created_at: "", updated_at: "" });

describe("groupGlossary", () => {
  it("lists the approved terms by first letter from A to Z and the proposed ones apart", () => {
    const grouped = groupGlossary([term("zeta"), term("Alpha"), term("apex"), term("Maybe", "proposed")], "");
    expect(grouped.letters.map((group) => [group.letter, group.terms.map((entry) => entry.term)])).toEqual([["A", ["Alpha", "apex"]], ["Z", ["zeta"]]]);
    expect(grouped.proposed.map((entry) => entry.term)).toEqual(["Maybe"]);
  });

  it("searches names, synonyms and definitions", () => {
    const terms = [term("Cold tier", "approved", "Slow disks", ["archive"]), term("Hot tier", "approved", "Fast disks")];
    expect(groupGlossary(terms, "archive").letters.flatMap((group) => group.terms.map((entry) => entry.term))).toEqual(["Cold tier"]);
    expect(groupGlossary(terms, "FAST").letters.flatMap((group) => group.terms.map((entry) => entry.term))).toEqual(["Hot tier"]);
    expect(groupGlossary(terms, "nothing").letters).toEqual([]);
  });
});
