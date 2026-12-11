import { useState } from "react";
import { ASSISTANT_NAME } from "../lib/assistantName";
import { workspaceKeys } from "../lib/queryClient";
import { getSharedCairnBrief, prepareSharedCairnBrief } from "../lib/sharedApi";
import { useServerState } from "../lib/useServerState";
import { apiMessage } from "../web/format";
import type { CairnBriefStatus } from "../types";
import { Button } from "./ui/button";
import { showToast } from "./ui/toast";

/**
 * Tells administrators that CAIRN's approved brief may be out of date (V0.11.295): the files added and retired since it was approved
 * are a fifth or more of the workspace. Approving a new brief clears it. Nobody else sees it, and nothing is shown while the brief fits.
 */
export function CairnBriefDriftNotice({ accessToken, workspaceId }: { accessToken: string; workspaceId: string }) {
  const [brief, setBrief] = useServerState<CairnBriefStatus | null>({
    key: workspaceKeys.cairnBrief(workspaceId), fetch: () => getSharedCairnBrief(accessToken, workspaceId), initial: null,
  });
  const [busy, setBusy] = useState(false);
  const drift = brief?.can_sign ? brief.drift : null;
  if (!drift?.drifted || brief?.draft) return null;

  async function refresh() {
    setBusy(true);
    try {
      setBrief(await prepareSharedCairnBrief(accessToken, workspaceId));
      showToast("success", `${ASSISTANT_NAME} is writing a new brief. You review it before it replaces the old one.`);
    } catch (error) {
      showToast("error", apiMessage(error, `${ASSISTANT_NAME} could not start a new brief.`));
    } finally {
      setBusy(false);
    }
  }

  return <div className="shared-cairn-setup" role="status">
    <strong>{ASSISTANT_NAME}&apos;s brief may be out of date</strong>
    <p>{drift.added} files were added and {drift.retired} retired since it was approved, out of {drift.files} now. {ASSISTANT_NAME} keeps answering from the approved brief until you approve a new one.</p>
    <Button busy={busy} onClick={() => void refresh()} type="button" variant="secondary">Refresh the brief</Button>
  </div>;
}
