import { type FormEvent, useState } from "react";
import { Archive, ArrowCounterClockwise, Broom, DownloadSimple as Download, PencilSimple as Pencil, Trash, UserSwitch, Warning } from "@phosphor-icons/react";
import { cleanUpSharedWorkspace, deleteSharedWorkspace, downloadSharedWorkspaceArchive, setSharedWorkspaceArchived, transferSharedWorkspaceOwnership, updateSharedWorkspace } from "../../lib/sharedApi";
import { TypeToConfirmDialog, workspacePhrase } from "../../components/TypeToConfirmDialog";
import { Button } from "../../components/ui/button";
import { Dropdown } from "../../components/ui/dropdown";
import { Field } from "../../components/ui/field";
import { ICON_SIZE } from "../../components/ui/icon";
import { Input } from "../../components/ui/input";
import { PanelHeading } from "../../components/ui/panel-heading";
import { showToast } from "../../components/ui/toast";
import { saveBlob } from "../../lib/saveBlob";
import { useUnsavedChanges } from "../../lib/unsavedChanges";
import { apiMessage } from "../format";
import { parseRoute } from "../router";
import { archivedAt } from "../workspaceArchive";
import { useMembers } from "./data";
import { type WorkspacePage, sectionState } from "./page";

/** Settings › Danger zone, for the owner only: the name of the workspace, who owns it and whether it exists. */
export function DangerZone({ page }: { page: WorkspacePage }) {
  const { accessToken, workspace, workspaceId, organizationName, session, isSubmitting, setIsSubmitting, setError, onWorkspaceUpdated, onWorkspaceDeleted, load } = page;
  const useS = sectionState(page.store, "settings");
  const [workspaceName, setWorkspaceName] = useS("workspaceName", workspace.workspace.name);
  const [savedName, setSavedName] = useState(workspace.workspace.name);
  if (savedName !== workspace.workspace.name) { setSavedName(workspace.workspace.name); setWorkspaceName(workspace.workspace.name); }
  const [asking, setAsking] = useState<"archive" | "cleanup" | "transfer" | "delete" | null>(null);
  const [newOwner, setNewOwner] = useState("");
  const [members] = useMembers(accessToken, workspaceId, true);
  const candidates = members.filter((member) => member.role !== "owner" && member.user.id !== session.user.id);
  const chosen = candidates.find((member) => member.user.id === newOwner);
  const phrase = workspacePhrase(organizationName, workspace.workspace.name);
  const archived = archivedAt(workspace.workspace) !== null;

  // The draft stays while the person moves between sections of this workspace.
  useUnsavedChanges(workspaceName !== workspace.workspace.name, {
    keepsOn: (to) => { const route = parseRoute(to.split("?")[0]); return route.name === "workspace" && route.workspaceId === workspaceId; },
    subject: "the new workspace name",
  });

  async function run(work: () => Promise<void>) {
    setIsSubmitting(true); setError(null);
    try { await work(); setAsking(null); } catch (requestError) { setError(apiMessage(requestError)); } finally { setIsSubmitting(false); }
  }

  function rename(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    void run(async () => {
      onWorkspaceUpdated(await updateSharedWorkspace(accessToken, workspaceId, workspaceName));
      showToast("success", "Workspace renamed.");
    });
  }

  const setArchived = (next: boolean) => run(async () => {
    const saved = await setSharedWorkspaceArchived(accessToken, workspaceId, next);
    onWorkspaceUpdated({ ...workspace.workspace, settings: { ...(workspace.workspace.settings as object), archived_at: saved.archived_at } });
    // What the person may do here changed with it.
    await load();
    showToast("success", next ? "Workspace archived." : "Workspace restored.");
  });

  const [isExporting, setIsExporting] = useState(false);
  async function exportFirst() {
    setIsExporting(true);
    try {
      const { blob, filename } = await downloadSharedWorkspaceArchive(accessToken, workspaceId);
      if (await saveBlob(blob, filename)) showToast("success", "The workspace archive was downloaded.");
    } catch (requestError) { showToast("error", apiMessage(requestError, "The workspace could not be exported.")); } finally { setIsExporting(false); }
  }

  const cleanUp = () => run(async () => {
    await cleanUpSharedWorkspace(accessToken, workspaceId, workspace.workspace.name);
    await load();
    showToast("success", "Workspace cleaned up.");
  });

  const transfer = () => run(async () => {
    if (!chosen) return;
    await transferSharedWorkspaceOwnership(accessToken, workspaceId, chosen.user.id);
    showToast("success", `${chosen.user.display_name} is now the owner.`);
    // Roles changed here and in the workspace list.
    window.location.reload();
  });

  const remove = () => run(async () => {
    await deleteSharedWorkspace(accessToken, workspaceId);
    onWorkspaceDeleted(workspaceId);
    showToast("success", "Workspace deleted.");
  });

  return (
    <section className="shared-settings-panel shared-danger-zone">
      <PanelHeading icon={Warning} iconSize={28} iconWeight="fill" title="Danger zone" />
      <p className="shared-muted-copy">Only the owner sees this. These actions change the workspace for everyone in it.</p>
      <div className="shared-danger-list">
        <div className="shared-danger-row">
          <div><h3 className="shared-part-title">Rename workspace</h3><p className="shared-muted-copy">The name everyone sees, and the one you type to confirm the actions below.</p></div>
          <form className="shared-workspace-rename" onSubmit={rename}><Field label="Workspace name" required><Input onChange={(event) => setWorkspaceName(event.target.value)} value={workspaceName} /></Field><Button busy={isSubmitting} type="submit" variant="secondary"><Pencil size={ICON_SIZE.md} /> Rename</Button></form>
        </div>
        <div className="shared-danger-row">
          <div><h3 className="shared-part-title">Archive workspace</h3><p className="shared-muted-copy">{archived ? "This workspace is archived: everyone can read it, nobody can change it, and its routines and syncs are stopped." : "Keeps everything and makes the workspace read-only. Routines, reminders and syncs stop until it is restored."}</p></div>
          {archived
            ? <Button className="shared-danger-action" disabled={isSubmitting} onClick={() => void setArchived(false)} variant="secondary"><ArrowCounterClockwise size={ICON_SIZE.md} /> Restore workspace</Button>
            : <Button className="shared-danger-action" disabled={isSubmitting} onClick={() => setAsking("archive")} variant="secondary"><Archive size={ICON_SIZE.md} /> Archive workspace</Button>}
        </div>
        <div className="shared-danger-row">
          <div><h3 className="shared-part-title">Full cleanup</h3><p className="shared-muted-copy">Removes everything stored here and keeps the empty workspace with its members and settings.</p></div>
          <Button className="shared-danger-action" disabled={isSubmitting} onClick={() => setAsking("cleanup")} variant="secondary"><Broom size={ICON_SIZE.md} /> Clean up workspace</Button>
        </div>
        <div className="shared-danger-row">
          <div><h3 className="shared-part-title">Transfer ownership</h3><p className="shared-muted-copy">Hand the workspace to one of its members. You stay on as an administrator.</p></div>
          <Button className="shared-danger-action" disabled={isSubmitting} onClick={() => { setNewOwner(""); setAsking("transfer"); }} variant="secondary"><UserSwitch size={ICON_SIZE.md} /> Transfer ownership</Button>
        </div>
        <div className="shared-danger-row">
          <div><h3 className="shared-part-title">Delete workspace</h3><p className="shared-muted-copy">Deletion removes its shared evidence, memory, and memberships. There is no going back.</p></div>
          <Button className="shared-danger-action" disabled={isSubmitting} onClick={() => setAsking("delete")} variant="secondary"><Trash size={ICON_SIZE.md} /> Delete workspace</Button>
        </div>
      </div>
      <TypeToConfirmDialog action="Archive workspace" busy={isSubmitting} description="Everyone keeps read access. Nobody can change anything, and routines, reminders and syncs stop." onClose={() => setAsking(null)} onConfirm={() => void setArchived(true)} open={asking === "archive"} phrase={phrase} title={`Archive ${workspace.workspace.name}?`} warning="Only the owner can undo this, from this page." />
      <TypeToConfirmDialog action="Clean up workspace" busy={isSubmitting} description="Files, folders, repository and tracker links, memory cards, tasks, projects, chats, published pages and trash are removed for good. Members, settings and the activity history stay." onClose={() => setAsking(null)} onConfirm={() => void cleanUp()} open={asking === "cleanup"} phrase={phrase} title={`Clean up ${workspace.workspace.name}?`}>
        <p className="shared-muted-copy">Export first to keep a copy. The archive holds files, memory cards, tasks and comments, not chats.</p>
        <div><Button busy={isExporting} onClick={() => void exportFirst()} type="button" variant="secondary"><Download size={ICON_SIZE.md} /> {isExporting ? "Preparing the archive…" : "Download archive"}</Button></div>
      </TypeToConfirmDialog>
      <TypeToConfirmDialog action="Hand over" busy={isSubmitting} description="The new owner has the final say over this workspace. You cannot take it back yourself." onClose={() => setAsking(null)} onConfirm={() => void transfer()} open={asking === "transfer"} phrase={phrase} ready={Boolean(chosen)} title="Transfer ownership?">
        {candidates.length
          ? <Field label="New owner">{(control) => <Dropdown id={control.id} onValueChange={setNewOwner} options={candidates.map((member) => ({ label: `${member.user.display_name} · ${member.user.email ?? member.role}`, value: member.user.id }))} placeholder="Choose a member" value={newOwner} />}</Field>
          : <p className="shared-muted-copy">This workspace has no other member yet. Add one on the People page first.</p>}
      </TypeToConfirmDialog>
      <TypeToConfirmDialog action="Delete workspace" busy={isSubmitting} description="This permanently removes all shared evidence and memory in this workspace." onClose={() => setAsking(null)} onConfirm={() => void remove()} open={asking === "delete"} phrase={phrase} title={`Delete ${workspace.workspace.name}?`} />
    </section>
  );
}
