#!/usr/bin/env node
// Writes the table of AI providers of docs/ADMIN_GUIDE.md from the shared list (crates/ai/providers.json), V0.13.12, so the guide and
// the product cannot disagree.
//
//   node scripts/build-provider-table.mjs           writes the table
//   node scripts/build-provider-table.mjs --check   fails when the guide is not what the list gives (docs:check, in CI)
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const guide = join(root, "docs/ADMIN_GUIDE.md");
const START = "<!-- providers: written by scripts/build-provider-table.mjs from crates/ai/providers.json -->";
const END = "<!-- /providers -->";

const providers = JSON.parse(readFileSync(join(root, "crates/ai/providers.json"), "utf8"));
const yes = (value) => (value ? "Yes" : "No");
const table = [
  "| Provider | Runs | Key | Tools | Pictures | Embedding models | Its terms |",
  "|---|---|---|---|---|---|---|",
  ...providers.map((provider) => `| [${provider.name}](${provider.docs}) | ${provider.place === "local" ? "On your side" : "In its cloud"} | ${provider.key_page ? `[Make one](${provider.key_page})` : "None"} | ${yes(provider.tools)} | ${yes(provider.pictures)} | ${yes(provider.embeddings)} | ${provider.terms ? `[Read ${provider.terms.read}](${provider.terms.url})` : provider.place === "local" ? "Yours" : "Not read"} |`),
].join("\n");

const text = readFileSync(guide, "utf8");
const nl = text.includes("\r\n") ? "\r\n" : "\n";
const [before, rest] = text.split(START);
const after = rest?.split(END)[1];
if (after === undefined) throw new Error("docs/ADMIN_GUIDE.md has lost the marks of the provider table");
const written = `${before}${START}\n${table}\n${END}`.replace(/\r?\n/g, nl) + after;
if (written !== text && process.argv.includes("--check")) {
  console.error("The provider table of docs/ADMIN_GUIDE.md is out of date; run node scripts/build-provider-table.mjs");
  process.exit(1);
}
if (written !== text) writeFileSync(guide, written);
console.log(`${providers.length} providers`);
