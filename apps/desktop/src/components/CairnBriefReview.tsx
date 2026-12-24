import { useState } from "react";
import { workspaceKeys } from "../lib/queryClient";
import { approveSharedCairnBrief, editSharedCairnBriefSection, getSharedCairnBrief, rejectSharedCairnBrief } from "../lib/sharedApi";
import { useServerState } from "../lib/useServerState";
import type { CairnBriefStatus } from "../types";
import { apiMessage, formatTime } from "../web/format";
import { ASSISTANT_NAME } from "../lib/assistantName";
import { Button } from "./ui/button";
import { Dialog, DialogCancel } from "./ui/dialog";
import { EmptyState } from "./ui/empty-state";
import { SkeletonDocument } from "./ui/skeleton";
import { Textarea } from "./ui/textarea";
import { showToast } from "./ui/toast";
import { formatNumber } from "../lib/locale";
import { BRIEF_SECTION_CHARS } from "../lib/limits";

/** The most characters of one section; the server says the same. */
const SECTION_CHARS = BRIEF_SECTION_CHARS;

/**
 * An administrator reads CAIRN's brief of a workspace before CAIRN opens there (V0.9.160): each section with the sources it rests on,
 * which can be corrected or removed, and then the whole is approved or rejected. Approving opens CAIRN in the workspace.
 */
export function CairnBriefReview({ accessToken, onClose, open, workspaceId, workspaceName }: {
  accessToken: string;
  onClose: () => void;
  open: boolean;
  workspaceId: string;
  workspaceName?: string;
}) {
  const [status, setStatus] = useServerState<CairnBriefStatus | null>({
    key: workspaceKeys.cairnBrief(workspaceId),
    fetch: () => getSharedCairnBrief(accessToken, workspaceId),
    initial: null,
    staleTime: 0,
    enabled: open,
  });
  const [edits, setEdits] = useState<Record<string, string>>({});
  const [busy, setBusy] = useState<string | null>(null);
  const draft = status?.draft && status.draft.state === "ready" ? status.draft : null;

  async function act(name: string, run: () => Promise<CairnBriefStatus>, done: string) {
    setBusy(name);
    try {
      setStatus(await run());
      showToast("success", done);
      return true;
    } catch (error) {
      showToast("error", apiMessage(error, "That could not be done."));
      return false;
    } finally {
      setBusy(null);
    }
  }
  async function save(key: string, body: string | null) {
    if (await act(`edit:${key}`, () => editSharedCairnBriefSection(accessToken, workspaceId, key, body), body === null ? "Section removed." : "Section saved.")) {
      setEdits((current) => Object.fromEntries(Object.entries(current).filter(([name]) => name !== key)));
    }
  }
  async function decide(kind: "approve" | "reject") {
    const done = kind === "approve" ? `${ASSISTANT_NAME} is open in this workspace.` : "The brief was rejected.";
    const run = () => (kind === "approve" ? approveSharedCairnBrief(accessToken, workspaceId) : rejectSharedCairnBrief(accessToken, workspaceId));
    if (await act(kind, run, done)) onClose();
  }

  const footer = <>
    <DialogCancel label="Close" onClick={onClose} />
    {draft ? <>
      <Button busy={busy === "reject"} disabled={busy !== null} onClick={() => void decide("reject")} type="button" variant="secondary">Reject</Button>
      <Button busy={busy === "approve"} disabled={busy !== null || !draft.sections.length} type="submit" variant="main">Approve</Button>
    </> : null}
  </>;
  return <Dialog description="What CAIRN believes about the workspace. Only what you approve is given to it." footer={footer} onClose={onClose} onSubmit={() => { if (draft) void decide("approve"); }} open={open} size="lg" title={`Review ${ASSISTANT_NAME}'s brief${workspaceName ? ` of ${workspaceName}` : ""}`}>
    {draft ? <div className="shared-brief-sections">
      {status?.approved ? <p className="shared-muted-copy">The brief approved {status.approved.approved_at ? formatTime(status.approved.approved_at) : "earlier"} stays in force until you approve this one.{status.changes_since ? ` ${formatNumber(status.changes_since)} ${status.changes_since === 1 ? "change" : "changes"} to the workspace since then.` : ""}</p> : null}
      {draft.sections.map((section) => {
        const text = edits[section.key] ?? section.body;
        const changed = text.trim() !== section.body;
        return <section className="shared-brief-section" key={section.key}>
          <h3>{section.title}{section.edited ? <small> · edited</small> : null}</h3>
          <Textarea aria-label={`${section.title} text`} maxLength={SECTION_CHARS} onChange={(event) => setEdits((current) => ({ ...current, [section.key]: event.target.value }))} rows={4} value={text} />
          {section.sources.length ? <small className="shared-muted-copy">Based on {section.sources.join(", ")}</small> : null}
          <div className="shared-brief-section-actions">
            <Button busy={busy === `edit:${section.key}`} disabled={busy !== null || !changed || !text.trim()} onClick={() => void save(section.key, text.trim())} type="button" variant="secondary">Save section</Button>
            <Button disabled={busy !== null} onClick={() => void save(section.key, null)} type="button" variant="secondary">Remove</Button>
          </div>
        </section>;
      })}
      {draft.sections.length ? null : <p className="shared-muted-copy">Every section was removed. Reject the brief and prepare a new one.</p>}
    </div> : status ? <EmptyState description={status.state === "approved" ? "A brief is already in force here. Nothing waits for review." : "No brief waits for review in this workspace."} title="Nothing to review" /> : <SkeletonDocument label="Loading the brief" />}
  </Dialog>;
}
