export interface DiagramNode { id: string; label: string; x: number; y: number; width: number; height: number }
export interface Diagram { nodes: DiagramNode[]; edges: { from: string; to: string; label: string }[] }

const WIDTH = 160;
const HEIGHT = 48;
const MAX_NODES = 300;

/** The text of a label, without markup: a label is only ever drawn as text. */
const plain = (label: string) => new DOMParser().parseFromString(label.replace(/<br\s*\/?>/gi, " "), "text/html").body.textContent?.trim() ?? "";

/** The boxes and arrows of a draw.io file's first page. Null when it holds none, or keeps its page compressed. */
export function drawioDiagram(source: string): Diagram | null {
  const page = new DOMParser().parseFromString(source, "text/xml").querySelector("mxGraphModel");
  if (!page) return null;
  const nodes: DiagramNode[] = [];
  const edges: Diagram["edges"] = [];
  for (const cell of Array.from(page.querySelectorAll("mxCell"))) {
    const holder = cell.parentElement?.tagName === "object" || cell.parentElement?.tagName === "UserObject" ? cell.parentElement : cell;
    const label = plain(holder.getAttribute("label") ?? cell.getAttribute("value") ?? "");
    if (cell.getAttribute("edge") === "1") edges.push({ from: cell.getAttribute("source") ?? "", to: cell.getAttribute("target") ?? "", label });
    const geometry = cell.getAttribute("vertex") === "1" ? cell.querySelector("mxGeometry") : null;
    if (geometry && !geometry.getAttribute("relative")) {
      const number = (name: string) => Number(geometry.getAttribute(name)) || 0;
      nodes.push({ id: holder.getAttribute("id") ?? "", label, x: number("x"), y: number("y"), width: number("width") || WIDTH, height: number("height") || HEIGHT });
    }
  }
  return nodes.length && nodes.length <= MAX_NODES ? { nodes, edges } : null;
}

/**
 * A Mermaid flowchart, laid out in ranks. Null for another kind of Mermaid diagram.
 * shortcut: one arrow or node to a line, no subgraphs or styles; the Mermaid library when a real file needs them.
 */
export function mermaidDiagram(source: string): Diagram | null {
  const lines = source.split("\n").map((line) => line.trim().replace(/;$/, "")).filter((line) => line && !line.startsWith("%%"));
  const head = /^(?:graph|flowchart)\s+(TD|TB|LR|BT|RL)?/i.exec(lines[0] ?? "");
  if (!head) return null;
  const labels = new Map<string, string>();
  const edges: Diagram["edges"] = [];
  const end = String.raw`([\w-]+)\s*(\(\(.*?\)\)|\[.*?\]|\(.*?\)|\{.*?\})?`;
  const arrow = new RegExp(`^${end}\\s*(?:-->|---|-\\.->|==>)\\s*(?:\\|(.*?)\\|)?\\s*${end}$`);
  const single = new RegExp(`^${end}$`);
  const note = (id: string, shape: string | undefined) => {
    const label = shape ? plain(shape.replace(/^[([{]+|[)\]}]+$/g, "").replace(/^"|"$/g, "")) : "";
    if (label || !labels.has(id)) labels.set(id, label || id);
  };
  for (const line of lines.slice(1)) {
    const joined = arrow.exec(line);
    if (joined) {
      note(joined[1], joined[2]); note(joined[4], joined[5]);
      edges.push({ from: joined[1], to: joined[4], label: joined[3] ?? "" });
    } else {
      const one = single.exec(line);
      if (one) note(one[1], one[2]);
    }
  }
  if (!labels.size || labels.size > MAX_NODES) return null;
  // A node stands one rank below the lowest that points at it; the passes are bounded, so a loop ends.
  const rank = new Map([...labels.keys()].map((id) => [id, 0]));
  for (let pass = 0; pass < labels.size; pass += 1) for (const edge of edges) {
    if (edge.from !== edge.to && rank.get(edge.to)! <= rank.get(edge.from)! && rank.get(edge.from)! < labels.size) rank.set(edge.to, rank.get(edge.from)! + 1);
  }
  const across = /LR|RL/i.test(head[1] ?? "");
  const used = new Map<number, number>();
  const nodes = [...labels].map(([id, label]) => {
    const level = rank.get(id)!;
    const slot = used.get(level) ?? 0;
    used.set(level, slot + 1);
    return { id, label, width: WIDTH, height: HEIGHT, x: (across ? level : slot) * (WIDTH + 60), y: (across ? slot : level) * (HEIGHT + 50) };
  });
  return { nodes, edges };
}
