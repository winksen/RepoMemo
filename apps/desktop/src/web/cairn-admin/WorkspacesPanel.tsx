import { useEffect, useState } from "react";
import { AiPolicySettings } from "../../components/AiPolicySettings";
import { AiSettingsGroup } from "../../components/AiSettingsGroup";
import { Combobox } from "../../components/ui/combobox";
import { Field } from "../../components/ui/field";
import { formatNumber } from "../../lib/locale";
import { getSharedWorkspaceMetrics } from "../../lib/sharedApi";
import type { SharedWorkspace } from "../../types";
import { INDEX_POLL_ATTEMPTS, INDEX_POLL_INTERVAL_MS } from "../constants";
import { currentSearch } from "../router";
import { AiUsagePanel } from "../settings/AiUsagePanel";
import { useMetrics } from "../workspace/data";
import { WorkspaceCairnPanel } from "../workspace/WorkspaceCairnPanel";

/** A workspace the person administers, with the name of its organization. */
export type AdministeredWorkspace = SharedWorkspace & { organizationName?: string };

/** Everything one workspace sets about AI: its models, who may use AI and what it has used. `?workspace=` chooses it. */
export function WorkspacesPanel({ accessToken, workspaces }: { accessToken: string; workspaces: AdministeredWorkspace[] }) {
  const [chosen, setChosen] = useState(() => new URLSearchParams(currentSearch()).get("workspace") ?? "");
  const current = workspaces.find((entry) => entry.workspace.id === chosen) ?? workspaces[0];
  return <>
    {workspaces.length > 1 ? <Field label="Workspace">{(control) => <Combobox aria-label="Workspace" id={control.id} onValueChange={setChosen} options={workspaces.map((entry) => ({ label: entry.workspace.name, description: entry.organizationName, value: entry.workspace.id }))} value={current.workspace.id} />}</Field> : null}
    <OneWorkspace accessToken={accessToken} entry={current} key={current.workspace.id} />
  </>;
}

function OneWorkspace({ accessToken, entry }: { accessToken: string; entry: AdministeredWorkspace }) {
  const id = entry.workspace.id;
  const [metrics, setMetrics] = useMetrics(accessToken, id);
  const embedded = metrics?.embedded_chunk_count ?? null;
  const total = metrics?.chunk_count ?? 0;
  const pending = embedded !== null && embedded < total;
  // Embedding runs in the background on the server: follow it for a while, and stop if it stalls.
  useEffect(() => {
    if (!pending) return;
    let attempts = 0;
    const timer = window.setInterval(async () => {
      attempts += 1;
      try { setMetrics(await getSharedWorkspaceMetrics(accessToken, id)); } catch { /* try again */ }
      if (attempts >= INDEX_POLL_ATTEMPTS) window.clearInterval(timer);
    }, INDEX_POLL_INTERVAL_MS);
    return () => window.clearInterval(timer);
  }, [accessToken, id, pending, setMetrics]);
  const embeddingStatus = embedded === null ? null
    : total === 0 ? "No indexed passages yet. They are embedded as soon as files are indexed."
      : pending ? `${formatNumber(embedded)} of ${formatNumber(total)} passages embedded so far…`
        : `All ${formatNumber(total)} indexed passages are searchable by meaning.`;
  return <AiSettingsGroup>
    <WorkspaceCairnPanel accessToken={accessToken} embeddingStatus={embeddingStatus} organization={entry.organizationName ? { id: entry.organization_id, name: entry.organizationName } : undefined} workspaceId={id} />
    <AiPolicySettings accessToken={accessToken} workspaceId={id} />
    <AiUsagePanel accessToken={accessToken} workspaceId={id} />
  </AiSettingsGroup>;
}
