import type { SearchResult } from "../types";

/** A cell a spreadsheet shows as text: one that would start a formula is prefixed. */
function cell(value: string | number | null | undefined): string {
  const text = String(value ?? "");
  return `"${(/^[=+\-@\t\r]/.test(text) ? `'${text}` : text).replace(/"/g, '""')}"`;
}

const linkTo = (origin: string, workspaceId: string, result: SearchResult) => `${origin}/workspaces/${workspaceId}/artifacts/${result.artifact_id}`;

export function resultsCsv(results: SearchResult[], origin: string, workspaceId: string): string {
  const rows = results.map((hit) => [hit.title, hit.path, hit.start_line, hit.end_line, hit.status, hit.snippet, linkTo(origin, workspaceId, hit)]);
  // The mark tells a spreadsheet the file is UTF-8.
  return `\ufeff${[["Title", "Path", "First line", "Last line", "State", "Passage", "Link"], ...rows].map((row) => row.map(cell).join(",")).join("\r\n")}\r\n`;
}

export function resultsMarkdown(results: SearchResult[], query: string, origin: string, workspaceId: string): string {
  const plain = (text: string) => text.replace(/[\\[\]<>`*_]/g, "\\$&").replace(/\s+/g, " ").trim();
  const lines = results.map((hit) => `- [${plain(hit.title)}](${linkTo(origin, workspaceId, hit)}) \`${hit.path.replace(/`/g, "'")}\`${hit.start_line ? `, line ${hit.start_line}` : ""}: ${plain(hit.snippet)}`);
  return `# Search results for “${plain(query)}”\n\n${lines.join("\n")}\n`;
}
