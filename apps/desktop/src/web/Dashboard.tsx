import { Skeleton } from "../components/ui/skeleton";
import { type FormEvent, useEffect, useMemo, useState } from "react";
import { Brain, Buildings as Building, CaretRight as ChevronRight, Files, ListChecks, SquaresFour as Dashboard, CircleNotch as Loader, Plus, LockKey as Shield, Stack as Layers } from "@phosphor-icons/react";
import { createSharedOrganization, type DashboardWorkspaceFigures } from "../lib/sharedApi";
import { WorkspaceImport } from "../components/WorkspaceImport";
import { openNewOrganization, openNewWorkspace } from "../lib/newWorkspaceBridge";
import { OrganizationOverviewTab, OrganizationTopbar } from "./OrganizationPage";
import { OrganizationIcon } from "./organizationIcons";
import { workspaceColorKey, workspaceColorProps } from "./workspaceColors";
import { Badge } from "../components/ui/badge";
import { type OrganizationSection } from "./constants";
import { type Organization, type SharedSession, type SharedWorkspace } from "../types";
import { Button } from "../components/ui/button";
import { PageHeader } from "../components/ui/page-header";
import { Input } from "../components/ui/input";
import { Toast, showToast } from "../components/ui/toast";
import { SharedLayout } from "../components/SharedLayout";
import { apiMessage } from "./format";
import { navigate, organizationPath, workspaceHomePath } from "./router";
import { useOrganizationNavigation } from "./navigation";
import { CrossWorkspaceSearch } from "./CrossSearch";
import { OrganizationAdministration, OrganizationRail } from "./Organization";
import { cardFigures, headlineText, templateName, useDashboardFigures } from "./dashboardFigures";
import { ICON_SIZE } from "../components/ui/icon";
import { DashboardOverview } from "./DashboardOverview";
import { WorkspaceIcon } from "./workspaceIcons";

