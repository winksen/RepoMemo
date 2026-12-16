// The signed-in person: profile, notifications, avatar, personal tokens, onboarding and My work.

import type {
  SharedSession,
  SharedNotification,
  SharedUser,
  UserProfile,
  CollaborationTask,
  PersonalAccessToken,
  CreatedPersonalToken,
} from "../../types";
import { API_URL, currentAccessToken, SharedApiError, type TokenResponse, authFetch, forgetSession, latestToken, refreshedTokens, request, storeTokens } from "./core";
import { avatarCache } from "./system";

export function getSharedSession(accessToken: string): Promise<SharedSession> {
  return request<SharedSession>("/v1/session", {}, accessToken);
}

export function getSharedProfile(accessToken: string): Promise<UserProfile> {
  return request<UserProfile>("/v1/profile", {}, accessToken);
}

export function listSharedProfileTasks(accessToken: string): Promise<CollaborationTask[]> {
  return request<CollaborationTask[]>("/v1/profile/tasks", {}, accessToken);
}

export function listSharedNotifications(accessToken: string): Promise<SharedNotification[]> {
  return request<SharedNotification[]>("/v1/notifications", {}, accessToken);
}

export function markSharedNotificationRead(accessToken: string, notificationId: string): Promise<SharedNotification> {
  return request<SharedNotification>(`/v1/notifications/${notificationId}/read`, { method: "POST" }, accessToken);
}

export function markAllSharedNotificationsRead(accessToken: string): Promise<void> {
  return request<void>("/v1/notifications/read-all", { method: "POST" }, accessToken);
}

/** Sets the person's IANA time zone (V0.11.423); the name is kept as it is. */
export function setProfileTimeZone(accessToken: string, timeZone: string): Promise<SharedUser> {
  return request<SharedUser>("/v1/profile", { method: "PUT", body: JSON.stringify({ time_zone: timeZone }) }, accessToken);
}

export function updateSharedProfile(accessToken: string, displayName: string): Promise<SharedUser> {
  return request<SharedUser>("/v1/profile", {
    method: "PUT",
    body: JSON.stringify({ display_name: displayName }),
  }, accessToken);
}

/** Changes the password. The server ends every other session and returns a fresh one for this tab, which replaces the current tokens. */
export async function changeSharedPassword(accessToken: string, input: { currentPassword: string; newPassword: string; revokeTokens?: boolean }): Promise<void> {
  const response = await request<TokenResponse | null>("/v1/profile/password", {
    method: "POST",
    body: JSON.stringify({ current_password: input.currentPassword, new_password: input.newPassword, revoke_tokens: input.revokeTokens === true }),
  }, accessToken);
  if (response?.access_token) {
    storeTokens(response);
    // Components still hold the old token; route their next requests to the new one.
    refreshedTokens.set(latestToken(accessToken), response.access_token);
  }
}

/** Signs out of every session on every device, this one included; `revokeTokens` also revokes the personal access tokens. */
export async function signOutEverywhere(accessToken: string, revokeTokens = false): Promise<void> {
  await request<void>("/v1/auth/logout-all", { method: "POST", body: JSON.stringify({ revoke_tokens: revokeTokens }) }, accessToken);
  forgetSession();
}

export interface NotificationPreference {
  kind: string;
  label: string;
  /** `both`, `app`, `mail` or `none`. */
  channel: string;
}

export function getNotificationPreferences(accessToken: string): Promise<NotificationPreference[]> {
  return request<NotificationPreference[]>("/v1/profile/notification-preferences", {}, accessToken);
}

export function setNotificationPreference(accessToken: string, kind: string, channel: string): Promise<NotificationPreference[]> {
  return request<NotificationPreference[]>("/v1/profile/notification-preferences", { method: "PUT", body: JSON.stringify({ kind, channel }) }, accessToken);
}

/** The user's picture as an object URL, or null when they have none (or it is not visible to the caller). */
export function fetchSharedAvatar(userId: string): Promise<string | null> {
  const cached = avatarCache.get(userId);
  if (cached) return cached;
  const token = currentAccessToken();
  const pending = (async () => {
    if (!token) return null;
    try {
      const response = await authFetch(`${API_URL}/v1/users/${encodeURIComponent(userId)}/avatar`, {
        headers: { Authorization: `Bearer ${token}` },
      });
      if (response.status !== 200) return null;
      const type = response.headers.get("Content-Type") ?? "";
      if (!/^image\/(png|jpeg|webp)$/.test(type)) return null;
      return URL.createObjectURL(await response.blob());
    } catch {
      return null;
    }
  })();
  avatarCache.set(userId, pending);
  // A failed lookup is retried next time instead of being remembered.
  void pending.then((url) => { if (!url && avatarCache.get(userId) === pending) avatarCache.delete(userId); });
  return pending;
}

