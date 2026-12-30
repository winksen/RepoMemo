import { BookIcon as Book, ArrowSquareOutIcon as ExternalLink } from "@phosphor-icons/react";
import type { KnowledgeEdge, KnowledgeNode } from "../../types";
import { Button } from "../../components/ui/button";
import { ICON_SIZE } from "../../components/ui/icon";
import { GROUP_LABEL, LINK_KINDS, fileGroup, percent } from "./shared";

/** Why the two ends of a clicked line are linked. */
export function LinkPanel({ links, nodeById, onSelect }: { links: KnowledgeEdge[]; nodeById: Map<string, KnowledgeNode>; onSelect: (id: string) => void }) {
  return <aside className="rm-map-selection">
    <span className="rm-map-stage-step">Why are these linked?</span>
    <ul className="rm-map-reasons">{[links[0].source, links[0].target].map((id) => <li key={id}><button className="rm-map-selection-link" onClick={() => onSelect(id)} type="button">{nodeById.get(id)?.title ?? "Unknown"}</button></li>)}</ul>
    <ul className="rm-map-reasons">{links.map((edge) => <li key={edge.kind}><strong>{LINK_KINDS[edge.kind].label}</strong><span>{edge.kind === "similar" ? `${Math.round(edge.weight * 100)}% similar` : edge.reason}</span></li>)}</ul>
  </aside>;
}

export function SelectionPanel({ edges, nodeById, onOpenArtifact, onOpenMemoryCard, onSelect, selected, similarityAvailable }: { edges: KnowledgeEdge[]; nodeById: Map<string, KnowledgeNode>; onOpenArtifact: (artifactId: string) => void; onOpenMemoryCard: (cardId: string) => void; onSelect: (id: string) => void; selected: KnowledgeNode | null; similarityAvailable: boolean }) {
  if (!selected) {
    return <aside className="rm-map-selection"><p className="rm-map-muted">Select a dot to see what it is connected to, or a line to see why. Use Tab and Enter to move through dots with the keyboard.</p></aside>;
  }
  const linked = (kind: KnowledgeEdge["kind"]) => edges
    .filter((edge) => edge.kind === kind && (edge.source === selected.id || edge.target === selected.id))
    .map((edge) => ({ node: nodeById.get(edge.source === selected.id ? edge.target : edge.source), weight: edge.weight }))
    .filter((entry): entry is { node: KnowledgeNode; weight: number } => Boolean(entry.node))
    .sort((a, b) => b.weight - a.weight);
  const similar = linked("similar");
  // What the files themselves say, each with its reason.
  const read = edges
    .filter((edge) => edge.reason && (edge.source === selected.id || edge.target === selected.id))
    .map((edge) => ({ edge, node: nodeById.get(edge.source === selected.id ? edge.target : edge.source) }))
    .filter((entry): entry is { edge: KnowledgeEdge; node: KnowledgeNode } => Boolean(entry.node))
    .sort((a, b) => b.edge.weight - a.edge.weight);
  const cites = linked("cites");
  const links = linked("links");
  const newer = edges.filter((edge) => edge.kind === "supersedes" && edge.source === selected.id).map((edge) => nodeById.get(edge.target)).filter((node): node is KnowledgeNode => Boolean(node));
  const older = edges.filter((edge) => edge.kind === "supersedes" && edge.target === selected.id).map((edge) => nodeById.get(edge.source)).filter((node): node is KnowledgeNode => Boolean(node));

  if (selected.kind === "memory") {
    return <aside className="rm-map-selection">
      <span className="rm-map-stage-step">Memory card</span>
      <strong className="rm-map-selection-title">{selected.title}</strong>
      <Button onClick={() => onOpenMemoryCard(selected.id)} type="button" variant="secondary"><Book size={ICON_SIZE.sm} /> Open memory card</Button>
      <h3>Cites</h3>
      <ul>{cites.map(({ node }) => <li key={node.id}><button className="rm-map-selection-link" onClick={() => onSelect(node.id)} type="button">{node.title}</button></li>)}</ul>
    </aside>;
  }

  return <aside className="rm-map-selection">
    <span className="rm-map-stage-step">{GROUP_LABEL[fileGroup(selected)]}</span>
    <strong className="rm-map-selection-title">{selected.title}</strong>
    <span className="rm-map-selection-path">{selected.path}</span>
    <dl>
      <dt>Status</dt><dd>{selected.state === "indexed" ? "Indexed" : selected.state === "failed" ? "Indexing failed" : "Waiting to be indexed"}</dd>
      <dt>Passages</dt><dd>{selected.passage_count}</dd>
      {similarityAvailable ? <><dt>By meaning</dt><dd>{percent(selected.embedded_count, selected.passage_count)}% embedded</dd></> : null}
    </dl>
    <Button onClick={() => onOpenArtifact(selected.id)} type="button" variant="secondary"><ExternalLink size={ICON_SIZE.sm} /> Open file</Button>
    {similarityAvailable ? <>
      <h3>Closest by meaning</h3>
      {similar.length ? <ul>{similar.map(({ node, weight }) => <li key={node.id}><button className="rm-map-selection-link" onClick={() => onSelect(node.id)} type="button">{node.title}</button><span>{Math.round(weight * 100)}% similar</span></li>)}</ul> : <p className="rm-map-muted">No file is notably close to this one.</p>}
    </> : null}
    {read.length ? <>
      <h3>Related, and why</h3>
      <ul className="rm-map-reasons">{read.map(({ edge, node }) => <li key={`${edge.kind}-${node.id}`}><button className="rm-map-selection-link" onClick={() => onSelect(node.id)} type="button">{node.title}</button><span>{edge.reason}</span></li>)}</ul>
    </> : null}
    {links.length ? <>
      <h3>Linked with</h3>
      <ul>{links.map(({ node }) => <li key={node.id}><button className="rm-map-selection-link" onClick={() => onSelect(node.id)} type="button">{node.title}</button></li>)}</ul>
    </> : null}
    {newer.length || older.length ? <>
      <h3>Replaced and replacing</h3>
      <ul>
        {newer.map((node) => <li key={`newer-${node.id}`}><button className="rm-map-selection-link" onClick={() => onSelect(node.id)} type="button">{node.title}</button><span>replaces this file</span></li>)}
        {older.map((node) => <li key={`older-${node.id}`}><button className="rm-map-selection-link" onClick={() => onSelect(node.id)} type="button">{node.title}</button><span>replaced by this file</span></li>)}
      </ul>
    </> : null}
    {cites.length ? <>
      <h3>Cited by memory</h3>
      <ul>{cites.map(({ node }) => <li key={node.id}><button className="rm-map-selection-link" onClick={() => onOpenMemoryCard(node.id)} type="button">{node.title}</button></li>)}</ul>
    </> : null}
  </aside>;
}
