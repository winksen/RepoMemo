// A repository and its push webhook through the API (V0.11.443): a fixture repository is linked and indexed, then its
// webhook is called signed right, signed wrong, signed too long ago, replayed and for a source that does not exist. Only
// the signed, fresh call queues a sync; the wrong, stale and unknown calls answer the same 401, and a replay is accepted
// without being acted on (`"already received"`), as the API guide says.
//
//   REPOMEMO_FIXTURE_REPO  a git repository the server can read, inside its REPOMEMO_REPO_ROOTS; without it the check is skipped
import { createHmac, randomUUID } from "node:crypto";
import { api, B, check, log, ADMIN_EMAIL, PW } from "./lib.mjs";

const fixture = process.env.REPOMEMO_FIXTURE_REPO;
if (!fixture) {
  log("No fixture repository (REPOMEMO_FIXTURE_REPO): the repository and webhook checks are skipped.");
  process.exit(0);
}
const admin = (await api("POST", "/v1/auth/login", { body: { email: ADMIN_EMAIL, password: PW } })).j.access_token;
const sfx = Date.now().toString(36);
const org = (await api("POST", "/v1/organizations", { token: admin, body: { name: "Repository " + sfx } })).j.id;
const workspace = (await api("POST", "/v1/workspaces", { token: admin, body: { name: "Linked", organization_id: org } })).j.workspace.id;

let r = await api("POST", `/v1/workspaces/${workspace}/repositories`, { token: admin, body: { link: fixture, name: "Fixture " + sfx } });
const source = r.j?.repository?.id ?? r.j?.source?.id ?? r.j?.id;
check("R1", "the fixture repository links", r.s >= 200 && r.s < 300 && !!source, r.s + " " + r.t);
let indexed = 0;
for (let waited = 0; waited < 120 && source && !indexed; waited++) {
  const state = await api("GET", `/v1/repositories/${source}`, { token: admin });
  indexed = state.j?.indexed_file_count ?? state.j?.repository?.indexed_file_count ?? 0;
  if (!indexed) await new Promise((resolve) => setTimeout(resolve, 1000));
}
check("R2", "its files are indexed", indexed > 0, `indexed ${indexed}`);

r = await api("POST", `/v1/repositories/${source}/webhook`, { token: admin });
const secret = r.j?.secret;
check("R3", "a webhook secret is made and shown once", r.s === 201 && !!secret, r.s + " " + r.t);

/** A generic sender's call: `X-RepoMemo-Signature` over `<timestamp>.<body>`. */
function call(id, { key = secret, sentAt = Math.floor(Date.now() / 1000), delivery = randomUUID(), body = JSON.stringify({ ref: "refs/heads/main", nonce: randomUUID() }) } = {}) {
  const signature = createHmac("sha256", key ?? "none").update(`${sentAt}.${body}`).digest("hex");
  return fetch(`${B}/v1/webhooks/repositories/${id}`, {
    method: "POST",
    headers: { "content-type": "application/json", "x-repomemo-signature": `sha256=${signature}`, "x-repomemo-timestamp": String(sentAt), "x-repomemo-delivery": delivery },
    body,
  }).then(async (answer) => ({ s: answer.status, t: await answer.text() }));
}

const delivery = randomUUID();
const body = JSON.stringify({ ref: "refs/heads/main", nonce: randomUUID() });
const signed = await call(source, { delivery, body });
check("R4", "a signed, fresh call is accepted", signed.s === 202, signed.s + " " + signed.t);
const wrong = await call(source, { key: "not-the-secret" });
check("R5", "a wrongly signed call is refused", wrong.s === 401, wrong.s + " " + wrong.t);
const stale = await call(source, { sentAt: Math.floor(Date.now() / 1000) - 600 });
check("R6", "a call signed ten minutes ago is refused", stale.s === 401, stale.s + " " + stale.t);
const unknown = await call(randomUUID());
check("R7", "a call for a source that does not exist is refused", unknown.s === 401, unknown.s + " " + unknown.t);
check("R8", "the refusals cannot be told apart", wrong.t === stale.t && wrong.t === unknown.t, [wrong.t, stale.t, unknown.t].join(" | "));
const replay = await call(source, { delivery, body });
check("R9", "a replayed call is not acted on", replay.s === 202 && replay.t.includes("already received"), replay.s + " " + replay.t);
