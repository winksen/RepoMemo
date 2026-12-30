import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../lib/sharedApi", () => ({
  SharedApiError: class SharedApiError extends Error { status = 0; },
  createSharedInvitation: vi.fn(),
  listSharedInvitations: vi.fn(),
  listSharedOrganizationMembers: vi.fn(),
  removeSharedOrganizationMember: vi.fn(),
  revokeSharedInvitation: vi.fn(),
  transferSharedOrganizationOwnership: vi.fn(),
  updateSharedOrganization: vi.fn(),
  upsertSharedOrganizationMember: vi.fn(),
}));
vi.mock("../components/ui/toast", () => ({ Toast: () => null, showToast: vi.fn() }));
vi.mock("../components/UserAvatar", () => ({ UserAvatar: () => null }));

import { listSharedInvitations, listSharedOrganizationMembers } from "../lib/sharedApi";
import { InviteMembers } from "../components/InviteMembers";
import { ConfirmProvider } from "../components/ui/confirm-dialog";
import { OrganizationAdministration } from "../web/Organization";
import type { Organization, OrganizationMember } from "../types";

const organization = { id: "o1", name: "Acme", role: "owner" } as Organization;
const owner = { role: "owner", user: { id: "u1", display_name: "Grace", email: "grace@example.com" } } as OrganizationMember;

beforeEach(() => { vi.clearAllMocks(); });
afterEach(() => { cleanup(); });

describe("organization administration on the shared pieces", () => {
  it("shows the loading state, then the owner as a badge, and labels the rename and member fields", async () => {
    vi.mocked(listSharedOrganizationMembers).mockResolvedValue([owner]);
    vi.mocked(listSharedInvitations).mockResolvedValue([]);
    render(<ConfirmProvider><OrganizationAdministration accessToken="t" onOrganizationUpdated={vi.fn()} organization={organization} /></ConfirmProvider>);
    fireEvent.click(screen.getByRole("button", { name: "Members" }));
    expect(screen.getByRole("status").textContent).toBe("Loading organization members…");
    const owned = await screen.findByText("Owner");
    expect(owned.className).toContain("rm-badge");
    // Adding a member is a dialog opened from the toolbar (V0.11.352).
    fireEvent.click(screen.getByRole("button", { name: "Add member" }));
    expect((screen.getByLabelText("Member email") as HTMLInputElement).required).toBe(true);
    expect(screen.getByLabelText("Organization role").closest(".rm-field")).not.toBeNull();
    fireEvent.click(screen.getByRole("button", { name: "Cancel" }));
    fireEvent.click(screen.getByRole("button", { name: "General" }));
    const name = screen.getByLabelText("Organization name") as HTMLInputElement;
    expect(name.required).toBe(true);
    expect(name.closest(".rm-field")).not.toBeNull();
  });

  it("keeps Save profile off until the name changes", async () => {
    vi.mocked(listSharedOrganizationMembers).mockResolvedValue([owner]);
    vi.mocked(listSharedInvitations).mockResolvedValue([]);
    render(<ConfirmProvider><OrganizationAdministration accessToken="t" onOrganizationUpdated={vi.fn()} organization={organization} /></ConfirmProvider>);
    expect((screen.getByRole("button", { name: "Save profile" }) as HTMLButtonElement).disabled).toBe(true);
    fireEvent.change(screen.getByLabelText("Organization name"), { target: { value: "Acme Engineering" } });
    expect((screen.getByRole("button", { name: "Save profile" }) as HTMLButtonElement).disabled).toBe(false);
  });
});

describe("switching organization while its members load", () => {
  it("never shows the members of the one before", async () => {
    let answerFirst: (members: OrganizationMember[]) => void = () => undefined;
    const linus = { role: "owner", user: { id: "u2", display_name: "Linus", email: "linus@example.com" } } as OrganizationMember;
    vi.mocked(listSharedOrganizationMembers).mockImplementation((_token, id) => id === "o1" ? new Promise((resolve) => { answerFirst = resolve; }) : Promise.resolve([linus]));
    vi.mocked(listSharedInvitations).mockResolvedValue([]);
    const page = (shown: Organization) => <ConfirmProvider><OrganizationAdministration accessToken="t" onOrganizationUpdated={vi.fn()} organization={shown} /></ConfirmProvider>;
    const { rerender } = render(page(organization));
    rerender(page({ ...organization, id: "o2", name: "Globex" }));
    fireEvent.click(screen.getByRole("button", { name: "Members" }));
    await screen.findByText("Linus");
    await act(async () => answerFirst([owner]));
    expect(screen.queryByText("Grace")).toBeNull();
    expect(screen.getByText("Linus")).toBeTruthy();
  });
});

describe("the invitation form on the shared pieces", () => {
  it("labels the address and the role and keeps the button off until there is an address", async () => {
    vi.mocked(listSharedInvitations).mockResolvedValue([]);
    render(<InviteMembers accessToken="t" roleOptions={[{ label: "Member", value: "member" }]} targetId="o1" targetLabel="organization" targetType="organization" />);
    const email = await screen.findByLabelText("Email to invite") as HTMLInputElement;
    expect(email.required).toBe(true);
    expect(email.closest(".rm-field")).not.toBeNull();
    expect(screen.getByLabelText("Role for the invited person").closest(".rm-field")).not.toBeNull();
    expect((screen.getByRole("button", { name: /Create invite link/ }) as HTMLButtonElement).disabled).toBe(true);
    fireEvent.change(email, { target: { value: "ada@example.com" } });
    expect((screen.getByRole("button", { name: /Create invite link/ }) as HTMLButtonElement).disabled).toBe(false);
  });
});
