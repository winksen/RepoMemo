import type { AskAnswer, Citation } from "../types";

export interface ExportCitationSource {
  sourceId: string;
  reviewStatus: string;
  headingPath: string | null;
  /** The hash of the file's content when the answer is exported, so a later change to the file is detectable. */
  contentHash: string;
}

export async function answerExportMarkdown(
  question: string,
  answer: Pick<AskAnswer, "answer_markdown" | "citations">,
  resolve: (citation: Citation) => Promise<ExportCitationSource>,
  /** Where a citation's title links to; the file's path when not given. */
  link: (citation: Citation) => string = (citation) => citation.path,
  /** The heading level of the question: deeper when it is one of a chat's. */
  level = 1,
): Promise<string> {
  const lines = [`${"#".repeat(level)} ${question}`, "", answer.answer_markdown.trim(), "", `${"#".repeat(level + 1)} Sources`, ""];
  if (answer.citations.length === 0) lines.push("_No sources cited._");
  for (const [index, citation] of answer.citations.entries()) {
    try {
      const source = await resolve(citation);
      const location = citation.start_line === null
        ? source.headingPath ? `section ${source.headingPath}` : "whole artifact"
        : citation.end_line !== null && citation.end_line !== citation.start_line
          ? `lines ${citation.start_line}-${citation.end_line}` : `line ${citation.start_line}`;
      lines.push(`${index + 1}. [${citation.title}](${link(citation)}) — artifact \`${citation.artifact_id}\`; source \`${source.sourceId}\`; ${location}; review: ${source.reviewStatus}; content \`${source.contentHash.slice(0, 12)}\` when exported`);
    } catch {
      lines.push(`${index + 1}. MISSING SOURCE — artifact \`${citation.artifact_id}\`${citation.chunk_id ? `, chunk \`${citation.chunk_id}\`` : ""}; source is unavailable or access was revoked.`);
    }
  }
  return `${lines.join("\n")}\n`;
}

export interface ExportedExchange {
  question: string;
  answer: Pick<AskAnswer, "answer_markdown" | "citations">;
}

/** A whole chat: its title, then each question with its answer and sources. */
export async function chatExportMarkdown(
  title: string,
  exchanges: ExportedExchange[],
  resolve: (citation: Citation) => Promise<ExportCitationSource>,
  link?: (citation: Citation) => string,
): Promise<string> {
  const parts = [`# ${title}\n`];
  // One at a time: a long chat must not ask for all its sources at once.
  for (const { question, answer } of exchanges) parts.push(await answerExportMarkdown(question, answer, resolve, link, 2));
  return parts.join("\n");
}

/** An answer as plain text to paste elsewhere, with what it cites (V0.11.55). */
export function answerCopyText(answerMarkdown: string, citations: Citation[]): string {
  const sources = citations.map((citation, index) => {
    const lines = citation.start_line === null ? "" : citation.end_line !== null && citation.end_line !== citation.start_line
      ? `, lines ${citation.start_line}-${citation.end_line}` : `, line ${citation.start_line}`;
    return `${index + 1}. ${citation.title} (${citation.path}${lines})`;
  });
  return sources.length ? `${answerMarkdown.trim()}\n\nSources:\n${sources.join("\n")}` : answerMarkdown.trim();
}
