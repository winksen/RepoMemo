import { useEffect, useRef, useState } from "react";
import { Button } from "../components/ui/button";
import { SearchField } from "../components/ui/search-field";
import { splitOnWords } from "../lib/findInText";
import { workspaceKeys } from "../lib/queryClient";
import { readSharedPassages } from "../lib/sharedApi";
import { useServerState } from "../lib/useServerState";
import type { ReadPassage } from "../types";

/**
 * Find words in the open file (V0.14.128), in the text the index read, so a PDF, a document and a sheet are searched as
 * code is. Matches are counted, highlighted and stepped through with Enter.
 */
export function FindInFile({ accessToken, artifactId, workspaceId }: { accessToken: string; artifactId: string; workspaceId: string }) {
  const [words, setWords] = useState("");
  const [at, setAt] = useState(0);
  const [passages, , query] = useServerState<ReadPassage[]>({
    key: workspaceKeys.passages(workspaceId, artifactId, "all"), fetch: () => readSharedPassages(accessToken, artifactId), initial: [], enabled: words.trim().length > 1,
  });
  const found = words.trim().length > 1
    ? passages.map((passage) => ({ passage, parts: splitOnWords(passage.text, words) })).filter((entry) => entry.parts.length > 1)
    : [];
  const count = found.reduce((sum, entry) => sum + (entry.parts.length - 1) / 2, 0);
  const current = count ? ((at % count) + count) % count : 0;
  const mark = useRef<HTMLElement>(null);
  useEffect(() => { mark.current?.scrollIntoView?.({ block: "nearest" }); }, [current, count]);
  let seen = 0;
  return <section aria-label="Find in this file" className="shared-record-panel shared-find-in-file">
    <form onSubmit={(event) => { event.preventDefault(); setAt(current + 1); }}>
      <SearchField aria-label="Find in this file" onValueChange={(next) => { setWords(next); setAt(0); }} placeholder="Find in this file" value={words} />
      <Button disabled={!count} onClick={() => setAt(current - 1)} type="button" variant="secondary">Previous</Button>
      <Button disabled={!count} type="submit" variant="secondary">Next</Button>
      <span role="status">{words.trim().length < 2 ? "" : query.isLoading ? "Reading the file…" : count ? `${current + 1} of ${count}` : "No match"}</span>
    </form>
    {found.length ? <div className="shared-result-preview-text" tabIndex={0}>{found.map(({ passage, parts }) => <div key={passage.id}>
      <p className="shared-muted-copy">{passage.heading ?? ""}{passage.start_line ? ` · line ${passage.start_line}` : ""}</p>
      <pre>{parts.map((part, index) => {
        if (index % 2 === 0) return part;
        const here = seen++ === current;
        return <mark aria-current={here ? "true" : undefined} key={index} ref={here ? mark : undefined}>{part}</mark>;
      })}</pre>
    </div>)}</div> : null}
  </section>;
}
