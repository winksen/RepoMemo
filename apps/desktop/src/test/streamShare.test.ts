import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { accountOfToken, ELECTION_MS, StreamShare, type ShareChannel, type ShareMessage, type StreamRunner } from "../lib/streamShare";
import type { LiveEvent } from "../types";

/** Tabs of one browser: a message reaches every other channel. */
function browser() {
  const channels = new Set<ShareChannel>();
  const open = new Map<string, Map<string, (event: LiveEvent) => void>>();
  const gone = new Map<string, () => void>();
  function tab(id: string) {
    const channel: ShareChannel = {
      onmessage: null,
      postMessage: (message: ShareMessage) => { for (const other of channels) if (other !== channel) other.onmessage?.({ data: message }); },
      close: () => { channels.delete(channel); },
    };
    channels.add(channel);
    gone.set(id, () => channels.delete(channel));
    const streams = new Map<string, (event: LiveEvent) => void>();
    open.set(id, streams);
    const run: StreamRunner = (path, onEvent, onOpen, signal) => {
      streams.set(path, onEvent);
      signal.addEventListener("abort", () => streams.delete(path));
      onOpen(true);
    };
    return new StreamShare(id, channel, run);
  }
  const held = () => [...open].flatMap(([id, streams]) => [...streams.keys()].map((path) => `${id}:${path}`)).sort();
  return { tab, held, close: (id: string) => gone.get(id)?.(), emit: (id: string, path: string, event: LiveEvent) => open.get(id)?.get(path)?.(event) };
}

describe("shared event streams", () => {
  beforeEach(() => { vi.useFakeTimers(); });
  afterEach(() => { vi.useRealTimers(); });

  it("keeps one set of streams for five tabs and relays what arrives", () => {
    const web = browser();
    const received: string[] = [];
    for (const id of ["a", "b", "c", "d", "e"]) {
      web.tab(id).subscribe("/v1/profile/events", { onEvent: () => received.push(id), onOpen: () => undefined });
    }
    vi.advanceTimersByTime(ELECTION_MS * 3);
    expect(web.held()).toEqual(["a:/v1/profile/events"]);
    web.emit("a", "/v1/profile/events", { type: "resync" });
    expect(received.sort()).toEqual(["a", "b", "c", "d", "e"]);
  });

  it("hands the streams to another tab when the leader closes", () => {
    const web = browser();
    const quiet = { onEvent: () => undefined, onOpen: () => undefined };
    const leader = web.tab("a");
    leader.subscribe("/v1/profile/events", quiet);
    const resynced: LiveEvent[] = [];
    web.tab("b").subscribe("/v1/workspaces/w1/events", { onEvent: (event) => resynced.push(event), onOpen: () => undefined });
    vi.advanceTimersByTime(ELECTION_MS * 3);
    expect(web.held()).toEqual(["a:/v1/profile/events", "a:/v1/workspaces/w1/events"]);
    leader.leave();
    web.close("a");
    vi.advanceTimersByTime(ELECTION_MS * 3);
    expect(web.held()).toEqual(["b:/v1/workspaces/w1/events"]);
    expect(resynced).toEqual([{ type: "resync" }]);
  });

  it("reads the account from the token, so accounts do not share", () => {
    expect(accountOfToken(`x.${btoa(JSON.stringify({ sub: "u1" }))}.y`)).toBe("u1");
    expect(accountOfToken("token")).toBeNull();
  });
});
