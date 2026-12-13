import { useState } from "react";
import { DownloadSimple } from "@phosphor-icons/react";
import { chatExportMarkdown, type ExportedExchange } from "../lib/answerExport";
import { saveBlob } from "../lib/saveBlob";
import { getSharedArtifact, getSharedArtifactLifecycle } from "../lib/sharedApi";
import { apiMessage } from "../web/format";
import { routePath } from "../web/router";
import { Button } from "./ui/button";
import { IconButton } from "./ui/icon-button";
import { ICON_SIZE } from "./ui/icon";
import { showToast } from "./ui/toast";

/** Saves the whole chat as a Markdown file whose citations link to the files. */
export function ChatExport({ accessToken, exchanges, iconOnly = false, title, workspaceId }: { accessToken: string; exchanges: ExportedExchange[]; iconOnly?: boolean; title: string; workspaceId: string }) {
  const [exporting, setExporting] = useState(false);

  async function exportChat() {
    setExporting(true);
    try {
      const markdown = await chatExportMarkdown(
        title,
        exchanges,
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
      await saveBlob(new Blob([markdown], { type: "text/markdown;charset=utf-8" }), "cairn-chat.md");
    } catch (error) {
      showToast("error", apiMessage(error, "The chat could not be exported."));
    } finally {
      setExporting(false);
    }
  }

  return iconOnly
    ? <IconButton busy={exporting} label="Export chat" onClick={() => void exportChat()} size="sm" type="button"><DownloadSimple size={ICON_SIZE.md} /></IconButton>
    : <Button busy={exporting} onClick={() => void exportChat()} type="button" variant="secondary"><DownloadSimple size={ICON_SIZE.md} /> Export</Button>;
}
