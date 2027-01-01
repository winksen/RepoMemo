// Git repositories, their files and background jobs.

import type {
  IndexingJobStatus,
  RepoAccessCheck,
  RepoFile,
  RepositoryDetailResponse,
  RepoSettings,
  RepoSource,
  RepositoryList,
} from "../../types";
import { API_URL, authFetch, request } from "./core";

export function listSharedRepositories(accessToken: string, workspaceId: string): Promise<RepositoryList> {
  return request<RepositoryList>(`/v1/workspaces/${workspaceId}/repositories`, {}, accessToken);
}

/** A token for a private remote repository, sent once with the link and never returned. */
export type RepositoryToken = { token?: string; token_username?: string; deploy_key?: string; host_key?: string };

/** The settings as a form sends them: `force` left out keeps the files chosen before. */
type RepoRules = Omit<RepoSettings, "force"> & { force?: string[] };

export function checkSharedRepository(accessToken: string, workspaceId: string, input: { link: string } & RepositoryToken & RepoRules): Promise<RepoAccessCheck> {
  return request<RepoAccessCheck>(`/v1/workspaces/${workspaceId}/repositories/check`, { method: "POST", body: JSON.stringify(input) }, accessToken);
}

export function connectSharedRepository(accessToken: string, workspaceId: string, input: { link: string; name?: string } & RepositoryToken & RepoRules): Promise<{ repository: RepoSource; job: IndexingJobStatus | null }> {
  return request(`/v1/workspaces/${workspaceId}/repositories`, { method: "POST", body: JSON.stringify(input) }, accessToken);
}

/** A folder on the server linked as it is, without git: the repository routes with `folder` (V0.15.63). */
export function checkSharedFolder(accessToken: string, workspaceId: string, link: string): Promise<RepoAccessCheck> {
  return request<RepoAccessCheck>(`/v1/workspaces/${workspaceId}/repositories/check`, { method: "POST", body: JSON.stringify({ link, folder: true }) }, accessToken);
}

export function connectSharedFolder(accessToken: string, workspaceId: string, input: { link: string; name?: string }): Promise<{ repository: RepoSource; job: IndexingJobStatus | null }> {
  return request(`/v1/workspaces/${workspaceId}/repositories`, { method: "POST", body: JSON.stringify({ ...input, folder: true }) }, accessToken);
}

export function updateSharedRepository(accessToken: string, repositoryId: string, input: { name?: string } & RepoRules): Promise<RepoSource> {
  return request<RepoSource>(`/v1/repositories/${repositoryId}`, { method: "PUT", body: JSON.stringify(input) }, accessToken);
}

export function setSharedRepositoryToken(accessToken: string, repositoryId: string, input: { token: string; username?: string }): Promise<RepoSource> {
  return request<RepoSource>(`/v1/repositories/${repositoryId}/token`, { method: "PUT", body: JSON.stringify(input) }, accessToken);
}

export function setSharedRepositoryDeployKey(accessToken: string, repositoryId: string, input: { deploy_key: string; host_key?: string }): Promise<RepoSource> {
  return request<RepoSource>(`/v1/repositories/${repositoryId}/deploy-key`, { method: "PUT", body: JSON.stringify(input) }, accessToken);
}

/** The secret is returned once, when the webhook is made or renewed. */
export function createSharedRepositoryWebhook(accessToken: string, repositoryId: string): Promise<{ secret: string; path: string; url: string | null }> {
  return request(`/v1/repositories/${repositoryId}/webhook`, { method: "POST", body: JSON.stringify({}) }, accessToken);
}

export function deleteSharedRepositoryWebhook(accessToken: string, repositoryId: string): Promise<void> {
  return request<void>(`/v1/repositories/${repositoryId}/webhook`, { method: "DELETE" }, accessToken);
}

export function clearSharedRepositoryToken(accessToken: string, repositoryId: string): Promise<void> {
  return request<void>(`/v1/repositories/${repositoryId}/token`, { method: "DELETE" }, accessToken);
}

export function deleteSharedRepository(accessToken: string, repositoryId: string): Promise<void> {
  return request<void>(`/v1/repositories/${repositoryId}`, { method: "DELETE" }, accessToken);
}

export function syncSharedRepository(accessToken: string, repositoryId: string): Promise<{ repository: RepoSource; job: IndexingJobStatus | null }> {
  return request(`/v1/repositories/${repositoryId}/sync`, { method: "POST" }, accessToken);
}

export function getSharedRepositoryDetail(accessToken: string, repositoryId: string): Promise<RepositoryDetailResponse> {
  return request<RepositoryDetailResponse>(`/v1/repositories/${repositoryId}/detail`, {}, accessToken);
}

export function listSharedRepositoryFiles(accessToken: string, repositoryId: string): Promise<RepoFile[]> {
  return request<RepoFile[]>(`/v1/repositories/${repositoryId}/files`, {}, accessToken);
}

export function cancelSharedJob(accessToken: string, jobId: string): Promise<IndexingJobStatus> {
  return request<IndexingJobStatus>(`/v1/jobs/${jobId}/cancel`, { method: "POST" }, accessToken);
}

export function listSharedWorkspaceJobs(accessToken: string, workspaceId: string, status?: string): Promise<IndexingJobStatus[]> {
  const query = status ? `?status=${encodeURIComponent(status)}` : "";
  return request<IndexingJobStatus[]>(`/v1/workspaces/${workspaceId}/jobs${query}`, {}, accessToken);
}

/** Opens a server-sent-events stream such as `/v1/workspaces/{id}/events`.
 *  Uses fetch rather than `EventSource`, which cannot send the auth header;
 *  an expired token is refreshed like any other request. */
export function openSharedEventStream(path: string, accessToken: string, signal: AbortSignal): Promise<Response> {
  return authFetch(`${API_URL}${path}`, {
    headers: { Accept: "text/event-stream", Authorization: `Bearer ${accessToken}` },
    cache: "no-store",
    signal,
  });
}

// System administration (system administrators only)
