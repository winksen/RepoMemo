import * as MenuPrimitive from "@radix-ui/react-dropdown-menu";
import { HouseIcon as House } from "@phosphor-icons/react";
import { useLayoutEffect, useRef, useState, type MouseEvent } from "react";
import { cn } from "../../lib/utils";
import { ICON_SIZE } from "./icon";

/** `home` draws the step as a house, to save room; its label stays its name. */
export interface Crumb { label: string; href?: string; home?: boolean; onClick?: () => void }

/**
 * A page's breadcrumb, on one line. When it does not fit, the steps after the first go behind a "…" menu, one by one
 * (V0.14.220); with all the middle ones there, the page's own name is shortened.
 */
export function BreadcrumbTrail({ crumbs, label = "Breadcrumb" }: { crumbs: Crumb[]; /** The trail's name, when it is not the page's own. */ label?: string }) {
  const list = useRef<HTMLOListElement>(null);
  // How many steps are behind the menu, for the room there was when it was counted.
  const [fit, setFit] = useState({ room: 0, hidden: 0 });
  const middle = Math.max(crumbs.length - 2, 0);

  // The room is the container's: the trail's own width follows what it shows.
  useLayoutEffect(() => {
    const room = list.current?.closest("nav")?.parentElement;
    if (!room || typeof ResizeObserver === "undefined") return;
    const observer = new ResizeObserver(() => setFit((current) => current.room === room.clientWidth ? current : { room: room.clientWidth, hidden: 0 }));
    observer.observe(room);
    return () => observer.disconnect();
  }, []);

  useLayoutEffect(() => {
    const element = list.current;
    if (element && fit.hidden < middle && element.scrollWidth > element.clientWidth + 1) setFit({ ...fit, hidden: fit.hidden + 1 });
  });

  const step = (crumb: Crumb, index: number) => <li className="rm-breadcrumb-item" key={`${index}-${crumb.label}`}>
    {index === crumbs.length - 1
      ? <span aria-current="page" className="rm-breadcrumb-step"><span className="rm-breadcrumb-text">{crumb.label}</span></span>
      : <a className="rm-breadcrumb-step rm-breadcrumb-link" href={crumb.href} onClick={(event: MouseEvent) => {
        // A plain click moves inside the app; a modified click opens the address as the browser would.
        if (!crumb.onClick || event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey) return;
        event.preventDefault();
        crumb.onClick();
      }}>{crumb.home ? <House aria-label={crumb.label} size={ICON_SIZE.md} weight="fill" /> : <span className="rm-breadcrumb-text">{crumb.label}</span>}</a>}
  </li>;
  const hidden = crumbs.slice(1, 1 + fit.hidden);

  return <nav aria-label={label} className="rm-breadcrumb">
    <ol className={cn("rm-breadcrumb-list", fit.hidden === middle && "is-tight")} ref={list}>
      {crumbs.slice(0, 1).map(step)}
      {hidden.length ? <li className="rm-breadcrumb-item">
        <MenuPrimitive.Root>
          <MenuPrimitive.Trigger asChild><button aria-label="Show the steps in between" className="rm-breadcrumb-step rm-breadcrumb-link rm-breadcrumb-more" type="button">…</button></MenuPrimitive.Trigger>
          <MenuPrimitive.Portal>
            <MenuPrimitive.Content align="start" className="rm-action-menu" sideOffset={6}>
              {hidden.map((crumb, index) => <MenuPrimitive.Item className="rm-action-item" key={`${index}-${crumb.label}`} onSelect={crumb.onClick}><span>{crumb.label}</span></MenuPrimitive.Item>)}
            </MenuPrimitive.Content>
          </MenuPrimitive.Portal>
        </MenuPrimitive.Root>
      </li> : null}
      {crumbs.slice(1 + fit.hidden).map((crumb, index) => step(crumb, 1 + fit.hidden + index))}
    </ol>
  </nav>;
}
