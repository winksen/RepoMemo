#!/usr/bin/env node
// Writes the table of AI providers of docs/ADMIN_GUIDE.md, and the part of docs/AI_PROVIDERS.md about each (V0.13.85), from the shared list (crates/ai/providers.json), V0.13.12, so the guide and
// the product cannot disagree.
//
//   node scripts/build-provider-table.mjs           writes the table
//   node scripts/build-provider-table.mjs --check   fails when the guide is not what the list gives (docs:check, in CI)
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const START = "<!-- providers: written by scripts/build-provider-table.mjs from crates/ai/providers.json -->";
const END = "<!-- /providers -->";

const providers = JSON.parse(readFileSync(join(root, "crates/ai/providers.json"), "utf8"));
const yes = (value) => (value ? "Yes" : "No");
const table = [
  "| Provider | Runs | Key | Tools | Pictures | Embedding models | Its terms |",
  "|---|---|---|---|---|---|---|",
  ...providers.map((provider) => `| [${provider.name}](${provider.docs}) | ${provider.place === "local" ? "On your side" : "In its cloud"} | ${provider.key_page ? `[Make one](${provider.key_page})` : "None"} | ${yes(provider.tools)} | ${yes(provider.pictures)} | ${yes(provider.embeddings)} | ${provider.terms ? `[Read ${provider.terms.read}](${provider.terms.url})` : provider.place === "local" ? "Yours" : "Not read"} |`),
].join("\n");

const list = (words) => words.filter(Boolean).join(", ") || "text only";
const part = (provider) => {
  const cloud = provider.place === "cloud";
  return [
    `### ${provider.name}`,
    "",
    cloud
      ? `- **Key:** [make one here](${provider.key_page}). ${provider.key_help ?? ""}${provider.key_starts ? ` It starts with ${provider.key_starts.map((start) => `\`${start}\``).join(" or ")}.` : ""}`
      : `- **Key:** none, unless you put one in front of it. Its operator adds \`${new URL(provider.base_url).host}\`, or the host it really runs on, to \`REPOMEMO_AI_ALLOWED_HOSTS\`.`,
    `- **Connect:** choose **${provider.name}**. Address: \`${provider.base_url}\`.`,
    `- **Models for:** ${list([provider.id !== "voyage" && provider.id !== "jina" ? "answers" : "", provider.tools && "tools", provider.pictures && "pictures", provider.embeddings && "search vectors"])}. Its [documentation](${provider.docs}) names the current ones.`,
    cloud
      ? `- **What leaves:** ${provider.terms ? `${provider.terms.says} [Its terms](${provider.terms.url}), read on ${provider.terms.read}.` : "RepoMemo has not read its terms; read them before you confirm."}${provider.caution ? ` ${provider.caution}` : ""}`
      : "- **What leaves:** nothing, while it runs on your network.",
  ].join("\n").replace(/ +$/gm, "");
};

for (const [name, content] of [["docs/ADMIN_GUIDE.md", table], ["docs/AI_PROVIDERS.md", providers.map(part).join("\n\n")]]) {
  const file = join(root, name);
  const text = readFileSync(file, "utf8");
  const nl = text.includes("\r\n") ? "\r\n" : "\n";
  const [before, rest] = text.split(START);
  const after = rest?.split(END)[1];
  if (after === undefined) throw new Error(`${name} has lost the marks of the providers`);
  const written = `${before}${START}\n${content}\n${END}`.replace(/\r?\n/g, nl) + after;
  if (written === text) continue;
  if (process.argv.includes("--check")) {
    console.error(`What ${name} says of the providers is out of date; run node scripts/build-provider-table.mjs`);
    process.exit(1);
  }
  writeFileSync(file, written);
}
console.log(`${providers.length} providers`);
