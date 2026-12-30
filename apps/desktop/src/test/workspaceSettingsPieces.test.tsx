import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../lib/sharedApi", async (original) => ({
  ...(await original<typeof import("../lib/sharedApi")>()),
  getSharedAiPolicy: vi.fn(),
  saveSharedAiPolicy: vi.fn(),
  saveSharedWorkspaceAiProvider: vi.fn(),
  testSharedWorkspaceAiProvider: vi.fn(),
}));
vi.mock("../components/ui/toast", () => ({ Toast: () => null, showToast: vi.fn() }));

import { getSharedAiPolicy } from "../lib/sharedApi";
import { AiPolicySettings } from "../components/AiPolicySettings";
import { AiSettingsGroup } from "../components/AiSettingsGroup";

beforeEach(() => { vi.clearAllMocks(); });
afterEach(() => { cleanup(); });

describe("the AI policy on the shared pieces", () => {
  it("ties the role dropdown to its label", async () => {
    vi.mocked(getSharedAiPolicy).mockResolvedValue({ min_role: "member", requests_per_hour: 0 } as never);
    render(<AiPolicySettings accessToken="t" workspaceId="w1" />);
    const trigger = await screen.findByLabelText("AI features available to");
    expect(trigger.closest(".rm-field")).not.toBeNull();
    await waitFor(() => expect((trigger as HTMLButtonElement).disabled).toBe(false));
  });
});

it("keeps the AI settings together under one heading", () => {
  render(<AiSettingsGroup><p>a part</p></AiSettingsGroup>);
  const panel = screen.getByRole("heading", { name: /^AI and / }).closest("section");
  expect(panel?.className).toContain("shared-settings-panel");
  expect(panel?.textContent).toContain("a part");
});
