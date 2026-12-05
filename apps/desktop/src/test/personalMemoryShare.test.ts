import { describe, expect, it } from "vitest";
import { repliesWithPersonalMemory } from "../components/AssistantPanel";

describe("replies written with personal memory", () => {
  it("are counted from the server's mark before a chat is shared", () => {
    const mark = "Written with your personal memory in mind: it may restate your preferences.";
    expect(repliesWithPersonalMemory([{ reply: { warnings: [mark] } }, { reply: { warnings: [] } }, { reply: null }, { reply: { warnings: ["Other", mark] } }])).toBe(2);
    expect(repliesWithPersonalMemory([])).toBe(0);
  });
});
