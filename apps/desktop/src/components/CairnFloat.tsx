import { useEffect, useState } from "react";
import { ArrowSquareOut, CaretDown } from "@phosphor-icons/react";
import { ASSISTANT_NAME } from "../lib/assistantName";
import { openCairnFloat, setCairnFloatOpen, useCairnFloat } from "../lib/cairnFloat";
import type { SharedWorkspace } from "../types";
import { cairnContextWorkspace, rememberCairnWorkspace, rememberedCairnWorkspace } from "../web/cairn";
import { cairnPath, navigate, routePath } from "../web/router";
import { AssistantPanel } from "./AssistantPanel";
import { CairnIcon } from "./CairnIcon";
import { ErrorBoundary } from "./ErrorBoundary";
import { Button } from "./ui/button";
import { IconButton } from "./ui/icon-button";
import { ICON_SIZE } from "./ui/icon";

/**
 * CAIRN at the bottom right of every page: a button that opens the chat as a panel above it (V0.11.86), in the workspace on screen
 * or the one last worked in. The button stays, and closes the panel again; so does a click outside. Minimizing keeps the chat as it
 * was; *Open in CAIRN* continues it on CAIRN's page, where neither is drawn.
 */
export function CairnFloat({ accessToken, currentWorkspaceId, hidden, workspaces }: { accessToken: string; currentWorkspaceId: string | null; hidden: boolean; workspaces: SharedWorkspace[] }) {
  const { open, started, workspaceId } = useCairnFloat();
  const [chatId, setChatId] = useState<string | null>(null);
  const workspace = workspaces.find((entry) => entry.workspace.id === workspaceId);
  const shown = open && !hidden;
  useEffect(() => {
    if (!shown) return;
    // What the chat opens (menus, dialogs, toasts) sits outside it in the page and must not close it.
    const inside = ".shared-cairn-float, .shared-cairn-float-launcher, [data-radix-popper-content-wrapper], [role=dialog], [role=alertdialog], .rm-dialog-overlay, .rm-toast-viewport";
    const close = (event: PointerEvent) => { if (!(event.target as Element).closest(inside)) setCairnFloatOpen(false); };
    document.addEventListener("pointerdown", close, true);
    return () => document.removeEventListener("pointerdown", close, true);
  }, [shown]);
  if (hidden) return null;
  const chat = started ? workspace : undefined;
  function launch() {
    if (chat) { setCairnFloatOpen(!open); return; }
    const target = workspaces.find((entry) => entry.workspace.id === currentWorkspaceId) ?? cairnContextWorkspace(workspaces, rememberedCairnWorkspace());
    if (target) openCairnFloat(target.workspace.id);
    else navigate(cairnPath(null));
  }
  return <>
    <Button aria-expanded={Boolean(chat) && open} className="shared-cairn-float-launcher" onClick={launch} type="button" variant="main"><CairnIcon size={ICON_SIZE.lg} weight="fill" /> {ASSISTANT_NAME}</Button>
    {chat && workspaceId ? <section aria-label={`${ASSISTANT_NAME} chat`} className="shared-cairn-float" data-state={open ? "open" : "closed"} onKeyDown={(event) => { if (event.key === "Escape") setCairnFloatOpen(false); }}>
      <header className="shared-cairn-float-head">
        <CairnIcon size={ICON_SIZE.lg} />
        <div><strong>{ASSISTANT_NAME}</strong><span>{chat.workspace.name}</span></div>
        <IconButton appearance="plain" label="Open in CAIRN" onClick={() => { rememberCairnWorkspace(workspaceId); navigate(cairnPath(chatId)); }} size="sm" type="button"><ArrowSquareOut size={ICON_SIZE.md} /></IconButton>
        <IconButton appearance="plain" label="Minimize" onClick={() => setCairnFloatOpen(false)} size="sm" type="button"><CaretDown size={ICON_SIZE.md} /></IconButton>
      </header>
      <div className="shared-assistant-page shared-cairn-float-body">
        <ErrorBoundary page="CAIRN" scope="panel">
          <AssistantPanel accessToken={accessToken} hideChatList key={workspaceId} onChatChange={setChatId} onOpenArtifact={(artifactId) => navigate(routePath({ name: "artifact", workspaceId, artifactId }))} variant="page" workspaceId={workspaceId} />
        </ErrorBoundary>
      </div>
    </section> : null}
  </>;
}
