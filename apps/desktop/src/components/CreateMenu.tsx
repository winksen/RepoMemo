import * as MenuPrimitive from "@radix-ui/react-dropdown-menu";
import { BuildingsIcon as Building, PlusIcon as Plus, StackIcon as Layers } from "@phosphor-icons/react";
import { openNewOrganization, openNewWorkspace } from "../lib/newWorkspaceBridge";
import { currentPathname, parseRoute } from "../web/router";
import { IconButton } from "./ui/icon-button";
import { ICON_SIZE } from "./ui/icon";

/** Opens the new workspace dialog in the organization being viewed, else the one the shell proposes; the dialog lets the person pick another. */
export function startNewWorkspace(defaultOrganizationId?: string) {
  const route = parseRoute(currentPathname());
  openNewWorkspace(route.name === "organization" ? route.organizationId : defaultOrganizationId);
}

/** The plus button of the navbar: start a new organization or a new workspace from any page. */
export function CreateMenu({ canCreateOrganization, defaultOrganizationId }: { canCreateOrganization: boolean; defaultOrganizationId?: string }) {
  const newWorkspace = () => startNewWorkspace(defaultOrganizationId);
  return (
    <MenuPrimitive.Root>
      <MenuPrimitive.Trigger asChild>
        <IconButton className="shared-create-trigger" label="Create new" size="sm"><Plus size={ICON_SIZE.md} /></IconButton>
      </MenuPrimitive.Trigger>
      <MenuPrimitive.Portal>
        <MenuPrimitive.Content align="end" aria-label="Create new" className="rm-action-menu" sideOffset={6}>
          <MenuPrimitive.Item className="rm-action-item" onSelect={newWorkspace}><Layers size={ICON_SIZE.md} /><span>New workspace</span></MenuPrimitive.Item>
          {canCreateOrganization ? <MenuPrimitive.Item className="rm-action-item" onSelect={openNewOrganization}><Building size={ICON_SIZE.md} /><span>New organization</span></MenuPrimitive.Item> : null}
        </MenuPrimitive.Content>
      </MenuPrimitive.Portal>
    </MenuPrimitive.Root>
  );
}
