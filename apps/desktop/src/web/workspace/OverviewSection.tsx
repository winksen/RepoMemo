import { useMemo } from "react";
import { BrainIcon as Brain, CodeIcon as Code, DatabaseIcon as Database, FileIcon as File, FilesIcon as Files, HardDrivesIcon as HardDrives, ListChecksIcon as ListChecks, UsersIcon as Users } from "@phosphor-icons/react";
import { askCairnHere } from "../askCairn";
import { Button } from "../../components/ui/button";
import { formatBytes } from "../format";
import { pulseCard, pulseCardIds } from "./pulseCards";
import { MetricBars, MetricTimeline } from "../common";
import { useDashboardFigures } from "../dashboardFigures";
import { Skeleton } from "../../components/ui/skeleton";
import { count, WorkspaceEvidenceCards, type Breakdown } from "./OverviewCharts";
import { useCapabilities, useMetrics, useOverview, useTemplate } from "./data";
import { type WorkspacePage } from "./page";
import { SampleWorkspaceNotice } from "../../components/SampleWorkspace";
import { isSampleWorkspace } from "../../lib/sampleWorkspace";
import { ICON_SIZE } from "../../components/ui/icon";
import { FigureTiles } from "../../components/blocks";
import { LearnMore } from "../../components/ui/learn-more";
import { CairnBriefDriftNotice } from "../../components/CairnBriefDriftNotice";

export function OverviewSection({ page }: { page: WorkspacePage }) {
  const { accessToken, workspace, workspaceId, isLoading } = page;
  const [overview] = useOverview(accessToken, workspaceId);
  const isSample = isSampleWorkspace(workspace.workspace.name);
  const [template] = useTemplate(accessToken, workspaceId);
  const [workspaceMetrics] = useMetrics(accessToken, workspaceId);
  const [capabilities] = useCapabilities(accessToken, workspaceId);
  // The dashboard's figures carry the files stored each day; this workspace's entry feeds the "Evidence added" card.
  const [figures, , figuresQuery] = useDashboardFigures(accessToken, useMemo(() => [workspace], [workspace]));
  const breakdowns: Breakdown[] = useMemo(() => [
    { key: "type", label: "Evidence by type", unit: "artifacts", empty: "No files stored", items: workspaceMetrics?.artifact_types ?? [], format: (value) => count(value), icon: File },
    { key: "size", label: "Storage by type", unit: "in total", empty: "No files stored", items: workspaceMetrics?.artifact_bytes_by_type ?? [], format: formatBytes, icon: HardDrives },
    { key: "use", label: "Storage by use", unit: "in total", empty: "Nothing stored", items: (workspaceMetrics?.storage_by_use ?? []).filter((item) => item.value > 0), format: formatBytes, icon: HardDrives },
    { key: "language", label: "Languages", unit: "files", empty: "No languages detected", items: workspaceMetrics?.languages ?? [], format: (value) => count(value), icon: Code },
  ], [workspaceMetrics]);
  const loading = workspaceMetrics === null;
  const tile = (value: string | number | null | undefined) => (value === null || value === undefined ? <Skeleton height={22} width={48} /> : typeof value === "number" ? count(value) : value);
  const coverage = workspaceMetrics ? (workspaceMetrics.artifact_count ? Math.round((workspaceMetrics.indexed_artifact_count / workspaceMetrics.artifact_count) * 100) : 0) : null;
  return (
<>
        <FigureTiles tiles={[
          { icon: Files, label: "Evidence", value: tile(overview?.artifact_count) },
          { icon: Database, label: "Indexed", value: tile(coverage === null ? null : `${coverage}%`) },
          { icon: Brain, label: "Memory", value: tile(overview?.memory_card_count) },
          { icon: ListChecks, label: "Active tasks", value: tile(workspaceMetrics ? workspaceMetrics.open_task_count + workspaceMetrics.in_progress_task_count : null) },
          { icon: Users, label: "People", value: tile(workspaceMetrics?.member_count) },
        ]} />
        {page.canManageWorkspace ? <CairnBriefDriftNotice accessToken={accessToken} workspaceId={workspaceId} /> : null}
        {isSample ? <SampleWorkspaceNotice accessToken={accessToken} canDelete={page.canManageWorkspace} onDeleted={page.onWorkspaceDeleted} workspaceId={workspaceId} /> : null}
        <WorkspaceEvidenceCards breakdowns={breakdowns} figures={figures[workspaceId] ?? null} loadingBreakdowns={loading} loadingFigures={figuresQuery.isLoading} />
        <section aria-labelledby="workspace-metrics-heading" className="shared-metrics-dashboard">
          <article>
            <div className="shared-overview-head"><h2 id="workspace-metrics-heading">Workspace pulse</h2><span>{workspaceMetrics ? "Live API snapshot" : "Loading metrics…"}</span></div>
            <div className="shared-metric-highlights">
              {pulseCardIds(template?.overview.cards).map((id) => pulseCard(id, workspaceMetrics, overview))}
            </div>
          </article>
          <div className="shared-metric-visuals">
            <section className="shared-metric-panel shared-metric-coverage"><div><h3>Indexing coverage</h3><span>{workspaceMetrics ? `${workspaceMetrics.pending_artifact_count} waiting to be indexed` : "Loading…"}</span></div><div className="shared-coverage-track" aria-label="Artifact indexing coverage" role="img"><span style={{ width: `${workspaceMetrics?.artifact_count ? (workspaceMetrics.indexed_artifact_count / workspaceMetrics.artifact_count) * 100 : 0}%` }} /></div><div className="shared-coverage-legend"><span>Indexed {workspaceMetrics?.indexed_artifact_count ?? 0}</span><span>Pending {workspaceMetrics?.pending_artifact_count ?? 0}</span></div></section>
            <MetricBars emptyLabel="Team roles appear when members join this workspace." items={workspaceMetrics?.member_roles ?? []} summary={workspaceMetrics ? `${workspaceMetrics.member_count} people` : undefined} title="Team access" />
            <MetricTimeline items={workspaceMetrics?.activity_by_day ?? []} />
            <MetricBars emptyLabel="Workspace changes will be summarized here." items={workspaceMetrics?.activity_actions ?? []} title="Recent activity" />
          </div>
        </section>
        <section aria-labelledby="ai-overview-heading" className="shared-metrics-dashboard">
          <article>
            <div className="shared-overview-head"><h2 id="ai-overview-heading"><Brain size={ICON_SIZE.lg} /> AI workspace overview</h2></div>
            <p className="shared-muted-copy">CAIRN writes a briefing from the indexed evidence, in a new chat. <LearnMore topic="the-workspace-briefing" /></p>
            <div className="shared-ai-actions"><Button disabled={isLoading || !capabilities?.can_generate_ai_overview} onClick={() => askCairnHere(workspaceId, { capability: "workspace_overview", message: "" })} type="button" variant="secondary"><Brain size={ICON_SIZE.md} /> Brief me with CAIRN</Button></div>
          </article>
        </section>
</>
  );
}
