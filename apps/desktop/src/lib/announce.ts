import { useSyncExternalStore } from "react";

/**
 * One thing said once to a screen reader (V0.11.58), through the page announcer. A part that updates in pieces says what it
 * means here, not by being a live region itself.
 */
let message = "";
const watchers = new Set<() => void>();

export function announce(text: string) {
  // The same words twice in a row are still said: a live region only speaks what changed.
  message = text === message ? `${text}\u00a0` : text;
  for (const watcher of [...watchers]) watcher();
}

export function useAnnouncement(): string {
  return useSyncExternalStore((watcher) => {
    watchers.add(watcher);
    return () => { watchers.delete(watcher); };
  }, () => message);
}

/** The words of a Markdown answer without its marks, as they are better heard. */
export function spokenText(markdown: string): string {
  return markdown
    .replace(/```[\s\S]*?```/g, " code block ")
    .replace(/!?\[([^\]]*)\]\([^)]*\)/g, "$1")
    .replace(/^\s{0,3}(#{1,6}|>|[-*+])\s+/gm, "")
    .replace(/[*_`~|]/g, "")
    .replace(/\s+/g, " ")
    .trim();
}
