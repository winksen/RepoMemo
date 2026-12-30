import { type FormEvent, useEffect, useState } from "react";
import { PanelHeading } from "../components/ui/panel-heading";
import { PropertyList } from "../components/ui/property-list";
import { Button } from "../components/ui/button";
import { Dropdown } from "../components/ui/dropdown";
import { EmptyState } from "../components/ui/empty-state";
import { Field } from "../components/ui/field";
import { Input } from "../components/ui/input";
import { SkeletonDocument, SkeletonList } from "../components/ui/skeleton";
import { Tabs, useAddressTab } from "../components/blocks";
import { FlagIcon as Flag } from "@phosphor-icons/react";
import { Textarea } from "../components/ui/textarea";
import { showToast } from "../components/ui/toast";
import { invalidateKeys, workspaceKeys } from "../lib/queryClient";
import { archiveSharedProject, getSharedProject, restoreSharedProject, updateSharedProject, type Project } from "../lib/sharedApi";
import { undoFailure } from "../lib/undo";
import { useServerState } from "../lib/useServerState";
import type { Organization, SharedSession, SharedWorkspace } from "../types";
import { apiMessage } from "./format";
import { ProjectBrief } from "./ProjectBrief";
import { ProjectMilestones } from "./ProjectMilestones";
import { ProjectUpdates } from "./ProjectUpdates";
import { SharedRecordLayout } from "./MemoryCardDetail";
import { projectProgress, projectStatusLabel } from "./workspace/ProjectsSection";
import { useMembers } from "./workspace/data";
import { NAME_CHARS } from "../lib/limits";

const NO_OWNER = "__none__";
const STATUSES = [{ label: "Active", value: "active" }, { label: "On hold", value: "on_hold" }, { label: "Done", value: "done" }];

/**
 * A project on its own page (V0.11.17): its goal, owner, status and target date, editable by anyone who can edit the workspace,
 * with Archive (and an Undo for it) and Restore. A date states an intent: it moves no task.
 */
const PROJECT_TABS = ["overview", "brief", "milestones", "updates"] as const;
const PROJECT_TAB_LABELS: Record<string, string> = { overview: "Overview", brief: "Brief", milestones: "Milestones", updates: "Updates" };

