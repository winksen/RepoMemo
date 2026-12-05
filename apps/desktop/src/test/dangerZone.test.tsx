import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { TypeToConfirmDialog, workspacePhrase } from "../components/TypeToConfirmDialog";

afterEach(() => { cleanup(); });

describe("confirming a critical action", () => {
  it("asks for organization/workspace and acts only once it is typed exactly", () => {
    const onConfirm = vi.fn();
    const phrase = workspacePhrase("Acme", "Atlas");
    expect(phrase).toBe("Acme/Atlas");
    render(<TypeToConfirmDialog action="Delete workspace" description="Everything goes." onClose={vi.fn()} onConfirm={onConfirm} open phrase={phrase} title="Delete Atlas?" />);
    expect(screen.getByText("This action cannot be undone.")).toBeTruthy();
    const button = screen.getByRole("button", { name: "Delete workspace" }) as HTMLButtonElement;
    const field = screen.getByLabelText("Workspace to confirm");
    expect(button.disabled).toBe(true);
    fireEvent.change(field, { target: { value: "acme/atlas" } });
    expect(button.disabled).toBe(true);
    fireEvent.change(field, { target: { value: "Acme/Atlas" } });
    fireEvent.click(button);
    expect(onConfirm).toHaveBeenCalledTimes(1);
  });
});
