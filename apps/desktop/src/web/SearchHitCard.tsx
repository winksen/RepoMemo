import type { SearchResult } from "../types";
import { Badge } from "../components/ui/badge";
import { Button } from "../components/ui/button";
import { renderHighlightedSnippet } from "./common";
import { markWords, searchedWords } from "../lib/markWords";
import { artifactTypeLabel, citationLines, lastChangeLabel } from "./format";

const STATUS_LABELS: Record<string, string> = {
  active: "Current",
  verified: "Verified",
  needs_review: "Needs review",
  outdated: "Outdated",
  superseded: "Superseded",
};

export function SearchHitCard({ result, query, onOpen, workspaceName, typeLabels, explained, otherNames = [] }: {
  result: SearchResult;
  query: string;
  onOpen: () => void;
  workspaceName?: string;
  typeLabels?: Record<string, string>;
  /** Say what placed the result. */
  explained?: boolean;
  /** Names the glossary gives the words that were searched for. */
  otherNames?: string[];
}) {
  const words = searchedWords([query, ...otherNames].join(" "));
  const title = markWords(result.title, words);
  const path = markWords(result.path, words);
  // A passage found by words arrives marked; one found by name or meaning is marked here.
  const snippet = result.snippet.includes("<mark>") ? result.snippet : markWords(result.snippet, words);
  const nothingMarked = ![title, path, snippet].some((text) => text.includes("<mark>"));
  const match = result.match_kind === "keyword_and_semantic" ? "Keyword and semantic match"
    : result.match_kind === "semantic" ? "Semantic match"
    : result.match_kind === "name" ? "Name match"
    : result.match_kind === "keyword" ? `Keyword match: “${query.trim()}”` : "Match type unavailable";
  return <Button className="shared-search-result" onClick={onOpen} type="button" variant="secondary">
    <span className="shared-search-result-heading"><strong>{renderHighlightedSnippet(title)}</strong>{result.status ? <Badge className="shared-search-status" tone={result.status === "verified" ? "success" : result.status === "needs_review" ? "warning" : result.status === "outdated" || result.status === "superseded" ? "danger" : "neutral"}>{STATUS_LABELS[result.status] ?? result.status}</Badge> : null}</span>
    <span className="shared-search-result-meta">{workspaceName ? `${workspaceName} · ` : ""}{artifactTypeLabel(result.artifact_type, typeLabels)} · {result.source_name}{result.last_author ? ` · last changed by ${lastChangeLabel(result.last_author, result.last_changed_at)}` : ""}</span>
    <span className="shared-search-result-path">{renderHighlightedSnippet(path)}{citationLines(result)}</span>
    <span className="shared-search-match">{nothingMarked ? <mark>{match}</mark> : match}</span>
    {explained && result.reasons?.length ? <span className="shared-search-match">{result.reasons.join(" · ")}</span> : null}
    <p className="shared-search-citation-preview">{renderHighlightedSnippet(snippet)}</p>
  </Button>;
}
