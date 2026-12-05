import { useEffect } from "react";
import { readAccount, writeAccount } from "../lib/accountStorage";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { listSharedCairnChats } from "../lib/sharedApi";
import { workspaceKeys } from "../lib/queryClient";
import type { AgentConversation, SharedWorkspace } from "../types";

/** A chat with the workspace it belongs to. */
export type CairnChat = { conversation: AgentConversation; workspace: SharedWorkspace };

const CONTEXT_NAME = "cairn-workspace";

/** The workspace a new chat starts in: the one last worked in, when the person can still open it, else the first. */
export function cairnContextWorkspace(workspaces: SharedWorkspace[], remembered: string | null): SharedWorkspace | undefined {
  return workspaces.find((entry) => entry.workspace.id === remembered) ?? workspaces[0];
}

export function rememberedCairnWorkspace(): string | null {
  return readAccount(CONTEXT_NAME);
}

const CONTEXT_EVENT = "repomemo:cairn-context";

/** Sets the workspace a new chat starts in, and tells whoever shows it (the page's chooser). */
export function rememberCairnWorkspace(workspaceId: string) {
  writeAccount(CONTEXT_NAME, workspaceId);
  window.dispatchEvent(new Event(CONTEXT_EVENT));
}

/** Calls `listener` when `rememberCairnWorkspace` is used; returns the function that stops listening. */
export function onCairnWorkspaceChange(listener: () => void): () => void {
  window.addEventListener(CONTEXT_EVENT, listener);
  return () => window.removeEventListener(CONTEXT_EVENT, listener);
}

/** The chats of each workspace, the workspace with the latest chat first; a workspace with no chat has no group. */
export function groupCairnChats(chats: CairnChat[]): { workspace: SharedWorkspace; chats: CairnChat[] }[] {
  const groups = new Map<string, { workspace: SharedWorkspace; chats: CairnChat[] }>();
  for (const chat of chats) {
    const group = groups.get(chat.workspace.workspace.id) ?? { workspace: chat.workspace, chats: [] };
    group.chats.push(chat);
    groups.set(chat.workspace.workspace.id, group);
  }
  return [...groups.values()];
}

/** Every chat of the person across their workspaces, the most recent first. Shares the cache the chat panel writes to. */
export function useCairnChats(accessToken: string, workspaces: SharedWorkspace[]): { chats: CairnChat[]; isLoading: boolean; loaded: boolean } {
  const client = useQueryClient();
  // One request for every workspace (V0.11.44).
  const result = useQuery({ queryKey: workspaceKeys.cairnChats, queryFn: () => listSharedCairnChats(accessToken), staleTime: 0 });
  // The chat panel writes the chats of its workspace into the cache as they are made or renamed; the list follows it.
  useEffect(() => client.getQueryCache().subscribe((event) => {
    if (event.type !== "updated" || event.action.type !== "success") return;
    const key = event.query.queryKey;
    if (key[0] === "workspace" && key[2] === "assistant-chats") void client.invalidateQueries({ queryKey: workspaceKeys.cairnChats });
  }), [client]);
  const byId = new Map(workspaces.map((entry) => [entry.workspace.id, entry]));
  const chats: CairnChat[] = [];
  for (const conversation of result.data ?? []) {
    const workspace = byId.get(conversation.workspace_id);
    if (workspace) chats.push({ conversation, workspace });
  }
  chats.sort((left, right) => right.conversation.updated_at.localeCompare(left.conversation.updated_at));
  return { chats, isLoading: result.isLoading, loaded: !result.isLoading };
}
