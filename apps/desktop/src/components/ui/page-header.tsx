import type { ReactNode } from "react";
import { cn } from "../../lib/utils";

export interface PageHeaderProps {
  /** Buttons at the end of the header. */
  actions?: ReactNode;
  /** A link to the page this one belongs to, shown above the title. */
  back?: { label: string; onClick: () => void };
  /** Where the page sits, from the organization to the page itself (the last crumb); each crumb before it opens its page. */
  breadcrumb?: Array<{ label: string; href?: string; onClick?: () => void }>;
  className?: string;
  /** Menus that set what the page shows, such as a scope or a period, at the end of the header and before the actions. */
  controls?: ReactNode;
  /** One or two sentences under the title. */
  description?: ReactNode;
  /** No rule under the header, for a page that goes straight into its cards. */
  flat?: boolean;
  /** A decorative icon before the title (a workspace's icon). */
  icon?: ReactNode;
  /** What the page belongs to (a workspace's name): shown before the title and a dot. Without a `title` it is the title. */
  scope?: string;
  /** The page's title: the one `h1` of the page. */
  title?: ReactNode;
}

/** The header of a page: the title, a short description, actions and an optional back link. */
export function PageHeader({ actions, back, breadcrumb, className, controls, description, flat = false, icon, scope, title }: PageHeaderProps) {
  return (
    <div className={cn("rm-page-header", flat && "is-flat", className)}>
      <div>
        {breadcrumb?.length ? <nav aria-label="Breadcrumb" className="rm-breadcrumb"><ol className="rm-breadcrumb-list">{breadcrumb.map((crumb, index) => <li className="rm-breadcrumb-item" key={`${index}-${crumb.label}`}>{index === breadcrumb.length - 1 ? <span aria-current="page">{crumb.label}</span> : <a className="rm-breadcrumb-link" href={crumb.href} onClick={(event) => {
          // A plain click moves inside the app; a modified click opens the address as the browser would.
          if (!crumb.onClick || event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey) return;
          event.preventDefault();
          crumb.onClick();
        }}>{crumb.label}</a>}</li>)}</ol></nav> : null}
        {back ? <button className="rm-page-header-back" onClick={back.onClick} type="button">‹ {back.label}</button> : null}
        <h1 className={scope && title ? "rm-page-header-scoped" : undefined}>
          {icon ? <span aria-hidden="true" className="rm-page-header-icon">{icon}</span> : null}
          {scope && title ? <><span className="rm-page-header-scope">{scope}<span aria-hidden="true"> · </span></span>{title}</> : title || scope}
        </h1>
        {description ? <p>{description}</p> : null}
      </div>
      {controls || actions ? <div className="rm-page-header-actions">{controls ? <div className="rm-page-header-controls">{controls}</div> : null}{actions}</div> : null}
    </div>
  );
}
