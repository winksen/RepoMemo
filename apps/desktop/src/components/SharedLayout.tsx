import { createContext, type ReactNode, useContext, useEffect, useLayoutEffect, useMemo, useState } from "react";
import { createPortal } from "react-dom";
import { applyWorkspaceColor } from "../web/workspaceColors";
import { ASSISTANT_NAME } from "../lib/assistantName";
import { parseRoute } from "../web/router";
import { rememberCairnWorkspace } from "../web/cairn";
import { NotificationsMenu } from "./NotificationsMenu";
import { UserMenu } from "./UserMenu";
import { Bell, Stack as Layers, Buildings as Building, CaretDown as ChevronDown, MagnifyingGlass as Search, SignOut as Logout, Moon, HardDrives as Server, LockKey as Shield, Sun, UserCircle } from "@phosphor-icons/react";
import type { SharedSession } from "../types";
import { openCommandPalette } from "../lib/assistantBridge";
import { MAIN_CONTENT_ID } from "../web/RouteAnnouncer";
import { Button } from "./ui/button";
import { IconButton } from "./ui/icon-button";
import { Tooltip } from "./ui/tooltip";
import { CreateMenu, startNewWorkspace } from "./CreateMenu";
import { ActionMenu } from "./ui/action-menu";
import { openNewOrganization } from "../lib/newWorkspaceBridge";
import { DesktopServerNote } from "./DesktopServerNote";
import { lastSignIn } from "../lib/signedIn";
import { resolveTheme, setThemeChoice, useResolvedTheme, type Theme } from "../lib/theme";
import { ICON_SIZE } from "./ui/icon";
import { CairnIcon } from "./CairnIcon";

export type { Theme };
export const initialSharedTheme = () => resolveTheme();

/** Under 640 px, Create and the theme fold into this one menu so the header stays one line (V0.11.348). */
function NarrowHeaderMenu({ canCreateOrganization, defaultOrganizationId }: { canCreateOrganization: boolean; defaultOrganizationId?: string }) {
  const next = useResolvedTheme() === "dark" ? "light" : "dark";
  return <ActionMenu className="shared-header-menu" items={[
    { icon: <Layers size={ICON_SIZE.md} />, label: "New workspace", onSelect: () => startNewWorkspace(defaultOrganizationId) },
    ...(canCreateOrganization ? [{ icon: <Building size={ICON_SIZE.md} />, label: "New organization", onSelect: openNewOrganization }] : []),
    { icon: next === "dark" ? <Moon size={ICON_SIZE.md} /> : <Sun size={ICON_SIZE.md} />, label: `Switch to ${next} mode`, onSelect: () => setThemeChoice(next) },
  ]} label="Create and theme" />;
}

export function ThemeToggle({ className = "" }: { className?: string }) {
  const theme = useResolvedTheme();
  const next = theme === "dark" ? "light" : "dark";
  // The page shows the theme from the moment the bar is there, also when it was never chosen.
  useEffect(() => { document.documentElement.dataset.theme = theme; }, [theme]);
  return <IconButton className={`shared-theme-toggle ${className}`.trim()} label={`Switch to ${next} mode`} onClick={() => setThemeChoice(next)} size="sm">
    {theme === "dark" ? <Sun size={ICON_SIZE.md} /> : <Moon size={ICON_SIZE.md} />}
  </IconButton>;
}

/** The elements of the persistent shell that a page's parts are drawn into (see `SharedShell`). */
interface ShellSlots { navigation: HTMLElement | null; content: HTMLElement | null; aside: HTMLElement | null }
const ShellContext = createContext<ShellSlots | null>(null);

/**
 * The frame of every signed-in page: the top bar, the rail and the empty slots of the main area. It is the same
 * for all of them, so `SharedWebApp` keeps ONE copy mounted while the page inside it changes, and moving from page
 * to page redraws only the page, never the bar or the rail (V0.8.25).
 */
