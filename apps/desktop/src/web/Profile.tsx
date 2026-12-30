import { type ChangeEvent, type FormEvent, useEffect, useRef, useState } from "react";
import { CameraIcon as Camera, ListChecksIcon as Checklist, CaretRightIcon as ChevronRight, KeyIcon as Key, SignOutIcon as Logout, TrashIcon as Trash, UserCircleIcon as UserCircle } from "@phosphor-icons/react";
import { type NotificationPreference, changeEmailAddress, getNotificationPreferences, resendEmailVerification, setNotificationPreference, changeSharedPassword, deleteSharedAvatar, fetchSharedAvatar, getSharedProfile, listSharedProfileTasks, signOutEverywhere, listPersonalTokens, setProfileTimeZone, updateSharedProfile, uploadSharedAvatar } from "../lib/sharedApi";
import { Combobox } from "../components/ui/combobox";
import { type CollaborationTask, type Organization, type SharedSession, type SharedUser, type SharedWorkspace, type UserProfile } from "../types";
import { UserAvatar } from "../components/UserAvatar";
import { AVATAR_INPUT_TYPES, prepareAvatar } from "../lib/avatarImage";
import { Button } from "../components/ui/button";
import { PageHeader } from "../components/ui/page-header";
import { PanelHeading } from "../components/ui/panel-heading";
import { openSection, SectionedSettings } from "../components/blocks";
import { Checkbox } from "../components/ui/checkbox";
import { Dialog, DialogCancel } from "../components/ui/dialog";
import { Dropdown } from "../components/ui/dropdown";
import { EmptyState } from "../components/ui/empty-state";
import { Field } from "../components/ui/field";
import { Input } from "../components/ui/input";
import { showToast } from "../components/ui/toast";
import { TwoStepPanel } from "../components/TwoStepPanel";
import { LocalLockPanel } from "../components/LocalLockPanel";
import { SessionsPanel } from "../components/SessionsPanel";
import { LinkedProviderPanel } from "../components/LinkedProviderPanel";
import { ApiTokensPanel } from "../components/ApiTokensPanel";
import { MyDataPanel } from "../components/MyDataPanel";
import { PersonalMemoryPanel } from "../components/PersonalMemoryPanel";
import { CairnPreferencesPanel } from "../components/CairnPreferencesPanel";
import { OwnAiKeysPanel } from "../components/OwnAiKeysPanel";
import { accountKeys } from "../lib/queryClient";
import { useAsyncAction } from "../lib/useAsyncAction";
import { useFormState } from "../lib/useFormState";
import { useServerState } from "../lib/useServerState";
import { SharedLayout } from "../components/SharedLayout";
import { apiMessage, formatProfileTime, formatTaskDueDate } from "./format";
import { navigate } from "./router";
import { ContributionCalendar } from "./common";
import { OrganizationRail } from "./Organization";
import { ICON_SIZE } from "../components/ui/icon";
import { LearnMore } from "../components/ui/learn-more";
import { BellIcon as NoticeIcon, BrainIcon as MemoryIcon, DatabaseIcon as DataIcon, DesktopIcon as SessionIcon, KeyIcon as TokenIcon, LockIcon, PasswordIcon, UserCircleIcon as AccountIcon } from "@phosphor-icons/react";
import { CairnIcon } from "../components/CairnIcon";
import { breadcrumbs } from "./breadcrumbs";

/** The browser's list of IANA time zones (ES2022, so typed by hand here). */
const TIME_ZONES: string[] = (Intl as unknown as { supportedValuesOf?: (key: string) => string[] }).supportedValuesOf?.("timeZone") ?? [];

