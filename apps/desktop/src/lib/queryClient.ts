import { QueryClient } from "@tanstack/react-query";

/**
 * The one cache of server state for the web app.
 *
 * Data is served from the cache at once and refreshed in the background when
 * it is older than `staleTime`; live events and mutations mark exactly the
 * entries they touched as stale (see `workspaceKeys`).
 */
export const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
      staleTime: 30_000,
      gcTime: 5 * 60_000,
      retry: 1,
      refetchOnWindowFocus: false,
    },
  },
});

/** Cache keys of one workspace's server state. Everything starts with `["workspace", id]`. */
export const workspaceKeys = {
  all: (workspaceId: string) => ["workspace", workspaceId] as const,
  capabilities: (workspaceId: string) => ["workspace", workspaceId, "capabilities"] as const,
  overview: (workspaceId: string) => ["workspace", workspaceId, "overview"] as const,
  metrics: (workspaceId: string) => ["workspace", workspaceId, "metrics"] as const,
  facets: (workspaceId: string) => ["workspace", workspaceId, "retrieval-facets"] as const,
  artifacts: (workspaceId: string) => ["workspace", workspaceId, "artifacts"] as const,
  indexFailures: (workspaceId: string) => ["workspace", workspaceId, "index-failures"] as const,
  folders: (workspaceId: string) => ["workspace", workspaceId, "folders"] as const,
  memoryCards: (workspaceId: string) => ["workspace", workspaceId, "memory-cards"] as const,
  runningJobs: (workspaceId: string) => ["workspace", workspaceId, "running-jobs"] as const,
  members: (workspaceId: string) => ["workspace", workspaceId, "members"] as const,
  aiProviders: (workspaceId: string) => ["workspace", workspaceId, "ai-providers"] as const,
  activity: (workspaceId: string) => ["workspace", workspaceId, "activity"] as const,
  activityCalendar: (workspaceId: string) => ["workspace", workspaceId, "activity-calendar"] as const,
  tasks: (workspaceId: string) => ["workspace", workspaceId, "tasks"] as const,
  savedSearches: (workspaceId: string) => ["workspace", workspaceId, "saved-searches"] as const,
  taskDetail: (workspaceId: string, taskKey: string) => ["workspace", workspaceId, "tasks", "detail", taskKey] as const,
  taskComments: (workspaceId: string, taskId: string) => ["workspace", workspaceId, "tasks", "comments", taskId] as const,
  taskWatch: (workspaceId: string, taskId: string) => ["workspace", workspaceId, "tasks", "watch", taskId] as const,
  taskReferences: (workspaceId: string, taskId: string) => ["workspace", workspaceId, "tasks", "references", taskId] as const,
  tasksCiting: (workspaceId: string, kind: string, targetId: string) => ["workspace", workspaceId, "tasks", "citing", kind, targetId] as const,
  taskLabels: (workspaceId: string) => ["workspace", workspaceId, "tasks", "labels"] as const,
  workflow: (workspaceId: string) => ["workspace", workspaceId, "tasks", "workflow"] as const,
  glossary: (workspaceId: string) => ["workspace", workspaceId, "glossary"] as const,
  decisions: (workspaceId: string) => ["workspace", workspaceId, "decisions"] as const,
  projects: (workspaceId: string, status = "open") => ["workspace", workspaceId, "projects", status] as const,
  project: (workspaceId: string, projectId: string) => ["workspace", workspaceId, "projects", "one", projectId] as const,
  projectBrief: (workspaceId: string, projectId: string) => ["workspace", workspaceId, "projects", "brief", projectId] as const,
  projectsCiting: (workspaceId: string, kind: string, targetId: string) => ["workspace", workspaceId, "projects", "citing", kind, targetId] as const,
  milestones: (workspaceId: string, projectId: string) => ["workspace", workspaceId, "projects", "milestones", projectId] as const,
  projectUpdates: (workspaceId: string, projectId: string, retracted: boolean) => ["workspace", workspaceId, "projects", "updates", projectId, retracted] as const,
  recurring: (workspaceId: string) => ["workspace", workspaceId, "tasks", "recurring"] as const,
  outbound: (workspaceId: string) => ["workspace", workspaceId, "settings", "outbound"] as const,
  outboundDeliveries: (endpointId: string) => ["outbound-deliveries", endpointId] as const,
  followUps: (artifactId: string) => ["artifact", artifactId, "follow-ups"] as const,
  chatDestinations: (workspaceId: string) => ["workspace", workspaceId, "settings", "chat"] as const,
  aiUsage: (workspaceId: string) => ["workspace", workspaceId, "settings", "ai-usage"] as const,
  publications: (workspaceId: string) => ["workspace", workspaceId, "settings", "publications"] as const,
  cairnInbox: ["cairn", "inbox"] as const,
  cairnChats: ["cairn", "chats"] as const,
  taskViews: (workspaceId: string) => ["workspace", workspaceId, "task-views"] as const,
  repositories: (workspaceId: string) => ["workspace", workspaceId, "repositories"] as const,
  connectors: (workspaceId: string) => ["workspace", workspaceId, "connectors"] as const,
  knowledgeMap: (workspaceId: string) => ["workspace", workspaceId, "knowledge-map"] as const,
  template: (workspaceId: string) => ["workspace", workspaceId, "template"] as const,
  access: (workspaceId: string) => ["workspace", workspaceId, "settings", "access"] as const,
  guests: (workspaceId: string) => ["workspace", workspaceId, "settings", "guests"] as const,
  trash: (workspaceId: string) => ["workspace", workspaceId, "settings", "trash"] as const,
  routines: (workspaceId: string) => ["workspace", workspaceId, "settings", "routines"] as const,
  digests: (workspaceId: string) => ["workspace", workspaceId, "settings", "digests"] as const,
  digest: (workspaceId: string, artifactId: string) => ["workspace", workspaceId, "digest", artifactId] as const,
  names: (workspaceId: string) => ["workspace", workspaceId, "digest", "names"] as const,
  passages: (workspaceId: string, artifactId: string, around = "") => ["workspace", workspaceId, "passages", artifactId, around] as const,
  related: (workspaceId: string, artifactId: string) => ["workspace", workspaceId, "related", artifactId] as const,
  embedding: (workspaceId: string) => ["workspace", workspaceId, "settings", "embedding"] as const,
  searchPins: (workspaceId: string) => ["workspace", workspaceId, "settings", "search-pins"] as const,
  searchChecks: (workspaceId: string) => ["workspace", workspaceId, "settings", "search-checks"] as const,
  searchFeedback: (workspaceId: string) => ["workspace", workspaceId, "settings", "search-feedback"] as const,
  searchFeedbackTargets: (workspaceId: string) => ["workspace", workspaceId, "settings", "search-feedback", "targets"] as const,
  webhookDeliveries: (kind: string, sourceId: string) => ["webhook-deliveries", kind, sourceId] as const,
  paletteFiles: (workspaceId: string, word: string) => ["workspace", workspaceId, "palette", "files", word] as const,
  paletteCards: (workspaceId: string, text: string) => ["workspace", workspaceId, "palette", "cards", text] as const,
  organizationTemplates: (organizationId: string) => ["organization", organizationId, "templates"] as const,
  review: (workspaceId: string) => ["workspace", workspaceId, "review"] as const,
  assistantCapabilities: (workspaceId: string) => ["workspace", workspaceId, "assistant-capabilities"] as const,
  cairnBrief: (workspaceId: string) => ["workspace", workspaceId, "cairn-brief"] as const,
  assistantChats: (workspaceId: string) => ["workspace", workspaceId, "assistant-chats"] as const,
  // What the document viewer reads about one file.
  artifactPreview: (workspaceId: string, artifactId: string) => ["workspace", workspaceId, "artifact", artifactId, "preview"] as const,
  artifactRenderStatus: (workspaceId: string, artifactId: string) => ["workspace", workspaceId, "artifact", artifactId, "render-status"] as const,
  artifactRendered: (workspaceId: string, artifactId: string) => ["workspace", workspaceId, "artifact", artifactId, "rendered"] as const,
  artifactFile: (workspaceId: string, artifactId: string) => ["workspace", workspaceId, "artifact", artifactId, "file"] as const,
  // Detail pages live under their workspace, so a full reload of the workspace refreshes them too.
  artifact: (workspaceId: string, artifactId: string) => ["workspace", workspaceId, "artifact", artifactId] as const,
  artifactComments: (workspaceId: string, artifactId: string) => ["workspace", workspaceId, "artifact", artifactId, "comments"] as const,
  connections: (workspaceId: string, kind: string, id: string) => ["workspace", workspaceId, "connections", kind, id] as const,
  artifactLabels: (workspaceId: string, artifactId: string) => ["workspace", workspaceId, "artifact", artifactId, "labels"] as const,
  artifactKind: (workspaceId: string, artifactId: string) => ["workspace", workspaceId, "artifact", artifactId, "kind"] as const,
  artifactLifecycle: (workspaceId: string, artifactId: string) => ["workspace", workspaceId, "artifact", artifactId, "lifecycle"] as const,
  artifactLifecycleEvents: (workspaceId: string, artifactId: string) => ["workspace", workspaceId, "artifact", artifactId, "lifecycle-events"] as const,
  artifactChunks: (workspaceId: string, artifactId: string) => ["workspace", workspaceId, "artifact", artifactId, "chunks"] as const,
  memoryCard: (workspaceId: string, cardId: string) => ["workspace", workspaceId, "memory-card", cardId] as const,
};

