import { describe, expect, it } from "vitest";
import { wrongAnswerMessage } from "../components/AssistantPanel";
import { reviewRequest } from "../components/ReviewQueuePanel";

describe("what the CAIRN buttons ask", () => {
  it("sends a correction in the person's words", () => {
    expect(wrongAnswerMessage("  The limit is 50, not 20 ")).toBe("That answer was wrong: The limit is 50, not 20");
  });
  it("asks for a review of the file by its name", () => {
    expect(reviewRequest("Deploy checklist")).toBe('Review the file "Deploy checklist"');
  });
});
