import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { clearSharedSession, currentAccessToken, loginSharedUser, refreshSharedSession } from "../lib/sharedApi";

const tokens = { access_token: "access-9", refresh_token: "refresh-9", token_type: "Bearer", expires_in: 900, user: { id: "u1", email: "a@example.com", display_name: "Ada" } };
const everythingStored = () => [window.localStorage, window.sessionStorage].flatMap((storage) => Object.keys(storage).map((key) => `${key}=${storage.getItem(key)}`)).join("\n");

beforeEach(() => {
  window.localStorage.clear();
  window.sessionStorage.clear();
});
afterEach(() => {
  clearSharedSession();
  vi.restoreAllMocks();
});

describe("the access token of the web app", () => {
  it("is kept in memory: nothing of it is written to browser storage", async () => {
    vi.spyOn(globalThis, "fetch").mockResolvedValue(new Response(JSON.stringify(tokens), { status: 200, headers: { "Content-Type": "application/json" } }));
    await loginSharedUser({ email: "a@example.com", password: "x" });
    expect(currentAccessToken()).toBe("access-9");
    expect(everythingStored()).not.toContain("access-9");
    expect(everythingStored()).not.toContain("refresh-9");
  });

  it("is renewed from the cookie after a reload that left only the sign-in marker", async () => {
    window.localStorage.setItem("repomemo.shared.session", "1");
    const fetchMock = vi.spyOn(globalThis, "fetch").mockResolvedValue(new Response(JSON.stringify(tokens), { status: 200, headers: { "Content-Type": "application/json" } }));
    expect(await refreshSharedSession()).toBe("access-9");
    expect(fetchMock).toHaveBeenCalledOnce();
    expect(currentAccessToken()).toBe("access-9");
  });
});