/** Cache keys of one repository's pages (its page and its file list). A repository page does not know its workspace. */
export const repositoryKeys = {
  detail: (repositoryId: string) => ["repository", repositoryId, "detail"] as const,
  files: (repositoryId: string, commit: string | undefined, indexedFiles: number) => ["repository", repositoryId, "files", commit ?? "", indexedFiles] as const,
};

/** Cache keys of what the server offers to everyone who is signed in. The cache is cleared when the session ends. */
export const serverKeys = {
  templates: () => ["server", "templates"] as const,
  template: (templateId: string) => ["server", "templates", templateId] as const,
};

/** Cache keys of what belongs to the signed-in person, not to a workspace. The cache is cleared when the session ends. */
export const accountKeys = {
  dashboard: (workspaceIds: string) => ["dashboard", workspaceIds] as const,
  organizationOverview: (organizationId: string) => ["account", "organization-overview", organizationId] as const,
  profile: (userId: string) => ["account", userId, "profile"] as const,
  profileTasks: (userId: string) => ["account", userId, "profile-tasks"] as const,
  myWork: (userId: string) => ["account", userId, "my-work"] as const,
  sessions: () => ["account", "sessions"] as const,
  personalMemory: () => ["account", "personal-memory"] as const,
  notifications: (userId: string) => ["account", userId, "notifications"] as const,
  notificationPreferences: (userId: string) => ["account", userId, "notification-preferences"] as const,
};

