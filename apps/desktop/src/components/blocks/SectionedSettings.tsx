import { Fragment, useEffect, useLayoutEffect, useRef, useState, type ReactNode } from "react";
import { cn } from "../../lib/utils";
import { navigate } from "../../web/router";
import { currentPathname, currentSearch } from "../../web/router";

export interface SettingsSection {
  /** Its key in the address; a section of a group is keyed `group.subject` (`connections.webhooks`). */
  key: string;
  label: ReactNode;
  /** Drawn before the label in the side list. */
  icon?: ReactNode;
  /** The heading of the group the section belongs to in the side list; sections of one group sit together. */
  group?: string;
  /** Drawn only while this section is open. */
  content: ReactNode;
}

/**
 * The section a key names: itself, else the one its last part names (`connections.webhooks` is `webhooks`, from before the
 * settings menus were flat), else the first section of the group it names (an old link to `connections` opens
 * `connections.repositories`), else nothing.
 */
function resolve(keys: string[], asked: string | null): string | undefined {
  if (!asked) return undefined;
  if (keys.includes(asked)) return asked;
  const last = asked.slice(asked.lastIndexOf(".") + 1);
  return keys.includes(last) ? last : keys.find((key) => key.startsWith(`${asked}.`));
}

/** The open section's key, read from `?section=` of the address; an unknown or missing key opens the first. */
export function currentSectionKey(keys: string[], search: string = currentSearch()): string {
  return resolve(keys, new URLSearchParams(search).get("section")) ?? keys[0];
}

/** Opens a section: its key goes into the address (replacing the entry, so Back leaves the page), and the rest of the address stays. */
export function openSection(key: string): void {
  const parameters = new URLSearchParams(currentSearch());
  parameters.set("section", key);
  navigate(`${window.location.pathname}?${parameters.toString()}`, true);
}

/**
 * A list of sections at the left and the open one at the right, its key in the address (`?section=`) so a link opens it.
 * Sections with a `group` sit under its heading, one subject per section (V0.11.349).
 */
export function SectionedSettings({ label, sections, selected, open: given, onOpen, named = false }: { label: string; sections: SettingsSection[]; /** The open key when the address does not say, which is the first. */ selected?: string; /** The open key, for a page whose sections have addresses of their own. */ open?: string; /** Replaces writing the key into the address. */ onOpen?: (key: string) => void; /** The address always names the open section: `/settings` becomes `/settings/general`. */ named?: boolean }) {
  const keys = sections.map((section) => section.key);
  // The address is what opens a section, so a move of the address (a link, Back) moves the page.
  const [search, setSearch] = useState(currentSearch);
  useEffect(() => {
    const follow = () => setSearch(currentSearch());
    window.addEventListener("popstate", follow);
    return () => window.removeEventListener("popstate", follow);
  }, []);
  const open = given ?? resolve(keys, new URLSearchParams(search).get("section")) ?? resolve(keys, selected ?? null) ?? keys[0];
  const choose = onOpen ?? openSection;
  // Only on the page this was drawn for: a move elsewhere reaches this list before it is gone.
  const page = useRef(currentPathname());
  useEffect(() => {
    if (!named || given || currentPathname() !== page.current) return;
    const asked = new URLSearchParams(search).get("section");
    // A key that names nothing here stays: its section may not be offered yet.
    if (!asked || (resolve(keys, asked) ?? asked) !== asked) openSection(open);
  }, [named, given, search, open]);
  const current = sections.find((section) => section.key === open) ?? sections[0];
  const root = useRef<HTMLDivElement>(null);
  const body = useRef<HTMLDivElement>(null);
  // The room from where the list starts to the foot of what scrolls the page, so the two columns scroll and the page does not.
  useLayoutEffect(() => {
    const element = root.current;
    if (!element) return;
    let scroller = element.parentElement;
    while (scroller && !/auto|scroll/.test(getComputedStyle(scroller).overflowY)) scroller = scroller.parentElement;
    const page = scroller ?? document.documentElement;
    const measure = () => {
      const top = element.getBoundingClientRect().top - (scroller?.getBoundingClientRect().top ?? 0) + page.scrollTop;
      // What follows the list takes its room too: each wrapper's foot, and what stands after it (a save bar).
      let below = 0;
      for (let node: HTMLElement | null = element; node && node !== page; node = node.parentElement) {
        const gap = node.parentElement ? parseFloat(getComputedStyle(node.parentElement).rowGap) || 0 : 0;
        for (let next = node.nextElementSibling; next; next = next.nextElementSibling) {
          if (next instanceof HTMLElement && next.offsetHeight && !/absolute|fixed/.test(getComputedStyle(next).position)) below += next.offsetHeight + gap;
        }
        if (node !== element) below += (parseFloat(getComputedStyle(node).paddingBottom) || 0) + (parseFloat(getComputedStyle(node).borderBottomWidth) || 0);
      }
      const room = Math.floor(page.clientHeight - top - below);
      if (room > 0) element.style.setProperty("--rm-settings-height", `${Math.max(320, room)}px`);
    };
    measure();
    window.addEventListener("resize", measure);
    // What is above the list can arrive after it (a note, a heading that wraps).
    const observer = typeof ResizeObserver === "undefined" ? null : new ResizeObserver(measure);
    if (element.parentElement) observer?.observe(element.parentElement);
    return () => { window.removeEventListener("resize", measure); observer?.disconnect(); };
  }, []);
  // Another screen starts at its top.
  useLayoutEffect(() => { if (body.current) body.current.scrollTop = 0; }, [current.key]);
  return <div className="rm-sectioned-settings" ref={root}>
    <nav aria-label={label}>
      {sections.map((section, index) => <Fragment key={section.key}>
        {section.group && section.group !== sections[index - 1]?.group ? <p className="rm-sectioned-settings-group">{section.group}</p> : null}
        <button aria-current={section.key === current.key ? "page" : undefined} className={cn("rm-sectioned-settings-link", section.group && "is-grouped", section.key === current.key && "is-current")} onClick={() => choose(section.key)} type="button">{section.icon}{section.label}</button>
      </Fragment>)}
    </nav>
    <div className="rm-sectioned-settings-body" ref={body}>{current.content}</div>
  </div>;
}
