import { type FormEvent, useEffect } from "react";
import { PencilSimple as Pencil, Gear as Settings, Trash, Warning } from "@phosphor-icons/react";
import { deleteSharedWorkspace, getSharedWorkspaceMetrics, updateSharedWorkspace } from "../../lib/sharedApi";
import { Button } from "../../components/ui/button";
import { PanelHeading } from "../../components/ui/panel-heading";
import { useConfirm } from "../../components/ui/confirm-dialog";
import { EmptyState } from "../../components/ui/empty-state";
import { Field } from "../../components/ui/field";
import { Input } from "../../components/ui/input";
import { AiSettingsGroup } from "../../components/AiSettingsGroup";
import { AiPolicySettings } from "../../components/AiPolicySettings";
import { WorkspaceCairnPanel } from "./WorkspaceCairnPanel";
import { ConnectorSettings } from "../../components/ConnectorsPanel";
import { OutboundWebhooksPanel } from "../settings/OutboundWebhooksPanel";
import { ChatDestinationsPanel } from "../settings/ChatDestinationsPanel";
import { ImportPanel } from "../settings/ImportPanel";
import { AiUsagePanel } from "../settings/AiUsagePanel";
import { PublicationsPanel } from "../settings/PublicationsPanel";
import { WorkspaceExportSettings } from "../../components/WorkspaceExportSettings";
import { SearchFeedbackPanel } from "../../components/SearchFeedbackPanel";
import { WorkspaceTrashSettings } from "../../components/WorkspaceTrashSettings";
import { WorkspaceCustomization } from "../../components/WorkspaceCustomization";
import { TemplateSettings } from "../../components/TemplateSettings";
import { RepositorySettings } from "../lazy";
import { INDEX_POLL_ATTEMPTS, INDEX_POLL_INTERVAL_MS } from "../constants";
import { apiMessage } from "../format";
import { useUnsavedChanges } from "../../lib/unsavedChanges";
import { parseRoute } from "../router";
import { useMetrics } from "./data";
import { type WorkspacePage, sectionState } from "./page";
import { ICON_SIZE } from "../../components/ui/icon";
import { showToast } from "../../components/ui/toast";

