// The request core: the server address, the session and its renewal, the error type and the one `request` function every area uses.

import type {
  SharedUser,
} from "../../types";
import { showToast } from "../../components/ui/toast";
import { reportServer, reportSessionEnded } from "../connection";
import { forgetAccount } from "../accountStorage";
import { forgetAvatars } from "./avatarCache";
import { clearAllDrafts } from "../drafts";
import { queryClient } from "../queryClient";
import { openExternal, sessionStore } from "../desktop";
import { browserTransport, type Transport } from "../transport";
import { PROVIDER_SESSION_KEY, fetchSignInProvider } from "./auth";

export let API_URL = (import.meta.env.VITE_REPOMEMO_API_URL ?? "http://127.0.0.1:3020").replace(/\/$/, "");

/** Identifies this client to the server, which lists it under System › Overview. */
let clientName = "web";

const clientHeader = (): [string, string] => ["X-RepoMemo-Client", clientName];

/** The address of the server this client talks to (a live binding: the desktop app sets it once the person has chosen a server). */
export let sharedApiUrl = API_URL;

// Where requests go out (V0.4.44): the one transport (lib/transport.ts). The browser's own `fetch` unless the desktop app
// gave the shell's HTTP client, which is limited to the chosen server and has no cookies. No other `fetch` is used here.
let httpFetch: Transport = browserTransport;

let desktopSession = false;

/** Points the web client at the API the host that serves it names (V0.4.14); an empty address is the page's own host. */
export function configureWebApi(apiUrl: string) {
  API_URL = apiUrl.replace(/\/$/, "");
  sharedApiUrl = API_URL;
}

/**
 * Points this client at a server chosen in the desktop app (V0.2.49). There is no cookie jar there,
 * so the client does not say it is the web app: the server then returns the refresh token in the
 * response, and it is kept in the operating system's credential store instead of the page.
 */
export function configureDesktopApi(serverUrl: string, transport: Transport) {
  // Drafts belong to one server: another one never sees them (V0.6.5).
  if (serverUrl.replace(/\/$/, "") !== API_URL) clearAllDrafts();
  API_URL = serverUrl.replace(/\/$/, "");
  sharedApiUrl = API_URL;
  clientName = "desktop";
  httpFetch = transport;
  desktopSession = true;
}

/** What `/health` answers; the build fields name the exact server (V0.4.3). */
export type SharedHealth = {
  service: string;
  status: string;
  authentication: string;
  setup_required?: boolean;
  version?: string;
  commit?: string;
  built_at?: string;
  image?: string;
  /** Set while nothing can be changed (V0.12.154). */
  read_only?: ReadOnlyMode | null;
};

export type ReadOnlyMode = { reason: string; until?: string | null };

export function getSharedHealth(): Promise<SharedHealth> {
  return request<SharedHealth>("/health");
}

/** The parts of an OpenAPI schema the reference shows. */
export type ApiSchema = {
  $ref?: string;
  type?: string | string[];
  const?: string;
  enum?: string[];
  format?: string;
  description?: string;
  items?: ApiSchema;
  prefixItems?: ApiSchema[];
  additionalProperties?: ApiSchema;
  allOf?: ApiSchema[];
  anyOf?: ApiSchema[];
  properties?: Record<string, ApiSchema>;
  required?: string[];
};
type ApiContent = Record<string, { schema?: ApiSchema }>;
export type ApiOperation = {
  operationId: string;
  tags: string[];
  summary: string;
  description?: string;
  security?: unknown[];
  /** What 1.x keeps: only `public` routes are a promise. */
  "x-stability": "public" | "internal" | "experimental";
  parameters?: Array<{ name: string; in: "path" | "query" | "header"; required: boolean; description?: string; schema: ApiSchema }>;
  requestBody?: { content: ApiContent };
  responses: Record<string, { content?: ApiContent }>;
};
export type ApiDescription = {
  paths: Record<string, Record<string, ApiOperation>>;
  components: { schemas: Record<string, ApiSchema> };
};

/** The OpenAPI description of the server's own API (V0.12.157). */
export function getApiDescription(accessToken: string): Promise<ApiDescription> {
  return request<ApiDescription>("/v1/openapi.json", {}, accessToken);
}

// The access token lives in this page's memory only (V0.11.35): a script that reads browser storage finds none, and a reload
// renews it from the HttpOnly cookie. Before then it was kept in `sessionStorage` under this key, which is cleared once.
const RETIRED_ACCESS_KEY = "repomemo.shared.access-token";
let accessInMemory: string | null = null;
try {
  window.sessionStorage.removeItem(RETIRED_ACCESS_KEY);
} catch {
  // storage unavailable: nothing was kept there
}

