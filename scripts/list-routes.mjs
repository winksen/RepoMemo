// Lists every route of the server with its handler, authentication extractor,
// authorization calls and request and response types.
// usage: node list-routes.mjs [--markdown | --json | --marked]
import { readFileSync, readdirSync, statSync } from "node:fs";
import { join } from "node:path";

const root = "apps/server/src";
function files(dir) {
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    return statSync(path).isDirectory() ? files(path) : path.endsWith(".rs") ? [path] : [];
  });
}
const sources = files(root).filter((path) => !path.includes("/tests/") && !path.includes("\\tests\\"));
// Line ends are normalised so a Windows checkout reads like a Linux one.
const texts = Object.fromEntries(sources.map((path) => [path, readFileSync(path, "utf8").split("\r\n").join("\n")]));

// Handlers: name -> { file, signature, body }
const handlers = new Map();
for (const [path, text] of Object.entries(texts)) {
  // Parameters and return types hold no brace, so a function that returns nothing cannot run into the next (V0.11.449).
  const pattern = /(?:pub(?:\(crate\))? )?async fn (\w+)\s*(?:<[^>]*>)?\(([^{]*?)\)\s*->\s*([^{;]*?)\s*\{\n/g;
  let match;
  while ((match = pattern.exec(text))) {
    const start = match.index + match[0].length;
    let depth = 1;
    let index = start;
    while (depth > 0 && index < text.length) {
      const char = text[index++];
      if (char === "{") depth++;
      else if (char === "}") depth--;
    }
    const module = path.split(/[\\/]/).pop().replace(".rs", "");
    const above = text.slice(0, match.index).trimEnd().split("\n");
    let first = above.length;
    while (first > 0 && /^\s*(\/\/\/|#\[)/.test(above[first - 1])) first--;
    const doc = above.slice(first).filter((line) => line.trim().startsWith("///")).map((line) => line.trim().slice(3).trim()).join(" ");
    handlers.set(`${module}::${match[1]}`, { file: path, params: match[2], returns: match[3], body: text.slice(start, index), doc });
    if (!handlers.has(match[1])) handlers.set(match[1], handlers.get(`${module}::${match[1]}`));
  }
}

// Every function of every file, async or not, so a handler can be followed into the helpers it calls (V0.11.449): a handler
// that hands the request to another function of its file, or of another module by path, shows that function's check.
const functions = new Map();
for (const [path, text] of Object.entries(texts)) {
  const module = path.split(/[\\/]/).pop().replace(".rs", "");
  const pattern = /(?:pub(?:\([^)]*\))? )?(?:async )?fn (\w+)\s*(?:<[^>]*>)?\(/g;
  let match;
  while ((match = pattern.exec(text))) {
    const open = text.indexOf("{\n", match.index);
    const semicolon = text.indexOf(";", match.index);
    if (open < 0 || (semicolon >= 0 && semicolon < open)) continue;
    let depth = 1;
    let index = open + 2;
    while (depth > 0 && index < text.length) {
      const char = text[index++];
      if (char === "{") depth++;
      else if (char === "}") depth--;
    }
    functions.set(`${module}::${match[1]}`, { module, body: text.slice(open + 2, index) });
  }
}
// A bare call to a function of another module (imported with `use crate::*`) is followed when only one function has that name.
const byName = new Map();
for (const key of functions.keys()) {
  const name = key.split("::")[1];
  byName.set(name, byName.has(name) ? null : key);
}
/** The handler's body and the bodies of the functions it calls, in its file or by `module::name`, followed to any depth. */
function reach(file, body) {
  const seen = new Set();
  const bodies = [];
  const queue = [[file.split(/[\\/]/).pop().replace(".rs", ""), body]];
  while (queue.length) {
    const [module, text] = queue.shift();
    bodies.push(text);
    for (const call of text.matchAll(/(?:(?:crate::)?(\w+)::)?(\w+)\s*\(/g)) {
      const own = `${call[1] ?? module}::${call[2]}`;
      const key = functions.has(own) || call[1] ? own : byName.get(call[2]) ?? own;
      const target = functions.get(key);
      if (!target || seen.has(key)) continue;
      seen.add(key);
      queue.push([target.module, target.body]);
    }
  }
  return bodies.join("\n");
}

// Routes are declared in lib.rs (the event streams) and in one module for each area under routes/.
const lib = Object.keys(texts)
  .filter((path) => path === join(root, "lib.rs") || path.startsWith(join(root, "routes")))
  .map((path) => texts[path])
  .join("\n");
const routes = [];
// A handler may carry a layer of its own (`post(login).layer(DefaultBodyLimit::max(LIMIT))`, V0.2.52; the limit may be
// a setting, `config.max_upload_bytes`, V0.2.152).
const routePattern = /\.route\(\s*"([^"]+)",\s*((?:\s*[a-z]+\([\w:]+\)(?:\.layer\(\w+::\w+\([\w:.]+\)\))?\s*\.?)+)\s*,?\s*\)/g;
let route;
while ((route = routePattern.exec(lib))) {
  for (const call of route[2].replace(/\.layer\(\w+::\w+\([\w:.]+\)\)/g, "").matchAll(/([a-z]+)\(([\w:]+)\)/g)) {
    routes.push({ method: call[1].toUpperCase(), path: route[1], handler: call[2] });
  }
}

const guards = [
  "require_workspace_read", "require_workspace_write", "require_workspace_admin", "require_workspace_owner",
  "require_organization_read", "require_organization_admin", "require_organization_owner",
  "require_system_admin", "require_full_system_admin", "require_system_change",
  "authorize_ai_use", "consume_ai_quota", "effective_workspace_role", "require_session",
  "require_workspace_membership", "require_cairn_admin", "require_cairn_reader", "require_access", "require_ability_access",
  "require_local_link_right", "require_finishing_admin",
];
const rows = routes.map((entry) => {
  // The handlers are known by their file: `system::console::run` is `console::run`.
  const key = entry.handler.split("::").slice(-2).join("::");
  const found = handlers.get(key) ?? handlers.get(key.split("::").pop());
  if (!found) return { ...entry, authn: "?", guards: [], request: "", response: "", note: "handler not found" };
  const authn = /SessionSubject/.test(found.params)
    ? "session"
    : /ManagingSubject/.test(found.params)
      ? "managing"
      : /ReadingSubject/.test(found.params)
      ? "reading"
      : /AuthenticatedSubject/.test(found.params)
        ? "auth"
        : /ClientIp/.test(found.params) || !/Subject/.test(found.params)
          ? "public"
          : "?";
  const reached = reach(found.file, found.body);
  const used = guards.filter((guard) => reached.includes(guard));
  const request = [...found.params.matchAll(/Json<([^>]+(?:<[^>]*>)?)>/g)].map((m) => m[1]).join(", ");
  const response = (found.returns.match(/Json<([^;{]+?)>(?:,|\))?/) ?? [])[1] ?? (found.returns.includes("StatusCode") ? "status" : "");
  return { ...entry, authn, guards: used, request, response, note: "", file: found.file.split("\\").join("/"), params: found.params, returns: found.returns, body: found.body, doc: found.doc };
});

if (process.argv.includes("--marked")) {
  // The routes whose way to the data shows no authorization call, one `METHOD path` a line, for `routes:check` (V0.11.450).
  for (const row of rows) if ((row.authn !== "public" && row.guards.length === 0) || row.authn === "?") console.log(`${row.method} ${row.path}`);
} else if (process.argv.includes("--json")) {
  // Everything read of each route, for `build-openapi.mjs`.
  process.stdout.write(JSON.stringify(rows));
} else if (process.argv.includes("--markdown")) {
  for (const row of rows) {
    console.log(`| ${row.method} | \`${row.path}\` | ${row.authn} | ${row.guards.join(", ") || "—"} | ${row.request || "—"} | ${row.response || "—"} |`);
  }
} else {
  for (const row of rows) {
    const flag = (row.authn !== "public" && row.guards.length === 0) || row.authn === "?" ? "  <-- check" : "";
    console.log(`${row.method.padEnd(6)} ${row.path.padEnd(64)} ${row.handler.padEnd(44)} ${row.authn.padEnd(8)} ${row.guards.join(",")}${flag}`);
  }
  console.log(`\n${rows.length} routes`);
}
