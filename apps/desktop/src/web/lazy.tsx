import { lazy, Suspense, type ComponentProps, type ComponentType } from "react";
import { ErrorBoundary } from "../components/ErrorBoundary";
import { ShellContent } from "../components/SharedLayout";
import { PageSkeleton, SkeletonList } from "../components/ui/skeleton";

/**
 * Heavy panels are fetched when they are first shown (route-level code
 * splitting, P6): the signed-in pages, CAIRN, the rich note editor, the knowledge map, the document
 * viewer, the repository pages and the System area stay out of the first load. Each is wrapped in an error boundary (V0.11.4): a
 * file that fails to load or a panel that throws shows a panel in its place, and after an update offers Reload.
 */
function lazily<Props extends object>(load: () => Promise<{ default: ComponentType<Props> }>, asPage = false) {
  const Component = lazy(load) as unknown as ComponentType<Props>;
  return function Lazy(props: Props) {
    return (
      <ErrorBoundary page={window.location.pathname} scope={asPage ? "page" : "panel"}>
        <Suspense fallback={asPage ? <ShellContent><PageSkeleton label="Loading the page" /></ShellContent> : <SkeletonList label="Loading" rows={3} />}>
          <Component {...props} />
        </Suspense>
      </ErrorBoundary>
    );
  };
}

type Module<Name extends string, Source> = Source extends Record<Name, ComponentType<infer Props>> ? Props : never;

export const KnowledgeMapPanel = lazily<Module<"KnowledgeMapPanel", typeof import("./map/KnowledgeMapPanel")>>(
  () => import("./map/KnowledgeMapPanel").then((module) => ({ default: module.KnowledgeMapPanel })),
);
export const WorkspaceHealthPanel = lazily<Module<"WorkspaceHealthPanel", typeof import("../components/WorkspaceHealthPanel")>>(
  () => import("../components/WorkspaceHealthPanel").then((module) => ({ default: module.WorkspaceHealthPanel })),
);
export const ReviewQueuePanel = lazily<Module<"ReviewQueuePanel", typeof import("../components/ReviewQueuePanel")>>(
  () => import("../components/ReviewQueuePanel").then((module) => ({ default: module.ReviewQueuePanel })),
);
export const DocumentViewer = lazily<Module<"DocumentViewer", typeof import("../components/DocumentViewer")>>(
  () => import("../components/DocumentViewer").then((module) => ({ default: module.DocumentViewer })),
);
export const RichNoteEditor = lazily<Module<"RichNoteEditor", typeof import("../components/RichNoteEditor")>>(
  () => import("../components/RichNoteEditor").then((module) => ({ default: module.RichNoteEditor })),
);
export const RepositoriesPanel = lazily<Module<"RepositoriesPanel", typeof import("./repositories/RepositoriesPanel")>>(
  () => import("./repositories/RepositoriesPanel").then((module) => ({ default: module.RepositoriesPanel })),
);
export const RepositorySettings = lazily<Module<"RepositorySettings", typeof import("./repositories/RepositorySettings")>>(
  () => import("./repositories/RepositorySettings").then((module) => ({ default: module.RepositorySettings })),
);
export const RepositoryDetailView = lazily<Module<"RepositoryDetailView", typeof import("./repositories/RepositoryPage")>>(
  () => import("./repositories/RepositoryPage").then((module) => ({ default: module.RepositoryDetailView })),
);
// The signed-in pages and CAIRN (V0.11.47): none of them, nor the Markdown renderer they use, is in the first load.
export const SharedCairnPage = lazily<Module<"SharedCairnPage", typeof import("./CairnPage")>>(
  () => import("./CairnPage").then((module) => ({ default: module.SharedCairnPage })),
  true,
);
export const CairnRail = lazily<Module<"CairnRail", typeof import("./CairnPage")>>(
  () => import("./CairnPage").then((module) => ({ default: module.CairnRail })),
);
export const SharedOrganizations = lazily<Module<"SharedOrganizations", typeof import("./Organizations")>>(
  () => import("./Organizations").then((module) => ({ default: module.SharedOrganizations })),
  true,
);
export const SharedTaskPage = lazily<Module<"SharedTaskPage", typeof import("./TaskPage")>>(
  () => import("./TaskPage").then((module) => ({ default: module.SharedTaskPage })),
  true,
);
export const SharedProjectPage = lazily<Module<"SharedProjectPage", typeof import("./ProjectPage")>>(
  () => import("./ProjectPage").then((module) => ({ default: module.SharedProjectPage })),
  true,
);
export const SharedProfile = lazily<Module<"SharedProfile", typeof import("./Profile")>>(
  () => import("./Profile").then((module) => ({ default: module.SharedProfile })),
  true,
);
export const SharedNotifications = lazily<Module<"SharedNotifications", typeof import("./Notifications")>>(
  () => import("./Notifications").then((module) => ({ default: module.SharedNotifications })),
  true,
);
export const SharedDashboard = lazily<Module<"SharedDashboard", typeof import("./Dashboard")>>(
  () => import("./Dashboard").then((module) => ({ default: module.SharedDashboard })),
  true,
);
export const SharedWorkspaceHome = lazily<Module<"SharedWorkspaceHome", typeof import("./Dashboard")>>(
  () => import("./Dashboard").then((module) => ({ default: module.SharedWorkspaceHome })),
  true,
);
export const SharedWorkspaceDetail = lazily<Module<"SharedWorkspaceDetail", typeof import("./WorkspaceDetail")>>(
  () => import("./WorkspaceDetail").then((module) => ({ default: module.SharedWorkspaceDetail })),
  true,
);
export const SharedArtifactDetail = lazily<Module<"SharedArtifactDetail", typeof import("./ArtifactDetail")>>(
  () => import("./ArtifactDetail").then((module) => ({ default: module.SharedArtifactDetail })),
  true,
);
export const SharedMemoryCardDetail = lazily<Module<"SharedMemoryCardDetail", typeof import("./MemoryCardDetail")>>(
  () => import("./MemoryCardDetail").then((module) => ({ default: module.SharedMemoryCardDetail })),
  true,
);
export const SharedRouteNotFound = lazily<Module<"SharedRouteNotFound", typeof import("./MemoryCardDetail")>>(
  () => import("./MemoryCardDetail").then((module) => ({ default: module.SharedRouteNotFound })),
  true,
);
export const CairnAdminArea = lazily<ComponentProps<typeof import("./CairnAdminArea").default>>(() => import("./CairnAdminArea"), true);
export const SystemArea = lazily<ComponentProps<typeof import("./SystemArea").default>>(() => import("./SystemArea"), true);
export const ApiReference = lazily<Module<"ApiReference", typeof import("./ApiReference")>>(
  () => import("./ApiReference").then((module) => ({ default: module.ApiReference })), true,
);