export function SharedDashboard({
  accessToken,
  apiAvailable,
  organizations,
  onOpenWorkspace,
  session,
  signOut,
  workspaces,
}: {
  accessToken: string;
  apiAvailable: boolean | null;
  organizations: Organization[];
  onOpenWorkspace: (workspace: SharedWorkspace) => void;
  session: SharedSession;
  signOut: () => void;
  workspaces: SharedWorkspace[];
}) {
  const [error, setError] = useState<string | null>(null);
  // The figures come from the query cache: shown at once when the page was open
  // before, refetched on every visit, and again when the workspace list changes.
  const [metricsByWorkspace, , figuresQuery] = useDashboardFigures(accessToken, workspaces);
  const isLoading = figuresQuery.isLoading;
  useEffect(() => { setError(figuresQuery.error ? apiMessage(figuresQuery.error) : null); }, [figuresQuery.error]);

  const summary = useMemo(() => Object.values(metricsByWorkspace).reduce((total, metrics) => ({
    artifacts: total.artifacts + metrics.artifact_count,
    tasks: total.tasks + metrics.active_task_count,
    memory: total.memory + metrics.memory_card_count,
  }), { artifacts: 0, tasks: 0, memory: 0 }), [metricsByWorkspace]);

  return <SharedLayout apiAvailable={apiAvailable} onNavigate={navigate} session={session} signOut={signOut} sidebar={<OrganizationRail organizations={organizations} workspaces={workspaces} />}>
    <section className="shared-page-content shared-dashboard-page" aria-busy={isLoading}>
      <PageHeader description="Accessible organizations, workspaces, and the evidence your teams are building." title="Dashboard" />
      <Toast kind="error" message={error} />
      <dl className="shared-dashboard-summary">
        <div><span aria-hidden="true" className="shared-org-card-mark"><Building size={28} weight="fill" /></span><dt>Organizations</dt><dd>{organizations.length}</dd><span>available to your account</span></div>
        <div><span aria-hidden="true" className="shared-org-card-mark"><Layers size={28} weight="fill" /></span><dt>Workspaces</dt><dd>{workspaces.length}</dd><span>within your access boundary</span></div>
        <div><span aria-hidden="true" className="shared-org-card-mark"><ListChecks size={28} weight="fill" /></span><dt>Active tasks</dt><dd>{isLoading ? <Skeleton height={22} width={48} /> : summary.tasks}</dd><span>open or in progress</span></div>
        <div><span aria-hidden="true" className="shared-org-card-mark"><Files size={28} weight="fill" /></span><dt>Evidence</dt><dd>{isLoading ? <Skeleton height={22} width={48} /> : summary.artifacts}</dd><span>stored artifacts</span></div>
        <div><span aria-hidden="true" className="shared-org-card-mark"><Brain size={28} weight="fill" /></span><dt>Memory</dt><dd>{isLoading ? <Skeleton height={22} width={48} /> : summary.memory}</dd><span>durable team records</span></div>
      </dl>
      <DashboardOverview figures={metricsByWorkspace} isLoading={isLoading} workspaces={workspaces} />
      {workspaces.length ? <CrossWorkspaceSearch accessToken={accessToken} /> : null}
      <section className="shared-dashboard-ledger" aria-label="Organization workspaces">
        {organizations.length ? organizations.map((organization) => {
          const organizationWorkspaces = workspaces.filter((entry) => entry.organization_id === organization.id);
          const organizationMetrics = organizationWorkspaces.map((entry) => metricsByWorkspace[entry.workspace.id]).filter((metrics): metrics is DashboardWorkspaceFigures => Boolean(metrics));
          const activeTasks = organizationMetrics.reduce((total, metrics) => total + metrics.active_task_count, 0);
          const artifacts = organizationMetrics.reduce((total, metrics) => total + metrics.artifact_count, 0);
          return <section className="shared-dashboard-organization" key={organization.id}>
            <div className="shared-dashboard-organization-heading"><div><span className="shared-dashboard-organization-mark"><Building size={ICON_SIZE.md} /></span><div><h2>{organization.name}</h2><p>{organizationWorkspaces.length} workspace{organizationWorkspaces.length === 1 ? "" : "s"}{organizationMetrics.length ? ` · ${artifacts} artifacts · ${activeTasks} active tasks` : ""}{organization.guest ? " · Guest: only the workspaces you were added to" : ""}</p></div></div><Button onClick={() => navigate(`/spaces?organization=${encodeURIComponent(organization.id)}`)} type="button" variant="secondary">View workspaces <ChevronRight size={ICON_SIZE.md} /></Button></div>
            {organizationWorkspaces.length ? <div className="shared-dashboard-workspace-list">{organizationWorkspaces.map((entry) => {
              const metrics = metricsByWorkspace[entry.workspace.id];
              return <Button className="shared-dashboard-workspace" key={entry.workspace.id} onClick={() => onOpenWorkspace(entry)} type="button" variant="secondary"><span className="shared-workspace-icon"><WorkspaceIcon size={ICON_SIZE.md} workspace={entry.workspace} /></span><span><strong>{entry.workspace.name}</strong><small>{entry.role} access{templateName(metrics) ? ` · ${templateName(metrics)}` : ""} · updated {new Date(entry.workspace.updated_at).toLocaleDateString()}</small></span><span className="shared-dashboard-workspace-metrics">{metrics ? cardFigures(metrics).map((figure) => figure.headline ? <b key={figure.key}>{figure.text}</b> : <span key={figure.key}>{figure.text}</span>) : <Skeleton height={13} width={120} />}</span><ChevronRight size={ICON_SIZE.md} /></Button>;
            })}</div> : <p className="shared-muted-copy">No accessible workspaces in this organization yet.</p>}
          </section>;
        }) : <div className="shared-empty-state"><Building size={26} /><strong>No organizations yet</strong>{session.can_create_organizations === false ? <span>Ask a system administrator to create one or to invite you to one.</span> : <><span>Create an organization to start a shared workspace boundary.</span><Button onClick={() => navigate("/orgs/new")} type="button" variant="main"><Plus size={ICON_SIZE.md} /> Create organization</Button></>}</div>}
      </section>
    </section>
  </SharedLayout>;
}

