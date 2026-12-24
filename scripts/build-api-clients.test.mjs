// The examples of docs/API.md, compiled against the generated client and run against a stand-in for a server.
// node --test scripts/build-api-clients.test.mjs
import assert from "node:assert/strict";
import { execFile, execFileSync } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, test } from "node:test";
import { pathToFileURL } from "node:url";
import { promisify } from "node:util";

const root = join(import.meta.dirname, "..");
const folder = mkdtempSync(join(tmpdir(), "repomemo-clients-"));
const example = (language) => new RegExp(`\`\`\`${language}\\n([^]*?)\`\`\``).exec(readFileSync(join(root, "docs/API.md"), "utf8").replace(/\r\n/g, "\n"))[1];

const seen = [];
const server = createServer(async (request, response) => {
  let body = "";
  for await (const chunk of request) body += chunk;
  seen.push({ route: `${request.method} ${request.url}`, token: request.headers.authorization, key: request.headers["idempotency-key"], body });
  const answer = (status, value, headers = {}) => response.writeHead(status, { "content-type": "application/json", ...headers }).end(JSON.stringify(value));
  if (request.url === "/v1/workspaces") return answer(200, [{ workspace: { id: "w 1", name: "Ops" } }]);
  if (request.url === "/v1/workspaces/w%201/tasks") return answer(403, { error: { code: "forbidden", message: "This role only reads." } });
  if (request.url === "/v1/workspaces/w%201/artifacts?limit=100") return answer(200, [{ title: "one.md" }], { "x-next-cursor": "a&b" });
  if (request.url === "/v1/workspaces/w%201/artifacts?limit=100&cursor=a%26b") return answer(200, [{ title: "two.md" }]);
  return answer(404, {});
});
await new Promise((done) => server.listen(0, "127.0.0.1", done));
const url = `http://127.0.0.1:${server.address().port}/`;
after(() => {
  server.close();
  rmSync(folder, { recursive: true, force: true });
});

function assertCalls() {
  assert.deepEqual(seen.map((call) => call.route), [
    "GET /v1/workspaces", "POST /v1/workspaces/w%201/tasks", "GET /v1/workspaces/w%201/artifacts?limit=100", "GET /v1/workspaces/w%201/artifacts?limit=100&cursor=a%26b",
  ]);
  assert.ok(seen.every((call) => call.token === "Bearer rmp_test"));
  assert.equal(seen[1].key, "failover-step-4");
  assert.deepEqual(JSON.parse(seen[1].body), { title: "Check step 4", priority: "medium" });
}

test("the TypeScript example compiles against the client and does what it says", async () => {
  cpSync(join(root, "clients/typescript/repomemo.ts"), join(folder, "repomemo.ts"));
  writeFileSync(join(folder, "example.ts"), example("ts").replace('"./repomemo"', '"./repomemo.js"'));
  writeFileSync(join(folder, "package.json"), '{ "type": "module" }');
  const compiler = join(root, "node_modules/typescript/bin/tsc");
  try {
    execFileSync("node", [compiler, "--strict", "--target", "es2022", "--lib", "es2022,dom,dom.iterable", "--module", "nodenext", "example.ts"], { cwd: folder, encoding: "utf8" });
  } catch (error) {
    assert.fail(error.stdout);
  }
  const { noteFailover } = await import(pathToFileURL(join(folder, "example.js")));
  seen.length = 0;
  assert.deepEqual(await noteFailover(url, "rmp_test"), ["one.md", "two.md"]);
  assertCalls();
});

test("the Python example does what it says", async () => {
  cpSync(join(root, "clients/python/repomemo.py"), join(folder, "repomemo.py"));
  writeFileSync(join(folder, "example.py"), `${example("python")}\nimport json, sys\nprint(json.dumps(note_failover(sys.argv[1], "rmp_test")))\n`);
  seen.length = 0;
  // Not execFileSync: the server above answers from this process.
  const python = process.platform === "win32" ? "python" : "python3";
  const { stdout } = await promisify(execFile)(python, ["example.py", url], { cwd: folder });
  assert.deepEqual(JSON.parse(stdout), ["one.md", "two.md"]);
  assertCalls();
});
