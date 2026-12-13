import { expect, it } from "vitest";
import { usageText } from "../components/ChatUsage";

it("says how full a chat is and what it used of its limit", () => {
  expect(usageText({ tokens_used: 800, tokens_limit: null, context_percent: null })).toBe("800 tokens in this chat");
  expect(usageText({ tokens_used: 12500, tokens_limit: 50000, context_percent: 34 })).toBe("Context 34% · 12.5k of 50k tokens in this chat");
  expect(usageText({ tokens_used: 50000, tokens_limit: 50000, context_percent: 140 })).toBe("Context full, older messages are summarised · Chat limit reached, start a new chat");
});
