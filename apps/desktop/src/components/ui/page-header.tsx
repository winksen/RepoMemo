import { useLayoutEffect, useState, type ReactNode } from "react";
import { createPortal } from "react-dom";
import { useBreadcrumbsShown } from "../../lib/breadcrumbSetting";
import { cn } from "../../lib/utils";
import { BreadcrumbTrail, type Crumb } from "./breadcrumb-trail";

/** The place in the top bar where the shell wants the open page's trail. */
export const BREADCRUMB_SLOT_ID = "rm-breadcrumb-slot";

export interface PageHeaderProps {
  /** Buttons at the end of the header. */
  actions?: ReactNode;
  /** A link to the page this one belongs to, shown above the title. */
  back?: { label: string; onClick: () => void };
  /** Where the page sits, from the Dashboard to the page itself (the last crumb); each crumb before it opens its page. */
  breadcrumb?: Crumb[];
  className?: string;
  /** Menus that set what the page shows, such as a scope or a period, at the end of the header and before the actions. */
  controls?: ReactNode;
  /** One short line under the title. */
  description?: ReactNode;
  /** A decorative icon before the title (a workspace's icon). */
  icon?: ReactNode;
  /** The page's title: the one `h1` of the page. */
  title: ReactNode;
}

/** The header of a page: the title, a short description, actions and an optional back link. */
export function PageHeader({ actions, back, breadcrumb, className, controls, description, icon, title }: PageHeaderProps) {
  // The trail is drawn in the top bar (V0.14.209); without a shell, above the title.
  const [slot, setSlot] = useState<HTMLElement | null>(null);
  useLayoutEffect(() => setSlot(document.getElementById(BREADCRUMB_SLOT_ID)), []);
  const shown = useBreadcrumbsShown();
  // Keyed by its steps, so another page is measured afresh.
  const trail = breadcrumb?.length ? <BreadcrumbTrail crumbs={breadcrumb} key={breadcrumb.map((crumb) => crumb.label).join("/")} /> : null;
  return (
    <div className={cn("rm-page-header", className)}>
      <div>
        {/* In the shell the trail is always drawn and the bar hides it, so it can fade both ways. */}
        {slot ? createPortal(trail, slot) : shown ? trail : null}
        {back ? <button className="rm-page-header-back" onClick={back.onClick} type="button">‹ {back.label}</button> : null}
        <h1>
          {icon ? <span aria-hidden="true" className="rm-page-header-icon">{icon}</span> : null}
          {title}
        </h1>
        {description ? <p>{description}</p> : null}
      </div>
      {controls || actions ? <div className="rm-page-header-actions">{controls ? <div className="rm-page-header-controls">{controls}</div> : null}{actions}</div> : null}
    </div>
  );
}
