import { describe, expect, it } from "vitest";
import { deliveryWords, eventLabel } from "../web/settings/OutboundWebhooksPanel";

describe("a delivery in words", () => {
  it("says it was delivered, and after how many attempts", () => {
    expect(deliveryWords({ status: "delivered", attempts: 1, last_status_code: 200, last_error: null, next_attempt_at: null })).toBe("Delivered after 1 attempt");
  });
  it("says why a delivery is waiting and when it is tried next", () => {
    const text = deliveryWords({ status: "pending", attempts: 2, last_status_code: 503, last_error: null, next_attempt_at: "2026-12-02T10:10:00Z" });
    expect(text).toContain("Waiting (2 attempts so far)");
    expect(text).toContain("the receiver answered 503");
    expect(text).toContain("next try");
  });
  it("says a delivery was given up with the reason, and a cancelled one why", () => {
    expect(deliveryWords({ status: "failed", attempts: 5, last_status_code: null, last_error: "connection refused", next_attempt_at: null })).toBe("Given up after 5 attempts: connection refused");
    expect(deliveryWords({ status: "cancelled", attempts: 0, last_status_code: null, last_error: null, next_attempt_at: null })).toContain("turned off");
  });
  it("reads an event name without its dots", () => {
    expect(eventLabel("connector.sync_failed")).toBe("connector sync failed");
  });
});
