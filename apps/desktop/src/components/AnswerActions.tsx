import { answerCopyText } from "../lib/answerExport";
import type { AgentReply } from "../types";
import { CopyButton } from "./ui/copy-button";

/** Under a CAIRN answer (V0.11.55): copy it with its sources. The whole chat is exported from the top of the page. */
export function AnswerActions({ reply }: { reply: AgentReply }) {
  return <div className="shared-assistant-proposal-actions">
    <CopyButton label="Copy the answer with its sources" value={answerCopyText(reply.reply_markdown, reply.citations)} />
  </div>;
}
