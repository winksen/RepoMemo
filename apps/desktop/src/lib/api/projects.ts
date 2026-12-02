// Projects: named pieces of work inside a workspace (V0.7.1), with an owner, a goal and a target date.

import type { SharedUser } from "../../types";
import { request } from "./core";

/** `active`, `on_hold` or `done`; an archived project has `archived_at` and status `archived`. */
export type ProjectStatus = "active" | "on_hold" | "done" | "archived";

export interface Project {
  id: string;
  workspace_id: string;
  name: string;
  goal: string;
  status: ProjectStatus;
  owner: SharedUser | null;
  created_by: SharedUser | null;
  /** A calendar date (YYYY-MM-DD) stating the intent; no task follows it automatically. */
  target_date: string | null;
  task_count: number;
  open_task_count: number;
  /** The health in the newest update that was not retracted, chosen by the person who wrote it. */
  health: string | null;
  health_updated_at: string | null;
  archived_at: string | null;
  created_at: string;
  updated_at: string;
}

export interface ProjectInput {
  name: string;
  goal: string;
  status?: Exclude<ProjectStatus, "archived">;
  ownerUserId?: string;
  /** `YYYY-MM-DD`, or empty for none. */
  targetDate?: string;
}

/** The body of a project save: only what is set, with an empty owner or date taking it away. */
export function projectBody(input: ProjectInput): Record<string, string> {
  const body: Record<string, string> = { name: input.name, goal: input.goal };
  if (input.status) body.status = input.status;
  if (input.ownerUserId !== undefined) body.owner_user_id = input.ownerUserId;
  if (input.targetDate !== undefined) body.target_date = input.targetDate;
  return body;
}

/** The workspace's projects; the archived ones only when `status` is `archived`. */
export function listSharedProjects(accessToken: string, workspaceId: string, status?: ProjectStatus): Promise<Project[]> {
  return request<Project[]>(`/v1/workspaces/${workspaceId}/projects${status ? `?status=${status}` : ""}`, {}, accessToken);
}

export function getSharedProject(accessToken: string, projectId: string): Promise<Project> {
  return request<Project>(`/v1/projects/${projectId}`, {}, accessToken);
}

export function createSharedProject(accessToken: string, workspaceId: string, input: ProjectInput): Promise<Project> {
  return request<Project>(`/v1/workspaces/${workspaceId}/projects`, { method: "POST", body: JSON.stringify(projectBody(input)) }, accessToken);
}

export function updateSharedProject(accessToken: string, projectId: string, input: ProjectInput): Promise<Project> {
  return request<Project>(`/v1/projects/${projectId}`, { method: "PUT", body: JSON.stringify(projectBody(input)) }, accessToken);
}

/** Archives a project: it leaves the list, keeps its tasks and its history, and can be restored. */
export function archiveSharedProject(accessToken: string, projectId: string): Promise<Project> {
  return request<Project>(`/v1/projects/${projectId}/archive`, { method: "POST" }, accessToken);
}

export function restoreSharedProject(accessToken: string, projectId: string): Promise<Project> {
  return request<Project>(`/v1/projects/${projectId}/restore`, { method: "POST" }, accessToken);
}
