// A connector through the API (V0.11.444), against the scripted tracker instead of a real one: it connects and imports the
// tracker's issue, a signed GitHub webhook call makes it sync again and pick up a renamed issue, and a call with a bad
// signature is refused with 401.
//
//   REPOMEMO_SCRIPTED_TRACKER_PORT  where to run the tracker, on this machine; the server must run here too (connectors speak
//                                   plain http only to their own machine) and allow 127.0.0.1:<port> in REPOMEMO_GIT_ALLOWED_HOSTS
// Without it the check is skipped: CI's compose stack runs the server in a container, which cannot reach the runner over http.
import { createHmac, randomUUID } from "node:crypto";
import { api, B, check, log, ADMIN_EMAIL, PW } from "./lib.mjs";
import { startTracker } from "../scripted-tracker.mjs";

const port = Number(process.env.REPOMEMO_SCRIPTED_TRACKER_PORT ?? 0);
if (!port) {
  log("No scripted tracker port (REPOMEMO_SCRIPTED_TRACKER_PORT): the connector checks are skipped.");
  process.exit(0);
}
const tracker = startTracker(port);
const wait = (milliseconds) => new Promise((resolve) => setTimeout(resolve, milliseconds));
try {
  const admin = (await api("POST", "/v1/auth/login", { body: { email: ADMIN_EMAIL, password: PW } })).j.access_token;
  const sfx = Date.now().toString(36);
  const org = (await api("POST", "/v1/organizations", { token: admin, body: { name: "Connector " + sfx } })).j.id;
  const workspace = (await api("POST", "/v1/workspaces", { token: admin, body: { name: "Tracked", organization_id: org } })).j.workspace.id;

  let r = await api("POST", `/v1/workspaces/${workspace}/connectors`, { token: admin, body: { link: `http://127.0.0.1:${port}/acme/app`, provider: "github", name: "Scripted " + sfx } });
  const source = r.j?.connector?.id ?? r.j?.source?.id ?? r.j?.id;
  check("C1", "the scripted tracker connects", r.s >= 200 && r.s < 300 && !!source, r.s + " " + r.t);

  /** Waits until a file of the workspace has this title. */
  async function imported(title) {
    for (let waited = 0; waited < 60; waited++) {
      const files = await api("GET", `/v1/workspaces/${workspace}/artifacts`, { token: admin });
      const list = Array.isArray(files.j) ? files.j : files.j?.artifacts ?? files.j?.items ?? [];
      if (list.some((file) => String(file.title).includes(title))) return true;
      await wait(1000);
    }
    return false;
  }
  check("C2", "its issue is imported as a file", await imported("Bookings are released"), "not found");

  r = await api("POST", `/v1/connectors/${source}/webhook`, { token: admin });
  const secret = r.j?.secret;
  check("C3", "a webhook secret is made", r.s === 201 && !!secret, r.s + " " + r.t);

  tracker.rename("Bookings are released after 48 hours");
  const reads = tracker.state.issueReads;
  const body = JSON.stringify({ action: "edited", issue: { number: 1 } });
  const send = (key) => fetch(`${B}/v1/webhooks/connectors/${source}`, {
    method: "POST",
    headers: { "content-type": "application/json", "x-github-event": "issues", "x-github-delivery": randomUUID(), "x-hub-signature-256": "sha256=" + createHmac("sha256", key).update(body).digest("hex") },
    body,
  }).then(async (answer) => ({ s: answer.status, t: await answer.text() }));
  const bad = await send("not-the-secret");
  check("C4", "a webhook call with a bad signature is refused", bad.s === 401, bad.s + " " + bad.t);
  const good = await send(secret);
  check("C5", "a signed webhook call is accepted", good.s === 202, good.s + " " + good.t);
  check("C6", "the sync it queued reads the tracker and picks up the renamed issue", await imported("after 48 hours"), `issue reads ${reads} -> ${tracker.state.issueReads}`);
} finally {
  tracker.close();
}
