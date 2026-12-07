import { useState } from "react";
import { ArrowSquareOut, CaretDown } from "@phosphor-icons/react";
import { ASSISTANT_NAME } from "../lib/assistantName";
import { setCairnFloatOpen, useCairnFloat } from "../lib/cairnFloat";
import type { SharedWorkspace } from "../types";
import { rememberCairnWorkspace } from "../web/cairn";
import { cairnPath, navigate, routePath } from "../web/router";
import { AssistantPanel } from "./AssistantPanel";
import { CairnIcon } from "./CairnIcon";
import { ErrorBoundary } from "./ErrorBoundary";
import { Button } from "./ui/button";
import { IconButton } from "./ui/icon-button";
import { ICON_SIZE } from "./ui/icon";

/**
 * CAIRN as a panel at the bottom right (V0.11.86): the chat an Overview's *Brief me with CAIRN* starts, answered where the person
 * is. Closing it leaves a button that opens it again with the chat as it was; *Open in CAIRN* continues the same chat on CAIRN's
 * page. It is not drawn on CAIRN's own pages.
 */
export function CairnFloat({ accessToken, hidden, workspaces }: { accessToken: string; hidden: boolean; workspaces: SharedWorkspace[] }) {
  const { open, started, workspaceId } = useCairnFloat();
  const [chatId, setChatId] = useState<string | null>(null);
  const workspace = workspaces.find((entry) => entry.workspace.id === workspaceId);
  if (!started || hidden || !workspaceId || !workspace) return null;
  return <>
    {open ? null : <div className="shared-cairn-float-dock"><Button className="shared-cairn-float-launcher" onClick={() => setCairnFloatOpen(true)} type="button" variant="secondary"><CairnIcon size={ICON_SIZE.lg} /> {ASSISTANT_NAME}</Button></div>}
    <section aria-label={`${ASSISTANT_NAME} chat`} className="shared-cairn-float" hidden={!open} onKeyDown={(event) => { if (event.key === "Escape") setCairnFloatOpen(false); }}>
      <header className="shared-cairn-float-head">
        <CairnIcon size={ICON_SIZE.lg} />
        <div><strong>{ASSISTANT_NAME}</strong><span>{workspace.workspace.name}</span></div>
        <IconButton appearance="plain" label="Open in CAIRN" onClick={() => { rememberCairnWorkspace(workspaceId); navigate(cairnPath(chatId)); }} size="sm" type="button"><ArrowSquareOut size={ICON_SIZE.md} /></IconButton>
        <IconButton appearance="plain" label="Minimize" onClick={() => setCairnFloatOpen(false)} size="sm" type="button"><CaretDown size={ICON_SIZE.md} /></IconButton>
      </header>
      <div className="shared-assistant-page shared-cairn-float-body">
        <ErrorBoundary page="CAIRN" scope="panel">
          <AssistantPanel accessToken={accessToken} hideChatList key={workspaceId} onChatChange={setChatId} onOpenArtifact={(artifactId) => navigate(routePath({ name: "artifact", workspaceId, artifactId }))} variant="page" workspaceId={workspaceId} />
        </ErrorBoundary>
      </div>
    </section>
  </>;
}
