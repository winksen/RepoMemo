// Writes the small API client clients/typescript/repomemo.ts (V0.12.180) from docs/api/openapi.json: one file with no
// dependency, to copy into a project. It holds the public routes, the ones 1.x keeps.
// usage: node scripts/build-api-clients.mjs [--check]   (--check only compares, and fails when a file differs; docs:check, in CI)
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname } from "node:path";

const read = (path) => readFileSync(path, "utf8").replace(/\r\n/g, "\n");
const api = JSON.parse(read("docs/api/openapi.json"));
const BINARY = "application/octet-stream";

const operations = Object.entries(api.paths).flatMap(([path, methods]) => Object.entries(methods).map(([method, operation]) => {
  const named = (place) => (operation.parameters ?? []).filter((parameter) => parameter.in === place);
  const [status, answered] = Object.entries(operation.responses)[0];
  const body = operation.requestBody?.content;
  return {
    name: operation.operationId, method: method.toUpperCase(), path, summary: operation.summary, stability: operation["x-stability"],
    inPath: named("path"), inQuery: named("query"), repeatable: named("header").some((parameter) => parameter.name === "Idempotency-Key"),
    body: body && (body["application/json"]?.schema ?? BINARY), bodyRequired: operation.requestBody?.required,
    answer: answered.content?.["application/json"]?.schema ?? (answered.content && status !== "204" ? BINARY : null),
    paged: Boolean(answered.headers?.["X-Next-Cursor"]),
  };
})).filter((operation) => operation.stability === "public").sort((left, right) => (left.name < right.name ? -1 : 1));

// ---- TypeScript -----------------------------------------------------------------------------------------------
const used = new Set();
const key = (name) => (/^[A-Za-z_]\w*$/.test(name) ? name : JSON.stringify(name));
function ts(schema) {
  if (schema.$ref) {
    const name = schema.$ref.split("/").at(-1);
    used.add(name);
    return name;
  }
  if (schema.const !== undefined) return JSON.stringify(schema.const);
  if (schema.enum) return schema.enum.map((value) => JSON.stringify(value)).join(" | ") || "never";
  if (schema.anyOf) return [...new Set(schema.anyOf.map(ts))].join(" | ");
  if (schema.allOf) return schema.allOf.map((part) => (part.anyOf ? `(${ts(part)})` : ts(part))).join(" & ");
  if (Array.isArray(schema.type)) return schema.type.map((type) => ts({ ...schema, type })).join(" | ");
  if (schema.type === "null") return "null";
  if (schema.type === "string") return "string";
  if (schema.type === "boolean") return "boolean";
  if (schema.type === "integer" || schema.type === "number") return "number";
  if (schema.prefixItems) return `[${schema.prefixItems.map(ts).join(", ")}]`;
  if (schema.type === "array") return `Array<${ts(schema.items ?? {})}>`;
  if (schema.properties) {
    const fields = Object.entries(schema.properties).map(([name, field]) => `${key(name)}${schema.required?.includes(name) ? "" : "?"}: ${ts(field)}`);
    return fields.length ? `{ ${fields.join("; ")} }` : "Record<string, never>";
  }
  if (schema.type === "object") return `Record<string, ${schema.additionalProperties ? ts(schema.additionalProperties) : "unknown"}>`;
  return "unknown";
}

