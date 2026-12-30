import type { MemoryReviewReason } from "../types";
import { Button } from "./ui/button";

/**
 * Why a memory card needs another look. Confirming saves the card as it is, which settles a file that changed; it cannot bring back
 * evidence that is gone, so it is not offered then.
 */
export function MemoryReviewPanel({ isBusy, onConfirm, onOpenArtifact, reasons }: {
  isBusy: boolean;
  /** Left out for someone who may not write. */
  onConfirm?: () => void;
  onOpenArtifact: (artifactId: string) => void;
  reasons: MemoryReviewReason[];
}) {
  const isMissing = reasons.some((reason) => reason.kind === "missing");
  return <section className="shared-record-panel shared-review-panel">
    <h2>Needs review</h2>
    <p className="shared-muted-copy">{isMissing
      ? "Cited evidence is gone. Remove its citation under Changes, or edit the card."
      : "Cited evidence changed. Check the card, edit it or its evidence, or confirm it as it is."}</p>
    <ul>{reasons.map((reason, index) => {
      const artifactId = reason.artifact_id;
      return <li key={`${reason.kind}-${index}`}>{reason.detail}{artifactId ? <> <button className="shared-assistant-citation" onClick={() => onOpenArtifact(artifactId)} type="button">Open</button></> : null}</li>;
    })}</ul>
    {onConfirm && !isMissing ? <Button busy={isBusy} onClick={onConfirm} variant="secondary">Confirm as it is</Button> : null}
  </section>;
}
