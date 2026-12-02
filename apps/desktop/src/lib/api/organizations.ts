// Organizations, their members and templates, and invitations.

import type {
  Organization,
  OrganizationMember,
  OrganizationRole,
  SharedUser,
  Invitation,
  CreatedInvitation,
  InvitationPreview,
  AcceptedInvitation,
} from "../../types";
import { request } from "./core";

export function listSharedOrganizations(accessToken: string): Promise<Organization[]> {
  return request<Organization[]>("/v1/organizations", {}, accessToken);
}

/** What an organization has besides its name: both optional. An empty string clears one on an update. */
export interface OrganizationProfile { description?: string; icon?: string }

export function createSharedOrganization(accessToken: string, name: string, profile: OrganizationProfile = {}): Promise<Organization> {
  return request<Organization>("/v1/organizations", {
    method: "POST",
    body: JSON.stringify({ name, ...profile }),
  }, accessToken);
}

export function updateSharedOrganization(accessToken: string, organizationId: string, name: string, profile: OrganizationProfile = {}): Promise<Organization> {
  return request<Organization>(`/v1/organizations/${organizationId}`, {
    method: "PUT",
    body: JSON.stringify({ name, ...profile }),
  }, accessToken);
}

export function listSharedOrganizationMembers(accessToken: string, organizationId: string): Promise<OrganizationMember[]> {
  return request<OrganizationMember[]>(`/v1/organizations/${organizationId}/members`, {}, accessToken);
}

export function upsertSharedOrganizationMember(accessToken: string, organizationId: string, input: { email: string; role: OrganizationRole }): Promise<OrganizationMember> {
  return request<OrganizationMember>(`/v1/organizations/${organizationId}/members`, {
    method: "PUT",
    body: JSON.stringify({ email: input.email, role: input.role }),
  }, accessToken);
}

export function removeSharedOrganizationMember(accessToken: string, organizationId: string, userId: string): Promise<void> {
  return request<void>(`/v1/organizations/${organizationId}/members/${userId}`, { method: "DELETE" }, accessToken);
}

export type InvitationTarget = "organization" | "workspace";

/** Creates an invitation link; its secret is returned only now. */
export function createSharedInvitation(accessToken: string, targetType: InvitationTarget, targetId: string, input: { email: string; role: string }): Promise<CreatedInvitation> {
  const base = targetType === "workspace" ? "workspaces" : "organizations";
  return request<CreatedInvitation>(`/v1/${base}/${encodeURIComponent(targetId)}/invitations`, { method: "POST", body: JSON.stringify(input) }, accessToken);
}

export function listSharedInvitations(accessToken: string, targetType: InvitationTarget, targetId: string): Promise<Invitation[]> {
  const base = targetType === "workspace" ? "workspaces" : "organizations";
  return request<Invitation[]>(`/v1/${base}/${encodeURIComponent(targetId)}/invitations`, {}, accessToken);
}

export function revokeSharedInvitation(accessToken: string, invitationId: string): Promise<void> {
  return request<void>(`/v1/invitations/${encodeURIComponent(invitationId)}`, { method: "DELETE" }, accessToken);
}

/** Public: what an invitation link is for. */
export function previewSharedInvitation(token: string): Promise<InvitationPreview> {
  return request<InvitationPreview>("/v1/invitations/preview", { method: "POST", body: JSON.stringify({ token }) });
}

export function acceptSharedInvitation(accessToken: string, token: string): Promise<AcceptedInvitation> {
  return request<AcceptedInvitation>("/v1/invitations/accept", { method: "POST", body: JSON.stringify({ token }) }, accessToken);
}

/** A template an organization saved (V0.6.23): the newest version of one id. */
export interface OrganizationTemplate {
  id: string;
  name: string;
  summary: string;
  version: number;
  saved_by: import("../../types").SharedUser | null;
  saved_at: string;
  note: string;
  versions: number;
}

export interface OrganizationTemplateVersion {
  version: number;
  saved_by: import("../../types").SharedUser | null;
  saved_at: string;
  note: string;
  definition: string;
}

export function listSharedOrganizationTemplates(accessToken: string, organizationId: string): Promise<OrganizationTemplate[]> {
  return request<OrganizationTemplate[]>(`/v1/organizations/${organizationId}/templates`, {}, accessToken);
}

/** Every saved version of one template, newest first, with its file; for the organization's administrators. */
export function getSharedOrganizationTemplateVersions(accessToken: string, organizationId: string, templateId: string): Promise<OrganizationTemplateVersion[]> {
  return request<OrganizationTemplateVersion[]>(`/v1/organizations/${organizationId}/templates/${templateId}/versions`, {}, accessToken);
}

/** Saves a template file as the next version of its id. */
export function saveSharedOrganizationTemplate(accessToken: string, organizationId: string, definition: string, note: string): Promise<OrganizationTemplate> {
  return request<OrganizationTemplate>(`/v1/organizations/${organizationId}/templates`, { method: "PUT", body: JSON.stringify({ definition, note }) }, accessToken);
}
