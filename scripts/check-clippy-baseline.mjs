#!/usr/bin/env node
// The Rust rules of docs/CODE_QUALITY.md that the code already broke when they came (GATE-5): Clippy counts them per file, in
// production code only, and `scripts/clippy-baseline.json` holds the counts. A file may not go over its count, and a count that
// is too high is refused as well, so the list only shrinks. Rules nothing breaks are in `[workspace.lints]` instead.
// The counts are those of Windows, where they were made: Clippy reads only the code of the system it runs on, and the service
// for Windows is part of the list. CI counts there too (V0.14.257).
//
//   node scripts/check-clippy-baseline.mjs                      (npm run clippy:check)
//   node scripts/check-clippy-baseline.mjs --update-baseline    rewrite the counts after a repair
import { spawn } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { createInterface } from "node:readline";
import { fileURLToPath, pathToFileURL } from "node:url";

const LINTS = ["unwrap_used", "panic", "string_slice", "map_err_ignore", "let_underscore_must_use", "too_many_lines", "cognitive_complexity", "large_futures"];

/** What changed against the baseline, one line each; both are `{ file: { lint: count } }`. */
export function differences(now, baseline) {
  const problems = [];
  for (const file of [...new Set([...Object.keys(now), ...Object.keys(baseline)])].sort()) {
    for (const lint of LINTS) {
      const [found, allowed] = [now[file]?.[lint] ?? 0, baseline[file]?.[lint] ?? 0];
      if (found > allowed) problems.push(`${file}: ${found} × clippy::${lint}, ${allowed} allowed`);
      if (found < allowed) problems.push(`${file}: only ${found} × clippy::${lint} left of ${allowed}; run npm run clippy:check -- --update-baseline`);
    }
  }
  return problems;
}

async function count(root) {
  const flags = LINTS.flatMap((lint) => ["-W", `clippy::${lint}`]);
  const cargo = spawn("cargo", ["clippy", "--workspace", "--exclude", "repomemo-desktop", "--lib", "--bins", "--locked", "--message-format=json", "--", ...flags], { cwd: root, stdio: ["ignore", "pipe", "inherit"] });
  const closed = new Promise((resolve, reject) => cargo.on("error", reject).on("close", resolve));
  const counts = {};
  for await (const line of createInterface({ input: cargo.stdout })) {
    const message = JSON.parse(line).message;
    const lint = message?.code?.code.replace("clippy::", "");
    if (!LINTS.includes(lint)) continue;
    const file = message.spans.find((span) => span.is_primary).file_name.replaceAll("\\", "/");
    counts[file] ??= {};
    counts[file][lint] = (counts[file][lint] ?? 0) + 1;
  }
  if (await closed) throw new Error("cargo clippy failed, see above");
  return counts;
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  if (process.platform !== "win32") {
    console.error("The counts are those of Windows (see the top of this script); CI checks them there.");
    process.exit(1);
  }
  const root = join(dirname(fileURLToPath(import.meta.url)), "..");
  const path = join(root, "scripts", "clippy-baseline.json");
  const now = await count(root);
  if (process.argv.includes("--update-baseline")) {
    const sorted = Object.fromEntries(Object.keys(now).sort().map((file) => [file, now[file]]));
    writeFileSync(path, `${JSON.stringify(sorted, null, 1)}\n`);
  }
  const problems = differences(now, JSON.parse(readFileSync(path, "utf8")));
  for (const problem of problems) console.error(problem);
  if (problems.length > 0) process.exit(1);
  const total = Object.values(now).flatMap(Object.values).reduce((sum, value) => sum + value, 0);
  console.log(`Clippy: nothing over the baseline (${total} known hits left in ${Object.keys(now).length} files).`);
}
