import { act, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { readAddressValue, useAddressFlag, useAddressState } from "../lib/useAddressState";

beforeEach(() => { window.history.replaceState(null, "", "/system/users"); });
afterEach(() => { window.history.replaceState(null, "", "/"); });

describe("useAddressState", () => {
  it("starts from the address and writes changes back, dropping a value equal to the fallback", () => {
    window.history.replaceState(null, "", "/system/users?q=ada");
    const { result } = renderHook(() => useAddressState("q", ""));
    expect(result.current[0]).toBe("ada");
    act(() => result.current[1]("grace"));
    expect(window.location.search).toBe("?q=grace");
    act(() => result.current[1](""));
    expect(window.location.search).toBe("");
    expect(window.location.pathname).toBe("/system/users");
  });

  it("keeps the other parameters of the address", () => {
    window.history.replaceState(null, "", "/system/users?section=x");
    const { result } = renderHook(() => useAddressState("sort", "name"));
    act(() => result.current[1]("joined"));
    expect(readAddressValue("section", "")).toBe("x");
    expect(readAddressValue("sort", "name")).toBe("joined");
  });

  it("holds a flag as 1", () => {
    const { result } = renderHook(() => useAddressFlag("identity", false));
    act(() => result.current[1](true));
    expect(window.location.search).toBe("?identity=1");
    expect(result.current[0]).toBe(true);
  });
});
