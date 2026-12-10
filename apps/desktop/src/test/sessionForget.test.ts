import { describe, expect, it, vi } from "vitest";
import { avatarCache } from "../lib/api/avatarCache";
import { forgetSession, latestToken, refreshedTokens } from "../lib/api/core";

describe("ending a session", () => {
  it("lets go of the pictures and of the renewed tokens", async () => {
    const revoke = vi.fn();
    URL.revokeObjectURL = revoke;
    avatarCache.set("u1", Promise.resolve("blob:one"));
    avatarCache.set("u2", Promise.resolve(null));
    refreshedTokens.set("old", "new");

    forgetSession();
    await Promise.resolve();

    expect(avatarCache.size).toBe(0);
    expect(revoke).toHaveBeenCalledWith("blob:one");
    expect(latestToken("old")).toBe("old");
  });
});
