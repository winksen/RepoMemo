import { useEffect, useMemo, useState, type ReactNode } from "react";
import { Disclosure } from "../../components/ui/disclosure";
import { SettingSearch, type SettingMatch } from "./SettingSearch";
import { MailSettingsPanel } from "../../components/MailSettingsPanel";
import { InstanceSettings } from "../../components/InstanceSettings";
import { IdentitySettings } from "../../components/IdentitySettings";
import { SlidersHorizontalIcon as Adjustments, WarningCircleIcon as AlertCircle, CheckCircleIcon as CircleCheck, ArrowClockwiseIcon as Rotate, HardDrivesIcon as Server, PlugsIcon as Unplug } from "@phosphor-icons/react";
import {
  detachEnvironment,
  getPlatformStatus,
  getSystemSettings,
  clearSharedSession,
  resetSystemSetting,
  saveSystemSettings,
  PlatformStatus,
} from "../../lib/sharedApi";
import type { SharedSession, SystemSetting, SystemSettings } from "../../types";
import { Button } from "../../components/ui/button";
import { PanelHeading } from "../../components/ui/panel-heading";
import { Dialog, DialogCancel } from "../../components/ui/dialog";
import { SkeletonForm } from "../../components/ui/skeleton";
import { showToast } from "../../components/ui/toast";
import { ICON_SIZE } from "../../components/ui/icon";
import { apiMessage, formatTime } from "../format";
import { cairnAdminPath, navigate } from "../router";
import { Facts, useSystemData } from "./shared";
import { openSection, SectionedSettings, type SettingsSection as SectionOfSettings } from "../../components/blocks";
import { SettingControl, settingProblem } from "./SettingControl";
import { SettingsFile } from "./SettingsFile";
import { systemKeys } from "../../lib/queryClient";
import { useServerState } from "../../lib/useServerState";
import { SaveBar } from "../../components/ui/save-bar";
import { BuildingsIcon as InstanceIcon, ClockCounterClockwiseIcon as BackgroundIcon, EnvelopeIcon as MailIcon, FileCodeIcon as FileIcon, FileTextIcon as LoggingIcon, GaugeIcon as LimitsIcon, KeyIcon as SignInIcon, ShieldCheckIcon as ProtectionIcon, UsersIcon as AccountsIcon } from "@phosphor-icons/react";
import { CairnIcon } from "../../components/CairnIcon";

/** The environment folder this server is attached to, and the way to detach it (system administrators only). */
function EnvironmentGroup({ accessToken }: { accessToken: string }) {
  const [platform] = useServerState<PlatformStatus | null>({ key: systemKeys.platform(), fetch: getPlatformStatus, initial: null, staleTime: 0 });
  const [isConfirming, setIsConfirming] = useState(false);
  const [isBusy, setIsBusy] = useState(false);

  async function detach() {
    setIsBusy(true);
    try {
      await detachEnvironment(accessToken);
      // Every session ended on the server; start over from the environment menu.
      clearSharedSession();
      window.location.assign("/");
    } catch (error) {
      showToast("error", apiMessage(error, "The environment could not be detached."));
      setIsBusy(false);
    }
  }

  return <section className="shared-settings-group rm-environment-card">
    <PanelHeading description={platform?.environment ?? "—"} icon={Unplug} title="Environment" />
    <p className="shared-muted-copy">All data of this server lives in <code>{platform ? `${platform.folder}/${platform.environment ?? ""}` : "its environment folder"}</code>. Detaching signs everyone out, stops background work and closes the database. The server then waits for an environment to be chosen again, using the code printed on its console. Nothing is deleted.</p>
    {platform?.pinned_environment
      ? <p className="rm-platform-note" role="note"><AlertCircle size={ICON_SIZE.md} /><span>This server starts with <code>{platform.pinned_environment}</code>, set by <code>REPOMEMO_SERVER_DATA_DIR</code>. Another environment chosen after detaching is used only until the server restarts, then it goes back to <code>{platform.pinned_environment}</code>.</span></p>
      : <p className="rm-platform-note" role="note"><CircleCheck size={ICON_SIZE.md} /><span>This server remembers the environment chosen in the web app and attaches it again when it restarts. After detaching, the next start shows the environment menu until one is chosen.</span></p>}
    <div><Button disabled={isBusy || !platform?.environment} onClick={() => setIsConfirming(true)} variant="secondary"><Unplug size={ICON_SIZE.md} /> Detach environment</Button></div>
    <Dialog description={<>Everyone, you included, is signed out at once and the server stops serving this environment until an administrator with access to the server console attaches one again.{platform?.pinned_environment ? <> <strong>The switch lasts only until the next restart:</strong> this server starts with <code>{platform.pinned_environment}</code> (<code>REPOMEMO_SERVER_DATA_DIR</code>), so a restart goes back to it whatever is chosen now.</> : <> The environment chosen next is remembered for later restarts.</>}</>} footer={<><DialogCancel onClick={() => setIsConfirming(false)} /><Button busy={isBusy} onClick={() => void detach()} variant="danger">Detach environment</Button></>} onClose={() => setIsConfirming(false)} open={isConfirming} title={`Detach ${platform?.environment ?? "the environment"}?`} />
  </section>;
}

