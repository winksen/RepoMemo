import { renderHook, act } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { setThemeChoice, useResolvedTheme, useThemeChoice } from "../lib/theme";

/** A system setting the test can flip. */
function system(dark: boolean) {
  const listeners = new Set<() => void>();
  const media = { matches: dark, addEventListener: (_: string, listener: () => void) => listeners.add(listener), removeEventListener: (_: string, listener: () => void) => listeners.delete(listener) };
  window.matchMedia = vi.fn(() => media as unknown as MediaQueryList);
  return (next: boolean) => { media.matches = next; for (const listener of listeners) listener(); };
}

afterEach(() => {
  window.localStorage.clear();
  document.cookie = "repomemo.theme=; path=/; max-age=0";
});

describe("theme", () => {
  it("follows the system as it changes until a choice is made, and keeps the choice", () => {
    const flip = system(false);
    const { result } = renderHook(() => ({ choice: useThemeChoice(), theme: useResolvedTheme() }));
    expect(result.current).toEqual({ choice: "system", theme: "light" });
    act(() => flip(true));
    expect(result.current.theme).toBe("dark");
    expect(document.documentElement.dataset.theme).toBe("dark");
    act(() => setThemeChoice("light"));
    act(() => flip(true));
    expect(result.current).toEqual({ choice: "light", theme: "light" });
  });
});
