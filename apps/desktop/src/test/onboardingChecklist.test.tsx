import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../lib/sharedApi", () => ({ getSharedOnboarding: vi.fn(), setSharedOnboardingDismissed: vi.fn() }));
vi.mock("../components/ui/toast", () => ({ showToast: vi.fn() }));
vi.mock("../lib/liveEvents", () => ({ useLiveRefresh: vi.fn() }));

import { getSharedOnboarding, setSharedOnboardingDismissed } from "../lib/sharedApi";
import { OnboardingChecklist } from "../components/OnboardingChecklist";
import type { WorkspaceOnboarding } from "../types";

const onboarding = (overrides: Partial<WorkspaceOnboarding> = {}): WorkspaceOnboarding => ({
  steps: [
    { id: "add_evidence", title: "Add your first piece of evidence", detail: "Upload a file.", done: true },
    { id: "searchable", title: "Make it searchable", detail: "1 of 1 indexed.", done: true },
    { id: "cited_memory", title: "Save a memory card that cites it", detail: "Keep a conclusion.", done: false },
    { id: "invite", title: "Bring in a teammate", detail: "Optional.", done: false },
  ],
  done_count: 2,
  total_count: 4,
  dismissed: false,
  template_name: "General",
  ...overrides,
});

describe("OnboardingChecklist", () => {
  beforeEach(() => vi.clearAllMocks());
  afterEach(cleanup);

  const open = async () => fireEvent.click(await screen.findByRole("button", { name: /Getting started \(2 of 4\)/ }));

  it("is a button with the progress, and opens the steps taken from the workspace rather than from clicks", async () => {
    vi.mocked(getSharedOnboarding).mockResolvedValue(onboarding());
    render(<OnboardingChecklist accessToken="t" workspaceId="w1" />);
    expect(screen.queryByText("Save a memory card that cites it")).toBeNull();
    await open();
    expect(await screen.findByText("Save a memory card that cites it")).toBeTruthy();
    expect(screen.getByText("2 of 4 done")).toBeTruthy();
    expect(screen.getAllByText("Done")).toHaveLength(2);
    expect(screen.getAllByText("To do")).toHaveLength(2);
  });

  it("can be hidden before every step is done, and says so once all are done", async () => {
    vi.mocked(getSharedOnboarding).mockResolvedValue(onboarding());
    render(<OnboardingChecklist accessToken="t" workspaceId="w1" />);
    await open();
    await screen.findByText("Make it searchable");
    // Any time (V0.11.398).
    expect(screen.getByRole("button", { name: "Hide the checklist" })).toBeTruthy();
    cleanup();
    vi.mocked(getSharedOnboarding).mockResolvedValue(onboarding({ done_count: 4, steps: onboarding().steps.map((step) => ({ ...step, done: true })) }));
    vi.mocked(setSharedOnboardingDismissed).mockResolvedValue(undefined);
    render(<OnboardingChecklist accessToken="t" workspaceId="w1" />);
    fireEvent.click(await screen.findByRole("button", { name: /Getting started \(4 of 4\)/ }));
    fireEvent.click(await screen.findByRole("button", { name: "Hide, all done" }));
    await waitFor(() => expect(setSharedOnboardingDismissed).toHaveBeenCalledWith("t", "w1", true));
    await waitFor(() => expect(screen.queryByRole("button", { name: /Getting started/ })).toBeNull());
  });

  it("stays out of the way once finished and dismissed", async () => {
    vi.mocked(getSharedOnboarding).mockResolvedValue(onboarding({ dismissed: true, done_count: 4, steps: onboarding().steps.map((step) => ({ ...step, done: true })) }));
    const { container } = render(<OnboardingChecklist accessToken="t" workspaceId="w1" />);
    await waitFor(() => expect(getSharedOnboarding).toHaveBeenCalled());
    expect(container.textContent).toBe("");
  });
});
