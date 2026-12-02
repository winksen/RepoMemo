import { describe, expect, it } from "vitest";
import { inboxPinLabel } from "../web/CairnPage";

describe("the pinned CAIRN inbox", () => {
  it("says how many proposals wait", () => {
    expect(inboxPinLabel(1, null)).toBe("CAIRN inbox: 1 proposal waits");
    expect(inboxPinLabel(3, null)).toBe("CAIRN inbox: 3 proposals wait");
  });
  it("names the workspace when the person has inboxes in several", () => {
    expect(inboxPinLabel(2, "Ops")).toBe("CAIRN inbox · Ops: 2 proposals wait");
  });
});
