import { formatDateTimeValue, formatDateValue, formatDayMonth } from "../lib/locale";
import { Code, MarkdownLogo as Markdown, Note } from "@phosphor-icons/react";
import { errorText, withRequestReference } from "../lib/errorText";
import { type ArtifactSummary, type ArtifactType, type Citation, type CollaborationTask, type WorkspaceActivityEvent } from "../types";
import { DOCUMENT_KIND_LABEL, documentKindOf } from "../lib/documents";
import { type FileCategory } from "./constants";

/** Maps an artifact to the supported file categories shown in the type filter. */
export function fileCategory(artifact: Pick<ArtifactSummary, "artifact_type" | "language" | "path">): FileCategory {
  if (artifact.artifact_type === "repository") return "repository";
  const documentKind = documentKindOf(artifact);
  if (documentKind) return documentKind;
  if (artifact.artifact_type === "image") return "image";
  if (artifact.artifact_type === "code_file" || artifact.artifact_type === "api_spec") return "code";
  if (artifact.artifact_type === "note") return "note";
  // A decision or a runbook written in Markdown is still shown as Markdown.
  if (artifact.artifact_type === "markdown_doc" || /\.mdx?$/i.test(artifact.path)) return "markdown";
  return "text";
}

export function documentKindLabel(artifact: Pick<ArtifactSummary, "path">) {
  const kind = documentKindOf(artifact);
  return kind ? DOCUMENT_KIND_LABEL[kind] : "Document";
}

function parseDate(value: string): Date | null {
  const date = new Date(value);
  return Number.isNaN(date.getTime()) ? null : date;
}

/** "3 Mar 2026". An empty value gives `fallback`; a value that is not a date is shown as it is. */
export function formatDate(value: string | null | undefined, fallback = "—") {
  if (!value) return fallback;
  const date = parseDate(value);
  return date ? formatDateValue(date) : value;
}

/** "3 Mar 2026, 14:05": a date with its time. Empty and invalid values are handled as in `formatDate`. */
export function formatTime(value: string | null | undefined, fallback = "—") {
  if (!value) return fallback;
  const date = parseDate(value);
  return date ? formatDateTimeValue(date) : value;
}

/** "5m ago", "3h ago", "2d ago", then the date: how long ago something happened, for lists. */
export function formatRelativeTime(value: string, now: number = Date.now()) {
  const date = parseDate(value);
  if (!date) return value;
  const elapsed = now - date.getTime();
  if (elapsed < 0) return formatDate(value);
  const minutes = Math.floor(elapsed / 60_000);
  if (minutes < 1) return "just now";
  if (minutes < 60) return `${minutes}m ago`;
  const hours = Math.floor(minutes / 60);
  if (hours < 24) return `${hours}h ago`;
  const days = Math.floor(hours / 24);
  if (days < 7) return `${days}d ago`;
  return formatDayMonth(date);
}

/** The time of day for today, the day and month for an earlier date; empty when it is not a date. */
export function formatRecentTime(value: string) {
  const date = parseDate(value);
  if (!date) return "";
  return date.toDateString() === new Date().toDateString()
    ? formatDateValue(date, { hour: "2-digit", minute: "2-digit" })
    : formatDayMonth(date);
}

/** Which part of a list by date a moment falls in (V0.11.384): Today, Yesterday, This week (the last seven days) or Older. */
export function dateBucket(value: string, now: Date = new Date()): "Today" | "Yesterday" | "This week" | "Older" {
  const date = parseDate(value);
  if (!date) return "Older";
  const day = (moment: Date) => new Date(moment.getFullYear(), moment.getMonth(), moment.getDate()).getTime();
  const days = Math.round((day(now) - day(date)) / 86_400_000);
  return days <= 0 ? "Today" : days === 1 ? "Yesterday" : days < 7 ? "This week" : "Older";
}

/** "512 B", "48 KB", "1.5 MB": a size, with no decimals below a megabyte. */
export function formatBytes(bytes: number) {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${Math.round(bytes / 1024)} KB`;
  if (bytes < 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
  if (bytes < 1024 * 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024 * 1024)).toFixed(1)} GB`;
  return `${(bytes / (1024 * 1024 * 1024 * 1024)).toFixed(1)} TB`;
}

/** "3 d 4 h", "5 h 10 min", "12 min": how long a server has been up. */
export function formatDuration(seconds: number) {
  const days = Math.floor(seconds / 86400);
  const hours = Math.floor((seconds % 86400) / 3600);
  const minutes = Math.floor((seconds % 3600) / 60);
  if (days) return `${days} d ${hours} h`;
  if (hours) return `${hours} h ${minutes} min`;
  return `${minutes} min`;
}

/** "42%", or "<1%" for a share too small to round. */
export function formatShare(share: number) {
  if (share > 0 && share < 0.01) return "<1%";
  return `${Math.round(share * 100)}%`;
}

export function formatMetricDay(value: string) {
  const date = new Date(`${value}T00:00:00`);
  if (Number.isNaN(date.getTime())) return value;
  return formatDayMonth(date);
}

