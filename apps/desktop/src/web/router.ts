import { CAIRN_ADMIN_SECTIONS, ORGANIZATION_SECTIONS, SYSTEM_SECTIONS, WORKSPACE_SECTIONS, type CairnAdminSection, type OrganizationSection, type SystemSection, type WorkspaceSection } from "./constants";
import { internalAddress, publicAddress } from "./address";



/** The open page's path as the app writes it, whatever form the address bar shows (see `address.ts`). */
export function currentPathname() {
  return internalAddress(window.location.pathname + window.location.search).split(/[?#]/)[0].replace(/\/+$/, "") || "/";
}

/** The open page's query, with what the public address keeps in its path (a settings section). */
export function currentSearch() {
  return new URL(internalAddress(window.location.pathname + window.location.search), "http://app").search;
}

/** The secret of an invitation or reset link, from the URL fragment. */
export function currentLinkSecret() {
  try { return decodeURIComponent(window.location.hash.replace(/^#/, "")).trim(); } catch { return ""; }
}

export function currentLocation() {
  return `${currentPathname()}${currentSearch()}`;
}

/** Asked before the address changes to `to`; resolves `false` to stay (a form with unsaved changes). */
export type NavigationGuard = (to: string) => Promise<boolean>;
const navigationGuards = new Set<NavigationGuard>();

/** Registers a guard and returns the function that removes it. */
export function addNavigationGuard(guard: NavigationGuard): () => void {
  navigationGuards.add(guard);
  return () => { navigationGuards.delete(guard); };
}

function go(to: string, replace: boolean) {
  window.history[replace ? "replaceState" : "pushState"]({}, "", publicAddress(to));
  window.dispatchEvent(new PopStateEvent("popstate"));
}

/**
 * Moves to `to`. A move the person made (not a `replace`, which is the app redirecting) first
 * asks every registered guard, so a form with unsaved changes can stop it.
 * The browser's back button is not guarded: the address has already changed when the app hears of it.
 */
export function navigate(to: string, replace = false) {
  if (window.location.pathname + window.location.search === publicAddress(to)) return;
  if (replace || navigationGuards.size === 0) { go(to, replace); return; }
  void (async () => {
    for (const guard of [...navigationGuards]) if (!(await guard(to))) return;
    go(to, replace);
  })();
}

/** Everything the address bar can name once someone is signed in. */
export type Route =
  | { name: "dashboard" }
  | { name: "orgs" }
  /** Cairn on a page of its own; `chatId` is the chat that is open, none for a new one. */
  | { name: "cairn"; chatId: string | null }
  | { name: "organization"; organizationId: string; section: OrganizationSection }
  | { name: "new-organization" }
  | { name: "profile" }
  | { name: "notifications" }
  /** The API reference, `/docs/api` (V0.12.157). */
  | { name: "api-reference" }
  | { name: "system"; section: SystemSection }
  /** The CAIRN administration page and one of its sections (V0.9.72). */
  | { name: "cairn-admin"; section: CairnAdminSection }
  | { name: "workspace"; workspaceId: string; section: WorkspaceSection; landing?: true }
  | { name: "artifact"; workspaceId: string; artifactId: string }
  | { name: "memory-card"; workspaceId: string; cardId: string }
  /** A task on its own page, by its key (`T-12`): the address keeps naming it when its title changes (V0.11.9). */
  | { name: "task"; workspaceId: string; taskKey: string }
  /** A project on its own page (V0.11.17). */
  | { name: "project"; workspaceId: string; projectId: string }
  /** An address that names nothing; `workspaceId` is set when it sits under a workspace. */
  | { name: "not-found"; workspaceId: string | null };

function decodePart(part: string): string {
  try { return decodeURIComponent(part); } catch { return part; }
}

/** Reads a pathname (`/spaces/<id>/memory`, `/system/logs`, …) into a route. */
export function parseRoute(pathname: string): Route {
  const parts = pathname.split("/").filter(Boolean).map(decodePart);
  const [first, second, third, fourth] = parts;
  if (parts.length === 0 || (parts.length === 1 && (first === "spaces" || first === "workspaces"))) return { name: "dashboard" };
  if (parts.length === 1) {
    if (first === "dashboard") return { name: "dashboard" };
    if (first === "orgs") return { name: "orgs" };
    if (first === "cairn") return { name: "cairn", chatId: null };
    if (first === "profile") return { name: "profile" };
    if (first === "notifications") return { name: "notifications" };
    if (first === "system") return { name: "system", section: "overview" };
    return { name: "not-found", workspaceId: null };
  }
  if (parts.length === 2 && first === "docs" && second === "api") return { name: "api-reference" };
  if (first === "cairn" && second === "admin") {
    if (parts.length === 2) return { name: "cairn-admin", section: "overview" };
    if (parts.length === 3 && (CAIRN_ADMIN_SECTIONS as readonly string[]).includes(third)) {
      return { name: "cairn-admin", section: third as CairnAdminSection };
    }
    return { name: "not-found", workspaceId: null };
  }
  if (first === "cairn") {
    return parts.length === 2 ? { name: "cairn", chatId: second } : { name: "not-found", workspaceId: null };
  }
  if (first === "orgs") {
    if (parts.length === 2) return second === "new" ? { name: "new-organization" } : { name: "organization", organizationId: second, section: "overview" };
    if (parts.length === 3 && second !== "new" && (ORGANIZATION_SECTIONS as readonly string[]).includes(third)) {
      return { name: "organization", organizationId: second, section: third as OrganizationSection };
    }
    return { name: "not-found", workspaceId: null };
  }
  if (first === "system") {
    if (parts.length === 2 && (SYSTEM_SECTIONS as readonly string[]).includes(second)) {
      return { name: "system", section: second as SystemSection };
    }
    return { name: "not-found", workspaceId: null };
  }
  // `/workspaces/...` is the address these pages had before V0.8.24; it is still read, and rewritten by `legacyRedirect`.
  if (first === "spaces" || first === "workspaces") {
    // No section named: the workspace opens on its template's landing section (`landing` says to look it up).
    if (parts.length === 2) return { name: "workspace", workspaceId: second, section: "overview", landing: true };
    if (parts.length === 3 && (WORKSPACE_SECTIONS as readonly string[]).includes(third)) {
      return { name: "workspace", workspaceId: second, section: third as WorkspaceSection };
    }
    if (parts.length === 4 && third === "artifacts") return { name: "artifact", workspaceId: second, artifactId: fourth };
    if (parts.length === 4 && third === "memory-cards") return { name: "memory-card", workspaceId: second, cardId: fourth };
    if (parts.length === 4 && third === "projects") return { name: "project", workspaceId: second, projectId: fourth };
    if (parts.length === 4 && third === "tasks") return { name: "task", workspaceId: second, taskKey: fourth };
    return { name: "not-found", workspaceId: second };
  }
  return { name: "not-found", workspaceId: null };
}

/** The address that opens a workspace on its landing section: no section named. */
export function workspaceHomePath(workspaceId: string): string {
  return `/spaces/${encodeURIComponent(workspaceId)}`;
}

/** The pathname of a route; the inverse of [`parseRoute`]. */
export function routePath(route: Exclude<Route, { name: "not-found" }>): string {
  const encode = encodeURIComponent;
  switch (route.name) {
    case "dashboard": return "/dashboard";
    case "orgs": return "/orgs";
    case "cairn": return cairnPath(route.chatId);
    case "organization": return organizationPath(route.organizationId, route.section);
    case "new-organization": return "/orgs/new";
    case "profile": return "/profile";
    case "notifications": return "/notifications";
    case "api-reference": return "/docs/api";
    case "system": return `/system/${route.section}`;
    case "cairn-admin": return cairnAdminPath(route.section);
    case "workspace": return `/spaces/${encode(route.workspaceId)}/${route.section}`;
    case "artifact": return `/spaces/${encode(route.workspaceId)}/artifacts/${encode(route.artifactId)}`;
    case "memory-card": return `/spaces/${encode(route.workspaceId)}/memory-cards/${encode(route.cardId)}`;
    case "task": return taskPath(route.workspaceId, route.taskKey);
    case "project": return projectPath(route.workspaceId, route.projectId);
  }
}

/** The address of a task's own page, from its workspace and its key. */
export function taskPath(workspaceId: string, taskKey: string): string {
  return `/spaces/${encodeURIComponent(workspaceId)}/tasks/${encodeURIComponent(taskKey)}`;
}

/** The address of a project's own page. */
export function projectPath(workspaceId: string, projectId: string): string {
  return `/spaces/${encodeURIComponent(workspaceId)}/projects/${encodeURIComponent(projectId)}`;
}

/** The address of an organization's page; its Overview is the organization's address itself. */
export function organizationPath(organizationId: string, section: OrganizationSection = "overview"): string {
  return `/orgs/${encodeURIComponent(organizationId)}${section === "overview" ? "" : `/${section}`}`;
}

/**
 * Where an address of the old shape belongs now (`/workspaces/<id>/...` is `/spaces/<id>/...`, and
 * `/workspaces?organization=<id>` is `/orgs/<id>`), or `null` for an address that is already current.
 */
export function legacyRedirect(pathname: string, search: string): string | null {
  if (pathname !== "/workspaces" && !pathname.startsWith("/workspaces/")) return null;
  if (pathname === "/workspaces") {
    const parameters = new URLSearchParams(search);
    const organization = parameters.get("organization");
    if (organization) return organizationPath(organization);
    if (parameters.get("createOrganization") === "1") return "/orgs/new";
    return "/spaces";
  }
  return `/spaces${pathname.slice("/workspaces".length)}${search}`;
}

/** The address of Cairn's page, with a chat open when one is named. */
/** The address of a section of the CAIRN administration page; Overview is the page's own address. */
export function cairnAdminPath(section: CairnAdminSection): string {
  return section === "overview" ? "/cairn/admin" : `/cairn/admin/${section}`;
}

export function cairnPath(chatId: string | null): string {
  return chatId ? `/cairn/${encodeURIComponent(chatId)}` : "/cairn";
}
