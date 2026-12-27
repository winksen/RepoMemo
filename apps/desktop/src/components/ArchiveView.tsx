import { useState } from "react";
import { listSharedArchive, previewSharedArchiveEntry, type ArchiveListing } from "../lib/sharedApi";
import { workspaceKeys } from "../lib/queryClient";
import { useServerState } from "../lib/useServerState";
import type { ArtifactSummary, DocumentPreview } from "../types";
import { apiMessage, formatBytes } from "../web/format";
import { Button } from "./ui/button";
import { PreviewFailed } from "./PreviewFailed";
import { showToast } from "./ui/toast";
import { PreviewBody } from "./DocumentViewer";

/** The files of a ZIP archive, listed without unpacking it; one of an accepted kind opens below (V0.14.156). */
export function ArchiveView({ accessToken, artifact }: { accessToken: string; artifact: ArtifactSummary }) {
  const [listing, , query] = useServerState<ArchiveListing | null>({
    key: [...workspaceKeys.artifactPreview(artifact.workspace_id, artifact.id), "archive"], fetch: () => listSharedArchive(accessToken, artifact.id), initial: null,
  });
  const [opened, setOpened] = useState<{ name: string; preview: DocumentPreview } | null>(null);

  async function open(name: string) {
    try { setOpened({ name, preview: await previewSharedArchiveEntry(accessToken, artifact.id, name) }); }
    catch (error) { showToast("error", apiMessage(error, "The file could not be opened.")); }
  }

  if (query.isError) return <PreviewFailed accessToken={accessToken} artifactId={artifact.id} filename={artifact.path.split("/").pop() ?? artifact.title} reason={apiMessage(query.error, "The archive could not be read.")} />;
  if (!listing) return <p className="shared-muted-copy">Reading the archive…</p>;
  return <>
    <ul aria-label="Files in the archive" className="shared-version-list">
      {listing.entries.map((entry) => <li key={entry.name}>
        <div><strong>{entry.name}</strong><small>{formatBytes(entry.size_bytes)}</small></div>
        {entry.opens ? <div className="shared-version-actions"><Button onClick={() => void open(entry.name)} type="button" variant="secondary">Open</Button></div> : null}
      </li>)}
    </ul>
    {listing.total > listing.entries.length ? <p className="shared-muted-copy">Showing {listing.entries.length} of {listing.total} files.</p> : null}
    {opened ? <section aria-label={opened.name}><h3>{opened.name}</h3><PreviewBody pdfUrl={null} preview={opened.preview} /></section> : null}
  </>;
}
