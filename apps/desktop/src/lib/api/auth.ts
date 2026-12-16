// Sign-in, registration, identity providers, e-mail verification and password reset.

import type {
  SharedUser,
  IssuedPasswordReset,
  PasswordResetPreview,
} from "../../types";
import { type TokenResponse, request, storeTokens, writeStorage } from "./core";

export async function registerSharedUser(input: {
  email: string;
  displayName: string;
  password: string;
  /** An invitation for this email: allows the account even when registration is closed. */
  invitationToken?: string;
}): Promise<TokenResponse> {
  const response = await request<TokenResponse>("/v1/auth/register", {
    method: "POST",
    body: JSON.stringify({
      email: input.email,
      display_name: input.displayName,
      password: input.password,
      ...(input.invitationToken ? { invitation_token: input.invitationToken } : {}),
    }),
  });
  storeTokens(response);
  return response;
}

/**
 * Creating an account from the sign-up form. A server that sends mail answers
 * the same for every address (no session, a message to show); one that does
 * not answers with a session.
 */
export async function signUpSharedUser(input: {
  email: string;
  displayName: string;
  password: string;
}): Promise<{ session: TokenResponse } | { message: string }> {
  const response = await request<TokenResponse | { message: string }>("/v1/auth/register", {
    method: "POST",
    body: JSON.stringify({ email: input.email, display_name: input.displayName, password: input.password }),
  });
  if ("access_token" in response) {
    storeTokens(response);
    return { session: response };
  }
  return { message: response.message };
}

export async function loginSharedUser(input: {
  email: string;
  password: string;
  /** The authenticator app's current code or an unused recovery code, when the account has two-step sign-in. */
  mfa_code?: string;
}): Promise<TokenResponse> {
  // The session cookie, when this browser still has one, shows it is one of
  // the account's own devices, which gets past a lockout others caused.
  const response = await request<TokenResponse>("/v1/auth/login", {
    method: "POST",
    // The browser's zone becomes the person's while they have none (V0.11.423).
    body: JSON.stringify({ ...input, time_zone: Intl.DateTimeFormat().resolvedOptions().timeZone }),
  });
  storeTokens(response);
  return response;
}

export type ProviderFlow = { authorization_url: string; state: string; proof: string; expires_in: number };

export type ProviderLink = [issuer: string, linkedAt: string];

/** The enabled sign-in provider's display name (null when the server offers password sign-in only) and whether it replaces passwords. */
/** What this installation calls itself. Public: the sign-in page shows it. */
export type Instance = { name: string; description: string; logo: string | null };

export function fetchInstance(): Promise<Instance> {
  return request<Instance>("/v1/instance");
}

export async function fetchSignInProvider(): Promise<{ name: string | null; enforced: boolean; logoutUrl: string | null }> {
  const answer = await request<{ name: string | null; enforced?: boolean; logout_url?: string | null }>("/v1/auth/identity");
  return { name: answer.name ?? null, enforced: Boolean(answer.name && answer.enforced), logoutUrl: answer.logout_url ?? null };
}

export const PROVIDER_SESSION_KEY = "repomemo-provider-session";

export function startProviderFlow(invitationToken?: string): Promise<ProviderFlow> {
  return request<ProviderFlow>("/v1/auth/identity/start", {
    method: "POST",
    body: JSON.stringify(invitationToken ? { invitation_token: invitationToken } : {}),
  });
}

export function startProviderLink(accessToken: string): Promise<ProviderFlow> {
  return request<ProviderFlow>("/v1/profile/identity", { method: "POST" }, accessToken);
}

export function listProviderLinks(accessToken: string): Promise<{ links: ProviderLink[] }> {
  return request<{ links: ProviderLink[] }>("/v1/profile/identity", {}, accessToken);
}

/** Asks once for the outcome of a provider sign-in: null while the provider page is open or the confirmation code is still to be typed. */
export async function pollProviderFlow(flow: ProviderFlow, keepSession = true, code?: string): Promise<TokenResponse | null> {
  const response = await request<TokenResponse | { status: "pending" | "confirm" }>("/v1/auth/identity/complete", {
    method: "POST",
    body: JSON.stringify({ state: flow.state, proof: flow.proof, ...(code ? { code } : {}) }),
  });
  if (!("access_token" in response)) return null;
  if (keepSession) {
    storeTokens(response);
    writeStorage("localStorage", PROVIDER_SESSION_KEY, "1");
  }
  return response;
}

/** "Forgot your password?": the answer is the same for every address, so it says nothing about who has an account. */
export function requestPasswordResetMail(email: string): Promise<{ message: string }> {
  return request<{ message: string }>("/v1/auth/forgot-password", { method: "POST", body: JSON.stringify({ email }) });
}

/** Uses the link mailed to an address; works signed in or not. */
export function verifyEmailLink(token: string): Promise<{ email: string }> {
  return request<{ email: string }>("/v1/auth/verify-email", { method: "POST", body: JSON.stringify({ token }) });
}

/** Sends the verification link of the signed-in account's address again. */
export function resendEmailVerification(accessToken: string): Promise<{ verified: boolean; sent: boolean }> {
  return request<{ verified: boolean; sent: boolean }>("/v1/profile/email/verify", { method: "POST", body: "{}" }, accessToken);
}

/** Changes the account's address (the password is asked again); it starts unverified. */
export function changeEmailAddress(accessToken: string, input: { email: string; currentPassword: string }): Promise<SharedUser> {
  return request<SharedUser>("/v1/profile/email", { method: "PUT", body: JSON.stringify({ email: input.email, current_password: input.currentPassword }) }, accessToken);
}

/** System administrators: a one-time link that lets the user choose a new password. */
export function issueSharedPasswordReset(accessToken: string, userId: string): Promise<IssuedPasswordReset> {
  return request<IssuedPasswordReset>(`/v1/system/users/${encodeURIComponent(userId)}/password-reset`, { method: "POST" }, accessToken);
}

export function previewSharedPasswordReset(token: string): Promise<PasswordResetPreview> {
  return request<PasswordResetPreview>("/v1/auth/password-reset/preview", { method: "POST", body: JSON.stringify({ token }) });
}

/** Sets the new password and signs this browser in; every other session of the account ends. */
export async function completeSharedPasswordReset(token: string, password: string, mfaCode?: string): Promise<TokenResponse> {
  const response = await request<TokenResponse>("/v1/auth/password-reset", { method: "POST", body: JSON.stringify({ token, password, ...(mfaCode ? { mfa_code: mfaCode } : {}) }) });
  storeTokens(response);
  return response;
}

/** A signed-in session of the account: one device or browser that can still renew its sign-in (V0.11.37). */
export interface SignedInSession {
  id: number;
  renewed_at: string;
  expires_at: string;
  /** The browser asking. */
  current: boolean;
}

export function listSharedSessions(accessToken: string): Promise<SignedInSession[]> {
  return request<SignedInSession[]>("/v1/auth/sessions", {}, accessToken);
}

/** Ends one of the person's own sessions: that device is signed out at its next renewal. */
export function endSharedSession(accessToken: string, sessionId: number): Promise<void> {
  return request<void>(`/v1/auth/sessions/${sessionId}/end`, { method: "POST" }, accessToken);
}
