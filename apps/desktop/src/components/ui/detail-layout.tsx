import type { ReactNode } from "react";
import { cn } from "../../lib/utils";

/**
 * The shape of every detail page (a file, a task, a project): its `PageHeader`, then the content
 * in a main column and the properties in a 320 px column beside it. Under 1000 px the side column
 * moves above the content. The side column comes after the content in reading order.
 */
export function DetailLayout({ aside, asideLabel = "Properties", children, className, header }: {
  /** The properties column (a `PropertyList`, links, actions). */
  aside?: ReactNode;
  /** The side column's name for screen readers. */
  asideLabel?: string;
  children: ReactNode;
  className?: string;
  /** The page's `PageHeader`. */
  header?: ReactNode;
}) {
  return <div className={cn("rm-detail-layout", className)}>
    {header}
    <div className={cn("rm-detail-layout-body", aside != null && "has-aside")}>
      <div className="rm-detail-layout-main">{children}</div>
      {aside != null ? <aside aria-label={asideLabel} className="rm-detail-layout-aside">{aside}</aside> : null}
    </div>
  </div>;
}
