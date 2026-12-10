#!/usr/bin/env node
// The notices of the code RepoMemo ships that others wrote (V0.11.265): every Rust crate linked into the server or the desktop
// app, and every npm package of the web client, with its licence and the licence's text.
//
//   node scripts/third-party-notices.mjs --out THIRD_PARTY_NOTICES.md     write the file (each release build does)
//   node scripts/third-party-notices.mjs --check                          only check the licences (CI)
//
// A licence that is not on the list of deny.toml, or a component with none, fails. Adding one to that list is a decision for the
// maintainer. It reads `cargo metadata` and node_modules (run `npm ci` first) and builds nothing.

import { spawnSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
/** The programs that are shipped; what only builds or tests them is not. */
const SHIPPED = ["repomemo-server", "repomemo-desktop"];
const LICENCE_FILE = /^(licen[cs]e|copying|notice|unlicense|copyright)([-._].*)?$/i;
/** The fonts the web client carries are under the SIL Open Font License, which lets a font be bundled with software. It is not
 *  on the general list, so each font is named here; a new one fails until someone adds it. */
export const FONTS = new Map([
  ["@fontsource-variable/plus-jakarta-sans", "OFL-1.1"],
  ["@fontsource/fjalla-one", "OFL-1.1"],
  ["@fontsource/jetbrains-mono", "OFL-1.1"],
]);

/** Whether this component may be shipped. */
export function mayShip(item, allowed) {
  return isAllowed(item.licence, allowed) || (item.kind === "npm" && FONTS.get(item.name) === item.licence);
}

/** The licences deny.toml allows: one list for what may be linked and what may be shipped. */
export function allowedLicences(denyToml) {
  const section = denyToml.split(/^\[licenses\]\s*$/m)[1] ?? "";
  const list = /^allow\s*=\s*\[([^\]]*)\]/m.exec(section)?.[1] ?? "";
  return new Set([...list.matchAll(/"([^"]+)"/g)].map((match) => match[1]));
}

/** Whether an SPDX expression can be met with the allowed licences: one side of an OR, both sides of an AND. */
export function isAllowed(expression, allowed) {
  // Old manifests write `MIT/Apache-2.0` for a choice.
  const tokens = String(expression ?? "").replace(/\//g, " OR ").match(/\(|\)|[^\s()]+/g) ?? [];
  let at = 0;
  const either = () => {
    let met = both();
    while (tokens[at] === "OR") {
      at += 1;
      const other = both();
      met = met || other;
    }
    return met;
  };
  const both = () => {
    let met = one();
    while (tokens[at] === "AND") {
      at += 1;
      const other = one();
      met = other && met;
    }
    return met;
  };
  const one = () => {
    const token = tokens[at++];
    if (token === "(") {
      const met = either();
      at += 1;
      return met;
    }
    if (tokens[at] === "WITH") {
      const exception = tokens[at + 1];
      at += 2;
      // An exception only gives more permission than the licence alone.
      return allowed.has(token) || allowed.has(`${token} WITH ${exception}`);
    }
    return allowed.has(token);
  };
  return tokens.length > 0 && either() && at === tokens.length;
}

function licenceTexts(folder) {
  if (!existsSync(folder)) return [];
  return readdirSync(folder)
    .filter((name) => LICENCE_FILE.test(name) && statSync(join(folder, name)).isFile())
    .sort()
    .map((name) => readFileSync(join(folder, name), "utf8").replace(/\r\n/g, "\n").trim())
    .filter(Boolean);
}

/** The crates linked into the shipped programs: their ordinary dependencies, all the way down. */
export function linkedCrates(metadata) {
  const packages = new Map(metadata.packages.map((item) => [item.id, item]));
  const nodes = new Map(metadata.resolve.nodes.map((node) => [node.id, node]));
  const own = new Set(metadata.workspace_members);
  const seen = new Set();
  const waiting = metadata.packages.filter((item) => own.has(item.id) && SHIPPED.includes(item.name)).map((item) => item.id);
  while (waiting.length) {
    const id = waiting.pop();
    if (seen.has(id)) continue;
    seen.add(id);
    for (const dependency of nodes.get(id)?.deps ?? []) {
      if (dependency.dep_kinds.some((kind) => kind.kind === null)) waiting.push(dependency.pkg);
    }
  }
  return [...seen].filter((id) => !own.has(id)).map((id) => packages.get(id));
}

function crates() {
  const run = spawnSync("cargo", ["metadata", "--format-version", "1", "--locked"], { cwd: root, encoding: "utf8", maxBuffer: 256 * 1024 * 1024 });
  if (run.status !== 0) throw new Error(`cargo metadata failed: ${run.stderr || run.error?.message}`);
  return linkedCrates(JSON.parse(run.stdout)).map((item) => ({
    kind: "Rust",
    name: item.name,
    version: item.version,
    licence: item.license ?? "",
    texts: licenceTexts(dirname(item.manifest_path)),
  }));
}

/** The npm packages that end up in the web client: everything the lock file does not mark as for development only. */
export function productionPackages(lock) {
  return Object.entries(lock.packages)
    .filter(([path, entry]) => path.includes("node_modules/") && !entry.dev && !entry.devOptional && !entry.link)
    .map(([path, entry]) => ({ path, name: path.slice(path.lastIndexOf("node_modules/") + "node_modules/".length), version: entry.version, licence: entry.license, optional: Boolean(entry.optional) }));
}

function packages() {
  const lock = JSON.parse(readFileSync(join(root, "package-lock.json"), "utf8"));
  return productionPackages(lock).map((item) => {
    const folder = join(root, item.path);
    const manifest = existsSync(join(folder, "package.json")) ? JSON.parse(readFileSync(join(folder, "package.json"), "utf8")) : null;
    // A package for another system is not installed here; nothing of it is shipped from this build.
    if (!manifest && !item.optional) throw new Error(`${item.name} is not installed; run npm ci first`);
    const licence = item.licence ?? (typeof manifest?.license === "string" ? manifest.license : "");
    return { kind: "npm", name: item.name, version: item.version, licence, texts: manifest ? licenceTexts(folder) : [] };
  });
}

/** The file: what is used, then each licence text once with what it covers. */
export function render(components) {
  const sorted = [...components].sort((a, b) => a.kind.localeCompare(b.kind) || a.name.localeCompare(b.name) || a.version.localeCompare(b.version));
  const texts = new Map();
  for (const item of sorted) {
    for (const text of item.texts) {
      if (!texts.has(text)) texts.set(text, []);
      texts.get(text).push(`${item.name} ${item.version}`);
    }
  }
  const rows = sorted.map((item) => `| ${item.name} | ${item.version} | ${item.kind} | ${item.licence} |`).join("\n");
  const blocks = [...texts].map(([text, used]) => `### ${used.join(", ")}\n\n~~~~text\n${text}\n~~~~`).join("\n\n");
  return `# Third-party notices

RepoMemo includes the work of others. Each component below is used under the licence named beside it.

| Component | Version | From | Licence |
|---|---|---|---|
${rows}

## Licence texts

${blocks}
`;
}

function arg(name) {
  const at = process.argv.indexOf(`--${name}`);
  return at > 0 && process.argv[at + 1] ? process.argv[at + 1] : undefined;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  try {
    const allowed = allowedLicences(readFileSync(join(root, "deny.toml"), "utf8"));
    const components = [...crates(), ...packages()];
    const refused = components.filter((item) => !mayShip(item, allowed));
    if (refused.length) {
      for (const item of refused) console.error(`  ${item.kind} ${item.name} ${item.version}: ${item.licence || "no licence named"}`);
      throw new Error(`${refused.length} component(s) have a licence that is not on the list in deny.toml; ask the maintainer before adding one`);
    }
    const out = arg("out");
    if (out) writeFileSync(out, render(components));
    else if (!process.argv.includes("--check")) throw new Error("give --out FILE to write the notices, or --check to check the licences");
    console.log(`third-party notices: ${components.length} components, every licence allowed${out ? `, written to ${out}` : ""}`);
  } catch (error) {
    console.error(`third-party-notices: ${error.message}`);
    process.exit(1);
  }
}
