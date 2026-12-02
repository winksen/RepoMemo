import { describe, expect, it } from "vitest";
import { publicationWords } from "../web/settings/PublicationsPanel";

describe("a publication in words", () => {
  it("says a live page is live, with its version", () => {
    expect(publicationWords({ status: "published", original: "current", version: 2 })).toBe("Live. Version 2.");
  });
  it("says a withdrawn page is down, and a stale one is not served until published again", () => {
    expect(publicationWords({ status: "withdrawn", original: "current", version: 1 })).toContain("the page is down");
    expect(publicationWords({ status: "stale", original: "current", version: 1 })).toContain("not served until you publish again");
  });
  it("says when the original moved on, so the page is not mistaken for current", () => {
    expect(publicationWords({ status: "published", original: "original_changed", version: 1 })).toContain("republish to update");
    expect(publicationWords({ status: "published", original: "source_removed", version: 1 })).toContain("original was removed");
  });
});
