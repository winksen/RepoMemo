// Browser journeys (V0.11.65, decision D5): CI only, against the server image with a scripted AI provider.
import { defineConfig } from "@playwright/test";

if (!process.env.CI) throw new Error("The browser journeys run in CI only.");

export default defineConfig({
  testDir: "./journeys",
  // The journeys build on each other: one workspace, walked in order.
  workers: 1,
  retries: 0,
  timeout: 90_000,
  expect: { timeout: 20_000 },
  reporter: [["list"], ["html", { open: "never" }]],
  use: {
    baseURL: process.env.REPOMEMO_E2E_URL ?? "https://localhost",
    ignoreHTTPSErrors: true,
    trace: "retain-on-failure",
    screenshot: "only-on-failure",
  },
});
