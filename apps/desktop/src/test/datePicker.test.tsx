// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { DatePicker } from "../components/ui/date-picker";

beforeEach(() => { vi.useFakeTimers({ toFake: ["Date"] }); vi.setSystemTime(new Date("2026-03-15T12:00:00Z")); });
afterEach(() => { cleanup(); vi.useRealTimers(); });

const day = (name: string) => screen.getByRole("button", { name }) as HTMLButtonElement;

describe("DatePicker", () => {
  it("moves by keyboard, stays inside its limits and gives the day chosen", () => {
    const chosen = vi.fn();
    render(<DatePicker max="2026-03-31" min="2026-01-31" onValueChange={chosen} value="2026-03-31" />);
    fireEvent.click(screen.getByRole("button", { name: /Mar 31, 2026/ }));
    fireEvent.keyDown(day("March 31, 2026"), { key: "PageUp" });
    expect(document.activeElement).toBe(day("February 28, 2026"));
    fireEvent.keyDown(day("February 28, 2026"), { key: "PageUp" });
    expect(document.activeElement).toBe(day("January 31, 2026"));
    expect(day("January 30, 2026").disabled).toBe(true);
    fireEvent.click(day("January 31, 2026"));
    expect(chosen).toHaveBeenCalledWith("2026-01-31");
  });

  it("can be cleared", () => {
    const chosen = vi.fn();
    render(<DatePicker onValueChange={chosen} value="2026-03-02" />);
    fireEvent.click(screen.getByRole("button", { name: /Mar 2, 2026/ }));
    fireEvent.click(day("Clear"));
    expect(chosen).toHaveBeenCalledWith("");
  });
});
