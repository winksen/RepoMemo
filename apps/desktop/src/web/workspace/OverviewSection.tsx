import { SafeMarkdown } from "../../components/SafeMarkdown";
import { Brain, ChartBar as Chart, Code, CircleNotch as Loader, ArrowsClockwise as Refresh, LockKey as Shield } from "@phosphor-icons/react";
import { generateSharedWorkspaceAiOverview } from "../../lib/sharedApi";
import { type WorkspaceAiOverview } from "../../types";
import { Button } from "../../components/ui/button";
import { PanelHeading } from "../../components/ui/panel-heading";
import { apiMessage, formatBytes } from "../format";
import { pulseCard, pulseCardIds } from "./pulseCards";
import { EvidenceUsed, MetricBars, MetricTimeline } from "../common";
import { useCapabilities, useMetrics, useOverview, useTemplate } from "./data";
import { type WorkspacePage, sectionState } from "./page";
import { OnboardingChecklist } from "../../components/OnboardingChecklist";
import { SampleWorkspaceNotice } from "../../components/SampleWorkspace";
import { isSampleWorkspace } from "../../lib/sampleWorkspace";
import { ICON_SIZE } from "../../components/ui/icon";

export function OverviewSection({ page }: { page: WorkspacePage }) {
  const { accessToken, workspace, workspaceId, canWrite, canInspectIndex, isLoading, isSubmitting, setIsSubmitting, setError, onOpenArtifact, draftMemoryFromAnswer } = page;
  const useS = sectionState(page.store, "overview");
  const [aiOverview, setAiOverview] = useS<WorkspaceAiOverview | null>("aiOverview", null);
  const [overview] = useOverview(accessToken, workspaceId);
  const isSample = isSampleWorkspace(workspace.workspace.name);
  const [template] = useTemplate(accessToken, workspaceId);
  const [workspaceMetrics] = useMetrics(accessToken, workspaceId);
  const [capabilities] = useCapabilities(accessToken, workspaceId);
  async function generateAiOverview() {
    setIsSubmitting(true); setError(null);
    try { setAiOverview(await generateSharedWorkspaceAiOverview(accessToken, workspace.workspace.id)); } catch (requestError) { setError(apiMessage(requestError)); } finally { setIsSubmitting(false); }
  }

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
        <section className="shared-ai-overview" aria-live="polite">
          <PanelHeading description={aiOverview?.provider_name ? aiOverview.provider_name : null} icon={Brain} title="AI workspace overview" />
          {aiOverview?.summary_markdown ? <div className="shared-markdown shared-ai-answer"><SafeMarkdown>{aiOverview.summary_markdown}</SafeMarkdown></div> : <p className="shared-muted-copy">Generate a concise project briefing from indexed evidence. RepoMemo only uses an enabled provider configured for this workspace and returns the source citations with the result.</p>}
          {aiOverview?.warnings.length ? <div className="shared-ai-overview-warning">{aiOverview.warnings.map((warning) => <p key={warning}>{warning}</p>)}</div> : null}
          {aiOverview?.citations.length ? <EvidenceUsed accessToken={accessToken} citations={aiOverview.citations} onOpenArtifact={onOpenArtifact} /> : null}
          <div className="shared-ai-actions"><Button disabled={isSubmitting || isLoading || !capabilities?.can_generate_ai_overview} onClick={() => void generateAiOverview()} type="button" variant="secondary">{isSubmitting ? <Loader className="spin" size={ICON_SIZE.md} /> : <Brain size={ICON_SIZE.md} />}{aiOverview?.summary_markdown ? "Refresh AI overview" : "Generate AI overview"}</Button>{canWrite && aiOverview?.summary_markdown ? <Button disabled={isSubmitting} onClick={() => draftMemoryFromAnswer("Workspace overview", aiOverview.summary_markdown ?? "", "AI workspace overview", aiOverview.citations)} type="button" variant="secondary"><Shield size={ICON_SIZE.md} /> Save as memory</Button> : null}</div>
        </section>
</>
  );
}
