import { openCairnFloat } from "../lib/cairnFloat";
import { sendToAssistant, type AssistantCommand } from "../lib/assistantBridge";
import { rememberCairnWorkspace } from "./cairn";
import { cairnPath, navigate } from "./router";

/**
 * Starts an AI job from another page as a new CAIRN chat in this workspace (V0.11.78): the answer, its sources and the follow-ups
 * live in that chat, so no page keeps an answer box of its own.
 */
export function askCairn(workspaceId: string, command: AssistantCommand) {
  rememberCairnWorkspace(workspaceId);
  sendToAssistant(command);
  navigate(cairnPath(null));
}

/**
 * Starts an AI job in CAIRN's floating chat (V0.11.86): the same new chat in this workspace, answered in a panel at the bottom
 * right so the person stays on the page. *Open in CAIRN* in the panel continues it on CAIRN's page.
 */
export function askCairnHere(workspaceId: string, command: AssistantCommand) {
  rememberCairnWorkspace(workspaceId);
  openCairnFloat(workspaceId, command);
}
