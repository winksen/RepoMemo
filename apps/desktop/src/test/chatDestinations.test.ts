import { describe, expect, it } from "vitest";
import { digestLabel, lastSendWords } from "../web/settings/ChatDestinationsPanel";

describe("a Slack digest", () => {
  it("is named by what it counts, never by a title or a name", () => {
    expect(digestLabel("review")).toContain("past their review date");
    expect(digestLabel("projects")).toContain("past their due date");
  });
  it("says how the last send went, a failure with the reason and that it is retried", () => {
    expect(lastSendWords({ last_sent_at: null, last_error: null })).toBe("Nothing sent yet.");
    expect(lastSendWords({ last_sent_at: null, last_error: "channel_not_found" })).toContain("channel_not_found");
    expect(lastSendWords({ last_sent_at: null, last_error: "x" })).toContain("tried again");
  });
});
