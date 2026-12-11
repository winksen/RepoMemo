import { getSharedConnections } from "../lib/sharedApi";
import { workspaceKeys } from "../lib/queryClient";
import { useServerState } from "../lib/useServerState";
import type { Connection } from "../types";

const KIND_LABEL: Record<string, string> = { file: "File", card: "Memory card", task: "Task", project: "Project", folder: "Folder" };

/** What the thing is, and how it relates: the words come from the relation and which way it points. */
function describe(connection: Connection): string {
  const from = connection.direction === "from";
  switch (connection.relation) {
    case "cites": return from ? "cites this file" : "is cited here";
    case "links_to": return from ? "links to this file" : "is linked from this file";
    case "mentions": return from ? "names this file" : "is named here";
    case "superseded_by": return from ? "was replaced by this file" : "replaces this file";
    case "references": return from ? "refers to this file" : "is referred to here";
    default: return connection.relation.replace(/_/g, " ");
  }
}

/** Everything a file is connected to, from the one model of relations (V0.11.293): memory cards that cite it, documents that
 *  link to it, the tasks and projects that refer to it, and the files that replace it or that it replaces. Shown only when
 *  there is something to show. */
export function ArtifactConnectionsPanel({ accessToken, workspaceId, artifactId, onOpenArtifact }: {
  accessToken: string;
  workspaceId: string;
  artifactId: string;
  onOpenArtifact: (artifactId: string) => void;
}) {
  const [connections] = useServerState<Connection[]>({
    key: workspaceKeys.connections(workspaceId, "file", artifactId), fetch: () => getSharedConnections(accessToken, workspaceId, "file", artifactId), initial: [],
  });
  // What names or links to this file is listed by Linked from and Mentioned in, just above.
  const listed = connections.filter((connection) => !(connection.direction === "from" && (connection.relation === "links_to" || connection.relation === "mentions")));
  if (!listed.length) return null;
  return <section className="shared-record-panel">
    <h2>Connections</h2>
    <p className="shared-muted-copy">What cites, links to, replaces or refers to this file.</p>
    <ul className="rm-mention-links">
      {listed.map((connection) => <li key={`${connection.relation}-${connection.direction}-${connection.kind}-${connection.id}`}>
        {connection.kind === "file"
          ? <button className="rm-map-link" onClick={() => onOpenArtifact(connection.id)} type="button">{connection.title}</button>
          : <strong>{connection.title}</strong>}
        <span className="rm-map-muted"> · {KIND_LABEL[connection.kind] ?? connection.kind} · {describe(connection)}{connection.origin === "text" ? " (from its text)" : ""}</span>
      </li>)}
    </ul>
  </section>;
}
