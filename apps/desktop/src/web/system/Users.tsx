import { useMemo, useState } from "react";
import { Toolbar } from "../../components/ui/toolbar";
import { BuildingsIcon as Building, CrownIcon as Crown, EyeIcon as Eye, KeyIcon as Key, LockOpenIcon as LockOpen, SignOutIcon as Logout, HardDrivesIcon as ServerCog, RobotIcon as ProgramIcon, ShieldCheckIcon as ShieldCheck, ShieldSlashIcon as ShieldOff, UserIcon, UserCheckIcon as UserCheck, UserGearIcon as UserCog, UserMinusIcon as UserOff } from "@phosphor-icons/react";
import { UserAvatar } from "../../components/UserAvatar";
import {
  anonymizeSystemUser,
  deactivateSystemUser,
  endSystemUserSessions,
  isProgram,
  issueSharedPasswordReset,
  listSystemUsers,
  reactivateSystemUser,
  setAppAdmin,
  setCairnAdmin,
  setSystemAdmin,
  unlockSystemUser,
} from "../../lib/sharedApi";
import type { SharedSession, SystemUser, SystemUserOrganization, SystemUserWorkspace } from "../../types";
import { Badge } from "../../components/ui/badge";
import { Button } from "../../components/ui/button";
import { DataTable } from "../../components/blocks";
import { useAddressState } from "../../lib/useAddressState";
import { Dialog, DialogCancel } from "../../components/ui/dialog";
import { EmptyState } from "../../components/ui/empty-state";
import { Field } from "../../components/ui/field";
import { Input } from "../../components/ui/input";
import { SearchField } from "../../components/ui/search-field";
import { SkeletonTable } from "../../components/ui/skeleton";
import { Dropdown } from "../../components/ui/dropdown";
import { Tooltip } from "../../components/ui/tooltip";
import { showToast } from "../../components/ui/toast";
import { appLink, SecretDialog } from "../../components/SecretDialog";
import { request } from "../../lib/sharedApi";
import { OffboardDialog } from "../../components/OffboardDialog";
import { TokenInventory } from "../../components/TokenInventory";
import { ICON_SIZE } from "../../components/ui/icon";
import { apiMessage, formatTime } from "../format";
import { ProgramDialog } from "./ProgramDialog";
import { useSystemData, count, RefreshButton } from "./shared";
import { systemKeys } from "../../lib/queryClient";

/** The confirmations that take something away: their button is the danger button. */
const DESTRUCTIVE_KINDS = new Set(["revoke", "revoke-app", "revoke-cairn", "sign-out", "deactivate", "anonymize", "mfa-reset"]);

const ROLE_ICON = { owner: <Crown size={ICON_SIZE.sm} />, admin: <ShieldCheck size={ICON_SIZE.sm} />, member: <UserIcon size={ICON_SIZE.sm} />, viewer: <Eye size={ICON_SIZE.sm} /> };

function RoleTag({ role, title }: { role: "owner" | "admin" | "member" | "viewer"; title: string }) {
  return <Tooltip content={title}><Badge icon={ROLE_ICON[role]}>{role[0].toUpperCase() + role.slice(1)}</Badge></Tooltip>;
}

/** What a person belongs to, as a tree: each organization on its own line with their role, and under it the workspaces of that organization with their role in each. System administrators are administrators of every organization and workspace; only what they own is listed on top of that. */
function AccessTree({ user }: { user: SystemUser }) {
  // An older server omits the lists; show nothing rather than fail.
  const inherited = user.is_system_admin;
  const groups = new Map<string, { name: string; role: SystemUserOrganization["role"] | null; workspaces: SystemUserWorkspace[] }>();
  for (const organization of user.organizations ?? []) {
    if (inherited && organization.role !== "owner") continue;
    groups.set(organization.organization_id, { name: organization.name, role: organization.role, workspaces: [] });
  }
  for (const workspace of user.workspaces ?? []) {
    if (inherited && workspace.role !== "owner") continue;
    const key = workspace.organization_id ?? "";
    const group = groups.get(key) ?? { name: workspace.organization_name ?? "No organization", role: null, workspaces: [] };
    group.workspaces.push(workspace);
    groups.set(key, group);
  }
  if (!inherited && !groups.size) return <span className="shared-muted-copy">None</span>;
  return <ul className="rm-system-access">
    {inherited ? <li><Tooltip content="System administrators are administrators of every organization and workspace"><Badge icon={<ShieldCheck size={ICON_SIZE.sm} />}>All organizations and workspaces · Admin</Badge></Tooltip></li> : null}
    {Array.from(groups, ([key, group]) => <li key={key}>
      <span className="rm-system-access-org"><Building size={ICON_SIZE.sm} /><strong>{group.name}</strong>{group.role ? <RoleTag role={group.role} title={`${group.role} of the organization ${group.name}`} /> : null}</span>
      {group.workspaces.length ? <ul>{group.workspaces.map((workspace) => <li key={workspace.workspace_id}><span>{workspace.name}</span><RoleTag role={workspace.role} title={`${workspace.role} of the workspace ${workspace.name}`} /></li>)}</ul> : null}
    </li>)}
  </ul>;
}

