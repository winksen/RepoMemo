import { useState } from "react";
import type { CairnBriefStatus } from "../types";
import { ASSISTANT_NAME } from "../lib/assistantName";
import { CairnLoader } from "./CairnLoader";
import { CairnBriefReview } from "./CairnBriefReview";
import { Button } from "./ui/button";

/**
 * What stands where the message box would be while CAIRN waits for an approved brief of the workspace (V0.9.159): it is setting up, an
 * administrator has to review what it wrote, or it could not write one. People who cannot sign off are told who they wait for; people
 * who can are given the way forward.
 */
export function CairnBriefNotice({ accessToken, brief, onPrepare, workspaceId }: { accessToken: string; brief: CairnBriefStatus; onPrepare: () => void; workspaceId: string }) {
  const signer = brief.can_sign;
  const [reviewing, setReviewing] = useState(false);
  if (brief.state === "ready") {
    return <div className="shared-cairn-setup" role="status">
      <strong>{ASSISTANT_NAME} waits for a review</strong>
      <p>{signer ? `${ASSISTANT_NAME} wrote a brief of this workspace. Read it, correct what is wrong and approve it to open ${ASSISTANT_NAME} here.` : "Waiting for an administrator to review CAIRN's brief of this workspace."}</p>
      {signer ? <Button onClick={() => setReviewing(true)} type="button" variant="main">Review the brief</Button> : null}
      {reviewing ? <CairnBriefReview accessToken={accessToken} onClose={() => setReviewing(false)} open workspaceId={workspaceId} /> : null}
    </div>;
  }
  if (brief.state === "failed" || brief.state === "rejected") {
    const rejected = brief.state === "rejected";
    return <div className="shared-cairn-setup" role="status">
      <strong>{rejected ? "The brief was rejected" : `${ASSISTANT_NAME} could not set itself up`}</strong>
      <p>{signer
        ? (rejected ? `Nothing was approved. Ask ${ASSISTANT_NAME} to prepare a new brief.` : brief.error ?? `${ASSISTANT_NAME} could not write its brief of this workspace.`)
        : "An administrator has to prepare CAIRN's brief of this workspace before it can answer."}</p>
      {signer ? <Button onClick={onPrepare} type="button" variant="main">Prepare a new brief</Button> : null}
    </div>;
  }
  return <div className="shared-cairn-setup" role="status">
    <p aria-live="polite" className="shared-thinking-row"><CairnLoader /><span className="shared-thinking">{ASSISTANT_NAME} is setting up…</span></p>
    <p>It is reading this workspace so it can answer well. This takes a moment, and an administrator reviews the result before {ASSISTANT_NAME} opens.</p>
  </div>;
}
