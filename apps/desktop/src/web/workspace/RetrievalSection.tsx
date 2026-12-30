import { type FormEvent, type KeyboardEvent, useEffect, useRef, useState } from "react";
import { DetailLayout } from "../../components/ui/detail-layout";
import { FilterChips, FilterMenu } from "../../components/ui/filter-menu";
import { navigate } from "../router";
import { SearchChecksPanel } from "../../components/SearchChecksPanel";
import { SearchHealthPanel } from "../../components/SearchHealthPanel";
import { SearchPinsPanel } from "../../components/SearchPinsPanel";
import { SearchFeedbackPanel } from "../../components/SearchFeedbackPanel";
import { BookIcon as Book, BrainIcon as Brain, CodeIcon as Code, MagnifyingGlassIcon as Search, TrashIcon as Trash } from "@phosphor-icons/react";
import { addSharedSearchPin, listSharedSearchPins, getSharedSearchReading, openSharedSearchPin, createSharedSavedSearch, deleteSharedSavedSearch, searchSharedMemoryCards, searchSharedSymbols, getSharedSymbolUsages, getSharedSearchObstacles, getSharedSearchCounts, getSharedSearchHistory, listSharedSearchAlerts, setSharedSearchAlert, clearSharedSearchHistory, getSharedSearchSuggestion, searchSharedWorkspace, setSharedSavedSearchSharing } from "../../lib/sharedApi";
import { type ArtifactType, type MemoryCardSummary, type SymbolSearchResult, type SymbolUsage, type SavedSearch, type SearchPin, type SearchCounts, type SearchHistory, type SearchReading, type SearchResult } from "../../types";
import { Badge } from "../../components/ui/badge";
import { Button } from "../../components/ui/button";
import { PanelHeading } from "../../components/ui/panel-heading";
import { Pagination, paginate } from "../../components/ui/pagination";
import { Dropdown } from "../../components/ui/dropdown";
import { EmptyState } from "../../components/ui/empty-state";
import { SearchFeedbackButton } from "../../components/SearchFeedbackButton";
import { Field } from "../../components/ui/field";
import { IconButton } from "../../components/ui/icon-button";
import { Input } from "../../components/ui/input";
import { SearchField } from "../../components/ui/search-field";
import { Textarea } from "../../components/ui/textarea";
import { RETRIEVAL_STATES, type RetrievalState } from "../constants";
import { apiMessage, artifactTypeLabel, citationLines } from "../format";
import { askCairn } from "../askCairn";
import { SearchHitCard } from "../SearchHitCard";
import type { WorkspaceSearch } from "../../lib/api/evidence";
import { useCapabilities, useFolders, useGlossaryTerms, useRetrievalFacets, useSavedSearches, useTasks, useTemplate } from "./data";
import { retrievalChips } from "../templateAssistant";
import { completeFilter, type FilterValues, takeFilters } from "../typedFilters";
import { useTaskLabels } from "../TaskLabels";
import { resultsCsv, resultsMarkdown } from "../../lib/resultsExport";
import { saveBlob } from "../../lib/saveBlob";
import { ResultActions } from "./ResultActions";
import { ResultPreview } from "./ResultPreview";
import { type WorkspacePage, sectionState } from "./page";
import { ICON_SIZE } from "../../components/ui/icon";
import { showToast } from "../../components/ui/toast";
import { queryClient, workspaceKeys } from "../../lib/queryClient";
import { useDebounced } from "../../lib/useDebounced";
import { submitHint } from "../../lib/submitShortcut";

/** The chips of the filters whose typed name is another. */
const FILTER_KEYS: Record<string, string> = { lang: "language", from: "source", in: "folder", by: "author" };
/** What each filter is when it is off, where that is not empty. */
const NO_FILTER: Record<string, string> = { type: "all", lang: "all", in: "all", from: "all", label: "all", has: "all", is: "all" };
/** What a file may have beside it, for `has:`. */
const HOLDINGS = [{ label: "comments", value: "comments" }, { label: "tasks", value: "tasks" }, { label: "cards", value: "cards" }];
/** How many memory cards a search shows above its passages. */
const MEMORY_HITS = 5;
/** Results shown while someone types, after this pause and from this many letters. */
const TYPING = { results: 5, pause: 400, letters: 3 };

