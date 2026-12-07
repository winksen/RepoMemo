import { useMemo } from "react";
import { Brain, ChartBar as Chart, Code, Database, File, Files, HardDrives, ListChecks, Users } from "@phosphor-icons/react";
import { askCairn } from "../askCairn";
import { Button } from "../../components/ui/button";
import { PanelHeading } from "../../components/ui/panel-heading";
import { formatBytes } from "../format";
import { pulseCard, pulseCardIds } from "./pulseCards";
import { MetricBars, MetricTimeline } from "../common";
import { useDashboardFigures } from "../dashboardFigures";
import { Skeleton } from "../../components/ui/skeleton";
import { count, WorkspaceEvidenceCards, type Breakdown } from "./OverviewCharts";
import { useCapabilities, useMetrics, useOverview, useTemplate } from "./data";
import { type WorkspacePage } from "./page";
import { OnboardingChecklist } from "../../components/OnboardingChecklist";
import { SampleWorkspaceNotice } from "../../components/SampleWorkspace";
import { isSampleWorkspace } from "../../lib/sampleWorkspace";
import { ICON_SIZE } from "../../components/ui/icon";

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
    { key: "language", label: "Languages", unit: "files", empty: "No languages detected", items: workspaceMetrics?.languages ?? [], format: (value) => count(value), icon: Code },
  ], [workspaceMetrics]);
  const loading = workspaceMetrics === null;
  const tile = (value: string | number | null | undefined) => (value === null || value === undefined ? <Skeleton height={22} width={48} /> : typeof value === "number" ? count(value) : value);
  const coverage = workspaceMetrics ? (workspaceMetrics.artifact_count ? Math.round((workspaceMetrics.indexed_artifact_count / workspaceMetrics.artifact_count) * 100) : 0) : null;
  return (
<>
        {isSample ? <SampleWorkspaceNotice accessToken={accessToken} canDelete={page.canManageWorkspace} onDeleted={page.onWorkspaceDeleted} workspaceId={workspaceId} /> : null}
        <div className="shared-overview-toolbar">
          <OnboardingChecklist accessToken={accessToken} key={workspaceId} sampleOrganizationId={isSample ? undefined : workspace.organization_id} workspaceId={workspaceId} />
        </div>
        <dl className="shared-dashboard-summary">
          <div><span aria-hidden="true" className="shared-org-card-mark"><Files size={28} weight="fill" /></span><dt>Evidence</dt><dd>{tile(overview?.artifact_count)}</dd><span>stored artifacts</span></div>
          <div><span aria-hidden="true" className="shared-org-card-mark"><Database size={28} weight="fill" /></span><dt>Indexed</dt><dd>{tile(coverage === null ? null : `${coverage}%`)}</dd><span>{workspaceMetrics ? `${workspaceMetrics.indexed_artifact_count} of ${workspaceMetrics.artifact_count} files` : "of the files"}</span></div>
          <div><span aria-hidden="true" className="shared-org-card-mark"><Brain size={28} weight="fill" /></span><dt>Memory</dt><dd>{tile(overview?.memory_card_count)}</dd><span>durable team records</span></div>
          <div><span aria-hidden="true" className="shared-org-card-mark"><ListChecks size={28} weight="fill" /></span><dt>Active tasks</dt><dd>{tile(workspaceMetrics ? workspaceMetrics.open_task_count + workspaceMetrics.in_progress_task_count : null)}</dd><span>open or in progress</span></div>
          <div><span aria-hidden="true" className="shared-org-card-mark"><Users size={28} weight="fill" /></span><dt>People</dt><dd>{tile(workspaceMetrics?.member_count)}</dd><span>with workspace access</span></div>
        </dl>
        <WorkspaceEvidenceCards breakdowns={breakdowns} figures={figures[workspaceId] ?? null} loadingBreakdowns={loading} loadingFigures={figuresQuery.isLoading} />
        <section className="shared-metrics-dashboard" aria-labelledby="workspace-metrics-heading">
          <PanelHeading description={workspaceMetrics ? "Live API snapshot" : "Loading metrics…"} icon={Chart} id="workspace-metrics-heading" title="Workspace pulse" />
          <div className="shared-metric-highlights">
            {pulseCardIds(template?.overview.cards).map((id) => pulseCard(id, workspaceMetrics, overview))}
          </div>
          <div className="shared-metric-visuals">
            <section className="shared-metric-panel shared-metric-coverage"><div><h3>Indexing coverage</h3><span>{workspaceMetrics ? `${workspaceMetrics.pending_artifact_count} waiting to be indexed` : "Loading…"}</span></div><div className="shared-coverage-track" aria-label="Artifact indexing coverage" role="img"><span style={{ width: `${workspaceMetrics?.artifact_count ? (workspaceMetrics.indexed_artifact_count / workspaceMetrics.artifact_count) * 100 : 0}%` }} /></div><div className="shared-coverage-legend"><span>Indexed {workspaceMetrics?.indexed_artifact_count ?? 0}</span><span>Pending {workspaceMetrics?.pending_artifact_count ?? 0}</span></div></section>
            <MetricTimeline items={workspaceMetrics?.activity_by_day ?? []} />
            <MetricBars emptyLabel="Workspace changes will be summarized here." items={workspaceMetrics?.activity_actions ?? []} title="Recent activity" />
            <MetricBars emptyLabel="Team roles appear when members join this workspace." items={workspaceMetrics?.member_roles ?? []} summary={workspaceMetrics ? `${workspaceMetrics.member_count} people` : undefined} title="Team access" />
          </div>
        </section>
        <section className="shared-ai-overview">
          <PanelHeading icon={Brain} title="AI workspace overview" />
          <p className="shared-muted-copy">CAIRN writes a short project briefing from the indexed evidence in a new chat, with its sources. Ask follow-up questions there, export the answer or save it as a memory.</p>
          <div className="shared-ai-actions"><Button disabled={isLoading || !capabilities?.can_generate_ai_overview} onClick={() => askCairn(workspaceId, { capability: "workspace_overview", message: "" })} type="button" variant="secondary"><Brain size={ICON_SIZE.md} /> Brief me with CAIRN</Button></div>
        </section>
</>
  );
}
