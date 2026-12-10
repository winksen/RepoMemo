import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { ArchiveImportReport } from "../types";
import { getCurrentWindow } from "@tauri-apps/api/window";

/** Whether this page runs inside the desktop app's window (it then talks to a chosen server through the shell). */
export const isDesktopRuntime = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

/** The server a desktop run talks to; the shell checks every address and lets the window call only that one. */
export const desktopServer = {
  /** The address this run talks to: the one the app was packaged for, else the one saved by an earlier run, or null. */
  current: () => invoke<string | null>("current_server"),
  /** Where the requests for the chosen server go when its certificate is checked by the administrator's own authority (V0.4.55), else null. */
  route: () => invoke<{ proxy: string; token: string } | null>("server_route"),
  /** Whether the app was packaged for one server (V0.4.46), which then cannot be changed. */
  locked: () => invoke<boolean>("server_locked"),
  /** Checks an address and allows the window to call it. Nothing is kept until `remember`. */
  prepare: (address: string) => invoke<string>("prepare_server", { address }),
  /** Keeps the prepared server for the next start. */
  remember: () => invoke<void>("remember_server"),
  /** `local` when this run is on this computer, `server` when it has a team server, null before a choice (V0.11.252). */
  mode: () => invoke<"local" | "server" | null>("connection_mode"),
  /** Keeps *On this computer* for the next start. */
  rememberLocal: () => invoke<void>("remember_local"),
  /** Forgets the server and its session, and restarts the app so it asks again. */
  forget: () => invoke<void>("forget_server"),
};

/** The server the personal edition carries (V0.11.251). Other builds answer that there is none. */
export const localServer = {
  status: () => invoke<{ available: boolean; running: boolean; problem: string | null }>("local_server_status"),
  /** Starts it if it is not running, waits until it answers and points the window at it. Answers its address. */
  start: () => invoke<string>("start_local_server"),
  openLogs: () => invoke<void>("open_local_logs"),
  /** Signs in with the secret the shell keeps (V0.11.254). `password` means the lock is on and one is needed. */
  signIn: (password: string | null) => invoke<"signed-in" | "password">("local_sign_in", { password }),
};

/** A model server that answered on this computer (V0.11.255). */
export type FoundModels = { name: string; kind: "ollama" | "openai_compatible"; base_url: string; models: string[] };

export const localModels = {
  /** Asks Ollama, LM Studio and llama.cpp on their usual loopback ports. */
  probe: () => invoke<FoundModels[]>("probe_local_models"),
};

export type LocalBackupsInfo = { folder: string; missing: boolean; backups: string[]; key_told: boolean };

/** Backups of the personal edition (V0.11.256). */
export const localBackups = {
  info: () => invoke<LocalBackupsInfo>("local_backups"),
  /** Asks for a folder. The server is stopped when one is chosen; reload to start it again. */
  chooseFolder: () => invoke<boolean>("choose_backup_folder"),
  exportKey: () => invoke<boolean>("export_backup_key"),
  keyTold: () => invoke<void>("backup_key_told"),
  /** Stops the server and puts the backup back. `key` is for a backup made on another computer. */
  restore: (name: string, key: string | null) => invoke<string>("restore_local_backup", { name, key }),
};

/** The session's refresh token, kept in the operating system's credential store and nowhere else. */
export const sessionStore = {
  save: (refreshToken: string) => invoke<void>("save_session", { refreshToken }),
  load: () => invoke<string | null>("load_session"),
  clear: () => invoke<void>("clear_session"),
};

/** Opens a web page in the system browser (the window itself never leaves the app). */
export function openExternal(url: string): Promise<void> {
  return invoke<void>("open_external", { url });
}

/** Links that open a new tab in a browser go to the system browser here. */
export function installExternalLinkHandler(): () => void {
  const onClick = (event: MouseEvent) => {
    if (event.defaultPrevented || event.button !== 0) return;
    const anchor = (event.target as Element | null)?.closest?.("a[href]") as HTMLAnchorElement | null;
    if (!anchor || anchor.target !== "_blank") return;
    const href = anchor.href;
    if (!/^https?:/i.test(href)) return;
    event.preventDefault();
    void openExternal(href).catch(() => undefined);
  };
  document.addEventListener("click", onClick);
  return () => document.removeEventListener("click", onClick);
}

/** What the administrator's configuration file (V0.4.47) says, as far as the page needs it. */
export type DesktopSettings = {
  /** What the app is called (the window's title and the page's). */
  name: string | null;
  /** Where a person asks for help. */
  supportUrl: string | null;
  /** A server to offer on the connect screen, when the file names one without locking it. */
  suggestedServer: string | null;
  /** The file that was found. */
  source: string | null;
  /** Why that file cannot be used; when set, nothing in it is obeyed and the app does not connect. */
  problem: string | null;
};

