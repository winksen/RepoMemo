import { useMemo, useState } from "react";
import { LockKeyIcon as Shield } from "@phosphor-icons/react";
import { SharedLayout } from "../components/SharedLayout";
import { OnboardingChecklist } from "../components/OnboardingChecklist";
import { Badge } from "../components/ui/badge";
import { Button } from "../components/ui/button";
import { EmptyState } from "../components/ui/empty-state";
import { PageHeader } from "../components/ui/page-header";
import { SkeletonList } from "../components/ui/skeleton";
import { Toast } from "../components/ui/toast";
import { LiveEventsContext } from "../lib/liveEvents";
import { queryClient, workspaceKeys } from "../lib/queryClient";
import { isSampleWorkspace } from "../lib/sampleWorkspace";
import type { Organization, SharedSession, SharedWorkspace } from "../types";
import { breadcrumbs } from "./breadcrumbs";
import { ADMIN_WORKSPACE_SECTIONS, type WorkspaceSection } from "./constants";
import { apiMessage } from "./format";
import { OrganizationRail, WorkspaceTopbar, workspaceSectionLabel } from "./Organization";
import { navigate, organizationPath, workspaceHomePath } from "./router";
import { useAiProviders, useArtifacts, useCapabilities, useFolders, useMembers, useMemoryCards, useMetrics, useOverview, useRetrievalFacets } from "./workspace/data";
import { LiveStatus } from "./workspace/LiveStatus";
import { NeedsAttention } from "./workspace/NeedsAttention";
import type { WorkspacePage } from "./workspace/page";
import { SECTION_HEADINGS, SectionContent } from "./workspace/SectionContent";
import { useLiveWorkspace } from "./workspace/useLiveWorkspace";
import { archivedAt } from "./workspaceArchive";
import { workspaceColorKey } from "./workspaceColors";
import { WorkspaceIcon } from "./workspaceIcons";

