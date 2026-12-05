import { act, fireEvent, render, screen } from "@testing-library/react";
import { useRef } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { jumpLabel, useFollowThread } from "../components/useFollowThread";

function Thread({ messages }: { messages: number }) {
  const thread = useRef<HTMLDivElement>(null);
  const end = useRef<HTMLDivElement>(null);
  const follow = useFollowThread(thread, end, messages, "chat", false);
  return <div data-testid="thread" ref={thread}>{follow.away ? <button onClick={follow.jump} type="button">{jumpLabel(follow.unseen)}</button> : null}<div data-testid="end" ref={end} /></div>;
}

describe("following a thread", () => {
  afterEach(() => { vi.restoreAllMocks(); });

  it("stops following when the reader scrolls up and offers the latest", () => {
    const scroll = vi.fn();
    Element.prototype.scrollIntoView = scroll;
    const view = render(<Thread messages={2} />);
    const box = screen.getByTestId("thread");
    vi.spyOn(screen.getByTestId("end"), "getBoundingClientRect").mockReturnValue({ top: 900 } as DOMRect);
    vi.spyOn(box, "getBoundingClientRect").mockReturnValue({ bottom: 400 } as DOMRect);
    act(() => { fireEvent.scroll(box); });
    scroll.mockClear();
    view.rerender(<Thread messages={3} />);
    expect(scroll).not.toHaveBeenCalled();
    expect(screen.getByRole("button").textContent).toBe("Jump to latest (1 new)");
    act(() => { fireEvent.click(screen.getByRole("button")); });
    expect(scroll).toHaveBeenCalled();
    expect(screen.queryByRole("button")).toBeNull();
  });
});
