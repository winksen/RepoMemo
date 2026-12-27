import type { Diagram } from "../lib/diagram";

/** Boxes and arrows drawn by the app from a diagram file (V0.14.151): nothing of the file is run or loaded. */
export function diagramView(diagram: Diagram | null) {
  if (!diagram) return null;
  const at = new Map(diagram.nodes.map((node) => [node.id, node]));
  const left = Math.min(...diagram.nodes.map((node) => node.x)) - 20;
  const top = Math.min(...diagram.nodes.map((node) => node.y)) - 20;
  const width = Math.max(...diagram.nodes.map((node) => node.x + node.width)) - left + 20;
  const height = Math.max(...diagram.nodes.map((node) => node.y + node.height)) - top + 20;
  const described = diagram.edges.map((edge) => `${at.get(edge.from)?.label ?? ""} to ${at.get(edge.to)?.label ?? ""}`).join("; ");
  return <div className="shared-diagram" tabIndex={0}>
    <svg aria-label={`Diagram: ${diagram.nodes.map((node) => node.label).join(", ")}. ${described}`} height={height} role="img" viewBox={`${left} ${top} ${width} ${height}`} width={width}>
      <defs><marker id="diagram-arrow" markerHeight="8" markerWidth="8" orient="auto-start-reverse" refX="7" refY="4"><path d="M0 0L8 4L0 8z" fill="currentColor" /></marker></defs>
      {diagram.edges.map((edge, index) => {
        const from = at.get(edge.from);
        const to = at.get(edge.to);
        if (!from || !to) return null;
        const [ax, ay, bx, by] = [from.x + from.width / 2, from.y + from.height / 2, to.x + to.width / 2, to.y + to.height / 2];
        // The line stops at the edge of the box it points at, so the arrow shows.
        const part = Math.min(Math.abs(to.width / 2 / (bx - ax || 1e-6)), Math.abs(to.height / 2 / (by - ay || 1e-6)), 1);
        return <g key={index}>
          <line markerEnd="url(#diagram-arrow)" stroke="currentColor" x1={ax} x2={bx - (bx - ax) * part} y1={ay} y2={by - (by - ay) * part} />
          {edge.label ? <text fill="currentColor" fontSize="11" textAnchor="middle" x={(ax + bx) / 2} y={(ay + by) / 2 - 4}>{edge.label}</text> : null}
        </g>;
      })}
      {diagram.nodes.map((node) => <g key={node.id}>
        <rect fill="var(--color-surface-2)" height={node.height} rx="6" stroke="currentColor" width={node.width} x={node.x} y={node.y} />
        <text fill="currentColor" fontSize="12" textAnchor="middle" x={node.x + node.width / 2} y={node.y + node.height / 2 + 4}>{node.label.slice(0, 28)}</text>
      </g>)}
    </svg>
  </div>;
}
