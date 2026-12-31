import type { ReactNode } from "react";
import { KnowledgeMapPanel, RepositoriesPanel, ReviewQueuePanel, WorkspaceHealthPanel } from "../lazy";
import type { WorkspaceSection } from "../constants";
import { AiUsagePanel } from "../settings/AiUsagePanel";
import { DecisionsSection } from "./DecisionsSection";
import { EvidenceSection } from "./EvidenceSection";
import { MemorySection } from "./MemorySection";
import { OverviewSection } from "./OverviewSection";
import { PeopleSection } from "./PeopleSection";
import { ProjectsSection } from "./ProjectsSection";
import { RetrievalSection } from "./RetrievalSection";
import { SettingsSection } from "./SettingsSection";
import { TasksSection } from "./TasksSection";
import type { WorkspacePage } from "./page";

/** What the page's heading says for each section; the overview is titled with the workspace's own name. */
export const SECTION_HEADINGS: Record<Exclude<WorkspaceSection, "overview">, { title: string; description: string }> = {
  evidence: { title: "Evidence ledger", description: "Notes and files, indexed as they are saved." },
  documents: { title: "Documents", description: "Upload and preview office, PDF and mail files." },
  repositories: { title: "Repositories", description: "Linked Git repositories, kept in step with their branch." },
  retrieval: { title: "Retrieve evidence", description: "Search the evidence and see the source of each result." },
  map: { title: "Knowledge map", description: "Indexing progress and how your content connects." },
  health: { title: "Workspace health", description: "Stale, duplicate and unsearchable files." },
  review: { title: "Review queue", description: "Everything that waits for a person, in one list." },
  memory: { title: "Durable team memory", description: "Facts and decisions worth keeping." },
  decisions: { title: "Decisions", description: "What was decided, why, and what replaced it." },
  tasks: { title: "Tasks", description: "Assigned, trackable actions." },
  projects: { title: "Projects", description: "Tasks grouped toward a goal." },
  people: { title: "People & activity", description: "Who has access, and what people and the AI did." },
  "ai-usage": { title: "AI usage", description: "How often AI was called here, and the daily limit." },
  settings: { title: "Workspace settings", description: "Look, access, AI and data." },
};

/** The open section. It is keyed by the workspace, so a different one starts clean. */
export function SectionContent({ page }: { page: WorkspacePage }) {
  const { accessToken, canWrite, isWorkspaceAdmin, load, onNavigate, onOpenArtifact, onOpenMemoryCard, workspaceId } = page;
  switch (page.section) {
    case "overview": return <OverviewSection key={workspaceId} page={page} />;
    case "map": return <KnowledgeMapPanel accessToken={accessToken} canConfigure={isWorkspaceAdmin} key={workspaceId} onOpenArtifact={onOpenArtifact} onOpenEvidence={() => onNavigate("evidence")} onOpenMemoryCard={onOpenMemoryCard} onOpenSettings={() => onNavigate("settings")} workspaceId={workspaceId} />;
    case "review": return <ReviewQueuePanel accessToken={accessToken} canWrite={canWrite} isWorkspaceAdmin={isWorkspaceAdmin} key={workspaceId} onOpenArtifact={onOpenArtifact} onOpenHealth={() => onNavigate("health")} onOpenMemoryCard={onOpenMemoryCard} workspaceId={workspaceId} />;
    case "health": return <WorkspaceHealthPanel accessToken={accessToken} canAct={isWorkspaceAdmin} key={workspaceId} onOpenArtifact={onOpenArtifact} workspaceId={workspaceId} />;
    case "repositories": return <RepositoriesPanel accessToken={accessToken} canManage={isWorkspaceAdmin} canSync={canWrite} key={workspaceId} onChanged={() => void load()} onOpenArtifact={onOpenArtifact} onOpenSettings={() => onNavigate("settings")} workspaceId={workspaceId} />;
    case "evidence":
    case "documents": return <Grid width="evidence-only"><EvidenceSection key={workspaceId} page={page} /></Grid>;
    case "retrieval": return <Grid width="retrieval-only"><Panel><RetrievalSection key={workspaceId} page={page} /></Panel></Grid>;
    case "memory": return <Grid width="memory-only"><Panel><MemorySection key={workspaceId} page={page} /></Panel></Grid>;
    case "decisions": return <Grid><Panel><DecisionsSection key={workspaceId} page={page} /></Panel></Grid>;
    case "tasks": return <Grid width="tasks-only"><Panel><TasksSection key={workspaceId} page={page} /></Panel></Grid>;
    case "projects": return <Grid><Panel><ProjectsSection key={workspaceId} page={page} /></Panel></Grid>;
    case "people": return <Grid width="people-only"><Panel><PeopleSection key={workspaceId} page={page} /></Panel></Grid>;
    case "ai-usage": return <div className="rm-system-page"><AiUsagePanel accessToken={accessToken} key={workspaceId} workspaceId={workspaceId} /></div>;
    case "settings": return <Grid width="settings-only"><SettingsSection key={workspaceId} page={page} /></Grid>;
  }
}

function Grid({ children, width }: { children: ReactNode; width?: string }) {
  return <div className={`shared-detail-grid${width ? ` ${width}` : ""}`}>{children}</div>;
}

function Panel({ children }: { children: ReactNode }) {
  return <aside className="shared-detail-panel shared-retrieval-panel">{children}</aside>;
}
