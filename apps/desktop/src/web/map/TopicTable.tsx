import type { KnowledgeEdge, KnowledgeNode } from "../../types";
import { Table } from "../../components/ui/table";
import { topicsOf } from "./clusters";

/** How many files of a topic are named before the rest are counted. */
const NAMED = 6;

/** The map read by topic (V0.14.112): files that say the same things, under the word or reference they share most. */
export function TopicTable({ edges, nodes, onSelect }: { edges: KnowledgeEdge[]; nodes: KnowledgeNode[]; onSelect: (id: string) => void }) {
  const topics = topicsOf(nodes, edges);
  const titles = new Map(nodes.map((node) => [node.id, node.title]));
  if (!topics.length) return <p className="shared-muted-copy">No topic yet: files join one when they are linked.</p>;
  return <Table>
    <caption className="sr-only">Topics and their files</caption>
    <thead><tr><th scope="col">Topic</th><th scope="col">Files</th></tr></thead>
    <tbody>{topics.map(({ label, members }) => <tr key={members[0]}>
      <th scope="row">{label}</th>
      <td>{members.slice(0, NAMED).map((id, at) => <span key={id}>{at ? ", " : ""}<button className="rm-map-link" onClick={() => onSelect(id)} type="button">{titles.get(id)}</button></span>)}{members.length > NAMED ? ` and ${members.length - NAMED} more` : ""}</td>
    </tr>)}</tbody>
  </Table>;
}
