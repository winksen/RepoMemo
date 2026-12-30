import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { DropHint, useFileDrop } from "../components/useFileDrop";

function Zone({ enabled, onFiles }: { enabled: boolean; onFiles: (files: File[]) => void }) {
  const drop = useFileDrop(enabled, onFiles);
  return <div data-testid="zone" {...drop.props}>{drop.dragging ? <DropHint>Drop to upload</DropHint> : null}</div>;
}

const file = new File(["x"], "a.md");
const dataTransfer = { types: ["Files"], files: [file], dropEffect: "none" };

afterEach(cleanup);

describe("dropping files", () => {
  it("shows a zone while dragging and hands the files over", () => {
    const onFiles = vi.fn();
    render(<Zone enabled onFiles={onFiles} />);
    fireEvent.dragEnter(screen.getByTestId("zone"), { dataTransfer });
    expect(screen.getByText("Drop to upload")).toBeTruthy();
    fireEvent.drop(screen.getByTestId("zone"), { dataTransfer });
    expect(onFiles).toHaveBeenCalledWith([file]);
    expect(screen.queryByText("Drop to upload")).toBeNull();
  });

  it("shows a viewer nothing and takes nothing", () => {
    const onFiles = vi.fn();
    render(<Zone enabled={false} onFiles={onFiles} />);
    fireEvent.dragEnter(screen.getByTestId("zone"), { dataTransfer });
    fireEvent.drop(screen.getByTestId("zone"), { dataTransfer });
    expect(screen.queryByText("Drop to upload")).toBeNull();
    expect(onFiles).not.toHaveBeenCalled();
  });
});