/** The access token this page holds, if it has one. */
export function currentAccessToken(): string | null {
  return accessInMemory;
}

/** Holds an access token for this page, or lets it go. Nothing is written to storage. */
export function holdAccessToken(token: string | null) {
  accessInMemory = token;
}

// Before V0.1.68 the refresh token itself was kept here. It now lives in an
// HttpOnly cookie that scripts cannot read; this key only holds the old token
// until it has been exchanged, and `SESSION_MARKER_KEY` records that this
// browser has a session worth renewing.
const REFRESH_STORAGE_KEY = "repomemo.shared.refresh-token";

const SESSION_MARKER_KEY = "repomemo.shared.session";

export function readStorage(storage: "sessionStorage" | "localStorage", key: string): string | null {
  try {
    return window[storage].getItem(key);
  } catch {
    return null;
  }
}

export function writeStorage(storage: "sessionStorage" | "localStorage", key: string, value: string | null) {
  try {
    if (value === null) window[storage].removeItem(key);
    else window[storage].setItem(key, value);
  } catch {
    // storage unavailable; the session simply won't survive a reload
  }
}

export function storeTokens(response: { access_token: string; refresh_token?: string }) {
  holdAccessToken(response.access_token);
  writeStorage("localStorage", SESSION_MARKER_KEY, "1");
  writeStorage("localStorage", REFRESH_STORAGE_KEY, null);
  // The desktop app has no cookie: the refresh token goes to the operating system's credential store.
  if (desktopSession && response.refresh_token) void sessionStore.save(response.refresh_token).catch(() => undefined);
}

// Counts the sessions this page has let go of, so a renewal that was under way when one ended is not kept.
let sessionsEnded = 0;

export function forgetSession(keepStoredToken = false) {
  // Nothing of the account may outlive its session in this tab.
  sessionsEnded += 1;
  refreshedTokens.clear();
  forgetAvatars();
  forgetAccount();
  queryClient.clear();
  clearAllDrafts();
  holdAccessToken(null);
  writeStorage("localStorage", SESSION_MARKER_KEY, null);
  writeStorage("localStorage", REFRESH_STORAGE_KEY, null);
  if (desktopSession && !keepStoredToken) void sessionStore.clear().catch(() => undefined);
}

/**
 * Whether this tab still holds an access token for a session that was ended in another tab. The tabs of one browser share the
 * session marker in `localStorage` and each holds its own access token in memory; signing out removes the marker and that
 * tab's token only, so another tab would otherwise go on with its token until it expired.
 */
export function sessionEndedElsewhere(): boolean {
  return currentAccessToken() !== null
    && readStorage("localStorage", SESSION_MARKER_KEY) === null
    && readStorage("localStorage", REFRESH_STORAGE_KEY) === null;
}

/** Calls `callback` when another tab signs out (or its session ends), so this tab can leave at once instead of at its next request. Returns the way to stop listening. */
export function onSharedSessionEnded(callback: () => void): () => void {
  function listen(event: StorageEvent) {
    if (event.storageArea !== window.localStorage) return;
    if (event.key !== null && event.key !== SESSION_MARKER_KEY) return;
    if (readStorage("localStorage", SESSION_MARKER_KEY) === null) callback();
  }
  window.addEventListener("storage", listen);
  return () => window.removeEventListener("storage", listen);
}

/** Ends the provider's own session too, when the provider has an end-session page: this window leaves for it, the desktop app opens the system browser. */
async function endProviderSession() {
  try {
    const { logoutUrl } = await fetchSignInProvider();
    if (!logoutUrl) return;
    if (desktopSession) await openExternal(logoutUrl);
    else window.location.assign(logoutUrl);
  } catch {
    // The local session is already gone; the provider session simply ends at its own deadline.
  }
}