/** The name of a kind of evidence; `labels` are the names the workspace's template gives (V0.2.173). */
export function artifactTypeLabel(type: ArtifactType, labels?: Record<string, string> | null) {
  if (labels?.[type]) return labels[type];
  if (type === "markdown_doc") return "Markdown";
  if (type === "code_file") return "Code";
  if (type === "note") return "Shared note";
  return type.replace(/_/g, " ").replace(/\b\w/g, (letter) => letter.toUpperCase());
}

/** One tag per file: the language or format when known, otherwise the artifact type. */
export function artifactKindLabel(artifact: { artifact_type: ArtifactType; language: string | null }, labels?: Record<string, string> | null) {
  if (artifact.artifact_type === "note") return labels?.note ?? "Note";
  if (artifact.artifact_type === "repository") return labels?.repository ?? "Git repository";
  return artifact.language && artifact.language !== "Unspecified" ? artifact.language : artifactTypeLabel(artifact.artifact_type, labels);
}

export function isAiActivity(event: WorkspaceActivityEvent) {
  return ["assistant_answered", "ai_overview_generated", "ai_question_answered"].includes(event.action);
}

export function isTaskOverdue(task: CollaborationTask) {
  if (!task.due_at || task.status === "done") return false;
  // A date alone is overdue once its day is over (V0.11.421), a time from that moment.
  if (task.due_at.length === 10) {
    const today = new Date();
    return task.due_at < `${today.getFullYear()}-${String(today.getMonth() + 1).padStart(2, "0")}-${String(today.getDate()).padStart(2, "0")}`;
  }
  const dueAt = new Date(task.due_at);
  return !Number.isNaN(dueAt.getTime()) && dueAt.getTime() < Date.now();
}

/** A due date is a calendar day: its `YYYY-MM-DD` part is read as a local day, so no time zone moves it (V0.11.420). */
export function formatTaskDueDate(value: string) {
  const day = /^(\d{4})-(\d{2})-(\d{2})/.exec(value);
  const date = day ? new Date(Number(day[1]), Number(day[2]) - 1, Number(day[3])) : new Date(value);
  if (Number.isNaN(date.getTime())) return value;
  return formatDayMonth(date);
}

export function formatProfileTime(value: string | null | undefined) {
  if (!value) return "Not recorded yet";
  return formatTime(value);
}

export function artifactCitation(artifacts: ArtifactSummary[], artifactId: string) {
  const artifact = artifacts.find((entry) => entry.id === artifactId);
  if (!artifact) return [];
  return [{
    artifact_id: artifact.id,
    chunk_id: null,
    title: artifact.title,
    path: artifact.path,
    start_line: null,
    end_line: null,
    confidence: null,
  }];
}

/** Where in the file a passage is, and for a repository file the commit its text is from. */
/**
 * For a citation of a repository file: who last changed it and when, as a short phrase ("changed by Ada on Oct 1, 2026"),
 * or an empty string when the citation says neither (a note, an upload, an older answer) (V0.3.16).
 */
export function citationChange(citation: { last_author?: string | null; last_changed_at?: string | null }): string {
  const author = citation.last_author?.trim();
  const when = citation.last_changed_at ? new Date(citation.last_changed_at) : null;
  const day = when && !Number.isNaN(when.getTime()) ? formatDateValue(when) : "";
  if (author && day) return `changed by ${author} on ${day}`;
  if (author) return `changed by ${author}`;
  return day ? `changed on ${day}` : "";
}

/** `page 3` or `slide 4: Roadmap`, when a passage's place is one. */
export function pageOrSlide(locator: string | null | undefined): string | null {
  return locator && /^(Page|Slide) \d+/.test(locator) ? locator.charAt(0).toLowerCase() + locator.slice(1) : null;
}

export function citationLines(citation: Pick<Citation, "start_line" | "end_line"> & { commit?: string | null; locator?: string | null }) {
  const commit = citation.commit ? ` · commit ${citation.commit.slice(0, 7)}` : "";
  // A page or a slide is how its reader finds it; the lines of the text read out of such a file mean nothing to them.
  const place = pageOrSlide(citation.locator);
  if (place) return ` · ${place}${commit}`;
  if (!citation.start_line) return commit;
  const lines = citation.end_line && citation.end_line !== citation.start_line ? ` · lines ${citation.start_line}–${citation.end_line}` : ` · line ${citation.start_line}`;
  return `${lines}${commit}`;
}

const UNREACHABLE = "The shared API could not be reached. Confirm that the server is running and try again.";

/** The message of an error, for a toast; `fallback` when it has none (a thrown string, an empty message). */
export function apiMessage(error: unknown, fallback: string = UNREACHABLE): string {
  return errorText(error, fallback);
}

/** `message` with the server's reference for a request that failed on its side (a 5xx with an `X-Request-Id`). */
export const withReference = withRequestReference;

/** "Ana · 3 Mar 2026": who last changed a repository file, and when. */
export function lastChangeLabel(author: string | null | undefined, at: string | null | undefined): string {
  if (!author) return "";
  const date = at ? new Date(at) : null;
  const when = date && !Number.isNaN(date.getTime()) ? formatDateValue(date) : "";
  return when ? `${author} · ${when}` : author;
}
