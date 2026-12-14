import { rememberCairnWorkspace } from "./cairn";
import { ASSISTANT_NAME } from "../lib/assistantName";
import { type KeyboardEvent, useEffect, useMemo, useRef, useState } from "react";
import { useDebounced } from "../lib/useDebounced";
import { useServerState } from "../lib/useServerState";
import { workspaceKeys } from "../lib/queryClient";
import { querySharedArtifacts, searchSharedMemoryCards } from "../lib/sharedApi";
import { onOpenCommandPalette, requestNewNote, sendToAssistant } from "../lib/assistantBridge";
import { readRecents, rememberRecent, type RecentItem } from "../lib/paletteRecents";
import { type ArtifactSummary, type MemoryCardSummary, type SharedWorkspace } from "../types";
import { Dialog, DialogCancel } from "../components/ui/dialog";
import { EmptyState } from "../components/ui/empty-state";
import { SearchField } from "../components/ui/search-field";
import { cairnPath, currentPathname, navigate } from "./router";
import { paletteEntries, type PaletteEntry } from "./paletteEntries";
import { useTemplate } from "./workspace/data";
import { opensPalette } from "../lib/shortcuts";

const CARD_SEARCH_DELAY_MS = 200;
const FILE_SEARCH_LIMIT = 50;

const NO_FILES: ArtifactSummary[] = [];
const NO_CARDS: MemoryCardSummary[] = [];

/**
 * A keyboard command palette (Ctrl or Cmd with K): jump to a workspace, one of
 * its sections, a file, a memory card or a system page, or start an assistant
 * action, without the mouse. Files and memory cards come from the open
 * workspace's searches as the person types, both read with the person's own access.
 */
