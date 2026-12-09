import { useEffect, useState, type ReactNode } from "react";
import { cn } from "../../lib/utils";
import { navigate } from "../../web/router";

export interface SettingsSection {
  key: string;
  label: ReactNode;
  /** Drawn only while this section is open. */
  content: ReactNode;
}

/** The open section's key, read from `?section=` of the address; an unknown or missing key opens the first. */
export function currentSectionKey(keys: string[], search: string = window.location.search): string {
  const asked = new URLSearchParams(search).get("section");
  return asked && keys.includes(asked) ? asked : keys[0];
}

/** Opens a section: its key goes into the address (replacing the entry, so Back leaves the page), and the rest of the address stays. */
export function openSection(key: string): void {
  const parameters = new URLSearchParams(window.location.search);
  parameters.set("section", key);
  navigate(`${window.location.pathname}?${parameters.toString()}`, true);
}

/** A list of sections at the left and the open one at the right, its key in the address (`?section=`) so a link opens it. */
export function SectionedSettings({ label, sections, selected }: { label: string; sections: SettingsSection[]; /** The open key when the address does not say, which is the first. */ selected?: string }) {
  const keys = sections.map((section) => section.key);
  // The address is what opens a section, so a move of the address (a link, Back) moves the page.
  const [search, setSearch] = useState(() => window.location.search);
  useEffect(() => {
    const follow = () => setSearch(window.location.search);
    window.addEventListener("popstate", follow);
    return () => window.removeEventListener("popstate", follow);
  }, []);
  const asked = new URLSearchParams(search).get("section");
  const open = asked && keys.includes(asked) ? asked : selected && keys.includes(selected) ? selected : keys[0];
  const choose = (key: string) => openSection(key);
  const current = sections.find((section) => section.key === open) ?? sections[0];
  return <div className="rm-sectioned-settings">
    <nav aria-label={label}>
      {sections.map((section) => <button aria-current={section.key === current.key ? "page" : undefined} className={cn("rm-sectioned-settings-link", section.key === current.key && "is-current")} key={section.key} onClick={() => choose(section.key)} type="button">{section.label}</button>)}
    </nav>
    <div className="rm-sectioned-settings-body">{current.content}</div>
  </div>;
}