export function SharedProfile({
  accessToken,
  apiAvailable,
  organizations,
  onSessionUserUpdated,
  session,
  signOut,
  workspaces,
}: {
  accessToken: string;
  apiAvailable: boolean | null;
  organizations: Organization[];
  onSessionUserUpdated: (user: SharedUser) => void;
  session: SharedSession;
  signOut: () => void;
  workspaces: SharedWorkspace[];
}) {
  // Profile and assigned tasks come from the query cache: shown at once on a
  // later visit and refetched when the page opens.
  const [profile, setProfile, profileQuery] = useServerState<UserProfile | null>({
    key: accountKeys.profile(session.user.id), fetch: () => getSharedProfile(accessToken), initial: null, staleTime: 0,
  });
  const [assignedTasks, , tasksQuery] = useServerState<CollaborationTask[]>({
    key: accountKeys.profileTasks(session.user.id), fetch: () => listSharedProfileTasks(accessToken), initial: [], staleTime: 0,
  });
  const personal = useFormState({ displayName: profile?.user.display_name ?? session.user.display_name });
  const [preferences, setPreferences, preferencesQuery] = useServerState<NotificationPreference[]>({
    key: accountKeys.notificationPreferences(session.user.id), fetch: () => getNotificationPreferences(accessToken), initial: [], staleTime: 0,
  });
  const [newEmail, setNewEmail] = useState("");
  const [emailPassword, setEmailPassword] = useState("");
  const [currentPassword, setCurrentPassword] = useState("");
  const [newPassword, setNewPassword] = useState("");
  const [confirmPassword, setConfirmPassword] = useState("");
  const isLoading = profileQuery.isLoading || tasksQuery.isLoading;
  // The user menu's Settings is this page at its notifications (`/profile?section=notifications`).
  useEffect(() => {
    // The older link `/profile#settings` opens the notifications section.
    const toSettings = () => { if (window.location.hash === "#settings") openSection("notifications"); };
    toSettings();
    window.addEventListener("popstate", toSettings);
    return () => window.removeEventListener("popstate", toSettings);
  }, [isLoading]);
  const { isBusy: isSubmitting, run } = useAsyncAction();
  const [isConfirmingSignOut, setIsConfirmingSignOut] = useState(false);
  // *Also revoke my personal tokens* is ticked by default; the number comes from the token list.
  const [revokeTokens, setRevokeTokens] = useState(true);
  const [tokenCount, setTokenCount] = useState(0);
  useEffect(() => {
    let active = true;
    void listPersonalTokens(accessToken).then((tokens) => { if (active) setTokenCount(tokens.filter((token) => token.expires_at > new Date().toISOString()).length); }).catch(() => undefined);
    return () => { active = false; };
  }, [accessToken, isConfirmingSignOut]);
  const revokeLabel = tokenCount === 1 ? "Also revoke my personal token" : `Also revoke my ${tokenCount} personal tokens`;
  const revokeHint = "Scripts and CI that use them stop working. Leave it unticked to keep them.";
  const [hasAvatar, setHasAvatar] = useState(false);
  const avatarInput = useRef<HTMLInputElement>(null);

  useEffect(() => {
    let active = true;
    void fetchSharedAvatar(session.user.id).then((url) => { if (active) setHasAvatar(Boolean(url)); });
    return () => { active = false; };
  }, [session.user.id]);

  async function changeAvatar(event: ChangeEvent<HTMLInputElement>) {
    const file = event.target.files?.[0];
    event.target.value = "";
    if (!file) return;
    await run(async () => {
      await uploadSharedAvatar(accessToken, session.user.id, await prepareAvatar(file));
      setHasAvatar(true);
    }, { success: "Profile picture updated." });
  }

  async function removeAvatar() {
    await run(async () => {
      await deleteSharedAvatar(accessToken, session.user.id);
      setHasAvatar(false);
    }, { success: "Profile picture removed." });
  }

  const loadError = profileQuery.error ?? tasksQuery.error;
  useEffect(() => { if (loadError) showToast("error", apiMessage(loadError)); }, [loadError]);

  async function saveProfile(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    await run(async () => {
      const user = await updateSharedProfile(accessToken, personal.values.displayName);
      onSessionUserUpdated(user);
      setProfile((current) => current ? { ...current, user, updated_at: new Date().toISOString() } : current);
    }, { success: "Profile name updated." });
  }

  async function chooseTimeZone(timeZone: string) {
    if (!timeZone) return;
    await run(async () => {
      await setProfileTimeZone(accessToken, timeZone);
      setProfile((current) => current ? { ...current, time_zone: timeZone } : current);
    }, { success: "Time zone saved." });
  }

  async function chooseChannel(kind: string, channel: string) {
    try {
      setPreferences(await setNotificationPreference(accessToken, kind, channel));
      showToast("success", "Saved.");
    } catch (requestError) { showToast("error", apiMessage(requestError)); }
  }

  async function resendVerification() {
    await run(() => resendEmailVerification(accessToken), {
      success: (answer) => answer.verified ? "Your address is already confirmed." : answer.sent ? "A link was sent to your address." : "No link could be sent: mail is not set up on this server.",
    });
  }

  async function changeEmail(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    await run(async () => {
      const user = await changeEmailAddress(accessToken, { email: newEmail, currentPassword: emailPassword });
      onSessionUserUpdated(user);
      setProfile((current) => current ? { ...current, user } : current);
      setNewEmail(""); setEmailPassword("");
    }, { success: "A link was sent to the new address. It replaces your address when you open it." });
  }

  async function changePassword(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (newPassword !== confirmPassword) { showToast("error", "New password confirmation does not match."); return; }
    await run(async () => {
      await changeSharedPassword(accessToken, { currentPassword, newPassword, revokeTokens });
      setCurrentPassword(""); setNewPassword(""); setConfirmPassword("");
    }, { success: "Password changed. You were signed out on every other device." });
  }

  async function endAllSessions() {
    await run(async () => {
      await signOutEverywhere(accessToken, revokeTokens);
      setIsConfirmingSignOut(false);
      signOut();
    });
  }


  return <SharedLayout apiAvailable={apiAvailable} onNavigate={navigate} session={session} signOut={signOut} sidebar={<OrganizationRail organizations={organizations} workspaces={workspaces} />}>
    <section className="shared-page-content shared-profile-page" aria-busy={isLoading}>
      <PageHeader breadcrumb={breadcrumbs(["Your profile"])} description="Your account, security and preferences." title="Your profile" />
      <div className="shared-profile-layout">
        <section className="shared-profile-identity"><UserAvatar className="shared-profile-avatar" name={profile?.user.display_name ?? session.user.display_name} size={72} userId={session.user.id} /><div><h2>{profile?.user.display_name ?? session.user.display_name}</h2><p>{profile?.user.email ?? session.user.email ?? "No email address"}</p><div className="shared-profile-avatar-actions"><input accept={AVATAR_INPUT_TYPES.join(",")} aria-label="Choose a profile picture" hidden onChange={(event) => void changeAvatar(event)} ref={avatarInput} type="file" /><Button disabled={isSubmitting} onClick={() => avatarInput.current?.click()} type="button" variant="secondary"><Camera size={ICON_SIZE.sm} /> {hasAvatar ? "Change picture" : "Upload picture"}</Button>{hasAvatar ? <Button disabled={isSubmitting} onClick={() => void removeAvatar()} type="button" variant="secondary"><Trash size={ICON_SIZE.sm} /> Remove</Button> : null}</div><small className="shared-muted-copy">PNG, JPEG or WebP. It is cropped to a square and shrunk before upload.</small></div><dl><div><dt>Last connected</dt><dd>{formatProfileTime(profile?.last_connected_at)}</dd></div><div><dt>Member since</dt><dd>{formatProfileTime(profile?.created_at)}</dd></div><div><dt>Shared workspaces</dt><dd>{profile?.workspace_count ?? "—"}</dd></div><div><dt>Recorded actions</dt><dd>{profile?.recent_activity_count ?? "—"}</dd></div></dl></section>
        <ContributionCalendar items={profile?.activity_by_day ?? []} title="Your activity" total={profile?.recent_activity_count} />
        <section className="shared-profile-assigned"><PanelHeading description={<>{assignedTasks.length} active</>} icon={Checklist} title="Assigned to you" />{assignedTasks.length ? <div className="shared-profile-task-list">{assignedTasks.map((task) => <Button key={task.id} onClick={() => navigate(`/spaces/${encodeURIComponent(task.workspace_id)}/tasks`)} type="button" variant="secondary"><span><strong>{task.title}</strong><small>{task.status.replace(/_/g, " ")} · {task.priority} priority{task.due_at ? ` · due ${formatTaskDueDate(task.due_at)}` : ""}</small></span><ChevronRight size={ICON_SIZE.md} /></Button>)}</div> : <EmptyState title="No active tasks are assigned to you" />}</section>
      </div>
      <SectionedSettings label="Profile sections" sections={[
      { key: "account", icon: <AccountIcon size={ICON_SIZE.md} />, label: "Account", content: <>
        <div className="shared-profile-layout">
          <section className="shared-profile-panel"><PanelHeading icon={UserCircle} title="Personal details" /><form onSubmit={saveProfile}><Field label="Display name" required><Input autoComplete="name" onChange={(event) => personal.set("displayName", event.target.value)} value={personal.values.displayName} /></Field><Field label="Email"><Input disabled value={profile?.user.email ?? session.user.email ?? ""} /></Field><Field label="Time zone" hint="Due reminders and My work count days in it. It was taken from your browser when you signed in.">{(control) => <Combobox aria-label="Time zone" id={control.id} onValueChange={(value) => void chooseTimeZone(value)} options={TIME_ZONES.map((zone) => ({ label: zone.replace(/_/g, " "), value: zone }))} placeholder="UTC" value={profile?.time_zone ?? ""} />}</Field><Button busy={isSubmitting} type="submit" variant="main">Save details</Button></form></section>
          <section className="shared-profile-panel"><PanelHeading description={profile?.email_verified === false ? "not confirmed" : "confirmed"} icon={UserCircle} title="Email address" />
            <p className="shared-muted-copy">{profile?.email_verified === false ? (profile.verification_required ? "Confirm your address with the link we sent: until then you cannot create organizations or workspaces." : "This address has not been confirmed.") : `Invitations and notices go to ${profile?.user.email ?? "your address"}.`}</p>
            {profile?.email_verified === false ? <Button busy={isSubmitting} onClick={() => void resendVerification()} variant="secondary">Send the link again</Button> : null}
            <form onSubmit={changeEmail}><Field label="New address" required><Input autoComplete="email" onChange={(event) => setNewEmail(event.target.value)} type="email" value={newEmail} /></Field><Field label="Current password" required><Input autoComplete="current-password" onChange={(event) => setEmailPassword(event.target.value)} type="password" value={emailPassword} /></Field><Button busy={isSubmitting} type="submit" variant="secondary">Change address</Button></form>
          </section>
        </div>
      </> },
      { key: "notifications", icon: <NoticeIcon size={ICON_SIZE.md} />, label: "Notifications", content: <>
        <div className="shared-profile-layout">
          <section className="shared-profile-panel" id="settings"><PanelHeading icon={Checklist} title="Notifications" />
            <p className="shared-muted-copy">Choose where each kind of notice reaches you. Password reset notices always reach you in the app and by mail.</p>
            {preferences.map((preference) => <Field key={preference.kind} label={preference.label}>{(control) => <Dropdown disabled={preferencesQuery.isLoading} id={control.id} onValueChange={(value) => void chooseChannel(preference.kind, value)} options={preference.kind === "daily_digest" ? [{ label: "Off", value: "none" }, { label: "By mail, once a day", value: "mail" }] : [{ label: "In the app and by mail", value: "both" }, { label: "In the app only", value: "app" }, { label: "By mail only", value: "mail" }, { label: "Nowhere", value: "none" }]} value={preference.channel} />}</Field>)}
          </section>
        </div>
      </> },
      // Security and CAIRN hold one subject per screen (V0.11.353).
      { key: "security.password", icon: <PasswordIcon size={ICON_SIZE.md} />, group: "Security", label: "Password and sign-in", content: <>
        <div className="shared-profile-layout">
          <section className="shared-profile-panel"><PanelHeading icon={Key} title="Password" /><form onSubmit={changePassword}><Field label="Current password" required><Input autoComplete="current-password" minLength={12} onChange={(event) => setCurrentPassword(event.target.value)} type="password" value={currentPassword} /></Field><Field label="New password" required><Input autoComplete="new-password" minLength={12} onChange={(event) => setNewPassword(event.target.value)} placeholder="At least 12 characters" type="password" value={newPassword} /></Field><Field label="Confirm new password" required><Input autoComplete="new-password" minLength={12} onChange={(event) => setConfirmPassword(event.target.value)} type="password" value={confirmPassword} /></Field>{tokenCount > 0 ? <Checkbox checked={revokeTokens} description={revokeHint} label={revokeLabel} onCheckedChange={setRevokeTokens} /> : null}<Button busy={isSubmitting} type="submit" variant="secondary">Change password</Button></form></section>
          <LinkedProviderPanel accessToken={accessToken} />
        </div>
      </> },
      { key: "security.two-step", icon: <LockIcon size={ICON_SIZE.md} />, group: "Security", label: "Two-step and lock", content: <>
        <div className="shared-profile-layout">
          <TwoStepPanel accessToken={accessToken} />
          <LocalLockPanel accessToken={accessToken} />
        </div>
      </> },
      { key: "security.sessions", icon: <SessionIcon size={ICON_SIZE.md} />, group: "Security", label: "Sessions", content: <>
        <div className="shared-profile-layout">
          <section className="shared-profile-panel"><PanelHeading icon={Logout} title="Sessions" /><p className="shared-muted-copy">End every session at once, this one included. Changing your password ends the others. <LearnMore topic="ending-sessions-detail" /></p><Button disabled={isSubmitting} onClick={() => setIsConfirmingSignOut(true)} type="button" variant="secondary"><Logout size={ICON_SIZE.md} /> Sign out everywhere</Button></section>
          <SessionsPanel accessToken={accessToken} />
        </div>
      </> },
      { key: "cairn.preferences", icon: <CairnIcon size={ICON_SIZE.md} />, group: "CAIRN", label: "Preferences", content: <div className="shared-profile-layout"><CairnPreferencesPanel accessToken={accessToken} workspaces={workspaces} /><OwnAiKeysPanel accessToken={accessToken} /></div> },
      { key: "cairn.memory", icon: <MemoryIcon size={ICON_SIZE.md} />, group: "CAIRN", label: "Personal memory", content: <div className="shared-profile-layout"><PersonalMemoryPanel accessToken={accessToken} /></div> },
      { key: "data", icon: <DataIcon size={ICON_SIZE.md} />, label: "Your data", content: <div className="shared-profile-layout"><MyDataPanel accessToken={accessToken} /></div> },
      { key: "tokens", icon: <TokenIcon size={ICON_SIZE.md} />, label: "API tokens", content: <>
        <div className="shared-profile-layout">
          <ApiTokensPanel accessToken={accessToken} isAdministrator={Boolean(session.is_system_admin || session.is_app_admin)} />
        </div>
      </> },
      ]} />
        <Dialog description="Every device signed in to your account is signed out, including this one. You will need your password to sign in again." footer={<><DialogCancel onClick={() => setIsConfirmingSignOut(false)} /><Button busy={isSubmitting} onClick={() => void endAllSessions()} type="button" variant="main"><Logout size={ICON_SIZE.md} /> Sign out everywhere</Button></>} onClose={() => setIsConfirmingSignOut(false)} open={isConfirmingSignOut} title="Sign out of every session?">{tokenCount > 0 ? <Checkbox checked={revokeTokens} description={revokeHint} label={revokeLabel} onCheckedChange={setRevokeTokens} /> : null}</Dialog>
    </section>
  </SharedLayout>;
}
