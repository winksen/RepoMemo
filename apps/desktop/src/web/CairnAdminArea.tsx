import { useEffect, useRef } from "react";
import { SharedLayout } from "../components/SharedLayout";
import { EmptyState } from "../components/ui/empty-state";
import type { SharedSession } from "../types";
import { CAIRN_ADMIN_SECTIONS, type CairnAdminSection } from "./constants";
import { allowedSections, CairnAdminLoading, CairnAdminNavigation, CairnAdminPanel, useCairnAdminView } from "./cairn-admin/CairnAdminPanel";
import { cairnAdminPath, navigate } from "./router";
import { useServerState } from "../lib/useServerState";
import { cairnAdminKeys } from "../lib/queryClient";
import { getCairnSetup } from "../lib/sharedApi";
import type { CairnAdminView, CairnSetupRow } from "../types";
import type { AdministeredWorkspace } from "./cairn-admin/WorkspacesPanel";

/** The CAIRN administration area. Loaded on demand: most people never open it. */
export default function CairnAdminArea({
  accessToken,
  apiAvailable,
  section,
  session,
  signOut,
  workspaces,
}: {
  accessToken: string;
  apiAvailable: boolean | null;
  section: CairnAdminSection;
  session: SharedSession;
  signOut: () => void;
  /** The workspaces the person administers. */
  workspaces: AdministeredWorkspace[];
}) {
  const [view, isLoading, reload, , error] = useCairnAdminView(accessToken);
  // Setup leads while any workspace still waits for its brief (V0.11.355); the rows are the Setup page's own, shared through the cache.
  const [setupRows] = useServerState<CairnSetupRow[] | null>({ key: cairnAdminKeys.setup(), fetch: () => getCairnSetup(accessToken), initial: null, enabled: Boolean(view?.sections.includes("setup")) });
  const setupFirst = Boolean(setupRows?.some((row) => row.required));
  // Someone who only administers workspaces gets no view from the server; their Workspaces section needs none.
  const page = view ?? (error && workspaces.length ? { can_change: false, sections: [], organizations: [] } as unknown as CairnAdminView : null);
  const sections = allowedSections(page, setupFirst, workspaces.length > 0);
  // Usage and History are part of Activity now; the bare address opens the first tab; a section the person may not open leads to the first one they may.
  // Only on arrival: the bare address is also Overview's own once the person has moved on.
  const landing = useRef(/\/cairn\/admin\/?$/.test(window.location.pathname));
  const settled = Boolean(page) && (setupRows !== null || !view?.sections.includes("setup"));
  const asked: CairnAdminSection = section === "usage" || section === "history" ? "activity" : landing.current && settled ? (sections[0] ?? section) : section;
  const shown: CairnAdminSection = sections.includes(asked) ? asked : (sections[0] ?? CAIRN_ADMIN_SECTIONS[0]);
  useEffect(() => {
    if (settled) landing.current = false;
    if (page && shown !== section) navigate(cairnAdminPath(shown), true);
  }, [page !== null, shown, section, settled]);
  return (
    <SharedLayout
      apiAvailable={apiAvailable}
      onNavigate={navigate}
      session={session}
      signOut={signOut}
      sidebar={null}
      workspaceNavigation={<CairnAdminNavigation active={shown} onNavigate={(next) => navigate(cairnAdminPath(next))} sections={sections} />}
    >
      {page ? <CairnAdminPanel accessToken={accessToken} workspaces={workspaces} isLoading={isLoading} key={shown} onNavigate={(next) => navigate(cairnAdminPath(next))} onReload={() => void reload()} section={shown} sections={sections} view={page} /> : error ? <section className="shared-page-content rm-system-page"><EmptyState description="Only CAIRN, system and app administrators, and owners and admins of an organization or a workspace, can open the CAIRN administration." title="You cannot open the CAIRN administration" /></section> : <CairnAdminLoading />}
    </SharedLayout>
  );
}
