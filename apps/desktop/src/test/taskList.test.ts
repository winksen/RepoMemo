import { describe, expect, it } from "vitest";
import { taskListParams } from "../lib/sharedApi";

describe("the request for a page of tasks", () => {
  it("names only what is set, then the page", () => {
    const params = new URLSearchParams(taskListParams({ q: "release", status: "open,blocked", priority: "", assignee: "me", sort: "due" }, { limit: 24, offset: 48 }));
    expect([...params.keys()].sort()).toEqual(["assignee", "limit", "offset", "q", "sort", "status"]);
    expect(params.get("q")).toBe("release");
    expect(params.get("status")).toBe("open,blocked");
    expect(params.get("assignee")).toBe("me");
    expect(params.get("limit")).toBe("24");
    expect(params.get("offset")).toBe("48");
  });

  it("is only the page when nothing filters, so the first page of a large workspace is one small request", () => {
    expect(taskListParams({}, { limit: 24, offset: 0 })).toBe("limit=24&offset=0");
  });

  it("escapes the words typed in the search", () => {
    const params = new URLSearchParams(taskListParams({ q: "a&b=c d" }, { limit: 24, offset: 0 }));
    expect(params.get("q")).toBe("a&b=c d");
    expect(params.has("b")).toBe(false);
  });
});
