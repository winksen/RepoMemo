import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { MemoryReviewPanel } from "../components/MemoryReviewPanel";
import type { MemoryReviewReason } from "../types";

afterEach(cleanup);

const changed: MemoryReviewReason = { kind: "changed", artifact_id: "a1", title: "Runbook", detail: "Runbook was updated after this card was written." };
const missing: MemoryReviewReason = { kind: "missing", artifact_id: null, title: null, detail: "A file this card cites no longer exists." };

describe("why a memory card needs review", () => {
  it("lets a card be confirmed when what it cites changed", () => {
    const [onConfirm, onOpenArtifact] = [vi.fn(), vi.fn()];
    render(<MemoryReviewPanel isBusy={false} onConfirm={onConfirm} onOpenArtifact={onOpenArtifact} reasons={[changed]} />);
    fireEvent.click(screen.getByRole("button", { name: "Open" }));
    fireEvent.click(screen.getByRole("button", { name: "Confirm as it is" }));
    expect(onOpenArtifact).toHaveBeenCalledWith("a1");
    expect(onConfirm).toHaveBeenCalledOnce();
  });

  it("points at the citation instead when evidence is gone, since confirming would not settle it", () => {
    render(<MemoryReviewPanel isBusy={false} onConfirm={vi.fn()} onOpenArtifact={vi.fn()} reasons={[changed, missing]} />);
    expect(screen.queryByRole("button", { name: "Confirm as it is" })).toBeNull();
    expect(screen.getByText(/Remove its citation under Changes/)).toBeTruthy();
  });

  it("offers a reader nothing to confirm", () => {
    render(<MemoryReviewPanel isBusy={false} onOpenArtifact={vi.fn()} reasons={[changed]} />);
    expect(screen.queryByRole("button", { name: "Confirm as it is" })).toBeNull();
  });
});
