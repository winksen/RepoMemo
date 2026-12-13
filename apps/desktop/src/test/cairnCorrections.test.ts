import { describe, expect, it } from "vitest";
import { reviewRequest } from "../components/ReviewQueuePanel";

describe("what the CAIRN buttons ask", () => {
  it("asks for a review of the file by its name", () => {
    expect(reviewRequest("Deploy checklist")).toBe('Review the file "Deploy checklist"');
  });
});
