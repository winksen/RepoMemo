import { describe, expect, it } from "vitest";
import { errorText } from "../lib/errorText";
import { referenceIn } from "../components/ui/toast";

describe("errorText", () => {
  it("says a known code in one plain sentence, whatever the server wrote", () => {
    expect(errorText({ code: "rate_limited", message: "429 slow down" }, "x")).toBe("Too many requests. Wait a moment and try again.");
    expect(errorText({ code: "unauthorized", message: "A valid bearer token is required." }, "x")).toBe("Your session has ended. Sign in again.");
  });

  it("keeps the server's own message for a code it has no sentence for", () => {
    expect(errorText({ code: "conflict", message: "That name is taken." }, "x")).toBe("That name is taken.");
  });

  it("falls back when the error carries no message, as when the server cannot be reached", () => {
    expect(errorText(undefined, "The server could not be reached.")).toBe("The server could not be reached.");
    expect(errorText({ message: "" }, "Fallback")).toBe("Fallback");
  });

  it("keeps the request reference of a failure on the server's side, so the toast can still copy it", () => {
    const message = errorText({ code: "internal_error", message: "boom", requestId: "abc123", status: 500 }, "x");
    expect(message).toBe("The server could not complete this request. Reference abc123.");
    expect(referenceIn(message)).toBe("abc123");
    expect(errorText({ code: "conflict", message: "Taken.", requestId: "abc123", status: 409 }, "x")).toBe("Taken.");
  });
});
