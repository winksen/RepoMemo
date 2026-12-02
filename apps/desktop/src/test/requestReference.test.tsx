import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { ToastViewport, clearToasts, referenceIn, showToast } from "../components/ui/toast";
import { getSharedHealth, SharedApiError } from "../lib/sharedApi";
import { apiMessage, withReference } from "../web/format";

afterEach(() => {
  act(() => clearToasts());
  cleanup();
  vi.restoreAllMocks();
});

describe("the reference of a request", () => {
  it("is read from the response of a refused request and kept on the error", async () => {
    vi.spyOn(globalThis, "fetch").mockResolvedValue(new Response(JSON.stringify({ error: { message: "The server could not do that.", code: "internal" } }), {
      status: 500,
      headers: { "Content-Type": "application/json", "X-Request-Id": "7f3a91c2d4e5" },
    }));
    const error = await getSharedHealth().catch((caught: unknown) => caught);
    expect(error).toBeInstanceOf(SharedApiError);
    expect((error as SharedApiError).status).toBe(500);
    expect((error as SharedApiError).requestId).toBe("7f3a91c2d4e5");
  });

  it("ends the message of a server error, and only of a server error", () => {
    expect(apiMessage(new SharedApiError(500, "The server could not do that.", undefined, "7f3a91c2d4e5"))).toBe("The server could not do that. Reference 7f3a91c2d4e5.");
    expect(apiMessage(new SharedApiError(503, "Busy.", undefined, "abc"))).toBe("Busy. Reference abc.");
    expect(apiMessage(new SharedApiError(404, "It was not found.", undefined, "abc"))).toBe("It was not found.");
    expect(apiMessage(new SharedApiError(500, "No id came back."))).toBe("No id came back.");
    expect(withReference("Plain.", {})).toBe("Plain.");
  });

  it("is found at the end of a message", () => {
    expect(referenceIn("The server could not do that. Reference 7f3a91c2d4e5.")).toBe("7f3a91c2d4e5");
    expect(referenceIn("Reference 7f3a91c2d4e5. And then more.")).toBeNull();
    expect(referenceIn("An ordinary message.")).toBeNull();
  });
});

describe("the toast of a server error", () => {
  it("offers to copy the reference, and copies just the reference", async () => {
    const writeText = vi.fn().mockResolvedValue(undefined);
    Object.defineProperty(navigator, "clipboard", { configurable: true, value: { writeText } });
    render(<ToastViewport />);
    act(() => { showToast("error", "The server could not do that. Reference 7f3a91c2d4e5."); });
    fireEvent.click(screen.getByRole("button", { name: "Copy reference" }));
    await waitFor(() => expect(writeText).toHaveBeenCalledWith("7f3a91c2d4e5"));
    await waitFor(() => expect(screen.getByText("Reference copied.")).toBeTruthy());
  });

  it("has no button for an error without a reference, or for another kind of toast", () => {
    render(<ToastViewport />);
    act(() => {
      showToast("error", "That name is taken.");
      showToast("success", "Saved. Reference 7f3a91c2d4e5.");
    });
    expect(screen.queryByRole("button", { name: "Copy reference" })).toBeNull();
  });
});