export function SharedWorkspaceHome({
  accessToken,
  apiAvailable,
  organizations,
  section = "overview",
  session,
  setError,
  setOrganizations,
  setWorkspaces,
  signOut,
  onOpenWorkspace,
  workspaces,
}: {
  accessToken: string;
  apiAvailable: boolean | null;
  organizations: Organization[];
  /** The tab of the organization that is open. */
  section?: OrganizationSection;
  session: SharedSession;
  setError: (value: string | null) => void;
  setOrganizations: (value: Organization[] | ((current: Organization[]) => Organization[])) => void;
  setWorkspaces: (value: SharedWorkspace[] | ((current: SharedWorkspace[]) => SharedWorkspace[])) => void;
  signOut: () => void;
  onOpenWorkspace: (workspace: SharedWorkspace) => void;
  workspaces: SharedWorkspace[];
}) {
  const organizationNavigation = useOrganizationNavigation();
  const organizationId = organizations.some((organization) => organization.id === organizationNavigation.activeOrganizationId)
    ? organizationNavigation.activeOrganizationId!
    : organizations[0]?.id ?? "";
  const showOrganizationForm = organizations.length === 0;

  const currentOrganization = useMemo(
    () => organizations.find((organization) => organization.id === organizationId),
    [organizationId, organizations],
  );
  const canManageOrganization = currentOrganization?.role === "owner" || currentOrganization?.role === "admin";
  // Administration is for administrators: anyone else who reaches its address sees the Overview.
  const activeSection: OrganizationSection = section === "administration" && !canManageOrganization ? "overview" : section;
  // The same request as the dashboard's, so the list below can say which template each workspace uses.
  const [figures, , figuresQuery] = useDashboardFigures(accessToken, workspaces);
  const figuresLoading = figuresQuery.isLoading;

  return (
    <SharedLayout
      apiAvailable={apiAvailable}
      onNavigate={navigate}
      session={session}
      signOut={signOut}
      sidebar={<OrganizationRail organizations={organizations} workspaces={workspaces} />}
      workspaceNavigation={!showOrganizationForm && currentOrganization ? <OrganizationTopbar activeSection={activeSection} onNavigate={(next) => navigate(organizationPath(currentOrganization.id, next))} organization={currentOrganization} /> : undefined}
    >
        <div className="shared-page-content">
          <PageHeader icon={currentOrganization && !showOrganizationForm ? <OrganizationIcon organization={currentOrganization} size={30} weight="fill" /> : undefined} actions={!showOrganizationForm && canManageOrganization ? <Button onClick={() => openNewWorkspace(organizationId)} type="button" variant="secondary"><Plus size={ICON_SIZE.md} /> New workspace</Button> : null} description={showOrganizationForm ? "Create a separate team boundary for its own shared workspaces and members." : activeSection === "overview" ? currentOrganization?.description || "How the organization and its workspaces are doing." : activeSection === "workspaces" ? "Workspaces are server-authoritative and available only to their members." : "Members, templates and invitations."} title={showOrganizationForm ? "Create an organization" : currentOrganization ? currentOrganization.name : "Set up your team"} />
          {showOrganizationForm ? <div className="shared-empty-state"><Building size={26} /><strong>No organizations yet</strong>{session.can_create_organizations === false ? <span>Ask a system administrator to create one or to invite you to one.</span> : <><span>Create an organization to start a shared workspace boundary.</span><Button onClick={openNewOrganization} type="button" variant="main"><Plus size={ICON_SIZE.md} /> Create organization</Button></>}</div> : <>
            {activeSection === "overview" && currentOrganization ? <OrganizationOverviewTab accessToken={accessToken} figures={figures} figuresLoading={figuresLoading} onOpenWorkspace={(workspaceId) => navigate(workspaceHomePath(workspaceId))} organization={currentOrganization} workspaces={workspaces.filter((workspace) => workspace.organization_id === currentOrganization.id)} /> : null}
            {activeSection === "workspaces" ? <>
            {canManageOrganization ? <WorkspaceImport accessToken={accessToken} key={`import-${organizationId}`} onImported={(workspace) => setWorkspaces((current) => [workspace, ...current])} organizationId={organizationId} /> : null}
            <div className="shared-org-cards">{workspaces.filter((workspace) => workspace.organization_id === organizationId).map((entry) => {
              const figure = figures[entry.workspace.id];
              const about = [templateName(figure), headlineText(figure?.template)].filter(Boolean).join(" \u00b7 ");
              return <Button className="shared-org-card shared-workspace-card" key={entry.workspace.id} onClick={() => onOpenWorkspace(entry)} type="button" variant="secondary" {...workspaceColorProps(workspaceColorKey(entry.workspace))}>
                <span className="shared-org-card-head"><span className="shared-org-card-mark"><WorkspaceIcon size={28} weight="fill" workspace={entry.workspace} /></span><Badge>{entry.role}</Badge></span>
                <strong>{entry.workspace.name}</strong>
                {about ? <span className="shared-org-card-count">{about}</span> : null}
                <span className="shared-org-card-description">Created {new Date(entry.workspace.created_at).toLocaleDateString()}</span>
                <ChevronRight className="shared-org-card-arrow" size={ICON_SIZE.lg} />
              </Button>;
            })}</div>
            {workspaces.filter((workspace) => workspace.organization_id === organizationId).length === 0 ? <div className="shared-empty-state"><Layers size={26} /><strong>No workspaces yet</strong><span>Create the first shared workspace for {currentOrganization?.name}.</span></div> : null}
            </> : null}
            {activeSection === "administration" ? <>
            {currentOrganization && canManageOrganization ? <OrganizationAdministration accessToken={accessToken} onOrganizationUpdated={(updated) => setOrganizations((current) => current.map((organization) => organization.id === updated.id ? updated : organization))} organization={currentOrganization} /> : null}
            </> : null}
          </>}
                    {activeSection === "workspaces" ? <p className="shared-boundary-note"><Shield size={ICON_SIZE.sm} /> Every workspace view is loaded through the JWT-protected API. This browser never falls back to local preview data.</p> : null}
        </div>
    </SharedLayout>
  );
}
