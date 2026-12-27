/*
THESIS: Shared mode is a clear trust boundary, not a local-preview replica; identity precedes workspace access.
OWN-WORLD: The existing evidence instrument stays light and precise, with white surfaces, quiet seams, and reserved green-blue action.
STORY: Sign in, establish an organization, and create a server-authoritative workspace without mistaking local data for shared data.
FIRST VIEWPORT: A calm explanatory field balances a focused access form; after authentication, an organization rail frames the workspace ledger.
FORM: The established RepoMemo operate composition, adapted into a protected browser session with direct API-state feedback.
*/

import { CairnFloat } from "./components/CairnFloat";
import { cairnContextWorkspace, rememberedCairnWorkspace } from "./web/cairn";
import { ServerUnreachable } from "./components/ServerUnreachable";
import { NewWorkspaceDialog } from "./components/NewWorkspaceDialog";
import { onNewOrganizationRequest, onNewWorkspaceRequest, onWorkspaceCreated } from "./lib/newWorkspaceBridge";
import { NewOrganizationDialog } from "./components/NewOrganizationDialog";
import { AppSkeleton } from "./components/ui/skeleton";
import { forgetSignIn, rememberSignIn } from "./lib/signedIn";
import { useEffect, useRef, useState } from "react";
import { QueryClientProvider } from "@tanstack/react-query";
import { queryClient } from "./lib/queryClient";
import { platform as clientPlatform } from "./lib/platform";
import { showToast } from "./components/ui/toast";
import { clearRecents } from "./lib/paletteRecents";
import { currentAccessToken, holdAccessToken, clearSharedSession, onSharedSessionEnded, sessionEndedElsewhere, getPlatformStatus, getServerSetup, getSharedHealth, getSharedSession, listSharedOrganizations, listSharedWorkspaces, refreshSharedSession } from "./lib/sharedApi";
import { type Organization, type ServerSetupStatus, type SharedSession, type SharedWorkspace } from "./types";
import { LocalCapture } from "./components/LocalCapture";
import { PlatformSetup } from "./components/PlatformSetup";
import { ServerSetup, ServerSetupWaiting } from "./web/setup/ServerSetup";
import { InvitePage } from "./components/InvitePage";
import { PasswordResetPage } from "./components/PasswordResetPage";
import { VerifyEmailPage } from "./components/VerifyEmailPage";
import { ErrorBoundary } from "./components/ErrorBoundary";
import { keepForAccount, readAccount, writeAccount } from "./lib/accountStorage";
import { TwoStepEnrolment } from "./components/TwoStepEnrolment";
import { TwoStepReminder } from "./components/TwoStepReminder";
import { SharedApiError } from "./lib/sharedApi";
import { SharedShell, initialSharedTheme } from "./components/SharedLayout";
import { OrganizationRail } from "./web/Organization";
import { pageKey } from "./web/pageTitle";
import { type PageState } from "./web/constants";
import { apiMessage } from "./web/format";
import { currentLinkSecret, currentLocation, currentPathname, legacyRedirect, navigate, organizationPath, parseRoute, routePath, workspaceHomePath } from "./web/router";
import { ApiReference, CairnAdminArea, CairnRail, SharedArtifactDetail, SharedCairnPage, SharedDashboard, SharedMemoryCardDetail, SharedNotifications, SharedOrganizations, SharedProfile, SharedProjectPage, SharedRouteNotFound, SharedTaskPage, SharedWorkspaceDetail, SharedWorkspaceHome, SystemArea } from "./web/lazy";
import { cairnAdminSections } from "./lib/cairnAdminAccess";
import { SettingsScopeContext, type SettingsScopeLinks } from "./components/SettingsScopes";
import { OrganizationNavigationProvider } from "./web/navigation";
import { LoadingCanvas } from "./web/common";
import { AuthCanvas } from "./web/AuthCanvas";
import { NoticeWatcher } from "./web/NoticeWatcher";
import { AccountEvents } from "./web/AccountEvents";
import { PrefetchOnIntent } from "./web/PrefetchOnIntent";
import { ShortcutSheet } from "./components/ShortcutSheet";
import { WorkspaceLanding } from "./web/WorkspaceLanding";
import { CommandPalette } from "./web/CommandPalette";
import { SearchAnywhere } from "./web/SearchAnywhere";
import { PageAnnouncer } from "./web/PageAnnouncer";
import { ConfirmProvider } from "./components/ui/confirm-dialog";
import { watchFocusLoss } from "./lib/focusReturn";
import { checkServerVersion, stalePageNotice } from "./lib/versionCheck";
import { VersionMismatch } from "./components/VersionMismatch";

