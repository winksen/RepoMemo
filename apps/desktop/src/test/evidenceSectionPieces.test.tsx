import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

const artifacts = vi.hoisted(() => ({ list: [] as unknown[], folders: [] as unknown[] }));
const folderCheck = { root_path: "C:/work", name: "work", tracked_files: 3, indexable_files: 2, already_connected: false, folder: true, is_git: false, git_roots: [] as string[] };
vi.mock("../lib/sharedApi", async (original) => ({
  ...(await original<typeof import("../lib/sharedApi")>()),
  bulkSharedArtifacts: vi.fn(),
  checkSharedFolder: vi.fn(),
  connectSharedFolder: vi.fn(),
  listSharedRepositories: vi.fn(async () => ({ repositories: [] })),
  createSharedFolder: vi.fn(),
  createSharedTextArtifact: vi.fn(),
  deleteSharedArtifact: vi.fn(),
  deleteSharedFolder: vi.fn(),
  moveSharedArtifact: vi.fn(),
  moveSharedFolder: vi.fn(),
  renameSharedFolder: vi.fn(),
  uploadSharedArtifact: vi.fn(),
}));
vi.mock("../components/ui/toast", () => ({ Toast: () => null, showToast: vi.fn() }));
vi.mock("../web/workspace/data", async (original) => ({
  ...(await original<typeof import("../web/workspace/data")>()),
  useEvidencePage: () => [{ items: artifacts.list, total: artifacts.list.length }, vi.fn(), { refetch: vi.fn() }],
  useFolders: () => [artifacts.folders, vi.fn(), { refetch: vi.fn() }],
  useIndexFailures: () => [{}],
  useTemplate: () => [null],
}));
vi.mock("../web/lazy", () => ({
  DocumentViewer: () => null,
  RichNoteEditor: () => <div>Note editor</div>,
}));

import { ConfirmProvider } from "../components/ui/confirm-dialog";
import { bulkSharedArtifacts, checkSharedFolder, connectSharedFolder } from "../lib/sharedApi";
import { EvidenceSection } from "../web/workspace/EvidenceSection";
import { makePage } from "./workspacePage";

afterEach(() => { cleanup(); artifacts.list = []; artifacts.folders = []; });

const file = { id: "a1", title: "Runbook", path: "docs/runbook.md", artifact_type: "markdown", size_bytes: 120, indexed_at: "2026-10-01T00:00:00Z", folder_id: null, repository_id: null };

