#!/usr/bin/env node
// The local security scan (V0.11.114): the dependency and secret scanners of the weekly sweep
// (.github/workflows/security-sweep.yml), run on this machine. It reads files and lockfiles and asks the advisory
// databases; nothing is built or started, and no file of the repository is changed.
//
//   node scripts/security-scan.mjs            every scanner that is installed
//   node scripts/security-scan.mjs --strict   also fail when a scanner is missing
//
// Scanners: cargo-deny (required, `cargo install cargo-deny --locked`), npm audit (comes with npm), and, when they are
// on the PATH, osv-scanner (a second advisory source over both lockfiles) and gitleaks (secrets in every commit).
// The accepted findings live where CI reads them: deny.toml, .trivyignore and .gitleaksignore, each with a reason and a date.
//
// Exit code: 0 when every blocking scan passed, 1 otherwise. A report-only scan never changes it.

import { spawnSync } from "node:child_process";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const strict = process.argv.includes("--strict");
const windows = process.platform === "win32";

const has = (command) => spawnSync(windows ? "where" : "which", [command], { stdio: "ignore", shell: windows }).status === 0;

const scans = [
  {
    name: "Rust advisories, whole workspace (cargo-deny)",
    tool: "cargo-deny",
    blocking: true,
    command: ["cargo", ["deny", "check", "advisories", "sources"]],
  },
  {
    name: "npm advisories, production, high (CI's level)",
    tool: "npm",
    blocking: true,
    command: ["npm", ["audit", "--omit=dev", "--audit-level=high"]],
  },
  {
    name: "npm advisories, development tools included, moderate",
    tool: "npm",
    blocking: false,
    command: ["npm", ["audit", "--audit-level=moderate"]],
  },
  {
    name: "OSV over Cargo.lock and package-lock.json (osv-scanner)",
    tool: "osv-scanner",
    blocking: false,
    command: ["osv-scanner", ["scan", "source", "--lockfile=Cargo.lock", "--lockfile=package-lock.json"]],
  },
  {
    name: "Secrets in every commit (gitleaks)",
    tool: "gitleaks",
    blocking: true,
    command: ["gitleaks", ["git", ".", "--redact", "--no-banner", "--exit-code", "1"]],
  },
];

const results = [];
for (const scan of scans) {
  if (!has(scan.tool)) {
    results.push({ ...scan, outcome: "missing" });
    continue;
  }
  console.log(`\n=== ${scan.name}\n`);
  const [command, args] = scan.command;
  const run = spawnSync(command, args, { cwd: root, stdio: "inherit", shell: windows });
  results.push({ ...scan, outcome: run.status === 0 ? "passed" : "failed" });
}

console.log("\n=== Summary\n");
let failed = false;
for (const result of results) {
  const kind = result.blocking ? "blocking" : "reported";
  console.log(`${result.outcome.padEnd(8)} ${kind.padEnd(9)} ${result.name}`);
  if (result.blocking && result.outcome === "failed") failed = true;
  if (strict && result.outcome === "missing") failed = true;
}
const missing = results.filter((result) => result.outcome === "missing").map((result) => result.tool);
if (missing.length) console.log(`\nNot installed: ${[...new Set(missing)].join(", ")}. The weekly sweep runs them in CI.`);
process.exit(failed ? 1 : 0);
