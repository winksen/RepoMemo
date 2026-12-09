import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { GeneratedLabel } from "../components/GeneratedLabel";

describe("GeneratedLabel", () => {
  it("says who wrote the text, with an optional detail", () => {
    render(<GeneratedLabel />);
    expect(screen.getByText("Written by CAIRN")).toBeTruthy();
  });

  it("adds the detail after the name", () => {
    render(<GeneratedLabel detail="read 2 earlier messages" />);
    expect(screen.getByText("Written by CAIRN · read 2 earlier messages")).toBeTruthy();
  });
});
