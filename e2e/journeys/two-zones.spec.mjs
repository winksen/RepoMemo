// A journey in two time zones (V0.11.448), after first-day.spec.mjs has set the server up. In Paris and in Los Angeles a due
// date picked in the new-task form is stored as that day (V0.11.419) and shown as that day in the list and on the task's
// page (V0.11.420); then, while another tab has renamed the task, changing its priority from the list is refused with the
// conflict in a toast, and the rename survives (V0.11.428).
import { expect, test } from "@playwright/test";

const EMAIL = "journeys@example.com";
const PASSWORD = "a-long-enough-journey-password-1";
const DAY = "2026-12-10";

async function api(request) {
  const login = await request.post("/v1/auth/login", { data: { email: EMAIL, password: PASSWORD } });
  expect(login.ok()).toBeTruthy();
  const headers = { authorization: `Bearer ${(await login.json()).access_token}` };
  return async (method, path, data) => {
    const response = await request.fetch(path, { method, headers, ...(data === undefined ? {} : { data }) });
    expect(response.ok(), `${method} ${path}: ${response.status()} ${await response.text()}`).toBeTruthy();
    return response.status() === 204 ? null : response.json();
  };
}

for (const zone of ["Europe/Paris", "America/Los_Angeles"]) {
  test.describe(zone, () => {
    test.use({ timezoneId: zone, locale: "en-GB" });

    test(`a due date is the day chosen, and a rename survives a change from the list, in ${zone}`, async ({ page, request }) => {
      const call = await api(request);
      const organizations = await call("GET", "/v1/organizations");
      const workspace = (await call("POST", "/v1/workspaces", { name: `Zones ${zone.split("/")[1]}`, organization_id: organizations[0].id })).workspace.id;
      const title = `Due on the tenth in ${zone}`;

      await page.goto("/login");
      await page.getByLabel("Email").fill(EMAIL);
      await page.getByLabel("Password").fill(PASSWORD);
      await page.locator("form").getByRole("button", { name: "Sign in", exact: true }).click();
      await expect(page.getByRole("button", { name: "Create new" })).toBeVisible();

      // The form stores the day itself.
      await page.goto(`/spaces/${workspace}/tasks`);
      await page.getByLabel("Title").fill(title);
      await page.getByLabel("Due date").fill(DAY);
      await page.getByRole("button", { name: "Create task" }).click();
      await expect(page.getByRole("link", { name: title })).toBeVisible();
      const list = await call("GET", `/v1/workspaces/${workspace}/tasks`);
      const task = (Array.isArray(list) ? list : list.tasks).find((entry) => entry.title === title);
      expect(task.due_at).toBe(DAY);

      // The list and the page show the tenth.
      const card = page.locator("article").filter({ has: page.getByRole("link", { name: title }) });
      await expect(card.locator("time")).toHaveText(/\b10\b/);
      await page.getByRole("link", { name: title }).click();
      await expect(page.getByLabel("Due date")).toHaveValue(DAY);

      // Another tab renames the task; the list, read before, changes its priority.
      await page.goto(`/spaces/${workspace}/tasks`);
      await expect(page.getByRole("link", { name: title })).toBeVisible();
      const renamed = `${title}, renamed`;
      await call("PUT", `/v1/tasks/${task.id}`, { title: renamed, description: task.description, status: task.status, priority: task.priority, due_at: task.due_at, expected_version: task.version });
      await page.getByRole("button", { name: new RegExp(`^Priority of ${title}: .*Change$`) }).click();
      await page.getByRole("menuitemradio", { name: "High" }).click();
      await expect(page.getByText(/changed by someone else/)).toBeVisible();
      const after = await call("GET", `/v1/tasks/${task.id}`);
      expect(after.title).toBe(renamed);
      expect(after.priority).toBe(task.priority);
    });
  });
}