export function CommandPalette({ accessToken, assistantWorkspaceId, canAdministerCairn = false, canAdministerSystem, currentWorkspaceId, userId = "", workspaces }: {
  accessToken: string;
  /** The workspace CAIRN would work on from here: the open workspace, else the one it worked on last. */
  assistantWorkspaceId: string | null;
  /** The person may open the CAIRN administration page (V0.9.73). */
  canAdministerCairn?: boolean;
  canAdministerSystem: boolean;
  /** The workspace the open page belongs to, if any. */
  currentWorkspaceId: string | null;
  /** Whose recent places are kept; none are kept without it. */
  userId?: string;
  workspaces: SharedWorkspace[];
}) {
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState("");
  const [active, setActive] = useState(0);
  const [recents, setRecents] = useState<RecentItem[]>([]);
  const list = useRef<HTMLUListElement>(null);
  const currentWorkspace = workspaces.find((entry) => entry.workspace.id === currentWorkspaceId);
  const assistantWorkspace = workspaces.find((entry) => entry.workspace.id === assistantWorkspaceId);

  useEffect(() => {
    function onKey(event: globalThis.KeyboardEvent) {
      if (opensPalette(event)) {
        event.preventDefault();
        setOpen((current) => !current);
      }
    }
    window.addEventListener("keydown", onKey);
    const stopListening = onOpenCommandPalette(() => setOpen(true));
    return () => { window.removeEventListener("keydown", onKey); stopListening(); };
  }, []);

  useEffect(() => {
    if (!open) return;
    setQuery("");
    setActive(0);
    // The page you are on is not a place to go back to: the first recent place is the one before it.
    setRecents(readRecents(userId).filter((item) => item.to !== currentPathname()));
  }, [open, userId]);

  // Files are searched by name or path as the person types, whatever the workspace's size. The server
  // takes the longest word; the palette then keeps the files that hold every word.
  const typed = query.trim();
  const settled = useDebounced(typed, CARD_SEARCH_DELAY_MS);
  const word = settled.split(/\s+/).reduce((longest, next) => next.length > longest.length ? next : longest, "");
  const findsFiles = open && Boolean(currentWorkspaceId) && typed !== "" && word !== "";
  const findsCards = open && Boolean(currentWorkspaceId) && typed.length >= 2 && settled.length >= 2;
  const [foundFiles] = useServerState<ArtifactSummary[]>({
    key: workspaceKeys.paletteFiles(currentWorkspaceId ?? "", word),
    fetch: () => querySharedArtifacts(accessToken, currentWorkspaceId!, { query: word, limit: FILE_SEARCH_LIMIT }),
    initial: [],
    enabled: findsFiles,
    keepPrevious: true,
  });
  const [foundCards] = useServerState<MemoryCardSummary[]>({
    key: workspaceKeys.paletteCards(currentWorkspaceId ?? "", settled),
    fetch: () => searchSharedMemoryCards(accessToken, currentWorkspaceId!, settled),
    initial: [],
    enabled: findsCards,
    keepPrevious: true,
  });
  const files = findsFiles ? foundFiles : NO_FILES;
  const cards = findsCards ? foundCards : NO_CARDS;

  const [template] = useTemplate(accessToken, currentWorkspaceId ?? "", open && Boolean(currentWorkspaceId));
  const sections = template?.sections;
  const labels = template?.labels.sections;
  const assistantOrder = template?.assistant.order;
  const entries = useMemo(
    () => paletteEntries({ query, workspaces, assistantWorkspace, currentWorkspace, files, cards, canAdministerSystem, canAdministerCairn, sections, labels, assistantOrder, recents }),
    [query, workspaces, assistantWorkspace, currentWorkspace, files, cards, canAdministerSystem, canAdministerCairn, sections, labels, assistantOrder, recents],
  );
  const activeIndex = Math.min(active, Math.max(entries.length - 1, 0));

  useEffect(() => {
    list.current?.querySelector<HTMLElement>('[aria-selected="true"]')?.scrollIntoView?.({ block: "nearest" });
  }, [activeIndex, entries]);

  function run(entry: PaletteEntry | undefined) {
    if (!entry) return;
    setOpen(false);
    // A place of a workspace is remembered, not a command or a page of the account.
    if (entry.action.kind === "navigate" && entry.workspaceId && !entry.id.startsWith("recent:")) {
      rememberRecent(userId, { id: entry.id, label: entry.label, hint: entry.hint, to: entry.action.to, workspaceId: entry.workspaceId });
    }
    if (entry.action.kind === "navigate") navigate(entry.action.to);
    else if (entry.action.kind === "new-note") {
      requestNewNote(entry.action.workspaceId);
      navigate(entry.action.to);
    } else {
      // CAIRN is a page of its own: go there, on a new chat in the workspace the question is about, and hand it the question.
      if (assistantWorkspaceId) rememberCairnWorkspace(assistantWorkspaceId);
      navigate(cairnPath(null));
      sendToAssistant({ capability: entry.action.capability, message: entry.action.message });
    }
  }

  function onKeyDown(event: KeyboardEvent<HTMLInputElement>) {
    const count = Math.max(entries.length, 1);
    if (event.key === "ArrowDown") { event.preventDefault(); setActive((activeIndex + 1) % count); }
    else if (event.key === "ArrowUp") { event.preventDefault(); setActive((activeIndex - 1 + count) % count); }
    else if (event.key === "Home") { event.preventDefault(); setActive(0); }
    else if (event.key === "End") { event.preventDefault(); setActive(count - 1); }
    else if (event.key === "Enter" && !event.nativeEvent.isComposing) { event.preventDefault(); run(entries[activeIndex]); }
  }

  if (!open) return null;
  let lastGroup = "";
  return <Dialog className="shared-palette" size="lg" footer={<><span className="shared-palette-hint">Ctrl K opens this anywhere · ↑ ↓ move · Enter runs · Esc closes</span><DialogCancel label="Close" onClick={() => setOpen(false)} /></>} onClose={() => setOpen(false)} open title="Command palette">
    <SearchField
      aria-activedescendant={entries[activeIndex] ? `palette-${entries[activeIndex].id}` : undefined}
      aria-autocomplete="list"
      aria-controls="palette-results"
      aria-expanded
      aria-label="Type a command, a workspace, a file or a memory card"
      autoFocus
      clearOnEscape={false}
      onKeyDown={onKeyDown}
      onValueChange={(next) => { setQuery(next); setActive(0); }}
      placeholder={assistantWorkspaceId ? `Go to, search, or ask ${ASSISTANT_NAME}…` : "Go to a workspace, file or page…"}
      role="combobox"
      value={query}
    />
    {entries.length ? <ul aria-label="Results" className="rm-option-list shared-palette-list" id="palette-results" ref={list} role="listbox">
      {entries.map((entry, index) => {
        const heading = entry.group !== lastGroup ? entry.group : null;
        lastGroup = entry.group;
        return <li key={entry.id} role="presentation">
          {heading ? <span className="rm-option-group">{heading}</span> : null}
          <button aria-selected={index === activeIndex} className="rm-option" id={`palette-${entry.id}`} onClick={() => run(entry)} onMouseMove={() => setActive(index)} role="option" tabIndex={-1} type="button">
            <strong>{entry.label}</strong>{entry.hint ? <small>{entry.hint}</small> : null}
          </button>
        </li>;
      })}
    </ul> : <EmptyState className="shared-palette-empty" title={`Nothing matches “${query.trim()}”`} />}
  </Dialog>;
}
