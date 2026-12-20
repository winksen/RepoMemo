import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { ShortcutSheet } from "../components/ShortcutSheet";
import { SHORTCUTS, listKey } from "../lib/shortcuts";

describe("the keyboard shortcuts sheet", () => {
  it("opens on ? outside a text field and lists every shortcut of the table", () => {
    render(<><input aria-label="field" /><ShortcutSheet /></>);
    fireEvent.keyDown(screen.getByLabelText("field"), { key: "?" });
    expect(screen.queryByRole("dialog")).toBeNull();
    fireEvent.keyDown(document.body, { key: "?" });
    for (const shortcut of Object.values(SHORTCUTS)) expect(screen.getByText(shortcut.label)).toBeTruthy();
  });
});

describe("the list keys", () => {
  const press = (key: string, target: EventTarget | null = document.body) => listKey({ key, target, ctrlKey: false, metaKey: false, shiftKey: false, altKey: false });

  it("focuses the search with / and the create form with N, but not while typing or under a dialog", () => {
    document.body.innerHTML = `<input data-list-search /><form data-list-new><input id="title" /></form>`;
    const search = document.querySelector<HTMLInputElement>("[data-list-search]")!;
    expect(press("/")).toBe(true);
    expect(document.activeElement).toBe(search);
    expect(press("n", search)).toBe(false);
    expect(press("n")).toBe(true);
    expect(document.activeElement?.id).toBe("title");
    document.body.innerHTML += `<div role="dialog"></div>`;
    expect(press("/")).toBe(false);
    document.body.innerHTML = "";
  });
});
