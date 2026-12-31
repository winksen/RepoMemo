import { useTabIndicator } from "../tabIndicator";
import type { ReactNode } from "react";
import { GearIcon as Gear, ChartBarIcon as ChartBar, ClipboardTextIcon as ClipboardList, FileTextIcon as FileText, HardDrivesIcon as Server, TerminalIcon as Terminal, WrenchIcon as Tool, UsersIcon as Users } from "@phosphor-icons/react";
import { SystemConsole } from "../../components/SystemConsole";
import type { SharedSession, SharedWorkspace } from "../../types";
import { Button } from "../../components/ui/button";
import { PageHeader } from "../../components/ui/page-header";
import { SYSTEM_SECTIONS, type SystemSection } from "../constants";
import { ICON_SIZE } from "../../components/ui/icon";
import { OverviewSection } from "./Overview";
import { UsageSection } from "./Usage";
import { UsersSection } from "./Users";
import { SettingsSection } from "./Settings";
import { LogsSection } from "./Logs";
import { JobsSection } from "./Jobs";
import { AuditSection } from "./Audit";
import { breadcrumbs } from "../breadcrumbs";

export { SYSTEM_SECTIONS };
export type { SystemSection };

const SECTION_LABELS: Record<SystemSection, { label: string; icon: ReactNode }> = {
  overview: { label: "Overview", icon: <Server size={ICON_SIZE.md} /> },
  usage: { label: "Usage", icon: <ChartBar size={ICON_SIZE.md} /> },
  users: { label: "Users", icon: <Users size={ICON_SIZE.md} /> },
  settings: { label: "Settings", icon: <Gear size={ICON_SIZE.md} /> },
  logs: { label: "Logs", icon: <FileText size={ICON_SIZE.md} /> },
  jobs: { label: "Jobs & maintenance", icon: <Tool size={ICON_SIZE.md} /> },
  audit: { label: "Audit trail", icon: <ClipboardList size={ICON_SIZE.md} /> },
  console: { label: "Console", icon: <Terminal size={ICON_SIZE.md} /> },
};

/** Tabs of the System area: Overview, and Settings for every other section, listed beside them (V0.14.197). */
export function SystemNavigation({ active, onNavigate }: { active: SystemSection; onNavigate: (section: SystemSection) => void }) {
  const { ref: tabsRef, indicator } = useTabIndicator();
  return <nav aria-label="System sections" className="shared-workspace-topbar">
    <div className="shared-workspace-tabs" ref={tabsRef}>
      {(["overview", "settings"] as const).map((tab) => {
        const isActive = tab === (active === "overview" ? "overview" : "settings");
        return <Button aria-current={isActive ? "page" : undefined} className={isActive ? "active" : ""} key={tab} onClick={() => onNavigate(tab)} type="button" variant="secondary">{SECTION_LABELS[tab].icon}<span className="shared-workspace-tab-label">{SECTION_LABELS[tab].label}</span></Button>;
      })}
      {indicator}
    </div>
  </nav>;
}

const SECTION_INTRO: Record<SystemSection, string> = {
  overview: "This server, its clients, storage and background work.",
  usage: "How organizations and workspaces are used.",
  users: "Every account on this server.",
  settings: "Settings of the whole server, applied at once.",
  logs: "Recent server events and earlier log files.",
  jobs: "Background jobs, maintenance and backups.",
  audit: "What system administrators did.",
  console: "A command line to this server.",
};

/** The System area for system administrators. */
export function SystemAdminPanel({ accessToken, onNavigateSection, onOpenWorkspace, section, session, workspaces }: {
  accessToken: string;
  onNavigateSection: (section: SystemSection) => void;
  onOpenWorkspace: (workspaceId: string) => void;
  section: SystemSection;
  session: SharedSession;
  /** Every workspace (system administrators see all), for the log filter. */
  workspaces: SharedWorkspace[];
}) {
  // The other pages of the server, in the list beside the settings; only the open one is drawn.
  const pages: Array<[Exclude<SystemSection, "overview" | "settings">, ReactNode]> = [
    ["usage", <UsageSection accessToken={accessToken} onOpenWorkspace={onOpenWorkspace} />],
    ["users", <UsersSection accessToken={accessToken} session={session} />],
    ["logs", <LogsSection accessToken={accessToken} canDownload={session.is_system_admin === true} onOpenSettings={() => onNavigateSection("settings")} workspaces={workspaces} />],
    ["jobs", <JobsSection accessToken={accessToken} canChange={session.is_system_admin === true} />],
    ["audit", <AuditSection accessToken={accessToken} canExport={session.is_system_admin === true} />],
    ["console", <SystemConsole accessToken={accessToken} />],
  ];
  const header = (actions?: ReactNode) => <PageHeader actions={actions} breadcrumb={breadcrumbs(["System", "/system/overview"], ...(section === "overview" || section === "settings" ? [] : [["Settings", "/system/settings"] as [string, string]]), [SECTION_LABELS[section].label])} description={SECTION_INTRO[section]} title={SECTION_LABELS[section].label} />;
  return <section className="shared-page-content rm-system-page">
    {section === "overview" ? <OverviewSection accessToken={accessToken} header={header} /> : <>{header()}<SettingsSection accessToken={accessToken} onOpenPage={(key) => onNavigateSection(key as SystemSection)} openPage={section === "settings" ? undefined : section} pages={pages.map(([key, content]) => ({ key, group: "Server", icon: SECTION_LABELS[key].icon, label: SECTION_LABELS[key].label, content: key === section ? content : null }))} session={session} /></>}
  </section>;
}
