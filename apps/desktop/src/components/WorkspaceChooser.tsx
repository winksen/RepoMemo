import * as MenuPrimitive from "@radix-ui/react-dropdown-menu";
import { CaretDown as ChevronDown } from "@phosphor-icons/react";
import type { Organization, SharedWorkspace } from "../types";
import { WorkspaceIcon } from "../web/workspaceIcons";
import { ICON_SIZE } from "./ui/icon";

/**
 * The workspace a chat draws on, with its own icon: a menu for a new chat, a plain label once the chat has begun.
 * Which workspaces are offered is the caller's choice (`usable`).
 */
export function WorkspaceChooser({ editable, onChoose, organizations, selected, usable, workspaces }: { editable: boolean; onChoose: (workspaceId: string) => void; organizations: Organization[]; selected: SharedWorkspace; usable: (workspaceId: string) => boolean; workspaces: SharedWorkspace[] }) {
  const face = (entry: SharedWorkspace) => <><span className="shared-cairn-workspace-icon"><WorkspaceIcon size={16} weight="fill" workspace={entry.workspace} /></span><span className="shared-cairn-workspace-name">{workspaceLabel(entry, organizations)}</span></>;
  if (!editable) return <div className="shared-cairn-workspace" title="The workspace this chat draws on">{face(selected)}</div>;
  return <MenuPrimitive.Root>
    <MenuPrimitive.Trigger asChild>
      <button aria-label="Workspace for this chat" className="shared-cairn-workspace shared-cairn-workspace-button" type="button">{face(selected)}<ChevronDown size={ICON_SIZE.sm} /></button>
    </MenuPrimitive.Trigger>
    <MenuPrimitive.Portal>
      <MenuPrimitive.Content align="start" aria-label="Workspace for this chat" className="rm-action-menu" side="top" sideOffset={6}>
        {workspaces.filter((entry) => usable(entry.workspace.id)).map((entry) => <MenuPrimitive.Item className="rm-action-item" key={entry.workspace.id} onSelect={() => onChoose(entry.workspace.id)}>
          <WorkspaceIcon size={ICON_SIZE.md} weight={entry.workspace.id === selected.workspace.id ? "fill" : "regular"} workspace={entry.workspace} /><span>{workspaceLabel(entry, organizations)}</span>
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