const avatarListeners = new Set<(userId: string) => void>();

/** Calls back whenever a picture is replaced or removed in this tab, so shown copies refresh. */
export function onSharedAvatarChanged(listener: (userId: string) => void): () => void {
  avatarListeners.add(listener);
  return () => { avatarListeners.delete(listener); };
}

function forgetAvatar(userId: string) {
  const cached = avatarCache.get(userId);
  avatarCache.delete(userId);
  void cached?.then((url) => { if (url) setTimeout(() => URL.revokeObjectURL(url), 5000); });
  avatarListeners.forEach((listener) => listener(userId));
}

async function sendAvatar(accessToken: string, userId: string, init: RequestInit) {
  const response = await authFetch(`${API_URL}/v1/profile/avatar`, {
    ...init,
    headers: { ...(init.headers as Record<string, string> | undefined), Authorization: `Bearer ${accessToken}`, Accept: "application/json" },
  });
  if (!response.ok) {
    const payload = await response.json().catch(() => null) as { error?: { message?: string } } | null;
    throw new SharedApiError(response.status, payload?.error?.message ?? `The shared API returned ${response.status}.`);
  }
  forgetAvatar(userId);
}

export function uploadSharedAvatar(accessToken: string, userId: string, picture: Blob): Promise<void> {
  return sendAvatar(accessToken, userId, { method: "PUT", body: picture, headers: { "Content-Type": picture.type } });
}

export function deleteSharedAvatar(accessToken: string, userId: string): Promise<void> {
  return sendAvatar(accessToken, userId, { method: "DELETE" });
}

// First-run server setup

export function listPersonalTokens(accessToken: string): Promise<PersonalAccessToken[]> {
  return request<PersonalAccessToken[]>("/v1/profile/tokens", {}, accessToken);
}

/** Creates a personal access token; its secret is returned only now. */
export function createPersonalToken(accessToken: string, input: { name: string; scope: "read" | "write" | "admin" | "system" | "mcp"; expiresInDays: number; workspaceIds?: string[]; currentPassword?: string; mfaCode?: string }): Promise<CreatedPersonalToken> {
  return request<CreatedPersonalToken>("/v1/profile/tokens", {
    method: "POST",
    body: JSON.stringify({ name: input.name, scope: input.scope, expires_in_days: input.expiresInDays, ...(input.workspaceIds ? { workspace_ids: input.workspaceIds } : {}), ...(input.currentPassword ? { current_password: input.currentPassword } : {}), ...(input.mfaCode ? { mfa_code: input.mfaCode } : {}) }),
  }, accessToken);
}

/** Limits a token you own to these workspaces; it cannot be made unlimited again. */
export function limitPersonalTokenWorkspaces(accessToken: string, tokenId: string, workspaceIds: string[]): Promise<void> {
  return request<void>(`/v1/profile/tokens/${encodeURIComponent(tokenId)}/workspaces`, { method: "PUT", body: JSON.stringify({ workspace_ids: workspaceIds }) }, accessToken);
}

export function revokePersonalToken(accessToken: string, tokenId: string): Promise<void> {
  return request<void>(`/v1/profile/tokens/${encodeURIComponent(tokenId)}`, { method: "DELETE" }, accessToken);
}

/** The first-value checklist for this person (V0.6.1): steps derived from what exists, and whether they hid it. */
export function getSharedOnboarding(accessToken: string, workspaceId: string): Promise<import("../../types").WorkspaceOnboarding> {
  return request<import("../../types").WorkspaceOnboarding>(`/v1/workspaces/${workspaceId}/onboarding`, {}, accessToken);
}

/** Hides the checklist for the person (`true`) or shows it again (`false`). */
export async function setSharedOnboardingDismissed(accessToken: string, workspaceId: string, dismissed: boolean): Promise<void> {
  await request<void>(`/v1/workspaces/${workspaceId}/onboarding`, { method: "PUT", body: JSON.stringify({ dismissed }) }, accessToken);
}

/** What waits for the person across their workspaces: assigned tasks, files they own that need review, unread mentions (V0.6.2). */
export function getSharedMyWork(accessToken: string): Promise<import("../../types").MyWork> {
  return request<import("../../types").MyWork>("/v1/profile/work", {}, accessToken);
}