/** Cache keys of the CAIRN administration page. */
export const cairnAdminKeys = {
  all: ["cairn-admin"] as const,
  view: () => ["cairn-admin", "view"] as const,
  connections: () => ["cairn-admin", "connections"] as const,
  models: () => ["cairn-admin", "models"] as const,
  tools: () => ["cairn-admin", "tools"] as const,
  history: () => ["cairn-admin", "history"] as const,
  memory: () => ["cairn-admin", "memory"] as const,
  setup: () => ["cairn-admin", "setup"] as const,
  builtInModel: () => ["cairn-admin", "built-in-model"] as const,
  routines: () => ["cairn-admin", "routines"] as const,
  organizationWorkspaces: (organizationId: string) => ["cairn-admin", "organization-workspaces", organizationId] as const,
  playbooks: (workspaceId: string) => ["cairn-admin", "playbooks", workspaceId] as const,
  abilities: (scope: string, id: string) => ["cairn-admin", "abilities", scope, id] as const,
  usage: (days: number) => ["cairn-admin", "usage", days] as const,
  workspace: (workspaceId: string) => ["cairn-admin", "workspace", workspaceId] as const,
  organization: (organizationId: string) => ["cairn-admin", "organization", organizationId] as const,
  organizationModels: (organizationId: string) => ["cairn-admin", "organization-models", organizationId] as const,
  available: (connectionId: string) => ["cairn-admin", "available-models", connectionId] as const,
};

/** Cache keys of the System area (administrators only). Every key starts with `["system"]`, so one call clears them all. */
/** What `/health` says; every page asks it for the read-only notice. */
export const healthKey = ["health"] as const;

/** The description of the API; it changes only with the server. */
export const openApiKey = ["openapi"] as const;

export const systemKeys = {
  all: ["system"] as const,
  overview: () => ["system", "overview"] as const,
  slowStatements: () => ["system", "slow-statements"] as const,
  usage: (days: number) => ["system", "usage", days] as const,
  users: () => ["system", "users"] as const,
  settings: () => ["system", "settings"] as const,
  platform: () => ["system", "platform"] as const,
  logFiles: () => ["system", "log-files"] as const,
  logs: (filter: Record<string, string | undefined>) => ["system", "logs", filter] as const,
  backups: () => ["system", "backups"] as const,
  jobs: (status: string) => ["system", "jobs", status] as const,
  jobsAll: () => ["system", "jobs"] as const,
  audit: () => ["system", "audit"] as const,
  tokens: () => ["system", "tokens"] as const,
};

/** What a kind of change makes stale (P7): live events name one of these instead of reloading the page. */
export const workspaceInvalidation = {
  ledger: (workspaceId: string) => [workspaceKeys.artifacts(workspaceId), workspaceKeys.indexFailures(workspaceId), workspaceKeys.folders(workspaceId)],
  memory: (workspaceId: string) => [workspaceKeys.memoryCards(workspaceId)],
  tasks: (workspaceId: string) => [workspaceKeys.tasks(workspaceId)],
  metrics: (workspaceId: string) => [workspaceKeys.overview(workspaceId), workspaceKeys.metrics(workspaceId), workspaceKeys.facets(workspaceId)],
} as const;

/** Marks entries stale; the ones on screen are refetched, the others the next time they are shown. */
export function invalidateKeys(keys: ReadonlyArray<readonly unknown[]>): Promise<void> {
  return Promise.all(keys.map((queryKey) => queryClient.invalidateQueries({ queryKey }))).then(() => undefined);
}
