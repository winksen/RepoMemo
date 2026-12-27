import { layoutGraph, type Point } from "../../lib/forceLayout";
import type { KnowledgeEdge } from "../../types";

/** A group of files that belong together, as the box drawn around it. */
export interface Cluster { key: string; label: string; x: number; y: number; width: number; height: number }

/**
 * Who belongs with whom: every node takes the group most of its links point to, until nothing changes (label
 * propagation). Nodes and ties are read in order, so one workspace always groups the same way.
 */
function communities(ids: string[], edges: KnowledgeEdge[]): string[][] {
  const links = new Map<string, [string, number][]>(ids.map((id) => [id, []]));
  for (const edge of edges) {
    // A folder or a resemblance says less than a shared reference or a stated link.
    const strength = edge.kind === "folder" ? 0.3 : edge.kind === "similar" || edge.kind === "subject" ? 0.6 : 1;
    links.get(edge.source)?.push([edge.target, strength]);
    links.get(edge.target)?.push([edge.source, strength]);
  }
  const group = new Map(ids.map((id) => [id, id]));
  for (let pass = 0; pass < 20; pass += 1) {
    let changed = false;
    for (const id of ids) {
      const votes = new Map<string, number>();
      for (const [other, strength] of links.get(id) ?? []) votes.set(group.get(other)!, (votes.get(group.get(other)!) ?? 0) + strength);
      let best = group.get(id)!;
      for (const [name, total] of votes) if (total > (votes.get(best) ?? 0)) best = name;
      if (best !== group.get(id)) { group.set(id, best); changed = true; }
    }
    if (!changed) break;
  }
  const members = new Map<string, string[]>();
  for (const id of ids) members.set(group.get(id)!, [...(members.get(group.get(id)!) ?? []), id]);
  return [...members.values()].sort((a, b) => b.length - a.length);
}

/** What a group is about: the reference, word or folder its links name most, else its most linked member. */
function clusterLabel(members: string[], edges: KnowledgeEdge[], title: (id: string) => string): string {
  const inside = new Set(members);
  const named = new Map<string, number>();
  const degree = new Map<string, number>();
  for (const edge of edges) {
    if (!inside.has(edge.source) || !inside.has(edge.target)) continue;
    for (const id of [edge.source, edge.target]) degree.set(id, (degree.get(id) ?? 0) + 1);
    const about = edge.reason?.match(/^(?:Both quote |Shared words: |Both in the folder )(.+?)(?: and \d+ more)?$/)?.[1];
    for (const term of about?.split(", ") ?? []) named.set(term, (named.get(term) ?? 0) + 1);
  }
  const top = [...named].sort((a, b) => b[1] - a[1])[0]?.[0];
  return top ?? title([...members].sort((a, b) => (degree.get(b) ?? 0) - (degree.get(a) ?? 0))[0]);
}

/** The groups as a list to read (V0.14.112): the largest first, each with its members, the most linked first. */
export function topicsOf(nodes: { id: string; title: string }[], edges: KnowledgeEdge[]): { label: string; members: string[] }[] {
  const titles = new Map(nodes.map((node) => [node.id, node.title]));
  const drawn = edges.filter((edge) => titles.has(edge.source) && titles.has(edge.target));
  const degree = new Map<string, number>();
  for (const edge of drawn) for (const id of [edge.source, edge.target]) degree.set(id, (degree.get(id) ?? 0) + 1);
  return communities([...degree.keys()], drawn).map((members) => ({
    label: clusterLabel(members, drawn, (id) => titles.get(id)!),
    members: [...members].sort((a, b) => degree.get(b)! - degree.get(a)!),
  }));
}

/** Lays each group out on its own and sets the groups side by side in rows. Nodes without a link are not placed. */
export function arrangeClusters(nodes: { id: string; radius: number; title: string }[], edges: KnowledgeEdge[], rowWidth: number): { positions: Map<string, Point>; clusters: Cluster[] } {
  const byId = new Map(nodes.map((node) => [node.id, node]));
  const drawn = edges.filter((edge) => byId.has(edge.source) && byId.has(edge.target));
  const linked = new Set(drawn.flatMap((edge) => [edge.source, edge.target]));
  const groups = communities(nodes.map((node) => node.id).filter((id) => linked.has(id)), drawn);
  const sized = groups.map((members) => ({ members, side: Math.max(180, Math.round(85 * Math.sqrt(members.length))) }));
  // Wide enough that many groups still make a picture wider than it is tall.
  const limit = Math.max(rowWidth, Math.sqrt(sized.reduce((sum, group) => sum + group.side ** 2, 0)) * 1.5);
  const positions = new Map<string, Point>();
  const clusters: Cluster[] = [];
  const gap = 24;
  const heading = 24;
  let x = 0;
  let y = 0;
  let rowHeight = 0;
  for (const { members, side } of sized) {
    if (x > 0 && x + side > limit) { x = 0; y += rowHeight + gap; rowHeight = 0; }
    const inside = new Set(members);
    const placed = layoutGraph(
      members.map((id) => byId.get(id)!),
      drawn.filter((edge) => inside.has(edge.source) && inside.has(edge.target)).map((edge) => ({ source: edge.source, target: edge.target, strength: 0.6 })),
      side,
      side,
    );
    for (const [id, point] of placed) positions.set(id, { x: x + point.x, y: y + heading + point.y });
    clusters.push({ key: members[0], label: clusterLabel(members, drawn, (id) => byId.get(id)!.title), x, y, width: side, height: side + heading });
    x += side + gap;
    rowHeight = Math.max(rowHeight, side + heading);
  }
  return { positions, clusters };
}
