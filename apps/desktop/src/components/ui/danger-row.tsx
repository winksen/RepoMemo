import type { ReactNode } from "react";

/**
 * One action of a danger zone (V0.11.395): its title, one line of what it does, and its button or small form at the end. Every
 * destructive action of a settings area is one of these rows; the button opens a confirmation rather than acting at once.
 */
export function DangerRow({ action, children, description, title }: { action: ReactNode; /** What else the row holds (its dialog). */ children?: ReactNode; description: ReactNode; title: string }) {
  return <div className="shared-danger-row">
    <div><h3 className="shared-part-title">{title}</h3><p className="shared-muted-copy">{description}</p></div>
    {action}
    {children}
  </div>;
}
