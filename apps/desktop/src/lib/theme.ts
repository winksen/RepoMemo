import { useSyncExternalStore } from "react";

/**
 * The look of the app (V0.11.56): light, dark, or whatever the operating system asks for, followed as it changes.
 * A choice made before stays; with none made, the system is followed.
 */
export type Theme = "light" | "dark";
export type ThemeChoice = Theme | "system";

const KEY = "repomemo.theme";
const COOKIE_MAX_AGE = 60 * 60 * 24 * 365;
const DARK = "(prefers-color-scheme: dark)";

const watchers = new Set<() => void>();

function readChoice(): ThemeChoice {
  const cookie = document.cookie.split("; ").find((entry) => entry.startsWith(`${KEY}=`))?.slice(KEY.length + 1);
  const stored = cookie || window.localStorage.getItem(KEY);
  return stored === "light" || stored === "dark" ? stored : "system";
}

function systemTheme(): Theme {
  return window.matchMedia?.(DARK).matches ? "dark" : "light";
}

export function resolveTheme(choice: ThemeChoice = readChoice()): Theme {
  return choice === "system" ? systemTheme() : choice;
}

function show() {
  document.documentElement.dataset.theme = resolveTheme();
  for (const watcher of [...watchers]) watcher();
}

export function setThemeChoice(choice: ThemeChoice) {
  document.cookie = `${KEY}=${choice}; path=/; max-age=${COOKIE_MAX_AGE}; SameSite=Lax`;
  window.localStorage.setItem(KEY, choice);
  show();
}

function subscribe(watcher: () => void) {
  watchers.add(watcher);
  const system = window.matchMedia?.(DARK);
  system?.addEventListener?.("change", show);
  return () => {
    watchers.delete(watcher);
    if (watchers.size === 0) system?.removeEventListener?.("change", show);
  };
}

export function useThemeChoice(): ThemeChoice {
  return useSyncExternalStore(subscribe, readChoice);
}

/** The theme being shown, whichever way it was chosen. */
export function useResolvedTheme(): Theme {
  return useSyncExternalStore(subscribe, () => resolveTheme());
}
