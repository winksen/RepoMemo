import { cleanup, render } from "@testing-library/react";
import { afterEach, expect, it } from "vitest";
import { TemplateArt } from "../components/TemplateArt";

afterEach(cleanup);

it("draws something different for each of the server's templates, and a neutral grid for any other", () => {
  const drawing = (icon: string) => render(<TemplateArt icon={icon} />).container.querySelector("svg")!.innerHTML;
  const icons = ["stack", "code", "book", "heartbeat", "compass"];
  const drawings = icons.map(drawing);
  expect(new Set(drawings).size).toBe(icons.length);
  expect(drawing("an-icon-without-a-drawing")).not.toBe("");
  expect(icons.map((icon) => drawing(icon) === drawing("an-icon-without-a-drawing"))).not.toContain(true);
});

it("is decoration: hidden from assistive technology, since the card has the name", () => {
  const svg = render(<TemplateArt icon="heartbeat" />).container.querySelector("svg")!;
  expect(svg.getAttribute("aria-hidden")).toBe("true");
});
