// CAIRN through the API with the scripted model (V0.11.445): a chat answers, a request for a task makes the model call
// `propose_task`, the proposal is confirmed into a task, a second one is dismissed and makes nothing, and once the hourly AI
// budget is spent CAIRN stops at the next message and says why. The budget is restored at the end.
//
//   REPOMEMO_SCRIPTED_PROVIDER_URL  the scripted model as the server reaches it (e2e/scripted-provider.mjs), such as
//                                   http://scripted-provider:8080/v1 on CI's stack; without it the check is skipped
import { api, check, log, ADMIN_EMAIL, PW } from "./lib.mjs";

const providerUrl = process.env.REPOMEMO_SCRIPTED_PROVIDER_URL;
if (!providerUrl) {
  log("No scripted model (REPOMEMO_SCRIPTED_PROVIDER_URL): the CAIRN checks are skipped.");
  process.exit(0);
}
const admin = (await api("POST", "/v1/auth/login", { body: { email: ADMIN_EMAIL, password: PW } })).j.access_token;
const sfx = Date.now().toString(36);
const org = (await api("POST", "/v1/organizations", { token: admin, body: { name: "CAIRN " + sfx } })).j.id;
const workspace = (await api("POST", "/v1/workspaces", { token: admin, body: { name: "Harbour", organization_id: org } })).j.workspace.id;
await api("POST", `/v1/workspaces/${workspace}/artifacts/text`, { token: admin, body: { title: "Bookings", content: "A booking that is not confirmed within 24 hours is released." } });
let r = await api("POST", "/v1/cairn/connections", { token: admin, body: { kind: "openai_compatible", name: "Scripted " + sfx, base_url: providerUrl, cloud_content_acknowledged: true } });
if (r.s === 201) r = await api("POST", "/v1/cairn/models", { token: admin, body: { connection_id: r.j.id, model_id: "scripted", purpose: "text", tool_mode: "json", context_tokens: 8000 } });
const model = r.j?.id;
if (r.s === 201) r = await api("PUT", `/v1/organizations/${org}/cairn`, { token: admin, body: { enabled_model_ids: [model], default_model_id: model, agent_mode: "agent", expected_version: 0 } });
check("A1", "the organization answers with the scripted model", r.s === 200, r.s + " " + r.t);
// CAIRN answers in a workspace once an administrator approved its brief of it (V0.9.157).
const brief = `/v1/workspaces/${workspace}/cairn/brief`;
r = await api("POST", `${brief}/prepare`, { token: admin, body: {} });
for (let attempt = 0; attempt < 30 && r.j?.state === "preparing"; attempt++) {
  await new Promise((resolve) => setTimeout(resolve, 1000));
  r = await api("GET", brief, { token: admin });
}
if (r.j?.state === "ready") r = await api("POST", `${brief}/approve`, { token: admin, body: {} });
check("A1b", "CAIRN's brief is prepared and approved", r.j?.state === "approved", r.s + " " + r.t);
const ask = (message) => api("POST", `/v1/workspaces/${workspace}/agent/messages`, { token: admin, body: { message } });

r = await ask("What happens to bookings that are not confirmed?");
check("A2", "a chat is answered", r.s === 200 && !!r.j?.turn?.reply?.reply_markdown, r.s + " " + r.t);

r = await ask("Please create a task to walk the marina.");
const first = r.j?.turn;
const proposal = first?.reply?.proposals?.[0];
check("A3", "a request for a task makes the model call propose_task", r.s === 200 && !!proposal, r.s + " " + r.t);
r = await api("POST", `/v1/agent/turns/${first?.id}/changeset/confirm`, { token: admin, body: { proposal_ids: [proposal?.id] } });
check("A4", "the confirmed proposal is done", r.s >= 200 && r.s < 300, r.s + " " + r.t);
const tasks = async () => {
  const list = (await api("GET", `/v1/workspaces/${workspace}/tasks`, { token: admin })).j;
  return (Array.isArray(list) ? list : list?.tasks ?? []).filter((task) => task.title === "Walk the marina").length;
};
check("A5", "it made the task", (await tasks()) === 1, `${await tasks()} tasks`);

r = await ask("Please create a task to walk the marina.");
const second = r.j?.turn;
const refused = second?.reply?.proposals?.[0];
r = await api("POST", `/v1/agent/turns/${second?.id}/changeset/dismiss`, { token: admin, body: {} });
check("A6", "a second proposal is dismissed", !!refused && r.s >= 200 && r.s < 300, r.s + " " + r.t);
check("A7", "the dismissed proposal made nothing", (await tasks()) === 1, `${await tasks()} tasks`);

try {
  r = await api("PUT", "/v1/cairn/admin/budgets", { token: admin, body: { values: { ai_requests_per_hour: 1 } } });
  check("A8", "the hourly AI budget is set to one request", r.s === 200, r.s + " " + r.t);
  await ask("One more question.");
  r = await ask("And another.");
  const spent = r.j?.turn?.reply;
  check("A9", "with the budget spent CAIRN stops, and says why", r.s === 200 && /AI allowance is used up \(You have reached the limit of 1 AI requests per hour/.test(spent?.reply_markdown), r.s + " " + JSON.stringify(spent)?.slice(0, 300));
} finally {
  await api("PUT", "/v1/cairn/admin/budgets", { token: admin, body: { reset: ["ai_requests_per_hour"] } });
}
