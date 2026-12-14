import type { ReactNode } from "react";
import { cn } from "../../lib/utils";

/**
 * The controls above a list: the search at the start, then the filters (the children), then the
 * view switch and actions at the end. One gap between all of them; when the panel is too narrow
 * the row wraps onto a second line instead of overflowing.
 */
export function Toolbar({ children, className, end, label, search }: {
  children?: ReactNode;
  className?: string;
  /** The view switch and actions, held at the end of the row. */
  end?: ReactNode;
  /** What the toolbar controls, for screen readers ("Task filters"). */
  label: string;
  /** A `SearchField`, first in the row. */
  search?: ReactNode;
}) {
  return <div aria-label={label} className={cn("rm-toolbar", className)} role="group">
    {search ? <div className="rm-toolbar-search">{search}</div> : null}
    {children}
    {end ? <div className="rm-toolbar-end">{end}</div> : null}
  </div>;
}
