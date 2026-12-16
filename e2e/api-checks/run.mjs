// Runs the API checks in order against one server (V0.11.437): `npm run api:checks`.
//
//   REPOMEMO_API_URL         the server, http://127.0.0.1:3099 by default
//   REPOMEMO_ADMIN_EMAIL     its first administrator, admin@test.local by default
//   REPOMEMO_ADMIN_PASSWORD  that administrator's password
//   REPOMEMO_SETUP_CODE      when set, the server is fresh and is set up first with this code
//
// Each script prints what it sent and what it found; the run exits non-zero when any of them found a failure. The checks
// create organizations, people and tokens, so use a server made for them. The JSON and Markdown reports land in the
// current folder.
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const scripts = ["sweep", "matrix", "matrix2", "matrix-projects", "token-scopes", "two-step", "backup", "mail", "repository-webhook", "connector", "cairn", "personal", "suite", "suite2", "suite3", "suite4"];
if (process.env.REPOMEMO_SETUP_CODE) scripts.unshift("bootstrap-admin");
const failed = [];
for (const name of scripts) {
  console.log(`\n== ${name}`);
  const run = spawnSync(process.execPath, [fileURLToPath(new URL(`./${name}.mjs`, import.meta.url))], { stdio: "inherit" });
  if (run.status !== 0) failed.push(name);
  // Nothing else can run on a server that could not be set up.
  if (name === "bootstrap-admin" && run.status !== 0) break;
}
console.log(failed.length ? `\nAPI checks failed: ${failed.join(", ")}` : "\nAPI checks passed.");
process.exit(failed.length ? 1 : 0);
