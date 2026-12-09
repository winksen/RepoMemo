#!/usr/bin/env node
// Counts what ties each module of the storage crate to SQLite (V0.11.163), so the PostgreSQL port can be planned and tracked.
// It reads text, it is not a parser: SQL built with `format!` and constructs split over lines can be missed.
//
//   node scripts/sql-dialect-scan.mjs                 (npm run sql:scan)   prints the table
//   node scripts/sql-dialect-scan.mjs --markdown      the tables of mindmap/technical/postgres-port.md
//   node scripts/sql-dialect-scan.mjs --dir <folder>  scan another folder (the tests do)
import { readdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");

/** The constructs counted, each with the pattern that finds it. */
export const CONSTRUCTS = [
  ["queries", /\bsqlx::query(?:_as|_scalar)?\b/g],
  ["numbered ?N", /\?\d+/g],
  ["json_extract", /\bjson_extract\s*\(/g],
  ["json_each", /\bjson_each\s*\(/g],
  ["COLLATE NOCASE", /COLLATE\s+NOCASE/gi],
  ["INSERT OR IGNORE", /INSERT\s+OR\s+IGNORE/gi],
  ["INSERT OR REPLACE", /INSERT\s+OR\s+REPLACE/gi],
  ["ON CONFLICT", /ON\s+CONFLICT/gi],
  ["rowid", /\browid\b|last_insert_rowid/gi],
  ["FTS5", /\bMATCH\b|\bbm25\s*\(|\bsnippet\s*\(|\bfts5\b/gi],
  ["PRAGMA", /\bPRAGMA\b/g],
  ["VACUUM INTO", /VACUUM\s+INTO/gi],
  ["QueryBuilder<Sqlite>", /QueryBuilder<\s*(?:'_\s*,\s*)?Sqlite/g],
  ["SqliteRow", /\bSqliteRow\b/g],
  [".begin()", /\.begin\(\)/g],
  ["flag != 0", /(?:get|try_get)::<\s*i64[^>]*>\(\s*"[^"]+"\s*\)\s*!=\s*0|\b(?:row|r)\.\w+\s*!=\s*0\b/g],
  ["= 1 or = 0", /=\s*[01]\b(?!\d)(?=[^\w.]|$)/g],
];

/** The flag decodes of one file: `.get::<bool>`, a `bool` inside a `query_as` tuple, and an `INTEGER` column read as `get::<i64>("x") != 0`. */
export function boolDecodes(text) {
  const found = [];
  const lines = text.split("\n");
  lines.forEach((line, index) => {
    const code = line.trim();
    if (code.startsWith("//") || /^\s*pub(\(crate\))? (async )?fn /.test(line)) return;
    const typed = /:\s*bool\s*=\s*[^;]*\.(?:get|try_get)\b/.test(line) || /(?:get|try_get)::<\s*(?:Option<\s*)?bool/.test(line);
    const tuple = /query_as(?:::<[^>]*>)?\s*(?:::<[^>]*>)?/.test(line) && /\(\s*[^)]*\bbool\b[^)]*\)/.test(line) && !/fn /.test(line);
    const annotated = /:\s*(?:Vec<|Option<)?\([^)]*\bbool\b[^)]*\)>?\s*=/.test(line);
    const flag = /(?:get|try_get)::<\s*i64[^>]*>\(\s*"([^"]+)"\s*\)(?:\.unwrap_or\([^)]*\))?\s*!=\s*0/.test(line);
    const field = /\b(?:row|r)\.(\w+)\s*!=\s*0\b/.exec(line);
    if (typed || tuple || annotated || flag || field) {
      const column = line.match(/(?:get|try_get)(?:::<[^>]*>)?\(\s*"([^"]+)"/)?.[1] ?? field?.[1] ?? null;
      found.push({ line: index + 1, column, text: code.slice(0, 100) });
    }
  });
  return found;
}

export function scanText(text) {
  const counts = {};
  for (const [name, pattern] of CONSTRUCTS) counts[name] = (text.match(pattern) ?? []).length;
  return { counts, bools: boolDecodes(text), lines: text.split("\n").length };
}

export function scanDirectory(directory) {
  return readdirSync(directory).filter((name) => name.endsWith(".rs")).sort().map((name) => ({ name, ...scanText(readFileSync(join(directory, name), "utf8")) }));
}

export function toMarkdown(modules) {
  const used = CONSTRUCTS.map(([name]) => name).filter((name) => modules.some((module) => module.counts[name] > 0));
  const rows = modules.filter((module) => used.some((name) => module.counts[name] > 0 && name !== "queries") || module.counts.queries > 0);
  const lines = [`| Module | Lines | ${used.join(" | ")} |`, `|---|---:|${used.map(() => "---:").join("|")}|`];
  for (const module of rows) lines.push(`| \`${module.name}\` | ${module.lines} | ${used.map((name) => module.counts[name] || "").join(" | ")} |`);
  const total = (name) => modules.reduce((sum, module) => sum + module.counts[name], 0);
  lines.push(`| **Total** | ${modules.reduce((sum, module) => sum + module.lines, 0)} | ${used.map((name) => `**${total(name)}**`).join(" | ")} |`);
  const bools = modules.flatMap((module) => module.bools.map((entry) => ({ file: module.name, ...entry })));
  const list = bools.length ? bools.map((entry) => `- \`${entry.file}:${entry.line}\` ${entry.column ? `\`${entry.column}\`` : "(tuple column)"}`) : ["- none found"];
  return `${lines.join("\n")}\n\n### Columns read as booleans (${bools.length})\n\n${list.join("\n")}\n`;
}

function main() {
  const args = process.argv.slice(2);
  const directory = args.includes("--dir") ? args[args.indexOf("--dir") + 1] : join(root, "crates", "storage", "src");
  const modules = scanDirectory(directory);
  if (args.includes("--markdown")) { console.log(toMarkdown(modules)); return; }
  for (const module of modules) {
    const parts = CONSTRUCTS.map(([name]) => [name, module.counts[name]]).filter(([, count]) => count > 0).map(([name, count]) => `${name} ${count}`);
    console.log(`${module.name.padEnd(34)} ${String(module.lines).padStart(5)} lines  ${parts.join(", ")}`);
  }
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) main();
