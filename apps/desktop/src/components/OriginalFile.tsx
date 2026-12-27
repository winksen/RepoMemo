import type { ReactNode } from "react";
import { downloadSharedArtifactFile } from "../lib/sharedApi";
import { workspaceKeys } from "../lib/queryClient";
import { useServerState } from "../lib/useServerState";
import type { ArtifactSummary } from "../types";

/** The largest original a preview reads in the browser. */
const MAX_BYTES = 10 * 1024 * 1024;

/**
 * The text of the original file, for a preview drawn from it. `children` answers nothing when it cannot read it, and
 * `fallback` (the extracted text) is shown then, as for a file too large to read here.
 */
export function OriginalFile({ accessToken, artifact, children, fallback }: { accessToken: string; artifact: ArtifactSummary; children: (text: string) => ReactNode; fallback: ReactNode }) {
  const readable = artifact.size_bytes <= MAX_BYTES;
  const [text, , query] = useServerState<string | null>({
    key: [...workspaceKeys.artifactFile(artifact.workspace_id, artifact.id), "text"],
    fetch: async () => (await downloadSharedArtifactFile(accessToken, artifact.id)).text(),
    initial: null,
    enabled: readable,
  });
  if (!readable || query.isError) return <>{fallback}</>;
  if (text === null) return <p className="shared-muted-copy">Loading preview…</p>;
  return <>{children(text) ?? fallback}</>;
}
