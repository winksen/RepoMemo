// node --test scripts/check-routes.test.mjs  (npm run routes:test)
import assert from "node:assert/strict";
import { test } from "node:test";
import { check, checkMarked, clientPaths, normalise, serverRoutes } from "./check-routes.mjs";

test("a path reads its parameters as {} and drops the query string", () => {
  assert.equal(normalise("/v1/workspaces/{workspace_id}/tasks/{key}"), "/v1/workspaces/{}/tasks/{}");
  assert.equal(normalise("/v1/workspaces/${workspaceId}/artifacts/query?limit=${n}"), "/v1/workspaces/{}/artifacts/query");
  assert.equal(normalise("/v1/workspaces/${encodeURIComponent(id)}/jobs${query}"), "/v1/workspaces/{}/jobs");
  assert.equal(normalise("/v1/memory-cards/${id}/revisions${before === undefined ? \"\" : "), "/v1/memory-cards/{}/revisions");
});

test("the server's routes are the paths its router declares", () => {
  const source = `Router::new().route("/health", get(health)).route(
      "/v1/tasks/{task_id}",
      get(a).put(b),
    )`;
  assert.deepEqual([...serverRoutes(source)].sort(), ["/health", "/v1/tasks/{}"]);
});

test("the client's paths are read from quoted and template literals, after the address too", () => {
  const source = [
    'request("/v1/auth/me")',
    "request(`/v1/workspaces/${id}/tasks`)",
    "authFetch(`${API_URL}/v1/auth/refresh`)",
    "request(`/v1/${scope === \"organization\" ? \"organizations\" : \"workspaces\"}/${id}/invitations`)",
    'const unrelated = "/etc/hosts";',
  ].join("\n");
  assert.deepEqual([...clientPaths(source)].sort(), [
    "/v1/auth/me",
    "/v1/auth/refresh",
    "/v1/organizations/{}/invitations",
    "/v1/workspaces/{}/invitations",
    "/v1/workspaces/{}/tasks",
  ]);
});

test("a route that nobody calls and nobody lists is refused", () => {
  const routes = new Set(["/v1/a", "/v1/b"]);
  const { problems } = check(routes, new Set(["/v1/a"]), {});
  assert.equal(problems.length, 1);
  assert.match(problems[0], /\/v1\/b is on the server but no screen calls it/);
});

test("a listed route is fine, and one owed a screen is counted", () => {
  const routes = new Set(["/v1/a", "/v1/b", "/v1/c"]);
  const listed = { "/v1/b": "owed: V0.11.9", "/v1/c": "A receiver that the provider calls." };
  const { problems, owed } = check(routes, new Set(["/v1/a"]), listed);
  assert.deepEqual(problems, []);
  assert.deepEqual(owed, ["/v1/b"]);
});

test("an entry that is called now, that the server lost, or that has no reason is refused", () => {
  const routes = new Set(["/v1/a", "/v1/b"]);
  const listed = { "/v1/a": "A receiver that the provider calls.", "/v1/gone": "A route that was removed.", "/v1/b": "x" };
  const { problems } = check(routes, new Set(["/v1/a"]), listed);
  assert.equal(problems.length, 3);
  assert.ok(problems.some((line) => /lists \/v1\/a, which the client calls now/.test(line)));
  assert.ok(problems.some((line) => /lists \/v1\/gone, which the server does not have/.test(line)));
  assert.ok(problems.some((line) => /gives no reason for \/v1\/b/.test(line)));
});

test("a route without an authorization call must be listed with a reason, and a stale entry goes", () => {
  const listed = { "GET /v1/profile": "The caller's own account.", "GET /v1/gone": "A route that was fixed.", "GET /v1/bare": "x" };
  const problems = checkMarked(["GET /v1/profile", "GET /v1/bare", "POST /v1/new"], listed);
  assert.equal(problems.length, 3);
  assert.ok(problems.some((line) => /POST \/v1\/new shows no authorization call/.test(line)));
  assert.ok(problems.some((line) => /lists GET \/v1\/gone, which the route lister no longer marks/.test(line)));
  assert.ok(problems.some((line) => /gives no reason for GET \/v1\/bare/.test(line)));
});
