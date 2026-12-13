import { useEffect, useState } from "react";
import { getAgentChatUsage, type AgentChatUsage } from "../lib/sharedApi";

const tokens = (count: number) => count >= 1000 ? `${(count / 1000).toLocaleString(undefined, { maximumFractionDigits: 1 })}k` : String(count);

export function usageText({ tokens_used, tokens_limit, context_percent }: AgentChatUsage): string {
  const context = context_percent === null ? null : context_percent >= 100 ? "Context full, older messages are summarised" : `Context ${context_percent}%`;
  const spent = !tokens_limit ? `${tokens(tokens_used)} tokens in this chat`
    : tokens_used >= tokens_limit ? "Chat limit reached, start a new chat"
    : `${tokens(tokens_used)} of ${tokens(tokens_limit)} tokens in this chat`;
  return [context, spent].filter(Boolean).join(" · ");
}

/** How full the chat's context is and what it has used, read again after each reply. */
export function ChatUsage({ accessToken, conversationId, replies }: { accessToken: string; conversationId: string; replies: number }) {
  const [usage, setUsage] = useState<AgentChatUsage | null>(null);
  useEffect(() => {
    let current = true;
    // A figure that cannot be read is left out: the chat works without it.
    getAgentChatUsage(accessToken, conversationId).then((next) => { if (current) setUsage(next); }, () => undefined);
    return () => { current = false; };
  }, [accessToken, conversationId, replies]);
  return usage ? <p>{usageText(usage)}</p> : null;
}