export function SharedWorkspaceDetail({
  accessToken,
  apiAvailable,
  onWorkspaceDeleted,
  onWorkspaceUpdated,
  onOpenArtifact,
  onOpenMemoryCard,
  onNavigate,
  organization,
  organizations,
  section,
  session,
  signOut,
  workspace,
  workspaces,
}: {
  accessToken: string;
  apiAvailable: boolean | null;
  onWorkspaceDeleted: (workspaceId: string) => void;
  onWorkspaceUpdated: (workspace: SharedWorkspace["workspace"]) => void;
  onOpenArtifact: (artifactId: string) => void;
  onOpenMemoryCard: (cardId: string) => void;
  onNavigate: (section: WorkspaceSection) => void;
  organization?: Organization;
  organizations: Organization[];
  section: WorkspaceSection;
  session: SharedSession;
  signOut: () => void;
  workspace: SharedWorkspace;
  workspaces: SharedWorkspace[];
}) {
  const [isReloading, setIsReloading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [isSubmitting, setIsSubmitting] = useState(false);
  const workspaceId = workspace.workspace.id;
  // What the sections remember between visits; a different workspace starts clean.
  const store = useMemo(() => new Map<string, unknown>(), [workspaceId]);
  const { capabilities, isLoading: isFirstLoad, error: loadError } = useWorkspaceData(accessToken, workspaceId);
  // Only the first load, or a reload someone asked for, counts as loading; background refreshes stay quiet.
  const isLoading = isReloading || isFirstLoad;
  const canWrite = capabilities?.can_write_content ?? false;
  const canManageMembers = capabilities?.can_manage_members ?? false;
  const isWorkspaceAdmin = workspace.role === "owner" || workspace.role === "admin";
  const isRestrictedView = ADMIN_WORKSPACE_SECTIONS.has(section) && !isWorkspaceAdmin;

  /** Everything this page shows is refetched (after a change that touches many things). */
  async function load() {
    setIsReloading(true);
    setError(null);
    try {
      await queryClient.invalidateQueries({ queryKey: workspaceKeys.all(workspaceId) });
    } finally {
      setIsReloading(false);
    }
  }

  const live = useLiveWorkspace({ accessToken, workspaceId, showsEmbeddings: section === "settings", showsActivity: section === "people" && canManageMembers, reload: load });

  const page: WorkspacePage = {
    accessToken, workspace, workspaceId, organizationName: organization?.name, session, section,
    canWrite, canManageMembers, canAssignAdmin: capabilities?.can_assign_admin ?? false, canManageWorkspace: capabilities?.can_manage_workspace ?? false, canInspectIndex: capabilities?.can_inspect_index ?? false, isWorkspaceAdmin,
    isLive: live.isLive, isLoading, isSubmitting, indexingStalled: live.indexingStalled, liveStatus: <LiveStatus accessToken={accessToken} canWrite={canWrite} live={live} workspaceId={workspaceId} />,
    setIsSubmitting, setError, load, onOpenArtifact, onOpenMemoryCard, onNavigate, onWorkspaceUpdated, onWorkspaceDeleted,
    store,
  };

  return (
    <LiveEventsContext.Provider value={live.hub}>
    <SharedLayout accent={workspaceColorKey(workspace.workspace)} apiAvailable={apiAvailable} onNavigate={navigate} session={session} signOut={signOut} sidebar={<OrganizationRail organizations={organizations} workspaceId={workspaceId} workspaces={workspaces} />} workspaceNavigation={<WorkspaceTopbar accessToken={accessToken} activeSection={section} onNavigate={onNavigate} workspace={workspace} />}>
      <section className="shared-detail-shell" aria-busy={isLoading}>
        <WorkspaceHeader accessToken={accessToken} organization={organization} section={section} workspace={workspace} />
        <Toast kind="error" message={error} />
        {isLoading ? <SkeletonList label={`Loading ${workspace.workspace.name}`} rows={1} /> : null}
        {loadError ? <EmptyState action={<Button onClick={() => void load()} type="button" variant="secondary">Try again</Button>} description={apiMessage(loadError)} title="Some workspace information is unavailable" /> : null}
        {isRestrictedView ? <div className="shared-empty-state shared-admin-restricted-state"><Shield size={25} /><strong>Workspace administrator access required</strong><span>People, Activity, and Settings are reserved for workspace owners and administrators.</span><Button onClick={() => onNavigate("overview")} type="button" variant="secondary">Go to overview</Button></div> : <SectionContent page={page} />}
      </section>
    </SharedLayout>
    </LiveEventsContext.Provider>
  );
}

/**
 * Reads what every section needs. Server state lives in the query cache (see lib/queryClient): it is shared with other pages, refreshed
 * in the background, and marked stale by live events and mutations. Each section reads its own data through the hooks of workspace/data.ts.
 */
function useWorkspaceData(accessToken: string, workspaceId: string) {
  const [capabilities, , capabilitiesQuery] = useCapabilities(accessToken, workspaceId);
  const [, , overviewQuery] = useOverview(accessToken, workspaceId);
  const [, , metricsQuery] = useMetrics(accessToken, workspaceId);
  const [, , artifactsQuery] = useArtifacts(accessToken, workspaceId);
  const [, , foldersQuery] = useFolders(accessToken, workspaceId);
  const [, , memoryCardsQuery] = useMemoryCards(accessToken, workspaceId);
  const [, , facetsQuery] = useRetrievalFacets(accessToken, workspaceId);
  const canSeeMembers = capabilities?.can_manage_members ?? false;
  // Read ahead for the sections that need them, as the page always did.
  useMembers(accessToken, workspaceId, canSeeMembers);
  useAiProviders(accessToken, workspaceId, canSeeMembers);
  const queries = [capabilitiesQuery, overviewQuery, metricsQuery, artifactsQuery, foldersQuery, memoryCardsQuery, facetsQuery];
  return { capabilities, isLoading: queries.some((query) => query.isLoading), error: queries.find((query) => query.error)?.error ?? null };
}

function WorkspaceHeader({ accessToken, organization, section, workspace }: { accessToken: string; organization?: Organization; section: WorkspaceSection; workspace: SharedWorkspace }) {
  const { id, name } = workspace.workspace;
  const heading = section === "overview" ? { title: name, description: "Your workspace at a glance." } : SECTION_HEADINGS[section];
  const crumbs: Array<[string, string?]> = section === "overview" ? [[name]] : [[name, workspaceHomePath(id)], [workspaceSectionLabel(section)]];
  return <PageHeader
    // The evidence ledger is a file browser: its path stands for its title, which is still read out.
    className={section === "evidence" ? "rm-page-header-bare" : undefined}
    actions={<>
      {archivedAt(workspace.workspace) ? <Badge>Archived · read-only</Badge> : null}
      {section === "overview" ? <>
        <NeedsAttention accessToken={accessToken} key={`attention-${id}`} workspaceId={id} />
        <OnboardingChecklist accessToken={accessToken} key={id} sampleOrganizationId={isSampleWorkspace(name) ? undefined : workspace.organization_id} workspaceId={id} />
      </> : null}
    </>}
    breadcrumb={breadcrumbs(...(organization ? [[organization.name, organizationPath(organization.id)] as [string, string]] : []), ...crumbs)}
    description={heading.description}
    icon={<WorkspaceIcon size="1em" workspace={workspace.workspace} />}
    title={heading.title}
  />;
}