/** The icon of each group of settings the server names; another group gets the sliders. */
const GROUP_ICONS: Record<string, typeof Adjustments> = { Accounts: AccountsIcon, Background: BackgroundIcon, Limits: LimitsIcon, Logging: LoggingIcon, Protection: ProtectionIcon };

/** A group's name as it reads in the address: `Mail and sign-in` becomes `mail-and-sign-in`. */
const groupKey = (group: string) => group.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "");

export function SettingsSection({ accessToken, header, session, pages = [], openPage, onOpenPage }: {
  accessToken: string;
  /** Draws the page's title with the search at its end, so it shows on every section. */
  header: (actions?: ReactNode) => ReactNode;
  session: SharedSession;
  /** The server's other pages, listed above the settings; each has an address of its own. */
  pages?: SectionOfSettings[];
  openPage?: string;
  onOpenPage?: (key: string) => void;
}) {
  const [settings, , , setSettings] = useSystemData<SystemSettings>(systemKeys.settings(), () => getSystemSettings(accessToken), { failure: "Settings could not be loaded." });
  const [draft, setDraft] = useState<Record<string, boolean | number | string>>({});
  const [isBusy, setIsBusy] = useState(false);
  const [find, setFind] = useState("");
  // The setting chosen in the search, brought into view once its screen is drawn.
  const [target, setTarget] = useState<string | null>(null);
  useEffect(() => {
    if (!target) return;
    const timer = window.setTimeout(() => {
      const control = document.getElementById(`system-setting-${target}`);
      control?.scrollIntoView?.({ block: "center" });
      control?.focus({ preventScroll: true });
      setTarget(null);
    }, 50);
    return () => window.clearTimeout(timer);
  }, [target]);

  const groups = useMemo(() => {
    const byGroup = new Map<string, SystemSetting[]>();
    // AI settings are changed with CAIRN's, on its administration page (V0.11.80).
    for (const setting of (settings?.settings ?? []).filter((entry) => entry.group !== "AI")) byGroup.set(setting.group, [...(byGroup.get(setting.group) ?? []), setting]);
    return [...byGroup.entries()];
  }, [settings]);
  const changed = Object.keys(draft).length;
  // A whole number outside its range cannot be saved.
  const hasProblem = (settings?.settings ?? []).some((setting) => setting.key in draft && settingProblem(setting, draft[setting.key]) !== null);

  function edit(setting: SystemSetting, value: boolean | number | string) {
    setDraft((current) => {
      const next = { ...current };
      if (value === setting.value) delete next[setting.key];
      else next[setting.key] = value;
      return next;
    });
  }

  async function save() {
    setIsBusy(true);
    try {
      setSettings(await saveSystemSettings(accessToken, draft));
      setDraft({});
      showToast("success", `${changed} setting${changed === 1 ? "" : "s"} saved. They apply now.`);
    } catch (error) { showToast("error", apiMessage(error, "The settings could not be saved.")); }
    finally { setIsBusy(false); }
  }

  async function reset(setting: SystemSetting) {
    setIsBusy(true);
    try {
      setSettings(await resetSystemSetting(accessToken, setting.key));
      setDraft((current) => { const next = { ...current }; delete next[setting.key]; return next; });
      showToast("success", `${setting.label} is back to the server default.`);
    } catch (error) { showToast("error", apiMessage(error, "The setting could not be reset.")); }
    finally { setIsBusy(false); }
  }

  if (!settings) return <>{header()}<SkeletonForm label="Loading settings" /></>;
  // App administrators read the settings; system administrators change them.
  const readOnly = !session.is_system_admin;
  return <>
    {readOnly ? <p className="shared-muted-copy">Read only: only system administrators change these settings.</p> : null}
    {(() => {
    const settingRow = (setting: SystemSetting) => {
          const value = draft[setting.key] ?? setting.value;
          const inputId = `system-setting-${setting.key}`;
          return <div className="rm-system-setting" key={setting.key}>
            <div><label htmlFor={inputId}><strong>{setting.label}</strong></label><p id={`${inputId}-description`}>{setting.description}</p>
              <small>{settingSource(setting)}</small>
            </div>
            <div className="rm-system-setting-control">
              <SettingControl describedBy={`${inputId}-description`} disabled={readOnly} id={inputId} onChange={(next) => edit(setting, next)} setting={setting} value={value} />
              {setting.overridden && !readOnly ? <Button disabled={isBusy} onClick={() => void reset(setting)} variant="secondary"><Rotate size={ICON_SIZE.sm} /> Use default</Button> : null}
            </div>
          </div>;
    };
    const groupIcon = (group: string) => { const Icon = GROUP_ICONS[group] ?? Adjustments; return <Icon size={ICON_SIZE.md} />; };
    const environmentFacts = <section className="shared-settings-group">
      <PanelHeading description="read only" icon={Server} title="Set by the server environment" />
      <p className="shared-muted-copy">These are chosen by whoever runs the server, through environment variables, and need a restart to change.</p>
      <Disclosure id="system.environment" title={`Show the ${settings.environment.length} values`}><Facts items={settings.environment.map((fact) => [fact.label, fact.value])} /></Disclosure>
    </section>;
    const sections: SectionOfSettings[] = [
      // What the sign-in page says about this server; someone who only reads sees what whoever runs it chose.
      { key: "general", group: "general", icon: <InstanceIcon size={ICON_SIZE.md} />, label: "General", content: session.is_system_admin ? <InstanceSettings accessToken={accessToken} /> : environmentFacts },
      ...groups.map(([group, entries]): SectionOfSettings => ({ key: groupKey(group), group: "rules", icon: groupIcon(group), label: group, content:
      <section className="shared-settings-group">
        <PanelHeading icon={Adjustments} title={group} />
        <div className="rm-system-settings">{entries.map(settingRow)}</div>
        </section>
      })),
      { key: "ai", group: "services", icon: <CairnIcon size={ICON_SIZE.md} />, label: "AI", content: <section className="shared-settings-group">
        <PanelHeading title="AI" />
        <p className="shared-muted-copy">Every AI limit and budget of the server is set with CAIRN.</p>
        <div><Button onClick={() => navigate(cairnAdminPath("overview"))} variant="secondary">Open CAIRN administration</Button></div>
      </section> },
      { key: "mail", group: "services", icon: <MailIcon size={ICON_SIZE.md} />, label: "Mail", content: <MailSettingsPanel accessToken={accessToken} canChange={session.is_system_admin === true} /> },
      ...(session.is_system_admin ? [
        { key: "sign-in", group: "server", icon: <SignInIcon size={ICON_SIZE.md} />, label: "Sign-in providers", content: <IdentitySettings accessToken={accessToken} /> },
        { key: "environment", group: "server", icon: <Server size={ICON_SIZE.md} />, label: "Environment", content: <EnvironmentGroup accessToken={accessToken} /> },
      ] : []),
      ...(session.is_system_admin ? [{ key: "file", group: "server", icon: <FileIcon size={ICON_SIZE.md} />, label: "Settings file", content: <SettingsFile accessToken={accessToken} label={settingValueLabel} onSaved={setSettings} settings={settings} /> }] : []),
      { key: "server", group: "server", icon: <Server size={ICON_SIZE.md} />, label: "Set by the server", content: environmentFacts },
    ];
    const choose = (key: string) => {
      if (pages.some((page) => page.key === key)) onOpenPage?.(key);
      else if (openPage) navigate(`/system/settings?section=${key}`);
      else openSection(key);
    };
    // Find a setting by name: every word in the name or description of a setting, or in the name of a screen.
    const words = find.trim().toLowerCase().split(/\s+/).filter(Boolean);
    const holds = (...texts: string[]) => words.every((word) => texts.join(" ").toLowerCase().includes(word));
    const listed = [sections[0], ...pages.map((page) => ({ ...page, group: "tools" })), ...sections.slice(1)];
    const matches: SettingMatch[] = words.length ? [
      ...groups.flatMap(([group, entries]) => entries.filter((setting) => holds(setting.label, setting.description))
        .map((setting) => ({ id: setting.key, label: setting.label, place: group, section: groupKey(group), setting: setting.key }))),
      ...listed.filter((section) => !groups.some(([group]) => groupKey(group) === section.key) && holds(String(section.label)))
        .map((section) => ({ id: section.key, label: String(section.label), place: "Screen", section: section.key })),
    ] : [];
    const open = (match: SettingMatch) => {
      setFind("");
      choose(match.section);
      if (match.setting) setTarget(match.setting);
    };
    return <>
      {header(<SettingSearch matches={matches} onChoose={open} onValueChange={setFind} value={find} />)}
      <SectionedSettings label="Server settings sections" named onOpen={choose} open={openPage} sections={listed} selected="general" />
    </>;
    })()}
    {readOnly ? null : <SaveBar busy={isBusy} changes={changed} disabled={hasProblem} onDiscard={() => setDraft({})} onSave={() => void save()} />}
  </>;
}

/** What decides the value in force, and what it would be otherwise (V0.12.197). */
function settingSource(setting: SystemSetting): string {
  const fallback = `${settingValueLabel(setting, setting.default_value)}${setting.variable_set ? ` from ${setting.variable}` : ""}`;
  if (setting.source === "page") return `Set on this page${setting.updated_by ? ` by ${setting.updated_by}` : ""} ${formatTime(setting.updated_at)}. The server's own is ${fallback}.`;
  if (setting.source === "environment") return `Set by ${setting.variable} on the server. A change here goes before it.`;
  return "The default of RepoMemo.";
}

function settingValueLabel(setting: SystemSetting, value: boolean | number | string): string {
  if (setting.kind === "boolean") return value ? "on" : "off";
  if (setting.kind === "choice") return setting.options.find((option) => option.value === value)?.label ?? String(value);
  return `${value}${setting.unit ? ` ${setting.unit}` : ""}`;
}
