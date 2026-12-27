import { submitShortcutLabel } from "./submitShortcut";

/**
 * Every keyboard shortcut of the app (V0.11.57), in one table. The sheet lists it, and what answers a key (the command
 * palette, CAIRN's message box) asks it, so the list cannot drift from what the keys do.
 */
export interface Shortcut {
  area: "Anywhere" | "Lists" | "CAIRN" | "Writing" | "Tasks board";
  label: string;
  /** The keys as they are written, e.g. ["Shift", "Enter"]. */
  keys: () => string[];
}

interface Pressed {
  key: string;
  ctrlKey: boolean;
  metaKey: boolean;
  shiftKey: boolean;
  altKey: boolean;
}

const mod = () => submitShortcutLabel().split("+")[0];

export const SHORTCUTS = {
  palette: { area: "Anywhere", label: "Search or jump to anything", keys: () => [mod(), "K"] },
  searchAll: { area: "Anywhere", label: "Search inside the files of every workspace", keys: () => [mod(), "Shift", "F"] },
  help: { area: "Anywhere", label: "Show this list (outside a text field)", keys: () => ["?"] },
  close: { area: "Anywhere", label: "Close a dialog or menu, or clear a search box", keys: () => ["Esc"] },
  listSearch: { area: "Lists", label: "Search the list (Tasks, Evidence, Memory, Projects)", keys: () => ["/"] },
  listNew: { area: "Lists", label: "Create: action item, note, memory card or project", keys: () => ["N"] },
  resultNext: { area: "Lists", label: "Search results: next or previous", keys: () => ["↓", "↑"] },
  resultPreview: { area: "Lists", label: "Search results: preview the file", keys: () => ["P"] },
  resultCite: { area: "Lists", label: "Search results: copy the citation", keys: () => ["C"] },
  send: { area: "CAIRN", label: "Send the message", keys: () => ["Enter"] },
  newline: { area: "CAIRN", label: "Start a new line", keys: () => ["Shift", "Enter"] },
  submit: { area: "Writing", label: "Save or send a note, comment or form", keys: () => [mod(), "Enter"] },
  moveCard: { area: "Tasks board", label: "Move a card: Tab to its Move to menu and open it", keys: () => ["Tab", "Enter"] },
} satisfies Record<string, Shortcut>;

export function opensPalette(event: Pressed): boolean {
  return (event.ctrlKey || event.metaKey) && !event.altKey && !event.shiftKey && event.key.toLowerCase() === "k";
}

export function opensSearch(event: Pressed): boolean {
  return (event.ctrlKey || event.metaKey) && !event.altKey && event.shiftKey && event.key.toLowerCase() === "f";
}

export function sendsMessage(event: Pressed & { isComposing?: boolean }): boolean {
  return event.key === "Enter" && !event.shiftKey && !event.isComposing;
}

/** A key pressed on its own, where it is not being typed into something. */
function plain(event: Pressed & { target: EventTarget | null }): boolean {
  if (event.ctrlKey || event.metaKey || event.altKey) return false;
  const target = event.target;
  return !(target instanceof HTMLElement && (target.isContentEditable || target.closest("input, textarea, select, [contenteditable=true]")));
}

export function opensHelp(event: Pressed & { target: EventTarget | null }): boolean {
  return event.key === "?" && plain(event);
}

/**
 * `/` puts the cursor in the page's list search (`data-list-search`); `N` starts a new item where the page offers it
 * (`data-list-new`): a form gets the cursor in its first field, a button is pressed. Nothing under an open dialog (V0.11.477).
 */
export function listKey(event: Pressed & { target: EventTarget | null }, page: ParentNode = document): boolean {
  if ((event.key !== "/" && event.key.toLowerCase() !== "n") || event.shiftKey && event.key !== "/" || !plain(event)) return false;
  if (page.querySelector('[role="dialog"], [role="alertdialog"], [role="menu"]')) return false;
  const found = page.querySelector<HTMLElement>(event.key === "/" ? "[data-list-search]" : "[data-list-new]");
  if (!found) return false;
  if (found instanceof HTMLFormElement) {
    found.scrollIntoView?.({ block: "start" });
    found.querySelector<HTMLElement>("input:not([type=hidden]), textarea")?.focus();
  } else if (found instanceof HTMLButtonElement) found.click();
  else found.focus();
  return true;
}

const watchers = new Set<() => void>();
export const openShortcutSheet = () => { for (const watcher of [...watchers]) watcher(); };
export function onOpenShortcutSheet(watcher: () => void): () => void {
  watchers.add(watcher);
  return () => { watchers.delete(watcher); };
}
