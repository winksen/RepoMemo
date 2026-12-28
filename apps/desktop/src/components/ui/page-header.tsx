import { useLayoutEffect, useState, type ReactNode } from "react";
import { createPortal } from "react-dom";
import { useBreadcrumbsShown } from "../../lib/breadcrumbSetting";
import { cn } from "../../lib/utils";

/** The place in the top bar where the shell wants the open page's trail. */
export const BREADCRUMB_SLOT_ID = "rm-breadcrumb-slot";

export interface PageHeaderProps {
  /** Buttons at the end of the header. */
  actions?: ReactNode;
  /** A link to the page this one belongs to, shown above the title. */
  back?: { label: string; onClick: () => void };
  /** Where the page sits, from the Dashboard to the page itself (the last crumb); each crumb before it opens its page. */
  breadcrumb?: Array<{ label: string; href?: string; icon?: ReactNode; onClick?: () => void }>;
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
  const trail = breadcrumb?.length ? <nav aria-label="Breadcrumb" className="rm-breadcrumb"><ol className="rm-breadcrumb-list">{breadcrumb.map((crumb, index) => <li className="rm-breadcrumb-item" key={`${index}-${crumb.label}`}>{index === breadcrumb.length - 1 ? <span aria-current="page" className="rm-breadcrumb-step">{crumb.icon}{crumb.label}</span> : <a className="rm-breadcrumb-step rm-breadcrumb-link" href={crumb.href} onClick={(event) => {
          // A plain click moves inside the app; a modified click opens the address as the browser would.
          if (!crumb.onClick || event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey) return;
          event.preventDefault();
          crumb.onClick();
        }}>{crumb.icon}{crumb.label}</a>}</li>)}</ol></nav> : null;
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
