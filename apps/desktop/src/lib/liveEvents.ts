import { createContext, useContext, useEffect, useMemo, useRef, useState } from "react";
import { currentAccessToken, openSharedEventStream } from "./sharedApi";
import { streamShareFor } from "./streamShare";
import type { LiveEvent } from "../types";

type Listener = (event: LiveEvent) => void;

/** One open event stream that several components can listen to. */
export interface LiveEventHub {
  /** True while the stream is open. Pages keep a slow poll as a fallback
   *  while it is not. */
  connected: boolean;
  subscribe: (listener: Listener) => () => void;
}

/** Waits before reconnecting, longer after each failed attempt. */
const RECONNECT_DELAYS_MS = [1_000, 2_000, 5_000, 10_000, 30_000];

/** The stream of the page being shown, for panels inside it. */
export const LiveEventsContext = createContext<LiveEventHub | null>(null);

/** Holds the stream at `path` until the signal aborts, reconnecting when it ends (the server closes it when the token
 *  expires). After a reconnect, `dispatch` gets a `resync` because events may have been missed in between. */
async function runStream(path: string, token: () => string, dispatch: Listener, setConnected: (open: boolean) => void, signal: AbortSignal) {
  let failures = 0;
  let wasConnected = false;
  while (!signal.aborted) {
    try {
      const response = await openSharedEventStream(path, token(), signal);
      if (!response.ok || !response.body) throw new Error(`Event stream answered ${response.status}`);
      setConnected(true);
      failures = 0;
      if (wasConnected) dispatch({ type: "resync" });
      wasConnected = true;
      await readEventStream(response.body, dispatch, signal);
    } catch {
      failures += 1;
    }
    setConnected(false);
    if (signal.aborted) return;
    const delay = RECONNECT_DELAYS_MS[Math.min(failures, RECONNECT_DELAYS_MS.length - 1)];
    await new Promise<void>((resolve) => {
      const timer = window.setTimeout(resolve, delay);
      signal.addEventListener("abort", () => { window.clearTimeout(timer); resolve(); }, { once: true });
    });
  }
}

/** Keeps an event stream open for as long as the component is mounted. The tabs of one browser share it through one
 *  of them (V0.11.46); without `BroadcastChannel` each tab opens its own. Pass `null` to open nothing. */
export function useLiveEventHub(path: string | null, accessToken: string): LiveEventHub {
  const [connected, setConnected] = useState(false);
  const listeners = useRef(new Set<Listener>());
  // The newest token is used on reconnect without reopening a healthy stream.
  const token = useRef(accessToken);
  token.current = accessToken;

  useEffect(() => {
    if (!path) return;
    const dispatch = (event: LiveEvent) => {
      for (const listener of [...listeners.current]) {
        try { listener(event); } catch { /* one listener must not stop the others */ }
      }
    };
    const share = streamShareFor(token.current, (shared, onEvent, onOpen, signal) => {
      void runStream(shared, () => currentAccessToken() ?? token.current, onEvent, onOpen, signal);
    });
    if (share) {
      const unsubscribe = share.subscribe(path, { onEvent: dispatch, onOpen: setConnected });
      return () => { unsubscribe(); setConnected(false); };
    }
    const controller = new AbortController();
    void runStream(path, () => token.current, dispatch, setConnected, controller.signal);
    return () => { controller.abort(); setConnected(false); };
  }, [path]);

  return useMemo(() => ({
    connected,
    subscribe: (listener: Listener) => {
      listeners.current.add(listener);
      return () => { listeners.current.delete(listener); };
    },
  }), [connected]);
}

/** Calls `listener` for every event of `hub`, or of the page's stream from
 *  `LiveEventsContext` when no hub is given. Returns whether the stream is
 *  open; false when there is none. */
export function useLiveEvents(listener: Listener, hub?: LiveEventHub | null): boolean {
  const contextHub = useContext(LiveEventsContext);
  const source = hub ?? contextHub;
  const latest = useRef(listener);
  latest.current = listener;
  const subscribe = source?.subscribe;
  useEffect(() => subscribe?.((event) => latest.current(event)), [subscribe]);
  return source?.connected ?? false;
}

/**
 * Calls `reload` once a short while after the page's stream reports something
 * that can change what the page shows: a finished job, a resync after a
 * reconnect, or workspace activity whose action matches `actions`. A burst of
 * events costs one reload.
 */
export function useLiveRefresh(reload: () => void, actions: RegExp, delayMs = 1500) {
  const timer = useRef<number | null>(null);
  const latest = useRef(reload);
  latest.current = reload;
  useEffect(() => () => { if (timer.current !== null) window.clearTimeout(timer.current); }, []);
  useLiveEvents((event) => {
    const relevant = event.type === "resync"
      || (event.type === "job" && event.job.status !== "running" && event.job.status !== "pending")
      || (event.type === "activity" && actions.test(event.event.action));
    if (!relevant || timer.current !== null) return;
    timer.current = window.setTimeout(() => {
      timer.current = null;
      latest.current();
    }, delayMs);
  });
}

/**
 * What the server sends becomes a `LiveEvent`. A reader who may not see the activity feed gets a `changed`
 * notice (the action, the kind of subject and, for a file or card they can open, its id); listeners treat it
 * as the activity event it stands for, with no actor, summary or time.
 */
export function fromWire(message: { type?: unknown } & Record<string, unknown>): LiveEvent | null {
  if (!message || typeof message.type !== "string") return null;
  if (message.type !== "changed") return message as unknown as LiveEvent;
  return {
    type: "activity",
    event: {
      id: "",
      workspace_id: "",
      actor: null,
      action: typeof message.action === "string" ? message.action : "",
      subject_type: typeof message.subject_type === "string" ? message.subject_type : "",
      subject_id: typeof message.subject_id === "string" ? message.subject_id : null,
      summary: "",
      created_at: "",
    },
  };
}

/** Reads `event:`/`data:` blocks until the stream ends. Comments (the
 *  server's keep-alives) and blocks without JSON data are ignored. */
async function readEventStream(body: ReadableStream<Uint8Array>, dispatch: Listener, signal: AbortSignal) {
  const reader = body.getReader();
  const decoder = new TextDecoder();
  let buffer = "";
  signal.addEventListener("abort", () => { void reader.cancel().catch(() => undefined); }, { once: true });
  for (;;) {
    const { done, value } = await reader.read();
    if (done) return;
    buffer += decoder.decode(value, { stream: true }).replace(/\r\n?/g, "\n");
    let boundary = buffer.indexOf("\n\n");
    while (boundary >= 0) {
      const block = buffer.slice(0, boundary);
      buffer = buffer.slice(boundary + 2);
      const data = block
        .split("\n")
        .filter((line) => line.startsWith("data:"))
        .map((line) => line.slice(5).replace(/^ /, ""))
        .join("\n");
      if (data) {
        try {
          const event = fromWire(JSON.parse(data) as { type?: unknown } & Record<string, unknown>);
          if (event) dispatch(event);
        } catch { /* not JSON; skip it */ }
      }
      boundary = buffer.indexOf("\n\n");
    }
  }
}
