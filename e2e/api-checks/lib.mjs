// The server and the administrator the checks use (V0.11.437): any fresh server, named by the environment.
export const B = (process.env.REPOMEMO_API_URL ?? "http://127.0.0.1:3099").replace(/\/$/, "");
export const ADMIN_EMAIL = process.env.REPOMEMO_ADMIN_EMAIL ?? "admin@test.local";
export const PW = process.env.REPOMEMO_ADMIN_PASSWORD ?? "Correct-Horse-Battery-9";
export const SETUP_CODE = process.env.REPOMEMO_SETUP_CODE ?? "SETUPCODE12345";
export async function api(method, path, { token, body, raw, headers = {} } = {}) {
  const h = { ...headers };
  if (token) h.authorization = "Bearer " + token;
  let b = raw;
  if (body !== undefined) { h["content-type"] = "application/json"; b = JSON.stringify(body); }
  const r = await fetch(B + path, { method, headers: h, body: b });
  const t = await r.text(); let j; try { j = JSON.parse(t); } catch {}
  return { s: r.status, j, t: t.slice(0, 300), h: r.headers };
}
export const results = [];
/** A failed check makes the script exit non-zero once it ends. */
export function check(id, title, ok, detail = "") { if (!ok) process.exitCode = 1; results.push({ id, title, ok, detail }); console.log((ok ? "PASS " : "FAIL ") + id + " " + title + (ok ? "" : "  -> " + detail)); }
export const log = (...a) => console.log(...a);
