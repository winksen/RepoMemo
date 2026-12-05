import { act, render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { Announcer } from "../components/Announcer";
import { announce, spokenText } from "../lib/announce";

describe("announcements", () => {
  it("says each thing once, and again when it happens again", () => {
    render(<Announcer />);
    act(() => announce("Read 3 files."));
    expect(screen.getByTestId("announcer").textContent).toBe("Read 3 files.");
    act(() => announce("Read 3 files."));
    expect(screen.getByTestId("announcer").textContent).toBe("Read 3 files.\u00a0");
  });
  it("reads an answer without its marks", () => {
    expect(spokenText("## Retries\n- **Three** tries, see [the note](docs/retry.md).")).toBe("Retries Three tries, see the note.");
  });
});
