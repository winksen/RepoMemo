import { describe, expect, it, vi } from "vitest";
import { runOptimistic } from "../lib/useOptimisticAction";

vi.mock("../components/ui/toast", () => ({ showToast: vi.fn() }));
import { showToast } from "../components/ui/toast";

describe("a quick change", () => {
  it("shows before the server answers and stays when it agrees", async () => {
    let value = "open";
    let answer: () => void = () => undefined;
    const sent = runOptimistic({ apply: () => { value = "done"; }, rollback: () => { value = "open"; }, send: () => new Promise<void>((resolve) => { answer = resolve; }), failure: "No." });
    expect(value).toBe("done");
    answer();
    expect((await sent).ok).toBe(true);
    expect(value).toBe("done");
  });

  it("rolls back and says why when the server refuses", async () => {
    let value = "open";
    const result = await runOptimistic({ apply: () => { value = "done"; }, rollback: () => { value = "open"; }, send: () => Promise.reject(new Error("Refused.")), failure: "No." });
    expect(result.ok).toBe(false);
    expect(value).toBe("open");
    expect(showToast).toHaveBeenCalledWith("error", expect.any(String));
  });
});
