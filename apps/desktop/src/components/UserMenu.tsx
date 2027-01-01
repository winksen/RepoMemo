import { useState } from "react";
import * as MenuPrimitive from "@radix-ui/react-dropdown-menu";
import { CaretDoubleRightIcon as CaretDoubleRight, CaretRightIcon as CaretRight, CheckIcon as Check, ClockCounterClockwiseIcon as ClockCounterClockwise, DesktopIcon as Desktop, GearIcon as Gear, InfoIcon as Info, KeyboardIcon as Keyboard, MoonIcon as Moon, SignOutIcon as SignOut, SunIcon as Sun, UserCircleIcon as UserCircle, CaretCircleDownIcon as CaretCircleDown } from "@phosphor-icons/react";
import { setThemeChoice, useThemeChoice, type ThemeChoice } from "../lib/theme";
import { openShortcutSheet } from "../lib/shortcuts";
import { lastSignIn } from "../lib/signedIn";
import { useLocalMode } from "../lib/useLocalMode";
import { AboutDialog } from "./AboutDialog";
import { LocalBackups } from "./LocalBackups";
import type { SharedSession } from "../types";
import { ICON_SIZE } from "./ui/icon";
import { UserAvatar } from "./UserAvatar";
import { setTabMenusShown, useTabMenusShown } from "../lib/tabMenuSetting";
import { setBreadcrumbsShown, useBreadcrumbsShown } from "../lib/breadcrumbSetting";

const THEMES = [{ value: "light", label: "Light", icon: Sun }, { value: "dark", label: "Dark", icon: Moon }, { value: "system", label: "System", icon: Desktop }] as const;

/**
 * The person's menu at the foot of the sidebar: who is signed in, and a dropdown that opens to the right with their profile,
 * their settings and sign out (more entries will join them). It replaces the session note that used to sit here.
 */
export function UserMenu({ onNavigate, session, signOut }: { onNavigate: (to: string) => void; session: SharedSession; signOut: () => void }) {
  const name = session.user.display_name;
  const since = lastSignIn();
  const theme = useThemeChoice();
  const breadcrumbs = useBreadcrumbsShown();
  const tabMenus = useTabMenusShown();
  const local = useLocalMode();
  const [backups, setBackups] = useState(false);
  const [about, setAbout] = useState(false);
  return (
    <div className="shared-user-foot">
      <MenuPrimitive.Root>
        <MenuPrimitive.Trigger asChild>
          <button aria-label={`Account menu for ${name}`} className="shared-user-trigger" type="button">
            <UserAvatar name={name} size={36} userId={session.user.id} />
            <span className="shared-user-trigger-text"><strong>{name}</strong><small>{session.user.email ?? "Signed in"}</small></span>
            <CaretRight aria-hidden="true" size={ICON_SIZE.sm} />
          </button>
        </MenuPrimitive.Trigger>
        <MenuPrimitive.Portal>
          <MenuPrimitive.Content align="end" aria-label="Account" className="rm-action-menu shared-user-dropdown" side="right" sideOffset={10}>
            <MenuPrimitive.Label className="shared-user-dropdown-who">
              <strong>{name}</strong>
              <span>{since ? `Signed in ${since.toLocaleString([], { dateStyle: "medium", timeStyle: "short" })}` : "Session connected"}</span>
            </MenuPrimitive.Label>
            <MenuPrimitive.Separator className="shared-user-dropdown-line" />
            <MenuPrimitive.Item className="rm-action-item" onSelect={() => onNavigate("/profile")}><UserCircle size={ICON_SIZE.md} /><span>Profile</span></MenuPrimitive.Item>
            <MenuPrimitive.Item className="rm-action-item" onSelect={() => onNavigate("/profile?section=notifications")}><Gear size={ICON_SIZE.md} /><span>Settings</span></MenuPrimitive.Item>
            <MenuPrimitive.Item className="rm-action-item" onSelect={openShortcutSheet}><Keyboard size={ICON_SIZE.md} /><span>Keyboard shortcuts</span></MenuPrimitive.Item>
            {local ? <MenuPrimitive.Item className="rm-action-item" onSelect={() => setBackups(true)}><ClockCounterClockwise size={ICON_SIZE.md} /><span>Backups and restore…</span></MenuPrimitive.Item> : null}
            <MenuPrimitive.Item className="rm-action-item" onSelect={() => setAbout(true)}><Info size={ICON_SIZE.md} /><span>About RepoMemo</span></MenuPrimitive.Item>
            <MenuPrimitive.Separator className="shared-user-dropdown-line" />
            <MenuPrimitive.CheckboxItem checked={breadcrumbs} className="rm-action-item" onSelect={(event) => event.preventDefault()} onCheckedChange={(checked) => setBreadcrumbsShown(checked === true)}><CaretDoubleRight size={ICON_SIZE.md} /><span>Breadcrumbs</span>{/* The house switch, drawn only: the menu item is what is pressed, and the menu stays open to show it move. */}<span aria-hidden="true" className="rm-switch" data-state={breadcrumbs ? "checked" : "unchecked"}><span className="rm-switch-thumb" data-state={breadcrumbs ? "checked" : "unchecked"} /></span></MenuPrimitive.CheckboxItem>
            <MenuPrimitive.CheckboxItem checked={tabMenus} className="rm-action-item" onSelect={(event) => event.preventDefault()} onCheckedChange={(checked) => setTabMenusShown(checked === true)}><CaretCircleDown size={ICON_SIZE.md} /><span>Tab menus</span>{/* The house switch, drawn only: the menu item is what is pressed, and the menu stays open to show it move. */}<span aria-hidden="true" className="rm-switch" data-state={tabMenus ? "checked" : "unchecked"}><span className="rm-switch-thumb" data-state={tabMenus ? "checked" : "unchecked"} /></span></MenuPrimitive.CheckboxItem>
            <MenuPrimitive.RadioGroup aria-label="Theme" onValueChange={(value) => setThemeChoice(value as ThemeChoice)} value={theme}>
              {THEMES.map(({ value, label, icon: Icon }) => <MenuPrimitive.RadioItem className="rm-action-item" key={value} value={value}><Icon size={ICON_SIZE.md} /><span>{label}</span><MenuPrimitive.ItemIndicator><Check aria-hidden="true" size={ICON_SIZE.sm} /></MenuPrimitive.ItemIndicator></MenuPrimitive.RadioItem>)}
            </MenuPrimitive.RadioGroup>
            <MenuPrimitive.Separator className="shared-user-dropdown-line" />
            <MenuPrimitive.Item className="rm-action-item shared-user-dropdown-out" onSelect={signOut}><SignOut size={ICON_SIZE.md} /><span>Log out</span></MenuPrimitive.Item>
          </MenuPrimitive.Content>
        </MenuPrimitive.Portal>
      </MenuPrimitive.Root>
      {local ? <LocalBackups onClose={() => setBackups(false)} open={backups} /> : null}
      <AboutDialog onClose={() => setAbout(false)} open={about} />
    </div>
  );
}
