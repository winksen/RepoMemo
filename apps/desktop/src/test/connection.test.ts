import { describe, expect, it } from "vitest";
import { reportSessionEnded } from "../lib/connection";

describe("a session that ends with no screen to say so", () => {
  it("is left to the sign-in redirect", () => {
    expect(reportSessionEnded()).toBe(false);
  });
});