export function RetrievalSection({ page }: { page: WorkspacePage }) {
  const { accessToken, workspace, workspaceId, canWrite, isSubmitting, setIsSubmitting, setError, onOpenArtifact, onOpenMemoryCard } = page;
  const useS = sectionState(page.store, "retrieval");
  const urlFilters = new URLSearchParams(window.location.search);
  const initialUrlSearch = useRef(urlFilters.has("q"));
  const [semanticAvailable, setSemanticAvailable] = useState<boolean | null>(null);
  const [searchTimedOut, setSearchTimedOut] = useState(false);
  const [searchError, setSearchError] = useState<string | null>(null);
  const [isSearching, setIsSearching] = useState(false);
  const [searchedFor, setSearchedFor] = useState("");
  /** The results on the page are the first few for what is being typed. */
  const [isFirst, setIsFirst] = useState(false);
  const [obstacles, setObstacles] = useState<{ filters: string[]; words: string[] } | null>(null);
  const [passages, setPassages] = useState<Record<string, SearchResult[]>>({});
  const [counts, setCounts] = useState<SearchCounts | null>(null);
  /** The results ticked for one change, by their passage. */
  const [ticked, setTicked] = useState<string[]>([]);
  const lastSearch = useRef<WorkspaceSearch | null>(null);
  const searchBox = useRef<HTMLFormElement>(null);
  const [reading, setReading] = useState<SearchReading | null>(null);
  const [pins, setPins] = useState<SearchPin[]>([]);
  const [previewed, setPreviewed] = useState<SearchResult | null>(null);
  const [readAs, setReadAs] = useState<string | null>(null);
  const [didYouMean, setDidYouMean] = useState<string | null>(null);
  const [memoryHits, setMemoryHits] = useState<MemoryCardSummary[]>([]);
  const searchAbort = useRef<AbortController | null>(null);
  useEffect(() => () => searchAbort.current?.abort(), []);
  const [resultsPage, setResultsPage] = useS("resultsPage", 0);
  const [results, setResults] = useS<SearchResult[]>("results", []);
  const [query, setQuery] = useS("query", urlFilters.get("q") ?? "");
  const [history, setHistory] = useState<SearchHistory>({ recent: [], frequent: [] });
  const emptyBox = !query.trim();
  // Read when the box is empty, so a search just made is among them.
  useEffect(() => {
    if (!emptyBox) return;
    let current = true;
    void getSharedSearchHistory(accessToken, workspaceId).then((next) => { if (current) setHistory(next); }).catch(() => {});
    return () => { current = false; };
  }, [accessToken, workspaceId, emptyBox]);
  const [retrievalArtifactType, setRetrievalArtifactType] = useS<ArtifactType | "all">("retrievalArtifactType", (urlFilters.get("type") ?? "all") as ArtifactType | "all");
  const [retrievalLanguage, setRetrievalLanguage] = useS("retrievalLanguage", urlFilters.get("language") ?? "all");
  const [retrievalSourceId, setRetrievalSourceId] = useS("retrievalSourceId", urlFilters.get("source") ?? "all");
  const [retrievalState, setRetrievalState] = useS<RetrievalState>("retrievalState", (Object.prototype.hasOwnProperty.call(RETRIEVAL_STATES, urlFilters.get("state") ?? "") ? urlFilters.get("state") : "current") as RetrievalState);
  const [retrievalFolderId, setRetrievalFolderId] = useS("retrievalFolderId", urlFilters.get("folder") ?? "all");
  const [retrievalAfter, setRetrievalAfter] = useS("retrievalAfter", urlFilters.get("after") ?? "");
  const [retrievalBefore, setRetrievalBefore] = useS("retrievalBefore", urlFilters.get("before") ?? "");
  const [retrievalAuthor, setRetrievalAuthor] = useS("retrievalAuthor", urlFilters.get("author") ?? "");
  const [retrievalLabel, setRetrievalLabel] = useS("retrievalLabel", urlFilters.get("label") ?? "all");
  const [retrievalName, setRetrievalName] = useS("retrievalName", urlFilters.get("name") ?? "");
  const [retrievalHas, setRetrievalHas] = useS("retrievalHas", HOLDINGS.some((one) => one.value === urlFilters.get("has")) ? urlFilters.get("has")! : "all");
  const [labels] = useTaskLabels(accessToken, workspaceId);
  const [writtenAfter, setWrittenAfter] = useS("writtenAfter", urlFilters.get("written_after") ?? "");
  const [writtenBefore, setWrittenBefore] = useS("writtenBefore", urlFilters.get("written_before") ?? "");
  const [symbolQuery, setSymbolQuery] = useS("symbolQuery", "");
  const [symbolResults, setSymbolResults] = useS<SymbolSearchResult[] | null>("symbolResults", null);
  /** The files that name the symbol someone asked about (V0.14.69). */
  const [symbolUsages, setSymbolUsages] = useS<{ id: string; files: SymbolUsage[] } | null>("symbolUsages", null);
  const [retrievalLimit, setRetrievalLimit] = useS("retrievalLimit", ["10", "20", "50"].includes(urlFilters.get("limit") ?? "") ? urlFilters.get("limit")! : "20");
  const [sort, setSort] = useS("retrievalSort", ["date", "name"].includes(urlFilters.get("sort") ?? "") ? urlFilters.get("sort")! : "relevance");
  const [savedSearchName, setSavedSearchName] = useS("savedSearchName", "");
  const [askQuestion, setAskQuestion] = useS("askQuestion", "");
  const [capabilities] = useCapabilities(accessToken, workspaceId);
  const canAsk = Boolean(capabilities?.can_generate_ai_overview);
  const [retrievalFacets] = useRetrievalFacets(accessToken, workspaceId);
  const [template] = useTemplate(accessToken, workspaceId);
  const typeLabels = template?.labels.artifact_types;
  const chips = retrievalChips(template?.retrieval.type_chips, retrievalFacets?.artifact_types);
  const [folders] = useFolders(accessToken, workspaceId);
  const glossary = useGlossaryTerms(accessToken, workspaceId);
  // The other names of what was searched for, so they are marked too (V0.14.131).
  const otherNames = glossary.flatMap((entry) => {
    const names = [entry.term, ...entry.synonyms];
    const asked = ` ${searchedFor.toLowerCase()} `;
    return names.some((name) => asked.includes(` ${name.toLowerCase()} `)) ? names : [];
  });
  const [tasks] = useTasks(accessToken, workspaceId, canWrite && ticked.length > 0);
  const filter = (key: string, on: boolean, label: string, off: () => void) => on ? [{ key, label, onRemove: off }] : [];
  const retrievalFilters = [
    ...filter("type", retrievalArtifactType !== "all", `Type: ${artifactTypeLabel(retrievalArtifactType as ArtifactType, typeLabels)}`, () => setRetrievalArtifactType("all")),
    ...filter("language", retrievalLanguage !== "all", `Language: ${retrievalLanguage}`, () => setRetrievalLanguage("all")),
    ...filter("source", retrievalSourceId !== "all", `Source: ${retrievalFacets?.sources.find((source) => source.id === retrievalSourceId)?.name ?? "one source"}`, () => setRetrievalSourceId("all")),
    ...filter("state", retrievalState !== "current", `State: ${RETRIEVAL_STATES[retrievalState].label}`, () => setRetrievalState("current")),
    ...filter("folder", retrievalFolderId !== "all", `Folder: ${folders.find((folder) => folder.id === retrievalFolderId)?.name ?? "one folder"}`, () => setRetrievalFolderId("all")),
    ...filter("after", Boolean(retrievalAfter), `Updated from ${retrievalAfter}`, () => setRetrievalAfter("")),
    ...filter("before", Boolean(retrievalBefore), `Updated to ${retrievalBefore}`, () => setRetrievalBefore("")),
    ...filter("label", retrievalLabel !== "all", `Label: ${labels.find((label) => label.id === retrievalLabel)?.name ?? "a label"}`, () => setRetrievalLabel("all")),
    ...filter("author", Boolean(retrievalAuthor.trim()), `Written by ${retrievalAuthor.trim()}`, () => setRetrievalAuthor("")),
    ...filter("name", Boolean(retrievalName.trim()), `Named ${retrievalName.trim()}`, () => setRetrievalName("")),
    ...filter("has", retrievalHas !== "all", `With ${retrievalHas}`, () => setRetrievalHas("all")),
    ...filter("written-after", Boolean(writtenAfter), `Dated from ${writtenAfter}`, () => setWrittenAfter("")),
    ...filter("written-before", Boolean(writtenBefore), `Dated to ${writtenBefore}`, () => setWrittenBefore("")),
  ];
  // What may be typed in the search box (V0.14.87): `type:code`, with the values the menu has.
  const typedFilters: Record<string, FilterValues> = {
    type: (retrievalFacets?.artifact_types ?? []).map((type) => ({ label: artifactTypeLabel(type, typeLabels), value: type })),
    lang: (retrievalFacets?.languages ?? []).map((language) => ({ label: language, value: language })),
    in: folders.map((folder) => ({ label: folder.name, value: folder.id })),
    from: (retrievalFacets?.sources ?? []).map((source) => ({ label: source.name, value: source.id })),
    by: "text",
    label: labels.map((label) => ({ label: label.name, value: label.id })),
    is: Object.keys(RETRIEVAL_STATES).map((state) => ({ label: state.replace("_", "-"), value: state })),
    after: "day",
    before: "day",
    name: "text",
    has: HOLDINGS,
  };
  const chooseFilter: Record<string, (value: string) => void> = {
    type: (value) => setRetrievalArtifactType(value as ArtifactType),
    lang: setRetrievalLanguage,
    in: setRetrievalFolderId,
    from: setRetrievalSourceId,
    by: setRetrievalAuthor,
    label: setRetrievalLabel,
    is: (value) => setRetrievalState(value as RetrievalState),
    after: setRetrievalAfter,
    before: setRetrievalBefore,
    name: setRetrievalName,
    has: setRetrievalHas,
    "written-after": setWrittenAfter,
    "written-before": setWrittenBefore,
  };
  const [savedSearches, setSavedSearches] = useSavedSearches(accessToken, workspaceId, true);
  const [alerts, setAlerts] = useState<string[]>([]);
  useEffect(() => {
    let current = true;
    void listSharedSearchAlerts(accessToken, workspaceId).then((next) => { if (current) setAlerts(next); }).catch(() => {});
    return () => { current = false; };
  }, [accessToken, workspaceId]);
  async function changeAlert(saved: SavedSearch) {
    const on = !alerts.includes(saved.id);
    try {
      await setSharedSearchAlert(accessToken, saved.id, on);
      setAlerts((current) => on ? [...current, saved.id] : current.filter((id) => id !== saved.id));
      showToast("success", on ? "You will be told what is new, once a day at most." : "Alert turned off.");
    } catch (error) {
      showToast("error", apiMessage(error, "The alert could not be changed."));
    }
  }
  // A new search, filter, folder or section starts again from the first page.
  useEffect(() => { setResultsPage(0); setPreviewed(null); setTicked([]); }, [results]);
  useEffect(() => {
    const url = new URL(window.location.href);
    for (const key of ["q", "type", "language", "source", "state", "folder", "after", "before", "author", "written_after", "written_before", "label", "name", "has", "limit", "sort"]) url.searchParams.delete(key);
    if (query.trim()) url.searchParams.set("q", query.trim());
    if (retrievalArtifactType !== "all") url.searchParams.set("type", retrievalArtifactType);
    if (retrievalLanguage !== "all") url.searchParams.set("language", retrievalLanguage);
    if (retrievalSourceId !== "all") url.searchParams.set("source", retrievalSourceId);
    if (retrievalState !== "current") url.searchParams.set("state", retrievalState);
    if (retrievalFolderId !== "all") url.searchParams.set("folder", retrievalFolderId);
    if (retrievalAfter) url.searchParams.set("after", retrievalAfter);
    if (retrievalBefore) url.searchParams.set("before", retrievalBefore);
    if (retrievalAuthor.trim()) url.searchParams.set("author", retrievalAuthor.trim());
    if (writtenAfter) url.searchParams.set("written_after", writtenAfter);
    if (writtenBefore) url.searchParams.set("written_before", writtenBefore);
    if (retrievalLabel !== "all") url.searchParams.set("label", retrievalLabel);
    if (retrievalName.trim()) url.searchParams.set("name", retrievalName.trim());
    if (retrievalHas !== "all") url.searchParams.set("has", retrievalHas);
    if (retrievalLimit !== "20") url.searchParams.set("limit", retrievalLimit);
    if (sort !== "relevance") url.searchParams.set("sort", sort);
    window.history.replaceState(window.history.state, "", url);
  }, [query, retrievalArtifactType, retrievalLanguage, retrievalSourceId, retrievalState, retrievalFolderId, retrievalAfter, retrievalBefore, retrievalAuthor, writtenAfter, writtenBefore, retrievalLabel, retrievalName, retrievalHas, retrievalLimit, sort]);
  useEffect(() => { if (initialUrlSearch.current) { initialUrlSearch.current = false; void performSearch(); } }, []);

  /** How the search was read, with the reasons of each result; hidden when it is shown already. */
  async function explain() {
    if (reading) return setReading(null);
    try {
      setReading(await getSharedSearchReading(accessToken, workspaceId, readAs ?? searchedFor));
    } catch (error) {
      showToast("error", apiMessage(error, "The search could not be explained."));
    }
  }

  /** Puts a result first for the search on the page. */
  async function pin(target: { artifact_id: string } | { memory_card_id: string }) {
    try {
      await addSharedSearchPin(accessToken, workspaceId, searchedFor, target);
      setPins(await listSharedSearchPins(accessToken, workspaceId, searchedFor));
      void queryClient.invalidateQueries({ queryKey: workspaceKeys.searchPins(workspaceId) });
      showToast("success", `Pinned for “${searchedFor}”.`);
    } catch (error) {
      showToast("error", apiMessage(error, "The result could not be pinned."));
    }
  }

  function openPin(chosen: SearchPin) {
    // Counting is for the administrators: a failure must not keep the reader waiting.
    void openSharedSearchPin(accessToken, workspaceId, chosen.id).catch(() => {});
    if (chosen.artifact_id) onOpenArtifact(chosen.artifact_id);
    else if (chosen.memory_card_id) onOpenMemoryCard(chosen.memory_card_id);
  }

  /** Opens a result's file with its passage marked (V0.14.148). */
  function openResult(result: SearchResult) {
    onOpenArtifact(result.artifact_id);
    navigate(`${window.location.pathname}?passage=${encodeURIComponent(result.chunk_id)}${result.start_line ? `&line=${result.start_line}` : ""}`, true);
  }

  /** The other passages of a file that match the search on the page. */
  async function showPassages(artifactId: string) {
    if (!lastSearch.current) return;
    try {
      const found = await searchSharedWorkspace(accessToken, workspace.workspace.id, { ...lastSearch.current, artifactId, limit: 50, remember: false });
      setPassages((shown) => ({ ...shown, [artifactId]: found.results }));
    } catch (error) {
      showToast("error", apiMessage(error, "The other passages could not be read."));
    }
  }

  // The first results after a pause in typing (V0.14.118). Enter runs the whole search, which ends this one.
  const settled = useDebounced(query, TYPING.pause);
  const lastTyped = useRef(query);
  useEffect(() => {
    if (settled !== query || settled === lastTyped.current || settled.trim().length < TYPING.letters || isSearching) return;
    lastTyped.current = settled;
    void performSearch(settled, false, undefined, true);
  }, [settled]);

  /** Arrows move between results, P previews, C copies the citation; Enter opens, as a button does. */
  function onResultKey(event: KeyboardEvent<HTMLElement>, result: SearchResult) {
    if (event.ctrlKey || event.metaKey || event.altKey) return;
    const key = event.key.toLowerCase();
    if (key === "arrowdown" || key === "arrowup") {
      const hits = [...(event.currentTarget.closest(".shared-search-results")?.querySelectorAll<HTMLElement>(".shared-search-result") ?? [])];
      const next = hits[hits.indexOf(event.target as HTMLElement) + (key === "arrowdown" ? 1 : -1)];
      if (next) next.focus();
      else if (key === "arrowup") searchBox.current?.querySelector("input")?.focus();
    } else if (key === "p") setPreviewed((shown) => shown?.chunk_id === result.chunk_id ? null : result);
    else if (key === "c") void navigator.clipboard?.writeText(`${result.path}${citationLines(result)}`)
      .then(() => showToast("success", "Citation copied."), () => showToast("error", "The citation could not be copied."));
    else return;
    event.preventDefault();
  }

  /** A filter's value with how many results it has; one that gives nothing is greyed, unless it is chosen. */
  function counted(label: string, value: string, found: Record<string, number> | undefined, key: string, chosen: string) {
    if (!found) return { label, value };
    const count = Object.entries(found).reduce((sum, [name, one]) => name.toLowerCase() === key.toLowerCase() ? sum + one : sum, 0);
    return { label: `${label} (${count})`, value, disabled: !count && chosen !== value };
  }

  /** The same search in another order. */
  async function changeSort(next: string) {
    setSort(next);
    if (!lastSearch.current || !results.length) return;
    const asked = { ...lastSearch.current, sort: next, remember: false, signal: undefined };
    lastSearch.current = asked;
    try {
      setResults((await searchSharedWorkspace(accessToken, workspaceId, asked)).results);
    } catch (error) {
      showToast("error", apiMessage(error, "The results could not be sorted."));
    }
  }

  async function forgetSearches() {
    try {
      await clearSharedSearchHistory(accessToken, workspaceId);
      setHistory({ recent: [], frequent: [] });
      showToast("success", "Your searches here were cleared.");
    } catch (error) {
      showToast("error", apiMessage(error, "The searches could not be cleared."));
    }
  }

  /** Saves the results on the page: only what this person was shown. */
  function exportResults(kind: "csv" | "md") {
    const text = kind === "csv" ? resultsCsv(results, window.location.origin, workspaceId) : resultsMarkdown(results, searchedFor, window.location.origin, workspaceId);
    void saveBlob(new Blob([text], { type: kind === "csv" ? "text/csv" : "text/markdown" }), `search-results.${kind}`).catch((error) => showToast("error", apiMessage(error, "The results could not be saved.")));
  }

  /** The passages nearest to a text (V0.14.130): a passage of a result, or one pasted by the person. */
  async function findSimilar(text: string, exceptArtifactId?: string) {
    // A search takes 512 characters: the start of a longer text stands for it.
    const query = [...text.replace(/\s+/g, " ").trim()].slice(0, 512).join("");
    if (!query) return;
    searchAbort.current?.abort();
    searchAbort.current = null;
    setIsSearching(true);
    try {
      const found = await searchSharedWorkspace(accessToken, workspaceId, { query, similar: true, exceptArtifactId, limit: Number(retrievalLimit) });
      lastSearch.current = null;
      setResults(found.results);
      setSearchedFor(query.length > 60 ? `text like “${query.slice(0, 60)}…”` : `text like “${query}”`);
      setReadAs(null);
      setMemoryHits([]);
      setPins([]);
    } catch (error) {
      showToast("error", apiMessage(error, "Similar passages could not be found."));
    } finally {
      setIsSearching(false);
    }
  }

  async function performSearch(typed = query, exact = false, without?: string, typing = false) {
    lastTyped.current = typed;
    const { text, filters } = takeFilters(typed, typedFilters);
    if (without) filters.push({ name: without, value: NO_FILTER[without] ?? "" });
    if (!typing) {
      if (filters.length) { setQuery(text); lastTyped.current = text; }
      for (const { name, value } of filters) chooseFilter[name](value);
    }
    if (!text.trim()) return;
    const chosen: Record<string, string> = {
      type: retrievalArtifactType, lang: retrievalLanguage, in: retrievalFolderId, from: retrievalSourceId,
      by: retrievalAuthor, label: retrievalLabel, is: retrievalState, after: retrievalAfter, before: retrievalBefore,
      name: retrievalName, has: retrievalHas, "written-after": writtenAfter, "written-before": writtenBefore,
      ...Object.fromEntries(filters.map(({ name, value }) => [name, value])),
    };
    searchAbort.current?.abort();
    const controller = new AbortController();
    searchAbort.current = controller;
    if (!typing) setIsSubmitting(true);
    setError(null); setSearchError(null);
    setIsSearching(true);
    try {
      setDidYouMean(null);
      setObstacles(null);
      setPassages({});
      setPins([]);
      setReading(null);
      setCounts(null);
      if (!typing) void listSharedSearchPins(accessToken, workspaceId, text)
        .then((next) => { if (searchAbort.current === null || searchAbort.current === controller) setPins(next); })
        .catch(() => {});
      setMemoryHits([]);
      // What the team wrote down is shown above the passages. The passages do not wait for it.
      if (!typing) void searchSharedMemoryCards(accessToken, workspace.workspace.id, text.trim())
        .then((cards) => { if (!controller.signal.aborted) setMemoryHits(cards.slice(0, MEMORY_HITS)); })
        .catch(() => {});
      const asked = {
        query: text,
        exact,
        signal: controller.signal,
        artifactTypes: chosen.type === "all" ? [] : [chosen.type as ArtifactType],
        languages: chosen.lang === "all" ? [] : [chosen.lang],
        sourceIds: chosen.from === "all" ? [] : [chosen.from],
        typing,
        limit: typing ? TYPING.results : Number(retrievalLimit),
        lifecycleStatuses: RETRIEVAL_STATES[chosen.is as RetrievalState].statuses,
        folderId: chosen.in === "all" ? null : chosen.in,
        modifiedAfter: chosen.after || null,
        modifiedBefore: chosen.before || null,
        author: chosen.by || null,
        documentAfter: chosen["written-after"] || null,
        documentBefore: chosen["written-before"] || null,
        labelId: chosen.label === "all" ? null : chosen.label,
        name: chosen.name || null,
        has: chosen.has === "all" ? null : chosen.has,
        sort,
        remember: !typing,
      };
      lastSearch.current = asked;
      // The counts are a help: the results do not wait for them.
      if (!typing) void getSharedSearchCounts(accessToken, workspaceId, asked)
        .then((next) => { if (searchAbort.current === null || searchAbort.current === controller) setCounts(next); })
        .catch(() => {});
      const found = await searchSharedWorkspace(accessToken, workspace.workspace.id, asked);
      if (searchAbort.current !== controller) return;
      setResults(found.results);
      setReadAs(found.searchedFor);
      setSearchedFor(text.trim());
      setIsFirst(typing);
      if (!typing && !found.results.length && !found.timedOut) {
        void getSharedSearchObstacles(accessToken, workspace.workspace.id, asked)
          .then((next) => { if (searchAbort.current === null || searchAbort.current === controller) setObstacles(next); })
          .catch(() => {});
        // A suggestion is a help: a search that cannot get one still shows its empty result.
        void getSharedSearchSuggestion(accessToken, workspace.workspace.id, text.trim())
          .then((suggestion) => { if (searchAbort.current === null || searchAbort.current === controller) setDidYouMean(suggestion.did_you_mean); })
          .catch(() => {});
      }
      setSemanticAvailable(typing ? null : found.semanticAvailable);
      setSearchTimedOut(!typing && found.timedOut);
    } catch (requestError) { if (!controller.signal.aborted && !typing) setSearchError(apiMessage(requestError)); } finally { if (searchAbort.current === controller) { searchAbort.current = null; setIsSubmitting(false); setIsSearching(false); } }
  }
  function runSearch(event: FormEvent<HTMLFormElement>) { event.preventDefault(); void performSearch(); }

  function clearRetrievalFilters() {
    setRetrievalArtifactType("all");
    setRetrievalLanguage("all");
    setRetrievalSourceId("all");
    setRetrievalLimit("20");
    setRetrievalState("current");
    setRetrievalFolderId("all");
    setRetrievalAfter("");
    setRetrievalBefore("");
    setRetrievalAuthor("");
    setWrittenAfter("");
    setWrittenBefore("");
    setRetrievalLabel("all");
    setRetrievalName("");
    setRetrievalHas("all");
    setResults([]);
    setCounts(null);
    setSearchedFor("");
    setReadAs(null);
    setDidYouMean(null);
    setMemoryHits([]);
    setSearchError(null);
    setSemanticAvailable(null);
    setSearchTimedOut(false);
  }

  async function runSymbolSearch(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!symbolQuery.trim()) return;
    setIsSubmitting(true); setError(null);
    try {
      setSymbolResults(await searchSharedSymbols(accessToken, workspace.workspace.id, symbolQuery.trim()));
    } catch (requestError) { setError(apiMessage(requestError)); } finally { setIsSubmitting(false); }
  }

  async function showUsages(symbol: SymbolSearchResult["symbol"]) {
    if (symbolUsages?.id === symbol.id) { setSymbolUsages(null); return; }
    setIsSubmitting(true); setError(null);
    try { setSymbolUsages({ id: symbol.id, files: await getSharedSymbolUsages(accessToken, workspaceId, symbol.name) }); } catch (requestError) { setError(apiMessage(requestError)); } finally { setIsSubmitting(false); }
  }

  async function saveCurrentSearch(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setIsSubmitting(true); setError(null);
    try {
      const saved = await createSharedSavedSearch(accessToken, workspace.workspace.id, { name: savedSearchName, query, artifactTypes: retrievalArtifactType === "all" ? [] : [retrievalArtifactType], languages: retrievalLanguage === "all" ? [] : [retrievalLanguage], sourceIds: retrievalSourceId === "all" ? [] : [retrievalSourceId], resultLimit: Number(retrievalLimit) });
      setSavedSearches((current) => [saved, ...current]); setSavedSearchName(""); showToast("success", "Private search saved.");
    } catch (requestError) { setError(apiMessage(requestError)); } finally { setIsSubmitting(false); }
  }

  async function applySavedSearch(saved: SavedSearch) {
    searchAbort.current?.abort();
    searchAbort.current = null;
    setQuery(saved.query); setRetrievalArtifactType(saved.artifact_types[0] ?? "all"); setRetrievalLanguage(saved.languages[0] ?? "all"); setRetrievalSourceId(saved.source_ids[0] ?? "all"); setRetrievalLimit(String(saved.result_limit)); setResults([]);
    setIsSubmitting(true); setError(null);
    try {
      const found = await searchSharedWorkspace(accessToken, workspaceId, { query: saved.query, artifactTypes: saved.artifact_types, languages: saved.languages, sourceIds: saved.source_ids, limit: saved.result_limit });
      setResults(found.results); setSemanticAvailable(found.semanticAvailable); setSearchTimedOut(found.timedOut);
    } catch (requestError) { setError(apiMessage(requestError)); } finally { setIsSubmitting(false); }
  }

  async function changeSharing(saved: SavedSearch) {
    setIsSubmitting(true); setError(null);
    try {
      const updated = await setSharedSavedSearchSharing(accessToken, saved.id, !saved.shared);
      setSavedSearches((current) => current.map((entry) => entry.id === updated.id ? updated : entry));
      showToast("success", updated.shared ? "Search shared with the workspace." : "Search made private.");
    } catch (requestError) { setError(apiMessage(requestError)); } finally { setIsSubmitting(false); }
  }

  async function removeSavedSearch(saved: SavedSearch) {
    setIsSubmitting(true); setError(null);
    try { await deleteSharedSavedSearch(accessToken, saved.id); setSavedSearches((current) => current.filter((entry) => entry.id !== saved.id)); showToast("success", "Saved search deleted."); } catch (requestError) { setError(apiMessage(requestError)); } finally { setIsSubmitting(false); }
  }

  function askEvidence(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const question = askQuestion.trim();
    if (!question || !canAsk) return;
    setAskQuestion("");
    askCairn(workspaceId, { capability: "ask_question", message: question });
  }

  // Results in the main column, code symbols and saved searches beside them (V0.11.367).
  return (
            <DetailLayout aside={<>
              {previewed ? <ResultPreview accessToken={accessToken} onClose={() => setPreviewed(null)} onOpen={() => onOpenArtifact(previewed.artifact_id)} onSimilar={(text) => void findSimilar(text, previewed.artifact_id)} result={previewed} workspaceId={workspaceId} /> : null}
              <section className="shared-symbol-search"><PanelHeading icon={Code} level={3} title="Code symbols" />
                <form className="shared-retrieval-search" onSubmit={runSymbolSearch}><SearchField aria-label="Function, class or method name" onValueChange={setSymbolQuery} placeholder="Function, class or method name" value={symbolQuery} /><Button busy={isSubmitting} type="submit" variant="secondary">Find definition</Button></form>
                {symbolResults ? (symbolResults.length ? <div className="shared-search-results">{symbolResults.map((hit) => <article key={hit.symbol.id}><Button className="shared-search-result" onClick={() => onOpenArtifact(hit.symbol.artifact_id)} type="button" variant="secondary"><span><strong>{hit.symbol.name}</strong> · {hit.symbol.kind} · Symbol match: “{symbolQuery.trim()}”</span>{hit.symbol.signature ? <code>{hit.symbol.signature}</code> : null}{hit.symbol.metadata.documentation ? <span>{String(hit.symbol.metadata.documentation)}</span> : null}<span>{hit.path}{hit.symbol.start_line ? `:${hit.symbol.start_line}` : ""}</span></Button>
                  <Button aria-expanded={symbolUsages?.id === hit.symbol.id} disabled={isSubmitting} onClick={() => void showUsages(hit.symbol)} type="button" variant="secondary">Where it is used</Button>
                  {symbolUsages?.id === hit.symbol.id ? (symbolUsages.files.length ? symbolUsages.files.map((file) => <Button className="shared-search-result" key={file.artifact_id} onClick={() => onOpenArtifact(file.artifact_id)} type="button" variant="secondary"><span>{file.path} · {file.places}</span>{file.lines.map((line) => <code key={line.line}>{line.line}: {line.text}</code>)}</Button>) : <p className="shared-muted-copy">No other indexed file names it.</p>) : null}
                </article>)}</div> : <EmptyState description="No indexed code defines a symbol named like that." title="No symbol found" />) : null}
              </section>
              <section className="shared-saved-searches">
                <PanelHeading description={savedSearches.length} icon={Book} level={3} title="Saved searches" />
                {savedSearches.length ? <div className="shared-saved-search-list">{savedSearches.map((saved) => <article key={saved.id}>
                  <Button className="shared-saved-search-open" onClick={() => void applySavedSearch(saved)} type="button" variant="secondary"><span><strong>{saved.name}</strong><small>{saved.query} · {saved.shared ? "Shared with workspace" : "Private"}</small></span></Button>
                  <Button aria-pressed={alerts.includes(saved.id)} onClick={() => void changeAlert(saved)} type="button" variant="secondary">{alerts.includes(saved.id) ? "Stop alerts" : "Alert me"}</Button>
                  {workspace.role === "owner" ? <Button disabled={isSubmitting} onClick={() => void changeSharing(saved)} type="button" variant="secondary">{saved.shared ? "Make private" : "Share"}</Button> : null}
                  {canWrite && (saved.created_by.id === page.session.user.id || workspace.role === "owner" || workspace.role === "admin") ? <IconButton disabled={isSubmitting} label={`Delete ${saved.name}`} onClick={() => void removeSavedSearch(saved)}><Trash size={ICON_SIZE.sm} /></IconButton> : null}
                </article>)}</div> : <EmptyState description="Save a private query and its filters for recurring investigations. An owner can share it with the workspace." title="No saved searches" />}
                {canWrite ? <form className="shared-save-search-form" onSubmit={saveCurrentSearch}><Field label="Name for this search" required><Input onChange={(event) => setSavedSearchName(event.target.value)} placeholder="Search name" value={savedSearchName} /></Field><Button busy={isSubmitting} disabled={!query.trim()} type="submit" variant="secondary">Save private search</Button></form> : null}
              </section>
            </>} asideLabel="Code symbols and saved searches" className="shared-retrieval-layout">
            <PanelHeading icon={Search} title="Retrieve" />
            <form className="shared-retrieval-search" onKeyDown={(event) => { if (event.key !== "ArrowDown" || !(event.target instanceof HTMLInputElement) || completeFilter(query, typedFilters).length) return; const first = document.querySelector<HTMLElement>(".shared-search-results .shared-search-result"); if (first) { event.preventDefault(); first.focus(); } }} onSubmit={runSearch} ref={searchBox}>
              <SearchField aria-label="Search indexed evidence" list="retrieval-filters" onValueChange={setQuery} placeholder="Search indexed evidence, or narrow it with type: in: by: is: name:" value={query} />
              <datalist id="retrieval-filters">{completeFilter(query, typedFilters).map((text) => <option key={text} value={text} />)}</datalist>
              {chips.length ? <div aria-label="Suggested file types" className="shared-retrieval-chips" role="group">{chips.map((kind) => <Button aria-pressed={retrievalArtifactType === kind} className={retrievalArtifactType === kind ? "active" : ""} disabled={Boolean(counts && !counts.types[kind] && retrievalArtifactType !== kind)} key={kind} onClick={() => setRetrievalArtifactType(retrievalArtifactType === kind ? "all" : kind as ArtifactType)} type="button" variant="secondary">{artifactTypeLabel(kind as ArtifactType, typeLabels)}{counts ? ` (${counts.types[kind] ?? 0})` : ""}</Button>)}</div> : null}
              {/* The query and the type chips stay; the other filters are behind Filters, with the ones that are on as chips (V0.11.366). */}
              <div className="shared-retrieval-actions">
                <FilterMenu active={retrievalFilters}>
                  <Field label="File type">{(control) => <Dropdown id={control.id} onValueChange={(value) => setRetrievalArtifactType(value as ArtifactType | "all")} options={[{ label: "All file types", value: "all" }, ...(retrievalFacets?.artifact_types ?? []).map((type) => counted(artifactTypeLabel(type, typeLabels), type, counts?.types, type, retrievalArtifactType))]} value={retrievalArtifactType} />}</Field>
                  <Field label="Language">{(control) => <Dropdown id={control.id} onValueChange={setRetrievalLanguage} options={[{ label: "All languages", value: "all" }, ...(retrievalFacets?.languages ?? []).map((language) => counted(language, language, counts?.languages, language, retrievalLanguage))]} value={retrievalLanguage} />}</Field>
                  <Field label="Source">{(control) => <Dropdown id={control.id} onValueChange={setRetrievalSourceId} options={[{ label: "All sources", value: "all" }, ...(retrievalFacets?.sources ?? []).map((source) => counted(source.name, source.id, counts?.sources, source.name, retrievalSourceId))]} value={retrievalSourceId} />}</Field>
                  <Field label="Evidence state">{(control) => <Dropdown id={control.id} onValueChange={(value) => setRetrievalState(value as RetrievalState)} options={Object.entries(RETRIEVAL_STATES).map(([value, entry]) => ({ label: entry.label, value }))} value={retrievalState} />}</Field>
                  <Field label="Folder">{(control) => <Dropdown id={control.id} onValueChange={setRetrievalFolderId} options={[{ label: "All folders", value: "all" }, ...folders.map((folder) => ({ label: folder.name, value: folder.id }))]} value={retrievalFolderId} />}</Field>
                  <Field label="Updated from"><Input onChange={(event) => setRetrievalAfter(event.target.value)} type="date" value={retrievalAfter} /></Field>
                  <Field label="Updated to"><Input onChange={(event) => setRetrievalBefore(event.target.value)} type="date" value={retrievalBefore} /></Field>
                  {labels.length ? <Field label="Label">{(control) => <Dropdown id={control.id} onValueChange={setRetrievalLabel} options={[{ label: "All labels", value: "all" }, ...labels.map((label) => ({ label: label.name, value: label.id }))]} value={retrievalLabel} />}</Field> : null}
                  <Field label="Written by"><Input onChange={(event) => setRetrievalAuthor(event.target.value)} placeholder="Author in the file, or of its last commit" value={retrievalAuthor} /></Field>
                  <Field label="Name"><Input onChange={(event) => setRetrievalName(event.target.value)} placeholder="Part of the title or path" value={retrievalName} /></Field>
                  <Field label="With">{(control) => <Dropdown id={control.id} onValueChange={setRetrievalHas} options={[{ label: "Anything", value: "all" }, ...HOLDINGS]} value={retrievalHas} />}</Field>
                  <Field label="Dated from"><Input onChange={(event) => setWrittenAfter(event.target.value)} type="date" value={writtenAfter} /></Field>
                  <Field label="Dated to"><Input onChange={(event) => setWrittenBefore(event.target.value)} type="date" value={writtenBefore} /></Field>
                </FilterMenu>
                <Button busy={isSubmitting} type="submit" variant="main"><Search size={ICON_SIZE.md} /> Search</Button>
                {results.length ? <Button disabled={isSubmitting} onClick={clearRetrievalFilters} variant="secondary">Clear</Button> : null}
                {results.length ? <><Button onClick={() => exportResults("csv")} type="button" variant="secondary">Export CSV</Button><Button onClick={() => exportResults("md")} type="button" variant="secondary">Export Markdown</Button></> : null}
              </div>
              <FilterChips active={retrievalFilters} onClearAll={clearRetrievalFilters} />
            </form>
            <details className="shared-similar-text"><summary>Find text similar to a passage</summary>
              <form onSubmit={(event) => { event.preventDefault(); void findSimilar(String(new FormData(event.currentTarget).get("text") ?? "")); }}>
                <Textarea aria-label="Text to find the neighbours of" className="shared-similar-field" name="text" placeholder="Paste a paragraph, an error or a piece of code" />
                <Button type="submit" variant="secondary">Find similar</Button>
              </form>
            </details>
            {emptyBox && history.recent.length ? <div className="shared-search-history">
              {([["Recent", history.recent], ["Frequent", history.frequent]] as const).map(([name, queries]) => queries.length ? <div aria-label={`${name} searches`} className="shared-retrieval-chips" key={name} role="group"><span className="shared-muted-copy">{name}</span>{queries.map((past) => <Button key={past} onClick={() => { setQuery(past); void performSearch(past); }} type="button" variant="secondary">{past}</Button>)}</div> : null)}
              <Button onClick={() => void forgetSearches()} type="button" variant="secondary">Clear my searches</Button>
            </div> : null}
            <div>{searchError ? <EmptyState action={<Button onClick={() => void performSearch()} type="button" variant="secondary">Try search again</Button>} description={searchError} title="Evidence search failed" /> : null}{searchTimedOut ? <EmptyState action={<Button onClick={() => void performSearch()} type="button" variant="secondary">Search again</Button>} description="Results are incomplete. Narrow the query or filters and try again." title="Search timed out after five seconds" /> : semanticAvailable === false ? <p className="shared-muted-copy" role="status">Semantic search is unavailable for this query. Results use keyword matches only.</p> : null}<p className="shared-search-result-count" role="status">{isSearching ? `Searching… ${results.length} previous ${results.length === 1 ? "result" : "results"} shown` : searchedFor ? `${results.length} matching evidence ${results.length === 1 ? "result" : "results"} for “${searchedFor}”${isFirst ? ". Press Enter to search everything" : ""}` : "Search results appear here."}</p>{readAs && !isSearching ? <p className="shared-muted-copy" role="status">{searchedFor.split(/\s+/).length > 12 ? "A long search uses its rarest words: " : "No passage has these words as they are typed. Results for "}<strong>{readAs}</strong> <Button onClick={() => void performSearch(searchedFor, true)} type="button" variant="secondary">Search as typed</Button></p> : null}{pins.length && searchedFor ? <section aria-label="Pinned" className="shared-memory-list"><h3>Pinned</h3>{pins.map((chosen) => <article key={chosen.id}><Button className="shared-record-link" onClick={() => openPin(chosen)} variant="secondary"><strong>{chosen.title}<Badge>Pinned</Badge></strong></Button></article>)}</section> : null}{memoryHits.length ? <section aria-label="Team memory" className="shared-memory-list"><h3>Team memory</h3>{memoryHits.map((card) => <article key={card.id}><Button className="shared-record-link" onClick={() => onOpenMemoryCard(card.id)} variant="secondary"><strong>{card.title}{card.needs_review ? <Badge tone="warning">Needs review</Badge> : null}</strong><span>{card.body_excerpt}</span></Button>{page.canManageMembers ? <Button onClick={() => void pin({ memory_card_id: card.id })} type="button" variant="secondary">Pin for this search</Button> : null}</article>)}</section> : null}{results.length && searchedFor && !isSearching ? <Button aria-expanded={reading !== null} onClick={() => void explain()} type="button" variant="secondary">Why these results</Button> : null}{reading ? <ul aria-label="How the search was read" className="shared-muted-copy">{reading.words.length ? <li>Words: {reading.words.join(", ")}</li> : null}{reading.phrases.length ? <li>Exactly: {reading.phrases.map((phrase) => `“${phrase}”`).join(", ")}</li> : null}{reading.left_out.length ? <li>Without: {reading.left_out.join(", ")}</li> : null}{reading.with_other_names ? <li>With the names of the glossary: {reading.with_other_names}</li> : null}{retrievalFilters.length ? <li>Filters: {retrievalFilters.map((filter) => filter.label).join(", ")}</li> : null}<li>Word endings known in: {reading.languages.join(", ")}</li></ul> : null}{searchedFor && !isSearching ? <div className="rm-search-feedback"><SearchFeedbackButton accessToken={accessToken} key={searchedFor} query={searchedFor} workspaceId={workspaceId} /></div> : null}{ticked.length ? <ResultActions accessToken={accessToken} chosen={results.filter((result) => ticked.includes(result.chunk_id))} folders={folders} labels={labels} onDone={() => setTicked([])} tasks={tasks} workspaceId={workspaceId} /> : null}{results.length ? <div className="shared-search-results">{paginate(results, resultsPage).map((result) => <article key={result.chunk_id} onKeyDown={(event) => onResultKey(event, result)}>{canWrite ? <label className="shared-result-tick"><input checked={ticked.includes(result.chunk_id)} onChange={(event) => setTicked((current) => event.target.checked ? [...current, result.chunk_id] : current.filter((id) => id !== result.chunk_id))} type="checkbox" /> Choose <span className="sr-only">{result.title}</span></label> : null}<SearchHitCard otherNames={otherNames} explained={reading !== null} result={result} query={query} onOpen={() => openResult(result)} typeLabels={typeLabels} /><Button aria-pressed={previewed?.chunk_id === result.chunk_id} onClick={() => setPreviewed(previewed?.chunk_id === result.chunk_id ? null : result)} type="button" variant="secondary">Preview</Button>{passages[result.artifact_id]?.filter((other) => other.chunk_id !== result.chunk_id).map((other) => <SearchHitCard key={other.chunk_id} result={other} query={query} onOpen={() => openResult(other)} typeLabels={typeLabels} />)}{result.copies?.length ? <details><summary>{result.copies.length === 1 ? "1 other file says" : `${result.copies.length} other files say`} the same</summary>{result.copies.map((copy) => <Button className="shared-record-link" key={copy.artifact_id} onClick={() => onOpenArtifact(copy.artifact_id)} type="button" variant="secondary">{copy.path}</Button>)}</details> : null}{result.more_in_file && !passages[result.artifact_id] ? <Button onClick={() => void showPassages(result.artifact_id)} type="button" variant="secondary">{result.more_in_file === 1 ? "1 more passage" : `${result.more_in_file} more passages`} in this file</Button> : null}{page.canManageMembers && !pins.some((chosen) => chosen.artifact_id === result.artifact_id) ? <Button onClick={() => void pin({ artifact_id: result.artifact_id })} type="button" variant="secondary">Pin for this search</Button> : null}</article>)}<Pagination onPageChange={setResultsPage} page={resultsPage} total={results.length} /></div> : searchTimedOut ? null : <>{didYouMean ? <p className="shared-muted-copy" role="status">Did you mean <Button onClick={() => { setQuery(didYouMean); void performSearch(didYouMean); }} type="button" variant="secondary">{didYouMean}</Button></p> : null}{searchedFor && obstacles && obstacles.filters.length + obstacles.words.length ? <div aria-label="What to drop" className="shared-retrieval-chips" role="group">{obstacles.filters.map((name) => <Button key={name} onClick={() => void performSearch(searchedFor, false, name)} type="button" variant="secondary">{name === "is" ? "Search every state" : `Without ${retrievalFilters.find((one) => one.key === (FILTER_KEYS[name] ?? name))?.label ?? name}`}</Button>)}{obstacles.words.map((word) => { const rest = searchedFor.split(/\s+/).filter((one) => one !== word).join(" "); return <Button key={`word-${word}`} onClick={() => { setQuery(rest); void performSearch(rest); }} type="button" variant="secondary">Without “{word}”</Button>; })}</div> : null}<EmptyState action={searchedFor ? <Button onClick={clearRetrievalFilters} type="button" variant="secondary">Clear filters</Button> : null} description={searchedFor ? "Try another term or remove filters to include more evidence." : "Index one or more artifacts, then search the evidence base from here."} title={searchedFor ? "No evidence matched" : "Search the evidence base"} /></>}
              <section className="shared-ask-evidence"><div><Brain size={ICON_SIZE.lg} /><h3>Ask your evidence</h3></div><p>CAIRN answers from the indexed evidence in a new chat, with its sources. Follow up there, export the answer or save it as a memory.</p><form onSubmit={askEvidence}><Field hint={submitHint("asks")} label="Question about the evidence" required><Textarea onChange={(event) => setAskQuestion(event.target.value)} placeholder="What do we know about the current implementation?" value={askQuestion} /></Field><Button disabled={!canAsk} type="submit" variant="secondary"><Brain size={ICON_SIZE.md} /> Ask CAIRN</Button></form></section>
            </div>
            {results.length ? <div className="shared-retrieval-limit"><Field label="Sort by">{(control) => <Dropdown id={control.id} onValueChange={(value) => void changeSort(value)} options={[{ label: "Relevance", value: "relevance" }, { label: "Last changed", value: "date" }, { label: "Name", value: "name" }]} value={sort} />}</Field><Field label="Results">{(control) => <Dropdown id={control.id} onValueChange={setRetrievalLimit} options={[{ label: "10 results", value: "10" }, { label: "20 results", value: "20" }, { label: "50 results", value: "50" }]} value={retrievalLimit} />}</Field></div> : null}
            {/* Search requests: each person's own, and everyone's for the administrators who answer them (V0.11.350, from Settings › General). */}
            <SearchFeedbackPanel accessToken={accessToken} canAnswer={page.canManageMembers} key={`feedback-${workspaceId}`} workspaceId={workspaceId} />
            {page.canManageMembers ? <SearchPinsPanel accessToken={accessToken} key={`pins-${workspaceId}`} workspaceId={workspaceId} /> : null}
            {page.canManageMembers ? <SearchHealthPanel accessToken={accessToken} key={`health-${workspaceId}`} workspaceId={workspaceId} /> : null}
            {page.canManageMembers ? <SearchChecksPanel accessToken={accessToken} key={`checks-${workspaceId}`} workspaceId={workspaceId} /> : null}
            </DetailLayout>
  );
}
