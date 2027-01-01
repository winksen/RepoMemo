// The journeys of plan row V0.11.65, in order, on a new server: sign in, create a workspace, upload, search, Ask with a
// citation, verify a memory card, a CAIRN answer and a confirmed proposal, a task moved on the board, a project with a
// milestone, a publication preview. What only prepares a journey (the administrator, the organization, the provider, the
// card to verify) is done through the API.
import { expect, test } from "@playwright/test";

const EMAIL = "journeys@example.com";
const PASSWORD = "a-long-enough-password-1";
const SETUP_CODE = process.env.REPOMEMO_E2E_SETUP_CODE ?? "";
const NOTE = "# Decisions\n\nA booking that is not confirmed within 24 hours is released.\n";

test.describe.configure({ mode: "serial" });

let organizationId;
let workspaceId;
let artifactId;
let cardId;

/** A signed-in API caller. */
async function api(request) {
  const login = await request.post("/v1/auth/login", { data: { email: EMAIL, password: PASSWORD } });
  expect(login.ok()).toBeTruthy();
  const headers = { authorization: `Bearer ${(await login.json()).access_token}` };
  const call = async (method, path, data) => {
    const response = await request.fetch(path, { method, headers, ...(data === undefined ? {} : { data }) });
    expect(response.ok(), `${method} ${path}: ${response.status()} ${await response.text()}`).toBeTruthy();
    return response.status() === 204 ? null : response.json();
  };
  return call;
}

async function signIn(page) {
  await page.goto("/login");
  await page.getByLabel("Email").fill(EMAIL);
  await page.getByLabel("Password").fill(PASSWORD);
  await page.locator("form").getByRole("button", { name: "Sign in", exact: true }).click();
  await expect(page.getByRole("button", { name: "Create new" })).toBeVisible();
}

test.beforeAll(async ({ request }) => {
  const created = await request.post("/v1/setup/admin", { data: { code: SETUP_CODE, email: EMAIL, display_name: "Journey Administrator", password: PASSWORD } });
  expect(created.status(), await created.text()).toBe(201);
  const headers = { authorization: `Bearer ${(await created.json()).access_token}` };
  expect((await request.post("/v1/setup/complete", { headers })).ok()).toBeTruthy();
  const call = await api(request);
  const organizations = await call("GET", "/v1/organizations");
  organizationId = organizations[0]?.id ?? (await call("POST", "/v1/organizations", { name: "Journeys" })).id;
});

test.beforeEach(async ({ page }) => signIn(page));

test("sign in and create a workspace", async ({ page, request }) => {
  await page.getByRole("button", { name: "Create new" }).click();
  await page.getByRole("menuitem", { name: "New workspace" }).click();
  // Template, then name and look, then people.
  await page.getByRole("button", { name: "Next", exact: true }).click();
  await page.getByLabel("Workspace name").fill("Harbour");
  await page.getByRole("button", { name: "Next", exact: true }).click();
  await page.getByRole("button", { name: "Create workspace" }).click();
  await expect(page).toHaveURL(/\/spaces\/[^/]+/);
  // The address shows a short name for it (V0.14.205); the API has the id.
  const call = await api(request);
  workspaceId = (await call("GET", "/v1/workspaces")).find((entry) => entry.workspace.name === "Harbour").workspace.id;
  const connection = await call("POST", "/v1/cairn/connections", { kind: "openai_compatible", name: "Scripted", base_url: "http://scripted-provider:8080/v1", cloud_content_acknowledged: true });
  const model = await call("POST", "/v1/cairn/models", { connection_id: connection.id, model_id: "scripted", purpose: "text", tool_mode: "json", context_tokens: 8000 });
  await call("PUT", `/v1/organizations/${organizationId}/cairn`, { enabled_model_ids: [model.id], default_model_id: model.id, agent_mode: "agent", expected_version: 0 });
});

test("upload a file", async ({ page, request }) => {
  await page.goto(`/spaces/${workspaceId}/evidence`);
  await page.getByRole("button", { name: "Upload", exact: true }).click();
  await page.getByLabel("Upload shared files").setInputFiles({ name: "decisions.md", mimeType: "text/markdown", buffer: Buffer.from(NOTE) });
  await page.getByRole("dialog").getByRole("button", { name: "Upload", exact: true }).click();
  await expect(page.getByText("decisions.md").first()).toBeVisible();
  const call = await api(request);
  await expect.poll(async () => {
    const found = await call("POST", `/v1/workspaces/${workspaceId}/search`, { workspace_id: workspaceId, query: "confirmed booking", artifact_types: [], languages: [], source_ids: [], limit: 5 });
    return JSON.stringify(found).includes("confirmed");
  }, { timeout: 60_000 }).toBeTruthy();
  const artifacts = await call("GET", `/v1/workspaces/${workspaceId}/artifacts`);
  artifactId = (artifacts.items ?? artifacts)[0].id;
  // CAIRN answers in a workspace once an administrator approved its brief of it (V0.9.157).
  const brief = `/v1/workspaces/${workspaceId}/cairn/brief`;
  await call("POST", `${brief}/prepare`, {});
  await expect.poll(async () => (await call("GET", brief)).state, { timeout: 30_000 }).toBe("ready");
  await call("POST", `${brief}/approve`, {});
});

