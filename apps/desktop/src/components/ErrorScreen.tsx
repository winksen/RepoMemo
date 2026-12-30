import type { ReactNode } from "react";
import { ArrowsClockwiseIcon as ArrowsClockwise, LockKeyIcon as LockKey, PlugsIcon as Plugs, WarningIcon as Warning, WifiSlashIcon as WifiSlash, type Icon } from "@phosphor-icons/react";

/** What can go wrong while someone is using the app, each with its drawing. */
export type ProblemKind = "offline" | "server" | "session" | "updated" | "crash";

const ART: Record<ProblemKind, Icon> = { offline: WifiSlash, server: Plugs, session: LockKey, updated: ArrowsClockwise, crash: Warning };

/** The one screen for a problem that takes the page's place (V0.14.226): a large drawing, what happened and what to do. */
export function ErrorScreen({ actions, description, kind, title }: { actions: ReactNode; description: ReactNode; kind: ProblemKind; title: string }) {
  const Art = ART[kind];
  return <div className="rm-error-screen" role="alert">
    <span aria-hidden="true" className="rm-error-art"><Art size={96} weight="duotone" /></span>
    <h1>{title}</h1>
    <p>{description}</p>
    <div className="rm-crash-actions">{actions}</div>
  </div>;
}
