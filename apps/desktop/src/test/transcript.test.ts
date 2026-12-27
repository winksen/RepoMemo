import { describe, expect, it } from "vitest";
import { parseCues } from "../lib/transcript";

describe("parseCues", () => {
  it("reads vtt and srt times", () => {
    expect(parseCues("WEBVTT\n\n00:05.000 --> 00:07.000\nWe ship <b>Friday</b>\n\n2\r\n01:00:01,500 --> 01:00:03,000\r\nAgreed")).toEqual([
      { at: 5, text: "We ship Friday" },
      { at: 3601.5, text: "Agreed" },
    ]);
  });
});
