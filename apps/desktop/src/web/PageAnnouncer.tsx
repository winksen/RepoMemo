import { useEffect } from "react";
import { Announcer } from "../components/Announcer";
import { rememberRecent } from "../lib/paletteRecents";
import { RouteAnnouncer } from "./RouteAnnouncer";
import { pageKey, pageTitle } from "./pageTitle";
import { currentPathname, type Route } from "./router";
import { useTemplate } from "./workspace/data";

/** The announcement of the page (V0.2.173): the tab title and what a screen reader hears after a move, with the workspace's own names for its sections. */
export function PageAnnouncer({ accessToken, route, userId, workspaceName }: { accessToken: string; route: Route; /** Whose recent places the page joins. */ userId?: string; workspaceName?: string }) {
  const workspaceId = route.name === "workspace" ? route.workspaceId : null;
  const [template] = useTemplate(accessToken, workspaceId ?? "", Boolean(workspaceId));
  const title = pageTitle(route, { workspace: workspaceName, sectionLabels: template?.labels.sections });
  const placeWorkspace = "workspaceId" in route ? route.workspaceId : null;
  // Every page of a workspace joins the palette's recent places (V0.11.345), so Ctrl K then Enter reopens the one before.
  useEffect(() => {
    if (!userId || !placeWorkspace) return;
    const to = currentPathname();
    rememberRecent(userId, { id: `page:${to}`, label: title, hint: workspaceName, to, workspaceId: placeWorkspace });
  }, [userId, placeWorkspace, title, workspaceName]);
  return <>
    <RouteAnnouncer pageKey={pageKey(route)} title={title} />
    <Announcer />
  </>;
}
