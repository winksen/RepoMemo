// Tasks, checklists and saved searches.

import type {
  ArtifactType,
  CollaborationTask,
  CollaborationTaskPriority,
  CollaborationTaskStatus,
  SavedSearch,
  TaskChecklistItem,
} from "../../types";
import { request } from "./core";

export interface CollaborationTaskInput {
  title: string;
  description: string;
  status: CollaborationTaskStatus;
  priority: CollaborationTaskPriority;
  assigneeUserId?: string;
  artifactId?: string;
  dueAt?: string;
}

export function listSharedCollaborationTasks(accessToken: string, workspaceId: string): Promise<CollaborationTask[]> {
  return request<CollaborationTask[]>(`/v1/workspaces/${workspaceId}/tasks`, {}, accessToken);
}

export function createSharedCollaborationTask(accessToken: string, workspaceId: string, input: CollaborationTaskInput): Promise<CollaborationTask> {
  return request<CollaborationTask>(`/v1/workspaces/${workspaceId}/tasks`, {
    method: "POST",
    body: JSON.stringify({
      title: input.title,
      description: input.description,
      status: input.status,
      priority: input.priority,
      assignee_user_id: input.assigneeUserId || null,
      artifact_id: input.artifactId || null,
      due_at: input.dueAt || null,
    }),
  }, accessToken);
}

export function updateSharedCollaborationTask(accessToken: string, taskId: string, input: CollaborationTaskInput): Promise<CollaborationTask> {
  return request<CollaborationTask>(`/v1/tasks/${taskId}`, {
    method: "PUT",
    body: JSON.stringify({
      title: input.title,
      description: input.description,
      status: input.status,
      priority: input.priority,
      assignee_user_id: input.assigneeUserId || null,
      artifact_id: input.artifactId || null,
      due_at: input.dueAt || null,
    }),
  }, accessToken);
}

export function deleteSharedCollaborationTask(accessToken: string, taskId: string): Promise<void> {
  return request<void>(`/v1/tasks/${taskId}`, { method: "DELETE" }, accessToken);
}

export function listSharedSavedSearches(accessToken: string, workspaceId: string): Promise<SavedSearch[]> { return request<SavedSearch[]>(`/v1/workspaces/${workspaceId}/saved-searches`, {}, accessToken); }

export function createSharedSavedSearch(accessToken: string, workspaceId: string, input: { name: string; query: string; artifactTypes: ArtifactType[]; languages: string[]; sourceIds: string[]; resultLimit: number }): Promise<SavedSearch> { return request<SavedSearch>(`/v1/workspaces/${workspaceId}/saved-searches`, { method: "POST", body: JSON.stringify({ name: input.name, query: input.query, artifact_types: input.artifactTypes, languages: input.languages, source_ids: input.sourceIds, result_limit: input.resultLimit }) }, accessToken); }

export function setSharedSavedSearchSharing(accessToken: string, searchId: string, shared: boolean): Promise<SavedSearch> {
  return request<SavedSearch>(`/v1/saved-searches/${searchId}/sharing`, { method: "PUT", body: JSON.stringify({ shared }) }, accessToken);
}

export function deleteSharedSavedSearch(accessToken: string, searchId: string): Promise<void> { return request<void>(`/v1/saved-searches/${searchId}`, { method: "DELETE" }, accessToken); }

export function listSharedTaskChecklist(accessToken: string, taskId: string): Promise<TaskChecklistItem[]> { return request<TaskChecklistItem[]>(`/v1/tasks/${taskId}/checklist`, {}, accessToken); }

export function createSharedTaskChecklistItem(accessToken: string, taskId: string, body: string): Promise<TaskChecklistItem> { return request<TaskChecklistItem>(`/v1/tasks/${taskId}/checklist`, { method: "POST", body: JSON.stringify({ body }) }, accessToken); }

export function toggleSharedTaskChecklistItem(accessToken: string, itemId: string, completed: boolean): Promise<TaskChecklistItem> { return request<TaskChecklistItem>(`/v1/task-checklist/${itemId}`, { method: "PUT", body: JSON.stringify({ completed }) }, accessToken); }

export function deleteSharedTaskChecklistItem(accessToken: string, itemId: string): Promise<void> { return request<void>(`/v1/task-checklist/${itemId}`, { method: "DELETE" }, accessToken); }
