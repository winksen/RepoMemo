import type { ReactNode } from "react";
import type { KnowledgeEdge, KnowledgeNode } from "../../types";

/** Files are coloured by one of three groups: past three hues, dots that can
 *  sit next to any other dot stop being distinguishable for colour-blind
 *  readers. The palette is validated in both themes (see the CSS tokens). */
export type FileGroup = "documents" | "notes" | "code";

export const GROUP_LABEL: Record<FileGroup, string> = {
  documents: "Documents & images",
  notes: "Notes & text",
  code: "Code & config",
};

/** Each kind of link: the name of its filter and what one link of it says in the table. */
export const LINK_KINDS: Record<KnowledgeEdge["kind"], { filter: string; label: string }> = {
  reference: { filter: "Same reference", label: "Quote the same number or address" },
  subject: { filter: "Same subject", label: "Share uncommon words" },
  version: { filter: "Versions", label: "Versions of one document" },
  folder: { filter: "Same folder", label: "In the same folder" },
  similar: { filter: "Similar content", label: "Similar content" },
  cites: { filter: "Memory links", label: "Memory cites file" },
  links: { filter: "Document links", label: "Document links to file" },
  supersedes: { filter: "Replaced files", label: "Replaced by a newer file" },
};

export const CANVAS_WIDTH = 900;
export const CANVAS_HEIGHT = 520;
export const POLL_INTERVAL_MS = 5000;
export const POLL_ATTEMPTS = 120;
/** Largest files labelled on the canvas when nothing is selected. */
export const LABELLED_FILES = 5;

export function fileGroup(node: KnowledgeNode): FileGroup {
  if (node.artifact_type === "repository") return "code";
  const extension = node.path?.split(".").pop()?.toLowerCase() ?? "";
  if (node.artifact_type === "code_file" || node.artifact_type === "api_spec" || ["json", "toml", "yaml", "yml"].includes(extension)) return "code";
  if (node.artifact_type === "file" && !["txt", "log"].includes(extension)) return "documents";
  if (node.artifact_type === "image") return "documents";
  return "notes";
}

export function percent(part: number, whole: number) {
  return whole > 0 ? Math.round((part / whole) * 100) : 0;
}

export function shorten(text: string, length = 28) {
  return text.length > length ? `${text.slice(0, length - 1)}…` : text;
}

export type HoverTip = { x: number; y: number; content: ReactNode };
