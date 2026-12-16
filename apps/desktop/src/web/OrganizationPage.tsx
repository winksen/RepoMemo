import { Pulse as Activity, Brain, Files, ListChecks, SquaresFour as Dashboard, Gear as Settings, Stack as Layers, Users, type Icon as IconComponent } from "@phosphor-icons/react";
import { Button } from "../components/ui/button";
import { PanelHeading } from "../components/ui/panel-heading";
import { Skeleton } from "../components/ui/skeleton";
import { Table } from "../components/ui/table";
import { getSharedOrganizationOverview } from "../lib/sharedApi";
import { accountKeys } from "../lib/queryClient";
import { useServerState } from "../lib/useServerState";
import { type Organization, type OrganizationOverview, type SharedWorkspace, type WorkspaceMetricBreakdown } from "../types";
import type { DashboardWorkspaceFigures } from "../lib/sharedApi";
import { DashboardOverview } from "./DashboardOverview";
import { FigureTiles, Tabs } from "../components/blocks";
import { ICON_SIZE } from "../components/ui/icon";
import { MetricBars, MetricTimeline } from "./common";
import { ORGANIZATION_SECTIONS, type OrganizationSection } from "./constants";
import { formatNumber } from "../lib/locale";

const TABS: Record<OrganizationSection, { label: string; icon: IconComponent }> = {
  overview: { label: "Overview", icon: Dashboard },
  workspaces: { label: "Workspaces", icon: Layers },
  administration: { label: "Administration", icon: Settings },
};

/** The tabs an organization's page offers: Administration is for its owners and administrators. */
export function organizationSections(organization: Organization): OrganizationSection[] {
  const administers = organization.role === "owner" || organization.role === "admin";
  return ORGANIZATION_SECTIONS.filter((section) => section !== "administration" || administers);
}

/** The row of tabs of an organization's page, in the form of a workspace's. */
export function OrganizationTopbar({ activeSection, onNavigate, organization }: { activeSection: OrganizationSection; onNavigate: (section: OrganizationSection) => void; organization: Organization }) {
  // The shared tab row, as a workspace's (V0.11.383).
  return <Tabs active={activeSection} items={organizationSections(organization).map((section) => {
    const Icon = TABS[section].icon;
    return { icon: (open: boolean) => <Icon size={ICON_SIZE.md} weight={open ? "fill" : "regular"} />, key: section, label: TABS[section].label, name: TABS[section].label };
  })} label="Organization sections" onSelect={(key) => onNavigate(key as OrganizationSection)} />;
}

/** Workspaces as bars, largest first, by one of their figures. */
export function barsBy(overview: OrganizationOverview, figure: "artifact_count" | "memory_card_count" | "active_task_count" | "activity_count"): WorkspaceMetricBreakdown[] {
  return overview.workspaces
    .map((workspace) => ({ label: workspace.name, value: workspace[figure] ?? 0 }))
    .filter((item) => item.value > 0)
    .sort((left, right) => right.value - left.value);
}

/**
 * The Overview tab: totals, how the evidence divides between the workspaces and how much was stored lately (the dashboard's two
 * cards, narrowed to this organization), recent activity and a row for each workspace. The cards need the dashboard's figures
 * and the organization's workspaces; without them the evidence is drawn as bars.
 */
export function OrganizationOverviewTab({ accessToken, figures, figuresLoading = false, onOpenWorkspace, organization, workspaces }: { accessToken: string; figures?: Record<string, DashboardWorkspaceFigures>; figuresLoading?: boolean; onOpenWorkspace: (workspaceId: string) => void; organization: Organization; workspaces?: SharedWorkspace[] }) {
  const [overview, , query] = useServerState<OrganizationOverview | null>({
    key: accountKeys.organizationOverview(organization.id), fetch: () => getSharedOrganizationOverview(accessToken, organization.id), initial: null, staleTime: 15_000,
  });
  const loading = overview === null && query.isLoading;
  const figure = (value: number | undefined) => loading || value === undefined ? <Skeleton height={22} width={48} /> : formatNumber(value);
  const hasActivity = Boolean(overview?.activity_by_day.length);
  const cards = figures && workspaces?.length ? { figures, workspaces } : null;
  return <section aria-busy={loading} className="shared-organization-overview" aria-label="Organization overview">
    <FigureTiles tiles={[
      { icon: Layers, label: "Workspaces", value: loading ? null : overview?.workspace_count },
      { icon: Users, label: "People", value: loading ? null : overview?.member_count },
      { icon: Files, label: "Evidence", value: loading ? null : overview?.artifact_count },
      { icon: Brain, label: "Memory", value: loading ? null : overview?.memory_card_count },
      { icon: ListChecks, label: "Active tasks", value: loading ? null : overview?.active_task_count },
    ]} />
    {query.isError && !overview ? <p className="shared-muted-copy">The overview could not be loaded. Try the tab again in a moment.</p> : null}
    {overview ? <>
      {cards ? <DashboardOverview figures={cards.figures} isLoading={figuresLoading} workspaces={cards.workspaces} /> : null}
      <div className="shared-metric-visuals">
        {cards ? null : <MetricBars emptyLabel="Evidence appears when a workspace has files." items={barsBy(overview, "artifact_count")} summary={`${formatNumber(overview.artifact_count)} in all`} title="Evidence by workspace" />}
        <MetricBars emptyLabel="Memory cards appear when a workspace keeps some." items={barsBy(overview, "memory_card_count")} summary={`${formatNumber(overview.memory_card_count)} in all`} title="Memory by workspace" />
        <MetricBars emptyLabel="Open tasks appear here." items={barsBy(overview, "active_task_count")} summary={`${formatNumber(overview.active_task_count)} open`} title="Active tasks by workspace" />
        {hasActivity ? <MetricTimeline items={overview.activity_by_day} title="Activity, last 30 days" /> : null}
        {hasActivity ? <MetricBars emptyLabel="No recent activity." items={barsBy(overview, "activity_count")} summary="last 30 days" title="Activity by workspace" /> : null}
      </div>
      <section className="shared-organization-overview-table">
        <PanelHeading icon={Activity} title="By workspace" />
        {overview.workspaces.length ? <Table>
          <thead><tr><th scope="col">Workspace</th><th className="rm-table-number" scope="col">Evidence</th><th className="rm-table-number" scope="col">Memory</th><th className="rm-table-number" scope="col">Active tasks</th>{hasActivity ? <th className="rm-table-number" scope="col">Activity, 30 days</th> : null}</tr></thead>
          <tbody>{overview.workspaces.map((workspace) => <tr key={workspace.workspace_id}>
            <th scope="row"><Button className="shared-link-button" onClick={() => onOpenWorkspace(workspace.workspace_id)} type="button" variant="secondary">{workspace.name}</Button></th>
            <td className="rm-table-number">{formatNumber(workspace.artifact_count)}</td>
            <td className="rm-table-number">{formatNumber(workspace.memory_card_count)}</td>
            <td className="rm-table-number">{formatNumber(workspace.active_task_count)}</td>
            {hasActivity ? <td className="rm-table-number">{workspace.activity_count === null ? "—" : formatNumber(workspace.activity_count)}</td> : null}
          </tr>)}</tbody>
        </Table> : <p className="shared-muted-copy">No workspaces yet. Use New workspace to create the first one.</p>}
      </section>
    </> : null}
  </section>;
}
