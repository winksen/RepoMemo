import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { ShortcutSheet } from "../components/ShortcutSheet";
import { SHORTCUTS } from "../lib/shortcuts";

describe("the keyboard shortcuts sheet", () => {
  it("opens on ? outside a text field and lists every shortcut of the table", () => {
    render(<><input aria-label="field" /><ShortcutSheet /></>);
    fireEvent.keyDown(screen.getByLabelText("field"), { key: "?" });
    expect(screen.queryByRole("dialog")).toBeNull();
    fireEvent.keyDown(document.body, { key: "?" });
    for (const shortcut of Object.values(SHORTCUTS)) expect(screen.getByText(shortcut.label)).toBeTruthy();
  });
});
