import type { LiveEvent } from "../types";

/**
 * One set of event streams for all the tabs of a browser (V0.11.46). The tabs of one account elect a leader over a
 * `BroadcastChannel`; it holds every stream any of them wants and relays what arrives. Another takes over when it closes.
 *
 * Followers ask on a timer and the leader answers from its message handler, because a browser slows the timers of a hidden
 * tab far more than the delivery of messages: a quiet leader is only one that left two asks unanswered.
 */

/** How long a tab waits for a leader, or for a better candidate, before it leads. */
export const ELECTION_MS = 300;
/** How often a follower asks whether the leader is still there. */
export const ASK_MS = 5_000;
/** After this long without a word, the leader stops holding a tab's streams. */
export const FORGET_TAB_MS = 180_000;

export type ShareMessage =
  | { t: "want"; from: string; paths: string[] }
  | { t: "claim"; from: string }
  | { t: "leader"; from: string; open: string[] }
  | { t: "bye"; from: string }
  | { t: "event"; from: string; path: string; event: LiveEvent };

export interface ShareChannel {
  postMessage: (message: ShareMessage) => void;
  close: () => void;
  onmessage: ((event: { data: ShareMessage }) => void) | null;
}

/** Holds one stream open until the signal aborts, reconnecting as needed. */
export type StreamRunner = (path: string, onEvent: (event: LiveEvent) => void, onOpen: (open: boolean) => void, signal: AbortSignal) => void;

export interface ShareListener {
  onEvent: (event: LiveEvent) => void;
  onOpen: (open: boolean) => void;
}

export class StreamShare {
  role: "joining" | "follower" | "leader" = "joining";
  private leaderId: string | null = null;
  private hadLeader = false;
  private unanswered = 0;
  private election: ReturnType<typeof setTimeout> | null = null;
  private readonly timer: ReturnType<typeof setInterval>;
  private readonly local = new Map<string, Set<ShareListener>>();
  private readonly remote = new Map<string, { paths: string[]; seen: number }>();
  private readonly running = new Map<string, { controller: AbortController; open: boolean }>();
  private openElsewhere = new Set<string>();

  constructor(
    private readonly id: string,
    private readonly channel: ShareChannel,
    private readonly run: StreamRunner,
    private readonly onEmpty: () => void = () => undefined,
  ) {
    channel.onmessage = (event) => this.receive(event.data);
    this.timer = setInterval(() => this.tick(), ASK_MS);
    this.startElectionLater();
  }

  subscribe(path: string, listener: ShareListener): () => void {
    const listeners = this.local.get(path) ?? new Set<ShareListener>();
    listeners.add(listener);
    this.local.set(path, listeners);
    if (this.role === "leader") {
      this.reconcile();
      listener.onOpen(this.running.get(path)?.open ?? false);
    } else {
      listener.onOpen(this.openElsewhere.has(path));
      this.ask();
    }
    return () => {
      listeners.delete(listener);
      if (listeners.size === 0) this.local.delete(path);
      if (this.local.size === 0) this.close();
      else if (this.role === "leader") this.reconcile();
      else this.ask();
    };
  }

  /** The tab is going away (or into the back-forward cache): hand the streams over. */
  leave() {
    this.stopStreams();
    this.role = "joining";
    this.leaderId = null;
    this.channel.postMessage({ t: "bye", from: this.id });
  }

  /** The tab came back from the back-forward cache. */
  rejoin() {
    this.ask();
    this.startElectionLater();
  }

  private close() {
    this.leave();
    clearInterval(this.timer);
    this.cancelElection();
    this.channel.onmessage = null;
    this.channel.close();
    this.onEmpty();
  }

  private ask() {
    this.channel.postMessage({ t: "want", from: this.id, paths: [...this.local.keys()] });
  }

  private tick() {
    if (this.role === "leader") {
      const old = Date.now() - FORGET_TAB_MS;
      for (const [id, tab] of this.remote) if (tab.seen < old) this.remote.delete(id);
      this.reconcile();
      return;
    }
    if (this.unanswered >= 2) { this.lostLeader(); return; }
    this.unanswered += 1;
    this.ask();
  }

  private lostLeader() {
    this.role = "joining";
    this.leaderId = null;
    this.unanswered = 0;
    this.openElsewhere = new Set();
    this.tellOpen();
    this.elect();
  }

  private startElectionLater() {
    this.cancelElection();
    this.election = setTimeout(() => { this.election = null; this.elect(); }, ELECTION_MS);
  }

  private cancelElection() {
    if (this.election !== null) clearTimeout(this.election);
    this.election = null;
  }

  private elect() {
    if (this.role !== "joining") return;
    this.cancelElection();
    this.channel.postMessage({ t: "claim", from: this.id });
    this.election = setTimeout(() => { this.election = null; this.lead(); }, ELECTION_MS);
  }