export function SharedWebApp() {
  return (
    <QueryClientProvider client={queryClient}>
      <ConfirmProvider><OrganizationNavigationProvider><SharedWebAppContent /></OrganizationNavigationProvider></ConfirmProvider>
    </QueryClientProvider>
  );
}

function SharedWebAppContent() {
  const [pageState, setPageState] = useState<PageState>("restoring");
  const [accessToken, setAccessToken] = useState<string | null>(null);
  const [session, setSession] = useState<SharedSession | null>(null);
  const [organizations, setOrganizations] = useState<Organization[]>([]);
  const [workspaces, setWorkspaces] = useState<SharedWorkspace[]>([]);
  const [error, setError] = useState<string | null>(null);
  // The New workspace dialog, opened from the + menu and from an organization page (`lib/newWorkspaceBridge.ts`).
  const [newWorkspace, setNewWorkspace] = useState<{ organizationId?: string } | null>(null);
  const [newOrganization, setNewOrganization] = useState(false);
  const [pathname, setPathname] = useState(currentPathname);
  // Invitation and reset links carry their secret in the fragment (`/invite#<secret>`), never sent to a server.
  const [linkSecret, setLinkSecret] = useState(currentLinkSecret);
  const [apiAvailable, setApiAvailable] = useState<boolean | null>(null);
  // What the server says it is; an app and a server of different releases show a page that says so (V0.4.21).
  const [serverVersion, setServerVersion] = useState<{ known: boolean; version: string | null }>({ known: false, version: null });
  // Whether the server still has to be set up; the server is the authority.
  const [setup, setSetup] = useState<ServerSetupStatus | null>(null);
  // Whether the server has an environment folder attached; without one it can only show the environment menu.
  const [platform, setPlatform] = useState<{ attached: boolean; folder: string; pinned_environment?: string | null } | null>(null);

  useEffect(() => onNewWorkspaceRequest((organizationId) => setNewWorkspace({ organizationId })), []);
  useEffect(() => onNewOrganizationRequest(() => setNewOrganization(true)), []);
  useEffect(() => onWorkspaceCreated((created) => {
    setWorkspaces((current) => [created, ...current.filter((entry) => entry.workspace.id !== created.workspace.id)]);
    navigate(workspaceHomePath(created.workspace.id));
  }), []);

  useEffect(() => {
    // An older server has no platform routes and is always attached.
    getPlatformStatus().then(setPlatform).catch(() => setPlatform({ attached: true, folder: "workspace-data" }));
  }, []);

  useEffect(() => {
    document.documentElement.dataset.theme = initialSharedTheme();
  }, []);

  // A deleted row or a removed chip must not leave the keyboard on the page body.
  useEffect(() => watchFocusLoss(), []);

  useEffect(() => {
    // If the status cannot be read (an older server, or the API is down), the normal sign-in shows.
    getServerSetup().then(setSetup).catch(() => setSetup({ state: "complete", onboarding: false }));
  }, []);

  useEffect(() => {
    // The secret was taken out of the address (below), so an empty fragment keeps the one already read.
    const syncPathname = () => { setPathname(currentPathname()); setLinkSecret((read) => currentLinkSecret() || read); };
    window.addEventListener("popstate", syncPathname);
    window.addEventListener("hashchange", syncPathname);
    return () => { window.removeEventListener("popstate", syncPathname); window.removeEventListener("hashchange", syncPathname); };
  }, []);

  useEffect(() => {
    // The secret of a link page is held in memory only: take it out of the address bar and the history entry (review L3), and drop it once the person leaves the page.
    if (pathname === "/invite" || pathname === "/reset-password") {
      if (window.location.hash) window.history.replaceState(window.history.state, "", currentLocation());
    } else if (linkSecret) {
      setLinkSecret("");
    }
  }, [pathname, linkSecret]);

  useEffect(() => {
    // Links made by V0.1.63 carried the secret in the path (`/invite/<secret>`); keep them working, with the secret moved to the fragment.
    const legacyLink = /^\/(invite|reset-password)\/([^/]+)$/.exec(pathname);
    if (legacyLink) navigate(`/${legacyLink[1]}#${legacyLink[2]}`, true);
  }, [pathname]);

  useEffect(() => {
    const check = (first: boolean) => getSharedHealth()
      .then((health) => {
        setApiAvailable(true);
        setServerVersion({ known: true, version: health.version ?? null });
        // An installed app is expected to be a release or two apart from its server.
        const notice = clientPlatform.installedApp ? null : stalePageNotice(health.version);
        if (notice) showToast("error", notice, { label: "Reload", run: () => window.location.reload() });
      })
      // A check made again that gets no answer changes nothing: the page's own requests say so.
      .catch(() => { if (first) setApiAvailable(false); });
    void check(true);
    // Asked again on coming back to the tab: the server may have been updated while the page stayed open.
    const again = () => { if (document.visibilityState === "visible") void check(false); };
    document.addEventListener("visibilitychange", again);
    return () => document.removeEventListener("visibilitychange", again);
  }, []);

  useEffect(() => {
    function showSignIn() {
      if (currentPathname() === "/" || currentPathname() === "/dashboard" || currentPathname().startsWith("/spaces") || currentPathname().startsWith("/workspaces") || currentPathname().startsWith("/orgs") ||  currentPathname().startsWith("/system")) {
        navigate("/login", true);
      }
      setPageState("unauthenticated");
    }
    function restore(token: string) {
      hydrate(token).catch(() => {
        clearSharedSession();
        navigate("/login", true);
        setPageState("unauthenticated");
      });
    }
    // The token is in memory only (V0.11.35): a reload has none and renews it from the cookie below.
    const storedToken = currentAccessToken();
    // A token left in this tab by a session that was ended in another one is not used: signing out ends it everywhere in this browser.
    if (storedToken && sessionEndedElsewhere()) {
      clearSharedSession();
      showSignIn();
      return;
    }
    if (storedToken) {
      restore(storedToken);
      return;
    }
    // New tab or reload: a surviving refresh token can still mint an access token.
    refreshSharedSession().then((token) => (token ? restore(token) : showSignIn()));
  }, []);

  async function hydrate(token: string) {
    setPageState("restoring");
    setError(null);
    try {
      const [nextSession, nextOrganizations, nextWorkspaces] = await Promise.all([
        getSharedSession(token),
        listSharedOrganizations(token),
        listSharedWorkspaces(token),
      ]);
      keepForAccount(nextSession.user.id);
      setAccessToken(token);
      setSession(nextSession);
      setOrganizations(nextOrganizations);
      setWorkspaces(nextWorkspaces);
      setPageState("ready");
    } catch (requestError) {
      // Two-step sign-in is required and overdue (V0.11.33): the session stays, so the person can set it up.
      if (requestError instanceof SharedApiError && requestError.code === "mfa_enrolment_required") {
        setAccessToken(token);
        setPageState("enrol");
        return;
      }
      setError(apiMessage(requestError));
      setPageState("error");
      throw requestError;
    }
  }

  function handleAuthenticated(token: string, destination = "/dashboard") {
    holdAccessToken(token);
    rememberSignIn();
    navigate(destination, true);
    hydrate(token).catch(() => undefined);
  }

  // Another tab signing out signs this one out at once. The ref keeps the listener on the latest `signOut`.
  const signOutRef = useRef<() => void>(() => undefined);
  useEffect(() => onSharedSessionEnded(() => signOutRef.current()), []);

  function signOut() {
    // The recent places of the palette are the person's, not the computer's (V0.3.26).
    if (session) clearRecents(session.user.id);
    clearSharedSession();
    forgetSignIn();
    setAccessToken(null);
    setSession(null);
    setOrganizations([]);
    setWorkspaces([]);
    setError(null);
    setPageState("unauthenticated");
    navigate("/login", true);
  }
  signOutRef.current = signOut;

  useEffect(() => {
    if (setup?.onboarding) {
      if (pathname !== "/setup") navigate("/setup", true);
      return;
    }
    // The setup page exists only while the server is being set up.
    if (setup && pathname === "/setup") navigate(pageState === "ready" ? "/dashboard" : "/login", true);
    if (pageState === "ready" && (pathname === "/" || pathname === "/login" || pathname === "/register")) {
      navigate("/dashboard", true);
    }
    // `/orgs/new` opens the New organization dialog over the list of organizations.
    if (pageState === "ready" && pathname === "/orgs/new") { setNewOrganization(true); navigate("/orgs", true); }
    // An address of the old shape (`/workspaces/...`, `/workspaces?organization=...`) moves to its current one.
    const moved = legacyRedirect(pathname, window.location.search);
    if (pageState === "ready" && moved) navigate(moved, true);
  }, [pageState, pathname, setup]);

  const versionVerdict = serverVersion.known ? checkServerVersion(serverVersion.version) : { ok: true as const };
  if (!versionVerdict.ok) {
    return <VersionMismatch verdict={versionVerdict} desktop={clientPlatform.installedApp} />;
  }

  // The server did not answer at all: say so, rather than show a sign-in page that cannot work.
  if (apiAvailable === false && !session) {
    return <ServerUnreachable />;
  }

  if (!platform) {
    return <LoadingCanvas label="Checking the server" />;
  }

  if (!platform.attached) {
    // Everything else on the page was loaded against a server with no data; start over once one is attached.
    return <PlatformSetup folder={platform.folder} onAttached={() => window.location.assign("/")} pinned={platform.pinned_environment ?? null} />;
  }

  if (!setup) {
    return <LoadingCanvas label="Checking the server" />;
  }

  if (setup.onboarding && setup.state === "new") {
    return <ServerSetup
      onAdminCreated={(token) => {
        holdAccessToken(token);
        rememberSignIn();
        setSetup({ state: "finishing", onboarding: true });
        hydrate(token).catch(() => undefined);
      }}
      phase="new"
    />;
  }

  if (setup.onboarding && pageState === "ready" && accessToken && session) {
    if (!session.is_system_admin) return <ServerSetupWaiting onSignOut={signOut} />;
    return <ServerSetup
      accessToken={accessToken}
      onFinished={() => {
        setSetup({ state: "complete", onboarding: false });
        navigate("/dashboard", true);
        // Reload organizations and workspaces created during setup.
        hydrate(accessToken).catch(() => undefined);
      }}
      onSignOut={signOut}
      phase="finishing"
      session={session}
    />;
  }

  if (pageState === "enrol" && accessToken) {
    return <TwoStepEnrolment accessToken={accessToken} onDone={() => void hydrate(accessToken).catch(() => undefined)} onSignOut={signOut} />;
  }

  if (pageState === "restoring") {
    return <AppSkeleton label="Restoring your shared session" />;
  }

  // Links people receive: they work signed in or not.
  if (pathname === "/invite" && linkSecret) {
    const signedIn = pageState === "ready" && accessToken && session;
    return <InvitePage
      accessToken={signedIn ? accessToken : null}
      onAuthenticated={(token, destination) => handleAuthenticated(token, destination)}
      onJoined={(destination) => { navigate(destination, true); if (accessToken) hydrate(accessToken).catch(() => undefined); }}
      onSignOut={() => { clearSharedSession(); window.location.reload(); }}
      session={signedIn ? session : null}
      token={linkSecret}
    />;
  }
  if (pathname === "/verify-email" && linkSecret) {
    return <VerifyEmailPage onContinue={() => { window.location.assign(accessToken ? "/profile" : "/login"); }} token={linkSecret} />;
  }
  if (pathname === "/reset-password" && linkSecret) {
    return <PasswordResetPage onAuthenticated={(token) => handleAuthenticated(token)} token={linkSecret} />;
  }

  if (pageState === "unauthenticated" || pageState === "error") {
    return (
      <AuthCanvas
        setupPending={setup.onboarding}
        initialMode={pathname === "/register" ? "sign-up" : "sign-in"}
        initialError={pageState === "error" ? error : null}
        apiAvailable={apiAvailable}
        onAuthenticated={handleAuthenticated}
      />
    );
  }

  if (!accessToken || !session) {
    return <AppSkeleton label="Preparing shared workspace" />;
  }

  const route = parseRoute(pathname);
  const routedWorkspaceId = route.name === "workspace" || route.name === "artifact" || route.name === "memory-card" || route.name === "task" || route.name === "project"
    ? route.workspaceId
    : route.name === "not-found" ? route.workspaceId : null;
  const workspace = routedWorkspaceId
    ? workspaces.find((entry) => entry.workspace.id === routedWorkspaceId)
    : undefined;
  const workspaceOrganization = workspace
    ? organizations.find((organization) => organization.id === workspace.organization_id)
    : undefined;
  const openWorkspace = (id: string) => navigate(workspaceHomePath(id));
  // Where each settings area is for this person (V0.11.346): the workspace and organization you are in, when you administer them.
  const administers = (role: string | undefined) => role === "owner" || role === "admin";
  // Away from them, the last ones you were in are kept for the signed-in person.
  const routedOrganization = route.name === "organization" ? organizations.find((entry) => entry.id === route.organizationId) : workspaceOrganization;
  if (workspace && administers(workspace.role) && readAccount("settings.workspace") !== workspace.workspace.id) writeAccount("settings.workspace", workspace.workspace.id);
  if (routedOrganization && administers(routedOrganization.role) && readAccount("settings.organization") !== routedOrganization.id) writeAccount("settings.organization", routedOrganization.id);
  const scopeWorkspace = workspace && administers(workspace.role) ? workspace : workspaces.find((entry) => entry.workspace.id === readAccount("settings.workspace") && administers(entry.role));
  const scopeOrganization = routedOrganization && administers(routedOrganization.role) ? routedOrganization : organizations.find((entry) => entry.id === readAccount("settings.organization") && administers(entry.role));
  const settingsScopes: SettingsScopeLinks = {
    workspace: scopeWorkspace ? routePath({ name: "workspace", workspaceId: scopeWorkspace.workspace.id, section: "settings" }) : undefined,
    organization: scopeOrganization ? organizationPath(scopeOrganization.id, "administration") : undefined,
    cairn: cairnAdminSections(session, organizations).length > 0 ? routePath({ name: "cairn-admin", section: "overview" }) : undefined,
    server: session.is_system_admin || session.is_app_admin ? routePath({ name: "system", section: "settings" }) : undefined,
  };
  const openArtifact = (artifactId: string) => navigate(routePath({ name: "artifact", workspaceId: routedWorkspaceId!, artifactId }));
  const notFound = (backTo: string, scope: { workspace?: SharedWorkspace; organization?: Organization } = {}) => (
    <SharedRouteNotFound apiAvailable={apiAvailable} onBack={() => navigate(backTo)} organization={scope.organization} organizations={organizations} session={session} signOut={signOut} workspace={scope.workspace} workspaces={workspaces} />
  );

  const renderPage = () => {
  switch (route.name) {
    case "profile":
      return <SharedProfile accessToken={accessToken} apiAvailable={apiAvailable} organizations={organizations} onSessionUserUpdated={(user) => setSession((current) => current ? { ...current, user } : current)} session={session} signOut={signOut} workspaces={workspaces} />;

    case "system":
      if (!(session.is_system_admin || session.is_app_admin)) return notFound("/dashboard");
      return <SystemArea accessToken={accessToken} apiAvailable={apiAvailable} organizations={organizations} section={route.section} session={session} signOut={signOut} workspaces={workspaces} />;

    case "cairn-admin":
      return <CairnAdminArea accessToken={accessToken} apiAvailable={apiAvailable} section={route.section} session={session} signOut={signOut} />;

    case "cairn":
      return <SharedCairnPage accessToken={accessToken} chatId={route.chatId} organizations={organizations} session={session} signOut={signOut} workspaces={workspaces} />;

    case "orgs":
      return <SharedOrganizations apiAvailable={apiAvailable} organizations={organizations} session={session} signOut={signOut} workspaces={workspaces} />;

    case "notifications":
      return <SharedNotifications accessToken={accessToken} apiAvailable={apiAvailable} organizations={organizations} session={session} signOut={signOut} workspaces={workspaces} />;

    case "api-reference":
      return <ApiReference accessToken={accessToken} apiAvailable={apiAvailable} organizations={organizations} session={session} signOut={signOut} workspaces={workspaces} />;

    case "dashboard":
      return <SharedDashboard accessToken={accessToken} apiAvailable={apiAvailable} organizations={organizations} onOpenWorkspace={(entry) => openWorkspace(entry.workspace.id)} session={session} signOut={signOut} workspaces={workspaces} />;

    case "artifact":
      if (!workspace) return notFound("/dashboard");
      return <SharedArtifactDetail accessToken={accessToken} apiAvailable={apiAvailable} artifactId={route.artifactId} onBack={() => openWorkspace(workspace.workspace.id)} onOpenArtifact={openArtifact} organization={workspaceOrganization} organizations={organizations} session={session} signOut={signOut} workspace={workspace} workspaces={workspaces} />;

    case "project":
      if (!workspace) return notFound("/dashboard");
      return <SharedProjectPage accessToken={accessToken} apiAvailable={apiAvailable} onBack={() => navigate(routePath({ name: "workspace", workspaceId: workspace.workspace.id, section: "projects" }))} onOpenArtifact={openArtifact} onOpenMemoryCard={(cardId) => navigate(routePath({ name: "memory-card", workspaceId: workspace.workspace.id, cardId }))} organization={workspaceOrganization} organizations={organizations} projectId={route.projectId} session={session} signOut={signOut} workspace={workspace} workspaces={workspaces} />;

    case "task":
      if (!workspace) return notFound("/dashboard");
      return <SharedTaskPage accessToken={accessToken} apiAvailable={apiAvailable} onBack={() => navigate(routePath({ name: "workspace", workspaceId: workspace.workspace.id, section: "tasks" }))} onOpenArtifact={openArtifact} onOpenMemoryCard={(cardId) => navigate(routePath({ name: "memory-card", workspaceId: workspace.workspace.id, cardId }))} organization={workspaceOrganization} organizations={organizations} session={session} signOut={signOut} taskKey={route.taskKey} workspace={workspace} workspaces={workspaces} />;

    case "memory-card":
      if (!workspace) return notFound("/dashboard");
      return <SharedMemoryCardDetail accessToken={accessToken} apiAvailable={apiAvailable} cardId={route.cardId} onBack={() => openWorkspace(workspace.workspace.id)} onOpenArtifact={openArtifact} organization={workspaceOrganization} organizations={organizations} session={session} signOut={signOut} workspace={workspace} workspaces={workspaces} />;

    case "workspace":
      if (!workspace) return notFound("/dashboard");
      if (route.landing) return <WorkspaceLanding key={workspace.workspace.id} workspaceId={workspace.workspace.id} />;
      return (
        <SharedWorkspaceDetail
          accessToken={accessToken}
          apiAvailable={apiAvailable}
          onWorkspaceDeleted={(deletedWorkspaceId) => {
            setWorkspaces((current) => current.filter((entry) => entry.workspace.id !== deletedWorkspaceId));
            navigate(organizationPath(workspace.organization_id));
          }}
          onWorkspaceUpdated={(updatedWorkspace) => {
            setWorkspaces((current) => current.map((entry) => (
              entry.workspace.id === updatedWorkspace.id ? { ...entry, workspace: updatedWorkspace } : entry
            )));
          }}
          onNavigate={(section) => navigate(routePath({ name: "workspace", workspaceId: workspace.workspace.id, section }))}
          section={route.section}
          onOpenArtifact={openArtifact}
          onOpenMemoryCard={(cardId) => navigate(routePath({ name: "memory-card", workspaceId: workspace.workspace.id, cardId }))}
          organization={workspaceOrganization}
          organizations={organizations}
          session={session}
          signOut={signOut}
          workspace={workspace}
          workspaces={workspaces}
        />
      );

    case "not-found":
      if (route.workspaceId) return notFound(routePath({ name: "workspace", workspaceId: route.workspaceId, section: "overview" }), { workspace, organization: workspaceOrganization });
      return notFound("/dashboard");

    case "new-organization":
      return <SharedOrganizations apiAvailable={apiAvailable} organizations={organizations} session={session} signOut={signOut} workspaces={workspaces} />;

    case "organization":
      if (!organizations.some((organization) => organization.id === route.organizationId)) return notFound("/orgs");
      return (
        <SharedWorkspaceHome
          accessToken={accessToken}
          apiAvailable={apiAvailable}
          organizations={organizations}
          section={route.section}
          session={session}
          setError={setError}
          setOrganizations={setOrganizations}
          setWorkspaces={setWorkspaces}
          signOut={signOut}
          onOpenWorkspace={(entry) => openWorkspace(entry.workspace.id)}
          workspaces={workspaces}
        />
      );
  }
  };

  // The palette is on every signed-in page; the assistant can be started from it where one is docked.
  return <>
    <TwoStepReminder accessToken={accessToken} />
    <AccountEvents accessToken={accessToken} userId={session.user.id} />
    <PrefetchOnIntent accessToken={accessToken} />
    <ShortcutSheet />
    <PageAnnouncer accessToken={accessToken} route={route} userId={session.user.id} workspaceName={workspace?.workspace.name} />
    {clientPlatform.nativeNotices ? <NoticeWatcher accessToken={accessToken} userId={session.user.id} workspaceIds={workspaces.map((entry) => entry.workspace.id)} /> : null}
    <SettingsScopeContext.Provider value={settingsScopes}>
    <SharedShell
      accessToken={accessToken}
      cairnAdmin={cairnAdminSections(session, organizations).length > 0}
      chatsOnly={route.name === "cairn" || route.name === "cairn-admin"}
      defaultOrganizationId={workspaceOrganization?.id ?? organizations[0]?.id}
      onNavigate={navigate}
      scrollKey={pageKey(route)}
      session={session}
      sidebar={route.name === "cairn" ? <CairnRail accessToken={accessToken} chatId={route.chatId} workspaces={workspaces} /> : route.name === "cairn-admin" ? <CairnRail accessToken={accessToken} chatId={null} workspaces={workspaces} /> : <OrganizationRail organizations={organizations} workspaceId={routedWorkspaceId ?? undefined} workspaces={workspaces} />}
      signOut={signOut}
    >
      <ErrorBoundary onDashboard={() => navigate("/dashboard")} page={pathname} resetKey={pageKey(route)} scope="page">{renderPage()}</ErrorBoundary>
    </SharedShell>
    </SettingsScopeContext.Provider>
    <CairnFloat accessToken={accessToken} currentWorkspaceId={routedWorkspaceId} hidden={route.name === "cairn" || route.name === "cairn-admin"} organizations={organizations} workspaces={workspaces} />
    <NewOrganizationDialog
      accessToken={accessToken}
      onClose={() => setNewOrganization(false)}
      onCreated={(created, first) => {
        setOrganizations((current) => [...current, created]);
        if (first) setWorkspaces((current) => [first, ...current]);
        navigate(organizationPath(created.id));
      }}
      open={newOrganization}
    />
    <NewWorkspaceDialog
      accessToken={accessToken}
      defaultOrganizationId={newWorkspace?.organizationId}
      onClose={() => setNewWorkspace(null)}
      onCreated={(created) => {
        setWorkspaces((current) => [created, ...current]);
        navigate(workspaceHomePath(created.workspace.id));
      }}
      open={newWorkspace !== null}
      organizations={organizations}
    />
    <LocalCapture accessToken={accessToken} workspaces={workspaces} />
    <SearchAnywhere accessToken={accessToken} />
    <CommandPalette accessToken={accessToken} userId={session.user.id} assistantWorkspaceId={(route.name === "workspace" ? route.workspaceId : null) ?? cairnContextWorkspace(workspaces, rememberedCairnWorkspace())?.workspace.id ?? null} canAdministerCairn={cairnAdminSections(session, organizations).length > 0} canAdministerSystem={Boolean(session.is_system_admin || session.is_app_admin)} currentWorkspaceId={workspace ? workspace.workspace.id : null} workspaces={workspaces} />
  </>;
}
