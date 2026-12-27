import { PanelHeading } from "../components/ui/panel-heading";
import { CairnIcon } from "../components/CairnIcon";
import { workspaceKeys } from "../lib/queryClient";
import { getSharedFileDigest, getSharedFolderDigest } from "../lib/sharedApi";
import { useServerState } from "../lib/useServerState";
import type { FileDigest } from "../types";

/** What a file says in a few sentences (V0.14.109), when it has been described. */
export function FileDigestPanel({ accessToken, artifactId, workspaceId }: { accessToken: string; artifactId: string; workspaceId: string }) {
  const [digest] = useServerState<FileDigest | null>({ key: workspaceKeys.digest(workspaceId, artifactId), fetch: () => getSharedFileDigest(accessToken, artifactId), initial: null });
  if (!digest) return null;
  return <section className="shared-record-panel">
    <PanelHeading description={`Written by ${digest.model}; check it against the file`} icon={CairnIcon} title="In short" />
    <p>{digest.summary}</p>
    {digest.key_terms.length ? <p className="shared-muted-copy">{digest.key_terms.join(" · ")}</p> : null}
    {digest.questions.length ? <><h3>Answers</h3><ul>{digest.questions.map((question) => <li key={question}>{question}</li>)}</ul></> : null}
  </section>;
}

/** What a folder holds (V0.14.111), above its files. */
export function FolderDigestNote({ accessToken, folderId, workspaceId }: { accessToken: string; folderId: string; workspaceId: string }) {
  const [digest] = useServerState<FileDigest | null>({ key: workspaceKeys.digest(workspaceId, folderId), fetch: () => getSharedFolderDigest(accessToken, workspaceId, folderId), initial: null });
  return digest ? <p className="shared-muted-copy" title={`Written by ${digest.model} from the descriptions of its files`}>{digest.summary}</p> : null;
}
