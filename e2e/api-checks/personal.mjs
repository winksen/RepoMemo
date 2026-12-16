// The personal edition's rules on a running server (V0.11.446), which the last sweep only read: the device sign-in is
// refused from a web page's Origin, takes ten tries a minute, asks for the password once the lock is on; registration and
// the setup pages are closed; and the server answers on loopback only.
//
//   REPOMEMO_PERSONAL_URL    a personal-profile server (REPOMEMO_PROFILE=personal), such as http://127.0.0.1:3199
//   REPOMEMO_DEVICE_SECRET   the secret of the bootstrap file it started with
// Without them the check is skipped. It turns the lock on, which nothing turns off: use a server made for it.
import os from "node:os";
import { check, log } from "./lib.mjs";

const base = process.env.REPOMEMO_PERSONAL_URL?.replace(/\/$/, "");
const secret = process.env.REPOMEMO_DEVICE_SECRET;
if (!base || !secret) {
  log("No personal server (REPOMEMO_PERSONAL_URL and REPOMEMO_DEVICE_SECRET): the personal edition checks are skipped.");
  process.exit(0);
}
const call = async (method, path, { body, token, origin } = {}) => {
  const headers = { "content-type": "application/json" };
  if (token) headers.authorization = "Bearer " + token;
  if (origin) headers.origin = origin;
  const answer = await fetch(base + path, { method, headers, body: body === undefined ? undefined : JSON.stringify(body) });
  const text = await answer.text(); let json; try { json = JSON.parse(text); } catch {}
  return { s: answer.status, j: json, t: text.slice(0, 200) };
};
const signIn = (extra = {}, origin) => call("POST", "/v1/local/session", { body: { device_secret: secret, ...extra }, origin });

let r = await signIn({}, "https://evil.example");
check("P1", "a device sign-in from a web page's Origin is refused", r.s === 403, r.s + " " + r.t);
r = await signIn({}, "http://tauri.localhost");
check("P2", "the app's own page signs in", r.s === 200 && !!r.j?.access_token, r.s + " " + r.t);
const token = r.j?.access_token;

r = await call("POST", "/v1/auth/register", { body: { email: "someone@test.local", display_name: "Someone", password: "Correct-Horse-Battery-9" } });
check("P3", "registration is closed", r.s === 403 || r.s === 404, r.s + " " + r.t);
r = await call("POST", "/v1/setup/admin", { body: { code: "anything", email: "a@test.local", display_name: "A", password: "Correct-Horse-Battery-9" } });
check("P4", "the setup pages are closed", r.s >= 400 && r.s < 500, r.s + " " + r.t);

const password = "A-lock-password-for-the-checks-1";
r = await call("PUT", "/v1/local/lock", { token, body: { password } });
check("P5", "the lock is turned on", r.s === 200 && r.j?.enabled === true, r.s + " " + r.t);
r = await signIn();
check("P6", "with the lock on, the device secret alone is refused", r.s === 403, r.s + " " + r.t);
r = await signIn({ password });
check("P7", "with the lock on, the secret and the password sign in", r.s === 200, r.s + " " + r.t);

// Ten tries a minute, right or wrong: three were spent above (the refused Origin is turned away before it counts).
const statuses = [];
for (let attempt = 0; attempt < 9; attempt++) statuses.push((await call("POST", "/v1/local/session", { body: { device_secret: "wrong-" + attempt } })).s);
check("P8", "wrong secrets are refused and the eleventh try in a minute waits", statuses.slice(0, 7).every((status) => status === 401) && statuses.slice(7).every((status) => status === 429), statuses.join(","));

// Loopback only: the same port on this machine's network address answers nothing.
const port = new URL(base).port;
const outside = Object.values(os.networkInterfaces()).flat().find((address) => address && address.family === "IPv4" && !address.internal)?.address;
if (outside) {
  const reached = await fetch(`http://${outside}:${port}/health/ready`, { signal: AbortSignal.timeout(3000) }).then(() => true, () => false);
  check("P9", "the server does not answer on " + outside, !reached, "it answered");
} else {
  log("No network address besides loopback: the loopback-only check is not tried.");
}
