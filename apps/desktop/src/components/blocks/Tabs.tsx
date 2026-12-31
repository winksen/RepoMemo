import { Fragment, useEffect, useState, type ReactNode } from "react";
import { Tooltip } from "../ui/tooltip";
import { cn } from "../../lib/utils";
import { navigate } from "../../web/router";
import { useOverflowTabs } from "../../web/tabOverflow";
import { useTabIndicator } from "../../web/tabIndicator";
import { WorkspaceMoreMenu } from "../WorkspaceMoreMenu";
import { Button } from "../ui/button";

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
  const visible = useOverflowTabs(ref, items.map((item) => item.key), active, more.length > 0);
  const shown = visible ? items.filter((item) => visible.has(item.key)) : items;
  const behind = [...(visible ? items.filter((item) => !visible.has(item.key)) : []), ...more];
  const firstApart = shown.find((item) => item.apart)?.key;
  return <nav aria-label={label} className={cn("shared-workspace-topbar", className)}>
    <div className="shared-workspace-tabs" ref={ref}>
      {shown.map((item) => {
        const open = item.key === active;
        const tab = <Button aria-current={open ? "page" : undefined} className={open ? "active" : ""} data-prefetch={onSelect ? item.prefetch : undefined} data-tab-key={item.key} disabled={!onSelect} onClick={() => onSelect?.(item.key)} type="button" variant="secondary">{item.icon?.(open)}<span className="shared-workspace-tab-label">{item.label}</span></Button>;
        // A renamed tab keeps its usual name in a tooltip (V0.11.400: no `title` explains a control).
        const named = item.title ? <Tooltip content={item.title}>{tab}</Tooltip> : tab;
        return <Fragment key={item.key}>{item.key === firstApart ? <span className="shared-workspace-tabs-apart">{item.apart}</span> : null}{named}</Fragment>;
      })}
      {onSelect ? <WorkspaceMoreMenu items={behind.map((item) => ({ icon: item.icon?.(false), label: item.name, onSelect: () => onSelect(item.key), section: item.key }))} /> : null}
      {indicator}
    </div>
  </nav>;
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