test("search finds it, and Ask answers with a citation", async ({ page }) => {
  await page.goto(`/spaces/${workspaceId}/retrieval`);
  await page.getByLabel("Search indexed evidence").fill("confirmed booking");
  await page.getByLabel("Search indexed evidence").press("Enter");
  await expect(page.getByText("decisions.md").first()).toBeVisible();
  await page.getByLabel("Question about the evidence").fill("What happens to a booking that is not confirmed?");
  await page.getByRole("button", { name: "Ask CAIRN" }).click();
  const reply = page.locator(".shared-assistant-reply");
  await expect(reply.getByText("released after 24 hours").first()).toBeVisible();
  await reply.getByText("What CAIRN read").click();
  await expect(reply.getByRole("button", { name: /decisions\.md/ }).first()).toBeVisible();
});

test("verify a memory card", async ({ page, request }) => {
  const call = await api(request);
  cardId = (await call("POST", `/v1/workspaces/${workspaceId}/memory-cards`, {
    title: "Unconfirmed bookings are released",
    body_markdown: "After 24 hours.",
    source: "Journey",
    confidence: null,
    citations: [{ artifact_id: artifactId, chunk_id: null, title: "decisions.md", path: "decisions.md", start_line: 3, end_line: 3, confidence: null }],
  })).id;
  await page.goto(`/spaces/${workspaceId}/memory-cards/${cardId}`);
  await page.getByRole("button", { name: /^Approve/ }).click();
  await expect(page.getByRole("button", { name: /Withdraw/ })).toBeVisible();
});

test("CAIRN answers, and a proposal is confirmed", async ({ page, request }) => {
  await page.goto("/cairn");
  const message = page.getByRole("textbox", { name: /^Message / });
  await message.fill("When is a booking released?");
  await message.press("Enter");
  await expect(page.getByText("released after 24 hours").first()).toBeVisible();
  await message.fill("Create a task to walk the marina");
  await message.press("Enter");
  await page.getByRole("button", { name: /^(Confirm the change|Apply all)$/ }).click();
  const call = await api(request);
  await expect.poll(async () => JSON.stringify(await call("GET", `/v1/workspaces/${workspaceId}/tasks`)).includes("Walk the marina")).toBeTruthy();
});

test("a task is moved on the board", async ({ page }) => {
  await page.goto(`/spaces/${workspaceId}/tasks`);
  await page.getByRole("radio", { name: "Board" }).click();
  await page.getByRole("combobox", { name: /^Move .+ to$/ }).first().click();
  await page.getByRole("option", { name: "Done" }).click();
  await expect(page.getByRole("listitem", { name: /^Done, 1 tasks$/ })).toBeVisible();
});

test("a project gets a milestone", async ({ page }) => {
  await page.goto(`/spaces/${workspaceId}/projects`);
  await page.getByRole("button", { name: "Create project" }).first().click();
  await page.getByRole("dialog").getByLabel("Name").fill("Online booking");
  await page.getByRole("dialog").getByRole("button", { name: "Create project" }).click();
  await page.getByText("Online booking").first().click();
  await page.getByRole("navigation", { name: "Project sections" }).getByRole("button", { name: "Milestones" }).click();
  await page.getByRole("button", { name: "New milestone" }).click();
  await page.getByRole("dialog").getByLabel("Name").fill("First booking");
  await page.getByRole("dialog").getByRole("button", { name: "Save" }).click();
  await expect(page.getByText("First booking").first()).toBeVisible();
});

test("a public page is previewed before anything is published", async ({ page }) => {
  await page.goto(`/spaces/${workspaceId}/artifacts/${artifactId}`);
  await page.getByRole("button", { name: "Publish a snapshot…" }).click();
  const dialog = page.getByRole("dialog");
  await expect(dialog.getByText("is released").first()).toBeVisible();
  await dialog.getByRole("button", { name: "Cancel" }).click();
  await expect(dialog).toBeHidden();
});
