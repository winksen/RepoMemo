import { BriefcaseIcon as Briefcase } from "@phosphor-icons/react";
import { Badge } from "../../components/ui/badge";
import { DataTable } from "../../components/blocks";
import { useState } from "react";
import { Button } from "../../components/ui/button";
import { Dialog, DialogCancel } from "../../components/ui/dialog";
import { Dropdown } from "../../components/ui/dropdown";
import { EmptyState } from "../../components/ui/empty-state";
import { Field } from "../../components/ui/field";
import { Input } from "../../components/ui/input";
import { PanelHeading } from "../../components/ui/panel-heading";
import { Switch } from "../../components/ui/switch";
import { Textarea } from "../../components/ui/textarea";
import { SearchField } from "../../components/ui/search-field";
import { showToast } from "../../components/ui/toast";
import { invalidateKeys, workspaceKeys } from "../../lib/queryClient";
import { createSharedProject, listSharedProjects, type Project } from "../../lib/sharedApi";
import { useServerState } from "../../lib/useServerState";
import { apiMessage } from "../format";
import { navigate, projectPath } from "../router";
import { useMembers } from "./data";
import { type WorkspacePage } from "./page";
import { NAME_CHARS } from "../../lib/limits";

/** A project's status in words. */
export function projectStatusLabel(project: Pick<Project, "status" | "archived_at">): string {
  if (project.archived_at || project.status === "archived") return "Archived";
  return { active: "Active", on_hold: "On hold", done: "Done", archived: "Archived" }[project.status] ?? project.status;
}

/** How much of a project is done, in words. */
export function projectProgress(project: Pick<Project, "task_count" | "open_task_count">): string {
  if (project.task_count === 0) return "No tasks yet";
  return `${project.task_count - project.open_task_count} of ${project.task_count} tasks done`;
}

export function ProjectLink({ project, workspaceId }: { project: Pick<Project, "id" | "name">; workspaceId: string }) {
  const path = projectPath(workspaceId, project.id);
  return <a href={path} onClick={(event) => { if (event.button === 0 && !event.metaKey && !event.ctrlKey && !event.shiftKey) { event.preventDefault(); navigate(path); } }}>{project.name}</a>;
}

/**
 * The Projects tab (V0.11.17): a project is a named piece of work with an owner, a goal and a target date. Anyone who can edit creates
 * one; archiving keeps its tasks and its history. A project grants no access.
 */
