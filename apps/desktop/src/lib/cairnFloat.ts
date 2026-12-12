import { useSyncExternalStore } from "react";
import { sendToAssistant, type AssistantCommand } from "./assistantBridge";

/**
 * CAIRN's floating chat (V0.11.86): a panel at the bottom right of any page, so a briefing or a question is answered without
 * leaving the page. Its chat starts when the button or a page asks for it, and is kept until the session ends.
 */
interface FloatState {
  /** Whether a chat was ever asked for. */
  started: boolean;
  open: boolean;
  workspaceId: string | null;
}

let state: FloatState = { started: false, open: false, workspaceId: null };
const listeners = new Set<() => void>();

function change(next: FloatState) {
  state = next;
  listeners.forEach((listener) => listener());
}

/** Opens the panel on a chat of this workspace and hands it the command, which it takes once it is ready. */
export function openCairnFloat(workspaceId: string, command?: AssistantCommand) {
  change({ started: true, open: true, workspaceId });
  if (command) sendToAssistant(command);
}

export function setCairnFloatOpen(open: boolean) {
  if (state.open !== open) change({ ...state, open });
}

export function useCairnFloat(): FloatState {
  return useSyncExternalStore((listener) => { listeners.add(listener); return () => { listeners.delete(listener); }; }, () => state);
}
