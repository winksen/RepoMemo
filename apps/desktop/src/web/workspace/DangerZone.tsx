import { type FormEvent, useState } from "react";
import { Archive, ArrowCounterClockwise, PencilSimple as Pencil, Trash, UserSwitch, Warning } from "@phosphor-icons/react";
import { deleteSharedWorkspace, setSharedWorkspaceArchived, transferSharedWorkspaceOwnership, updateSharedWorkspace } from "../../lib/sharedApi";
import { TypeToConfirmDialog, workspacePhrase } from "../../components/TypeToConfirmDialog";
import { Button } from "../../components/ui/button";
import { Dropdown } from "../../components/ui/dropdown";
import { Field } from "../../components/ui/field";
import { ICON_SIZE } from "../../components/ui/icon";
import { Input } from "../../components/ui/input";
import { PanelHeading } from "../../components/ui/panel-heading";
import { showToast } from "../../components/ui/toast";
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
  const [asking, setAsking] = useState<"archive" | "transfer" | "delete" | null>(null);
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
      <div className="shared-settings-group">
        <h3 className="shared-part-title">Name</h3>
        <form className="shared-workspace-rename" onSubmit={rename}><Field label="Workspace name" required><Input onChange={(event) => setWorkspaceName(event.target.value)} value={workspaceName} /></Field><Button busy={isSubmitting} type="submit" variant="secondary"><Pencil size={ICON_SIZE.md} /> Rename</Button></form>
      </div>
      <div className="shared-settings-group shared-settings-part">
        <h3 className="shared-part-title">Archive</h3>
        <p className="shared-muted-copy">{archived ? "This workspace is archived: everyone can read it, nobody can change it, and its routines and syncs are stopped." : "Keeps everything and makes the workspace read-only. Routines, reminders and syncs stop until it is restored."}</p>
        {archived
          ? <Button className="shared-danger-action" disabled={isSubmitting} onClick={() => void setArchived(false)} variant="secondary"><ArrowCounterClockwise size={ICON_SIZE.md} /> Restore workspace</Button>
          : <Button className="shared-danger-action" disabled={isSubmitting} onClick={() => setAsking("archive")} variant="secondary"><Archive size={ICON_SIZE.md} /> Archive workspace</Button>}
      </div>
      <div className="shared-settings-group shared-settings-part">
        <h3 className="shared-part-title">Transfer ownership</h3>
        <p className="shared-muted-copy">Hand the workspace to one of its members. You stay on as an administrator.</p>
        <Button className="shared-danger-action" disabled={isSubmitting} onClick={() => { setNewOwner(""); setAsking("transfer"); }} variant="secondary"><UserSwitch size={ICON_SIZE.md} /> Transfer ownership</Button>
      </div>
      <div className="shared-settings-group shared-settings-part">
        <h3 className="shared-part-title">Delete workspace</h3>
        <p className="shared-muted-copy">Deletion removes its shared evidence, memory, and memberships.</p>
        <Button className="shared-danger-action" disabled={isSubmitting} onClick={() => setAsking("delete")} variant="secondary"><Trash size={ICON_SIZE.md} /> Delete workspace</Button>
      </div>
      <TypeToConfirmDialog action="Archive workspace" busy={isSubmitting} description="Everyone keeps read access. Nobody can change anything, and routines, reminders and syncs stop." onClose={() => setAsking(null)} onConfirm={() => void setArchived(true)} open={asking === "archive"} phrase={phrase} title={`Archive ${workspace.workspace.name}?`} warning="Only the owner can undo this, from this page." />
      <TypeToConfirmDialog action="Hand over" busy={isSubmitting} description="The new owner has the final say over this workspace. You cannot take it back yourself." onClose={() => setAsking(null)} onConfirm={() => void transfer()} open={asking === "transfer"} phrase={phrase} ready={Boolean(chosen)} title="Transfer ownership?">
        {candidates.length
          ? <Field label="New owner">{(control) => <Dropdown id={control.id} onValueChange={setNewOwner} options={candidates.map((member) => ({ label: `${member.user.display_name} · ${member.user.email ?? member.role}`, value: member.user.id }))} placeholder="Choose a member" value={newOwner} />}</Field>
          : <p className="shared-muted-copy">This workspace has no other member yet. Add one on the People page first.</p>}
      </TypeToConfirmDialog>
      <TypeToConfirmDialog action="Delete workspace" busy={isSubmitting} description="This permanently removes all shared evidence and memory in this workspace." onClose={() => setAsking(null)} onConfirm={() => void remove()} open={asking === "delete"} phrase={phrase} title={`Delete ${workspace.workspace.name}?`} />
    </section>
  );
}
