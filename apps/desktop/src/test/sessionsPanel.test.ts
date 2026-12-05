import { describe, expect, it } from "vitest";
import { sessionWords } from "../components/SessionsPanel";

describe("a signed-in session in words", () => {
  it("marks this browser and says when it ends", () => {
    const text = sessionWords({ id: 1, renewed_at: "2026-12-05T10:00:00Z", expires_at: "2027-01-04T10:00:00Z", current: true });
    expect(text.startsWith("This browser.")).toBe(true);
    expect(text).toContain("unless used");
    expect(sessionWords({ id: 2, renewed_at: "2026-12-05T10:00:00Z", expires_at: "2027-01-04T10:00:00Z", current: false })).not.toContain("This browser");
  });
});
