import { useState } from "react";
import { Checkbox } from "../components/ui/checkbox";
import { showToast } from "../components/ui/toast";
import { invalidateKeys, workspaceKeys } from "../lib/queryClient";
import { getSharedArtifactLabels, setSharedArtifactLabels, type TaskLabel } from "../lib/sharedApi";
import { useServerState } from "../lib/useServerState";
import { apiMessage } from "./format";
import { LabelChip, useTaskLabels } from "./TaskLabels";

/** The labels on a file, in its provenance (V0.11.290): the workspace's labels, ticked by a writer and saved at once.
 *  Nothing is shown in a workspace that has no labels. */
export function ArtifactLabelsRow({ accessToken, workspaceId, artifactId, canWrite }: {
  accessToken: string;
  workspaceId: string;
  artifactId: string;
  canWrite: boolean;
}) {
  const [labels] = useTaskLabels(accessToken, workspaceId);
  const [current, setCurrent] = useServerState<TaskLabel[]>({
    key: workspaceKeys.artifactLabels(workspaceId, artifactId), fetch: () => getSharedArtifactLabels(accessToken, artifactId), initial: [],
  });
  const [saving, setSaving] = useState(false);
  if (!labels.length) return null;
  const ticked = current.map((label) => label.id);

  async function toggle(id: string) {
    setSaving(true);
    try {
      setCurrent(await setSharedArtifactLabels(accessToken, artifactId, ticked.includes(id) ? ticked.filter((entry) => entry !== id) : [...ticked, id]));
      // The Evidence list may be filtered by a label.
      await invalidateKeys([workspaceKeys.artifacts(workspaceId)]);
    } catch (error) {
      showToast("error", apiMessage(error, "The labels could not be saved."));
    } finally {
      setSaving(false);
    }
  }

  return <div><dt>Labels</dt><dd>
    {current.length ? current.map((label) => <LabelChip key={label.id} label={label} />) : <span className="shared-muted-copy">None</span>}
    {canWrite ? <details>
      <summary>Choose labels</summary>
      <div className="shared-task-label-pick">{labels.map((label) => (
        <Checkbox checked={ticked.includes(label.id)} disabled={saving} key={label.id} label={<LabelChip label={label} />} onCheckedChange={() => void toggle(label.id)} />
      ))}</div>
    </details> : null}
  </dd></div>;
}