/** Forgets the local session. Best-effort revokes the refresh token on the server, which also clears the cookie (in the desktop app, the credential store entry). */
export function clearSharedSession() {
  const providerSession = readStorage("localStorage", PROVIDER_SESSION_KEY) !== null;
  writeStorage("localStorage", PROVIDER_SESSION_KEY, null);
  const hadSession = readStorage("localStorage", SESSION_MARKER_KEY) !== null || readStorage("localStorage", REFRESH_STORAGE_KEY) !== null;
  const legacyToken = readStorage("localStorage", REFRESH_STORAGE_KEY);
  // The stored token is read before it is forgotten, so the server can be told to end that session.
  const stored = desktopSession ? sessionStore.load().catch(() => null) : Promise.resolve(null);
  forgetSession(true);
  if (hadSession || desktopSession) {
    void stored
      .then((storedToken) => {
        const token = storedToken ?? legacyToken;
        return httpFetch(`${API_URL}/v1/auth/logout`, {
          method: "POST",
          credentials: "include",
          headers: { "Content-Type": "application/json", ...Object.fromEntries([clientHeader()]) },
          body: JSON.stringify(token ? { refresh_token: token } : {}),
        }).catch(() => undefined);
      })
      .finally(() => { if (desktopSession) void sessionStore.clear().catch(() => undefined); })
      .then(() => (providerSession ? endProviderSession() : undefined));
  }
}

// Callers hold on to the access token they were given; once it is refreshed, requests using the old value are upgraded.
export const refreshedTokens = new Map<string, string>();

let refreshInFlight: Promise<string | null> | null = null;

/**
 * The tabs of one browser share one refresh cookie, and renewing rotates it: two tabs renewing at the same
 * moment would present the same token. They take this lock in turn, so the second presents the cookie the
 * first one received.
 */
const REFRESH_LOCK = "repomemo-refresh";

/** When the server answers 409, another tab renewed a moment ago; asking again presents the new cookie. */
const CONFLICT_RETRIES = 2;

const CONFLICT_DELAY_MS = 300;

async function whileNoOtherTabRenews<T>(work: () => Promise<T>): Promise<T> {
  const locks = typeof navigator === "undefined" ? undefined : navigator.locks;
  if (!locks) return work();
  return (await locks.request(REFRESH_LOCK, work)) as unknown as T;
}

export function latestToken(token: string): string {
  let current = token;
  for (let hops = 0; refreshedTokens.has(current) && hops < 50; hops += 1) current = refreshedTokens.get(current)!;
  return current;
}

/** Trades the session cookie for a new access token. Resolves to null when there is no valid session. */
export function refreshSharedSession(staleAccessToken?: string): Promise<string | null> {
  if (refreshInFlight) return refreshInFlight;
  // A token kept by an earlier version is sent once, so the server can move it into the cookie.
  const legacyToken = desktopSession ? null : readStorage("localStorage", REFRESH_STORAGE_KEY);
  if (!desktopSession && !legacyToken && readStorage("localStorage", SESSION_MARKER_KEY) === null) return Promise.resolve(null);
  const session = sessionsEnded;
  refreshInFlight = (async () => {
    try {
      // In the desktop app the credential store is the only place a session is kept between runs.
      const token = desktopSession ? await sessionStore.load().catch(() => null) : legacyToken;
      if (desktopSession && !token) return null;
      const send = () => httpFetch(`${API_URL}/v1/auth/refresh`, {
        method: "POST",
        credentials: "include",
        headers: { "Content-Type": "application/json", Accept: "application/json", ...Object.fromEntries([clientHeader()]) },
        body: JSON.stringify(token ? { refresh_token: token } : {}),
      });
      const response = await whileNoOtherTabRenews(async () => {
        let reply = await send();
        for (let attempt = 0; reply.status === 409 && attempt < CONFLICT_RETRIES; attempt += 1) {
          await new Promise<void>((resolve) => { window.setTimeout(resolve, CONFLICT_DELAY_MS); });
          reply = await send();
        }
        return reply;
      });
      if (!response.ok) {
        // Only a definitive rejection ends the session; a flaky network keeps it.
        if (response.status === 401) forgetSession();
        return null;
      }
      const tokens = await response.json() as TokenResponse;
      // Signed out while this was under way: the answer is dropped, and the session it opened is ended too.
      if (session !== sessionsEnded) {
        void httpFetch(`${API_URL}/v1/auth/logout`, {
          method: "POST",
          credentials: "include",
          headers: { "Content-Type": "application/json", ...Object.fromEntries([clientHeader()]) },
          body: JSON.stringify(tokens.refresh_token ? { refresh_token: tokens.refresh_token } : {}),
        }).catch(() => undefined);
        return null;
      }
      storeTokens(tokens);
      if (staleAccessToken) refreshedTokens.set(staleAccessToken, tokens.access_token);
      return tokens.access_token;
    } catch {
      return null;
    } finally {
      refreshInFlight = null;
    }
  })();
  return refreshInFlight;
}

function redirectToSignIn() {
  holdAccessToken(null);
  // Someone using the app is told on the page; anyone else goes to sign-in.
  if (window.location.pathname !== "/login" && !reportSessionEnded()) {
    window.location.replace("/login");
  }
}

