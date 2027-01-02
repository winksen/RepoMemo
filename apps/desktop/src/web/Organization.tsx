import * as MenuPrimitive from "@radix-ui/react-dropdown-menu";
import { type CSSProperties, type FormEvent, type ReactNode, useEffect, useLayoutEffect, useRef, useState } from "react";
import { ArrowCounterClockwiseIcon as ArrowCounterClockwise, BookIcon as Book, BuildingsIcon as Building, CheckIcon as Check, FunnelIcon as Funnel, PlusIcon as Plus, ChartLineIcon as ChartLine, FolderSimpleIcon as FolderSimple, ScalesIcon as Scales, GraphIcon as MapIcon, ListChecksIcon as Checklist, EyeIcon as ReviewIcon, FileTextIcon as FileText, GitBranchIcon as RepositoryIcon, SquaresFourIcon as Dashboard, MagnifyingGlassIcon as Search, GearIcon as Settings, StethoscopeIcon as HealthIcon, TrashIcon as Trash, UsersIcon as Users, type Icon as IconComponent } from "@phosphor-icons/react";
import { SharedApiError, listSharedOrganizationMembers, removeSharedOrganizationMember, transferSharedOrganizationOwnership, updateSharedOrganization, upsertSharedOrganizationMember } from "../lib/sharedApi";
import { type Organization, type OrganizationMember, type OrganizationRole, type SharedWorkspace } from "../types";
import { UserAvatar } from "../components/UserAvatar";
import { Badge } from "../components/ui/badge";
import { Button } from "../components/ui/button";
import { Field } from "../components/ui/field";
import { SkeletonList } from "../components/ui/skeleton";
import { PanelHeading } from "../components/ui/panel-heading";
import { useConfirm } from "../components/ui/confirm-dialog";
import { Dropdown } from "../components/ui/dropdown";
import { Tooltip } from "../components/ui/tooltip";
import { IconButton } from "../components/ui/icon-button";
import { Input } from "../components/ui/input";
import { SearchField } from "../components/ui/search-field";
import { Textarea } from "../components/ui/textarea";
import { OrganizationIconPicker } from "../components/WorkspaceLookPickers";
import { Toast, showToast } from "../components/ui/toast";
import { InviteMembers } from "../components/InviteMembers";
import { OrganizationTemplatesPanel } from "../components/OrganizationTemplatesPanel";
import { DataTable, SectionedSettings, Tabs, type TabItem, useAddressTab } from "../components/blocks";
import { Dialog, DialogCancel } from "../components/ui/dialog";
import { OrganizationIcon, organizationIconKey } from "./organizationIcons";
import { arrangeSections } from "./templateSections";
import { useReviewQueue, useTemplate } from "./workspace/data";
import { ADMIN_WORKSPACE_SECTIONS, WORKSPACE_GROUPS, workspaceGroupOf, type WorkspaceGroup, type WorkspaceSection } from "./constants";
import { apiMessage } from "./format";
import { WorkspaceIcon } from "./workspaceIcons";
import { workspaceColorKey, workspaceColorProps } from "./workspaceColors";
import { archivedAt } from "./workspaceArchive";
import { cairnAdminPath, navigate, routePath, workspaceHomePath } from "./router";
import { ICON_SIZE } from "../components/ui/icon";
import { NOTE_CHARS } from "../lib/limits";
import { CaretDownIcon as SubmenuCaret } from "@phosphor-icons/react";
import { useTabMenusShown } from "../lib/tabMenuSetting";
import { useMovedSection } from "./useMovedSection";

type OrganizationAdministrationProps = {
  accessToken: string;
  onOrganizationUpdated: (organization: Organization) => void;
  organization: Organization;
};

/** Starts afresh for each organization, so a late answer about the one shown before never lands in this one. */
export function OrganizationAdministration(props: OrganizationAdministrationProps) {
  return <AdministrationOfOne key={props.organization.id} {...props} />;
}

