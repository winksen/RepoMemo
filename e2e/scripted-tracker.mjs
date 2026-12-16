// A tracker for the API checks (V0.11.444): the few GitHub API answers a connector reads, fixed, as scripted-provider.mjs
// answers as a model. One repository, `acme/app`, holds one issue with one comment; `rename()` changes the issue's title and
// moves its update time on, as a tracker does when someone edits it. Connectors speak plain http to this machine only, so
// the server must run beside it. Run alone: `node e2e/scripted-tracker.mjs 4010`.
import { createServer } from "node:http";
import { pathToFileURL } from "node:url";

export function startTracker(port) {
  const state = { title: "Bookings are released after 24 hours", updated: "2026-12-01T10:00:00Z", issueReads: 0 };
  const issue = () => ({
    number: 1, title: state.title, body: "A booking not confirmed in time is released.", state: "open",
    html_url: `http://127.0.0.1:${port}/acme/app/issues/1`, user: { login: "ada" }, labels: [], comments: 1,
    created_at: "2026-12-01T09:00:00Z", updated_at: state.updated, closed_at: null,
  });
  const comment = { id: 11, body: "Confirmed with the harbour office.", user: { login: "grace" }, created_at: "2026-12-01T09:30:00Z", updated_at: "2026-12-01T09:30:00Z", html_url: `http://127.0.0.1:${port}/acme/app/issues/1#issuecomment-11` };
  const server = createServer((request, response) => {
    const send = (status, body) => { response.writeHead(status, { "content-type": "application/json" }); response.end(JSON.stringify(body)); };
    const path = request.url.split("?")[0];
    if (request.method !== "GET") return send(405, { message: "read only" });
    if (path === "/api/v3/repos/acme/app") return send(200, { full_name: "acme/app", private: false, open_issues_count: 1, default_branch: "main", has_issues: true });
    if (path === "/api/v3/repos/acme/app/issues") { state.issueReads += 1; return send(200, [issue()]); }
    if (path === "/api/v3/repos/acme/app/issues/1/comments") return send(200, [comment]);
    if (path === "/api/v3/repos/acme/app/issues/1") return send(200, issue());
    return send(404, { message: "Not Found" });
  });
  server.listen(port, "127.0.0.1");
  return {
    state,
    rename(title) { state.title = title; state.updated = new Date().toISOString().replace(/\.\d+Z$/, "Z"); },
    close: () => server.close(),
  };
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const port = Number(process.argv[2] ?? 4010);
  startTracker(port);
  console.log(`Scripted tracker on http://127.0.0.1:${port}/acme/app`);
}