export function ProjectsSection({ page }: { page: WorkspacePage }) {
  const { accessToken, workspaceId, canWrite } = page;
  const [showArchived, setShowArchived] = useState(false);
  const status = showArchived ? "archived" : undefined;
  const [projects, , query] = useServerState<Project[]>({ key: workspaceKeys.projects(workspaceId, status ?? "open"), fetch: () => listSharedProjects(accessToken, workspaceId, status), initial: [], keepPrevious: true });
  const [members] = useMembers(accessToken, workspaceId, canWrite);
  const [creating, setCreating] = useState(false);
  const [search, setSearch] = useState("");
  const shown = projects.filter((project) => project.name.toLowerCase().includes(search.trim().toLowerCase()));
  const [name, setName] = useState("");
  const [goal, setGoal] = useState("");
  const [owner, setOwner] = useState("");
  const [targetDate, setTargetDate] = useState("");
  const [busy, setBusy] = useState(false);

  async function create() {
    setBusy(true);
    try {
      const made = await createSharedProject(accessToken, workspaceId, { name: name.trim(), goal: goal.trim(), ownerUserId: owner || undefined, targetDate: targetDate || undefined });
      await invalidateKeys([["workspace", workspaceId, "projects"]]);
      setCreating(false);
      setName(""); setGoal(""); setOwner(""); setTargetDate("");
      showToast("success", `Project “${made.name}” created.`);
      navigate(projectPath(workspaceId, made.id));
    } catch (error) {
      showToast("error", apiMessage(error, "The project could not be created."));
    } finally { setBusy(false); }
  }

  return (
    <div className="shared-task-workspace">
      <PanelHeading
        actions={<>
          {projects.length ? <SearchField aria-label="Search projects" data-list-search onValueChange={setSearch} placeholder="Search projects by name" value={search} /> : null}
          <Switch checked={showArchived} label="Show archived" onCheckedChange={setShowArchived} />
          {canWrite ? <Button data-list-new onClick={() => setCreating(true)} type="button" variant="main">Create project</Button> : null}
        </>}
        description={<>{projects.length} {showArchived ? "archived" : projects.length === 1 ? "project" : "projects"}</>}
        icon={Briefcase}
        title="Projects"
      />
      {/* Projects as a table that sorts by target date (V0.11.370). */}
      {projects.length ? (
        <DataTable
          columns={[
            { compare: (left, right) => left.name.localeCompare(right.name), header: "Project", key: "name", render: (project) => <><ProjectLink project={project} workspaceId={workspaceId} />{project.goal ? <small className="shared-muted-copy shared-project-goal">{project.goal}</small> : null}</>, rowHeader: true },
            { compare: (left, right) => projectStatusLabel(left).localeCompare(projectStatusLabel(right)), header: "State", key: "status", render: (project) => <Badge>{projectStatusLabel(project)}</Badge> },
            { compare: (left, right) => (left.owner?.display_name ?? "").localeCompare(right.owner?.display_name ?? ""), header: "Owner", key: "owner", render: (project) => project.owner?.display_name ?? <span className="shared-muted-copy">No owner</span> },
            { compare: (left, right) => (left.target_date ?? "9999").localeCompare(right.target_date ?? "9999"), header: "Target date", key: "target", render: (project) => project.target_date ?? <span className="shared-muted-copy">None</span> },
            { compare: (left, right) => (left.task_count - left.open_task_count) / Math.max(left.task_count, 1) - (right.task_count - right.open_task_count) / Math.max(right.task_count, 1), header: "Progress", key: "progress", render: (project) => <>{projectProgress(project)}{project.health ? <small className="shared-muted-copy"> · {project.health.replace("_", " ")}</small> : null}</> },
          ]}
          empty={{ title: search.trim() ? "No project matches" : "No projects" }}
          pageKey={String(showArchived)}
          rowKey={(project) => project.id}
          rows={shown}
        />
      ) : query.isLoading ? null : <EmptyState action={canWrite && !showArchived ? <Button onClick={() => setCreating(true)} type="button" variant="main">Create project</Button> : null} description={showArchived ? "Archived projects appear here." : "A project groups tasks around a goal, with an owner and a target date."} icon={<Briefcase size={25} />} title={showArchived ? "Nothing archived" : "No projects yet"} />}
      <Dialog
        footer={<><DialogCancel onClick={() => setCreating(false)} /><Button busy={busy} disabled={!name.trim()} type="submit" variant="main">Create project</Button></>}
        onClose={() => setCreating(false)}
        onSubmit={() => void create()}
        open={creating}
        title="New project"
      >
        <Field label="Name" required><Input maxLength={NAME_CHARS} onChange={(event) => setName(event.target.value)} value={name} /></Field>
        <Field label="Goal"><Textarea onChange={(event) => setGoal(event.target.value)} placeholder="What is this project for?" value={goal} /></Field>
        <Field label="Owner">{(control) => <Dropdown id={control.id} onValueChange={(value) => setOwner(value === "__none__" ? "" : value)} options={[{ label: "No owner", value: "__none__" }, ...members.map((member) => ({ label: member.user.display_name, value: member.user.id }))]} value={owner || "__none__"} />}</Field>
        <Field label="Target date"><Input onChange={(event) => setTargetDate(event.target.value)} type="date" value={targetDate} /></Field>
      </Dialog>
    </div>
  );
}