function LayoutFrame({ accessToken, cairnAdmin = false, chatsOnly = false, session, sidebar, signOut, onNavigate, defaultOrganizationId, navigation, aside, children, slots }: {
  /** Lets the bell list the notifications in a dropdown; without it (a bare frame) the bell opens their page. */
  accessToken?: string;
  /** On Cairn's pages: the person may open the CAIRN administration, so the rail ends with a button for it. */
  cairnAdmin?: boolean;
  /** The rail holds only what `sidebar` gives it: no Organizations, System, session or server notes (Cairn's page). */
  chatsOnly?: boolean;
  session: SharedSession;
  sidebar: ReactNode;
  signOut: () => void;
  onNavigate: (to: string) => void;
  defaultOrganizationId?: string;
  navigation?: ReactNode;
  aside?: ReactNode;
  children?: ReactNode;
  /** Set in the persistent shell: the page's parts are drawn into these slots instead of being given here. */
  slots?: { setNavigation: (element: HTMLElement | null) => void; setContent: (element: HTMLElement | null) => void; setAside: (element: HTMLElement | null) => void };
}) {
  // On a narrow screen the rail folds away behind a button so the page starts at the top; wide screens always show it.
  const [railOpen, setRailOpen] = useState(false);
  return <div className="shared-home">
    <a className="rm-skip-link" href={`#${MAIN_CONTENT_ID}`} onClick={(event) => { event.preventDefault(); document.getElementById(MAIN_CONTENT_ID)?.focus(); }}>Skip to the page</a>
    <header className="shared-home-header">
      <Button aria-label="Go to dashboard" className="shared-brand" onClick={() => onNavigate("/dashboard")} type="button" variant="secondary"><img alt="RepoMemo" className="shared-brand-full" src="/RM-logofull.svg" /></Button>
      <button aria-label="Open command palette" className="shared-search-bar" onClick={openCommandPalette} type="button"><Search size={ICON_SIZE.md} /><span className="shared-search-bar-text">Search or jump to…</span><kbd>Ctrl K</kbd></button>
      <div className="shared-header-actions">
        <div className="shared-user-menu" aria-label="Account controls" role="group">
          <div className="shared-account-controls">
            <CreateMenu canCreateOrganization={session.can_create_organizations !== false} defaultOrganizationId={defaultOrganizationId} />
            <ThemeToggle />
            <NarrowHeaderMenu canCreateOrganization={session.can_create_organizations !== false} defaultOrganizationId={defaultOrganizationId} />
            {accessToken ? <NotificationsMenu accessToken={accessToken} onNavigate={onNavigate} userId={session.user.id} /> : <IconButton className="shared-notifications-link" label="Notifications" onClick={() => onNavigate("/notifications")} size="sm"><Bell size={ICON_SIZE.md} /></IconButton>}
          </div>
        </div>
      </div>
    </header>
    <div className="shared-home-frame" data-wide={chatsOnly ? "true" : undefined}>
      <aside aria-label="Workspaces and organizations" className="shared-home-rail" data-open={railOpen}>
        <Button aria-controls="shared-rail-body" aria-expanded={railOpen} className="shared-rail-toggle" onClick={() => setRailOpen((open) => !open)} type="button" variant="secondary"><span>Workspaces and organizations</span><ChevronDown size={ICON_SIZE.md} /></Button>
        <div className="shared-rail-body" id="shared-rail-body">{sidebar}{chatsOnly ? (cairnAdmin ? <CairnAdministrationButton onNavigate={onNavigate} /> : null) : <><AdministrationRail onNavigate={onNavigate} showSystem={Boolean(session.is_system_admin || session.is_app_admin)} /><DesktopServerNote signedIn /></>}<UserMenu onNavigate={onNavigate} session={session} signOut={signOut} /></div>
      </aside>
      <main className="shared-home-content" id={MAIN_CONTENT_ID} tabIndex={-1}>
        {slots ? <div className="shared-shell-slot" ref={slots.setNavigation} /> : navigation}
        <div className="shared-layout-body">
          {slots ? <div className="shared-layout-content" ref={slots.setContent} /> : <div className="shared-layout-content">{children}</div>}
          {slots ? <div className="shared-shell-slot" ref={slots.setAside} /> : aside}
        </div>
      </main>
    </div>
  </div>;
}

/**
 * Keeps the frame mounted across pages. The pages below it still render `SharedLayout`, which draws their parts
 * into the frame's slots; the rail comes from here, so it does not blink while a page loads.
 * `scrollKey` changes with the page: the content starts at the top again.
 */
export function SharedShell({ accessToken, cairnAdmin, chatsOnly = false, children, defaultOrganizationId, scrollKey, session, sidebar, signOut, onNavigate }: {
  accessToken?: string;
  cairnAdmin?: boolean;
  chatsOnly?: boolean;
  children: ReactNode;
  defaultOrganizationId?: string;
  scrollKey: string;
  session: SharedSession;
  sidebar: ReactNode;
  signOut: () => void;
  onNavigate: (to: string) => void;
}) {
  const [navigation, setNavigation] = useState<HTMLElement | null>(null);
  const [content, setContent] = useState<HTMLElement | null>(null);
  const [aside, setAside] = useState<HTMLElement | null>(null);
  const slots = useMemo(() => ({ navigation, content, aside }), [navigation, content, aside]);
  useEffect(() => { content?.scrollTo?.({ top: 0 }); }, [content, scrollKey]);
  return <ShellContext.Provider value={slots}>
    <LayoutFrame accessToken={accessToken} cairnAdmin={cairnAdmin} chatsOnly={chatsOnly} defaultOrganizationId={defaultOrganizationId} onNavigate={onNavigate} session={session} sidebar={sidebar} signOut={signOut} slots={{ setNavigation, setContent, setAside }} />
    {children}
  </ShellContext.Provider>;
}

