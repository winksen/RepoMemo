import type { KeyboardEvent, ReactNode } from "react";
import type { PartHealth, PartKey, PartState } from "./systemHealth";

export const STATE_LABELS: Record<PartState, string> = { ok: "Healthy", warn: "Needs attention", down: "Down", idle: "Idle" };
/** A shape as well as a color says the state. */
const STATE_MARKS: Record<PartState, string> = { ok: "✓", warn: "!", down: "✕", idle: "–" };

export interface DiagramPart {
  key: PartKey;
  name: string;
  /** One line about the instance, such as its version. */
  detail: string;
  health: PartHealth;
}

const NODE_WIDTH = 320;
const NODE_STEP = 440;
const NODE_HEIGHT = 236;

/** Drawn as the template cards are (TemplateArt): greys for the structure, the accent for what matters, on 160 by 96. */
const ART: Record<PartKey, ReactNode> = {
  // A browser window with a page in it, and a phone beside it.
  front: <>
    <rect fill="var(--color-surface)" height="64" rx="8" width="104" x="18" y="16" />
    <path d="M18 30h104" />
    <circle cx="28" cy="23" fill="var(--color-text-muted)" r="2" stroke="none" />
    <circle cx="36" cy="23" fill="var(--color-text-muted)" r="2" stroke="none" />
    <rect fill="var(--color-accent)" height="14" rx="3" stroke="none" width="34" x="28" y="40" />
    <path d="M70 42h40M70 52h28M28 66h82" />
    <rect fill="var(--color-surface-3)" height="46" rx="6" width="28" x="114" y="40" />
    <path d="M124 79h8" />
  </>,
  // A rack of three servers, their lights on, a cable to each side.
  back: <>
    <rect fill="var(--color-surface)" height="20" rx="5" width="88" x="36" y="14" />
    <rect fill="var(--color-surface)" height="20" rx="5" width="88" x="36" y="38" />
    <rect fill="var(--color-surface)" height="20" rx="5" width="88" x="36" y="62" />
    <circle cx="48" cy="24" fill="var(--color-accent)" r="3" stroke="none" />
    <circle cx="48" cy="48" fill="var(--color-accent)" r="3" stroke="none" />
    <circle cx="48" cy="72" fill="var(--color-accent)" r="3" stroke="none" />
    <path d="M88 24h24M88 48h24M88 72h24" />
    <path d="M36 48H20M124 48h16" />
  </>,
  // A database of three discs, a stored file beside it.
  database: <>
    <path d="M34 24v48c0 6 16 11 34 11s34-5 34-11V24" fill="var(--color-surface)" />
    <ellipse cx="68" cy="24" fill="var(--color-surface-3)" rx="34" ry="11" />
    <path d="M34 40c0 6 16 11 34 11s34-5 34-11M34 56c0 6 16 11 34 11s34-5 34-11" />
    <circle cx="90" cy="47" fill="var(--color-accent)" r="3" stroke="none" />
    <path d="M114 44h14l10 10v28h-24z" fill="var(--color-surface)" />
    <path d="M128 44v10h10M120 66h12M120 74h12" />
  </>,
};

/** The front end, back end and database, joined: each shows its health and opens its details. */
export function SystemDiagram({ parts, onOpen }: { parts: DiagramPart[]; onOpen: (key: PartKey) => void }) {
  const onKeyDown = (key: PartKey) => (event: KeyboardEvent) => {
    if (event.key !== "Enter" && event.key !== " ") return;
    event.preventDefault();
    onOpen(key);
  };
  return <div className="rm-system-diagram">
    <svg aria-label="The server's parts and their health" role="group" viewBox={`0 0 ${NODE_STEP * (parts.length - 1) + NODE_WIDTH + 2} ${NODE_HEIGHT + 2}`}>
      {parts.slice(1).map((part, index) => {
        const start = NODE_STEP * index + NODE_WIDTH + 1;
        const broken = part.health.state === "down" || parts[index].health.state === "down";
        return <line className={broken ? "rm-system-link-line is-down" : "rm-system-link-line"} key={part.key} x1={start} x2={start + NODE_STEP - NODE_WIDTH} y1="75" y2="75" />;
      })}
      {parts.map((part, index) => {
        const { reasons, state } = part.health;
        // An idle part's reason is why nothing is known, not something to see to.
        const label = state !== "idle" && reasons.length ? `${STATE_LABELS[state]} · ${reasons.length}` : STATE_LABELS[state];
        return <g aria-haspopup="dialog" aria-label={`${part.name}: ${label}, ${part.detail}. Show details`} className="rm-system-node" data-state={state} key={part.key} onClick={() => onOpen(part.key)} onKeyDown={onKeyDown(part.key)} role="button" tabIndex={0} transform={`translate(${NODE_STEP * index + 1} 1)`}>
          <rect className="rm-system-node-card" height={NODE_HEIGHT} rx="14" width={NODE_WIDTH} />
          <rect className="rm-system-node-art" height="132" rx="10" width={NODE_WIDTH - 20} x="10" y="10" />
          <svg aria-hidden="true" fill="none" height="120" stroke="var(--color-text-muted)" strokeLinecap="round" strokeLinejoin="round" strokeWidth="2" viewBox="0 0 160 96" width="200" x="60" y="16">{ART[part.key]}</svg>
          <text className="rm-system-node-name" x="20" y="172">{part.name}</text>
          <text className="rm-system-node-detail" x="20" y="194">{part.detail}</text>
          <circle className="rm-system-node-dot" cx="29" cy="214" r="9" />
          <text className="rm-system-node-mark" textAnchor="middle" x="29" y="218">{STATE_MARKS[state]}</text>
          <text className="rm-system-node-state" x="46" y="219">{label}</text>
        </g>;
      })}
    </svg>
  </div>;
}
