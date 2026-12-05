import { useState } from "react";
import { answerCopyText, answerExportMarkdown } from "../lib/answerExport";
import { saveBlob } from "../lib/saveBlob";
import { getSharedArtifact, getSharedArtifactLifecycle } from "../lib/sharedApi";
import type { AgentReply } from "../types";
import { apiMessage } from "../web/format";
import { routePath } from "../web/router";
import { Button } from "./ui/button";
import { CopyButton } from "./ui/copy-button";
import { showToast } from "./ui/toast";

/** Under a CAIRN answer (V0.11.55): copy it with its sources, or save it as a Markdown file whose citations link to the files. */
export function AnswerActions({ accessToken, question, reply, workspaceId }: { accessToken: string; question: string; reply: AgentReply; workspaceId: string }) {
  const [exporting, setExporting] = useState(false);

  async function exportMarkdown() {
    setExporting(true);
    try {
      const markdown = await answerExportMarkdown(
        question,
        { answer_markdown: reply.reply_markdown, citations: reply.citations },
        async (citation) => {
          const artifact = await getSharedArtifact(accessToken, citation.artifact_id);
          const lifecycle = await getSharedArtifactLifecycle(accessToken, citation.artifact_id);
          return {
            sourceId: artifact.summary.source_id,
            reviewStatus: lifecycle.status,
            contentHash: artifact.summary.content_hash,
            headingPath: artifact.chunks.find((chunk) => chunk.id === citation.chunk_id)?.heading_path ?? null,
          };
        },
        (citation) => `${window.location.origin}${routePath({ name: "artifact", workspaceId, artifactId: citation.artifact_id })}`,
      );
      await saveBlob(new Blob([markdown], { type: "text/markdown;charset=utf-8" }), "cairn-answer.md");
    } catch (error) {
      showToast("error", apiMessage(error, "The answer could not be exported."));
    } finally {
      setExporting(false);
    }
  }

  return <div className="shared-assistant-proposal-actions">
    <CopyButton label="Copy the answer with its sources" value={answerCopyText(reply.reply_markdown, reply.citations)} />
    <Button busy={exporting} onClick={() => void exportMarkdown()} type="button" variant="secondary">Export as Markdown</Button>
  </div>;
}
