import { Bell, Brain, Buildings, Code, FileText, Folder, Gear, HardDrives, House, ListChecks, SquaresFour, Stack, UserCircle, type Icon } from "@phosphor-icons/react";
import { CairnIcon } from "../components/CairnIcon";
import { ICON_SIZE } from "../components/ui/icon";
import { workspaceSectionIcon } from "./Organization";
import { currentPathname, navigate, parseRoute, type Route } from "./router";

/** The icon of the page a step names, read from its address. */
function iconOf(label: string, route: Route): Icon | typeof CairnIcon {
  if (label === "Settings") return Gear;
  switch (route.name) {
    case "dashboard": return House;
    case "orgs": case "new-organization": return Buildings;
    case "organization": return route.section === "overview" ? Buildings : route.section === "workspaces" ? Stack : Gear;
    case "workspace": return route.landing || route.section === "overview" ? Stack : workspaceSectionIcon(route.section);
    case "artifact": return FileText;
    case "memory-card": return Brain;
    case "task": return ListChecks;
    case "project": return Folder;
    case "system": return label === "System" ? HardDrives : SquaresFour;
    case "cairn": case "cairn-admin": return CairnIcon;
    case "profile": return UserCircle;
    case "notifications": return Bell;
    case "api-reference": return Code;
    default: return SquaresFour;
  }
}

/** A page's trail: Dashboard, then each step as `[label, address]`; the last one is the page itself and needs no address. */
export function breadcrumbs(...steps: Array<[label: string, href?: string]>) {
  return [["Dashboard", "/"] as [string, string?], ...steps].map(([label, href]) => {
    const StepIcon = iconOf(label, parseRoute(href ?? currentPathname()));
    return { label, href, icon: <StepIcon aria-hidden="true" size={ICON_SIZE.sm} weight="fill" />, onClick: href ? () => navigate(href) : undefined };
  });
}
