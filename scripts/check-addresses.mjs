#!/usr/bin/env node
// Every release address written in the repository names the publisher of release-addresses.json: an installed app keeps the
// feed it was built with, so a wrong owner cannot be repaired afterwards.
//
//   node scripts/check-addresses.mjs          (npm run addresses:check; CI runs it)

import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const ADDRESS = /(?:github\.com\/(?:repos\/)?([\w.-]+\/repomemo)|ghcr\.io\/([\w.-]+)\/repomemo)(?!\w)/gi;
// A registry written without an image after it: a compose default, or an owner named after the product.
const REGISTRY_DEFAULT = /(?::-ghcr\.io\/([\w.-]+)(?=\})|ghcr\.io\/(repomemo)(?![\w\/-]))/gi;

/** The addresses in `text` that do not belong to `expected`, as `line: address`. */
export function wrongAddresses(text, expected) {
  const owner = expected.registry.split("/")[1];
  return text.split("\n").flatMap((line, index) => {
    const wrong = [
      ...[...line.matchAll(ADDRESS)].filter(([, repository, registry]) => (repository ? repository !== expected.repository : registry !== owner)),
      ...[...line.matchAll(REGISTRY_DEFAULT)].filter(([, fallback, bare]) => (fallback ?? bare) !== owner),
    ];
    return wrong.map(([address]) => `${index + 1}: ${address}`);
  });
}

// History, plans and made-up addresses of tests are not followed by anyone.
const SKIPPED = /^(CHANGELOG\.md|mindmap\/|.*\.test\.mjs$|scripts\/check-addresses)/;

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  const expected = JSON.parse(readFileSync("release-addresses.json", "utf8"));
  const files = execFileSync("git", ["grep", "-lIiE", "github\\.com|ghcr\\.io"], { encoding: "utf8" }).split("\n");
  const problems = files
    .filter((file) => file && !SKIPPED.test(file))
    .flatMap((file) => wrongAddresses(readFileSync(file, "utf8"), expected).map((found) => `${file}:${found}`));
  if (problems.length > 0) {
    console.error(`Addresses that are not the publisher's (release-addresses.json):\n  ${problems.join("\n  ")}`);
    process.exit(1);
  }
  console.log(`Every release address is ${expected.repository}'s.`);
}
