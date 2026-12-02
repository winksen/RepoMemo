import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { ToastViewport, clearToasts, dismissToast, showToast } from "../components/ui/toast";

const api = vi.hoisted(() => ({
  listSharedTrash: vi.fn(),
  restoreSharedTrashItem: vi.fn(),
}));

vi.mock("../lib/sharedApi", () => ({
  ...api,
  SharedApiError: class SharedApiError extends Error {},
}));

import { restoreLastTrashed, undoTrash } from "../lib/undo";

beforeEach(() => {
  api.listSharedTrash.mockReset();
  api.restoreSharedTrashItem.mockReset();
});
afterEach(() => {
  act(() => clearToasts());
  cleanup();
  vi.useRealTimers();
});

describe("a toast with an action", () => {
  it("shows its button, runs it once and closes", async () => {
    const run = vi.fn();
    render(<ToastViewport />);
    let id = 0;
    act(() => { id = showToast("success", "Report.md deleted.", { label: "Undo", run }); });
    const button = screen.getByRole("button", { name: "Undo" });
    expect(screen.getByRole("status").textContent).toContain("Undo is available");
    fireEvent.click(button);
    await waitFor(() => expect(run).toHaveBeenCalledOnce());
    expect(screen.queryByRole("button", { name: "Undo" })).toBeNull();
    act(() => dismissToast(id));
  });

  it("stays longer than one without an action", () => {
    vi.useFakeTimers();
    render(<ToastViewport />);
    act(() => { showToast("success", "Plain."); showToast("success", "With undo.", { label: "Undo", run: () => undefined }); });
    act(() => { vi.advanceTimersByTime(5000); });
    expect(screen.queryByText("Plain.")).toBeNull();
    expect(screen.getByText(/With undo\./)).toBeTruthy();
    act(() => { vi.advanceTimersByTime(4000); });
    expect(screen.queryByText(/With undo\./)).toBeNull();
  });

  it("is not merged with an identical one, so each Undo undoes its own change", () => {
    render(<ToastViewport />);
    act(() => {
      showToast("success", "Moved.", { label: "Undo", run: () => undefined });
      showToast("success", "Moved.", { label: "Undo", run: () => undefined });
    });
    expect(screen.getAllByRole("button", { name: "Undo" })).toHaveLength(2);
  });

  it("leaves a toast without an action as it was: no button, and an identical one is refreshed, not repeated", () => {
    render(<ToastViewport />);
    act(() => { showToast("success", "Saved."); showToast("success", "Saved."); });
    expect(screen.getAllByText("Saved.")).toHaveLength(1);
    expect(screen.queryByRole("button", { name: "Undo" })).toBeNull();
  });
});

describe("undoing a move to the trash", () => {
  const trashed = (id: string, kind: string, title: string, deleted_at: string) => ({ id, kind, title, deleted_at, expires_at: "2027-01-01T00:00:00Z", deleted_by: null });

  it("restores the newest item of that kind and title through the restore route", async () => {
    api.listSharedTrash.mockResolvedValue([
      trashed("old", "artifact", "Plan.md", "2026-11-01T10:00:00Z"),
      trashed("card", "memory_card", "Plan.md", "2026-12-02T10:00:00Z"),
      trashed("new", "artifact", "Plan.md", "2026-12-02T09:00:00Z"),
    ]);
    api.restoreSharedTrashItem.mockResolvedValue({ kind: "artifact", item_id: "a1", title: "Plan.md", skipped_citations: 0, widened_citations: 0 });
    await restoreLastTrashed("token", "w1", "artifact", "Plan.md");
    expect(api.restoreSharedTrashItem).toHaveBeenCalledWith("token", "w1", "new");
  });

  it("says so when the item is no longer in the trash", async () => {
    api.listSharedTrash.mockResolvedValue([]);
    await expect(restoreLastTrashed("token", "w1", "artifact", "Plan.md")).rejects.toThrow("It is no longer in the trash.");
  });

  it("is the Undo of a deletion toast: pressing it restores the file and says it is back", async () => {
    api.listSharedTrash.mockResolvedValue([trashed("t1", "artifact", "Plan.md", "2026-12-02T09:00:00Z")]);
    api.restoreSharedTrashItem.mockResolvedValue({ kind: "artifact", item_id: "a1", title: "Plan.md", skipped_citations: 0, widened_citations: 0 });
    render(<ToastViewport />);
    act(() => { showToast("success", "Evidence deleted.", undoTrash("token", "w1", "artifact", "Plan.md")); });
    fireEvent.click(screen.getByRole("button", { name: "Undo" }));
    await waitFor(() => expect(api.restoreSharedTrashItem).toHaveBeenCalledWith("token", "w1", "t1"));
    await waitFor(() => expect(screen.getByText('"Plan.md" is back.')).toBeTruthy());
  });
});
