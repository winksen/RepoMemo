import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { QueryClientProvider } from "@tanstack/react-query";
import { afterEach, expect, it, vi } from "vitest";

vi.mock("../lib/sharedApi", async (original) => ({
  ...(await original<typeof import("../lib/sharedApi")>()),
  createCairnConnection: vi.fn(),
  listCairnConnections: vi.fn(async () => []),
}));

import { createCairnConnection } from "../lib/sharedApi";
import { queryClient } from "../lib/queryClient";
import { ConnectionsPanel } from "../web/cairn-admin/ConnectionsPanel";

afterEach(cleanup);

async function choose(name: RegExp) {
  fireEvent.click(screen.getByRole("button", { name: "Provider" }));
  fireEvent.click(await screen.findByRole("option", { name }));
}

it("fills in a cloud provider's name and address, asks only for the key, and forgets the key and confirmation when another is chosen", async () => {
  render(<QueryClientProvider client={queryClient}><ConnectionsPanel accessToken="t" canChange /></QueryClientProvider>);
  fireEvent.click(screen.getAllByRole("button", { name: "Add connection" })[0]);
  const confirmation = () => screen.getByRole("checkbox", { name: /leaves my network/ });

  await choose(/Claude/);
  expect(screen.queryByLabelText("Address"), "the list gives it").toBeNull();
  fireEvent.change(screen.getByLabelText("API key"), { target: { value: "sk-ant" } });
  fireEvent.click(confirmation());

  expect(screen.queryByText(/free key/)).toBeNull();
  await choose(/Gemini/);
  expect(screen.getByText(/With a free key Google may use/)).toBeTruthy();
  expect((screen.getByLabelText("API key") as HTMLInputElement).value).toBe("");
  expect(confirmation().getAttribute("aria-checked")).toBe("false");
  fireEvent.change(screen.getByLabelText("API key"), { target: { value: "gem" } });
  fireEvent.click(confirmation());
  const buttons = screen.getAllByRole("button", { name: "Add connection" });
  fireEvent.click(buttons[buttons.length - 1]);

  await waitFor(() => expect(createCairnConnection).toHaveBeenCalledWith("t", {
    kind: "openai_compatible",
    name: "Gemini (Google)",
    base_url: "https://generativelanguage.googleapis.com/v1beta/openai",
    api_key: "gem",
    enabled: true,
    cloud_content_acknowledged: true,
    key_ends_on: "",
    key_workspace: "",
  }));
});
