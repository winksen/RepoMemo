import { cairnAdminPath } from "../router";
import { useMovedSection } from "../useMovedSection";
import { GearIcon as Settings } from "@phosphor-icons/react";
import { EmptyState } from "../../components/ui/empty-state";
import { ScanLanguagesSettings } from "../../components/ScanLanguagesSettings";
import { EmbeddingProgressSettings } from "../../components/EmbeddingProgressSettings";
import { IndexExclusionSettings } from "../../components/IndexExclusionSettings";
import { SearchLanguageSettings } from "../../components/SearchLanguageSettings";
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
import { type WorkspacePage } from "./page";
import { SectionedSettings, type SettingsSection as SectionOfSettings } from "../../components/blocks";
import { DangerZone } from "./DangerZone";
import { ChatCircleIcon as ChatIcon, DownloadSimpleIcon as ImportIcon, EyeSlashIcon as ExclusionIcon, GitBranchIcon as RepositoryIcon, GlobeIcon as PublicationIcon, MagnifyingGlassIcon as MeaningIcon, PaletteIcon as LookIcon, PlugsIcon as ConnectorIcon, ScanIcon, SquaresFourIcon as TemplateIcon, TranslateIcon as LanguageIcon, TrashIcon, UploadSimpleIcon as ExportIcon, WarningIcon as DangerIcon, WebhooksLogoIcon as WebhookIcon } from "@phosphor-icons/react";
import { ICON_SIZE } from "../../components/ui/icon";

export function SettingsSection({ page }: { page: WorkspacePage }) {
  const { accessToken, workspace, workspaceId, canManageMembers, canManageWorkspace, load, onWorkspaceUpdated } = page;
  // The AI screens moved to CAIRN administration.
  useMovedSection(/^(ai(\..+)?|cairn|policy)$/, `${cairnAdminPath("workspaces")}?workspace=${workspaceId}`);

  if (!canManageMembers) return <section className="shared-settings-section"><EmptyState description="Only administrators and the owner can open settings." icon={<Settings size={25} />} title="Administrative access required" /></section>;
  // One subject per section, in one flat list parted by group; each panel keeps its own loading, saving and permission check.
  const sections: SectionOfSettings[] = [
    { key: "general", group: "general", icon: <LookIcon size={ICON_SIZE.md} />, label: "General", content: <WorkspaceCustomization accessToken={accessToken} onSaved={onWorkspaceUpdated} workspace={workspace.workspace} /> },
    // The template has a screen of its own (V0.11.351), apart from the name, description, icon and colour.
    { key: "template", group: "general", icon: <TemplateIcon size={ICON_SIZE.md} />, label: "Template", content: <TemplateSettings accessToken={accessToken} key={`template-${workspace.workspace.id}`} workspaceId={workspace.workspace.id} /> },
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
