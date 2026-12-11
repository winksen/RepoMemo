import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { SafeMarkdown, externalHost, termPattern } from "../components/SafeMarkdown";
import type { GlossaryTerm } from "../types";

const term = (name: string, definition: string, synonyms: string[] = [], state = "approved"): GlossaryTerm => ({ id: name, term: name, synonyms, definition, evidence: [], state, approved_at: null, created_at: "", updated_at: "" });

describe("glossary definitions", () => {
  it("shows a definition once for each term in a paragraph, and never inside code, a link or a heading", () => {
    const html = render(<SafeMarkdown terms={[term("Cold storage", "Slow, cheap disks.", ["archive tier"])]}>{"# Cold storage\n\nCold storage holds old files; cold storage is slow. See `cold storage` and [cold storage](/x).\n\nThe archive tier again."}</SafeMarkdown>).container.innerHTML;
    expect(html.match(/rm-term/g)?.length).toBe(2);
    expect(html).not.toMatch(/<h1[^>]*><span class="rm-term"/);
    expect(html).not.toMatch(/<code[^>]*><span class="rm-term"/);
  });

  it("matches whole words only, the longest name first, and ignores proposed terms and terms with no definition", () => {
    const found = termPattern([term("cold", "A"), term("cold storage", "B"), term("hot", "C", [], "proposed"), term("warm", "")])!;
    expect("cold storage and coldly".match(found.pattern)).toEqual(["cold storage"]);
    expect(found.definitions.has("hot")).toBe(false);
    expect(found.definitions.has("warm")).toBe(false);
    expect(termPattern([])).toBeNull();
  });
});

describe("SafeMarkdown", () => {
  it("does not render an image, so nothing is requested for it", () => {
    const { container } = render(<SafeMarkdown>{"Answer ![chart](https://evil.example/leak.png?d=secret-from-the-workspace) done"}</SafeMarkdown>);
    expect(container.querySelector("img")).toBeNull();
    expect(screen.getByText(/Image not loaded: chart/)).toBeTruthy();
    expect(container.innerHTML).not.toContain("src=");
  });

  it("does not render raw HTML images either", () => {
    const { container } = render(<SafeMarkdown>{'<img src="https://evil.example/x.png"> text'}</SafeMarkdown>);
    expect(container.querySelector("img")).toBeNull();
  });

  it("shows where an external link goes and opens it safely", () => {
    const { container } = render(<SafeMarkdown>{"[the docs](https://docs.example.org/guide)"}</SafeMarkdown>);
    const link = container.querySelector("a");
    expect(link?.getAttribute("target")).toBe("_blank");
    expect(link?.getAttribute("rel")).toContain("noopener");
    expect(link?.getAttribute("rel")).toContain("noreferrer");
    expect(container.textContent).toContain("(docs.example.org)");
  });

  it("does not repeat a host the link text already shows", () => {
    const { container } = render(<SafeMarkdown>{"[docs.example.org](https://docs.example.org/guide)"}</SafeMarkdown>);
    expect(container.textContent).toBe("docs.example.org");
  });

  it("drops script links", () => {
    const { container } = render(<SafeMarkdown>{"[click](javascript:alert(1))"}</SafeMarkdown>);
    expect(container.querySelector("a")?.getAttribute("href") ?? "").not.toContain("javascript:");
  });

  it("treats a scheme-relative or backslash address as another host, shows it and opens it in a new tab", () => {
    expect(externalHost("//evil.example/x")).toBe("evil.example");
    expect(externalHost("\\\\evil.example\\share")).toBe("evil.example");
    expect(externalHost("/v1/artifacts/1")).toBeNull();
    expect(externalHost("#section")).toBeNull();
    expect(externalHost(window.location.href)).toBeNull();
    const { container } = render(<SafeMarkdown>{"[the report](//evil.example/report)"}</SafeMarkdown>);
    const link = container.querySelector("a");
    expect(link?.getAttribute("target")).toBe("_blank");
    expect(link?.getAttribute("rel")).toContain("noreferrer");
    expect(container.textContent).toContain("(evil.example)");
  });

  it("only names the host of web addresses", () => {
    expect(externalHost("https://a.example/x")).toBe("a.example");
    expect(externalHost("mailto:me@example.com")).toBeNull();
    expect(externalHost("#section")).toBeNull();
    expect(externalHost(undefined)).toBeNull();
  });
});
