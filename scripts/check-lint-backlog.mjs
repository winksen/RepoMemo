#!/usr/bin/env node
// What the linters are still owed may only shrink (docs/CODE_QUALITY.md, "Lint settings"). Each linter compares the code with its
// list; this compares the lists with those of another commit, rule by rule, so raising a count is refused as well (V0.14.257).
// Totals and not files, since code moves from one file to another. A rule may start with a backlog only when the linter's rules
// changed in the same change.
//
//   node scripts/check-lint-backlog.mjs [--base <git ref>]      (npm run backlog:check; the last commit when no base is given)
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const BACKLOGS = [
  { list: "scripts/clippy-baseline.json", rules: "scripts/check-clippy-baseline.mjs" },
  { list: "apps/desktop/eslint-suppressions.json", rules: "apps/desktop/eslint.config.mjs" },
];

/** `{ rule: hits }` over all files of a list, whose counts are `n` (Clippy's) or `{ count: n }` (ESLint's). */
function totals(list) {
  const sums = {};
  for (const [rule, hits] of Object.values(list).flatMap(Object.entries)) sums[rule] = (sums[rule] ?? 0) + (hits.count ?? hits);
  return sums;
}

/** The rules owed more than before, one line each. */
export function grown(before, now, rulesChanged) {
  const [was, is] = [totals(before), totals(now)];
  return Object.keys(is).sort()
    .filter((rule) => is[rule] > (was[rule] ?? 0) && !(rulesChanged && !(rule in was)))
    .map((rule) => `${rule}: ${is[rule]} hits, ${was[rule] ?? 0} before`);
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  const root = join(dirname(fileURLToPath(import.meta.url)), "..");
  const base = process.argv[process.argv.indexOf("--base") + 1 || Infinity] ?? "HEAD";
  const git = (...words) => execFileSync("git", words, { cwd: root, encoding: "utf8", maxBuffer: 64 * 1024 * 1024 });
  // `ls-tree` fails on a commit that is not there, which must not pass for one without a list.
  const at = (path) => (git("ls-tree", "--name-only", base, path).trim() ? git("show", `${base}:${path}`).replaceAll("\r\n", "\n") : null);
  const read = (path) => readFileSync(join(root, path), "utf8").replaceAll("\r\n", "\n");
  const problems = BACKLOGS.flatMap(({ list, rules }) => {
    const before = at(list);
    return before === null ? [] : grown(JSON.parse(before), JSON.parse(read(list)), at(rules) !== read(rules)).map((problem) => `${list}: ${problem}`);
  });
  for (const problem of problems) console.error(problem);
  if (problems.length > 0) process.exit(1);
  console.log(`Neither linter is owed more than at ${base}.`);
}
