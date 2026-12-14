import { useEffect } from "react";
import { Gear as Settings } from "@phosphor-icons/react";
import { getSharedWorkspaceMetrics } from "../../lib/sharedApi";
import { EmptyState } from "../../components/ui/empty-state";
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
import { useMetrics } from "./data";
import { type WorkspacePage } from "./page";
import { SectionedSettings, type SettingsSection as SectionOfSettings } from "../../components/blocks";
import { DangerZone } from "./DangerZone";

export function SettingsSection({ page }: { page: WorkspacePage }) {
  const { accessToken, workspace, workspaceId, canManageMembers, canManageWorkspace, isLive, load, onWorkspaceUpdated } = page;
  const isSettingsView = page.section === "settings";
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

  if (!canManageMembers) return <section className="shared-settings-section"><EmptyState description="Only administrators and the owner can open settings." icon={<Settings size={25} />} title="Administrative access required" /></section>;
  // Every panel is in one section; each keeps its own loading, saving and permission check.
  const sections: SectionOfSettings[] = [
    { key: "general", label: "General", content: <>
      <WorkspaceCustomization accessToken={accessToken} onSaved={onWorkspaceUpdated} workspace={workspace.workspace}>
        <TemplateSettings accessToken={accessToken} embedded key={`template-${workspace.workspace.id}`} workspaceId={workspace.workspace.id} />
      </WorkspaceCustomization>
      <SearchFeedbackPanel accessToken={accessToken} canAnswer={canManageMembers} key={`feedback-${workspace.workspace.id}`} workspaceId={workspace.workspace.id} />
    </> },
    { key: "ai", label: "AI and CAIRN", content: <AiSettingsGroup>
      <WorkspaceCairnPanel accessToken={accessToken} embeddingStatus={embeddingStatus} key={`cairn-${workspace.workspace.id}`} organization={page.organizationName ? { id: workspace.organization_id, name: page.organizationName } : undefined} workspaceId={workspace.workspace.id} />
      <AiPolicySettings accessToken={accessToken} key={`ai-policy-${workspace.workspace.id}`} onSaved={() => void load()} workspaceId={workspace.workspace.id} />
      <AiUsagePanel accessToken={accessToken} key={`ai-usage-${workspace.workspace.id}`} workspaceId={workspace.workspace.id} />
    </AiSettingsGroup> },
    { key: "connections", label: "Connections", content: <>
      <RepositorySettings accessToken={accessToken} key={`repositories-${workspace.workspace.id}`} onChanged={() => void load()} workspaceId={workspace.workspace.id} />
      <ConnectorSettings accessToken={accessToken} key={`connectors-${workspace.workspace.id}`} onChanged={() => void load()} workspaceId={workspace.workspace.id} />
      <OutboundWebhooksPanel accessToken={accessToken} key={`outbound-${workspace.workspace.id}`} workspaceId={workspace.workspace.id} />
      <ChatDestinationsPanel accessToken={accessToken} key={`chat-${workspace.workspace.id}`} workspaceId={workspace.workspace.id} />
      <PublicationsPanel accessToken={accessToken} key={`publications-${workspace.workspace.id}`} workspaceId={workspace.workspace.id} />
    </> },
    { key: "data", label: "Data", content: <>
      <ImportPanel accessToken={accessToken} key={`import-${workspace.workspace.id}`} workspaceId={workspace.workspace.id} />
      <WorkspaceExportSettings accessToken={accessToken} key={`export-${workspace.workspace.id}`} workspaceId={workspace.workspace.id} />
      <WorkspaceTrashSettings accessToken={accessToken} canPurge={canManageWorkspace} key={`trash-${workspace.workspace.id}`} onRestored={() => void load()} workspaceId={workspace.workspace.id} />
    </> },
    ...(canManageWorkspace ? [{ key: "danger", label: "Danger zone", content: <DangerZone key={`danger-${workspace.workspace.id}`} page={page} /> }] : []),
  ];
  return <section className="shared-settings-section"><SectionedSettings label="Settings sections" sections={sections} /></section>;
}