export function SettingsSection({ page }: { page: WorkspacePage }) {
  const { accessToken, workspace, workspaceId, canManageMembers, canManageWorkspace, isLive, isSubmitting, setIsSubmitting, setError, load, onWorkspaceUpdated, onWorkspaceDeleted } = page;
  const isSettingsView = page.section === "settings";
  const useS = sectionState(page.store, "settings");
  const confirm = useConfirm();
  const [workspaceName, setWorkspaceName] = useS("workspaceName", workspace.workspace.name);
  const [workspaceMetrics, setWorkspaceMetrics] = useMetrics(accessToken, workspaceId);
  const embeddedChunks = workspaceMetrics?.embedded_chunk_count ?? null;
  const totalChunks = workspaceMetrics?.chunk_count ?? 0;
  const embeddingPending = embeddedChunks !== null && embeddedChunks < totalChunks;
  const embeddingStatus = embeddedChunks === null
    ? null
    : totalChunks === 0
      ? "No indexed passages yet. They are embedded as soon as files are indexed."
      : embeddingPending
        ? `${embeddedChunks.toLocaleString()} of ${totalChunks.toLocaleString()} passages embedded so far…`
        : `All ${totalChunks.toLocaleString()} indexed passages are searchable by meaning.`;
  // Embedding runs in the background on the server; keep the settings
  // progress current while it does, and stop after a while if it stalls.
  // Embedding job events refresh it while the live stream is open.
  useEffect(() => {
    if (!isSettingsView || !embeddingPending || isLive) return;
    let attempts = 0;
    const timer = window.setInterval(async () => {
      attempts += 1;
      try { setWorkspaceMetrics(await getSharedWorkspaceMetrics(accessToken, workspace.workspace.id)); } catch { /* try again */ }
      if (attempts >= INDEX_POLL_ATTEMPTS) window.clearInterval(timer);
    }, INDEX_POLL_INTERVAL_MS);
    return () => window.clearInterval(timer);
  }, [accessToken, embeddingPending, isLive, isSettingsView, workspace.workspace.id]);

  useEffect(() => { setWorkspaceName(workspace.workspace.name); }, [workspace.workspace.name]);
  // The draft stays while the person moves between sections of this workspace.
  useUnsavedChanges(canManageWorkspace && workspaceName !== workspace.workspace.name, {
    keepsOn: (to) => { const route = parseRoute(to.split("?")[0]); return route.name === "workspace" && route.workspaceId === workspaceId; },
    subject: "the new workspace name",
  });

  async function renameWorkspace(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setIsSubmitting(true); setError(null);
    try {
      const updated = await updateSharedWorkspace(accessToken, workspace.workspace.id, workspaceName);
      onWorkspaceUpdated(updated);
      showToast("success", "Workspace renamed.");
    } catch (requestError) { setError(apiMessage(requestError)); } finally { setIsSubmitting(false); }
  }

  async function removeWorkspace() {
    if (!(await confirm({ action: "Delete workspace", danger: true, description: "This permanently removes all shared evidence and memory in this workspace.", title: `Delete ${workspace.workspace.name}?` }))) return;
    setIsSubmitting(true); setError(null);
    try {
      await deleteSharedWorkspace(accessToken, workspace.workspace.id);
      onWorkspaceDeleted(workspace.workspace.id);
      showToast("success", "Workspace deleted.");
    } catch (requestError) { setError(apiMessage(requestError)); } finally { setIsSubmitting(false); }
  }

  return (
          <section className="shared-settings-section">
            {canManageMembers ? <>
              <WorkspaceCustomization accessToken={accessToken} onSaved={onWorkspaceUpdated} workspace={workspace.workspace}>
                <TemplateSettings accessToken={accessToken} embedded key={`template-${workspace.workspace.id}`} workspaceId={workspace.workspace.id} />
              </WorkspaceCustomization>
              <AiSettingsGroup>
                <WorkspaceCairnPanel accessToken={accessToken} embeddingStatus={embeddingStatus} key={`cairn-${workspace.workspace.id}`} workspaceId={workspace.workspace.id} />
                <AiPolicySettings accessToken={accessToken} key={`ai-policy-${workspace.workspace.id}`} onSaved={() => void load()} workspaceId={workspace.workspace.id} />
                <AiUsagePanel accessToken={accessToken} key={`ai-usage-${workspace.workspace.id}`} workspaceId={workspace.workspace.id} />
              </AiSettingsGroup>
              <RepositorySettings accessToken={accessToken} key={`repositories-${workspace.workspace.id}`} onChanged={() => void load()} workspaceId={workspace.workspace.id} />
              <ConnectorSettings accessToken={accessToken} key={`connectors-${workspace.workspace.id}`} onChanged={() => void load()} workspaceId={workspace.workspace.id} />
              <OutboundWebhooksPanel accessToken={accessToken} key={`outbound-${workspace.workspace.id}`} workspaceId={workspace.workspace.id} />
              <ChatDestinationsPanel accessToken={accessToken} key={`chat-${workspace.workspace.id}`} workspaceId={workspace.workspace.id} />
              <PublicationsPanel accessToken={accessToken} key={`publications-${workspace.workspace.id}`} workspaceId={workspace.workspace.id} />
              <ImportPanel accessToken={accessToken} key={`import-${workspace.workspace.id}`} workspaceId={workspace.workspace.id} />
              <WorkspaceExportSettings accessToken={accessToken} key={`export-${workspace.workspace.id}`} workspaceId={workspace.workspace.id} />
              <SearchFeedbackPanel accessToken={accessToken} canAnswer={canManageMembers} key={`feedback-${workspace.workspace.id}`} workspaceId={workspace.workspace.id} />
              <WorkspaceTrashSettings accessToken={accessToken} canPurge={canManageWorkspace} key={`trash-${workspace.workspace.id}`} onRestored={() => void load()} workspaceId={workspace.workspace.id} />
              {canManageWorkspace ? <section className="shared-settings-panel shared-danger-zone">
                <PanelHeading icon={Warning} iconSize={28} iconWeight="fill" title="Danger zone" />
                <p className="shared-muted-copy">Only the owner sees this. These actions change the workspace for everyone in it.</p>
                <div className="shared-settings-group">
                  <h3 className="shared-part-title">Name</h3>
                  <form className="shared-workspace-rename" onSubmit={renameWorkspace}><Field label="Workspace name" required><Input onChange={(event) => setWorkspaceName(event.target.value)} value={workspaceName} /></Field><Button busy={isSubmitting} type="submit" variant="secondary"><Pencil size={ICON_SIZE.md} /> Rename</Button></form>
                </div>
                <div className="shared-settings-group shared-settings-part">
                  <h3 className="shared-part-title">Delete workspace</h3>
                  <p className="shared-muted-copy">Deletion removes its shared evidence, memory, and memberships. It cannot be undone.</p>
                  <Button className="shared-danger-action" disabled={isSubmitting} onClick={() => void removeWorkspace()} variant="secondary"><Trash size={ICON_SIZE.md} /> Delete workspace</Button>
                </div>
              </section> : null}
            </> : <EmptyState description="Only workspace administrators and the owner can open settings. Your current role can still browse shared evidence, memory, and tasks." icon={<Settings size={25} />} title="Administrative access required" />}
          </section>
  );
}