export function SharedProjectPage({ accessToken, apiAvailable, onBack, onOpenArtifact, onOpenMemoryCard, organization, organizations, projectId, session, signOut, workspace, workspaces }: {
  accessToken: string;
  apiAvailable: boolean | null;
  onBack: () => void;
  onOpenArtifact: (artifactId: string) => void;
  onOpenMemoryCard: (cardId: string) => void;
  organization?: Organization;
  organizations: Organization[];
  projectId: string;
  session: SharedSession;
  signOut: () => void;
  workspace: SharedWorkspace;
  workspaces: SharedWorkspace[];
}) {
  const [tab, chooseTab] = useAddressTab([...PROJECT_TABS]);
  const workspaceId = workspace.workspace.id;
  const canWrite = workspace.role !== "viewer";
  const key = workspaceKeys.project(workspaceId, projectId);
  const [project, , query] = useServerState<Project | null>({ key, fetch: () => getSharedProject(accessToken, projectId), initial: null });
  const [members] = useMembers(accessToken, workspaceId, canWrite);
  const [form, setForm] = useState<{ name: string; goal: string; status: string; owner: string; targetDate: string } | null>(null);
  const [busy, setBusy] = useState(false);
  useEffect(() => {
    if (project && form === null) setForm({ name: project.name, goal: project.goal, status: project.status === "archived" ? "active" : project.status, owner: project.owner?.id ?? "", targetDate: project.target_date ?? "" });
  }, [project, form]);
  const refresh = () => invalidateKeys([["workspace", workspaceId, "projects"]]);

  async function save(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!form || !project) return;
    setBusy(true);
    try {
      await updateSharedProject(accessToken, project.id, { name: form.name.trim(), goal: form.goal.trim(), status: form.status as "active" | "on_hold" | "done", ownerUserId: form.owner, targetDate: form.targetDate });
      setForm(null);
      await refresh();
      showToast("success", "Saved.");
    } catch (error) {
      showToast("error", apiMessage(error, "The project could not be saved."));
    } finally { setBusy(false); }
  }

  async function archive() {
    if (!project) return;
    setBusy(true);
    try {
      const archived = await archiveSharedProject(accessToken, project.id);
      await refresh();
      setForm(null);
      showToast("success", `Project “${archived.name}” archived. Its tasks and history are kept.`, {
        label: "Undo",
        run: async () => {
          try { await restoreSharedProject(accessToken, archived.id); await refresh(); showToast("success", `Project “${archived.name}” is back.`); } catch (error) { showToast("error", undoFailure(error)); }
        },
      });
    } catch (error) {
      showToast("error", apiMessage(error, "The project could not be archived."));
    } finally { setBusy(false); }
  }

  async function restore() {
    if (!project) return;
    setBusy(true);
    try { await restoreSharedProject(accessToken, project.id); setForm(null); await refresh(); showToast("success", "Project restored."); } catch (error) { showToast("error", apiMessage(error, "The project could not be restored.")); } finally { setBusy(false); }
  }

  const archived = Boolean(project?.archived_at) || project?.status === "archived";
  return (
    <SharedRecordLayout accessToken={accessToken} activeSection="projects" apiAvailable={apiAvailable} organization={organization} organizations={organizations} session={session} signOut={signOut} subtitle={project ? `${projectStatusLabel(project)} · ${projectProgress(project)}` : "Loading the project…"} title={project?.name ?? "Project"} workspace={workspace} workspaces={workspaces} aside={<>
        {/* The project's state beside every tab (V0.11.380). */}
        {project ? <section className="shared-record-panel"><PanelHeading icon={Flag} level={3} title="Properties" /><PropertyList items={[
          { label: "Status", value: projectStatusLabel(project) },
          { label: "Owner", value: project.owner?.display_name ?? "No owner" },
          { label: "Target date", value: project.target_date ?? "None" },
          { label: "Tasks", value: projectProgress(project) },
          { label: "Health", value: project.health ? project.health.replace(/_/g, " ") : "No update yet" },
        ]} /></section> : !query.error ? <SkeletonList label="Loading the project" rows={5} /> : null}
      </>}>
      {!project && query.error ? <EmptyState action={<Button onClick={onBack} type="button" variant="secondary">Back to the projects</Button>} description={apiMessage(query.error)} title="The project could not be opened" /> : null}
      {!project && !query.error ? <SkeletonDocument label="Loading the project text" /> : null}
      {project && archived ? <section className="shared-record-panel" role="status"><h2>Archived</h2><p className="shared-muted-copy">This project is archived: it is out of the list, and its tasks and history are kept.</p>{canWrite ? <Button busy={busy} onClick={() => void restore()} type="button" variant="main">Restore the project</Button> : null}</section> : null}
      {/* Overview, Brief, Milestones and Updates as tabs, the open one in the address (V0.11.380). */}
      {project ? <Tabs active={tab} className="is-sub" items={PROJECT_TABS.map((key) => ({ key, label: PROJECT_TAB_LABELS[key], name: PROJECT_TAB_LABELS[key] }))} label="Project sections" onSelect={chooseTab} /> : null}
      {tab === "overview" ? <>
      {project && form ? (
        <section className="shared-record-panel">
          <h2>Project</h2>
          {canWrite && !archived ? (
            <form className="shared-record-edit-form" onSubmit={(event) => void save(event)}>
              <Field label="Name" required><Input maxLength={NAME_CHARS} onChange={(event) => setForm({ ...form, name: event.target.value })} value={form.name} /></Field>
              <Field label="Goal"><Textarea onChange={(event) => setForm({ ...form, goal: event.target.value })} value={form.goal} /></Field>
              <div className="shared-task-create-fields">
                <Field label="Status">{(control) => <Dropdown id={control.id} onValueChange={(value) => setForm({ ...form, status: value })} options={STATUSES} value={form.status} />}</Field>
                <Field label="Owner">{(control) => <Dropdown id={control.id} onValueChange={(value) => setForm({ ...form, owner: value === NO_OWNER ? "" : value })} options={[{ label: "No owner", value: NO_OWNER }, ...members.map((member) => ({ label: member.user.display_name, value: member.user.id })), ...(project.owner && !members.some((member) => member.user.id === project.owner!.id) ? [{ label: project.owner.display_name, value: project.owner.id }] : [])]} value={form.owner || NO_OWNER} />}</Field>
                <Field label="Target date"><Input onChange={(event) => setForm({ ...form, targetDate: event.target.value })} type="date" value={form.targetDate} /></Field>
              </div>
              <p className="shared-muted-copy">The target date states an intent: it moves no task.</p>
              <div className="shared-detail-actions">
                <Button busy={busy} disabled={!form.name.trim()} type="submit" variant="main">Save project</Button>
                <Button disabled={busy} onClick={() => void archive()} type="button" variant="secondary">Archive</Button>
              </div>
            </form>
          ) : (
            <dl className="shared-task-facts">
              <dt>Goal</dt><dd>{project.goal || "None"}</dd>
              <dt>Owner</dt><dd>{project.owner?.display_name ?? "No owner"}</dd>
              <dt>Target date</dt><dd>{project.target_date ?? "None"}</dd>
              <dt>Tasks</dt><dd>{projectProgress(project)}</dd>
            </dl>
          )}
        </section>
      ) : null}
      </> : null}
      {tab === "brief" ? <>
      {project ? <ProjectBrief accessToken={accessToken} canWrite={canWrite && !archived} onOpenArtifact={onOpenArtifact} onOpenMemoryCard={onOpenMemoryCard} projectId={project.id} workspaceId={workspaceId} /> : null}
      </> : null}
      {tab === "milestones" ? <>
      {project ? <ProjectMilestones accessToken={accessToken} canWrite={canWrite && !archived} projectId={project.id} workspaceId={workspaceId} /> : null}
      </> : null}
      {tab === "updates" ? <>
      {project ? <ProjectUpdates accessToken={accessToken} canModerate={workspace.role === "owner" || workspace.role === "admin"} canWrite={canWrite && !archived} projectId={project.id} userId={session.user.id} workspaceId={workspaceId} /> : null}
      </> : null}
    </SharedRecordLayout>
  );
}
