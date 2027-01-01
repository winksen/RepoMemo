import { describe, expect, it } from "vitest";
import { linkedId, linkedLocation, listAt } from "../lib/folderTree";

describe("a linked folder's paths", () => {
  const files = [{ path: "a.md" }, { path: "x/b.md" }, { path: "x/y/c.md" }];

  it("lists the folders and files at a path", () => {
    expect(listAt(files, "")).toEqual({ folders: [{ name: "x", files: 2 }], files: [{ path: "a.md" }] });
    expect(listAt(files, "x")).toEqual({ folders: [{ name: "y", files: 1 }], files: [{ path: "x/b.md" }] });
    expect(listAt(files, "x/y")).toEqual({ folders: [], files: [{ path: "x/y/c.md" }] });
  });

  it("keeps a place inside a linked folder as one id", () => {
    expect(linkedLocation(linkedId("s1", "x/y"))).toEqual({ sourceId: "s1", path: "x/y" });
    expect(linkedLocation(linkedId("s1"))).toEqual({ sourceId: "s1", path: "" });
    expect(linkedLocation("f1")).toBeNull();
    expect(linkedLocation(null)).toBeNull();
  });
});
