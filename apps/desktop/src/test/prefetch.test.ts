import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { firstQuery, INTENT_MS, watchIntent } from "../lib/prefetch";
import { workspaceKeys } from "../lib/queryClient";
import { parseRoute } from "../web/router";

describe("prefetch on intent", () => {
  beforeEach(() => { vi.useFakeTimers(); });
  afterEach(() => { vi.useRealTimers(); document.body.innerHTML = ""; });

  it("asks for what the page reads first, and nothing for a heavy one", () => {
    expect(firstQuery(parseRoute("/spaces/w1/tasks/T-1"), "t")?.queryKey).toEqual(workspaceKeys.taskDetail("w1", "T-1"));
    expect(firstQuery(parseRoute("/spaces/w1/map"), "t")).toBeNull();
  });

  it("runs after a rest, not on a pass and not on touch", () => {
    document.body.innerHTML = '<button data-prefetch="/spaces/w1/memory"><span>Memory</span></button><p>else</p>';
    const asked = vi.fn();
    const stop = watchIntent(asked);
    const span = document.querySelector("span")!;
    const point = (type: string, target: Element, pointerType: string) => target.dispatchEvent(Object.assign(new MouseEvent(type, { bubbles: true }), { pointerType }));

    point("pointerover", span, "mouse");
    point("pointerout", span, "mouse");
    vi.advanceTimersByTime(INTENT_MS);
    expect(asked).not.toHaveBeenCalled();

    point("pointerover", span, "touch");
    vi.advanceTimersByTime(INTENT_MS);
    expect(asked).not.toHaveBeenCalled();

    point("pointerover", span, "mouse");
    vi.advanceTimersByTime(INTENT_MS);
    expect(asked).toHaveBeenCalledWith("/spaces/w1/memory");
    stop();
  });
});