/** A page's frame. Inside the shell it draws the page's parts into the shell's slots; on its own (tests, pages outside the shell) it is the whole frame. */
export function SharedLayout({
  accent = null,
  aside,
  children,
  session,
  sidebar,
  signOut,
  onNavigate,
  workspaceNavigation,
}: {
  /** The workspace colour (`workspaceColorKey`): the tabs and the page take it as their highlight. The rail and the bar keep the app's own. */
  accent?: string | null;
  /** Not used any more (the rail no longer reports the API); kept so existing callers need no change. */
  apiAvailable?: boolean | null;
  /** A section docked on the right of the page content, below the workspace navigation. */
  aside?: ReactNode;
  children: ReactNode;
  session: SharedSession;
  sidebar: ReactNode;
  signOut: () => void;
  onNavigate: (to: string) => void;
  workspaceNavigation?: ReactNode;
}) {
  const slots = useContext(ShellContext);
  useLayoutEffect(() => {
    if (!slots) return;
    const parts = [slots.navigation, slots.content, slots.aside];
    for (const part of parts) applyWorkspaceColor(part, accent);
    return () => { for (const part of parts) applyWorkspaceColor(part, null); };
  }, [slots, accent]);
  if (!slots) return <LayoutFrame aside={aside} navigation={workspaceNavigation} onNavigate={onNavigate} session={session} sidebar={sidebar} signOut={signOut}>{children}</LayoutFrame>;
  return <>
    {slots.navigation && workspaceNavigation ? createPortal(workspaceNavigation, slots.navigation) : null}
    {slots.content ? createPortal(children, slots.content) : null}
    {slots.aside && aside ? createPortal(aside, slots.aside) : null}
  </>;
}

/** Draws `children` into the page area of the shell, for a page that has no frame props of its own (the workspace loader). */
export function ShellContent({ children }: { children: ReactNode }) {
  const slots = useContext(ShellContext);
  if (!slots) return <>{children}</>;
  return slots.content ? createPortal(children, slots.content) : null;
}

/** The bottom of Cairn's rail: a button to the CAIRN administration, styled like the main rail's. */
function CairnAdministrationButton({ onNavigate }: { onNavigate: (to: string) => void }) {
  const inAdmin = window.location.pathname === "/cairn/admin" || window.location.pathname.startsWith("/cairn/admin/");
  return <section aria-label="Administration" className="shared-rail-system">
    <Tooltip content="Administer CAIRN" side="right"><Button aria-current={inAdmin ? "page" : undefined} className={`shared-rail-organization${inAdmin ? " active" : ""}`} onClick={() => onNavigate("/cairn/admin")} type="button" variant="secondary"><CairnIcon size={ICON_SIZE.lg} weight={inAdmin ? "fill" : "regular"} /><span>Administration</span></Button></Tooltip>
  </section>;
}

/** The bottom of the rail: every organization (everyone) and the System pages (administrators). Each is highlighted on its own pages. */
function AdministrationRail({ onNavigate, showSystem }: { onNavigate: (to: string) => void; showSystem: boolean }) {
  const path = window.location.pathname;
  const inOrganizations = path === "/orgs" || path.startsWith("/orgs/");
  const inSystem = path === "/system" || path.startsWith("/system/");
  return <section aria-label="Administration" className="shared-rail-system">
    <Tooltip content="Manage your organizations" side="right"><Button aria-current={inOrganizations ? "page" : undefined} className={`shared-rail-organization${inOrganizations ? " active" : ""}`} onClick={() => onNavigate("/orgs")} type="button" variant="secondary"><Building size={ICON_SIZE.lg} weight={inOrganizations ? "fill" : "regular"} /><span>Organizations</span></Button></Tooltip>
    {showSystem ? <Tooltip content="Administer this server" side="right"><Button aria-current={inSystem ? "page" : undefined} className={`shared-rail-organization${inSystem ? " active" : ""}`} onClick={() => onNavigate("/system/overview")} type="button" variant="secondary"><Server size={ICON_SIZE.lg} weight={inSystem ? "fill" : "regular"} /><span>System</span></Button></Tooltip> : null}
  </section>;
}