type UserAction = { kind: "grant" | "revoke" | "grant-app" | "revoke-app" | "grant-cairn" | "revoke-cairn" | "sign-out" | "reset" | "deactivate" | "reactivate" | "anonymize" | "mfa-reset"; user: SystemUser };

export function UsersSection({ accessToken, session }: { accessToken: string; session: SharedSession }) {
  const [users, isLoading, reload] = useSystemData<SystemUser[]>(systemKeys.users(), () => listSystemUsers(accessToken));
  const [filter, setFilter] = useAddressState("q", "");
  const [sort, setSort] = useAddressState("sort", "name");
  // Who the list shows by role (V0.11.372).
  const [role, setRole] = useAddressState("role", "all");
  const [pending, setPending] = useState<UserAction | null>(null);
  const [resetLink, setResetLink] = useState<{ user: SystemUser; url: string; expiresAt: string } | null>(null);
  const [isBusy, setIsBusy] = useState(false);
  const [offboarding, setOffboarding] = useState<SystemUser | null>(null);
  const [confirmText, setConfirmText] = useState("");
  /** The dialog for a program: a new one, or the one to make another token for. */
  const [program, setProgram] = useState<{ user?: SystemUser } | null>(null);
  const visible = useMemo(() => {
    const needle = filter.trim().toLowerCase();
    const hasRole = (user: SystemUser) => role === "system" ? user.is_system_admin : role === "app" ? user.is_app_admin : role === "cairn" ? user.is_cairn_admin : role === "program" ? isProgram(user) : role === "deactivated" ? Boolean(user.deactivated_at) : true;
    return (users ?? []).filter((user) => hasRole(user) && (!needle || user.display_name.toLowerCase().includes(needle) || user.email.toLowerCase().includes(needle))).sort((left, right) => {
      if (sort === "joined") return right.created_at.localeCompare(left.created_at) || left.id.localeCompare(right.id);
      if (sort === "connected") return (right.last_connected_at ?? "").localeCompare(left.last_connected_at ?? "") || left.id.localeCompare(right.id);
      return left.display_name.localeCompare(right.display_name) || left.email.localeCompare(right.email);
    });
  }, [users, filter, sort, role]);

  async function confirm() {
    if (!pending) return;
    setIsBusy(true);
    try {
      if (pending.kind === "reset") {
        const issued = await issueSharedPasswordReset(accessToken, pending.user.id);
        setResetLink({ user: pending.user, url: appLink(issued.path), expiresAt: issued.expires_at });
        setPending(null);
        return;
      }
      if (pending.kind === "sign-out") {
        await endSystemUserSessions(accessToken, pending.user.id);
        showToast("success", `${pending.user.display_name} was signed out of every device and their API tokens were revoked.`);
      } else if (pending.kind === "deactivate") {
        const ended = await deactivateSystemUser(accessToken, pending.user.id);
        showToast("success", `${pending.user.display_name} is deactivated: signed out everywhere, ${ended.personal_tokens_revoked} API token${ended.personal_tokens_revoked === 1 ? "" : "s"} revoked, ${ended.invitations_withdrawn} invitation${ended.invitations_withdrawn === 1 ? "" : "s"} withdrawn.`);
      } else if (pending.kind === "anonymize") {
        const removed = await anonymizeSystemUser(accessToken, pending.user.id, confirmText);
        showToast("success", `The account is anonymized: ${removed.memberships_removed} membership${removed.memberships_removed === 1 ? "" : "s"} and ${removed.notices_removed} notice${removed.notices_removed === 1 ? "" : "s"} removed. What they wrote now shows as Former member.`);
      } else if (pending.kind === "mfa-reset") {
        await request(`/v1/system/users/${pending.user.id}/mfa-reset`, { method: "POST", body: "{}" }, accessToken);
        showToast("success", `${pending.user.display_name}'s two-step sign-in was removed and they were signed out everywhere. They sign in with their password and can set it up again.`);
      } else if (pending.kind === "reactivate") {
        await reactivateSystemUser(accessToken, pending.user.id);
        showToast("success", `${pending.user.display_name} can sign in again with their password.`);
      } else if (pending.kind === "grant-cairn" || pending.kind === "revoke-cairn") {
        await setCairnAdmin(accessToken, pending.user.id, pending.kind === "grant-cairn");
        showToast("success", pending.kind === "grant-cairn" ? `${pending.user.display_name} is now a CAIRN administrator.` : `${pending.user.display_name} is no longer a CAIRN administrator.`);
      } else if (pending.kind === "grant-app" || pending.kind === "revoke-app") {
        await setAppAdmin(accessToken, pending.user.id, pending.kind === "grant-app");
        showToast("success", pending.kind === "grant-app" ? `${pending.user.display_name} is now an app administrator.` : `${pending.user.display_name} is no longer an app administrator.`);
      } else {
        await setSystemAdmin(accessToken, pending.user.id, pending.kind === "grant");
        showToast("success", pending.kind === "grant" ? `${pending.user.display_name} is now a system administrator.` : `${pending.user.display_name} is no longer a system administrator.`);
      }
      setPending(null);
      await reload();
    } catch (error) { showToast("error", apiMessage(error, "The change could not be made.")); }
    finally { setIsBusy(false); }
  }

  async function unlock(user: SystemUser) {
    try {
      const result = await unlockSystemUser(accessToken, user.id);
      showToast("success", result.cleared ? `Sign-in lockouts lifted for ${user.display_name}.` : `${user.display_name} had no sign-in lockout.`);
    } catch (error) { showToast("error", apiMessage(error, "The lockout could not be lifted.")); }
  }

  const dialog = pending ? {
    grant: { title: `Make ${pending.user.display_name} a system administrator?`, description: "They will see every organization and workspace as an administrator, and manage users, settings and maintenance for the whole server.", action: "Make system administrator" },
    revoke: { title: `Remove ${pending.user.display_name} from the system administrators?`, description: pending.user.id === session.user.id ? "You will lose access to the System pages and to workspaces you are not a member of." : "They keep their own organization and workspace memberships.", action: "Remove role" },
    "grant-app": { title: `Make ${pending.user.display_name} an app administrator?`, description: "They can manage users, settings, logs and maintenance for the whole server, but are not an administrator of every organization and workspace: they only reach the ones they belong to.", action: "Make app administrator" },
    "revoke-app": { title: `Remove ${pending.user.display_name} from the app administrators?`, description: pending.user.id === session.user.id ? "You will lose access to the System pages." : "They keep their own organization and workspace memberships.", action: "Remove role" },
    "grant-cairn": { title: `Make ${pending.user.display_name} a CAIRN administrator?`, description: "They can administer CAIRN's models, limits and settings for the whole server, but not the server itself, and they are not an administrator of every organization and workspace.", action: "Make CAIRN administrator" },
    "revoke-cairn": { title: `Remove ${pending.user.display_name} from the CAIRN administrators?`, description: "They keep their own organization and workspace memberships. System administrators stay CAIRN administrators by right.", action: "Remove role" },
    "sign-out": { title: `Sign ${pending.user.display_name} out everywhere?`, description: "Every device signed in to this account is signed out at once, and its personal access tokens are revoked, so scripts using them stop too. Their password is not changed.", action: "Sign out everywhere" },
    deactivate: { title: `Deactivate ${pending.user.display_name}?`, description: "They can no longer sign in or use a token. Their sessions end now, their API tokens are revoked and the invitations they sent are withdrawn. Everything they wrote stays, and so do their memberships. An owner must transfer what they own first. You can reactivate the account later.", action: "Deactivate account" },
    anonymize: { title: `Anonymize ${pending.user.display_name}?`, description: <>Their email address, name, password, picture, memberships, notices and conversations with Cairn are removed for good, and the address and name are taken out of activity summaries. What they wrote stays, credited to <strong>Former member</strong>. Log files and earlier backups are not rewritten. <strong>This cannot be undone.</strong> Type <code>{pending.user.email}</code> to confirm.</>, action: "Anonymize account" },
    "mfa-reset": { title: `Remove ${pending.user.display_name}'s two-step sign-in?`, description: <>Do this only after you have confirmed, outside RepoMemo, that it really is {pending.user.display_name} who lost both their authenticator and their recovery codes. Their password alone will sign them in until they set it up again, they are signed out everywhere, and this is recorded in the audit trail. Type the email address to confirm.</>, action: "Remove two-step sign-in" },
    reactivate: { title: `Reactivate ${pending.user.display_name}?`, description: "They can sign in again with the password they had. Sessions, tokens and invitations that ended when the account was deactivated are not brought back.", action: "Reactivate account" },
    reset: { title: `Create a password reset link for ${pending.user.display_name}?`, description: "You get a one-time link to pass on to them. It works for 24 hours; a newer link replaces it. Their current password keeps working until the link is used; then every device of the account is signed out and sign-in lockouts are lifted.", action: "Create link" },
  }[pending.kind] : null;

  return <>
    <Toolbar end={<>{session.is_system_admin ? <Button onClick={() => setProgram({})} type="button" variant="secondary"><ProgramIcon size={ICON_SIZE.sm} />New program</Button> : null}<RefreshButton isLoading={isLoading} onClick={() => void reload()} /></>} label="User filters" search={<SearchField aria-label="Filter users" onValueChange={setFilter} placeholder="Filter by name or email" value={filter} />}>
      <Dropdown aria-label="Users by role" onValueChange={setRole} options={[{ label: "Every user", value: "all" }, { label: "System administrators", value: "system" }, { label: "App administrators", value: "app" }, { label: "CAIRN administrators", value: "cairn" }, { label: "Programs", value: "program" }, { label: "Deactivated", value: "deactivated" }]} value={role} />
      <Dropdown aria-label="Sort users" onValueChange={setSort} options={[{ label: "Name A–Z", value: "name" }, { label: "Recently connected", value: "connected" }, { label: "Newest joined", value: "joined" }]} value={sort} />
    </Toolbar>
    {users ? <>
    <DataTable<SystemUser>
      actions={(user) => session.is_system_admin && !user.anonymized_at ? [
        ...(isProgram(user) ? user.deactivated_at ? [] : [{ label: "Make another token…", icon: <Key size={ICON_SIZE.sm} />, onSelect: () => setProgram({ user }) }] : [user.is_system_admin
          ? { label: "Remove system administrator role", icon: <ShieldOff size={ICON_SIZE.sm} />, onSelect: () => setPending({ kind: "revoke", user }), destructive: true }
          : { label: "Make system administrator", icon: <ShieldCheck size={ICON_SIZE.sm} />, onSelect: () => setPending({ kind: "grant", user }) },
        user.is_app_admin
          ? { label: "Remove app administrator role", icon: <ShieldOff size={ICON_SIZE.sm} />, onSelect: () => setPending({ kind: "revoke-app", user }), destructive: true }
          : { label: "Make app administrator", icon: <UserCog size={ICON_SIZE.sm} />, onSelect: () => setPending({ kind: "grant-app", user }) },
        user.is_cairn_admin
          ? { label: "Remove CAIRN administrator role", icon: <ShieldOff size={ICON_SIZE.sm} />, onSelect: () => setPending({ kind: "revoke-cairn", user }), destructive: true }
          : { label: "Make CAIRN administrator", icon: <ShieldCheck size={ICON_SIZE.sm} />, onSelect: () => setPending({ kind: "grant-cairn", user }) },
        { label: "Create password reset link", icon: <Key size={ICON_SIZE.sm} />, onSelect: () => setPending({ kind: "reset", user }) },
        { label: "Sign out everywhere", icon: <Logout size={ICON_SIZE.sm} />, onSelect: () => setPending({ kind: "sign-out", user }), destructive: true },
        { label: "Lift sign-in lockout", icon: <LockOpen size={ICON_SIZE.sm} />, onSelect: () => void unlock(user) }]),
        user.deactivated_at
          ? { label: "Reactivate account", icon: <UserCheck size={ICON_SIZE.sm} />, onSelect: () => setPending({ kind: "reactivate", user }) }
          : { label: "Deactivate account", icon: <UserOff size={ICON_SIZE.sm} />, onSelect: () => setPending({ kind: "deactivate", user }), destructive: true },
        ...(user.deactivated_at ? [] : [{ label: "Offboard account…", icon: <UserOff size={ICON_SIZE.sm} />, onSelect: () => setOffboarding(user), destructive: true }]),
        ...(user.two_step && !user.deactivated_at && user.id !== session.user.id ? [{ label: "Remove two-step sign-in…", icon: <Key size={ICON_SIZE.sm} />, onSelect: () => { setConfirmText(""); setPending({ kind: "mfa-reset", user }); }, destructive: true }] : []),
        ...(user.deactivated_at && !user.anonymized_at ? [{ label: "Anonymize account", icon: <UserOff size={ICON_SIZE.sm} />, onSelect: () => { setConfirmText(""); setPending({ kind: "anonymize", user }); }, destructive: true }] : []),
      ] : null}
      actionsLabel={(user) => `Actions for ${user.display_name}`}
      className="rm-dense-table rm-users-table"
      columns={[
        { key: "person", header: "Person", rowHeader: true, render: (user) => <span className="rm-system-person"><UserAvatar name={user.display_name} size={32} userId={user.id} /><span><strong>{user.display_name}{user.id === session.user.id ? " (you)" : ""}</strong>{!user.two_step && !user.deactivated_at && !isProgram(user) ? <small className="shared-muted-copy">No two-step sign-in</small> : null}<small>{user.email}{user.two_step ? " · two-step on" : ""}</small>{user.deactivated_at ? <small><Tooltip content={`Deactivated ${formatTime(user.deactivated_at)}`}><Badge icon={<UserOff size={ICON_SIZE.sm} />} tone="warning">{user.anonymized_at ? "Anonymized" : "Deactivated"}</Badge></Tooltip></small> : null}</span></span> },
        { key: "role", header: "Role", render: (user) => <>{user.is_system_admin ? <Tooltip content="Administers the server and every organization and workspace"><Badge icon={<ServerCog size={ICON_SIZE.sm} />}>System admin</Badge></Tooltip> : user.is_app_admin ? <Tooltip content="Uses the System pages, without access to every organization and workspace"><Badge icon={<UserCog size={ICON_SIZE.sm} />}>App admin</Badge></Tooltip> : isProgram(user) ? <Tooltip content="Works through tokens: no password and no browser session"><Badge icon={<ProgramIcon size={ICON_SIZE.sm} />}>Program</Badge></Tooltip> : <Badge icon={<UserIcon size={ICON_SIZE.sm} />}>User</Badge>}{user.is_cairn_admin && !user.is_system_admin ? <> <Tooltip content="Administers CAIRN's models, limits and settings, not the server"><Badge icon={<ShieldCheck size={ICON_SIZE.sm} />}>CAIRN Admin</Badge></Tooltip></> : null}</> },
        { key: "access", header: "Organizations and workspaces", render: (user) => <AccessTree user={user} /> },
        { key: "sessions", header: "Sessions", render: (user) => count(user.active_sessions) },
        { key: "connected", header: "Last connected", render: (user) => formatTime(user.last_connected_at) },
        { key: "joined", header: "Joined", render: (user) => formatTime(user.created_at) },
      ]}
      empty={{ action: <Button onClick={() => { setFilter(""); setRole("all"); }} type="button" variant="secondary">Clear filters</Button>, title: "No user matches", description: "No user has that name, address or role." }}
      pageKey={`${filter}:${sort}`}
      rowClassName={(user) => user.deactivated_at ? "rm-system-row-inactive" : undefined}
      rowKey={(user) => user.id}
      rows={visible}
    />
    </> : isLoading ? <SkeletonTable label="Loading users" /> : <EmptyState title="Users are not available" />}
    <Dialog description={dialog?.description} footer={<><DialogCancel onClick={() => setPending(null)} /><Button busy={isBusy} disabled={(pending?.kind === "anonymize" || pending?.kind === "mfa-reset") && confirmText.trim().toLowerCase() !== pending.user.email.toLowerCase()} type="submit" variant={pending && DESTRUCTIVE_KINDS.has(pending.kind) ? "danger" : "main"}>{dialog?.action}</Button></>} onClose={() => setPending(null)} onSubmit={() => void confirm()} open={Boolean(pending)} title={dialog?.title ?? ""}>
      {pending?.kind === "anonymize" || pending?.kind === "mfa-reset" ? <Field label="Confirm the email address"><Input autoComplete="off" onChange={(event) => setConfirmText(event.target.value)} placeholder={pending.user.email} value={confirmText} /></Field> : null}
    </Dialog>
    {session.is_system_admin ? <TokenInventory accessToken={accessToken} /> : null}
    {program ? <ProgramDialog accessToken={accessToken} onClose={() => setProgram(null)} onMade={() => void reload()} program={program.user} /> : null}
    {offboarding ? <OffboardDialog accessToken={accessToken} candidates={users ?? []} onClose={() => setOffboarding(null)} onDone={() => { setOffboarding(null); void reload(); }} user={offboarding} /> : null}
    {resetLink ? <SecretDialog description={`Send this link through a channel you trust. It lets whoever opens it choose the password, once, until ${formatTime(resetLink.expiresAt)}.`} onClose={() => setResetLink(null)} title="Password reset link" value={resetLink.url} /> : null}
  </>;
}
