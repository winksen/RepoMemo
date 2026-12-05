import { Brain, ChartBar as Chart, Code, ArrowsClockwise as Refresh, } from "@phosphor-icons/react";
import { askCairn } from "../askCairn";
import { Button } from "../../components/ui/button";
import { PanelHeading } from "../../components/ui/panel-heading";
import { formatBytes } from "../format";
import { pulseCard, pulseCardIds } from "./pulseCards";
import { MetricBars, MetricTimeline } from "../common";
import { useCapabilities, useMetrics, useOverview, useTemplate } from "./data";
import { type WorkspacePage } from "./page";
import { OnboardingChecklist } from "../../components/OnboardingChecklist";
import { SampleWorkspaceNotice } from "../../components/SampleWorkspace";
import { isSampleWorkspace } from "../../lib/sampleWorkspace";
import { ICON_SIZE } from "../../components/ui/icon";

export function OverviewSection({ page }: { page: WorkspacePage }) {
  const { accessToken, workspace, workspaceId, canInspectIndex, isLoading } = page;
  const [overview] = useOverview(accessToken, workspaceId);
  const isSample = isSampleWorkspace(workspace.workspace.name);
  const [template] = useTemplate(accessToken, workspaceId);
  const [workspaceMetrics] = useMetrics(accessToken, workspaceId);
  const [capabilities] = useCapabilities(accessToken, workspaceId);
  return (
<>
        {isSample ? <SampleWorkspaceNotice accessToken={accessToken} canDelete={page.canManageWorkspace} onDeleted={page.onWorkspaceDeleted} workspaceId={workspaceId} /> : null}
        <OnboardingChecklist accessToken={accessToken} key={workspaceId} sampleOrganizationId={isSample ? undefined : workspace.organization_id} workspaceId={workspaceId} />
        <><div className="shared-evidence-summary">
          <span><strong>{overview?.artifact_count ?? "—"}</strong> artifacts</span>{canInspectIndex ? <span><strong>{overview?.chunk_count ?? "—"}</strong> indexed chunks</span> : null}<span><strong>{overview?.memory_card_count ?? "—"}</strong> memory cards</span>
        </div>
        <section className="shared-metrics-dashboard" aria-labelledby="workspace-metrics-heading">
          <PanelHeading description={workspaceMetrics ? "Live API snapshot" : "Loading metrics…"} icon={Chart} id="workspace-metrics-heading" title="Workspace pulse" />
          <div className="shared-metric-highlights">
            {pulseCardIds(template?.overview.cards).map((id) => pulseCard(id, workspaceMetrics, overview))}
          </div>
          <div className="shared-metric-visuals">
            <section className="shared-metric-panel shared-metric-coverage"><div><h3>Indexing coverage</h3><span>{workspaceMetrics ? `${workspaceMetrics.pending_artifact_count} waiting to be indexed` : "Loading…"}</span></div><div className="shared-coverage-track" aria-label="Artifact indexing coverage" role="img"><span style={{ width: `${workspaceMetrics?.artifact_count ? (workspaceMetrics.indexed_artifact_count / workspaceMetrics.artifact_count) * 100 : 0}%` }} /></div><div className="shared-coverage-legend"><span>Indexed {workspaceMetrics?.indexed_artifact_count ?? 0}</span><span>Pending {workspaceMetrics?.pending_artifact_count ?? 0}</span></div></section>
            <MetricBars emptyLabel="Evidence types appear after you add files." items={workspaceMetrics?.artifact_types ?? []} title="Evidence by type" />
            <MetricBars emptyLabel="Storage distribution appears after you add files." formatValue={formatBytes} items={workspaceMetrics?.artifact_bytes_by_type ?? []} title="Storage by evidence type" />
            <MetricBars emptyLabel="Languages appear after indexed files are detected." items={workspaceMetrics?.languages ?? []} title="Languages in evidence" />
            <MetricTimeline items={workspaceMetrics?.activity_by_day ?? []} />
            <MetricBars emptyLabel="Workspace changes will be summarized here." items={workspaceMetrics?.activity_actions ?? []} title="Recent activity" />
            <MetricBars emptyLabel="Team roles appear when members join this workspace." items={workspaceMetrics?.member_roles ?? []} summary={workspaceMetrics ? `${workspaceMetrics.member_count} people` : undefined} title="Team access" />
          </div>
        </section></>
        <section className="shared-ai-overview">
          <PanelHeading icon={Brain} title="AI workspace overview" />
          <p className="shared-muted-copy">CAIRN writes a short project briefing from the indexed evidence in a new chat, with its sources. Ask follow-up questions there, export the answer or save it as a memory.</p>
          <div className="shared-ai-actions"><Button disabled={isLoading || !capabilities?.can_generate_ai_overview} onClick={() => askCairn(workspaceId, { capability: "workspace_overview", message: "" })} type="button" variant="secondary"><Brain size={ICON_SIZE.md} /> Brief me with CAIRN</Button></div>
        </section>
</>
  );
}
