import { submitShortcutLabel } from "./submitShortcut";

/**
 * Every keyboard shortcut of the app (V0.11.57), in one table. The sheet lists it, and what answers a key (the command
 * palette, CAIRN's message box) asks it, so the list cannot drift from what the keys do.
 */
export interface Shortcut {
  area: "Anywhere" | "CAIRN" | "Writing" | "Tasks board";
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
  help: { area: "Anywhere", label: "Show this list (outside a text field)", keys: () => ["?"] },
  close: { area: "Anywhere", label: "Close a dialog or menu, or clear a search box", keys: () => ["Esc"] },
  send: { area: "CAIRN", label: "Send the message", keys: () => ["Enter"] },
  newline: { area: "CAIRN", label: "Start a new line", keys: () => ["Shift", "Enter"] },
  submit: { area: "Writing", label: "Save or send a note, comment or form", keys: () => [mod(), "Enter"] },
  moveCard: { area: "Tasks board", label: "Move a card: Tab to its Move to menu and open it", keys: () => ["Tab", "Enter"] },
} satisfies Record<string, Shortcut>;

export function opensPalette(event: Pressed): boolean {
  return (event.ctrlKey || event.metaKey) && !event.altKey && !event.shiftKey && event.key.toLowerCase() === "k";
}

export function sendsMessage(event: Pressed & { isComposing?: boolean }): boolean {
  return event.key === "Enter" && !event.shiftKey && !event.isComposing;
}

/** `?` where it is not being typed into something. */
export function opensHelp(event: Pressed & { target: EventTarget | null }): boolean {
  if (event.key !== "?" || event.ctrlKey || event.metaKey || event.altKey) return false;
  const target = event.target;
  return !(target instanceof HTMLElement && (target.isContentEditable || target.closest("input, textarea, select, [contenteditable=true]")));
}

const watchers = new Set<() => void>();
export const openShortcutSheet = () => { for (const watcher of [...watchers]) watcher(); };
export function onOpenShortcutSheet(watcher: () => void): () => void {
  watchers.add(watcher);
  return () => { watchers.delete(watcher); };
}
