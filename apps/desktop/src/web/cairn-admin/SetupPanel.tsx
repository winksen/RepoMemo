import { useState } from "react";
import { ListChecksIcon as ListChecks } from "@phosphor-icons/react";
import { CairnBriefReview } from "../../components/CairnBriefReview";
import { Badge } from "../../components/ui/badge";
import { Button } from "../../components/ui/button";
import { EmptyState } from "../../components/ui/empty-state";
import { PanelHeading } from "../../components/ui/panel-heading";
import { SkeletonTable } from "../../components/ui/skeleton";
import { Table } from "../../components/ui/table";
import { cairnAdminKeys } from "../../lib/queryClient";
import { getCairnSetup, prepareSharedCairnBrief } from "../../lib/sharedApi";
import { showToast } from "../../components/ui/toast";
import { apiMessage, formatTime } from "../format";
import { RefreshButton, useSystemData } from "../system/shared";
import { BuiltInModelOffer } from "./BuiltInModelOffer";
import { ChooseAi } from "./ChooseAi";
import { LocalModelsOffer } from "./LocalModelsOffer";
import { formatNumber } from "../../lib/locale";

const REFRESH_LABELS: Record<string, string> = {
  preparing: "a new brief is being written",
  ready: "a new brief waits for review",
  failed: "the last refresh failed",
  rejected: "the last refresh was rejected",
};

const STATE_LABELS: Record<string, string> = {
  none: "Not started",
  preparing: "Being written",
  ready: "Waiting for review",
  failed: "Failed",
  rejected: "Rejected",
  approved: "Approved",
};

/**
 * Where CAIRN's brief is in each workspace (V0.9.160): not started, being written, waiting for review, approved, rejected or failed.
 * A brief that waits for review opens in the review dialog; what it says is never in the table.
 */
export function SetupPanel({ accessToken, canChange, onOpenModels }: { accessToken: string; canChange: boolean; onOpenModels?: () => void }) {
  const [rows, isLoading, reload] = useSystemData(cairnAdminKeys.setup(), () => getCairnSetup(accessToken), { failure: "The setup overview could not be loaded.", refreshMs: (data) => (data?.some((row) => row.state === "preparing") ? 3000 : false) });
  const [reviewing, setReviewing] = useState<{ id: string; name: string } | null>(null);
  const waiting = (rows ?? []).filter((row) => row.state === "ready" || row.draft_state === "ready").length;
  async function refresh(workspaceId: string) {
    try {
      await prepareSharedCairnBrief(accessToken, workspaceId);
      showToast("success", "CAIRN is preparing a new brief. The one in force stays until you approve it.");
      await reload();
    } catch (error) {
      showToast("error", apiMessage(error, "A new brief could not be started."));
    }
  }
  return <>{canChange ? <><LocalModelsOffer accessToken={accessToken} /><BuiltInModelOffer accessToken={accessToken} /><ChooseAi accessToken={accessToken} onOpenModels={onOpenModels} /></> : null}<section className="shared-settings-group">
    <PanelHeading actions={<RefreshButton isLoading={isLoading} onClick={() => void reload()} />} description={rows ? `${waiting} ${waiting === 1 ? "brief waits" : "briefs wait"} for review` : "Loading"} icon={ListChecks} title="CAIRN's brief of each workspace" />
    {rows ? rows.length ? <Table className="rm-dense-table">
      <thead><tr><th scope="col">Organization</th><th scope="col">Workspace</th><th scope="col">Brief</th><th scope="col">Updated</th><th scope="col"><span className="sr-only">Actions</span></th></tr></thead>
      <tbody>{rows.map((row) => <tr key={row.workspace_id}>
        <td>{row.organization_name}</td>
        <th scope="row">{row.workspace_name}</th>
        <td><Badge>{STATE_LABELS[row.state] ?? row.state}</Badge>{row.state !== "approved" && !row.required ? <span className="shared-muted-copy"> · no text model, so CAIRN is not held</span> : null}
          {row.state === "approved" && row.draft_state ? <span className="shared-muted-copy"> · {REFRESH_LABELS[row.draft_state]}</span> : null}
          {row.state === "approved" && row.changes_since ? <span className="shared-muted-copy"> · {formatNumber(row.changes_since)} {row.changes_since === 1 ? "change" : "changes"} since approval</span> : null}</td>
        <td>{row.updated_at ? formatTime(row.updated_at) : <span className="shared-muted-copy">Never</span>}</td>
        <td>{canChange ? (row.state === "ready" || row.draft_state === "ready"
          ? <Button onClick={() => setReviewing({ id: row.workspace_id, name: row.workspace_name })} type="button" variant="secondary">Review</Button>
          : row.state === "approved" && row.draft_state !== "preparing"
            ? <Button onClick={() => void refresh(row.workspace_id)} type="button" variant="secondary">Refresh brief</Button>
            : null) : null}</td>
      </tr>)}</tbody>
    </Table> : <EmptyState title="No workspace yet" /> : isLoading ? <SkeletonTable label="Loading the setup overview" /> : null}
    {reviewing ? <CairnBriefReview accessToken={accessToken} onClose={() => { setReviewing(null); void reload(); }} open workspaceId={reviewing.id} workspaceName={reviewing.name} /> : null}
  </section></>;
}
