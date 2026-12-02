import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { useState } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { ErrorBoundary, crashDetails, isMissingChunk } from "../components/ErrorBoundary";

beforeEach(() => {
  // React logs a caught render error and the boundary logs it once more; the tests read the panel, not the console.
  vi.spyOn(console, "error").mockImplementation(() => undefined);
});
afterEach(() => { cleanup(); vi.restoreAllMocks(); });

let mounts = 0;
let failing = true;

function Page() {
  const [state] = useState(() => { mounts += 1; return "page"; });
  if (failing) throw new Error("the page broke");
  return <p>{state} content</p>;
}

describe("the error boundary", () => {
  beforeEach(() => { mounts = 0; failing = true; });

  it("shows a panel in place of a page that throws, and the rest of the app stays", () => {
    render(<>
      <nav aria-label="Menu">sidebar</nav>
      <ErrorBoundary onDashboard={() => undefined} page="/orgs" scope="page"><Page /></ErrorBoundary>
    </>);
    expect(screen.getByRole("alert").textContent).toContain("Something went wrong");
    expect(screen.getByRole("button", { name: "Try again" })).toBeTruthy();
    expect(screen.getByRole("button", { name: "Go to the dashboard" })).toBeTruthy();
    expect(screen.getByRole("button", { name: /Copy details/ })).toBeTruthy();
    expect(screen.getByRole("navigation", { name: "Menu" }).textContent).toBe("sidebar");
  });

  it("mounts the page afresh on Try again", () => {
    render(<ErrorBoundary page="/orgs" scope="page"><Page /></ErrorBoundary>);
    expect(screen.queryByText("page content")).toBeNull();
    failing = false;
    const before = mounts;
    fireEvent.click(screen.getByRole("button", { name: "Try again" }));
    expect(screen.getByText("page content")).toBeTruthy();
    expect(mounts).toBeGreaterThan(before);
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("gives way to the page again when the person goes to another one", () => {
    const { rerender } = render(<ErrorBoundary page="/a" resetKey="a" scope="page"><Page /></ErrorBoundary>);
    expect(screen.getByRole("alert")).toBeTruthy();
    failing = false;
    rerender(<ErrorBoundary page="/b" resetKey="b" scope="page"><Page /></ErrorBoundary>);
    expect(screen.getByText("page content")).toBeTruthy();
  });

  it("goes to the dashboard from the panel", () => {
    const onDashboard = vi.fn();
    render(<ErrorBoundary onDashboard={onDashboard} page="/orgs" scope="page"><Page /></ErrorBoundary>);
    fireEvent.click(screen.getByRole("button", { name: "Go to the dashboard" }));
    expect(onDashboard).toHaveBeenCalledOnce();
  });

  it("keeps a panel's crash inside the panel, with no way off the page", () => {
    render(<>
      <p>other panel</p>
      <ErrorBoundary page="CAIRN" scope="panel"><Page /></ErrorBoundary>
    </>);
    expect(screen.getByText("other panel")).toBeTruthy();
    expect(screen.queryByRole("button", { name: "Go to the dashboard" })).toBeNull();
    expect(screen.getByRole("button", { name: "Try again" })).toBeTruthy();
  });

  it("offers Reload, not Try again, when a file is missing after an update", () => {
    function Missing(): never { throw new TypeError("Failed to fetch dynamically imported module: https://example.test/assets/Page-abc123.js"); }
    render(<ErrorBoundary page="/system" scope="page"><Missing /></ErrorBoundary>);
    expect(screen.getByRole("alert").textContent).toContain("RepoMemo has been updated");
    expect(screen.getByRole("button", { name: "Reload" })).toBeTruthy();
    expect(screen.queryByRole("button", { name: "Try again" })).toBeNull();
  });
});

describe("what is copied", () => {
  it("holds the message, the page, the version and the time, and nothing else", () => {
    const text = crashDetails(new TypeError("x is undefined"), "/orgs", new Date("2026-12-02T10:00:00Z"));
    expect(text.split("\n")).toEqual([
      "Message: TypeError: x is undefined",
      "Page: /orgs",
      expect.stringMatching(/^Version: \d/),
      "Time: 2026-12-02T10:00:00.000Z",
    ]);
  });

  it("knows a missing chunk by the words the browsers use", () => {
    expect(isMissingChunk(new TypeError("Failed to fetch dynamically imported module: /a.js"))).toBe(true);
    expect(isMissingChunk(new TypeError("error loading dynamically imported module"))).toBe(true);
    expect(isMissingChunk(new TypeError("Importing a module script failed."))).toBe(true);
    expect(isMissingChunk(Object.assign(new Error("Loading chunk 7 failed."), { name: "ChunkLoadError" }))).toBe(true);
    expect(isMissingChunk(new Error("x is undefined"))).toBe(false);
  });
});
