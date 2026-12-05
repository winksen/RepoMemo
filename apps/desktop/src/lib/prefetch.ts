import { parseRoute, type Route } from "../web/router";
import { queryClient, workspaceKeys } from "./queryClient";
import { getSharedArtifact, getSharedMemoryCard, getSharedReviewQueue, getSharedTaskDetail, getSharedWorkspaceOverview, listSharedFolders, listSharedMemoryCards, listSharedTaskViews } from "./sharedApi";

/**
 * Prefetch on intent (V0.11.51): resting on a link, a tab or a file for a moment asks for the first thing the page behind it
 * reads, so it is there when the click lands. Never on touch, and never for a heavy read such as the map.
 */
export const INTENT_MS = 100;
/** An answer this fresh is not asked for again. */
const FRESH_MS = 30_000;

export interface FirstQuery {
  queryKey: readonly unknown[];
  queryFn: () => Promise<unknown>;
}

/** The first read of the page at `route`, with the key and the call the page itself uses; `null` when there is none to ask early. */
export function firstQuery(route: Route, accessToken: string): FirstQuery | null {
  switch (route.name) {
    case "artifact": return { queryKey: workspaceKeys.artifact(route.workspaceId, route.artifactId), queryFn: () => getSharedArtifact(accessToken, route.artifactId) };
    case "task": return { queryKey: workspaceKeys.taskDetail(route.workspaceId, route.taskKey), queryFn: () => getSharedTaskDetail(accessToken, route.workspaceId, route.taskKey) };
    case "memory-card": return { queryKey: workspaceKeys.memoryCard(route.workspaceId, route.cardId), queryFn: () => getSharedMemoryCard(accessToken, route.cardId) };
    case "workspace": {
      const id = route.workspaceId;
      switch (route.section) {
        case "overview": return { queryKey: workspaceKeys.overview(id), queryFn: () => getSharedWorkspaceOverview(accessToken, id) };
        case "evidence": return { queryKey: workspaceKeys.folders(id), queryFn: () => listSharedFolders(accessToken, id) };
        case "memory": return { queryKey: workspaceKeys.memoryCards(id), queryFn: () => listSharedMemoryCards(accessToken, id) };
        case "review": return { queryKey: workspaceKeys.review(id), queryFn: () => getSharedReviewQueue(accessToken, id) };
        case "tasks": return { queryKey: workspaceKeys.taskViews(id), queryFn: () => listSharedTaskViews(accessToken, id) };
        default: return null;
      }
    }
    default: return null;
  }
}

export function prefetchPath(path: string, accessToken: string) {
  const query = firstQuery(parseRoute(path), accessToken);
  if (query) void queryClient.prefetchQuery({ ...query, staleTime: FRESH_MS });
}

/** The page an element leads to: what it names in `data-prefetch`, or a link of this app. */
function destination(target: EventTarget | null): { element: Element; path: string } | null {
  if (!(target instanceof Element)) return null;
  const element = target.closest("[data-prefetch], a[href]");
  if (!element) return null;
  const named = element.getAttribute("data-prefetch");
  if (named) return { element, path: named };
  if (!(element instanceof HTMLAnchorElement) || element.origin !== window.location.origin) return null;
  return { element, path: element.pathname };
}

/** Listens for a pointer or the keyboard resting on a destination. Returns the way to stop. */
export function watchIntent(run: (path: string) => void, root: Document = document): () => void {
  let timer: number | null = null;
  let resting: Element | null = null;
  let touchedAt = 0;
  const forget = () => {
    if (timer !== null) window.clearTimeout(timer);
    timer = null;
    resting = null;
  };
  const rest = (target: EventTarget | null) => {
    const found = destination(target);
    if (found?.element === resting) return;
    forget();
    if (!found) return;
    resting = found.element;
    timer = window.setTimeout(() => { timer = null; run(found.path); }, INTENT_MS);
  };
  const over = (event: Event) => { if ((event as PointerEvent).pointerType !== "touch") rest(event.target); };
  const out = (event: Event) => {
    const next = (event as PointerEvent).relatedTarget;
    if (resting && !(next instanceof Node && resting.contains(next))) forget();
  };
  const down = (event: Event) => {
    if ((event as PointerEvent).pointerType === "touch") touchedAt = Date.now();
    forget();
  };
  // A tap also focuses what it touches.
  const focus = (event: Event) => { if (Date.now() - touchedAt > 1_000) rest(event.target); };
  const listeners: Array<[string, (event: Event) => void]> = [["pointerover", over], ["pointerout", out], ["pointerdown", down], ["focusin", focus], ["focusout", forget]];
  for (const [type, listener] of listeners) root.addEventListener(type, listener, true);
  return () => {
    forget();
    for (const [type, listener] of listeners) root.removeEventListener(type, listener, true);
  };
}
