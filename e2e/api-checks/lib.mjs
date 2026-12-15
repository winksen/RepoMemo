export const B = "http://127.0.0.1:3099";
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
export function check(id, title, ok, detail = "") { results.push({ id, title, ok, detail }); console.log((ok ? "PASS " : "FAIL ") + id + " " + title + (ok ? "" : "  -> " + detail)); }
export const log = (...a) => console.log(...a);
