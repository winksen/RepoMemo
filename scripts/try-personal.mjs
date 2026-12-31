#!/usr/bin/env node
// Tries the server a personal install holds (V0.15.21): started on a free port the way the app starts it, it must become
// ready and pass the personal edition's rules (e2e/api-checks/personal.mjs). Its data is a new folder, removed afterwards.
//
//   node scripts/try-personal.mjs /usr/bin/repomemo-server
import { spawn, spawnSync } from "node:child_process";
import { randomBytes } from "node:crypto";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as wait } from "node:timers/promises";
import { fileURLToPath } from "node:url";

const program = process.argv[2];
if (!program) throw new Error("name the server program to try");
const home = mkdtempSync(join(tmpdir(), "repomemo-personal-"));
const secret = randomBytes(32).toString("hex");
writeFileSync(join(home, "bootstrap"), secret, { mode: 0o600 });
const port = await new Promise((resolve) => {
  const probe = createServer().listen(0, "127.0.0.1", () => {
    const { port: free } = probe.address();
    probe.close(() => resolve(free));
  });
});
const url = `http://127.0.0.1:${port}`;
const server = spawn(program, ["--profile", "personal", "--bind", `127.0.0.1:${port}`, "--data", join(home, "data")], {
  cwd: home,
  env: { ...process.env, REPOMEMO_BOOTSTRAP_SECRET_FILE: join(home, "bootstrap") },
  stdio: "inherit",
});
const ended = new Promise((resolve) => server.once("exit", resolve).once("error", resolve));
let running = true;
void ended.then((why) => { running = false; console.log(`the server ended: ${why}`); });
try {
  const ready = () => fetch(`${url}/health/ready`).then((answer) => answer.ok, () => false);
  let answers = false;
  for (let second = 0; second < 60 && running && !answers; second++) {
    answers = await ready();
    if (!answers) await wait(1000);
  }
  if (!answers) throw new Error(`${program} did not become ready`);
  const rules = fileURLToPath(new URL("../e2e/api-checks/personal.mjs", import.meta.url));
  const tried = spawnSync(process.execPath, [rules], { env: { ...process.env, REPOMEMO_PERSONAL_URL: url, REPOMEMO_DEVICE_SECRET: secret }, stdio: "inherit" });
  if (tried.status !== 0) throw new Error("the personal edition's rules do not hold");
} finally {
  server.kill();
  await ended;
  rmSync(home, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
}
