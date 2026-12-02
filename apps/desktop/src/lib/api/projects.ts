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

/** A decision (memory card) or a file a project's brief cites; the title is read each time and `available` is false once it is gone. */
export interface ProjectReference {
  id: string;
  project_id: string;
  kind: "memory_card" | "evidence";
  target_id: string;
  title: string | null;
  available: boolean;
  note: string;
  added_by: SharedUser | null;
  created_at: string;
}

export interface ProjectBrief {
  project: Project;
  references: ProjectReference[];
}

export function getSharedProjectBrief(accessToken: string, projectId: string): Promise<ProjectBrief> {
  return request<ProjectBrief>(`/v1/projects/${projectId}/brief`, {}, accessToken);
}

/** Cites a decision or a file in a project's brief, by reference: no text is copied. */
export function addSharedProjectReference(accessToken: string, projectId: string, input: { kind: "memory_card" | "evidence"; targetId: string; note?: string }): Promise<ProjectReference> {
  return request<ProjectReference>(`/v1/projects/${projectId}/references`, { method: "POST", body: JSON.stringify({ kind: input.kind, target_id: input.targetId, note: input.note ?? "" }) }, accessToken);
}

export function removeSharedProjectReference(accessToken: string, projectId: string, referenceId: string): Promise<void> {
  return request<void>(`/v1/projects/${projectId}/references/${referenceId}`, { method: "DELETE" }, accessToken);
}

/** The backlinks of a card or a file: the projects whose brief cites it. */
export function listSharedProjectsCiting(accessToken: string, workspaceId: string, kind: "memory_card" | "evidence", targetId: string): Promise<Project[]> {
  return request<Project[]>(`/v1/workspaces/${workspaceId}/projects/citing?kind=${kind}&target_id=${encodeURIComponent(targetId)}`, {}, accessToken);
}

/** A named, dated group of a project's tasks (V0.7.7). The counts say what they count, and a date never moves a task. */
export interface Milestone {
  id: string;
  project_id: string;
  workspace_id: string;
  name: string;
  description: string;
  due_date: string | null;
  /** `all_tasks` (complete when it has tasks and all are done) or `manual` (a person marks it complete). */
  completion_rule: "all_tasks" | "manual";
  completed: boolean;
  completed_at: string | null;
  task_count: number;
  done_count: number;
  remaining_count: number;
  overdue_task_count: number;
  overdue: boolean;
  explanation: string;
  created_at: string;
  updated_at: string;
}

export interface MilestoneInput {
  name: string;
  description: string;
  /** `YYYY-MM-DD`, or empty for none. */
  dueDate: string;
  completionRule: "all_tasks" | "manual";
}

function milestoneBody(input: MilestoneInput) {
  return JSON.stringify({ name: input.name, description: input.description, due_date: input.dueDate || null, completion_rule: input.completionRule });
}

export function listSharedMilestones(accessToken: string, projectId: string): Promise<Milestone[]> {
  return request<Milestone[]>(`/v1/projects/${projectId}/milestones`, {}, accessToken);
}

export function createSharedMilestone(accessToken: string, projectId: string, input: MilestoneInput): Promise<Milestone> {
  return request<Milestone>(`/v1/projects/${projectId}/milestones`, { method: "POST", body: milestoneBody(input) }, accessToken);
}

/** Changes a milestone, its date included: the date moves no task. */
export function updateSharedMilestone(accessToken: string, milestoneId: string, input: MilestoneInput): Promise<Milestone> {
  return request<Milestone>(`/v1/milestones/${milestoneId}`, { method: "PUT", body: milestoneBody(input) }, accessToken);
}

export function deleteSharedMilestone(accessToken: string, milestoneId: string): Promise<void> {
  return request<void>(`/v1/milestones/${milestoneId}`, { method: "DELETE" }, accessToken);
}

export function completeSharedMilestone(accessToken: string, milestoneId: string): Promise<Milestone> {
  return request<Milestone>(`/v1/milestones/${milestoneId}/complete`, { method: "POST" }, accessToken);
}

export function reopenSharedMilestone(accessToken: string, milestoneId: string): Promise<Milestone> {
  return request<Milestone>(`/v1/milestones/${milestoneId}/reopen`, { method: "POST" }, accessToken);
}

export type ProjectHealth = "on_track" | "at_risk" | "blocked";

export interface ProjectSnapshot {
  task_count: number;
  done_count: number;
  open_count: number;
  blocked_count: number;
  overdue_count: number;
  milestones: Array<{ id: string; name: string; due_date: string | null; completed: boolean; overdue: boolean; done_count: number; task_count: number }>;
}

/** What an update points at: a milestone or task of the project, or a file or a memory card. */
export interface ProjectUpdateLink {
  kind: "milestone" | "task" | "evidence" | "memory_card";
  target_id: string;
  label: string;
  title: string | null;
  available: boolean;
}

/** A status update written by a person: the health is their choice and the product never picks it. */
export interface ProjectUpdate {
  id: string;
  project_id: string;
  author: SharedUser | null;
  health: ProjectHealth;
  summary: string;
  reason: string;
  snapshot: ProjectSnapshot;
  changes: string[];
  links: ProjectUpdateLink[];
  created_at: string;
  retracted_at: string | null;
  retracted_by: SharedUser | null;
}

/** What the product offers someone about to write an update: counts, open blockers and the previous update. It carries no health. */
export interface ProjectUpdateDraft {
  snapshot: ProjectSnapshot;
  open_blockers: Array<{ id: string; key: string; title: string; status: string }>;
  previous: ProjectUpdate | null;
  note: string;
}

export interface ProjectUpdateInput {
  health: ProjectHealth;
  summary: string;
  reason: string;
  milestoneIds: string[];
  taskIds: string[];
}

export function getSharedProjectUpdateDraft(accessToken: string, projectId: string): Promise<ProjectUpdateDraft> {
  return request<ProjectUpdateDraft>(`/v1/projects/${projectId}/update-draft`, {}, accessToken);
}

/** The project's updates, newest first; the retracted ones too when asked. */
export function listSharedProjectUpdates(accessToken: string, projectId: string, includeRetracted: boolean): Promise<ProjectUpdate[]> {
  return request<ProjectUpdate[]>(`/v1/projects/${projectId}/updates${includeRetracted ? "?include=retracted" : ""}`, {}, accessToken);
}

export function publishSharedProjectUpdate(accessToken: string, projectId: string, input: ProjectUpdateInput): Promise<ProjectUpdate> {
  return request<ProjectUpdate>(`/v1/projects/${projectId}/updates`, {
    method: "POST",
    body: JSON.stringify({ health: input.health, summary: input.summary, reason: input.reason, milestone_ids: input.milestoneIds, task_ids: input.taskIds }),
  }, accessToken);
}

/** Retracts an update: it stays on record, marked as retracted. */
export function retractSharedProjectUpdate(accessToken: string, updateId: string): Promise<ProjectUpdate> {
  return request<ProjectUpdate>(`/v1/project-updates/${updateId}/retract`, { method: "POST" }, accessToken);
}
