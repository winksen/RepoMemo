import { afterEach, describe, expect, it, vi } from "vitest";
import { getSharedHealth } from "../lib/sharedApi";

afterEach(() => { vi.restoreAllMocks(); });

describe("a server that does not answer", () => {
  it("is named in words", async () => {
    vi.spyOn(globalThis, "fetch").mockRejectedValue(new TypeError("Failed to fetch"));
    await expect(getSharedHealth()).rejects.toMatchObject({ status: 0, code: "unreachable", message: "Can't reach the RepoMemo server. It may be restarting." });
  });
});