const UNREACHABLE = "Can't reach the RepoMemo server. It may be restarting; this page keeps trying.";

/** How often an unreachable server is asked again. */
export const RECHECK_MS = 3_000;
let waiting = false;

/** Asks `/health` until the server answers, then reads again everything on screen (V0.14.187). One wait at a time. */
function waitForServer() {
  if (waiting) return;
  waiting = true;
  const later = () => { window.setTimeout(() => void ask(), RECHECK_MS); };
  const ask = async () => {
    const answered = await httpFetch(`${API_URL}/health`).then((response) => response.ok, () => false);
    if (!answered) { reportServer(true); return later(); }
    waiting = false;
    reportServer(false);
    showToast("success", "The server is reachable again.");
    await queryClient.invalidateQueries();
  };
  later();
}

/** Sends a request; one that gets no answer says so in words, not as the browser's "Failed to fetch" (V0.14.186). A cancelled one is left as it is. */
async function send(input: string, init: RequestInit): Promise<Response> {
  try {
    return await httpFetch(input, init);
  } catch (error) {
    if (init.signal?.aborted || (error as { name?: string } | null)?.name === "AbortError") throw error;
    waitForServer();
    throw new SharedApiError(0, UNREACHABLE, "unreachable");
  }
}

/** fetch for authenticated calls. A 401 first tries a silent refresh and one retry; if that fails the session is over, so go straight to sign-in instead of leaving protected content on screen. */
export async function authFetch(input: string, init: RequestInit): Promise<Response> {
  const headers = new Headers(init.headers);
  const bearer = headers.get("Authorization")?.replace(/^Bearer /, "");
  if (!bearer) return send(input, init);

  const token = latestToken(bearer);
  headers.set("Authorization", `Bearer ${token}`);
  headers.set(...clientHeader());
  const response = await send(input, { ...init, headers });
  if (response.status !== 401) return response;

  const refreshed = await refreshSharedSession(token);
  if (!refreshed) {
    redirectToSignIn();
    return response;
  }
  headers.set("Authorization", `Bearer ${refreshed}`);
  const retry = await send(input, { ...init, headers });
  if (retry.status === 401) redirectToSignIn();
  return retry;
}

export class SharedApiError extends Error {
  readonly status: number;
  /** The server's machine-readable reason, such as `mfa_required`. */
  readonly code?: string;
  /** The server's reference for the request (`X-Request-Id`, V0.11.6): System › Logs finds the matching lines by it. */
  readonly requestId?: string;
  /** The whole error body the server sent, for an answer that carries more than a message (a refused task save holds the task as it is now). */
  readonly body?: unknown;

  constructor(status: number, message: string, code?: string, requestId?: string, body?: unknown) {
    super(message);
    this.name = "SharedApiError";
    this.status = status;
    this.code = code;
    this.requestId = requestId;
    this.body = body;
  }
}

export interface TokenResponse {
  access_token: string;
  refresh_token: string;
  token_type: "Bearer";
  expires_in: number;
  user: SharedUser;
}

export async function request<T>(
  path: string,
  options: RequestInit = {},
  accessToken?: string,
  onResponse?: (response: Response) => void,
): Promise<T> {
  const headers = new Headers(options.headers);
  headers.set("Accept", "application/json");
  headers.set(...clientHeader());
  if (options.body) {
    headers.set("Content-Type", "application/json");
  }
  if (accessToken) {
    headers.set("Authorization", `Bearer ${accessToken}`);
  }

  // Credentials: the session cookie travels to the API, which may sit on another port of the same site.
  const response = await authFetch(`${API_URL}${path}`, { ...options, headers, credentials: "include" });
  onResponse?.(response);
  const payload = await response.json().catch(() => null) as { error?: { message?: string; code?: string } } | T | null;
  if (!response.ok) {
    const detail = payload && typeof payload === "object" && "error" in payload ? payload.error : null;
    throw new SharedApiError(response.status, detail?.message ?? `The shared API returned ${response.status}.`, detail?.code, response.headers.get("X-Request-Id") ?? undefined, payload);
  }
  return payload as T;
}

export async function requestText(path: string, accessToken: string): Promise<string> {
  const response = await authFetch(`${API_URL}${path}`, {
    headers: { Accept: "text/markdown", Authorization: `Bearer ${accessToken}` },
  });
  if (!response.ok) {
    const payload = await response.json().catch(() => null) as { error?: { message?: string } } | null;
    throw new SharedApiError(response.status, payload?.error?.message ?? `The shared API returned ${response.status}.`);
  }
  return response.text();
}
