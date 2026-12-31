import type { Organization, SharedSession, SharedWorkspace } from "../types";
import { CAIRN_ADMIN_SECTIONS, type CairnAdminSection } from "../web/constants";

/** What an organization's owners and admins reach: only what concerns their organizations. The server has the same list. */
const ORGANIZATION_SECTIONS: readonly CairnAdminSection[] = ["organizations", "guardrails", "abilities", "memory", "setup", "usage"];

/** The workspaces whose AI settings a person may change. */
export function administeredWorkspaces<T extends Pick<SharedWorkspace, "role">>(workspaces: T[]): T[] {
  return workspaces.filter((workspace) => workspace.role === "owner" || workspace.role === "admin");
}

/**
 * The sections of the CAIRN administration page a person may open, as the rail and the palette show them (V0.9.73): every one for
 * system, CAIRN and app administrators, those about their organizations for their owners and admins, *Workspaces* for whoever
 * owns or administers one, none for everyone else. The server decides again when the page opens.
 */
export function cairnAdminSections(session: Pick<SharedSession, "is_system_admin" | "is_app_admin" | "is_cairn_admin">, organizations: Pick<Organization, "role" | "guest">[], workspaces: Pick<SharedWorkspace, "role">[] = []): CairnAdminSection[] {
  if (session.is_system_admin || session.is_cairn_admin || session.is_app_admin) return [...CAIRN_ADMIN_SECTIONS];
  const ofOrganizations = organizations.some((organization) => !organization.guest && (organization.role === "owner" || organization.role === "admin")) ? [...ORGANIZATION_SECTIONS] : [];
  return administeredWorkspaces(workspaces).length ? [...ofOrganizations, "workspaces"] : ofOrganizations;
}