  private lead() {
    if (this.role !== "joining") return;
    this.role = "leader";
    this.leaderId = this.id;
    this.remote.clear();
    this.reconcile();
    this.announce();
    // What happened between the last leader and this one reached nobody.
    if (this.hadLeader) this.dispatchAll({ type: "resync" });
    this.hadLeader = true;
  }

  private receive(message: ShareMessage) {
    if (message.from === this.id) return;
    switch (message.t) {
      case "want":
        this.remote.set(message.from, { paths: message.paths, seen: Date.now() });
        if (this.role === "leader") { this.reconcile(); this.announce(); }
        return;
      case "claim":
        if (this.role === "leader") this.announce();
        // The lowest id wins; the others wait for it, and ask again if it never leads.
        else if (message.from < this.id) this.cancelElection();
        return;
      case "leader":
        this.follow(message.from, message.open);
        return;
      case "bye":
        this.remote.delete(message.from);
        if (this.role === "leader") this.reconcile();
        else if (message.from === this.leaderId) this.lostLeader();
        return;
      case "event":
        if (this.role === "follower") this.dispatch(message.path, message.event);
    }
  }

  private follow(leader: string, open: string[]) {
    if (this.role === "leader") {
      // Two leaders: the lower id stays.
      if (leader > this.id) { this.announce(); return; }
      this.stopStreams();
    }
    const changed = this.hadLeader && this.leaderId !== leader;
    const first = this.role !== "follower" || this.leaderId !== leader;
    this.cancelElection();
    this.role = "follower";
    this.leaderId = leader;
    this.hadLeader = true;
    this.unanswered = 0;
    this.openElsewhere = new Set(open);
    this.tellOpen();
    if (first) this.ask();
    if (changed) this.dispatchAll({ type: "resync" });
  }

  private announce() {
    const open = [...this.running].filter(([, stream]) => stream.open).map(([path]) => path);
    this.channel.postMessage({ t: "leader", from: this.id, open });
  }

  private reconcile() {
    const wanted = new Set(this.local.keys());
    for (const tab of this.remote.values()) for (const path of tab.paths) wanted.add(path);
    for (const [path, stream] of this.running) {
      if (!wanted.has(path)) { this.running.delete(path); stream.controller.abort(); }
    }
    for (const path of wanted) {
      if (this.running.has(path)) continue;
      const stream = { controller: new AbortController(), open: false };
      this.running.set(path, stream);
      this.run(path, (event) => {
        if (this.running.get(path) !== stream) return;
        this.dispatch(path, event);
        this.channel.postMessage({ t: "event", from: this.id, path, event });
      }, (open) => {
        if (this.running.get(path) !== stream || stream.open === open) return;
        stream.open = open;
        for (const listener of this.local.get(path) ?? []) listener.onOpen(open);
        this.announce();
      }, stream.controller.signal);
    }
  }

  private stopStreams() {
    const streams = [...this.running.values()];
    this.running.clear();
    for (const stream of streams) stream.controller.abort();
    this.openElsewhere = new Set();
    this.tellOpen();
  }

  private tellOpen() {
    for (const [path, listeners] of this.local) {
      const open = this.openElsewhere.has(path);
      for (const listener of listeners) listener.onOpen(open);
    }
  }

  private dispatch(path: string, event: LiveEvent) {
    for (const listener of [...(this.local.get(path) ?? [])]) listener.onEvent(event);
  }

  private dispatchAll(event: LiveEvent) {
    for (const path of [...this.local.keys()]) this.dispatch(path, event);
  }
}

/** The account an access token belongs to, so tabs signed in to different accounts never share a stream. */
export function accountOfToken(token: string): string | null {
  const payload = token.split(".")[1];
  if (!payload) return null;
  try {
    const claims = JSON.parse(atob(payload.replace(/-/g, "+").replace(/_/g, "/"))) as { sub?: unknown };
    return typeof claims.sub === "string" && claims.sub ? claims.sub : null;
  } catch {
    return null;
  }
}

const shares = new Map<string, StreamShare>();

/** This tab's part in the account's shared streams, or `null` where there is no `BroadcastChannel` and each tab keeps its own. */
export function streamShareFor(token: string, run: StreamRunner): StreamShare | null {
  if (typeof BroadcastChannel === "undefined") return null;
  const account = accountOfToken(token);
  if (!account) return null;
  const existing = shares.get(account);
  if (existing) return existing;
  const channel = new BroadcastChannel(`repomemo-streams-${account}`) as unknown as ShareChannel;
  const id = Math.random().toString(36).slice(2, 12);
  const leave = () => share.leave();
  const back = (event: PageTransitionEvent) => { if (event.persisted) share.rejoin(); };
  const share = new StreamShare(id, channel, run, () => {
    shares.delete(account);
    window.removeEventListener("pagehide", leave);
    window.removeEventListener("pageshow", back);
  });
  window.addEventListener("pagehide", leave);
  window.addEventListener("pageshow", back);
  shares.set(account, share);
  return share;
}
