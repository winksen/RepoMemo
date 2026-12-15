import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { QueryClientProvider } from "@tanstack/react-query";
import { afterEach, beforeEach, expect, it, vi } from "vitest";

vi.mock("../lib/sharedApi", async (original) => ({
  ...(await original<typeof import("../lib/sharedApi")>()),
  getSharedCairnBrief: vi.fn(),
  getCairnSetup: vi.fn(),
  prepareSharedCairnBrief: vi.fn(),
  editSharedCairnBriefSection: vi.fn(),
  approveSharedCairnBrief: vi.fn(),
  rejectSharedCairnBrief: vi.fn(),
}));

import { CairnBriefNotice } from "../components/CairnBriefNotice";
import { CairnBriefReview } from "../components/CairnBriefReview";
import { SetupPanel } from "../web/cairn-admin/SetupPanel";
import { approveSharedCairnBrief, editSharedCairnBriefSection, getCairnSetup, getSharedCairnBrief, prepareSharedCairnBrief, rejectSharedCairnBrief } from "../lib/sharedApi";
import { queryClient } from "../lib/queryClient";
import { useCairnBrief } from "../lib/useCairnBrief";
import type { CairnBriefStatus, CairnBriefVersion, CairnSetupRow } from "../types";

const status = (patch: Partial<CairnBriefStatus>): CairnBriefStatus => ({ state: "none", required: true, can_sign: false, approved: null, draft: null, error: null, ...patch });
const version = (patch: Partial<CairnBriefVersion> = {}): CairnBriefVersion => ({
  id: "b1", workspace_id: "w1", version: 1, state: "ready", model: "m", error: null, created_at: "2026-11-28T10:00:00Z", finished_at: "2026-11-28T10:01:00Z", approved_by_name: null, approved_at: null,
  sections: [
    { key: "purpose", title: "Purpose", body: "A support wiki.", sources: ["docs"], edited: false },
    { key: "structure", title: "Structure", body: "One docs folder.", sources: [], edited: false },
  ],
  ...patch,
});
// The hook writes to the app's own cache, so the page reads from the same one.
const wrap = (node: React.ReactNode) => <QueryClientProvider client={queryClient}>{node}</QueryClientProvider>;
const notice = (brief: CairnBriefStatus, onPrepare = vi.fn()) => wrap(<CairnBriefNotice accessToken="t" brief={brief} onPrepare={onPrepare} workspaceId="w1" />);

/** A page that shows what the hook says, the way the message box does. */
function Probe({ workspaceId }: { workspaceId: string }) {
  const { brief, held } = useCairnBrief("t", workspaceId);
  return <p data-testid="probe">{held ? "held" : "open"}:{brief?.state ?? "unknown"}</p>;
}

beforeEach(() => {
  vi.clearAllMocks();
  queryClient.clear();
});
afterEach(cleanup);

it("shows CAIRN is setting up while the brief is written", () => {
  render(notice(status({ state: "preparing" })));
  expect(screen.getByText("CAIRN is setting up…")).toBeTruthy();
});

it("tells a member who they wait for, and gives a signer the way to the brief", async () => {
  const { unmount } = render(notice(status({ state: "ready" })));
  expect(screen.getByText("Waiting for an administrator to review CAIRN's brief of this workspace.")).toBeTruthy();
  expect(screen.queryByRole("button")).toBeNull();
  unmount();
  vi.mocked(getSharedCairnBrief).mockResolvedValue(status({ state: "ready", can_sign: true, draft: version() }));
  render(notice(status({ state: "ready", can_sign: true })));
  screen.getByRole("button", { name: "Review the brief" }).click();
  expect(await screen.findByText("Review CAIRN's brief")).toBeTruthy();
});

it("lets a signer prepare a new brief after a failure or a rejection, and a member only wait", () => {
  const onPrepare = vi.fn();
  const { unmount } = render(notice(status({ state: "failed", can_sign: true, error: "The model is down." }), onPrepare));
  expect(screen.getByText("The model is down.")).toBeTruthy();
  screen.getByRole("button", { name: "Prepare a new brief" }).click();
  expect(onPrepare).toHaveBeenCalledTimes(1);
  unmount();
  render(notice(status({ state: "rejected" }), onPrepare));
  expect(screen.queryByRole("button")).toBeNull();
  expect(screen.getByText(/An administrator has to prepare/)).toBeTruthy();
});

it("starts the brief once for the first person who opens CAIRN in a workspace that has none", async () => {
  vi.mocked(getSharedCairnBrief).mockResolvedValue(status({ state: "none" }));
  vi.mocked(prepareSharedCairnBrief).mockResolvedValue(status({ state: "preparing" }));
  render(wrap(<Probe workspaceId="w1" />));
  await waitFor(() => expect(screen.getByTestId("probe").textContent).toBe("held:preparing"));
  expect(prepareSharedCairnBrief).toHaveBeenCalledTimes(1);
});

