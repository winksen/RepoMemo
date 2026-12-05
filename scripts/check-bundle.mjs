#!/usr/bin/env node
// The first load of the web client has a budget (V0.11.48): the gzip size of the JavaScript and CSS the first page asks for,
// read from the build's manifest. The check fails when it passes the recorded budget by more than 5%. A growth that is meant
// is recorded in the same commit: `node scripts/check-bundle.mjs --record` after a build writes the new figure.
//
// Run after `npm run build`. Without a recorded budget it prints what it measured and passes.
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { gzipSync } from "node:zlib";

export const ALLOWANCE = 0.05;

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const dist = join(root, "apps/desktop/dist");
const budgetFile = join(root, "scripts/bundle-budget.json");

/** The built files the first page loads: each entry, everything it imports statically, and their stylesheets.
 *  What is only imported on demand (`dynamicImports`) is not part of the first load. */
export function firstLoadFiles(manifest) {
  const files = new Set();
  const seen = new Set();
  const visit = (key) => {
    if (seen.has(key)) return;
    seen.add(key);
    const chunk = manifest[key];
    if (!chunk) throw new Error(`The manifest names ${key} and does not describe it.`);
    files.add(chunk.file);
    for (const css of chunk.css ?? []) files.add(css);
    for (const imported of chunk.imports ?? []) visit(imported);
  };
  const entries = Object.keys(manifest).filter((key) => manifest[key].isEntry);
  if (entries.length === 0) throw new Error("The manifest has no entry.");
  entries.forEach(visit);
  return [...files].filter((file) => /\.(js|css)$/.test(file)).sort();
}

/** What to say about a size against the recorded budget (`null` when none is recorded yet). */
export function judge(size, budget) {
  if (budget === null || budget === undefined) {
    return { ok: true, message: `First load: ${size} bytes gzip. No budget is recorded yet; record it with --record.` };
  }
  const limit = Math.floor(budget * (1 + ALLOWANCE));
  const ok = size <= limit;
  return {
    ok,
    message: ok
      ? `First load: ${size} bytes gzip, within the budget of ${budget} (limit ${limit}).`
      : `First load: ${size} bytes gzip passes the limit of ${limit} (budget ${budget} plus 5%). Load less up front, or record the growth with --record in the same commit.`,
  };
}

function main() {
  const manifestFile = join(dist, ".vite/manifest.json");
  if (!existsSync(manifestFile)) {
    console.error("No build manifest. Build the web client first (npm run build).");
    process.exit(1);
  }
  const files = firstLoadFiles(JSON.parse(readFileSync(manifestFile, "utf8")));
  const size = files.reduce((total, file) => total + gzipSync(readFileSync(join(dist, file))).length, 0);
  const recorded = JSON.parse(readFileSync(budgetFile, "utf8"));
  if (process.argv.includes("--record")) {
    writeFileSync(budgetFile, `${JSON.stringify({ ...recorded, first_load_gzip_bytes: size }, null, 2)}\n`);
    console.log(`Recorded ${size} bytes gzip as the first-load budget.`);
    return;
  }
  const result = judge(size, recorded.first_load_gzip_bytes);
  console.log(result.message);
  if (!result.ok) process.exit(1);
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) main();
