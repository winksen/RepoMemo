import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { QueryClientProvider } from "@tanstack/react-query";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { queryClient } from "../lib/queryClient";
import type { TaskComment } from "../lib/sharedApi";
import { TaskDiscussion, watchSummary } from "../web/TaskDiscussion";

const api = vi.hoisted(() => ({
  addSharedTaskComment: vi.fn(),
  deleteSharedTaskComment: vi.fn(),
  getSharedTaskWatch: vi.fn(),
  listSharedTaskComments: vi.fn(),
  setSharedTaskWatch: vi.fn(),
  updateSharedTaskComment: vi.fn(),
  listSharedMentionSuggestions: vi.fn(),
}));

vi.mock("../lib/sharedApi", async (original) => ({ ...(await original<typeof import("../lib/sharedApi")>()), ...api }));
vi.mock("../components/ui/confirm-dialog", () => ({ useConfirm: () => () => Promise.resolve(true) }));

const person = (id: string, name: string) => ({ id, email: `${id}@example.com`, display_name: name });
const comment = (id: string, authorId: string, body: string): TaskComment => ({
  id, task_id: "t1", workspace_id: "w1", author: person(authorId, authorId === "me" ? "Ada" : "Grace"), body, created_at: "2026-12-02T10:00:00Z", updated_at: "2026-12-02T10:00:00Z",
});

function renderDiscussion(over: { canModerate?: boolean; canWrite?: boolean } = {}) {
  return render(
    <QueryClientProvider client={queryClient}>
      <TaskDiscussion accessToken="token" canModerate={over.canModerate ?? false} canWrite={over.canWrite ?? true} task={{ id: "t1", key: "T-12" }} userId="me" workspaceId="w1" />
    </QueryClientProvider>,
  );
}

beforeEach(() => {
  queryClient.clear();
  for (const mock of Object.values(api)) mock.mockReset();
  api.listSharedTaskComments.mockResolvedValue([comment("c1", "me", "My note"), comment("c2", "other", "Their note")]);
  api.getSharedTaskWatch.mockResolvedValue({ mode: "default" });
  api.listSharedMentionSuggestions.mockResolvedValue([]);
});
afterEach(() => { cleanup(); });

describe("what Watch means", () => {
  it("is said in words for each mode", () => {
    expect(watchSummary("watching")).toContain("every new comment");
    expect(watchSummary("muted")).toContain("mentioned");
    expect(watchSummary("default")).toContain("created it or were given it");
  });
});

describe("the discussion of a task", () => {
  it("lets a member edit their own comment but not another's, and offers Delete only where it is allowed", async () => {
    renderDiscussion();
    await screen.findByText("My note");
    expect(screen.getAllByRole("button", { name: /Edit/ })).toHaveLength(1);
    expect(screen.getAllByRole("button", { name: /Delete/ })).toHaveLength(1);
  });

  it("lets an administrator delete anyone's comment", async () => {
    renderDiscussion({ canModerate: true });
    await screen.findByText("Their note");
    expect(screen.getAllByRole("button", { name: /Delete/ })).toHaveLength(2);
    expect(screen.getAllByRole("button", { name: /Edit/ })).toHaveLength(1);
  });

  it("shows a viewer the comments and no form", async () => {
    renderDiscussion({ canWrite: false });
    await screen.findByText("My note");
    expect(screen.queryByRole("button", { name: /Add comment/ })).toBeNull();
    expect(screen.queryByRole("button", { name: /Delete/ })).toBeNull();
  });

  it("sends a new comment to the task's comment route", async () => {
    api.addSharedTaskComment.mockResolvedValue(comment("c3", "me", "Hello @Grace"));
    renderDiscussion();
    await screen.findByText("My note");
    fireEvent.change(screen.getByLabelText(/New comment/), { target: { value: "Hello @Grace" } });
    fireEvent.click(screen.getByRole("button", { name: /Add comment/ }));
    await waitFor(() => expect(api.addSharedTaskComment).toHaveBeenCalledWith("token", "t1", "Hello @Grace"));
  });

  it("Watch follows the task, and Unwatch mutes it", async () => {
    api.setSharedTaskWatch.mockResolvedValue({ mode: "watching" });
    renderDiscussion();
    await screen.findByText("My note");
    fireEvent.click(screen.getByRole("button", { name: "Watch" }));
    await waitFor(() => expect(api.setSharedTaskWatch).toHaveBeenCalledWith("token", "t1", "watching"));
    api.getSharedTaskWatch.mockResolvedValue({ mode: "watching" });
    api.setSharedTaskWatch.mockResolvedValue({ mode: "muted" });
    const unwatch = await screen.findByRole("button", { name: "Unwatch" });
    fireEvent.click(unwatch);
    await waitFor(() => expect(api.setSharedTaskWatch).toHaveBeenLastCalledWith("token", "t1", "muted"));
  });
});
