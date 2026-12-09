import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";

vi.mock("../components/ui/toast", () => ({ Toast: () => null, showToast: vi.fn() }));

import { RelationGraph } from "../web/map/RelationGraph";
import type { KnowledgeMap } from "../types";

afterEach(() => { cleanup(); });

const map = {
  pipeline: { file_count: 2, indexed_count: 2, pending_count: 0, failed_count: 0, passage_count: 4, embedded_count: 4, embedding_model: "m" },
  coverage: [],
  nodes: [
    { id: "a", kind: "file", title: "Alpha.md", path: "Alpha.md", artifact_type: "note", state: "indexed", passage_count: 2, embedded_count: 2 },
    { id: "b", kind: "file", title: "Beta.md", path: "Beta.md", artifact_type: "note", state: "indexed", passage_count: 2, embedded_count: 2 },
  ],
  edges: [{ source: "a", target: "b", kind: "similar", weight: 0.8 }],
  hidden_file_count: 0,
  similarity_available: true,
} as unknown as KnowledgeMap;

describe("the relation graph by keyboard", () => {
  it("reaches each dot with the Tab key and selects it with Enter or Space", () => {
    render(<RelationGraph canConfigure={false} map={map} onOpenArtifact={vi.fn()} onOpenMemoryCard={vi.fn()} onOpenSettings={vi.fn()} />);
    const alpha = screen.getByRole("button", { name: "File Alpha.md" });
    const beta = screen.getByRole("button", { name: "File Beta.md" });
    expect(alpha.getAttribute("tabindex")).toBe("0");
    expect(beta.getAttribute("tabindex")).toBe("0");
    expect(alpha.getAttribute("aria-pressed")).toBe("false");
    fireEvent.keyDown(alpha, { key: "Enter" });
    expect(alpha.getAttribute("aria-pressed")).toBe("true");
    fireEvent.keyDown(beta, { key: " " });
    expect(beta.getAttribute("aria-pressed")).toBe("true");
    expect(alpha.getAttribute("aria-pressed")).toBe("false");
    fireEvent.keyDown(beta, { key: "Enter" });
    expect(beta.getAttribute("aria-pressed")).toBe("false");
  });
});
