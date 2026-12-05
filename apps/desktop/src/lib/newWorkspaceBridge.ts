import type { SharedWorkspace } from "../types";

const EVENT = "repomemo:new-workspace";

/** Asks the app to open the *New workspace* dialog, with an organization already chosen when one is known. */
export function openNewWorkspace(organizationId?: string) {
  window.dispatchEvent(new CustomEvent<{ organizationId?: string }>(EVENT, { detail: { organizationId } }));
}

/** Listens for `openNewWorkspace`; returns the function that stops listening. */
export function onNewWorkspaceRequest(listener: (organizationId?: string) => void): () => void {
  const handler = (event: Event) => listener((event as CustomEvent<{ organizationId?: string }>).detail?.organizationId);
  window.addEventListener(EVENT, handler);
  return () => window.removeEventListener(EVENT, handler);
}

const CREATED_EVENT = "repomemo:workspace-created";

/** Tells the app about a workspace made outside the dialog, so it lists it and opens it. */
export function openCreatedWorkspace(workspace: SharedWorkspace) {
  window.dispatchEvent(new CustomEvent<SharedWorkspace>(CREATED_EVENT, { detail: workspace }));
}

/** Listens for `openCreatedWorkspace`; returns the function that stops listening. */
export function onWorkspaceCreated(listener: (workspace: SharedWorkspace) => void): () => void {
  const handler = (event: Event) => listener((event as CustomEvent<SharedWorkspace>).detail);
  window.addEventListener(CREATED_EVENT, handler);
  return () => window.removeEventListener(CREATED_EVENT, handler);
}

const ORGANIZATION_EVENT = "repomemo:new-organization";

/** Asks the app to open the *New organization* dialog. */
export function openNewOrganization() {
  window.dispatchEvent(new Event(ORGANIZATION_EVENT));
}

/** Listens for `openNewOrganization`; returns the function that stops listening. */
export function onNewOrganizationRequest(listener: () => void): () => void {
  window.addEventListener(ORGANIZATION_EVENT, listener);
  return () => window.removeEventListener(ORGANIZATION_EVENT, listener);
}
