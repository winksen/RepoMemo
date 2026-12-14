import { createContext, useContext } from "react";
import { navigate } from "../web/router";

/** The five settings areas, by whom or what they set. */
export type SettingsScope = "you" | "workspace" | "organization" | "cairn" | "server";

/** Where each area is for the signed-in person; an area left out is not theirs to open. */
export interface SettingsScopeLinks {
  workspace?: string;
  organization?: string;
  cairn?: string;
  server?: string;
}

export const SettingsScopeContext = createContext<SettingsScopeLinks>({});

const LABELS: Record<SettingsScope, string> = { you: "You", workspace: "This workspace", organization: "This organization", cairn: "CAIRN", server: "This server" };

/**
 * Names the scope of the settings area you are in, beside the others you can open (V0.11.346):
 * every settings area is one click from the others.
 */
export function SettingsScopes({ current }: { current: SettingsScope }) {
  const links = useContext(SettingsScopeContext);
  const target: Partial<Record<SettingsScope, string>> = { you: "/profile", ...links };
  const scopes = (Object.keys(LABELS) as SettingsScope[]).filter((scope) => scope === current || target[scope]);
  return <nav aria-label="Settings areas" className="rm-settings-scopes">
    {scopes.map((scope) => scope === current
      ? <span aria-current="page" className="rm-settings-scope is-current" key={scope}>{LABELS[scope]}</span>
      : <a className="rm-settings-scope" href={target[scope]} key={scope} onClick={(event) => {
        if (event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey) return;
        event.preventDefault();
        navigate(target[scope]!);
      }}>{LABELS[scope]}</a>)}
  </nav>;
}