function AdministrationOfOne({ accessToken, onOrganizationUpdated, organization }: OrganizationAdministrationProps) {
  const confirm = useConfirm();
  const [members, setMembers] = useState<OrganizationMember[]>([]);
  const [organizationName, setOrganizationName] = useState(organization.name);
  const [description, setDescription] = useState(organization.description ?? "");
  const [icon, setIcon] = useState(organizationIconKey(organization));
  const [memberEmail, setMemberEmail] = useState("");
  const [memberRole, setMemberRole] = useState<OrganizationRole>("member");
  const [inviteEmail, setInviteEmail] = useState("");
  const [adding, setAdding] = useState(false);
  const [inviting, setInviting] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [isLoading, setIsLoading] = useState(true);
  const [isSaving, setIsSaving] = useState(false);
  const canRename = organization.role === "owner";
  const canAssignAdmin = organization.role === "owner";

  async function load() {
    setIsLoading(true); setError(null);
    try { setMembers(await listSharedOrganizationMembers(accessToken, organization.id)); } catch (requestError) { setError(apiMessage(requestError)); } finally { setIsLoading(false); }
  }

  useMovedSection(/^ai(\..+)?$/, cairnAdminPath("organizations"));
  useEffect(() => { setOrganizationName(organization.name); setDescription(organization.description ?? ""); setIcon(organizationIconKey(organization)); void load(); }, [accessToken, organization.id, organization.name, organization.description, organization.icon]);

  async function saveOrganization(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setIsSaving(true); setError(null);
    try { onOrganizationUpdated(await updateSharedOrganization(accessToken, organization.id, organizationName, { description: description.trim(), icon })); showToast("success", "Organization updated."); } catch (requestError) { setError(apiMessage(requestError)); } finally { setIsSaving(false); }
  }

  async function saveMember(email: string, role: OrganizationRole) {
    setIsSaving(true); setError(null);
    try {
      const member = await upsertSharedOrganizationMember(accessToken, organization.id, { email, role });
      setMembers((current) => current.some((entry) => entry.user.id === member.user.id) ? current.map((entry) => entry.user.id === member.user.id ? member : entry) : [...current, member]);
      setMemberEmail("");
      setAdding(false);
      showToast("success", `${member.user.display_name} is now ${role} in the organization.`);
    } catch (requestError) {
      // Not in the organization yet (with or without an account): they join by invitation.
      if (requestError instanceof SharedApiError && requestError.status === 409) {
        setInviteEmail(email.trim());
        setAdding(false);
        setInviting(true);
        showToast("warning", `${email.trim()} is not in this organization yet. Create an invite link for them.`);
      } else setError(apiMessage(requestError));
    } finally { setIsSaving(false); }
  }

  async function makeOwner(member: OrganizationMember) {
    if (!(await confirm({ action: "Hand over", description: "You stay on as an administrator and cannot take it back yourself.", title: `Hand this organization to ${member.user.display_name}?` }))) return;
    setIsSaving(true); setError(null);
    try {
      await transferSharedOrganizationOwnership(accessToken, organization.id, member.user.id);
      window.location.reload();
    } catch (requestError) { setError(apiMessage(requestError)); } finally { setIsSaving(false); }
  }

  async function removeMember(member: OrganizationMember) {
    if (!(await confirm({ action: "Remove", danger: true, description: "They lose access to every workspace of the organization they were not added to directly.", title: `Remove ${member.user.display_name} from ${organization.name}?` }))) return;
    setIsSaving(true); setError(null);
    try { await removeSharedOrganizationMember(accessToken, organization.id, member.user.id); setMembers((current) => current.filter((entry) => entry.user.id !== member.user.id)); showToast("success", `${member.user.display_name} was removed from the organization.`); } catch (requestError) { setError(apiMessage(requestError)); } finally { setIsSaving(false); }
  }

  return <section className="shared-organization-admin" aria-labelledby="organization-admin-title">
    <PanelHeading description={organization.role} icon={Building} id="organization-admin-title" title="Organization settings" />
    <p className="shared-muted-copy">Organization members inherit access to every workspace. Their organization role controls the level of that access.</p>
    <Toast kind="error" message={error} />
    <SectionedSettings label="Organization sections" named sections={[
      { key: "general", icon: <Settings size={ICON_SIZE.md} />, label: "General", content: <>
      {canRename ? <form className="shared-organization-profile" onSubmit={saveOrganization}>
        <Field label="Organization name" required><Input onChange={(event) => setOrganizationName(event.target.value)} value={organizationName} /></Field>
        <Field label="Description" optional><Textarea maxLength={NOTE_CHARS} onChange={(event) => setDescription(event.target.value)} placeholder="What this organization is for" rows={3} value={description} /></Field>
        <div className="shared-organization-profile-icon"><strong>Icon</strong><OrganizationIconPicker onChange={setIcon} value={icon} /></div>
        <Button busy={isSaving} disabled={organizationName.trim() === organization.name && description.trim() === (organization.description ?? "") && icon === organizationIconKey(organization)} type="submit" variant="secondary">Save profile</Button>
      </form> : <p className="shared-muted-copy">Only the organization's owner can change its name, description and icon.</p>}
      </> },
      { key: "members", icon: <Users size={ICON_SIZE.md} />, label: "Members", content: <>
      <div className="shared-organization-member-toolbar"><Button onClick={() => setAdding(true)} type="button" variant="main"><Plus size={ICON_SIZE.md} /> Add member</Button><Button onClick={() => setInviting(true)} type="button" variant="secondary">Invite by link</Button></div>
      {/* Members as a table with their actions in a menu (V0.11.352), so the list fits at 1000 px. */}
      <div aria-busy={isLoading}>{isLoading ? <SkeletonList label="Loading organization members" /> : <DataTable
        actions={(member) => {
          const isOwner = member.role === "owner";
          const protectedMember = isOwner || (organization.role === "admin" && member.role === "admin");
          if (protectedMember) return null;
          const email = member.user.email ?? "";
          return [
            ...(member.role === "admin" ? [{ label: "Make member", onSelect: () => void saveMember(email, "member") }] : canAssignAdmin ? [{ label: "Make admin", onSelect: () => void saveMember(email, "admin") }] : []),
            ...(organization.role === "owner" ? [{ label: "Make owner", onSelect: () => void makeOwner(member) }] : []),
            { destructive: true, icon: <Trash size={ICON_SIZE.sm} />, label: "Remove from organization", onSelect: () => void removeMember(member) },
          ];
        }}
        actionsLabel={(member) => `Actions for ${member.user.display_name}`}
        columns={[
          { compare: (left, right) => left.user.display_name.localeCompare(right.user.display_name), header: "Person", key: "person", render: (member) => <span className="shared-organization-person"><UserAvatar name={member.user.display_name} size={32} userId={member.user.id} /><span><strong>{member.user.display_name}</strong><span>{member.user.email ?? ""}</span></span></span>, rowHeader: true },
          { compare: (left, right) => left.role.localeCompare(right.role), header: "Role", key: "role", render: (member) => <Badge>{member.role === "owner" ? "Owner" : member.role === "admin" ? "Admin" : "Member"}</Badge> },
        ]}
        empty={{ description: "Add a member or invite one by link.", title: "No members yet" }}
        rowKey={(member) => member.user.id}
        rows={members}
      />}</div>
      <Dialog footer={<><DialogCancel onClick={() => setAdding(false)} /><Button busy={isSaving} type="submit" variant="main">Add member</Button></>} onClose={() => setAdding(false)} onSubmit={() => void saveMember(memberEmail, memberRole)} open={adding} title="Add a member">
        <Field label="Member email" required><Input onChange={(event) => setMemberEmail(event.target.value)} placeholder="person@example.com" type="email" value={memberEmail} /></Field>
        <Field label="Organization role">{(control) => <Dropdown id={control.id} onValueChange={(value) => setMemberRole(value as OrganizationRole)} options={[{ label: "Member", value: "member" }, ...(canAssignAdmin ? [{ label: "Admin", value: "admin" }] : [])]} value={memberRole} />}</Field>
      </Dialog>
      <Dialog footer={<DialogCancel label="Close" onClick={() => setInviting(false)} />} onClose={() => setInviting(false)} open={inviting} size="lg" title="Invite by link">
        <InviteMembers accessToken={accessToken} initialEmail={inviteEmail} key={`invite-${organization.id}-${inviteEmail}`} roleOptions={[{ label: "Member", value: "member" }, ...(canAssignAdmin ? [{ label: "Admin", value: "admin" }] : [])]} targetId={organization.id} targetLabel="organization" targetType="organization" />
      </Dialog>
      </> },
      { key: "templates", icon: <Dashboard size={ICON_SIZE.md} />, label: "Templates", content: <OrganizationTemplatesPanel accessToken={accessToken} canManage={organization.role === "owner" || organization.role === "admin"} key={`templates-${organization.id}`} organizationId={organization.id} /> },
    ]} />
  </section>;
}

/** How two workspaces stand in an order of the rail; the default keeps the order they came in. */
function compareWorkspaces(sort: string, organizationName: (workspace: SharedWorkspace) => string) {
  const byName = (left: SharedWorkspace, right: SharedWorkspace) => left.workspace.name.localeCompare(right.workspace.name);
  if (sort === "name") return byName;
  if (sort === "name-desc") return (left: SharedWorkspace, right: SharedWorkspace) => byName(right, left);
  if (sort === "organization") return (left: SharedWorkspace, right: SharedWorkspace) => organizationName(left).localeCompare(organizationName(right)) || byName(left, right);
  return () => 0;
}

export function OrganizationRail({
  organizations,
  workspaceId,
  workspaces,
}: {
  organizations: Organization[];
  workspaceId?: string;
  workspaces?: SharedWorkspace[];
}) {
  const [filter, setFilter] = useState("");
  const [organizationId, setOrganizationId] = useState(ALL_ORGANIZATIONS);
  const [sort, setSort] = useState("default");
  if (!workspaces) return <div className="shared-rail-navigation" />;
  const entry = (workspace: SharedWorkspace) => {
    const organization = organizations.find((entry) => entry.id === workspace.organization_id);
    return { id: workspace.workspace.id, name: workspace.workspace.name, title: organization ? `${organization.name} / ${workspace.workspace.name}` : workspace.workspace.name, subtitle: organization ? <><OrganizationIcon organization={organization} size={15} weight="fill" /><span>{organization.name}</span></> : undefined, colorProps: workspaceColorProps(workspaceColorKey(workspace.workspace)), icon: (active: boolean) => <span className="shared-rail-chip"><WorkspaceIcon size={18} weight={active ? "fill" : "regular"} workspace={workspace.workspace} /></span>, onSelect: () => navigate(workspaceHomePath(workspace.workspace.id)), prefetch: workspaceHomePath(workspace.workspace.id) };
  };
  // Archived workspaces are listed apart, after the ones in use.
  const inUse = workspaces.filter((workspace) => !archivedAt(workspace.workspace));
  const archived = workspaces.filter((workspace) => archivedAt(workspace.workspace)).map(entry);
  // Past eight workspaces the rail offers a name filter, and a menu to keep one organization and to sort (V0.11.472).
  const query = filter.trim().toLowerCase();
  const organizationName = (workspace: SharedWorkspace) => organizations.find((organization) => organization.id === workspace.organization_id)?.name ?? "";
  const shown = inUse
    .filter((workspace) => (!query || workspace.workspace.name.toLowerCase().includes(query)) && (organizationId === ALL_ORGANIZATIONS || workspace.organization_id === organizationId))
    .sort(compareWorkspaces(sort, organizationName));
  const narrowed = Boolean(query) || organizationId !== ALL_ORGANIZATIONS;
  const applied = Boolean(filter) || organizationId !== ALL_ORGANIZATIONS || sort !== "default";
  const reset = () => { setFilter(""); setOrganizationId(ALL_ORGANIZATIONS); setSort("default"); };
  return <div className="shared-rail-navigation">
    <RailSection label="Workspaces" name="workspaces">
      {inUse.length > RAIL_FILTER_FROM ? <div className="shared-rail-filter-row">
        <SearchField aria-label="Filter workspaces" className="shared-rail-filter" onValueChange={setFilter} placeholder="Filter workspaces" value={filter} />
        <MenuPrimitive.Root>
          <Tooltip content="Filter and sort"><MenuPrimitive.Trigger asChild><IconButton appearance="plain" className="shared-rail-filter-menu" label="Filter and sort workspaces" size="sm"><Funnel size={ICON_SIZE.md} weight={organizationId !== ALL_ORGANIZATIONS || sort !== "default" ? "fill" : "regular"} /></IconButton></MenuPrimitive.Trigger></Tooltip>
          <MenuPrimitive.Portal>
            <MenuPrimitive.Content align="start" className="rm-action-menu" side="right" sideOffset={12}>
              <MenuPrimitive.Label className="shared-rail-menu-label">Organization</MenuPrimitive.Label>
              <MenuPrimitive.RadioGroup onValueChange={setOrganizationId} value={organizationId}>
                <MenuPrimitive.RadioItem className="rm-action-item" value={ALL_ORGANIZATIONS}><Building aria-hidden="true" size={ICON_SIZE.md} /><span>All organizations</span><MenuPrimitive.ItemIndicator className="rm-property-check"><Check size={ICON_SIZE.sm} /></MenuPrimitive.ItemIndicator></MenuPrimitive.RadioItem>
                {organizations.map((organization) => <MenuPrimitive.RadioItem className="rm-action-item" key={organization.id} value={organization.id}><OrganizationIcon organization={organization} size={ICON_SIZE.md} weight="fill" /><span>{organization.name}</span><MenuPrimitive.ItemIndicator className="rm-property-check"><Check size={ICON_SIZE.sm} /></MenuPrimitive.ItemIndicator></MenuPrimitive.RadioItem>)}
              </MenuPrimitive.RadioGroup>
              <MenuPrimitive.Separator className="shared-rail-menu-separator" />
              <MenuPrimitive.Label className="shared-rail-menu-label">Sort</MenuPrimitive.Label>
              <MenuPrimitive.RadioGroup onValueChange={setSort} value={sort}>
                {[["default", "Default order"], ["name", "Name, A to Z"], ["name-desc", "Name, Z to A"], ["organization", "Organization"]].map(([value, label]) => <MenuPrimitive.RadioItem className="rm-action-item" key={value} value={value}><span>{label}</span><MenuPrimitive.ItemIndicator className="rm-property-check"><Check size={ICON_SIZE.sm} /></MenuPrimitive.ItemIndicator></MenuPrimitive.RadioItem>)}
              </MenuPrimitive.RadioGroup>
              <MenuPrimitive.Separator className="shared-rail-menu-separator" />
              <MenuPrimitive.Item className="rm-action-item" disabled={!applied} onSelect={reset}><ArrowCounterClockwise aria-hidden="true" size={ICON_SIZE.md} /><span>Reset filters</span></MenuPrimitive.Item>
            </MenuPrimitive.Content>
          </MenuPrimitive.Portal>
        </MenuPrimitive.Root>
      </div> : null}
      {!inUse.length ? <p className="shared-rail-empty">No accessible workspaces yet.</p> : !shown.length ? <p className="shared-rail-empty">{narrowed ? "No workspace matches the filter." : "No accessible workspaces yet."}</p> : <RailList activeId={workspaceId} items={shown.map(entry)} />}
    </RailSection>
    {archived.length ? <RailSection label="Archived" name="workspaces"><RailList activeId={workspaceId} items={archived} /></RailSection> : null}
  </div>;
}

/** From this many workspaces in use, the rail offers a filter. */
const RAIL_FILTER_FROM = 8;
const ALL_ORGANIZATIONS = "all";

/** A titled part of the rail. */
export function RailSection({ children, label, name }: { children: ReactNode; label: string; name: string }) {
  return <section aria-label={label} className={`shared-rail-${name}`}>
    <p className="shared-eyebrow shared-rail-title">{label}</p>
    <div>{children}</div>
  </section>;
}

/** Lists longer than this fold behind a *Show more* button; the current item always stays visible. */
const RAIL_LIST_LIMIT = 10;

export function RailList({ activeId, items }: { activeId?: string; items: { id: string; name: string; title: string; subtitle?: ReactNode; colorProps?: ReturnType<typeof workspaceColorProps>; icon: ReactNode | ((active: boolean) => ReactNode); onSelect: () => void; prefetch?: string }[] }) {
  const [expanded, setExpanded] = useState(false);
  const folded = items.length > RAIL_LIST_LIMIT && !expanded;
  let visible = folded ? items.slice(0, RAIL_LIST_LIMIT) : items;
  const active = items.find((item) => item.id === activeId);
  if (folded && active && !visible.includes(active)) visible = [...visible.slice(0, RAIL_LIST_LIMIT - 1), active];
  return <div className="shared-rail-list">
    {visible.map((item) => <Tooltip content={item.title} key={item.id} side="right"><Button aria-current={item.id === activeId ? "page" : undefined} data-prefetch={item.prefetch} className={`shared-rail-workspace${item.id === activeId ? " active" : ""}`} onClick={item.onSelect} type="button" variant="secondary" {...item.colorProps}>{typeof item.icon === "function" ? item.icon(item.id === activeId) : item.icon}<span className="shared-rail-text"><span className="shared-rail-name">{item.name}</span>{item.subtitle ? <span className="shared-rail-sub">{item.subtitle}</span> : null}</span></Button></Tooltip>)}
    {items.length > RAIL_LIST_LIMIT ? <Button aria-expanded={expanded} className="shared-rail-more" onClick={() => setExpanded((open) => !open)} type="button" variant="secondary">{expanded ? "Show less" : `Show more (${items.length - visible.length})`}</Button> : null}
  </div>;
}

/** What each section shows in the row of tabs. */
const TABS: Record<WorkspaceSection, { label: string; icon: IconComponent }> = {
  overview: { label: "Overview", icon: Dashboard },
  evidence: { label: "Evidence", icon: FileText },
  documents: { label: "Documents", icon: FileText },
  repositories: { label: "Repositories", icon: RepositoryIcon },
  retrieval: { label: "Retrieval", icon: Search },
  map: { label: "Map", icon: MapIcon },
  health: { label: "Health", icon: HealthIcon },
  review: { label: "Review", icon: ReviewIcon },
  memory: { label: "Memory", icon: Book },
  decisions: { label: "Decisions", icon: Scales },
  tasks: { label: "Tasks", icon: Checklist },
  projects: { label: "Projects", icon: Checklist },
  people: { label: "People & activity", icon: Users },
  settings: { label: "Settings", icon: Settings },
};

/** A section's usual name, as its tab shows it (a breadcrumb names the section with it). */
export function workspaceSectionLabel(section: WorkspaceSection): string {
  return TABS[section].label;
}

/** The icon of each group of sections in the workspace row. */
const GROUP_ICONS: Record<WorkspaceGroup, IconComponent> = { overview: Dashboard, files: FolderSimple, knowledge: Book, work: Checklist, insights: ChartLine };

/** The administrators' sections: tabs of their own at the end of the row, in this order (V0.14.198). */
const ADMIN_TABS: WorkspaceSection[] = ["people", "settings"];

export function WorkspaceTopbar({
  accessToken,
  activeSection = "overview",
  onNavigate,
  workspace,
}: {
  /** Lets the tabs follow the workspace's template; without it they are in the usual order. */
  accessToken?: string;
  activeSection?: WorkspaceSection;
  onNavigate?: (section: WorkspaceSection) => void;
  workspace: SharedWorkspace;
}) {
  const isWorkspaceAdmin = workspace.role === "owner" || workspace.role === "admin";
  const [template] = useTemplate(accessToken ?? "", workspace.workspace.id, Boolean(accessToken));
  // How many items wait in the person's review list: shown on the Review tab when there are any (V0.3.10).
  const [reviewQueue] = useReviewQueue(accessToken ?? "", workspace.workspace.id, Boolean(accessToken));
  const waiting = reviewQueue?.items.length ?? 0;
  const arranged = arrangeSections(template?.sections, activeSection, isWorkspaceAdmin);
  // People and Settings are not tabs that come and go: they belong to no group and the template neither hides nor moves them.
  const isApart = (section: WorkspaceSection) => ADMIN_TABS.includes(section);
  // The workspace's own names for its sections (V0.2.173); the usual name stays as the tooltip of a renamed tab.
  const nameOf = (section: WorkspaceSection) => template?.labels.sections[section] ?? TABS[section].label;
  const tab = (section: WorkspaceSection): TabItem => {
    const name = nameOf(section);
    const Icon = TABS[section].icon;
    return {
      // The icon of the open tab is drawn filled; the others, and the ones in the More menu, are outlined.
      icon: (open) => <Icon size={ICON_SIZE.md} weight={open ? "fill" : "regular"} />,
      key: section,
      label: <>{name}{ADMIN_WORKSPACE_SECTIONS.has(section) ? <Badge className="shared-workspace-tab-restricted">Admin</Badge> : null}{section === "review" && waiting > 0 ? <span className="shared-workspace-tab-count">{waiting}<span className="sr-only"> waiting</span></span> : null}</>,
      name: section === "review" && waiting > 0 ? `${name} (${waiting})` : name,
      prefetch: routePath({ name: "workspace", workspaceId: workspace.workspace.id, section }),
      title: name !== TABS[section].label ? TABS[section].label : undefined,
    };
  };
  // The sections this person has, in the template's order; each group holds its own in that order (V0.11.340, V0.11.342).
  const available = [...arranged.tabs, ...arranged.more].filter((section) => !isApart(section));
  const groups = WORKSPACE_GROUPS.map((group) => ({ ...group, sections: available.filter((section) => group.sections.includes(section)) })).filter((group) => group.sections.length > 0);
  // A group whose every section the template keeps under *More* goes behind *More* itself.
  const isLesser = (group: (typeof groups)[number]) => Boolean(template?.sections) && group.sections.every((section) => arranged.more.includes(section));
  const groupTab = (group: (typeof groups)[number]): TabItem => {
    const Icon = GROUP_ICONS[group.key];
    const count = group.sections.includes("review") ? waiting : 0;
    return {
      icon: (open) => <Icon size={ICON_SIZE.md} weight={open ? "fill" : "regular"} />,
      key: group.key,
      // A caret says the group opens a row of its own sections (V0.14.201).
      label: <>{group.label}{count > 0 ? <span className="shared-workspace-tab-count">{count}<span className="sr-only"> waiting for review</span></span> : null}{group.sections.length > 1 && !menus ? <SubmenuCaret aria-hidden="true" size={ICON_SIZE.sm} /> : null}</>,
      name: count > 0 ? `${group.label} (${count})` : group.label,
      prefetch: routePath({ name: "workspace", workspaceId: workspace.workspace.id, section: group.sections[0] }),
    };
  };
  const openGroup = workspaceGroupOf(activeSection);
  const openSections = groups.find((group) => group.key === openGroup)?.sections ?? [];
  // People & activity opens a row of its own too: its two screens, chosen by `?tab=`.
  const [peopleTab, choosePeopleTab] = useAddressTab(["people", "activity"]);
  const inPeople = isWorkspaceAdmin && activeSection === "people";
  // A line drops from the open group's tab into the row of its sections (V0.11.473); it is drawn at once, only the sections fade in.
  const menus = useTabMenusShown();
  const sub: TabItem[] | null = menus ? null : inPeople
    ? [{ key: "people", label: "People", name: "People" }, { key: "activity", label: "Activity", name: "Activity" }]
    : openSections.length > 1 ? openSections.map(tab) : null;
  // The administrators' tabs sit at the end of the row, behind the word that says whose they are.
  const adminTab = (section: WorkspaceSection): TabItem => ({
    ...tab(section),
    apart: "Admin",
    label: <>{nameOf(section)}{section === "people" && !menus ? <SubmenuCaret aria-hidden="true" size={ICON_SIZE.sm} /> : null}</>,
    name: nameOf(section),
  });
  // The other style: each tab carries its sections in a menu, and no row opens under it.
  const groupMenu = (group: (typeof groups)[number]): TabItem["menu"] => menus && onNavigate && group.sections.length > 1 ? {
    current: group.key === openGroup ? activeSection : undefined,
    items: group.sections.map((section) => {
      const Icon = TABS[section].icon;
      const count = section === "review" && waiting > 0 ? ` (${waiting})` : "";
      return { key: section, name: `${nameOf(section)}${count}`, icon: <Icon size={ICON_SIZE.md} /> };
    }),
    onSelect: (key) => onNavigate(key as WorkspaceSection),
  } : undefined;
  const peopleMenu: TabItem["menu"] = menus && onNavigate ? {
    current: inPeople ? peopleTab : undefined,
    items: [{ key: "people", name: "People" }, { key: "activity", name: "Activity" }],
    onSelect: (key) => inPeople ? choosePeopleTab(key) : navigate(`${routePath({ name: "workspace", workspaceId: workspace.workspace.id, section: "people" })}?tab=${key}`),
  } : undefined;
  const nav = useRef<HTMLDivElement>(null);
  // Where the open tab's centre is, from the left of the row and from its right.
  const [center, setCenter] = useState({ left: 0, right: 0 });
  useLayoutEffect(() => {
    const element = nav.current;
    if (!element) return;
    const measure = () => {
      const open = element.querySelector<HTMLElement>(`[data-tab-key="${openGroup ?? activeSection}"]`);
      if (!open?.parentElement) return;
      const left = Math.round(open.offsetLeft + open.offsetWidth / 2 - open.parentElement.scrollLeft);
      setCenter({ left, right: open.parentElement.clientWidth - left });
    };
    measure();
    if (typeof ResizeObserver === "undefined") return;
    const resize = new ResizeObserver(measure);
    resize.observe(element);
    return () => resize.disconnect();
  }, [openGroup, activeSection, groups.length]);
  return <div className="shared-workspace-nav" ref={nav} style={{ "--sub-center": `${center.left}px`, "--sub-end": `${center.right}px` } as CSSProperties}><Tabs
    active={openGroup ?? activeSection}
    // Administrators only reach these, so the row does not mark them *Admin*.
    items={[...groups.filter((group) => !isLesser(group)).map((group) => ({ ...groupTab(group), menu: groupMenu(group) })), ...(isWorkspaceAdmin ? ADMIN_TABS.map((section) => ({ ...adminTab(section), menu: section === "people" ? peopleMenu : undefined })) : [])]}
    label="Workspace sections"
    more={groups.filter(isLesser).map(groupTab)}
    onSelect={onNavigate ? (key) => {
      const group = groups.find((entry) => entry.key === key);
      // A group opens on its first section. Choosing the open group again stays where you are under a row, and goes back to the first section with menus.
      if (group) { if (key !== openGroup || (menus && activeSection !== group.sections[0])) onNavigate(group.sections[0]); }
      else if (menus && inPeople && key === "people") choosePeopleTab("people");
      else onNavigate(key as WorkspaceSection);
    } : undefined}
  />
  {/* The open group's sections in a smaller row under it (V0.11.341), so every section is two clicks from any other. */}
  {sub ? <div className={inPeople ? "shared-workspace-sub is-end" : "shared-workspace-sub"}><span aria-hidden="true" className="shared-workspace-branch" /><Tabs active={inPeople ? peopleTab : activeSection} className="is-sub" items={sub} key={openGroup ?? activeSection} label={inPeople ? "People and activity" : `${WORKSPACE_GROUPS.find((group) => group.key === openGroup)?.label ?? ""} sections`} onSelect={onNavigate ? (key) => inPeople ? choosePeopleTab(key) : onNavigate(key as WorkspaceSection) : undefined} /></div> : null}
  </div>;
}