describe("the evidence section on the shared pieces", () => {
  it("shows the shared empty state when the ledger has nothing", () => {
    render(<ConfirmProvider><EvidenceSection page={makePage()} /></ConfirmProvider>);
    expect(screen.getByText("No shared evidence yet").closest(".rm-empty-state")).not.toBeNull();
  });

  it("offers a direct way to clear filters when evidence is absent", () => {
    const store = new Map<string, unknown>([["evidence.artifactQuery", "missing"]]);
    render(<ConfirmProvider><EvidenceSection page={makePage({ store })} /></ConfirmProvider>);
    expect(screen.getByText("No files match these filters")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Clear filters" }));
    expect((screen.getByRole("textbox", { name: "Search evidence files" }) as HTMLInputElement).value).toBe("");
  });

  it("goes back and forward between the folders visited", () => {
    artifacts.folders = [{ id: "f1", name: "Plans", parent_id: null, file_count: 0 }];
    const store = new Map<string, unknown>();
    const view = () => <ConfirmProvider><EvidenceSection page={makePage({ store })} /></ConfirmProvider>;
    const { rerender } = render(view());
    const step = (name: string | RegExp) => { fireEvent.click(screen.getByRole("button", { name })); rerender(view()); };
    const open = () => store.get("evidence.currentFolderId");
    step(/^Plans/);
    expect(open()).toBe("f1");
    step("Back");
    expect(open()).toBeNull();
    step("Forward");
    expect(open()).toBe("f1");
  });

  it("offers to link a git folder as a repository", async () => {
    vi.mocked(checkSharedFolder).mockResolvedValue({ ...folderCheck, is_git: true } as never);
    render(<ConfirmProvider><EvidenceSection page={makePage()} /></ConfirmProvider>);
    fireEvent.click(screen.getByRole("button", { name: "Link folder" }));
    fireEvent.change(screen.getByRole("textbox", { name: /^Folder/ }), { target: { value: "C:/work/docs" } });
    fireEvent.click(screen.getByRole("button", { name: "Check folder" }));
    expect(await screen.findByText("This folder is in a git repository")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Link as repository" }));
    expect((screen.getByLabelText("Repository link") as HTMLInputElement).value).toBe("C:/work");
    expect(connectSharedFolder).not.toHaveBeenCalled();
  });

  it("lists the git checkouts inside a folder", async () => {
    vi.mocked(checkSharedFolder).mockResolvedValue({ ...folderCheck, git_roots: ["app"] } as never);
    render(<ConfirmProvider><EvidenceSection page={makePage()} /></ConfirmProvider>);
    fireEvent.click(screen.getByRole("button", { name: "Link folder" }));
    fireEvent.change(screen.getByRole("textbox", { name: /^Folder/ }), { target: { value: "C:/work" } });
    fireEvent.click(screen.getByRole("button", { name: "Check folder" }));
    expect(await screen.findByText("2 of 3 files will be read")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Link app as repository" }));
    expect((screen.getByLabelText("Repository link") as HTMLInputElement).value).toBe("C:/work/app");
  });

  it("opens the folder form with a labelled, required field", () => {
    render(<ConfirmProvider><EvidenceSection page={makePage()} /></ConfirmProvider>);
    fireEvent.click(screen.getByRole("button", { name: /New folder/ }));
    const name = screen.getByLabelText("Folder name") as HTMLInputElement;
    expect(name.required).toBe(true);
    expect(name.closest(".rm-field")).not.toBeNull();
  });

  it("labels the note title and picks files with the shared checkbox while selecting", () => {
    artifacts.list = [file];
    render(<ConfirmProvider><EvidenceSection page={makePage()} /></ConfirmProvider>);
    fireEvent.click(screen.getByRole("button", { name: /Add note/ }));
    expect((screen.getByLabelText("Note title") as HTMLInputElement).required).toBe(true);
    fireEvent.click(screen.getAllByRole("button", { name: "Close" })[0]);
    fireEvent.keyDown(screen.getByRole("button", { name: /^Select/ }), { key: "Enter" });
    fireEvent.click(screen.getByRole("menuitem", { name: "Select files" }));
    const box = screen.getByRole("checkbox", { name: "Select Runbook" });
    expect(box.getAttribute("aria-checked")).toBe("false");
    fireEvent.click(box);
    expect(screen.getByRole("checkbox", { name: "Select Runbook" }).getAttribute("aria-checked")).toBe("true");
    expect(screen.getByText("1 selected")).toBeTruthy();
  });

  it("previews a bulk review and reports each result", async () => {
    artifacts.list = [file, { ...file, id: "a2", title: "Design", path: "docs/design.md" }];
    vi.mocked(bulkSharedArtifacts).mockResolvedValue({ done: ["a1"], failed: [{ artifact_id: "a2", message: "Artifact was not found." }] });
    render(<ConfirmProvider><EvidenceSection page={makePage()} /></ConfirmProvider>);
    fireEvent.keyDown(screen.getByRole("button", { name: /^Select/ }), { key: "Enter" });
    fireEvent.click(screen.getByRole("menuitem", { name: "Select files" }));
    fireEvent.click(screen.getByRole("checkbox", { name: "Select Runbook" }));
    fireEvent.click(screen.getByRole("checkbox", { name: "Select Design" }));
    fireEvent.click(screen.getByRole("button", { name: "Mark verified" }));
    expect(screen.getByRole("dialog", { name: "Review selected evidence" })).toBeTruthy();
    expect(bulkSharedArtifacts).not.toHaveBeenCalled();
    fireEvent.click(screen.getByRole("button", { name: "Mark 2 items verified" }));
    await waitFor(() => expect(bulkSharedArtifacts).toHaveBeenCalledWith("t", "w1", { action: "lifecycle", status: "verified", artifactIds: ["a1", "a2"] }));
    expect(await screen.findByText("Failed: Artifact was not found.")).toBeTruthy();
    expect(screen.getByText("Updated")).toBeTruthy();
    expect(screen.getByText("1 selected")).toBeTruthy();
  });
});
