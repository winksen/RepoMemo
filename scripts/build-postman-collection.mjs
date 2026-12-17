// Builds the Postman collection of the whole HTTP API into collections/.
// usage: node scripts/build-postman-collection.mjs [--check]   (--check only compares, and fails when the file differs)
//
// The routes come from mindmap/technical/api-reference.md (itself generated from the router, and kept current by
// `npm run docs:check`); each `##` section becomes a folder, and a large section is split again by resource. Request
// bodies are sketched from the `Deserialize` structs of the server: required fields only, with placeholder values.
// Everything an administrator may want to change is a collection variable (`baseUrl`, `accessToken`, one per path
// parameter): requests carry no value of their own, so a variable set once is inherited by every request.
import { readFileSync, readdirSync, statSync, writeFileSync, mkdirSync } from "node:fs";
import { join } from "node:path";
import { createHash } from "node:crypto";

const read = (path) => readFileSync(path, "utf8").split("\r\n").join("\n");
const files = (dir) =>
  readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    if (name === "target" || name === "node_modules") return [];
    return statSync(path).isDirectory() ? files(path) : path.endsWith(".rs") ? [path] : [];
  });

// ---- Request structs ------------------------------------------------------------------------------------------
const structs = new Map();
const enums = new Map();
for (const path of [...files("apps/server/src"), ...files("crates")]) {
  if (/[\\/]tests?[\\/]/.test(path)) continue;
  const text = read(path);
  for (const m of text.matchAll(/((?:#\[[^\]]*\]\s*)*)(?:pub(?:\([a-z]+\))? )?struct (\w+)\s*\{([^}]*)\}/g)) {
    structs.set(m[2], { attrs: m[1], body: m[3] });
  }
  for (const m of text.matchAll(/((?:#\[[^\]]*\]\s*)*)(?:pub(?:\([a-z]+\))? )?enum (\w+)\s*\{([^}]*)\}/g)) {
    enums.set(m[2], { attrs: m[1], body: m[3] });
  }
}

const camel = (name) => name.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase());
const casing = (attrs, name) => (/rename_all\s*=\s*"camelCase"/.test(attrs) ? camel(name) : name);
const hints = {
  email: "person@example.com", password: "change-me-please", name: "Name", title: "Title", content: "Text",
  display_name: "Name", body: "Text", description: "", query: "search words", question: "What do we know about this?",
  token: "", url: "https://example.com", language: "en", role: "member",
};

function sample(type, field, depth) {
  type = type.trim();
  if (/^Option</.test(type)) return undefined;
  if (/^(String|&str|Box<str>)$/.test(type)) return hints[field] ?? "";
  if (/^bool$/.test(type)) return false;
  if (/^(u|i)(8|16|32|64|size)$/.test(type)) return 0;
  if (/^f(32|64)$/.test(type)) return 0;
  if (/^(Vec|HashSet|BTreeSet)</.test(type)) return [];
  if (/^(HashMap|BTreeMap)</.test(type) || /^(serde_json::)?Value$/.test(type)) return {};
  const name = type.split("::").pop();
  if (enums.has(name)) {
    const { attrs, body } = enums.get(name);
    const first = body.split("\n").map((l) => l.trim()).find((l) => /^[A-Z]\w*/.test(l));
    if (!first) return "";
    const variant = first.match(/^(\w+)/)[1];
    const rename = body.slice(0, body.indexOf(variant)).match(/rename\s*=\s*"([^"]+)"\s*\)\]\s*$/);
    if (rename) return rename[1];
    const rule = attrs.match(/rename_all\s*=\s*"(\w+)"/)?.[1];
    if (rule === "snake_case") return variant.replace(/([a-z0-9])([A-Z])/g, "$1_$2").toLowerCase();
    if (rule === "lowercase") return variant.toLowerCase();
    if (rule === "kebab-case") return variant.replace(/([a-z0-9])([A-Z])/g, "$1-$2").toLowerCase();
    if (rule === "camelCase") return variant[0].toLowerCase() + variant.slice(1);
    return variant;
  }
  if (structs.has(name) && depth < 3) return example(name, depth + 1);
  return "";
}

function example(name, depth = 0) {
  const found = structs.get(name);
  if (!found) return undefined;
  const out = {};
  let pending = "";
  for (const raw of found.body.split("\n")) {
    const line = raw.trim();
    if (line.startsWith("#[")) { pending += line; continue; }
    if (line.startsWith("//") || !line) continue;
    const m = line.match(/^(?:pub(?:\([a-z]+\))? )?(\w+):\s*(.+?),?$/);
    if (!m) { pending = ""; continue; }
    const [, field, type] = m;
    const skip = /serde\(\s*(?:[^)]*,\s*)?(default|skip)/.test(pending);
    const flatten = /flatten/.test(pending);
    const rename = pending.match(/rename\s*=\s*"([^"]+)"/)?.[1];
    pending = "";
    if (skip || flatten) continue;
    const value = sample(type, field, depth);
    if (value === undefined) continue;
    out[rename ?? casing(found.attrs, field)] = value;
  }
  return out;
}

// ---- Routes ---------------------------------------------------------------------------------------------------
const doc = read("mindmap/technical/api-reference.md");
// A table row, split on the bars that are outside backticks and not escaped.
function splitCells(line) {
  const cells = [];
  let cell = "";
  let code = false;
  for (let i = 0; i < line.length; i++) {
    const c = line[i];
    if (c === "`") code = !code;
    if (c === "|" && !code && line[i - 1] !== "\\") { cells.push(cell.trim()); cell = ""; } else cell += c;
  }
  return cells.slice(1);
}
const sections = [];
for (const part of doc.split(/^## /m).slice(1)) {
  const title = part.split("\n")[0].trim();
  if (title === "Conventions") continue;
  const rows = part.split("\n").filter((l) => /^\| (GET|POST|PUT|PATCH|DELETE) \|/.test(l)).map((line) => {
    const cells = splitCells(line);
    return {
      method: cells[0], path: cells[1].replace(/`/g, ""), authn: cells[2], guards: cells[3],
      request: cells.slice(4, -1).join(" "), response: cells[cells.length - 1],
    };
  });
  if (rows.length) sections.push({ title, rows });
}

const variables = new Map();
const variable = (param) => {
  const name = camel(param);
  variables.set(name, param);
  return name;
};
const paramsOf = (path) => [...path.matchAll(/\{(\w+)\}/g)].map((m) => m[1]);
const toUrl = (path) => path.replace(/\{(\w+)\}/g, (_, p) => `{{${variable(p)}}}`);

const capital = (s) => s.charAt(0).toUpperCase() + s.slice(1);
const resource = (path) => {
  const segments = path.split("/").filter(Boolean).slice(1); // after v1
  const generic = ["workspaces", "organizations", "system", "profile", "projects", "repositories", "connectors", "artifacts"];
  let rest = segments;
  if (generic.includes(rest[0]) && rest[1]?.startsWith("{") && rest[2]) rest = [rest[2]];
  else if (rest[0] === "system" && rest[1] && !rest[1].startsWith("{")) rest = [rest[1]];
  else rest = [rest[0]];
  return (rest[0] ?? "other").replace(/^\{.*\}$/, "other");
};
const label = (s) => capital(s.replace(/[-_]/g, " "));

const tokenSetters = new Set(["/v1/auth/login", "/v1/auth/register", "/v1/auth/refresh", "/v1/setup/admin"]);
const idOf = (s) => createHash("md5").update(s).digest("hex").replace(/^(.{8})(.{4})(.{4})(.{4})(.{12}).*$/, "$1-$2-$3-$4-$5");

function request(row) {
  const name = `${row.method} ${row.path.replace(/^\/v1/, "")}`;
  const typeName = row.request.split(/[\s(,]/)[0].replace(/<.*$/, "");
  const hasBody = row.method !== "GET" && row.method !== "DELETE" && typeName && typeName !== "—";
  const notes = [`Authentication: ${row.authn}.`];
  if (row.guards && row.guards !== "—") notes.push(`Guards: ${row.guards}.`);
  if (hasBody) notes.push(`Body: ${row.request}. Required fields are filled with placeholders; optional ones are left out.`);
  if (row.response && row.response !== "—") notes.push(`Response: ${row.response}.`);
  const item = {
    name,
    request: {
      method: row.method,
      header: [],
      url: {
        raw: `{{baseUrl}}${toUrl(row.path)}`,
        host: ["{{baseUrl}}"],
        path: toUrl(row.path).split("/").filter(Boolean),
      },
      description: notes.join("\n\n"),
    },
  };
  if (/^(public|signed link)/.test(row.authn)) item.request.auth = { type: "noauth" };
  if (hasBody) {
    item.request.header.push({ key: "Content-Type", value: "application/json" });
    item.request.body = {
      mode: "raw",
      raw: JSON.stringify(example(typeName) ?? {}, null, 2),
      options: { raw: { language: "json" } },
    };
  }
  if (tokenSetters.has(row.path)) {
    item.event = [{
      listen: "test",
      script: {
        type: "text/javascript",
        exec: [
          "// Keeps the new session in the collection variables, so every other request is signed in.",
          "if (pm.response.code >= 200 && pm.response.code < 300) {",
          "  const body = pm.response.json();",
          "  if (body && body.access_token) pm.collectionVariables.set('accessToken', body.access_token);",
          "}",
        ],
      },
    }];
  }
  return item;
}

const folders = sections.map(({ title, rows }) => {
  if (rows.length <= 25) return { name: title, item: rows.map(request) };
  const groups = new Map();
  for (const row of rows) {
    const key = resource(row.path);
    if (!groups.has(key)) groups.set(key, []);
    groups.get(key).push(row);
  }
  // Tiny groups are gathered so a folder is never a single request.
  const other = [];
  const item = [];
  for (const [key, list] of groups) {
    if (list.length < 3) other.push(...list);
    else item.push({ name: label(key), item: list.map(request) });
  }
  if (other.length) item.push({ name: "Other", item: other.map(request) });
  return { name: title, item };
});

const description = [
  "The whole RepoMemo HTTP API, generated from the router (`node scripts/build-postman-collection.mjs`).",
  "",
  "**Set up once:** open the collection, then *Variables*, and set `baseUrl` (your server) and `accessToken` (a personal access token `rmp_...` or a session token). Every folder and request inherits them; requests hold no values of their own.",
  "",
  "**Or sign in:** run *POST /auth/login*; its test script stores the new access token in `accessToken`.",
  "",
  "Path parameters (`{{workspaceId}}`, `{{artifactId}}`, ...) are collection variables as well: set one and every request that uses it follows. Personal tokens are refused on session-only routes (the request description says which).",
].join("\n");

const collection = {
  info: {
    _postman_id: idOf("repomemo-api-collection"),
    name: "RepoMemo API",
    description,
    schema: "https://schema.getpostman.com/json/collection/v2.1.0/collection.json",
  },
  auth: { type: "bearer", bearer: [{ key: "token", value: "{{accessToken}}", type: "string" }] },
  variable: [
    { key: "baseUrl", value: "http://127.0.0.1:8787", type: "string", description: "Address of the RepoMemo server, without a trailing slash." },
    { key: "accessToken", value: "", type: "secret", description: "A personal access token (rmp_...) or the access_token of a sign-in." },
    ...[...variables.keys()].sort().map((key) => ({ key, value: "", type: "string", description: `Value of the {${variables.get(key)}} path parameter.` })),
  ],
  item: folders,
};

const target = "collections/RepoMemo.postman_collection.json";
const built = JSON.stringify(collection, null, 2) + "\n";
if (process.argv.includes("--check")) {
  // `npm run docs:check` runs this: the committed collection must be the one the routes and request structs give.
  let committed = "";
  try {
    committed = read(target);
  } catch {}
  if (committed !== built) {
    console.error(`${target} is out of date; run: node scripts/build-postman-collection.mjs`);
    process.exit(1);
  }
  process.exit(0);
}
mkdirSync("collections", { recursive: true });
writeFileSync(target, built);
const count = (items) => items.reduce((n, i) => n + (i.item ? count(i.item) : 1), 0);
console.log(`${count(folders)} requests in ${folders.length} folders, ${variables.size + 2} variables`);