export const desktopSettings = {
  get: () => invoke<DesktopSettings>("desktop_settings"),
};

/**
 * Makes the window's title the page's (V0.4.51): the client names the page it shows in `document.title` ("Platform · Evidence",
 * with the workspace's name), and a window of the app has no tab to show it in, so the title bar does. Returns the way to stop.
 */
export function followPageTitle(): () => void {
  const window_ = getCurrentWindow();
  const apply = () => void window_.setTitle(document.title).catch(() => undefined);
  const observer = new MutationObserver(apply);
  observer.observe(document.head, { childList: true, subtree: true, characterData: true });
  apply();
  return () => observer.disconnect();
}

/** System notifications and the app's badge, through the shell (V0.4.53). */
export const shellNotifier = {
  notify: ({ title, body }: { title: string; body: string }) => invoke<boolean>("notify", { title, body }),
  badge: (count: number) => invoke<void>("set_badge", { count }),
};

/** The bytes of a blob (a webview has `arrayBuffer`; the older readers in a test page do not). */
function readBytes(blob: Blob): Promise<Uint8Array> {
  if (typeof blob.arrayBuffer === "function") return blob.arrayBuffer().then((buffer) => new Uint8Array(buffer));
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => resolve(new Uint8Array(reader.result as ArrayBuffer));
    reader.onerror = () => reject(reader.error);
    reader.readAsArrayBuffer(blob);
  });
}

/**
 * Saves a file through the shell's native save dialog (V0.4.52). The bytes go to the shell as the body of the call, not as JSON, and the
 * name goes in a header as a suggestion the person can change. Answers whether the file was saved (`false`: the person cancelled).
 */
export async function saveThroughShell(blob: Blob, filename: string): Promise<boolean> {
  const bytes = await readBytes(blob);
  const saved = await invoke<string | null>("save_file", bytes, { headers: { "x-file-name": encodeURIComponent(filename) } });
  return saved !== null;
}

/** `repomemo://` links that reach the app (V0.4.54): the shell has already refused what is not the client's own page. */
export const appLinks = {
  /** The page of the link the app was started with, once; `null` when there is none. */
  takePending: () => invoke<string | null>("take_pending_link"),
  /** Calls `onPath` for a link opened while the app runs, and `onRefused` with the reason for one the shell turned away. */
  listen: async (onPath: (path: string) => void, onRefused: (reason: string) => void): Promise<() => void> => {
    const stops = await Promise.all([
      listen<string>("open-path", (event) => onPath(event.payload)),
      listen<string>("open-path-refused", (event) => onRefused(event.payload)),
    ]);
    return () => stops.forEach((stop) => stop());
  },
};

export type TeamSignIn = { needs_code: boolean; origin: string; organizations: { id: string; name: string }[] };

/** Moving a workspace from this computer to a team server (V0.11.258); the shell does the work. */
export const teamMove = {
  signIn: (server: string, email: string, password: string, code: string | null) => invoke<TeamSignIn>("move_sign_in", { server, email, password, code }),
  /** Exports the workspace and asks the team server what importing it would do. */
  check: (workspaceId: string, localToken: string, organizationId: string) => invoke<ArchiveImportReport>("move_check", { workspaceId, localToken, organizationId }),
  send: (organizationId: string) => invoke<ArchiveImportReport>("move_import", { organizationId }),
  /** Signs out of the team server and removes the archive. */
  end: () => invoke<void>("move_end"),
};

/** The tray of the personal edition (V0.11.257). */
export const appTray = {
  /** Calls `onCapture` when the person chooses *Capture…* there. */
  onCapture: (onCapture: () => void) => listen("capture", () => onCapture()),
};

/** An update the shell found and checked the address of (V0.4.56); its signature is checked again before it is installed. */
export type UpdateInfo = { version: string; notes: string | null };

export const appUpdates = {
  /** Who decides whether the app looks: `managed` (the administrator's feed), `optional` (the person's choice) or `off`. */
  mode: () => invoke<"off" | "optional" | "managed">("update_mode"),
  /** Looks for a newer version; `enabled` is the person's choice, which counts for the project's feed only. */
  check: (enabled: boolean) => invoke<UpdateInfo | null>("check_update", { enabled }),
  /** Downloads the update found, checks its signature, installs it and restarts the app. */
  install: () => invoke<void>("install_update"),
};
