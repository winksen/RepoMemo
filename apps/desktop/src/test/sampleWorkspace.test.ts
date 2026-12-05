import { beforeEach, describe, expect, it, vi } from "vitest";
import * as api from "../lib/sharedApi";
import { createSampleWorkspace, isSampleWorkspace, SAMPLE_NAME } from "../lib/sampleWorkspace";

vi.mock("../lib/sharedApi", () => ({
  createSharedWorkspace: vi.fn(),
  uploadSharedArtifact: vi.fn(),
  createSharedMemoryCard: vi.fn(),
  approveSharedMemoryCard: vi.fn(),
  createSharedProject: vi.fn(),
  createSharedMilestone: vi.fn(),
  createSharedCollaborationTask: vi.fn(),
  bulkSharedTasks: vi.fn(),
}));

describe("the sample workspace", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    vi.mocked(api.createSharedWorkspace).mockResolvedValue({ workspace: { id: "w1", name: SAMPLE_NAME } } as never);
    vi.mocked(api.uploadSharedArtifact).mockImplementation(async (_token, _workspace, file) => ({ id: file.name }) as never);
    vi.mocked(api.createSharedMemoryCard).mockResolvedValue({ id: "c1" } as never);
    vi.mocked(api.createSharedProject).mockResolvedValue({ id: "p1" } as never);
    vi.mocked(api.createSharedMilestone).mockResolvedValue({ id: "m1" } as never);
    vi.mocked(api.createSharedCollaborationTask).mockResolvedValue({ id: "t", version: 1 } as never);
  });

  it("is labelled by its name, so a renamed one is no longer treated as a sample", () => {
    expect(isSampleWorkspace(SAMPLE_NAME)).toBe(true);
    expect(isSampleWorkspace("Harbour launch")).toBe(false);
  });

  it("adds files, a verified card citing one of them, and a project with a milestone and three tasks", async () => {
    const result = await createSampleWorkspace("token", "o1");
    expect(result.missing).toEqual([]);
    expect(api.uploadSharedArtifact).toHaveBeenCalledTimes(3);
    expect(vi.mocked(api.createSharedMemoryCard).mock.calls[0][2].citations?.[0].artifact_id).toBe("decisions.md");
    expect(api.approveSharedMemoryCard).toHaveBeenCalledWith("token", "c1", 1, expect.any(String));
    expect(api.createSharedCollaborationTask).toHaveBeenCalledTimes(3);
    expect(vi.mocked(api.bulkSharedTasks).mock.calls[0][2].changes).toEqual({ milestone_id: "m1" });
  });

  it("keeps the workspace and says what is missing when a part is refused", async () => {
    vi.mocked(api.approveSharedMemoryCard).mockRejectedValue(new Error("another reviewer is required"));
    const result = await createSampleWorkspace("token", "o1");
    expect(result.workspace.workspace.id).toBe("w1");
    expect(result.missing).toEqual(["the verified memory card"]);
    expect(api.createSharedProject).toHaveBeenCalled();
  });
});
