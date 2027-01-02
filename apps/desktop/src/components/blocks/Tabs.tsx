import * as MenuPrimitive from "@radix-ui/react-dropdown-menu";
import { CaretDownIcon } from "@phosphor-icons/react";
import { Fragment, useEffect, useLayoutEffect, useRef, useState, type ReactNode, type RefObject } from "react";
import { Tooltip } from "../ui/tooltip";
import { useMediaQuery } from "../../lib/useMediaQuery";
import { cn } from "../../lib/utils";
import { navigate } from "../../web/router";
import { useOverflowTabs } from "../../web/tabOverflow";
import { useTabIndicator } from "../../web/tabIndicator";
import { WorkspaceMoreMenu } from "../WorkspaceMoreMenu";
import { Button } from "../ui/button";
import { ICON_SIZE } from "../ui/icon";

export interface TabItem {
  key: string;
  /** What the tab shows after its icon (a name, a count). */
  label: ReactNode;
  /** The tab's name as text, for the *More* menu. */
  name: string;
  /** The tab's icon, filled while it is open. */
  icon?: (open: boolean) => ReactNode;
  /** The address to load ahead when the pointer rests on the tab. */
  prefetch?: string;
  /** A tooltip, such as the usual name of a renamed tab. */
  title?: string;
  /** Sends the tab to the end of the row, behind this word ("Admin"); tabs that share it sit together. */
  apart?: string;
  /** The tab's sections, chosen from a menu beside its name; the open one is named there. */
  menu?: { current?: string; items: Array<{ key: string; name: string; icon?: ReactNode }>; onSelect: (key: string) => void };
}

/**
 * A row of tabs with the sliding line under the open one. Tabs that do not fit go behind *More*
 * (with `more`, which is always there).
 */
export function Tabs({ active, className, items, label, more = [], onSelect }: {
  active?: string;
  className?: string;
  items: TabItem[];
  /** The row's name for screen readers ("Workspace sections"). */
  label: string;
  more?: TabItem[];
  /** Without it the tabs are drawn but cannot be chosen. */
  onSelect?: (key: string) => void;
}) {
  const { ref, indicator } = useTabIndicator();
  // A tab that names its open section changes width with it, so the row is measured again.
  const visible = useOverflowTabs(ref, items.map((item) => item.key), active, more.length > 0, items.map((item) => item.menu?.current ?? "").join("|"));
  const shown = visible ? items.filter((item) => visible.has(item.key)) : items;
  const behind = [...(visible ? items.filter((item) => !visible.has(item.key)) : []), ...more];
  useSlidingTabs(ref);
  const firstApart = shown.find((item) => item.apart)?.key;
  return <nav aria-label={label} className={cn("shared-workspace-topbar", className)}>
    <div className="shared-workspace-tabs" ref={ref}>
      {shown.map((item) => {
        const open = item.key === active;
        const tab = <Button aria-current={open ? "page" : undefined} className={open ? "active" : ""} data-prefetch={onSelect ? item.prefetch : undefined} data-tab-key={item.menu ? undefined : item.key} disabled={!onSelect} onClick={() => onSelect?.(item.key)} type="button" variant="secondary">{item.icon?.(open)}<span className="shared-workspace-tab-label">{item.label}</span></Button>;
        // A renamed tab keeps its usual name in a tooltip (V0.11.400: no `title` explains a control).
        const named = item.title ? <Tooltip content={item.title}>{tab}</Tooltip> : tab;
        return <Fragment key={item.key}>{item.key === firstApart ? <span className="shared-workspace-tabs-apart">{item.apart}</span> : null}{item.menu && onSelect ? <SplitTab item={item} menu={item.menu} open={open}>{named}</SplitTab> : named}</Fragment>;
      })}
      {onSelect ? <WorkspaceMoreMenu items={behind.map((item) => ({ icon: item.icon?.(false), label: item.name, onSelect: () => onSelect(item.key), section: item.key }))} /> : null}
      {indicator}
    </div>
  </nav>;
}

/** Tabs that another tab's change of width moves slide to their new place (a transform, so what is measured does not change). */
function useSlidingTabs(ref: RefObject<HTMLElement>) {
  const places = useRef(new Map<string, number>());
  const still = useMediaQuery("(prefers-reduced-motion: reduce)");
  useLayoutEffect(() => {
    ref.current?.querySelectorAll<HTMLElement>("[data-tab-key]").forEach((tab) => {
      const key = tab.dataset.tabKey ?? "";
      const from = places.current.get(key);
      places.current.set(key, tab.offsetLeft);
      if (!still && from !== undefined && from !== tab.offsetLeft && typeof tab.animate === "function") tab.animate([{ transform: `translateX(${from - tab.offsetLeft}px)` }, { transform: "none" }], { duration: 180, easing: "ease-in-out" });
    });
  });
}

/** A tab and its sections as one: the name opens the tab, what follows it (the open section and the arrow) opens the menu. */
function SplitTab({ children, item, menu, open }: { children: ReactNode; item: TabItem; menu: NonNullable<TabItem["menu"]>; open: boolean }) {
  const current = menu.items.find((entry) => entry.key === menu.current);
  return <span aria-current={open ? "page" : undefined} className="shared-workspace-tab-split" data-tab-key={item.key}>
    {children}
    {current ? <span aria-hidden="true" className="shared-workspace-tab-slash">/</span> : null}
    {/* Not modal: another tab's menu opens at the first click, and the page does not shift under it. */}
    <MenuPrimitive.Root modal={false}>
      <MenuPrimitive.Trigger asChild>
        <Button aria-label={current ? `${item.name}: ${current.name}` : `${item.name} sections`} className="shared-workspace-tab-section" type="button" variant="secondary">
          {current ? <span className="shared-workspace-tab-current" key={current.key}>{current.name}</span> : null}
          <CaretDownIcon aria-hidden="true" size={ICON_SIZE.sm} />
        </Button>
      </MenuPrimitive.Trigger>
      <MenuPrimitive.Portal>
        <MenuPrimitive.Content align="start" aria-label={`${item.name} sections`} className="rm-action-menu shared-tab-menu" sideOffset={4}>
          {menu.items.map((entry) => <MenuPrimitive.Item aria-current={entry.key === menu.current ? "page" : undefined} className="rm-action-item" key={entry.key} onSelect={() => menu.onSelect(entry.key)}>
            {entry.icon}<span>{entry.name}</span>
          </MenuPrimitive.Item>)}
        </MenuPrimitive.Content>
      </MenuPrimitive.Portal>
    </MenuPrimitive.Root>
  </span>;
}

/**
 * The open tab of tabs inside a page, kept in the address (`?tab=`) so a link or a reload opens it;
 * an unknown or missing key opens the first. Choosing a tab replaces the address entry.
 */
export function useAddressTab(keys: string[], parameter = "tab"): [string, (key: string) => void] {
  const [search, setSearch] = useState(() => window.location.search);
  useEffect(() => {
    const follow = () => setSearch(window.location.search);
    window.addEventListener("popstate", follow);
    return () => window.removeEventListener("popstate", follow);
  }, []);
  const asked = new URLSearchParams(search).get(parameter);
  const open = asked && keys.includes(asked) ? asked : keys[0];
  const choose = (key: string) => {
    const parameters = new URLSearchParams(window.location.search);
    parameters.set(parameter, key);
    navigate(`${window.location.pathname}?${parameters.toString()}`, true);
    setSearch(window.location.search);
  };
  return [open, choose];
}
