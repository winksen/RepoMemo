import { workspaceKeys } from "../lib/queryClient";
import { getSharedRelated } from "../lib/sharedApi";
import { useServerState } from "../lib/useServerState";
import type { RelatedItem } from "../types";
import { routePath } from "./router";

/** The next documents to read (V0.14.116): the files and memory cards nearest to this one, and why. */
export function RelatedItems({ accessToken, artifactId, onOpenArtifact, workspaceId }: { accessToken: string; artifactId: string; onOpenArtifact: (artifactId: string) => void; workspaceId: string }) {
  const [items] = useServerState<RelatedItem[]>({ key: workspaceKeys.related(workspaceId, artifactId), fetch: () => getSharedRelated(accessToken, artifactId), initial: [] });
  if (!items.length) return null;
  return <section className="shared-record-panel">
    <h2>Related</h2>
    <ul>{items.map((item) => <li key={item.id}>{item.kind === "card" ? <a href={routePath({ name: "memory-card", workspaceId, cardId: item.id })}>{item.title}</a> : <button className="rm-map-link" onClick={() => onOpenArtifact(item.id)} type="button">{item.title}</button>} <span className="shared-muted-copy">{item.kind === "card" ? "Memory card · " : ""}{item.reason}</span></li>)}</ul>
  </section>;
}
