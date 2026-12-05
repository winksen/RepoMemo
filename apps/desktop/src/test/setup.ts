import { afterEach, vi } from "vitest";
import { queryClient } from "../lib/queryClient";

// jsdom has no layout observers or scrolling. Components still call these
// browser APIs while tests assert their visible content and behavior.
class TestResizeObserver implements ResizeObserver {
  observe() {}
  unobserve() {}
  disconnect() {}
}

vi.stubGlobal("ResizeObserver", TestResizeObserver);
Element.prototype.scrollIntoView = vi.fn();

// Server state lives in one cache (`useServerState`): each test starts with it empty, and a refused request is not retried,
// so that a test sees the refusal at once.
queryClient.setDefaultOptions({ queries: { ...queryClient.getDefaultOptions().queries, retry: false } });
afterEach(() => queryClient.clear());
