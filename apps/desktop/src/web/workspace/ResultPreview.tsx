import { useEffect, useRef } from "react";
import { FileTextIcon as FileText } from "@phosphor-icons/react";
import { readSharedPassages } from "../../lib/sharedApi";
import type { ReadPassage, SearchResult } from "../../types";
import { Button } from "../../components/ui/button";
import { PanelHeading } from "../../components/ui/panel-heading";
import { workspaceKeys } from "../../lib/queryClient";
import { useServerState } from "../../lib/useServerState";
import { citationLines } from "../format";

/** The file of a result at the lines that matched (V0.14.120), beside the list of results. */
export function ResultPreview({ accessToken, onClose, onOpen, onSimilar, result, workspaceId }: { accessToken: string; onClose: () => void; onOpen: () => void; /** Search for what is near the matched passage. */ onSimilar?: (text: string) => void; result: SearchResult; workspaceId: string }) {
  const [passages, , query] = useServerState<ReadPassage[]>({
    key: workspaceKeys.passages(workspaceId, result.artifact_id, result.chunk_id), fetch: () => readSharedPassages(accessToken, result.artifact_id, result.chunk_id), initial: [],
  });
  const matched = useRef<HTMLPreElement>(null);
  useEffect(() => { matched.current?.scrollIntoView?.({ block: "nearest" }); }, [passages]);
  return <section aria-label={`Preview of ${result.title}`} className="shared-result-preview">
    <PanelHeading icon={FileText} level={3} title={result.title} />
    <p className="shared-search-result-path">{result.path}{citationLines(result)}</p>
    <div className="shared-result-preview-text" tabIndex={0}>
      {query.isLoading ? <p className="shared-muted-copy" role="status">Reading the file…</p> : null}
      {query.error ? <p className="shared-muted-copy" role="status">The passage could not be read: the file may have changed.</p> : null}
      {passages.map((passage) => passage.id === result.chunk_id
        ? <pre aria-current="true" key={passage.id} ref={matched}>{passage.text}</pre>
        : <pre key={passage.id}>{passage.text}</pre>)}
    </div>
    <div className="shared-detail-actions"><Button onClick={onOpen} type="button" variant="main">Open the file</Button>{onSimilar ? <Button disabled={!passages.length} onClick={() => onSimilar(passages.find((passage) => passage.id === result.chunk_id)?.text ?? result.snippet)} type="button" variant="secondary">Similar to this</Button> : null}<Button onClick={onClose} type="button" variant="secondary">Close preview</Button></div>
  </section>;
}
