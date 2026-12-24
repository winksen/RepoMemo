// Writes the OpenAPI 3.1 description of the HTTP API to docs/api/openapi.json (V0.12.156).
// usage: node scripts/build-openapi.mjs [--check]   (--check only compares, and fails when the file differs; CI)
//
// Nothing is written by hand: the routes, their parameters, bodies and answers come from the router and the signatures of its
// handlers (list-routes.mjs), the schemas from the structs and enums with their serde attributes, the sections from
// mindmap/technical/api-reference.md. A type the generator does not know stops it with the route or field that uses it.
import { execFileSync } from "node:child_process";
import { readFileSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const read = (path) => readFileSync(path, "utf8").split("\r\n").join("\n");
const files = (dir) =>
  readdirSync(dir).flatMap((name) => {
    const path = `${dir}/${name}`;
    if (name === "target" || name === "tests" || name === "tests.rs") return [];
    return statSync(path).isDirectory() ? files(path) : path.endsWith(".rs") ? [path] : [];
  });

/** The index just past the bracket that closes the one at `open`. */
function closing(text, open, pair) {
  let depth = 0;
  for (let index = open; index < text.length; index++) {
    if (text[index] === pair[0]) depth++;
    else if (text[index] === pair[1] && --depth === 0) return index + 1;
  }
  return text.length;
}

/** Splits at commas outside brackets and outside quotes. */
function parts(text) {
  const found = [];
  let depth = 0;
  let quoted = false;
  let current = "";
  for (const [index, character] of [...text].entries()) {
    if (character === '"' && text[index - 1] !== "\\") quoted = !quoted;
    if (!quoted && "<([{".includes(character)) depth++;
    if (!quoted && ">)]}".includes(character)) depth--;
    if (character === "," && depth === 0 && !quoted) {
      found.push(current);
      current = "";
    } else current += character;
  }
  found.push(current);
  return found.map((part) => part.trim()).filter(Boolean);
}

/** The doc comment, the serde settings and the declaration of a field, a variant or a type. */
function read_item(text) {
  const doc = [];
  let serde = "";
  let rest = text.trim();
  for (;;) {
    if (rest.startsWith("//")) {
      const line = rest.split("\n", 1)[0];
      if (line.startsWith("///")) doc.push(line.slice(3).trim());
      rest = rest.slice(line.length).trim();
    } else if (rest.startsWith("#[")) {
      const end = closing(rest, 1, "[]");
      if (/^#\[serde/.test(rest)) serde += `${rest.slice(8, end - 2)},`;
      rest = rest.slice(end).trim();
    } else break;
  }
  const settings = new Map(parts(serde).map((entry) => {
    const [key, value] = entry.split(/\s*=\s*/);
    return [key, value?.replace(/"/g, "") ?? true];
  }));
  return { doc: doc.join(" "), serde: settings, rest };
}

/** Comment lines hold commas and brackets, so they are kept apart from the split: each is put back on the item after it. */
function items(body) {
  const comments = [];
  const bare = body.replace(/^\s*\/\/.*$/gm, (line) => `\u0001${comments.push(line.trim()) - 1}\u0002`);
  return parts(bare).map((item) => read_item(item.replace(/\u0001(\d+)\u0002/g, (_, index) => `${comments[index]}\n`)));
}

// ---- The types ------------------------------------------------------------------------------------------------
const types = [];
const aliases = new Map();
for (const path of [...files("apps/server/src"), ...files("crates")]) {
  const text = read(path);
  for (const alias of text.matchAll(/^(?:pub(?:\([a-z]+\))? )?type (\w+) = ([^;]+);/gm)) aliases.set(alias[1], alias[2]);
  for (const match of text.matchAll(/^[ \t]*(?:pub(?:\([a-z ]+\))? )?(struct|enum) (\w+)(?:<[^>{(]*>)?\s*([{(])/gm)) {
    const open = match.index + match[0].length - 1;
    const above = text.slice(0, match.index).split("\n");
    let first = above.length - 1;
    while (first > 0 && /^\s*(\/\/\/|#\[|\)\]|[a-z_]+ ?=|"|derive)/.test(above[first - 1])) first--;
    const { doc, serde } = read_item(above.slice(first).join("\n"));
    types.push({
      kind: match[1], name: match[2], path, doc, serde, tuple: match[3] === "(",
      body: text.slice(open + 1, closing(text, open, match[3] === "(" ? "()" : "{}") - 1),
    });
  }
}
const byName = Map.groupBy(types, (type) => type.name);

/** The type of that name a file means: its own, one named by its path, else the only one or the domain's. */
function find(name, from) {
  const segments = name.split("::");
  const found = byName.get(segments.at(-1)) ?? [];
  const module = segments.length > 1 ? segments.at(-2).replace(/^repomemo_/, "") : null;
  return found.find((type) => module && type.path.includes(`/${module}`))
    ?? found.find((type) => type.path === from)
    ?? found.find((type) => type.path.split("/").slice(0, 3).join("/") === from.split("/").slice(0, 3).join("/"))
    ?? found.find((type) => type.path === "crates/domain/src/lib.rs")
    ?? found[0];
}

const camel = (name) => name.replace(/_([a-z0-9])/g, (_, letter) => letter.toUpperCase());
const snake = (name) => name.replace(/([a-z0-9])([A-Z])/g, "$1_$2").toLowerCase();
const cased = (name, rule) => ({
  snake_case: snake(name), lowercase: name.toLowerCase(), "kebab-case": snake(name).replace(/_/g, "-"),
  camelCase: camel(name).replace(/^./, (letter) => letter.toLowerCase()), UPPERCASE: name.toUpperCase(),
}[rule] ?? name);

const schemas = {};
const nameOf = new Map();
/** Puts a type among the components, for what is sent or for what is answered, and gives its reference. */
function reference(type, sent) {
  const key = `${type.path} ${type.name} ${sent}`;
  if (!nameOf.has(key)) {
    const module = type.path.split("/").at(-1).replace(".rs", "");
    // The same struct sent and answered is one component when both read alike.
    let name = type.name;
    const taken = () => [...nameOf.values()].includes(name);
    if (taken()) name = `${type.name}_${sent ? "sent" : module}`;
    if (taken()) name = `${type.name}_${module}_${sent ? "sent" : "answered"}`;
    nameOf.set(key, name);
    schemas[name] = {};
    const schema = { ...(type.doc ? { description: type.doc } : {}), ...describe(type, sent) };
    const twin = nameOf.get(`${type.path} ${type.name} ${!sent}`);
    if (twin && JSON.stringify(schemas[twin]) === JSON.stringify(schema)) {
      delete schemas[name];
      nameOf.set(key, twin);
    } else schemas[name] = schema;
  }
  return { $ref: `#/components/schemas/${nameOf.get(key)}` };
}

const nullable = (schema) =>
  Object.keys(schema).length === 0 ? schema
    : typeof schema.type === "string" && !schema.enum ? { ...schema, type: [schema.type, "null"] }
      : { anyOf: [schema, { type: "null" }] };

function schemaOf(rust, from, sent, context) {
  const type = rust.trim().replace(/^&\s*('\w+\s+)?(mut\s+)?/, "").replace(/<'\w+>$/, "");
  const wrapped = (name) => new RegExp(`^(?:[\\w:]+::)?(?:${name})<([^]+)>$`).exec(type)?.[1];
  const inner = (text) => schemaOf(text, from, sent, context);
  if (/^(String|str|PathBuf|Uuid)$/.test(type)) return { type: "string" };
  if (type === "bool") return { type: "boolean" };
  if (/^[ui](8|16|32|64|128|size)$/.test(type)) return type[0] === "u" ? { type: "integer", minimum: 0 } : { type: "integer" };
  if (/^f(32|64)$/.test(type)) return { type: "number" };
  if (/^(serde_json::)?Value$/.test(type)) return {};
  if (/^DateTime</.test(type) || /^(chrono::)?DateTime/.test(type)) return { type: "string", format: "date-time" };
  if (wrapped("Changes") !== undefined) {
    // What PATCH takes: any of the fields the full save has.
    const whole = find(wrapped("Changes"), from);
    const { required: _, ...fields } = object(whole.body, whole, sent);
    return { ...fields, minProperties: 1 };
  }
  if (wrapped("Option") !== undefined) return nullable(inner(wrapped("Option")));
  if (wrapped("Box|Arc|Cow") !== undefined) return inner(parts(wrapped("Box|Arc|Cow")).at(-1));
  if (wrapped("Vec|VecDeque|BTreeSet|HashSet") !== undefined) return { type: "array", items: inner(wrapped("Vec|VecDeque|BTreeSet|HashSet")) };
  if (wrapped("BTreeMap|HashMap") !== undefined) return { type: "object", additionalProperties: inner(parts(wrapped("BTreeMap|HashMap"))[1]) };
  if (/^(serde_json::)?Map</.test(type)) return { type: "object" };
  if (type.startsWith("[")) return { type: "array", items: inner(type.slice(1, -1).split(";")[0]) };
  if (type.startsWith("(")) return { type: "array", prefixItems: parts(type.slice(1, -1)).map(inner) };
  const found = find(type, from);
  if (found) return reference(found, sent);
  if (aliases.has(type)) return inner(aliases.get(type));
  throw new Error(`${context}: the type ${type} is not one the generator knows`);
}

/** The properties of a struct's body, or of an enum's variant. */
function object(body, type, sent) {
  const properties = {};
  const required = [];
  const flattened = [];
  const defaults = type.serde.has("default");
  for (const field of items(body)) {
    const match = /^(?:pub(?:\([a-z ]+\))?\s+)?(?:r#)?(\w+)\s*:\s*([^]+)$/.exec(field.rest);
    if (!match) throw new Error(`${type.name}: a field could not be read: ${field.rest.slice(0, 80)}`);
    if (field.serde.has("skip") || field.serde.has(sent ? "skip_deserializing" : "skip_serializing")) continue;
    const name = field.serde.get("rename") ?? cased(match[1], type.serde.get("rename_all"));
    const schema = schemaOf(match[2], type.path, sent, `${type.name}.${match[1]}`);
    if (field.serde.has("flatten")) {
      flattened.push(schema);
      continue;
    }
    properties[name] = field.doc ? { ...(schema.$ref ? { allOf: [schema] } : schema), description: field.doc } : schema;
    const mayLack = sent
      ? field.serde.has("default") || defaults || /^Option</.test(match[2])
      : field.serde.has("skip_serializing_if");
    if (!mayLack) required.push(name);
  }
  const own = { type: "object", properties, ...(required.length ? { required } : {}) };
  return flattened.length ? { allOf: [own, ...flattened] } : own;
}

function describe(type, sent) {
  if (type.kind === "struct") {
    if (type.tuple) return schemaOf(items(type.body)[0].rest.replace(/^pub(\([a-z]+\))?\s+/, ""), type.path, sent, type.name);
    return object(type.body, type, sent);
  }
  const tag = type.serde.get("tag");
  const content = type.serde.get("content");
  const names = [];
  const shapes = [];
  for (const variant of items(type.body)) {
    if (variant.serde.has("skip")) continue;
    const [, bare, open, held] = /^(\w+)\s*([({])?([^]*)$/.exec(variant.rest);
    const name = variant.serde.get("rename") ?? cased(bare, type.serde.get("rename_all"));
    const inner = open ? held.replace(/[)}]\s*(=[^]*)?$/, "") : "";
    const shape = open === "{" ? object(inner, { ...type, serde: variant.serde }, sent)
      : open === "(" ? schemaOf(parts(inner)[0], type.path, sent, `${type.name}::${bare}`) : null;
    if (tag) {
      const tagged = { type: "object", properties: { [tag]: { const: name } }, required: [tag] };
      if (!shape) shapes.push(tagged);
      else if (content) shapes.push({ ...tagged, properties: { ...tagged.properties, [content]: shape }, required: [tag, content] });
      else shapes.push({ allOf: [tagged, shape] });
    } else if (type.serde.has("untagged")) shapes.push(shape ?? { type: "null" });
    else if (shape) shapes.push({ type: "object", properties: { [name]: shape }, required: [name] });
    else names.push(name);
  }
  const plain = { type: "string", enum: names };
  if (!shapes.length) return plain;
  return { anyOf: [...(names.length ? [plain] : []), ...shapes] };
}

// ---- The routes -----------------------------------------------------------------------------------------------
const sections = new Map();
let section = "Other";
for (const line of read("mindmap/technical/api-reference.md").split("\n")) {
  if (line.startsWith("## ")) section = line.slice(3).trim();
  const row = /^\| ([A-Z]+) \| `([^`]+)` \|/.exec(line);
  if (row) sections.set(`${row[1]} ${row[2]}`, section);
}

/** The type inside `Extractor<…>` in a signature. */
function held(text, extractor) {
  const at = text.search(new RegExp(`\\b${extractor}<`));
  if (at < 0) return null;
  const open = text.indexOf("<", at);
  return text.slice(open + 1, closing(text, open, "<>") - 1).trim();
}

// What 1.x keeps: the first pattern of the table that a route matches (V0.12.158).
const stability = JSON.parse(read("scripts/route-stability.json")).routes.map(([kind, pattern]) => {
  if (!["public", "internal", "experimental"].includes(kind)) throw new Error(`scripts/route-stability.json: ${kind} is not a kind of route`);
  return { kind, pattern, used: false, expression: new RegExp(`^${pattern.split("*").map((part) => part.replace(/[.?+^$()[\\]{}|\\\\]/g, "\\\\$&")).join(".*")}$`) };
});
function stabilityOf(context, path) {
  const found = stability.find((entry) => entry.expression.test(path));
  if (!found) throw new Error(`${context}: scripts/route-stability.json says nothing of it; decide whether 1.x keeps it`);
  found.used = true;
  return found.kind;
}

const SESSIONS = {
  session: "Needs a signed-in session; a personal access token is refused.",
  managing: "A personal access token needs the scope for managing workspaces.",
};
const rows = JSON.parse(execFileSync("node", ["scripts/list-routes.mjs", "--json"], { encoding: "utf8", maxBuffer: 1 << 28 }));
const handlerNames = Map.groupBy(rows, (row) => row.handler.split("::").at(-1));
/** The routes the server lists in a constant for something it does to some of them; each has to be a route. */
function listed(file, name, method) {
  const paths = [...new RegExp(`const ${name}[^=]*= &\\[([^]*?)\\];`).exec(read(file))[1].matchAll(/"([^"]+)"/g)].map((match) => match[1]);
  for (const path of paths) if (!rows.some((row) => row.method === method && row.path === path)) throw new Error(`${file} lists ${method} ${path}, which is not a route`);
  return paths;
}
const creating = listed("apps/server/src/idempotency.rs", "CREATING", "POST");
const tagged = listed("apps/server/src/conditional.rs", "TAGGED", "GET");
// The routes that will go (V0.12.184), as the server announces them.
const going = [.../const DEPRECATED[^=]*= &\[([^]*?)\];/.exec(read("apps/server/src/deprecations.rs"))[1].matchAll(/method: "(\w+)",\s*path: "([^"]+)"/g)].map((match) => `${match[1]} ${match[2]}`);
for (const route of going) if (!rows.some((row) => `${row.method} ${row.path}` === route)) throw new Error(`apps/server/src/deprecations.rs lists ${route}, which is not a route`);
const operations = new Set();
const paths = {};
for (const row of rows) {
  const context = `${row.method} ${row.path}`;
  if (row.note) throw new Error(`${context}: ${row.note}`);
  const short = row.handler.split("::").at(-1);
  // A name of one word says too little by itself: `backups_delete`, not `delete`.
  let id = handlerNames.get(short).length > 1 || !short.includes("_") ? row.handler.split("::").filter((part, index, all) => part !== all[index - 1]).join("_") : short;
  while (operations.has(id)) id += "_";
  operations.add(id);
  const parameters = [...row.path.matchAll(/\{(\w+)\}/g)].map((match) => ({ name: match[1], in: "path", required: true, schema: { type: "string" } }));
  const queries = [...row.params.matchAll(/\bQuery<(\w+(?:::\w+)*)>/g)].map((match) => match[1]);
  for (const query of queries) {
    const type = find(query, row.file);
    if (!type) throw new Error(`${context}: the query ${query} was not found`);
    const shape = object(type.body, type, true);
    for (const [name, schema] of Object.entries(shape.properties)) {
      const { description, ...rest } = schema;
      parameters.push({ name, in: "query", required: shape.required?.includes(name) ?? false, ...(description ? { description } : {}), schema: rest });
    }
  }
  if (row.method === "POST" && creating.includes(row.path)) {
    parameters.push({ name: "Idempotency-Key", in: "header", required: false, description: "A text of your own for this request; sent again with the same key within a day, it is answered as the first time and makes nothing.", schema: { type: "string", maxLength: 200 } });
  }
  const tags = row.method === "GET" && tagged.includes(row.path);
  if (tags) parameters.push({ name: "If-None-Match", in: "header", required: false, description: "The `ETag` of the answer you have; `304` without a body says it has not changed.", schema: { type: "string" } });
  const sentences = row.doc.split(/(?<=[.!?])\s+(?=[A-Z])/);
  const summary = (sentences[0] || `${short[0].toUpperCase()}${short.slice(1).replace(/_/g, " ")}`).replace(/\.$/, "");
  const description = [sentences.slice(1).join(" "), SESSIONS[row.authn]].filter(Boolean).join("\n\n");
  const operation = {
    operationId: id, tags: [sections.get(context) ?? "Other"], summary, "x-stability": stabilityOf(context, row.path), ...(going.includes(context) ? { deprecated: true } : {}), ...(description ? { description } : {}),
    ...(row.authn === "public" ? { security: [] } : {}), ...(parameters.length ? { parameters } : {}),
  };
  const body = held(row.params, "Json") ?? held(row.params, "PreconditionJson");
  if (body) {
    operation.requestBody = {
      required: !/Option<\s*Json</.test(row.params),
      content: { "application/json": { schema: schemaOf(body, row.file, true, context) } },
    };
  } else if (/\b(Bytes|Body|Request)\b/.test(row.params) && row.method !== "GET") {
    operation.requestBody = { required: true, content: { "application/octet-stream": { schema: { type: "string", contentMediaType: "application/octet-stream" } } } };
  }
  const answer = held(row.returns, "Json");
  const made = /StatusCode::(CREATED|ACCEPTED|NO_CONTENT)/.exec(row.body)?.[1];
  const plain = !answer && /StatusCode/.test(row.returns) && !/Response/.test(row.returns);
  const status = made && /StatusCode|Response/.test(row.returns) ? { CREATED: "201", ACCEPTED: "202", NO_CONTENT: "204" }[made] : plain ? "204" : "200";
  const paged = parameters.some((parameter) => parameter.name === "cursor") && /HeaderMap|Response/.test(row.returns);
  operation.responses = {
    [status]: {
      description: "Done",
      ...(paged ? { headers: {
        "X-Next-Cursor": { description: "Send it as `cursor` for the next page; absent on the last one", schema: { type: "string" } },
        "X-Total-Count": { description: "How many entries there are in all", schema: { type: "integer" } },
      } } : {}),
      ...(answer ? { content: { "application/json": { schema: schemaOf(answer, row.file, false, context) } } }
        : status === "204" || plain ? {} : { content: { "*/*": {} } }),
    },
    ...(tags ? { 304: { description: "Not changed since the answer named in `If-None-Match`" } } : {}),
    default: { $ref: "#/components/responses/Error" },
  };
  (paths[row.path] ??= {})[row.method.toLowerCase()] = operation;
}

for (const { pattern, used } of stability) if (!used) throw new Error(`scripts/route-stability.json: no route matches ${pattern}`);

// The codes of errors, from the server's own table (V0.12.159).
const table = /const CODES[^=]*= &\[([^]*?)\n\];/.exec(read("apps/server/src/errors.rs"))[1];
const codes = [...table.matchAll(/\(\s*"(\w+)",\s*"([^"]+)",?\s*\)/g)].map((match) => `- \`${match[1]}\`: ${match[2]}`);
if (!codes.length) throw new Error("the error codes could not be read from apps/server/src/errors.rs");
for (const path of files("apps/server/src")) {
  for (const used of read(path).matchAll(/ApiError::new\(\s*[\w:]+,\s*"(\w+)"/g)) {
    if (!codes.some((code) => code.startsWith(`- \`${used[1]}\``))) throw new Error(`${path}: the error code ${used[1]} is not in the list in errors.rs`);
  }
}

const description = {
  openapi: "3.1.0",
  info: {
    title: "RepoMemo API", version: "v1",
    description: "The HTTP API of a RepoMemo server, generated from its routes. Conventions and examples: docs/API.md.",
    license: { name: "MIT License", identifier: "MIT" },
  },
  servers: [{ url: "/", description: "The server this file was read from" }],
  security: [{ token: [] }],
  tags: [...new Set(Object.values(paths).flatMap((path) => Object.values(path).flatMap((operation) => operation.tags)))].map((name) => ({ name })),
  paths,
  components: {
    securitySchemes: { token: { type: "http", scheme: "bearer", description: "A personal access token (`rmp_…`) or the access token of a sign-in." } },
    responses: { Error: { description: "The request was refused or failed", content: { "application/json": { schema: { $ref: "#/components/schemas/ApiFailure" } } } } },
    schemas: {
      ApiFailure: {
        type: "object", required: ["error"],
        properties: { error: { type: "object", required: ["code", "message"], properties: { code: { type: "string", description: `One of these; a later server may add others:\n\n${codes.join("\n")}` }, message: { type: "string", description: "A sentence for a person; it may change." } } } },
      },
      ...Object.fromEntries(Object.entries(schemas).sort(([left], [right]) => (left < right ? -1 : 1))),
    },
  },
};

const target = "docs/api/openapi.json";
const built = `${JSON.stringify(description, null, 1)}\n`;
if (process.argv.includes("--check")) {
  let committed = "";
  try {
    committed = read(target);
  } catch {}
  if (committed !== built) {
    console.error(`${target} is out of date; run: node scripts/build-openapi.mjs`);
    process.exit(1);
  }
  process.exit(0);
}
writeFileSync(target, built);
console.log(`${rows.length} operations, ${Object.keys(description.components.schemas).length} schemas`);
