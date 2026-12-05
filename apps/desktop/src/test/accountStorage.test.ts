import { beforeEach, describe, expect, it } from "vitest";
import { forgetAccount, keepForAccount, readAccount, writeAccount } from "../lib/accountStorage";

beforeEach(() => {
  forgetAccount();
  window.localStorage.clear();
});

describe("what the browser keeps for an account", () => {
  it("is read only by the account that wrote it", () => {
    keepForAccount("ada");
    writeAccount("console-history", "[\"users list\"]");
    keepForAccount("grace");
    expect(readAccount("console-history")).toBeNull();
    keepForAccount("ada");
    expect(readAccount("console-history")).toBe("[\"users list\"]");
  });

  it("is gone after sign-out", () => {
    keepForAccount("ada");
    writeAccount("last-chat.w1", "c1");
    forgetAccount();
    keepForAccount("ada");
    expect(readAccount("last-chat.w1")).toBeNull();
    expect(Object.keys(window.localStorage)).toEqual([]);
  });

  it("keeps nothing when nobody is signed in", () => {
    writeAccount("last-chat.w1", "c1");
    expect(window.localStorage.length).toBe(0);
  });

  it("removes the old entries that named no account, at the first sign-in", () => {
    window.localStorage.setItem("repomemo.system.console-history", "x");
    window.localStorage.setItem("repomemo.assistant.last-chat.w1", "c1");
    window.localStorage.setItem("repomemo.cairn.workspace", "w1");
    window.localStorage.setItem("repomemo.theme", "dark");
    keepForAccount("ada");
    expect(Object.keys(window.localStorage)).toEqual(["repomemo.theme"]);
  });
});
