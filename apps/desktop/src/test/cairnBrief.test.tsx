import { cleanup, render, screen, waitFor } from "@testing-library/react";
import { QueryClientProvider } from "@tanstack/react-query";
import { afterEach, beforeEach, expect, it, vi } from "vitest";

vi.mock("../lib/sharedApi", async (original) => ({ ...(await original<typeof import("../lib/sharedApi")>()), getSharedCairnBrief: vi.fn(), prepareSharedCairnBrief: vi.fn() }));
vi.mock("../web/router", async (original) => ({ ...(await original<typeof import("../web/router")>()), navigate: vi.fn() }));

import { CairnBriefNotice } from "../components/CairnBriefNotice";
import { getSharedCairnBrief, prepareSharedCairnBrief } from "../lib/sharedApi";
import { queryClient } from "../lib/queryClient";
import { useCairnBrief } from "../lib/useCairnBrief";
import { navigate } from "../web/router";
import type { CairnBriefStatus } from "../types";

const status = (patch: Partial<CairnBriefStatus>): CairnBriefStatus => ({ state: "none", required: true, can_sign: false, approved: null, draft: null, error: null, ...patch });
// The hook writes to the app's own cache, so the page reads from the same one.
const wrap = (node: React.ReactNode) => <QueryClientProvider client={queryClient}>{node}</QueryClientProvider>;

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
  render(<CairnBriefNotice brief={status({ state: "preparing" })} onPrepare={vi.fn()} />);
  expect(screen.getByText("CAIRN is setting up…")).toBeTruthy();
});

it("tells a member who they wait for, and gives a signer the way to the brief", () => {
  const { unmount } = render(<CairnBriefNotice brief={status({ state: "ready" })} onPrepare={vi.fn()} />);
  expect(screen.getByText("Waiting for an administrator to review CAIRN's brief of this workspace.")).toBeTruthy();
  expect(screen.queryByRole("button")).toBeNull();
  unmount();
  render(<CairnBriefNotice brief={status({ state: "ready", can_sign: true })} onPrepare={vi.fn()} />);
  screen.getByRole("button", { name: "Review the brief" }).click();
  expect(navigate).toHaveBeenCalledWith("/cairn/admin");
});

it("lets a signer prepare a new brief after a failure or a rejection, and a member only wait", () => {
  const onPrepare = vi.fn();
  const { unmount } = render(<CairnBriefNotice brief={status({ state: "failed", can_sign: true, error: "The model is down." })} onPrepare={onPrepare} />);
  expect(screen.getByText("The model is down.")).toBeTruthy();
  screen.getByRole("button", { name: "Prepare a new brief" }).click();
  expect(onPrepare).toHaveBeenCalledTimes(1);
  unmount();
  render(<CairnBriefNotice brief={status({ state: "rejected" })} onPrepare={onPrepare} />);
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
