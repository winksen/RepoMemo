import { useEffect, type ReactNode } from "react";
import { GearIcon as Settings } from "@phosphor-icons/react";
import { getSharedWorkspaceMetrics } from "../../lib/sharedApi";
import { EmptyState } from "../../components/ui/empty-state";
import { AiSettingsGroup } from "../../components/AiSettingsGroup";
import { ScanLanguagesSettings } from "../../components/ScanLanguagesSettings";
import { EmbeddingProgressSettings } from "../../components/EmbeddingProgressSettings";
import { IndexExclusionSettings } from "../../components/IndexExclusionSettings";
import { SearchLanguageSettings } from "../../components/SearchLanguageSettings";
import { AiPolicySettings } from "../../components/AiPolicySettings";
import { WorkspaceCairnPanel } from "./WorkspaceCairnPanel";
import { ConnectorSettings } from "../../components/ConnectorsPanel";
import { OutboundWebhooksPanel } from "../settings/OutboundWebhooksPanel";
import { ChatDestinationsPanel } from "../settings/ChatDestinationsPanel";
import { ImportPanel } from "../settings/ImportPanel";
import { PublicationsPanel } from "../settings/PublicationsPanel";
import { WorkspaceImport } from "../../components/WorkspaceImport";
import { WorkspaceExportSettings } from "../../components/WorkspaceExportSettings";
import { WorkspaceTrashSettings } from "../../components/WorkspaceTrashSettings";
import { WorkspaceCustomization } from "../../components/WorkspaceCustomization";
import { TemplateSettings } from "../../components/TemplateSettings";
import { RepositorySettings } from "../lazy";
import { INDEX_POLL_ATTEMPTS, INDEX_POLL_INTERVAL_MS } from "../constants";
import { useMetrics } from "./data";
import { type WorkspacePage } from "./page";
import { SectionedSettings, type SettingsSection as SectionOfSettings } from "../../components/blocks";
import { DangerZone } from "./DangerZone";
import { formatNumber } from "../../lib/locale";
import { ChatCircleIcon as ChatIcon, DownloadSimpleIcon as ImportIcon, EyeSlashIcon as ExclusionIcon, GitBranchIcon as RepositoryIcon, GlobeIcon as PublicationIcon, MagnifyingGlassIcon as MeaningIcon, PaletteIcon as LookIcon, PlugsIcon as ConnectorIcon, ScanIcon, ShieldCheckIcon as PolicyIcon, SquaresFourIcon as TemplateIcon, TranslateIcon as LanguageIcon, TrashIcon, UploadSimpleIcon as ExportIcon, WarningIcon as DangerIcon, WebhooksLogoIcon as WebhookIcon } from "@phosphor-icons/react";
import { CairnIcon } from "../../components/CairnIcon";
import { ICON_SIZE } from "../../components/ui/icon";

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
        ? `${formatNumber(embeddedChunks)} of ${formatNumber(totalChunks)} passages embedded so far…`
        : `All ${formatNumber(totalChunks)} indexed passages are searchable by meaning.`;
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
  // One subject per section, in one flat list parted by group; each panel keeps its own loading, saving and permission check.
  const ai = (content: ReactNode) => <AiSettingsGroup>{content}</AiSettingsGroup>;
  const sections: SectionOfSettings[] = [
    { key: "general", group: "general", icon: <LookIcon size={ICON_SIZE.md} />, label: "General", content: <WorkspaceCustomization accessToken={accessToken} onSaved={onWorkspaceUpdated} workspace={workspace.workspace} /> },
    // The template has a screen of its own (V0.11.351), apart from the name, description, icon and colour.
    { key: "template", group: "general", icon: <TemplateIcon size={ICON_SIZE.md} />, label: "Template", content: <TemplateSettings accessToken={accessToken} key={`template-${workspace.workspace.id}`} workspaceId={workspace.workspace.id} /> },
    { key: "cairn", group: "ai", icon: <CairnIcon size={ICON_SIZE.md} />, label: "CAIRN and models", content: ai(<WorkspaceCairnPanel accessToken={accessToken} embeddingStatus={embeddingStatus} key={`cairn-${workspace.workspace.id}`} organization={page.organizationName ? { id: workspace.organization_id, name: page.organizationName } : undefined} workspaceId={workspace.workspace.id} />) },
    { key: "policy", group: "ai", icon: <PolicyIcon size={ICON_SIZE.md} />, label: "AI policy", content: ai(<AiPolicySettings accessToken={accessToken} key={`ai-policy-${workspace.workspace.id}`} onSaved={() => void load()} workspaceId={workspace.workspace.id} />) },
    { key: "repositories", group: "connections", icon: <RepositoryIcon size={ICON_SIZE.md} />, label: "Repositories", content: <RepositorySettings accessToken={accessToken} key={`repositories-${workspace.workspace.id}`} onChanged={() => void load()} workspaceId={workspace.workspace.id} /> },
    { key: "connectors", group: "connections", icon: <ConnectorIcon size={ICON_SIZE.md} />, label: "Connectors", content: <ConnectorSettings accessToken={accessToken} key={`connectors-${workspace.workspace.id}`} onChanged={() => void load()} workspaceId={workspace.workspace.id} /> },
    { key: "webhooks", group: "connections", icon: <WebhookIcon size={ICON_SIZE.md} />, label: "Webhooks", content: <OutboundWebhooksPanel accessToken={accessToken} key={`outbound-${workspace.workspace.id}`} workspaceId={workspace.workspace.id} /> },
    { key: "chat", group: "connections", icon: <ChatIcon size={ICON_SIZE.md} />, label: "Chat", content: <ChatDestinationsPanel accessToken={accessToken} key={`chat-${workspace.workspace.id}`} workspaceId={workspace.workspace.id} /> },
    { key: "publications", group: "connections", icon: <PublicationIcon size={ICON_SIZE.md} />, label: "Publications", content: <PublicationsPanel accessToken={accessToken} key={`publications-${workspace.workspace.id}`} workspaceId={workspace.workspace.id} /> },
    { key: "exclusions", group: "data", icon: <ExclusionIcon size={ICON_SIZE.md} />, label: "Index exclusions", content: <IndexExclusionSettings accessToken={accessToken} key={`exclusions-${workspace.workspace.id}`} workspaceId={workspace.workspace.id} /> },
    { key: "language", group: "data", icon: <LanguageIcon size={ICON_SIZE.md} />, label: "Search language", content: <SearchLanguageSettings accessToken={accessToken} key={`language-${workspace.workspace.id}`} workspaceId={workspace.workspace.id} /> },
    { key: "meaning", group: "data", icon: <MeaningIcon size={ICON_SIZE.md} />, label: "Search by meaning", content: <EmbeddingProgressSettings accessToken={accessToken} key={`meaning-${workspace.workspace.id}`} workspaceId={workspace.workspace.id} /> },
    { key: "scans", group: "data", icon: <ScanIcon size={ICON_SIZE.md} />, label: "Scans", content: <ScanLanguagesSettings accessToken={accessToken} key={`scans-${workspace.workspace.id}`} workspaceId={workspace.workspace.id} /> },
    { key: "import", group: "data", icon: <ImportIcon size={ICON_SIZE.md} />, label: "Import", content: <div key={`import-${workspace.workspace.id}`}><ImportPanel accessToken={accessToken} workspaceId={workspace.workspace.id} />{canManageWorkspace ? <WorkspaceImport accessToken={accessToken} onAdded={() => void load()} workspaceId={workspace.workspace.id} /> : null}</div> },
    { key: "export", group: "data", icon: <ExportIcon size={ICON_SIZE.md} />, label: "Export", content: <WorkspaceExportSettings accessToken={accessToken} key={`export-${workspace.workspace.id}`} workspaceId={workspace.workspace.id} /> },
    { key: "trash", group: "data", icon: <TrashIcon size={ICON_SIZE.md} />, label: "Trash", content: <WorkspaceTrashSettings accessToken={accessToken} canPurge={canManageWorkspace} key={`trash-${workspace.workspace.id}`} onRestored={() => void load()} workspaceId={workspace.workspace.id} /> },
    ...(canManageWorkspace ? [{ key: "danger", group: "danger", icon: <DangerIcon size={ICON_SIZE.md} />, label: "Danger zone", content: <DangerZone key={`danger-${workspace.workspace.id}`} page={page} /> }] : []),
  ];
  return <section className="shared-settings-section"><SectionedSettings label="Settings sections" named sections={sections} /></section>;
}
