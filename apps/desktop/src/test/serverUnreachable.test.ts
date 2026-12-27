import { afterEach, describe, expect, it, vi } from "vitest";
import { queryClient } from "../lib/queryClient";
import { getSharedHealth } from "../lib/sharedApi";

afterEach(() => { vi.useRealTimers(); vi.restoreAllMocks(); });

describe("a server that does not answer", () => {
  it("is named in words", async () => {
    vi.useFakeTimers();
    const fetch = vi.spyOn(globalThis, "fetch").mockRejectedValue(new TypeError("Failed to fetch"));
    await expect(getSharedHealth()).rejects.toMatchObject({ status: 0, code: "unreachable", message: "Can't reach the RepoMemo server. It may be restarting; this page keeps trying." });
    fetch.mockResolvedValue(new Response("{}", { status: 200 }));
    await vi.advanceTimersByTimeAsync(3_000);
  });

  it("is asked again until it answers, and then everything is read again", async () => {
    vi.useFakeTimers();
    const fetch = vi.spyOn(globalThis, "fetch").mockRejectedValue(new TypeError("Failed to fetch"));
    const reread = vi.spyOn(queryClient, "invalidateQueries").mockResolvedValue();
    await expect(getSharedHealth()).rejects.toBeTruthy();
    await vi.advanceTimersByTimeAsync(3_000);
    expect(reread).not.toHaveBeenCalled();
    fetch.mockResolvedValue(new Response("{}", { status: 200 }));
    await vi.advanceTimersByTimeAsync(3_000);
    expect(reread).toHaveBeenCalledOnce();
  });
});
