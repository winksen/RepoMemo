#!/usr/bin/env node
// Route coverage (V0.11.3): every route the server offers is called by the web client or listed, with a reason, in
// scripts/api-only-routes.json. A route nobody calls is either meant to have no screen (the receivers, the public site, the
// protocol endpoints) or owed one (`owed: V0.11.N`, the release that adds it); each screen row removes its entries.
//
//   node scripts/check-routes.mjs          fails on an uncovered route, a stale entry or an entry with no reason
//   node scripts/check-routes.mjs --list   prints the routes by status
//
// A route is its path with every `{name}` or `${expression}` read as `{}`; the method is not part of the match.

import { execFileSync } from "node:child_process";
import { readFileSync, readdirSync, statSync, existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const MIN_REASON = 8;

/** A path with its parameters as `{}`, no query string and no trailing slash. */
export function normalise(path) {
  let out = "";
  for (let i = 0; i < path.length; i += 1) {
    if (path[i] === "$" && path[i + 1] === "{") {
      let depth = 1;
      i += 2;
      while (i < path.length && depth > 0) {
        if (path[i] === "{") depth += 1;
        else if (path[i] === "}") depth -= 1;
        i += 1;
      }
      // An expression that never closes holds a template of its own (`${x ? "" : `?a=${b}`}`): the path ends where it starts.
      if (depth > 0) break;
      i -= 1;
      out += "{}";
    } else if (path[i] === "{") {
      const end = path.indexOf("}", i);
      out += "{}";
      i = end < 0 ? path.length : end;
    } else out += path[i];
  }
  // A suffix that is an expression (`${query}`, `${paging}`) glued to a path is a query string, not a part of the path.
  out = out.replace(/([^/{}])\{\}$/, "$1");
  const cut = out.search(/[?#]/);
  if (cut >= 0) out = out.slice(0, cut);
  return out.length > 1 ? out.replace(/\/+$/, "") : out;
}

/** The paths the server declares with `.route("...", ...)`. */
export function serverRoutes(source) {
  const paths = new Set();
  for (const match of source.matchAll(/\.route\(\s*"([^"]+)"/g)) paths.add(normalise(match[1]));
  return paths;
}

/** The files that declare routes: `lib.rs` (the layers and the event streams) and one module for each area. */
export function serverRouteSource(root) {
  const src = join(root, "apps/server/src");
  const areas = readdirSync(join(src, "routes")).filter((name) => name.endsWith(".rs")).map((name) => join(src, "routes", name));
  return [join(src, "lib.rs"), ...areas].map((file) => readFileSync(file, "utf8")).join("\n");
}

/** A path written with `${a ? "x" : "y"}` is both paths. */
function variants(path) {
  const match = /\$\{[^{}]*\?\s*"([^"]*)"\s*:\s*"([^"]*)"[^{}]*\}/.exec(path);
  if (!match) return [path];
  return [match[1], match[2]].flatMap((choice) => variants(path.slice(0, match.index) + choice + path.slice(match.index + match[0].length)));
}

/** The paths the client builds: string and template literals that start with a route prefix, optionally after `${API_URL}`. */
export function clientPaths(source) {
  const found = new Set();
  const add = (raw) => { for (const path of variants(raw)) found.add(normalise(path)); };
  for (const match of source.matchAll(/(["'])(\/(?:v1|health|public|\.well-known)[^"'\n]*)\1/g)) add(match[2]);
  for (const match of source.matchAll(/`(?:\$\{[A-Za-z_.]+\})?(\/(?:v1|health|public|\.well-known)[^`]*)`/g)) add(match[1]);
  return found;
}

export function check(routes, called, listed) {
  const problems = [];
  const owed = [];
  for (const route of [...routes].sort()) {
    if (called.has(route)) continue;
    if (!(route in listed)) problems.push(`${route} is on the server but no screen calls it and it is not in scripts/api-only-routes.json: add the screen, or list it with the reason it has none`);
    else if (/^owed: /.test(listed[route])) owed.push(route);
  }
  for (const [route, reason] of Object.entries(listed)) {
    if (route === "_") continue;
    if (!routes.has(route)) problems.push(`scripts/api-only-routes.json lists ${route}, which the server does not have; remove it`);
    else if (called.has(route)) problems.push(`scripts/api-only-routes.json lists ${route}, which the client calls now; remove it`);
    if (typeof reason !== "string" || reason.trim().length < MIN_REASON) problems.push(`scripts/api-only-routes.json gives no reason for ${route}`);
  }
  return { problems, owed };
}

/**
 * The routes the route lister marks as reaching data without an authorization call (V0.11.450) against the reasoned list of
 * scripts/unguarded-routes.json: a newly marked route, an entry no longer marked and an entry with no reason are problems.
 */
export function checkMarked(marked, listed) {
  const problems = [];
  for (const route of marked) {
    if (!(route in listed)) problems.push(`${route} shows no authorization call (node scripts/list-routes.mjs): add the check, or list it in scripts/unguarded-routes.json with why none is needed`);
  }
  for (const [route, reason] of Object.entries(listed)) {
    if (!marked.includes(route)) problems.push(`scripts/unguarded-routes.json lists ${route}, which the route lister no longer marks; remove it`);
    if (typeof reason !== "string" || reason.trim().length < MIN_REASON) problems.push(`scripts/unguarded-routes.json gives no reason for ${route}`);
  }
  return problems;
}

/** The GET routes of the OpenAPI file that answer a list and take no `limit` (V0.12.174). */
export function unpagedLists(description) {
  return Object.entries(description.paths)
    .filter(([, { get }]) => get?.responses["200"]?.content?.["application/json"]?.schema.type === "array"
      && !(get.parameters ?? []).some((parameter) => parameter.name === "limit"))
    .map(([path]) => path);
}

/** Those routes against scripts/unpaged-lists.json, which says of each what keeps its list short. */
export function checkLists(unpaged, listed) {
  const problems = [];
  for (const route of unpaged) {
    if (!(route in listed)) problems.push(`GET ${route} answers its whole list: take a ListPage (apps/server/src/paging.rs), or list it in scripts/unpaged-lists.json with what keeps it short`);
  }
  for (const [route, reason] of Object.entries(listed)) {
    if (!unpaged.includes(route)) problems.push(`scripts/unpaged-lists.json lists ${route}, which is not an unpaged list; remove it`);
    if (typeof reason !== "string" || reason.trim().length < MIN_REASON) problems.push(`scripts/unpaged-lists.json gives no reason for ${route}`);
  }
  return problems;
}

function files(dir) {
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) return files(path);
    return /\.(ts|tsx)$/.test(name) ? [path] : [];
  });
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const root = dirname(dirname(fileURLToPath(import.meta.url)));
  const routes = serverRoutes(serverRouteSource(root));
  const clientRoot = join(root, "apps/desktop/src");
  const called = new Set();
  for (const dir of ["lib", "web", "components", "hooks"]) {
    const path = join(clientRoot, dir);
    if (!existsSync(path)) continue;
    for (const file of files(path)) for (const route of clientPaths(readFileSync(file, "utf8"))) called.add(route);
  }
  const listed = JSON.parse(readFileSync(join(root, "scripts/api-only-routes.json"), "utf8")).routes;
  const { problems, owed } = check(routes, called, listed);
  const marked = execFileSync(process.execPath, [join(root, "scripts/list-routes.mjs"), "--marked"], { cwd: root, encoding: "utf8" }).split(/\r?\n/).filter(Boolean);
  const unguarded = JSON.parse(readFileSync(join(root, "scripts/unguarded-routes.json"), "utf8")).routes;
  problems.push(...checkMarked(marked, unguarded));
  const unpaged = unpagedLists(JSON.parse(readFileSync(join(root, "docs/api/openapi.json"), "utf8")));
  problems.push(...checkLists(unpaged, JSON.parse(readFileSync(join(root, "scripts/unpaged-lists.json"), "utf8")).routes));
  if (process.argv.includes("--list")) {
    for (const route of [...routes].sort()) console.log(`${called.has(route) ? "called" : route in listed ? "listed" : "UNCOVERED"}\t${route}\t${listed[route] ?? ""}`);
  }
  if (problems.length > 0) {
    console.error(`Route coverage found ${problems.length} problem${problems.length === 1 ? "" : "s"}:`);
    for (const problem of problems) console.error(` - ${problem}`);
    process.exit(1);
  }
  const reachable = [...routes].filter((route) => called.has(route)).length;
  console.log(`Every one of the server's ${routes.size} routes is called by the client (${reachable}) or listed with a reason (${routes.size - reachable}, ${owed.length} of them owed a screen).`);
  console.log(`Every route without an authorization call (${marked.length}) is listed with why none is needed.`);
  console.log(`Every list without pages (${unpaged.length}) is listed with what keeps it short.`);
}
