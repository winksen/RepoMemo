import * as MenuPrimitive from "@radix-ui/react-dropdown-menu";
import { Badge } from "./ui/badge";
import { useQueries } from "@tanstack/react-query";
import { CaretDownIcon as ChevronDown } from "@phosphor-icons/react";
import { workspaceKeys } from "../lib/queryClient";
import { getSharedAgentCapabilities } from "../lib/sharedApi";
import type { AgentCapabilities, Organization, SharedWorkspace } from "../types";
import { WorkspaceIcon } from "../web/workspaceIcons";
import { ICON_SIZE } from "./ui/icon";

/** A space is read-only to CAIRN when no AI model answers the person there: its chats can be read, not continued. */
export function hasNoAi(abilities: AgentCapabilities | null | undefined): boolean {
  return Boolean(abilities) && !abilities?.provider_name && !abilities?.models?.length;
}

/** Which of these spaces are read-only; one not yet known is not called so. */
export function useReadOnlySpaces(accessToken: string, workspaces: SharedWorkspace[], enabled = true): (workspaceId: string) => boolean {
  const found = useQueries({
    queries: workspaces.map((entry) => ({ queryKey: workspaceKeys.assistantCapabilities(entry.workspace.id), queryFn: () => getSharedAgentCapabilities(accessToken, entry.workspace.id), enabled })),
  });
  return (workspaceId) => hasNoAi(found[workspaces.findIndex((entry) => entry.workspace.id === workspaceId)]?.data);
}

/**
 * The workspace a chat draws on, with its own icon: a menu for a new chat, a plain label once the chat has begun.
 * Every workspace is offered; a read-only one says so.
 */
export function WorkspaceChooser({ editable, onChoose, organizations, readOnly, selected, workspaces }: { editable: boolean; onChoose: (workspaceId: string) => void; organizations: Organization[]; readOnly: (workspaceId: string) => boolean; selected: SharedWorkspace; workspaces: SharedWorkspace[] }) {
  const face = (entry: SharedWorkspace) => <><span className="shared-cairn-workspace-icon"><WorkspaceIcon size={18} weight="fill" workspace={entry.workspace} /></span><span className="shared-cairn-workspace-name">{workspaceLabel(entry, organizations)}</span>{readOnly(entry.workspace.id) ? <Badge className="shared-cairn-readonly">Read-only</Badge> : null}</>;
  if (!editable) return <div className="shared-cairn-workspace" title="The workspace this chat draws on">{face(selected)}</div>;
  return <MenuPrimitive.Root>
    <MenuPrimitive.Trigger asChild>
      <button aria-label="Workspace for this chat" className="shared-cairn-workspace shared-cairn-workspace-button" type="button">{face(selected)}<ChevronDown size={ICON_SIZE.sm} /></button>
    </MenuPrimitive.Trigger>
    <MenuPrimitive.Portal>
      <MenuPrimitive.Content align="start" aria-label="Workspace for this chat" className="rm-action-menu" side="top" sideOffset={6}>
        {workspaces.map((entry) => <MenuPrimitive.Item className="rm-action-item" key={entry.workspace.id} onSelect={() => onChoose(entry.workspace.id)}>
          <WorkspaceIcon size={ICON_SIZE.md} weight={entry.workspace.id === selected.workspace.id ? "fill" : "regular"} workspace={entry.workspace} /><span>{workspaceLabel(entry, organizations)}</span>{readOnly(entry.workspace.id) ? <Badge className="shared-cairn-readonly">Read-only</Badge> : null}
        </MenuPrimitive.Item>)}
      </MenuPrimitive.Content>
    </MenuPrimitive.Portal>
  </MenuPrimitive.Root>;
}

/** A workspace as the chooser and the label name it: with its organization when the person has several. */
function workspaceLabel(entry: SharedWorkspace, organizations: Organization[]): string {
  const organization = organizations.find((candidate) => candidate.id === entry.organization_id);
  return organization && organizations.length > 1 ? `${organization.name} / ${entry.workspace.name}` : entry.workspace.name;
}
