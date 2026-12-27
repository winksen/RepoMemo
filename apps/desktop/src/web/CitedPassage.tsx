import { useEffect, useRef } from "react";
import { workspaceKeys } from "../lib/queryClient";
import { readSharedPassages } from "../lib/sharedApi";
import { useServerState } from "../lib/useServerState";
import type { ReadPassage } from "../types";

/** The passage a result pointed at, marked and in view (V0.14.148); `onPage` gets the page of a PDF passage. */
export function CitedPassage({ accessToken, artifactId, onPage, passageId, workspaceId }: { accessToken: string; artifactId: string; onPage: (page: number | null) => void; passageId: string; workspaceId: string }) {
  const [passages] = useServerState<ReadPassage[]>({
    key: workspaceKeys.passages(workspaceId, artifactId, "all"), fetch: () => readSharedPassages(accessToken, artifactId), initial: [],
  });
  const passage = passages.find((entry) => entry.id === passageId);
  const page = Number(/^Page (\d+)/.exec(passage?.heading ?? "")?.[1]) || null;
  const box = useRef<HTMLElement>(null);
  useEffect(() => { onPage(page); box.current?.scrollIntoView?.({ block: "nearest" }); }, [passage?.id, page]);
  if (!passage) return null;
  return <section aria-label="Cited passage" className="shared-record-panel" ref={box}>
    <h2>Cited passage</h2>
    <p className="shared-muted-copy">{passage.heading ?? ""}{passage.start_line ? ` · line ${passage.start_line}` : ""}</p>
    <div className="shared-result-preview-text" tabIndex={0}><pre><mark>{passage.text}</mark></pre></div>
  </section>;
}