function typescript() {
  const inputs = operations.map((operation) => {
    const fields = [
      ...operation.inPath.map((parameter) => `${parameter.name}: string`),
      ...operation.inQuery.map((parameter) => `${key(parameter.name)}${parameter.required ? "" : "?"}: ${ts(parameter.schema)}`),
      ...(operation.body ? [`body${operation.bodyRequired ? "" : "?"}: ${operation.body === BINARY ? "Blob | Uint8Array<ArrayBuffer>" : ts(operation.body)}`] : []),
      ...(operation.repeatable ? ["idempotency_key?: string"] : []),
    ];
    const answer = operation.answer === BINARY ? "Response" : operation.answer ? ts(operation.answer) : "void";
    return `  /** ${operation.summary}. \`${operation.method} ${operation.path}\` */\n  ${operation.name}: { input: { ${[...fields, "headers?: Record<string, string>"].join("; ")} }; answer: ${answer} };`;
  });
  const schemas = new Map();
  for (const name of used) schemas.set(name, ts(api.components.schemas[name])); // `used` grows while it is read
  const routes = operations.map((operation) => `  ${operation.name}: ["${operation.method}", "${operation.path}", ${JSON.stringify(operation.inQuery.map((parameter) => parameter.name))}],`);
  const paged = operations.filter((operation) => operation.paged).map((operation) => `"${operation.name}"`);
  return `// The RepoMemo API for TypeScript and JavaScript: the public routes, with their types. It needs \`fetch\` and nothing else.
// Written by scripts/build-api-clients.mjs from docs/api/openapi.json; do not edit. How to use it: docs/API.md.

${[...schemas].sort(([left], [right]) => (left < right ? -1 : 1)).map(([name, type]) => `export type ${name} = ${type};`).join("\n")}

/** What each route takes and answers, by its name in the OpenAPI file. */
export interface Operations {
${inputs.join("\n")}
}

const ROUTES: { [Name in keyof Operations]: [method: string, path: string, query: string[]] } = {
${routes.join("\n")}
};

/** The lists that answer in pages. */
export type Paged = ${paged.join(" | ")};

/** The server refused the request: \`code\` is stable, \`message\` is for a person. */
export class RepoMemoError extends Error {
  constructor(readonly status: number, readonly code: string, message: string) {
    super(message);
    this.name = "RepoMemoError";
  }
}

export class RepoMemo {
  private readonly url: string;

  /** \`url\` is the server's address; \`token\` a personal access token (\`rmp_…\`). */
  constructor(url: string, private readonly token: string) {
    this.url = url.replace(/\\/+$/, "");
  }

  /** Calls a route by its name, with its path and query parameters and its \`body\`. */
  async call<Name extends keyof Operations>(name: Name, input: Operations[Name]["input"]): Promise<Operations[Name]["answer"]> {
    const response = await this.send(name, input);
    if (response.status === 204) return undefined as Operations[Name]["answer"];
    const isJson = response.headers.get("content-type")?.startsWith("application/json");
    return (isJson ? await response.json() : response) as Operations[Name]["answer"];
  }

  /** Every entry of a list that answers in pages, reading the next page when it is needed. */
  async *each<Name extends Paged>(name: Name, input: Operations[Name]["input"]): AsyncGenerator<Operations[Name]["answer"][number]> {
    let cursor: string | null = null;
    do {
      const response = await this.send(name, { limit: 100, ...input, ...(cursor ? { cursor } : {}) });
      yield* (await response.json()) as Operations[Name]["answer"];
      cursor = response.headers.get("x-next-cursor");
    } while (cursor);
  }

  private async send(name: keyof Operations, input: object): Promise<Response> {
    const given = input as Record<string, unknown>;
    const [method, path, query] = ROUTES[name];
    const search = new URLSearchParams();
    for (const parameter of query) if (given[parameter] != null) search.set(parameter, String(given[parameter]));
    const headers = new Headers(given.headers as Record<string, string> | undefined);
    headers.set("authorization", \`Bearer \${this.token}\`);
    if (typeof given.idempotency_key === "string") headers.set("idempotency-key", given.idempotency_key);
    const raw = given.body instanceof Blob || given.body instanceof Uint8Array;
    if (given.body !== undefined) headers.set("content-type", raw ? "${BINARY}" : "application/json");
    const address = path.replace(/\\{(\\w+)\\}/g, (_, parameter: string) => encodeURIComponent(String(given[parameter])));
    const response = await fetch(\`\${this.url}\${address}\${search.size ? \`?\${search}\` : ""}\`, {
      method, headers, body: raw ? (given.body as BodyInit) : given.body === undefined ? undefined : JSON.stringify(given.body),
    });
    if (response.ok) return response;
    const failure = await response.json().catch(() => null) as { error?: { code?: string; message?: string } } | null;
    throw new RepoMemoError(response.status, failure?.error?.code ?? "unknown", failure?.error?.message ?? response.statusText);
  }
}
`;
}

const outputs = { "clients/typescript/repomemo.ts": typescript() };
for (const [path, text] of Object.entries(outputs)) {
  if (process.argv.includes("--check")) {
    let committed = "";
    try { committed = read(path); } catch { /* not written yet */ }
    if (committed !== text) {
      console.error(`${path} is out of date; run: node scripts/build-api-clients.mjs`);
      process.exit(1);
    }
  } else {
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, text);
  }
}
console.log(`API client: ${operations.length} routes`);