it("holds nothing where no text model needs a brief, and where one was approved", async () => {
  vi.mocked(getSharedCairnBrief).mockResolvedValue(status({ state: "none", required: false }));
  const { unmount } = render(wrap(<Probe workspaceId="w1" />));
  await waitFor(() => expect(screen.getByTestId("probe").textContent).toBe("open:none"));
  expect(prepareSharedCairnBrief).not.toHaveBeenCalled();
  unmount();
  vi.mocked(getSharedCairnBrief).mockResolvedValue(status({ state: "approved", required: false }));
  render(wrap(<Probe workspaceId="w2" />));
  await waitFor(() => expect(screen.getByTestId("probe").textContent).toBe("open:approved"));
});

it("lets an administrator edit a section, remove another and approve, which opens CAIRN", async () => {
  const draft = version();
  vi.mocked(getSharedCairnBrief).mockResolvedValue(status({ state: "ready", can_sign: true, draft }));
  const edited = version({ sections: [{ key: "purpose", title: "Purpose", body: "The support team's wiki.", sources: ["docs"], edited: true }, draft.sections[1]] });
  vi.mocked(editSharedCairnBriefSection).mockResolvedValue(status({ state: "ready", can_sign: true, draft: edited }));
  vi.mocked(approveSharedCairnBrief).mockResolvedValue(status({ state: "approved", required: false, can_sign: true, approved: edited }));
  const onClose = vi.fn();
  render(wrap(<CairnBriefReview accessToken="t" onClose={onClose} open workspaceId="w1" workspaceName="Code" />));
  const purpose = await screen.findByLabelText("Purpose text");
  expect((screen.getAllByRole("button", { name: "Save section" })[0] as HTMLButtonElement).disabled).toBe(true);
  fireEvent.change(purpose, { target: { value: "The support team's wiki." } });
  screen.getAllByRole("button", { name: "Save section" })[0].click();
  await waitFor(() => expect(editSharedCairnBriefSection).toHaveBeenCalledWith("t", "w1", "purpose", "The support team's wiki."));
  screen.getAllByRole("button", { name: "Remove" })[1].click();
  await waitFor(() => expect(editSharedCairnBriefSection).toHaveBeenCalledWith("t", "w1", "structure", null));
  screen.getByRole("button", { name: "Approve" }).click();
  await waitFor(() => expect(approveSharedCairnBrief).toHaveBeenCalledWith("t", "w1"));
  await waitFor(() => expect(onClose).toHaveBeenCalled());
  expect(rejectSharedCairnBrief).not.toHaveBeenCalled();
});

it("says there is nothing to review when no brief waits, and offers no approval", async () => {
  vi.mocked(getSharedCairnBrief).mockResolvedValue(status({ state: "approved", required: false, can_sign: true, approved: version({ state: "approved" }) }));
  render(wrap(<CairnBriefReview accessToken="t" onClose={vi.fn()} open workspaceId="w1" />));
  expect(await screen.findByText("Nothing to review")).toBeTruthy();
  expect(screen.queryByRole("button", { name: "Approve" })).toBeNull();
});

const setupRow = (patch: Partial<CairnSetupRow>): CairnSetupRow => ({ organization_id: "o1", organization_name: "Bend", workspace_id: "w1", workspace_name: "Code", state: "approved", required: false, updated_at: "2026-11-28T10:00:00Z", draft_state: null, changes_since: null, ...patch });

it("shows what changed since approval and asks for a refresh, which leaves the brief in force", async () => {
  vi.mocked(getCairnSetup).mockResolvedValue([setupRow({ changes_since: 12 }), setupRow({ workspace_id: "w2", workspace_name: "Pay", draft_state: "ready", changes_since: 1 })]);
  vi.mocked(prepareSharedCairnBrief).mockResolvedValue(status({ state: "approved", required: false, can_sign: true }));
  render(wrap(<SetupPanel accessToken="t" canChange />));
  expect(await screen.findByText(/12 changes since approval/)).toBeTruthy();
  expect(screen.getByText(/1 change since approval/)).toBeTruthy();
  expect(screen.getByText(/a new brief waits for review/)).toBeTruthy();
  // A workspace whose refresh waits offers Review, not another refresh; the other offers Refresh brief.
  expect(screen.getAllByRole("button", { name: "Refresh brief" })).toHaveLength(1);
  expect(screen.getAllByRole("button", { name: "Review" })).toHaveLength(1);
  screen.getByRole("button", { name: "Refresh brief" }).click();
  await waitFor(() => expect(prepareSharedCairnBrief).toHaveBeenCalledWith("t", "w1"));
});

it("offers no Review or Refresh to someone who may only read", async () => {
  vi.mocked(getCairnSetup).mockResolvedValue([setupRow({ state: "ready", draft_state: null })]);
  render(wrap(<SetupPanel accessToken="t" canChange={false} />));
  expect(await screen.findByText("Waiting for review")).toBeTruthy();
  expect(screen.queryByRole("button", { name: "Review" })).toBeNull();
});
