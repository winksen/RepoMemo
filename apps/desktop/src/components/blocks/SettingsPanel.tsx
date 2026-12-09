import type { PanelHeadingProps } from "../ui/panel-heading";
import type { ReactNode } from "react";
import { cn } from "../../lib/utils";
import { PanelHeading } from "../ui/panel-heading";

interface Props {
  children?: ReactNode;
  className?: string;
  /** One line under the title. */
  description?: ReactNode;
  /** Actions at the end of the panel, on the right: a save button, a cancel. Saving stays per panel. */
  footer?: ReactNode;
  icon?: PanelHeadingProps["icon"];
  title: ReactNode;
  /** `danger` is for what changes or removes things for everyone: the heading's icon turns red, nothing else is tinted. */
  variant?: "default" | "danger";
}

/** One group of settings: its title with an icon, one line, the body and a footer with the actions. */
export function SettingsPanel({ children, className, description, footer, icon, title, variant = "default" }: Props) {
  return <section className={cn("shared-settings-panel rm-settings-panel", variant === "danger" && "is-danger", className)}>
    <PanelHeading icon={icon} iconSize={28} iconWeight="fill" title={title} />
    {description ? <p className="shared-muted-copy">{description}</p> : null}
    {children}
    {footer ? <footer className="rm-settings-panel-footer">{footer}</footer> : null}
  </section>;
}
