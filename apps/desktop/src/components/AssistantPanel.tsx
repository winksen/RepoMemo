import type { FormEvent, KeyboardEvent, ReactNode } from "react";
import { Badge } from "./ui/badge";
import { Truncate } from "./ui/truncate";
import { Tooltip } from "./ui/tooltip";
import { SearchField } from "./ui/search-field";
import { SafeMarkdown } from "./SafeMarkdown";
import * as MenuPrimitive from "@radix-ui/react-dropdown-menu";
import { createContext, useContext, useEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { BookmarkSimpleIcon as BookmarkSimple, BrainIcon as Brain, FolderSimpleIcon as FolderSimple, NotebookIcon as Notebook, PaperclipIcon as Paperclip, FileMagnifyingGlassIcon as FileSearch, FileTextIcon as FileText, ClockCounterClockwiseIcon as History, SquaresFourIcon as Dashboard, ChatIcon as Message, QuestionIcon as Question, PencilSimpleIcon as Pencil, PlusIcon as Plus, ArrowsClockwiseIcon as Refresh, MagnifyingGlassIcon as Search, PaperPlaneTiltIcon as Send, TrashIcon as Trash, XIcon as Clear, ArrowElbowDownLeftIcon as ArrowElbowDownLeft, CaretRightIcon as CaretRight, DownloadSimpleIcon as DownloadSimple } from "@phosphor-icons/react";
import { continueSharedConversation, listSharedWithWorkspace, shareSharedAgentConversation, offerSharedAgentPlaybook, attachSharedAgentFile, confirmSharedAgentProposal, deleteSharedAgentConversation, dismissSharedAgentProposal, getSharedAgentCapabilities, cancelSharedAgentRun, confirmSharedAgentChangeset, dismissSharedAgentChangeset, getSharedAgentConversation, getSentMessages, getSharedAgentRun, startSharedAgentRun, streamSharedAgentRun, listSharedAgentConversations, renameSharedAgentConversation, sendSharedAgentMessage, SharedApiError, uploadSharedArtifact } from "../lib/sharedApi";
import { useCairnBrief } from "../lib/useCairnBrief";
import { CairnBriefNotice } from "./CairnBriefNotice";
import { ChatFeedback } from "./ChatFeedback";
import { ChatExport, useChatExport } from "./ChatExport";
import { ChatUsage } from "./ChatUsage";
import { hasNoAi } from "./WorkspaceChooser";
import { navigate } from "../web/router";
import type { AgentCapabilities, AgentCapability, AgentConversation, AgentMessage, AgentProposal, AgentReply, AgentRun, AgentStep, AgentTurn, AgentTurnResponse, MemoryCardSummary } from "../types";
import type { SharedConversation } from "../generated/domain";
import { RoutinesPanel } from "./RoutinesPanel";
import { ViewAtCommit } from "../web/common";
import { useTemplate } from "../web/workspace/data";
import { orderCapabilities } from "../web/templateAssistant";
import { CairnIcon } from "./CairnIcon";
import { GeneratedLabel } from "./GeneratedLabel";
import { modelLabel, ModelPicker, whereItGoes } from "./ModelPicker";
import { Dropdown } from "./ui/dropdown";
import { ChatOptions } from "./ChatOptions";
import { ActionMenu } from "./ui/action-menu";
import { Button } from "./ui/button";
import { Checkbox } from "./ui/checkbox";
import { Dialog, DialogCancel } from "./ui/dialog";
import { Field } from "./ui/field";
import { IconButton } from "./ui/icon-button";
import { Input } from "./ui/input";
import { SkeletonList } from "./ui/skeleton";
import { CairnLoader } from "./CairnLoader";
import { Textarea } from "./ui/textarea";
import { TOAST_ACTION_MS, dismissToast, showToast } from "./ui/toast";
import { useOptionalConfirm } from "./ui/confirm-dialog";
import { ICON_SIZE } from "./ui/icon";
import { apiMessage, citationChange, citationLines, dateBucket, formatRecentTime } from "../web/format";
import { workspaceKeys } from "../lib/queryClient";
import { useServerState } from "../lib/useServerState";
import { useErrorToast } from "../lib/useErrorToast";
import { useAssistantCommands } from "../lib/useAssistantCommands";
import { readAccount, writeAccount } from "../lib/accountStorage";
import { ASSISTANT_NAME } from "../lib/assistantName";
import { submitShortcutLabel } from "../lib/submitShortcut";
import { useOptimisticAction } from "../lib/useOptimisticAction";
import { DropHint, useFileDrop } from "./useFileDrop";
import { jumpLabel, useFollowThread } from "./useFollowThread";
import { AnswerActions } from "./AnswerActions";
import { sendsMessage } from "../lib/shortcuts";
import { announce, spokenText } from "../lib/announce";
import { formatDollars, formatNumber } from "../lib/locale";
import { NAME_CHARS } from "../lib/limits";

/** A new line, for the fields an ability asks. */
const NL = String.fromCharCode(10);

/** A turn as shown: stored turns plus the one waiting for, or failing to get, a reply. */
type ThreadTurn = {
  key: string;
  label: string;
  request: AgentMessage;
  status: "pending" | "done" | "failed";
  reply?: AgentReply;
  /** The steps of a live run, as they are taken (V0.9.43). */
  steps?: string[];
  runId?: string;
  /** The reply has just arrived in this session, so its words ease in (V0.9.150). */
  fresh?: boolean;
};

type ChatDialog = { kind: "rename" | "delete"; conversation: AgentConversation };

const CAPABILITY_ICONS: Record<AgentCapability, typeof Search> = {
  find_files: FileSearch,
  find_symbol: FileSearch,
  search_content: Search,
  summarize_file: FileText,
  ask_question: Question,
  workspace_overview: Dashboard,
  save_memory: BookmarkSimple,
  manage_files: FolderSimple,
  summarize_chat: History,
  analyze_files: Brain,
  recall_memory: Notebook,
  manage_memory: Notebook,
  create_note: FileText,
  summarize_repository: FileText,
};

/** The evidence states a selection can be given: the id, how it is said to CAIRN and how it is labelled. */
const STATUS_CHOICES = [
  { id: "verified", say: "verified", label: "Verified" },
  { id: "needs_review", say: "needs review", label: "Needs review" },
  { id: "outdated", say: "outdated", label: "Outdated" },
  { id: "active", say: "active", label: "Active" },
];

/** The jobs by kind (V0.9.32), each kind in the order its first job appears, and the jobs of a kind in the order given. */
function capabilityGroups<T extends { group?: string }>(capabilities: T[]): Array<[string, T[]]> {
  const groups = new Map<string, T[]>();
  for (const capability of capabilities) {
    const group = capability.group || "Actions";
    groups.set(group, [...(groups.get(group) ?? []), capability]);
  }
  return [...groups.entries()];
}

const lastChat = (workspaceId: string) => `last-chat.${workspaceId}`;

function rememberChat(workspaceId: string, conversationId: string | null) {
  writeAccount(lastChat(workspaceId), conversationId);
}

function rememberedChat(workspaceId: string): string | null {
  return readAccount(lastChat(workspaceId));
}

function storedTurn(turn: AgentTurn): ThreadTurn {
  return { key: turn.id, label: turn.label, request: turn.request, status: "done", reply: turn.reply };
}

/** Workspace assistant: routes each message to one capability on the server and keeps the user's chats there. */
/** What is left of today's budgets, said once it is below a fifth of one (V0.9.96). */
function budgetNote(budget: AgentCapabilities["budget"]): JSX.Element | null {
  if (!budget) return null;
  const left = [
    budget.runs_limit ? { name: "runs", left: Math.max(0, budget.runs_limit - budget.runs_used), of: budget.runs_limit } : null,
    budget.tokens_limit ? { name: "tokens", left: Math.max(0, budget.tokens_limit - budget.tokens_used), of: budget.tokens_limit } : null,
  ].filter((item): item is { name: string; left: number; of: number } => item !== null && item.left / item.of < 0.2);
  if (!left.length) return null;
  return <p>{left.map((item) => `${formatNumber(item.left)} of ${formatNumber(item.of)} ${item.name} left today`).join(" · ")}</p>;
}

export function AssistantPanel({ accessToken, composerHeader, hideChatList = false, onChatChange, onOpenArtifact, optionsHost, requestedChatId, variant = "dock", workspaceId }: {
  accessToken: string;
  /** On Cairn's page, where the chat's options are drawn (the page's header); without it the options are not shown. */
  optionsHost?: HTMLElement | null;
  /** On Cairn's page, what sits above the message box (the workspace the chat draws on). */
  composerHeader?: ReactNode;
  /** `page` is Cairn's page: the message box is one box with *Send* at its left and a **+** menu of actions at its right, and nothing under it. */
  variant?: "dock" | "page";
  /** Cairn's page lists the chats beside the page, so the panel does not offer its own list or *New chat*. */
  hideChatList?: boolean;
  /** Called with the chat the panel itself moved to: a chat that was just started (its id), or none after *New chat* or a deletion. */
  onChatChange?: (conversationId: string | null) => void;
  onOpenArtifact: (artifactId: string) => void;
  /** Gives the chat that is open to whoever holds the address: the panel follows it (`null` is a new chat). Left out, the panel keeps its own. */
  requestedChatId?: string | null;
  workspaceId: string;
}) {
  const [capabilities, , capabilitiesQuery] = useServerState<AgentCapabilities | null>({
    key: workspaceKeys.assistantCapabilities(workspaceId),
    fetch: () => getSharedAgentCapabilities(accessToken, workspaceId),
    initial: null,
  });
  // The person's chats of this workspace; handlers that rename, delete or add one write to the cache.
  const [conversations, setConversations, chatsQuery] = useServerState<AgentConversation[]>({
    key: workspaceKeys.assistantChats(workspaceId),
    fetch: () => listSharedAgentConversations(accessToken, workspaceId),
    initial: [],
    staleTime: 0,
  });
  useErrorToast(capabilitiesQuery.error ?? chatsQuery.error, `${ASSISTANT_NAME} is unavailable.`);
  // CAIRN answers in a workspace only once an administrator approved its brief (V0.9.159).
  const { brief, held, loaded: briefLoaded, prepare: prepareBrief, refresh: refreshBrief } = useCairnBrief(accessToken, workspaceId);
  const [template] = useTemplate(accessToken, workspaceId);
  // With no AI model for this person here, the chats can be read and nothing can be asked.
  const readOnly = hasNoAi(capabilities);
  const [activeId, setActiveId] = useState<string | null>(null);
  const [turns, setTurns] = useState<ThreadTurn[]>([]);
  const [isLoadingChat, setIsLoadingChat] = useState(false);
  const [selected, setSelected] = useState<AgentCapability | null>(null);
  const [draft, setDraft] = useState("");
  const [chatDialog, setChatDialog] = useState<ChatDialog | null>(null);
  const [renameValue, setRenameValue] = useState("");
  const [isSavingChat, setIsSavingChat] = useState(false);
  const optimistic = useOptimisticAction();
  // The proposal being confirmed or dismissed (turn and proposal ids), so its buttons wait.
  const [deciding, setDeciding] = useState<string | null>(null);
  const confirmShare = useOptionalConfirm();
  // Dismissals that wait for Undo (V0.11.5): hidden at once, sent to the server when the toast's time is up.
  const [hiding, setHiding] = useState<string[]>([]);
  const pendingDismissals = useRef(new Map<string, () => Promise<void>>());
  useEffect(() => {
    const pending = pendingDismissals.current;
    return () => { for (const finish of [...pending.values()]) void finish(); };
  }, []);
  // Files being uploaded into the chat (V0.9.12); the message box waits for them.
  const [isUploading, setIsUploading] = useState(false);
  // The files selected in each reply's list, by turn (V0.9.26), and the turn whose selection is being moved.
  const [selection, setSelection] = useState<Record<string, string[]>>({});
  const [moveFor, setMoveFor] = useState<string | null>(null);
  const [moveFolder, setMoveFolder] = useState("");
  // The turn whose selection is being given a state, and the state chosen (V0.9.28).
  const [statusFor, setStatusFor] = useState<string | null>(null);
  const [statusChoice, setStatusChoice] = useState("verified");
  // The memory card being rewritten from a recalled list, and the text written for it (V0.9.30).
  const [editCard, setEditCard] = useState<MemoryCardSummary | null>(null);
  const [editText, setEditText] = useState("");
  const fileInput = useRef<HTMLInputElement>(null);
  const [showChats, setShowChats] = useState(false);
  const [chatSearch, setChatSearch] = useState("");
  // Bumped whenever the visible chat changes, so a reply that arrives after
  // the user moved on is not written into the wrong thread.
  const view = useRef(0);
  const pendingCounter = useRef(0);
  const threadEnd = useRef<HTMLDivElement>(null);
  const input = useRef<HTMLTextAreaElement>(null);
  const isBusy = turns.some((turn) => turn.status === "pending") || isUploading;
  // Whoever may change the workspace may upload into it; the server says so through the jobs it offers.
  const canUpload = capabilities?.capabilities.some((capability) => capability.id === "manage_files" && capability.available) ?? false;
  const selectedInfo = capabilities?.capabilities.find((capability) => capability.id === selected) ?? null;
  const canSummarize = capabilities?.capabilities.some((capability) => capability.id === "summarize_file" && capability.available) ?? false;
  const activeConversation = conversations.find((conversation) => conversation.id === activeId) ?? null;
  // Offered for the chat once there is an answer: at the top of CAIRN's page, or in the floating chat's bar.
  const exchanges = turns.flatMap((turn) => turn.reply ? [{ question: turn.label, answer: { answer_markdown: turn.reply.reply_markdown, citations: turn.reply.citations } }] : []);
  const usage = activeId && exchanges.length ? <ChatUsage accessToken={accessToken} conversationId={activeId} key={activeId} replies={exchanges.length} /> : null;
  const [feedbackOpen, setFeedbackOpen] = useState(false);
  const chatExport = useChatExport({ accessToken, exchanges, title: activeConversation?.title ?? exchanges[0]?.question ?? "Chat", workspaceId });
  const chatTools = (iconOnly: boolean) => exchanges.length ? <>
    <ChatFeedback accessToken={accessToken} iconOnly={iconOnly} key={activeId ?? "new"} />
    <ChatExport accessToken={accessToken} exchanges={exchanges} iconOnly={iconOnly} title={activeConversation?.title ?? exchanges[0].question} workspaceId={workspaceId} />
  </> : null;

  // Once the chats are known, open the one this person had open last time.
  const restoredFor = useRef<string | null>(null);
  const chatsLoaded = chatsQuery.data !== undefined;
  useEffect(() => {
    if (!chatsLoaded || restoredFor.current === workspaceId || requestedChatId !== undefined) return;
    restoredFor.current = workspaceId;
    const last = rememberedChat(workspaceId);
    if (last && conversations.some((conversation) => conversation.id === last)) void openChat(last);
  }, [chatsLoaded, workspaceId]);
  // The message box on Cairn's page is as tall as its text, up to a limit; it scrolls beyond that.
  useEffect(() => {
    const field = input.current;
    if (!field || variant !== "page") return;
    field.style.height = "auto";
    field.style.height = `${Math.min(field.scrollHeight, 220)}px`;
  }, [draft, variant]);
  // On Cairn's page the address decides which chat is open.
  useEffect(() => {
    if (requestedChatId === undefined || requestedChatId === activeId) return;
    if (requestedChatId) void openChat(requestedChatId);
    else startNewChat();
  }, [requestedChatId]);
  const threadBox = useRef<HTMLDivElement>(null);
  // On CAIRN's page the whole panel scrolls, with the box held at its foot; in the floating chat only the conversation does.
  const mainBox = useRef<HTMLDivElement>(null);
  const latest = useFollowThread(variant === "page" ? mainBox : threadBox, threadEnd, turns.length + turns.filter((turn) => turn.reply).length, activeId, isBusy);

  // Commands from the command palette wait until the capabilities are loaded and the chat is idle, and until the workspace's brief is
  // known and approved: a chat that is held for the brief review sends nothing, wherever it is drawn (V0.11.87).
  useAssistantCommands({
    ready: Boolean(capabilities) && !readOnly && briefLoaded && !held && !isBusy && !isLoadingChat,
    handle: (queued) => {
      const label = queued.message.trim() || (queued.capability ? capabilityLabel(capabilities, queued.capability) : "");
      if (queued.capability === "workspace_overview" || queued.capability === "summarize_chat" || (queued.message.trim() && label)) {
        send({ message: queued.message.trim(), capability: queued.capability }, label);
        setSelected(null);
      } else if (queued.capability) {
        // Only the action was chosen: select it and let the person type.
        setSelected(queued.capability);
        input.current?.focus();
      }
    },
  });

  async function openChat(conversationId: string) {
    const token = ++view.current;
    setActiveId(conversationId);
    rememberChat(workspaceId, conversationId);
    setTurns([]);
    setIsLoadingChat(true);
    try {
      const detail = await getSharedAgentConversation(accessToken, conversationId);
      if (token !== view.current) return;
      setTurns(detail.turns.map(storedTurn));
      setScopeAll(Boolean(detail.conversation.all_workspaces));
      setChatModelId(detail.conversation.model_id ?? null);
      upsertConversation(detail.conversation);
    } catch (error) {
      if (token !== view.current) return;
      showToast("error", apiMessage(error, "This chat could not be loaded."));
      startNewChat();
    } finally {
      if (token === view.current) setIsLoadingChat(false);
    }
  }

  function startNewChat() {
    view.current += 1;
    setActiveId(null);
    setScopeAll(false);
    setChatModelId(null);
    rememberChat(workspaceId, null);
    setTurns([]);
    setIsLoadingChat(false);
    input.current?.focus();
    onChatChange?.(null);
  }

  const [scopeAll, setScopeAll] = useState(false);
  // The model picked for this chat (V0.9.86); none uses what the workspace resolves.
  const [chatModelId, setChatModelId] = useState<string | null>(null);
  const [sharedWithMe, setSharedWithMe] = useState<SharedConversation[]>([]);
  useEffect(() => {
    if (!showChats) return;
    let active = true;
    listSharedWithWorkspace(accessToken, workspaceId).then((list) => { if (active) setSharedWithMe(list); }).catch(() => { if (active) setSharedWithMe([]); });
    return () => { active = false; };
  }, [accessToken, workspaceId, showChats]);

  async function shareChat(conversation: AgentConversation, shared: boolean) {
    // Told before it is shared, when the chat holds replies that may restate the person's preferences (V0.11.41).
    if (shared) {
      const marked = repliesWithPersonalMemory(turns);
      if (marked > 0 && confirmShare && !(await confirmShare({ action: "Share anyway", description: `${marked} ${marked === 1 ? "reply in this chat was" : "replies in this chat were"} written with your personal memory in mind and may restate your preferences. Everyone in the workspace can read the shared chat.`, title: "Share this chat?" }))) return;
    }
    try {
      await shareSharedAgentConversation(accessToken, conversation.id, shared);
      upsertConversation({ ...conversation, shared });
      showToast("success", shared ? "This chat is shared with the workspace. Others can read it and continue it in a chat of their own." : "This chat is no longer shared.");
    } catch (error) {
      showToast("error", apiMessage(error, "The chat could not be shared."));
    }
  }

  async function continueShared(shared: SharedConversation) {
    try {
      const copy = await continueSharedConversation(accessToken, workspaceId, shared.id);
      upsertConversation(copy);
      setShowChats(false);
      void openChat(copy.id);
    } catch (error) {
      showToast("error", apiMessage(error, "That chat could not be copied."));
    }
  }

  function upsertConversation(conversation: AgentConversation) {
    setConversations((current) => [conversation, ...current.filter((entry) => entry.id !== conversation.id)]
      .sort((a, b) => b.updated_at.localeCompare(a.updated_at)));
  }

  async function run(turn: ThreadTurn) {
    // What the person sends is shown, wherever they had scrolled to.
    latest.follow();
    const token = view.current;
    const conversationId = activeId;
    setTurns((current) => [...current.filter((entry) => entry.key !== turn.key), { ...turn, status: "pending", reply: undefined }]);
    try {
      // In Agent mode a message is followed live: each step as it is taken, and a Stop (V0.9.43).
      const live = Boolean(capabilities?.agent_mode) && !scopeAll && !turn.request.capability && !turn.request.artifact_id;
      let response: AgentTurnResponse;
      if (live) {
        const started = await startSharedAgentRun(accessToken, workspaceId, turn.request, conversationId ?? undefined, scopeAll);
        setTurns((current) => current.map((entry) => entry.key === turn.key ? { ...entry, runId: started.run_id, steps: [] } : entry));
        response = await streamSharedAgentRun(accessToken, started.run_id, (step: AgentStep) => {
          setTurns((current) => current.map((entry) => entry.key === turn.key ? { ...entry, steps: [...(entry.steps ?? []), step.summary] } : entry));
          if (token === view.current) announce(step.summary);
        }, new AbortController().signal);
      } else {
        response = await sendSharedAgentMessage(accessToken, workspaceId, turn.request, conversationId ?? undefined, scopeAll);
      }
      const { conversation, turn: saved } = response;
      upsertConversation(conversation);
      if (token !== view.current) return;
      if (!conversationId) {
        setActiveId(conversation.id);
        rememberChat(workspaceId, conversation.id);
        onChatChange?.(conversation.id);
      }
      setTurns((current) => current.map((entry) => entry.key === turn.key ? { ...storedTurn(saved), fresh: true } : entry));
      announce(`${ASSISTANT_NAME} answered. ${spokenText(saved.reply.reply_markdown)}`);
    } catch (error) {
      if (error instanceof SharedApiError && error.code === "cairn_not_ready") refreshBrief();
      showToast("error", apiMessage(error, `${ASSISTANT_NAME} could not reply.`));
      if (token !== view.current) return;
      setTurns((current) => current.map((entry) => entry.key === turn.key ? { ...entry, status: "failed" } : entry));
      announce("No reply. The request did not complete.");
    }
  }

  function send(request: AgentMessage, label: string) {
    if (readOnly || isBusy || isLoadingChat) return;
    pendingCounter.current += 1;
    void run({ key: `pending-${pendingCounter.current}`, request: chatModelId && !request.model_id ? { ...request, model_id: chatModelId } : request, label, status: "pending" });
  }

  /** Puts a question again to another model offered here (V0.13.82); both answers stay in the chat, which goes on with that model. */
  function askAnother(turn: ThreadTurn, modelId: string) {
    setChatModelId(modelId);
    send({ ...turn.request, model_id: modelId }, turn.label);
  }

  function submit(event?: FormEvent<HTMLFormElement>) {
    event?.preventDefault();
    const message = draft.trim();
    if (!message) return;
    send({ message, capability: selected }, message);
    setDraft("");
  }

  function onComposerKey(event: KeyboardEvent<HTMLTextAreaElement>) {
    if (sendsMessage({ key: event.key, ctrlKey: event.ctrlKey, metaKey: event.metaKey, shiftKey: event.shiftKey, altKey: event.altKey, isComposing: event.nativeEvent.isComposing })) {
      event.preventDefault();
      submit();
    }
  }

  function choose(capability: AgentCapability) {
    if (capability === "workspace_overview" || capability === "summarize_chat") {
      send({ message: "", capability }, capabilityLabel(capabilities, capability));
      setSelected(null);
      return;
    }
    setSelected((current) => current === capability ? null : capability);
    input.current?.focus();
  }

  /** Uploads files into the workspace from the chat: each is stored and indexed by the upload, and CAIRN records it as a message. */
  async function uploadFiles(files: File[]) {
    if (!files.length || isBusy || isLoadingChat) return;
    const token = view.current;
    setIsUploading(true);
    let conversationId = activeId;
    try {
      for (const file of files) {
        try {
          const artifact = await uploadSharedArtifact(accessToken, workspaceId, file);
          const { conversation, turn: saved } = await attachSharedAgentFile(accessToken, workspaceId, artifact.id, conversationId ?? undefined);
          upsertConversation(conversation);
          if (token !== view.current) return;
          if (!conversationId) {
            conversationId = conversation.id;
            setActiveId(conversation.id);
            rememberChat(workspaceId, conversation.id);
            onChatChange?.(conversation.id);
          }
          setTurns((current) => [...current, storedTurn(saved)]);
        } catch (error) {
          showToast("error", apiMessage(error, `${file.name} could not be uploaded.`));
        }
      }
    } finally {
      setIsUploading(false);
    }
  }

  /** Files dropped on the message box are attached as chosen ones are. */
  const composerDrop = useFileDrop(canUpload, (files) => void uploadFiles(files));

  /** Acts on the files selected in a reply's list: the message names them by id, and CAIRN proposes the change for the person to confirm. */
  function actOnSelection(turnKey: string, action: "move" | "trash" | "status") {
    const ids = selection[turnKey] ?? [];
    if (!ids.length) return;
    if (action === "status") {
      setStatusFor(turnKey);
      return;
    }
    if (action === "move") {
      setMoveFolder("");
      setMoveFor(turnKey);
      return;
    }
    send({ message: "Trash the selected files", capability: "manage_files", artifact_ids: ids }, `Move ${ids.length} ${ids.length === 1 ? "file" : "files"} to the trash`);
    setSelection((current) => ({ ...current, [turnKey]: [] }));
  }

  function actOnCard(card: MemoryCardSummary, action: "update" | "delete") {
    if (action === "update") {
      setEditText("");
      setEditCard(card);
      return;
    }
    send({ message: `Delete the memory card “${card.title}”`, capability: "manage_memory" }, `Delete the memory card “${card.title}”`);
  }

  function submitCardEdit() {
    const text = editText.trim();
    if (!editCard || text.length < 8) return;
    send({ message: `Update the memory card “${editCard.title}”: ${text}`, capability: "manage_memory" }, `Update the memory card “${editCard.title}”`);
    setEditCard(null);
  }

  function submitStatus() {
    const ids = statusFor ? selection[statusFor] ?? [] : [];
    if (!statusFor || !ids.length) return;
    const words = STATUS_CHOICES.find((choice) => choice.id === statusChoice)?.say ?? statusChoice;
    send({ message: `Mark the selected files as ${words}`, capability: "manage_files", artifact_ids: ids }, `Mark ${ids.length} ${ids.length === 1 ? "file" : "files"} as ${words}`);
    setSelection((current) => ({ ...current, [statusFor]: [] }));
    setStatusFor(null);
  }

  function submitMove() {
    const ids = moveFor ? selection[moveFor] ?? [] : [];
    const folder = moveFolder.trim();
    if (!moveFor || !ids.length || !folder) return;
    send({ message: `Move the selected files to ${folder}`, capability: "manage_files", artifact_ids: ids }, `Move ${ids.length} ${ids.length === 1 ? "file" : "files"} to ${folder}`);
    setSelection((current) => ({ ...current, [moveFor]: [] }));
    setMoveFor(null);
  }

  function summarize(artifactId: string, title: string) {
    send({ message: title, capability: "summarize_file", artifact_id: artifactId }, `Summarize ${title}`);
  }

  /** Confirms or dismisses what CAIRN proposed. The action runs on the server as the person; the turn comes back with its outcome. */
  /** Hides what the person dismissed and offers Undo; the server is told when the time to undo is up, or when the panel closes. */
  function deferDismissal(key: string, message: string, send: () => Promise<void>) {
    setHiding((current) => [...current, key]);
    let toastId = 0;
    let timer = 0;
    const finish = async () => {
      window.clearTimeout(timer);
      pendingDismissals.current.delete(key);
      dismissToast(toastId);
      try { await send(); } finally { setHiding((current) => current.filter((entry) => entry !== key)); }
    };
    pendingDismissals.current.set(key, finish);
    timer = window.setTimeout(() => void finish(), TOAST_ACTION_MS);
    toastId = showToast("info", message, {
      label: "Undo",
      run: () => {
        window.clearTimeout(timer);
        pendingDismissals.current.delete(key);
        setHiding((current) => current.filter((entry) => entry !== key));
      },
    });
  }

  async function decideChangeset(turnId: string, action: "confirm" | "dismiss", proposalIds: string[], confirmCounts: Record<string, number>) {
    if (action === "dismiss") {
      deferDismissal(`${turnId}/changeset`, "Those changes are dismissed.", async () => {
        try {
          const saved = await dismissSharedAgentChangeset(accessToken, turnId);
          setTurns((current) => current.map((entry) => entry.key === turnId ? storedTurn(saved) : entry));
        } catch (error) {
          showToast("error", apiMessage(error, "Those changes could not be dismissed."));
        }
      });
      return;
    }
    setDeciding(`${turnId}/changeset`);
    try {
      const saved = await (action === "confirm" ? confirmSharedAgentChangeset(accessToken, turnId, proposalIds, confirmCounts) : dismissSharedAgentChangeset(accessToken, turnId));
      setTurns((current) => current.map((entry) => entry.key === turnId ? storedTurn(saved) : entry));
      if (action === "confirm") showToast(saved.reply.changeset?.state === "applied" ? "success" : "error", saved.reply.changeset?.outcome ?? "Done.");
    } catch (error) {
      showToast("error", apiMessage(error, action === "confirm" ? "Those changes could not be applied." : "Those changes could not be dismissed."));
    } finally {
      setDeciding(null);
    }
  }

  async function offerPlaybook(turnId: string) {
    try {
      const saved = await offerSharedAgentPlaybook(accessToken, turnId);
      setTurns((current) => current.map((entry) => entry.key === turnId ? storedTurn(saved) : entry));
      showToast("success", "Review the playbook below and confirm it to save it.");
    } catch (error) {
      showToast("error", apiMessage(error, "That could not be offered as a playbook."));
    }
  }

  async function decide(turnId: string, proposal: AgentProposal, action: "confirm" | "dismiss", confirmCount?: number) {
    if (action === "dismiss") {
      deferDismissal(`${turnId}/${proposal.id}`, "Dismissed.", async () => {
        try {
          const saved = await dismissSharedAgentProposal(accessToken, turnId, proposal.id);
          setTurns((current) => current.map((entry) => entry.key === turnId ? storedTurn(saved) : entry));
        } catch (error) {
          showToast("error", apiMessage(error, "That could not be dismissed."));
        }
      });
      return;
    }
    setDeciding(`${turnId}/${proposal.id}`);
    try {
      const saved = await (action === "confirm" ? confirmSharedAgentProposal(accessToken, turnId, proposal.id, confirmCount) : dismissSharedAgentProposal(accessToken, turnId, proposal.id));
      setTurns((current) => current.map((entry) => entry.key === turnId ? storedTurn(saved) : entry));
      if (action === "confirm") showToast("success", saved.reply.proposals?.find((entry) => entry.id === proposal.id)?.outcome ?? "Done.");
    } catch (error) {
      showToast("error", apiMessage(error, action === "confirm" ? "That could not be done." : "That could not be dismissed."));
    } finally {
      setDeciding(null);
    }
  }

  async function renameChat(conversation: AgentConversation) {
    const title = renameValue.trim();
    const show = (name: string) => setConversations((current) => current.map((entry) => entry.id === conversation.id ? { ...entry, title: name } : entry));
    setChatDialog(null);
    const result = await optimistic({
      apply: () => show(title),
      rollback: () => show(conversation.title),
      send: () => renameSharedAgentConversation(accessToken, conversation.id, title),
      failure: "The chat could not be renamed.",
    });
    if (!result.ok) return;
    upsertConversation(result.value);
    showToast("success", "Chat renamed.");
  }

  async function deleteChat(conversation: AgentConversation) {
    setIsSavingChat(true);
    try {
      await deleteSharedAgentConversation(accessToken, conversation.id);
      setConversations((current) => current.filter((entry) => entry.id !== conversation.id));
      if (conversation.id === activeId) startNewChat();
      setChatDialog(null);
      showToast("success", "Chat deleted.");
    } catch (error) {
      showToast("error", apiMessage(error, "The chat could not be deleted."));
    } finally {
      setIsSavingChat(false);
    }
  }

  const dialog = chatDialog?.kind === "rename"
    ? <Dialog footer={<><DialogCancel onClick={() => setChatDialog(null)} /><Button busy={isSavingChat} disabled={!renameValue.trim()} type="submit" variant="main">Rename</Button></>} onClose={() => setChatDialog(null)} onSubmit={() => { if (renameValue.trim()) void renameChat(chatDialog.conversation); }} open title="Rename chat">
      <Field label="Chat name" required><Input maxLength={NAME_CHARS} onChange={(event) => setRenameValue(event.target.value)} value={renameValue} /></Field>
    </Dialog>
    : chatDialog?.kind === "delete"
      ? <Dialog description={<>Delete <strong>{chatDialog.conversation.title}</strong> and its {chatDialog.conversation.turn_count} {chatDialog.conversation.turn_count === 1 ? "message" : "messages"}? This cannot be undone.</>} footer={<><DialogCancel onClick={() => setChatDialog(null)} /><Button busy={isSavingChat} onClick={() => void deleteChat(chatDialog.conversation)} variant="danger">Delete chat</Button></>} onClose={() => setChatDialog(null)} open title="Delete chat" />
      : null;

  const moveDialog = moveFor
    ? <Dialog description="Name the folder, or its path (Runbooks / Payments). You confirm the move before anything changes." footer={<><DialogCancel onClick={() => setMoveFor(null)} /><Button disabled={!moveFolder.trim()} type="submit" variant="main">Propose the move</Button></>} onClose={() => setMoveFor(null)} onSubmit={submitMove} open title={`Move ${(selection[moveFor] ?? []).length} ${(selection[moveFor] ?? []).length === 1 ? "file" : "files"}`}>
      <Field label="Folder" required><Input maxLength={200} onChange={(event) => setMoveFolder(event.target.value)} placeholder="Runbooks, or top level" value={moveFolder} /></Field>
    </Dialog>
    : null;

  const cardDialog = editCard
    ? <Dialog description="Write the card's new text. You see it next to the old one and confirm before anything changes." footer={<><DialogCancel onClick={() => setEditCard(null)} /><Button disabled={editText.trim().length < 8} type="submit" variant="main">Propose the change</Button></>} onClose={() => setEditCard(null)} onSubmit={submitCardEdit} open title={`Change “${editCard.title}”`}>
      <Field label="New text" required><Textarea onChange={(event) => setEditText(event.target.value)} rows={6} value={editText} /></Field>
    </Dialog>
    : null;

  const statusDialog = statusFor
    ? <Dialog description="The state shows in the evidence list. You confirm the change before anything happens." footer={<><DialogCancel onClick={() => setStatusFor(null)} /><Button type="submit" variant="main">Propose the change</Button></>} onClose={() => setStatusFor(null)} onSubmit={submitStatus} open title={`Mark ${(selection[statusFor] ?? []).length} ${(selection[statusFor] ?? []).length === 1 ? "file" : "files"}`}>
      <fieldset className="shared-assistant-status-choices">
        {STATUS_CHOICES.map((choice) => <label key={choice.id}><input checked={statusChoice === choice.id} name="evidence-state" onChange={() => setStatusChoice(choice.id)} type="radio" /> {choice.label}</label>)}
      </fieldset>
    </Dialog>
    : null;

  return <StepsOpenContext.Provider value={capabilities?.preferences?.steps_open ?? false}><section className="shared-assistant" aria-label={`${ASSISTANT_NAME}, the workspace assistant`}>
    {dialog}
    {moveDialog}
    {statusDialog}
    {cardDialog}
    {optionsHost ? createPortal(<>{chatTools(false)}<ChatOptions capabilities={capabilities} conversation={activeConversation} onDelete={() => activeConversation && setChatDialog({ kind: "delete", conversation: activeConversation })} onOpenArtifact={onOpenArtifact} onRename={() => { if (activeConversation) { setRenameValue(activeConversation.title); setChatDialog({ kind: "rename", conversation: activeConversation }); } }} replies={turns.map((turn) => turn.reply)} /></>, optionsHost) : null}
    {hideChatList ? null : <div className="shared-assistant-toolbar">
      <Truncate as="strong" text={activeConversation?.title ?? "New chat"} />
      {hideChatList ? null : <>
        {/* One menu for the chat (V0.11.388): Export, Feedback, Rename and Delete. */}
        {exchanges.length ? <ActionMenu items={[
          { icon: <DownloadSimple size={ICON_SIZE.sm} />, label: "Export chat", onSelect: () => void chatExport.exportChat() },
          { icon: <CairnIcon size={ICON_SIZE.sm} />, label: `Give ${ASSISTANT_NAME} feedback`, onSelect: () => setFeedbackOpen(true) },
          ...(activeConversation ? [
            { icon: <Pencil size={ICON_SIZE.sm} />, label: "Rename chat", onSelect: () => { setRenameValue(activeConversation.title); setChatDialog({ kind: "rename", conversation: activeConversation }); } },
            { destructive: true, icon: <Trash size={ICON_SIZE.sm} />, label: "Delete chat", onSelect: () => setChatDialog({ kind: "delete", conversation: activeConversation }) },
          ] : []),
        ]} label="Chat actions" /> : null}
        <ChatFeedback accessToken={accessToken} key={activeId ?? "new"} onOpenChange={setFeedbackOpen} open={feedbackOpen} />
        <IconButton aria-expanded={showChats} label="Chat history" onClick={() => setShowChats((current) => !current)} size="sm"><History size={ICON_SIZE.md} /></IconButton>
        <IconButton disabled={isBusy} label="New chat" onClick={() => { startNewChat(); setShowChats(false); }} size="sm"><Plus size={ICON_SIZE.md} /></IconButton>
      </>}
    </div>}
    {showChats && !hideChatList ? <nav className="shared-assistant-chats" aria-label={`${ASSISTANT_NAME} chats`}>
      {/* Chats by date, found by their title (V0.11.384). */}
      {conversations.length > 5 ? <SearchField aria-label="Find a chat" className="shared-assistant-chats-search" onValueChange={setChatSearch} placeholder="Find a chat by its title" value={chatSearch} /> : null}
      {conversations.length ? (() => {
        const words = chatSearch.trim().toLowerCase();
        const found = conversations.filter((conversation) => !words || conversation.title.toLowerCase().includes(words));
        if (!found.length) return <p className="shared-assistant-chats-empty">No chat has that title.</p>;
        return (["Today", "Yesterday", "This week", "Older"] as const).map((bucket) => {
          const inBucket = found.filter((conversation) => dateBucket(conversation.updated_at) === bucket);
          return inBucket.length ? <section aria-label={bucket} key={bucket}><h4 className="shared-assistant-chats-heading">{bucket}</h4><ul className="rm-option-list">{inBucket.map((conversation) => {
        const isActive = conversation.id === activeId;
        return <li className={isActive ? "rm-option-row active" : "rm-option-row"} key={conversation.id}>
          <Tooltip content={conversation.title}><button aria-current={isActive ? "page" : undefined} className="rm-option" disabled={isBusy} onClick={() => { setShowChats(false); void openChat(conversation.id); onChatChange?.(conversation.id); }} type="button">
            <Message size={ICON_SIZE.sm} />
            <span className="rm-option-text"><strong>{conversation.title}</strong><small>{formatRecentTime(conversation.updated_at)} · {conversation.turn_count} {conversation.turn_count === 1 ? "message" : "messages"}</small></span>
          </button></Tooltip>
          <ActionMenu items={[
            { label: conversation.shared ? "Stop sharing" : "Share with the workspace", icon: <Message size={ICON_SIZE.sm} />, onSelect: () => void shareChat(conversation, !conversation.shared) },
            { label: "Rename", icon: <Pencil size={ICON_SIZE.sm} />, onSelect: () => { setRenameValue(conversation.title); setChatDialog({ kind: "rename", conversation }); } },
            { label: "Delete chat", icon: <Trash size={ICON_SIZE.sm} />, destructive: true, onSelect: () => setChatDialog({ kind: "delete", conversation }) },
          ]} label={`Actions for chat ${conversation.title}`} />
        </li>;
      })}</ul></section> : null;
        });
      })() : <p className="shared-assistant-chats-empty">Your chats appear here. Only you can see them, unless you share one.</p>}
      {sharedWithMe.length ? <>
        <h4>Shared with the workspace</h4>
        <ul className="rm-option-list">{sharedWithMe.map((shared) => <li className="rm-option-row" key={shared.id}>
          <span className="rm-option-text"><strong>{shared.title}</strong><small>{shared.shared_by_name} · {formatRecentTime(shared.shared_at)} · {shared.turn_count} {shared.turn_count === 1 ? "message" : "messages"}</small></span>
          <Button disabled={isBusy} onClick={() => void continueShared(shared)} type="button" variant="secondary">Continue in my chat</Button>
        </li>)}</ul>
      </> : null}
      <RoutinesPanel accessToken={accessToken} canWrite={canUpload} workspaceId={workspaceId} />
    </nav> : null}
    <div className="shared-assistant-main" ref={mainBox}>
      <div aria-busy={isBusy || isLoadingChat} aria-label="Conversation" className="shared-assistant-thread" ref={threadBox} role="group">
        {isLoadingChat ? <SkeletonList label="Loading chat" rows={4} /> : turns.length ? turns.map((turn) => <article className="shared-assistant-turn" key={turn.key}>
          <div className="shared-assistant-request"><p>{turn.label}</p>{turn.request.capability ? <span>{capabilityLabel(capabilities, turn.request.capability)}</span> : null}</div>
          {turn.status === "pending" ? <div className="shared-assistant-live"><p aria-live="polite" className="shared-thinking-row" role="status"><CairnLoader /><span className="shared-thinking">CAIRN is thinking…</span></p>{turn.steps?.length ? <ol>{turn.steps.map((step, index) => <li key={`${index}-${step}`}>{step}</li>)}</ol> : null}{turn.runId ? <Button onClick={() => void cancelSharedAgentRun(accessToken, turn.runId as string).catch(() => undefined)} variant="secondary">Stop</Button> : null}</div> : null}
          {turn.status === "failed" ? <div className="shared-assistant-failed"><span>No reply. The request did not complete and was not saved.</span><Button disabled={isBusy || readOnly} onClick={() => void run(turn)} variant="secondary"><Refresh size={ICON_SIZE.sm} /> Retry</Button></div> : null}
          {turn.reply ? <Reply accessToken={accessToken} canSummarize={canSummarize} capabilities={capabilities} canManage={canUpload} deciding={deciding} hiding={hiding} isBusy={isBusy} onActOnCard={actOnCard} onChangeset={(id, action, ids, counts) => void decideChangeset(id, action, ids, counts)} onActOnSelection={(action) => actOnSelection(turn.key, action)} onSelection={(ids) => setSelection((current) => ({ ...current, [turn.key]: ids }))} selection={selection[turn.key] ?? []} onDecide={(proposal, action) => void decide(turn.key, proposal, action)} onPlaybook={() => void offerPlaybook(turn.key)} onOpenArtifact={onOpenArtifact} onSummarize={summarize} animate={Boolean(turn.fresh)} onAskAnother={turn.request.message ? (modelId) => askAnother(turn, modelId) : undefined} reply={turn.reply} turnId={turn.key} /> : null}
          {turn.reply?.reply_markdown.trim() ? <AnswerActions reply={turn.reply} /> : null}
        </article>) : readOnly ? null : variant === "page"
          ? <div className="shared-assistant-welcome">
            <CairnIcon size={56} weight="fill" />
            <strong>{capabilities?.welcome?.greeting || "How can I help?"}</strong>
          </div>
          : <div className="shared-assistant-intro">
          <CairnIcon size={22} />
          <strong>{capabilities?.welcome?.greeting || <>Hi, I&apos;m {ASSISTANT_NAME}. What do you need from this workspace?</>}</strong>
          <span>Pick an action below or just type. Requests are matched to one of these actions; anything else gets a short reply for now. Chats are saved so you can come back to them.</span>
        </div>}
        {variant === "page" ? null : <div ref={threadEnd} />}
      </div>
      <div className="shared-assistant-dock">
      {latest.away ? <div className="rm-jump-latest"><Button onClick={latest.jump} variant="secondary">{jumpLabel(latest.unseen)}</Button></div> : null}
      {readOnly ? <div className="shared-cairn-held">{composerHeader}<div className="shared-cairn-setup" role="status"><strong>Read-only</strong><p>No AI model is set up for you in this workspace, so {ASSISTANT_NAME} cannot answer here. Its chats stay readable.</p></div></div> : held && brief ? <div className="shared-cairn-held">{composerHeader}<CairnBriefNotice accessToken={accessToken} brief={brief} onPrepare={() => void prepareBrief()} workspaceId={workspaceId} /></div> : variant === "page" ? <form className="shared-assistant-composer shared-assistant-composer-page" onSubmit={submit} {...composerDrop.props}>
        {composerDrop.dragging ? <DropHint>Drop to attach files</DropHint> : null}
        {composerHeader}
        <input aria-label="Attach files" className="shared-upload-native-input" hidden multiple onChange={(event) => { const chosen = Array.from(event.target.files ?? []); event.target.value = ""; void uploadFiles(chosen); }} ref={fileInput} type="file" />
        <div className="shared-assistant-box">
          <MenuPrimitive.Root>
            <MenuPrimitive.Trigger asChild>
              <IconButton appearance="plain" className="shared-assistant-more" label="Actions" size="sm" type="button"><Plus size={ICON_SIZE.lg} /></IconButton>
            </MenuPrimitive.Trigger>
            <MenuPrimitive.Portal>
              <MenuPrimitive.Content align="start" aria-label={`${ASSISTANT_NAME} actions`} className="rm-action-menu" side="top" sideOffset={8}>
                {canUpload ? <MenuPrimitive.Item className="rm-action-item" disabled={isBusy || isLoadingChat} onSelect={() => fileInput.current?.click()} title="Upload files into this workspace. They are indexed, so I can search and answer from them.">
                  <Paperclip size={ICON_SIZE.md} /><span>Attach files</span>
                </MenuPrimitive.Item> : null}
                {capabilityGroups(orderCapabilities(capabilities?.capabilities ?? [], template?.assistant)).map(([group, members]) => <MenuPrimitive.Group key={group}>
                  <MenuPrimitive.Label className="rm-action-heading">{group}</MenuPrimitive.Label>
                  {members.map((capability) => {
                    const Icon = CAPABILITY_ICONS[capability.id];
                    return <MenuPrimitive.Item className="rm-action-item" disabled={!capability.available || isBusy || isLoadingChat} key={capability.id} onSelect={() => choose(capability.id)} title={capability.available ? capability.description : `${capability.description} Needs an AI provider enabled in Settings.`}>
                      <Icon size={ICON_SIZE.md} weight={selected === capability.id ? "fill" : "regular"} /><span>{capability.label}</span>
                    </MenuPrimitive.Item>;
                  })}
                </MenuPrimitive.Group>)}
                {capabilities?.abilities?.length ? <MenuPrimitive.Group>
                  <MenuPrimitive.Label className="rm-action-heading">Abilities</MenuPrimitive.Label>
                  {capabilities.abilities.map((ability) => <MenuPrimitive.Item className="rm-action-item" disabled={isBusy || isLoadingChat || ability.needs_agent_mode} key={ability.id} onSelect={() => { setSelected(null); setDraft(ability.inputs.length ? `${ability.command}${NL}${ability.inputs.map((field) => `${field.label}: `).join(NL)}` : `${ability.command} `); input.current?.focus(); }} title={ability.needs_agent_mode ? `${ability.name} needs Agent mode, which this workspace's model does not run in.` : ability.description || `Run ${ability.name} with ${ability.command}.`}>
                    <CairnIcon size={ICON_SIZE.md} /><span>{ability.name}</span><small className="shared-muted-copy">{ability.command}</small>
                  </MenuPrimitive.Item>)}
                </MenuPrimitive.Group> : null}
              </MenuPrimitive.Content>
            </MenuPrimitive.Portal>
          </MenuPrimitive.Root>
          <div className="shared-assistant-box-field">
            {selectedInfo ? <span className="shared-assistant-chip">{selectedInfo.label}<button aria-label={`Stop using ${selectedInfo.label}`} className="shared-assistant-chip-stop" onClick={() => setSelected(null)} type="button"><Clear size={ICON_SIZE.sm} /></button></span> : null}
            <Textarea aria-label={`Message ${ASSISTANT_NAME}`} onChange={(event) => setDraft(event.target.value)} onKeyDown={onComposerKey} placeholder={selectedInfo?.placeholder ?? "Ask, search, or name a file…"} ref={input} rows={1} value={draft} />
          </div>
          <IconButton appearance="plain" busy={isBusy} className="shared-assistant-send" disabled={isLoadingChat || !draft.trim()} label="Send" size="sm" type="submit"><ArrowElbowDownLeft size={ICON_SIZE.lg} /></IconButton>
        </div>
        <div className="shared-assistant-footer">
          <p className="shared-ai-generated-note">{AI_CAN_BE_WRONG}</p>
          <div className="shared-assistant-model">{usage}{budgetNote(capabilities?.budget)}{capabilities?.models && capabilities.models.length > 1 ? <ModelPicker models={capabilities.models} onChange={setChatModelId} selected={chatModelId} /> : <p>{capabilities ? (capabilities.provider_name ? `Model: ${capabilities.model ?? "provider default"} · ${capabilities.models?.length === 1 ? whereItGoes(capabilities.models[0]) : capabilities.provider_name}` : "No AI provider: file lookup and search only") : ""}</p>}</div>
        </div>
      </form> : <form className="shared-assistant-composer" onSubmit={submit} {...composerDrop.props}>
        {composerDrop.dragging ? <DropHint>Drop to attach files</DropHint> : null}
        <div className="shared-assistant-actions" role="group" aria-label={`${ASSISTANT_NAME} actions`}>
          {orderCapabilities(capabilities?.capabilities ?? [], template?.assistant).map((capability) => {
            const Icon = CAPABILITY_ICONS[capability.id];
            return <Tooltip content={capability.available ? capability.description : `${capability.description} Needs an AI provider enabled in Settings.`}><span className="rm-tooltip-anchor"><Button aria-pressed={selected === capability.id} className={selected === capability.id ? "active" : ""} disabled={!capability.available || isBusy || isLoadingChat} key={capability.id} onClick={() => choose(capability.id)} type="button" variant="secondary"><Icon size={ICON_SIZE.sm} />{capability.label}</Button></span></Tooltip>;
          })}
        </div>
        <div className="shared-assistant-input">
          <Textarea aria-label={`Message ${ASSISTANT_NAME}`} onChange={(event) => setDraft(event.target.value)} onKeyDown={onComposerKey} placeholder={selectedInfo?.placeholder ?? "Ask, search, or name a file…"} ref={input} rows={2} value={draft} />
          <Button aria-label="Send" busy={isBusy} disabled={isLoadingChat || !draft.trim()} type="submit" variant="main"><Send size={ICON_SIZE.md} /></Button>
        </div>
        {usage}
        <div className="shared-assistant-footnote">
          <span>Enter or {submitShortcutLabel()} sends; Shift+Enter adds a line.</span>
          <span>{capabilities?.provider_name ? <><Brain size={ICON_SIZE.sm} /> AI actions use {capabilities.provider_name}. Search and file lookup stay on the server.</> : "No AI provider is enabled, so file lookup and search are available. An administrator can enable AI in Settings."}</span>
        </div>
        <p className="shared-ai-generated-note">{AI_CAN_BE_WRONG}</p>
      </form>}
      </div>
      {variant === "page" ? <div ref={threadEnd} /> : null}
    </div>
  </section></StepsOpenContext.Provider>;
}

function capabilityLabel(capabilities: AgentCapabilities | null, id: AgentCapability) {
  return capabilities?.capabilities.find((capability) => capability.id === id)?.label ?? id.replace(/_/g, " ");
}

/** The one standing line under the message box (V0.9.142): no reply says how it was routed. */
const AI_CAN_BE_WRONG = "AI responses can be inaccurate. Check the cited sources.";

const EVIDENCE_PREVIEW_LIMIT = 5;

const STATE_BADGES: Record<string, string> = { verified: "verified", needs_review: "needs review", outdated: "outdated", superseded: "superseded" };

function Evidence({ accessToken, citations, isQuestion, onOpenArtifact, trust }: { accessToken: string; citations: AgentReply["citations"]; isQuestion: boolean; onOpenArtifact: (artifactId: string) => void; trust?: AgentReply["trust"] }) {
  const badgeOf = (artifactId: string) => { const found = trust?.sources.find((source) => source.artifact_id === artifactId); return found?.untrusted ? `from ${found.untrusted}` : found ? STATE_BADGES[found.state] ?? null : null; };
  const [showAll, setShowAll] = useState(false);
  const hidden = citations.length - EVIDENCE_PREVIEW_LIMIT;
  const renderCitation = (citation: AgentReply["citations"][number], index: number, onOpen: (artifactId: string) => void) => <span className="shared-assistant-citation-row" key={`${citation.artifact_id}-${citation.chunk_id ?? "artifact"}`}>
    <button className="shared-assistant-citation" onClick={() => onOpen(citation.artifact_id)} type="button">{/* Answers cite their passages as [1], [2]… in this order. */}{isQuestion ? `[${index + 1}] ` : ""}{citation.title} · {citation.path}{citationLines({ ...citation, end_line: null, commit: null })}</button>
    {citationChange(citation) ? <small className="shared-citation-change">{citationChange(citation)}</small> : null}
    {badgeOf(citation.artifact_id) ? <small className="shared-citation-change">{badgeOf(citation.artifact_id)}</small> : null}
    <ViewAtCommit accessToken={accessToken} citation={citation} />
  </span>;
  return <details className="shared-assistant-fold">
    <summary><CaretRight className="shared-fold-chevron" size={ICON_SIZE.sm} />What {ASSISTANT_NAME} read</summary>
    <div className="shared-ai-citations">
    {trust?.summary ? <small>{trust.summary}</small> : null}
    {citations.slice(0, EVIDENCE_PREVIEW_LIMIT).map((citation, index) => renderCitation(citation, index, onOpenArtifact))}
    {hidden > 0 ? <button className="shared-assistant-citation-more" onClick={() => setShowAll(true)} type="button">Show all {citations.length} sources</button> : null}
    </div>
    {showAll ? <Dialog size="lg" footer={<DialogCancel label="Close" onClick={() => setShowAll(false)} />} onClose={() => setShowAll(false)} open title={`What ${ASSISTANT_NAME} read (${citations.length})`}>
      <div className="shared-ai-citations shared-ai-citations-full">{citations.map((citation, index) => renderCitation(citation, index, (id) => { setShowAll(false); onOpenArtifact(id); }))}</div>
    </Dialog> : null}
</details>;
}

function traceDuration(milliseconds: number) {
  return milliseconds < 1000 ? `${milliseconds} ms` : `${(milliseconds / 1000).toFixed(1)} s`;
}

/** Whether "What CAIRN did" shows open, from the person's preferences (V0.9.114). */
const StepsOpenContext = createContext(false);

/** The steps of a run shown before *Show more*. */
const FOLDED_STEPS = 6;

/** What the model was sent for an answer (V0.13.69), fetched when asked for. */
function SentMessages({ accessToken, turnId }: { accessToken: string; turnId: string }) {
  const [messages, setMessages] = useState<{ role: string; text: string }[] | null>(null);
  async function load() {
    try { setMessages(await getSentMessages(accessToken, turnId)); }
    catch (error) { showToast("error", apiMessage(error, "What was sent could not be loaded.")); }
  }
  if (!messages) return <Button onClick={() => void load()} type="button" variant="secondary">See what was sent to the model</Button>;
  return <ol>{messages.map((message, index) => <li key={index}><small>{message.role}</small><pre>{message.text}</pre></li>)}</ol>;
}

/** What CAIRN did for one answer (V0.9.39): its steps, one line each, fetched when the list is opened. A trace is personal and expires, so an older answer may have none. */
/** The query and typed filters of a search step, as its summary words them. */
function searchedFor(summary: string): string | null {
  return /^Search evidence: (.*) → \d+ passages?$/.exec(summary)?.[1] ?? null;
}

function RunTrace({ accessToken, onSavePlaybook, turnId }: { accessToken: string; onSavePlaybook?: () => void; turnId: string }) {
  const [status, setStatus] = useState<"idle" | "loading" | "ready" | "none">("idle");
  const [run, setRun] = useState<AgentRun | null>(null);
  // A long run folds after six steps (V0.11.387).
  const [allSteps, setAllSteps] = useState(false);
  const openByPreference = useContext(StepsOpenContext);
  useEffect(() => { if (openByPreference) void open(true); }, []); // eslint-disable-line react-hooks/exhaustive-deps -- REACT-3: the preference opens the steps once, when they are first shown
  async function open(isOpen: boolean) {
    if (!isOpen || status !== "idle") return;
    setStatus("loading");
    try {
      setRun(await getSharedAgentRun(accessToken, turnId));
      setStatus("ready");
    } catch {
      setStatus("none");
    }
  }
  return <details className="shared-assistant-trace shared-assistant-fold" onToggle={(event) => void open(event.currentTarget.open)} open={openByPreference || undefined}>
    <summary><CaretRight className="shared-fold-chevron" size={ICON_SIZE.sm} />What {ASSISTANT_NAME} did</summary>
    {status === "loading" ? <p className="shared-muted-copy">Loading the steps…</p> : null}
    {status === "none" ? <p className="shared-muted-copy">There is no record of the steps behind this answer. Answers from before runs were recorded, and old ones, have none.</p> : null}
    {status === "ready" && run ? <>
      {onSavePlaybook && run.steps.filter((step) => step.kind === "tool" && !step.error).length >= 3 ? <Button onClick={onSavePlaybook} type="button" variant="secondary">Save how {ASSISTANT_NAME} did this as a playbook</Button> : null}
      <ol>{(allSteps ? run.steps : run.steps.slice(0, FOLDED_STEPS)).map((step) => <li key={step.position}>
        <span>{step.summary}</span>
        {step.tool === "search_evidence" && searchedFor(step.summary) ? <Button onClick={() => navigate(`/spaces/${encodeURIComponent(run.workspace_id)}/retrieval?q=${encodeURIComponent(searchedFor(step.summary) ?? "")}`)} type="button" variant="secondary">Search this again</Button> : null}
        <small>{[step.tool, step.duration_ms > 0 ? traceDuration(step.duration_ms) : null, step.evidence.length ? `${step.evidence.length} ${step.evidence.length === 1 ? "file" : "files"}: ${step.evidence.slice(0, 3).map((file) => file.title).join(", ")}${step.evidence.length > 3 ? ", …" : ""}` : null, step.error].filter(Boolean).join(" · ")}</small>
      </li>)}</ol>
      {run.steps.length > FOLDED_STEPS ? <Button aria-expanded={allSteps} onClick={() => setAllSteps((current) => !current)} type="button" variant="secondary">{allSteps ? "Show fewer steps" : `Show ${run.steps.length - FOLDED_STEPS} more ${run.steps.length - FOLDED_STEPS === 1 ? "step" : "steps"}`}</Button> : null}
      <small className="shared-muted-copy">{run.step_count} {run.step_count === 1 ? "step" : "steps"} · {traceDuration(run.duration_ms)}{run.input_tokens + run.output_tokens > 0 ? ` · ${run.input_tokens + run.output_tokens} tokens${typeof run.cost_micros !== "number" ? "" : run.cost_micros ? ` · ${formatDollars(run.cost_micros)}` : " · free"}` : ""}{run.model ? ` · ${run.model}` : ""}</small>
      {run.model ? <SentMessages accessToken={accessToken} turnId={turnId} /> : null}
    </> : null}
  </details>;
}

/** A run's proposals as one set (V0.9.44): each change with a tick box, applied in order when the person confirms, stopping at the first failure. */
function Changeset({ deciding, onChangeset, reply, turnId }: { deciding: string | null; onChangeset: (action: "confirm" | "dismiss", proposalIds: string[], confirmCounts: Record<string, number>) => void; reply: AgentReply; turnId: string }) {
  const proposals = reply.proposals ?? [];
  const [ticked, setTicked] = useState<string[]>(() => proposals.map((proposal) => proposal.id));
  const [typed, setTyped] = useState<Record<string, string>>({});
  const set = reply.changeset;
  if (!set || proposals.length === 0) return null;
  const pending = set.state === "pending";
  const bulk = (proposal: AgentProposal) => Number((proposal.payload as { count?: number } | null)?.count ?? 0);
  const needsCount = (proposal: AgentProposal) => (proposal.untrusted_sources ?? []).length > 0 && (proposal.kind === "move_files" || proposal.kind === "trash_files") && bulk(proposal) > 10;
  const blocked = proposals.some((proposal) => ticked.includes(proposal.id) && needsCount(proposal) && Number(typed[proposal.id]) !== bulk(proposal));
  const counts = Object.fromEntries(proposals.filter((proposal) => ticked.includes(proposal.id) && needsCount(proposal)).map((proposal) => [proposal.id, bulk(proposal)]));
  const waiting = deciding === `${turnId}/changeset`;
  return <aside aria-label="Proposed changes" className={`shared-assistant-proposal shared-assistant-proposal-${set.state}`}>
    <strong>{proposals.length === 1 ? "1 proposed change" : `${proposals.length} proposed changes`}</strong>
    <ul className="shared-assistant-changeset">{proposals.map((proposal) => <li key={proposal.id}>
      {pending ? <Checkbox checked={ticked.includes(proposal.id)} label={proposal.title} onCheckedChange={(checked) => setTicked((current) => checked ? [...current, proposal.id] : current.filter((id) => id !== proposal.id))} /> : <span>{proposal.title}</span>}
      <div className="shared-markdown"><SafeMarkdown>{proposal.detail}</SafeMarkdown></div>
      {(proposal.untrusted_sources ?? []).length ? <small>Proposed after reading content from outside this workspace: {(proposal.untrusted_sources ?? []).join(", ")}.</small> : null}
      {pending && ticked.includes(proposal.id) && needsCount(proposal) ? <Field label={`Type ${bulk(proposal)} to confirm`}><Input inputMode="numeric" onChange={(event) => setTyped((current) => ({ ...current, [proposal.id]: event.target.value.replace(/[^0-9]/g, "") }))} value={typed[proposal.id] ?? ""} /></Field> : null}
      {!pending && proposal.outcome ? <small>{proposal.outcome}</small> : null}
    </li>)}</ul>
    {pending ? <div className="shared-assistant-proposal-actions">
      <Button busy={waiting} disabled={deciding !== null || ticked.length === 0 || blocked} onClick={() => onChangeset("confirm", proposals.filter((proposal) => ticked.includes(proposal.id)).map((proposal) => proposal.id), counts)} type="button" variant="main">{ticked.length === proposals.length ? "Apply all" : `Apply ${ticked.length}`}</Button>
      <Button disabled={deciding !== null} onClick={() => onChangeset("dismiss", [], {})} type="button" variant="secondary">Dismiss all</Button>
    </div> : <small>{set.outcome ?? (set.state === "dismissed" ? "Dismissed. Nothing was changed." : "Done.")}</small>}
  </aside>;
}

/** What CAIRN proposes to do: shown before anything happens, with the person's *Confirm* and *Dismiss*, and afterwards with what was done. */
function Proposal({ deciding, onDecide, proposal, turnId }: { deciding: string | null; onDecide: (proposal: AgentProposal, action: "confirm" | "dismiss", confirmCount?: number) => void; proposal: AgentProposal; turnId: string }) {
  const waiting = deciding === `${turnId}/${proposal.id}`;
  // A large move or trash made after reading content from outside the workspace is confirmed by typing how many files it touches.
  const untrusted = proposal.untrusted_sources ?? [];
  const bulkCount = Number((proposal.payload as { count?: number } | null)?.count ?? 0);
  const needsCount = untrusted.length > 0 && (proposal.kind === "move_files" || proposal.kind === "trash_files") && bulkCount > 10;
  const [typed, setTyped] = useState("");
  return <aside aria-label={proposal.title} className={`shared-assistant-proposal shared-assistant-proposal-${proposal.state}`}>
    <strong>{proposal.title}</strong>
    <div className="shared-markdown"><SafeMarkdown>{proposal.detail}</SafeMarkdown></div>
    {untrusted.length ? <small>Proposed after reading content from outside this workspace: {untrusted.join(", ")}.</small> : null}
    {proposal.state === "pending" && needsCount ? <Field label={`Type ${bulkCount} to confirm`}><Input inputMode="numeric" onChange={(event) => setTyped(event.target.value.replace(/[^0-9]/g, ""))} value={typed} /></Field> : null}
    {proposal.state === "pending" ? <div className="shared-assistant-proposal-actions">
      <Button busy={waiting} disabled={deciding !== null || (needsCount && Number(typed) !== bulkCount)} onClick={() => onDecide(proposal, "confirm", needsCount ? Number(typed) : undefined)} type="button" variant="main">Confirm the change</Button>
      <Button disabled={deciding !== null} onClick={() => onDecide(proposal, "dismiss")} type="button" variant="secondary">Dismiss</Button>
    </div> : <small>{proposal.state === "applied" ? proposal.outcome ?? "Done." : "Dismissed. Nothing was changed."}</small>}
  </aside>;
}

/** How a reply written with personal memory is marked by the server. */
const PERSONAL_MEMORY_MARK = "Written with your personal memory in mind";

/** How many of a chat's replies were written with personal memory in mind (V0.11.41). */
export function repliesWithPersonalMemory(turns: Array<{ reply?: { warnings?: string[] } | null }>): number {
  return turns.filter((turn) => turn.reply?.warnings?.some((warning) => warning.startsWith(PERSONAL_MEMORY_MARK))).length;
}

function Reply({ accessToken, animate = false, canManage, canSummarize, capabilities, deciding, hiding, isBusy, onActOnCard, onActOnSelection, onAskAnother, onChangeset, onDecide, onOpenArtifact, onPlaybook, onSelection, onSummarize, reply, selection, turnId }: { accessToken: string; animate?: boolean; canManage: boolean; canSummarize: boolean; capabilities: AgentCapabilities | null; deciding: string | null; hiding: string[]; isBusy: boolean; onActOnCard: (card: MemoryCardSummary, action: "update" | "delete") => void; onActOnSelection: (action: "move" | "trash" | "status") => void; onAskAnother?: (modelId: string) => void; onChangeset: (turnId: string, action: "confirm" | "dismiss", proposalIds: string[], confirmCounts: Record<string, number>) => void; onSelection: (ids: string[]) => void; selection: string[]; onDecide: (proposal: AgentProposal, action: "confirm" | "dismiss", confirmCount?: number) => void; onOpenArtifact: (artifactId: string) => void; onPlaybook: () => void; onSummarize: (artifactId: string, title: string) => void; reply: AgentReply; turnId: string }) {
  const earlier = reply.context_turns ?? 0;
  // Found files, or the choices offered when a file name was ambiguous.
  const offerSummary = canSummarize && !(reply.capability === "summarize_file" && reply.generated);
  return <div className="shared-assistant-reply">
    <div className="shared-assistant-reply-meta">
      {reply.generated ? <GeneratedLabel detail={earlier > 0 ? `read ${earlier} earlier ${earlier === 1 ? "message" : "messages"}` : undefined} /> : <span><CairnIcon size={ICON_SIZE.sm} /> {ASSISTANT_NAME}{earlier > 0 ? ` · read ${earlier} earlier ${earlier === 1 ? "message" : "messages"}` : ""}</span>}
      {!reply.generated && reply.ai_unavailable_reason ? <span className="shared-assistant-no-ai" title={reply.ai_unavailable_reason}>Answered without AI · {reply.ai_unavailable_reason}</span> : null}
    </div>
    <div className="shared-markdown"><SafeMarkdown animate={animate}>{reply.reply_markdown}</SafeMarkdown></div>
    {reply.warnings.length ? <div className="shared-ai-overview-warning">{reply.warnings.map((warning) => <p key={warning}>{warning}</p>)}</div> : null}
    {reply.file_set && reply.file_set.ids.length > 1 ? <div className="shared-assistant-selectbar">
      <span>{reply.file_set.description}: {reply.file_set.total}{reply.file_set.total > reply.files.length ? ` (showing ${reply.files.length})` : ""}</span>
      {canManage ? <>
        <Button disabled={isBusy} onClick={() => onSelection(selection.length === reply.file_set!.ids.length ? [] : reply.file_set!.ids)} type="button" variant="secondary">{selection.length === reply.file_set.ids.length ? "Clear selection" : `Select all ${reply.file_set.ids.length}`}</Button>
        {selection.length ? <>
          <span>{selection.length} selected</span>
          <Button disabled={isBusy} onClick={() => onActOnSelection("move")} type="button" variant="secondary">Move to…</Button>
          <Button disabled={isBusy} onClick={() => onActOnSelection("status")} type="button" variant="secondary">Mark as…</Button>
          <Button disabled={isBusy} onClick={() => onActOnSelection("trash")} type="button" variant="secondary">Move to trash</Button>
        </> : null}
      </> : null}
    </div> : null}
    {reply.files.length ? <ul className="shared-assistant-files">{reply.files.map((file) => <li key={file.id}>
      {reply.file_set && reply.file_set.ids.length > 1 && canManage ? <input aria-label={`Select ${file.title}`} checked={selection.includes(file.id)} className="shared-assistant-select" disabled={isBusy} onChange={(event) => onSelection(event.target.checked ? [...selection, file.id] : selection.filter((id) => id !== file.id))} type="checkbox" /> : null}
      <Button className="shared-assistant-file" onClick={() => onOpenArtifact(file.id)} type="button" variant="secondary"><FileText size={ICON_SIZE.md} /><span><strong>{file.title}</strong><small>{file.path}</small></span></Button>
      {offerSummary ? <Tooltip content={file.indexed_at ? `Summarize ${file.title}` : "This file is not indexed yet"}><span className="rm-tooltip-anchor"><Button disabled={isBusy || !file.indexed_at} onClick={() => onSummarize(file.id, file.title)} type="button" variant="secondary">Summarize</Button></span></Tooltip> : null}
    </li>)}</ul> : null}
    {reply.matches.length ? <div className="shared-search-results">{reply.matches.map((match) => <article key={match.chunk_id}><Button className="shared-search-result" onClick={() => onOpenArtifact(match.artifact_id)} type="button" variant="secondary"><span className="shared-search-result-heading"><strong>{match.title}</strong><span>{match.source_name}</span></span><p>{match.snippet}</p><span className="shared-search-result-path">{match.path}{citationLines({ ...match, end_line: null, commit: null })}</span></Button></article>)}</div> : null}
    {(reply.memory_cards ?? []).length ? <ul className="shared-assistant-memories">{(reply.memory_cards ?? []).map((card) => <li key={card.id}>
      <strong>{card.title}</strong>{card.needs_review ? <Badge className="shared-assistant-memory-flag" tone="warning">Needs review</Badge> : null}
      <p>{card.body_excerpt}</p>
      <small>{card.source} · {card.evidence_count} {card.evidence_count === 1 ? "source" : "sources"} · updated {formatRecentTime(card.updated_at)}</small>
      {canManage ? <div className="shared-assistant-proposal-actions">
        <Button disabled={isBusy} onClick={() => onActOnCard(card, "update")} type="button" variant="secondary">Update…</Button>
        <Button disabled={isBusy} onClick={() => onActOnCard(card, "delete")} type="button" variant="secondary">Delete</Button>
      </div> : null}
    </li>)}</ul> : null}
    {reply.changeset ? (hiding.includes(`${turnId}/changeset`) ? null : <Changeset deciding={deciding} onChangeset={(action, ids, counts) => onChangeset(turnId, action, ids, counts)} reply={reply} turnId={turnId} />) : (reply.proposals ?? []).filter((proposal) => !hiding.includes(`${turnId}/${proposal.id}`)).map((proposal) => <Proposal deciding={deciding} key={proposal.id} onDecide={onDecide} proposal={proposal} turnId={turnId} />)}
    {reply.citations.length ? <Evidence accessToken={accessToken} isQuestion={reply.capability === "ask_question" || reply.routing === "agent"} citations={reply.citations} onOpenArtifact={onOpenArtifact} trust={reply.trust} /> : null}
    {reply.generated && reply.model ? <small className="shared-muted-copy">Written by {reply.model}</small> : null}
    {turnId && reply.generated && onAskAnother && (capabilities?.models?.length ?? 0) > 1 ? <Dropdown aria-label="Ask another model the same question" className="shared-model-picker" disabled={isBusy} onValueChange={onAskAnother} options={(capabilities?.models ?? []).map((model) => ({ label: modelLabel(model), value: model.id }))} placeholder="Ask another model…" value="" /> : null}
    {turnId ? <RunTrace accessToken={accessToken} key={turnId} onSavePlaybook={canManage && !(reply.proposals ?? []).length ? onPlaybook : undefined} turnId={turnId} /> : null}
  </div>;
}
