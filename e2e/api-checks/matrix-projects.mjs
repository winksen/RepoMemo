// The permission matrix for project work (V0.11.439): projects, milestones, recurring tasks, task views, labels, workflow
// states and outbound webhooks, by workspace role and by token scope. The rules it expects, from the handlers:
//   - reading needs the workspace (owner, admin, member, viewer); writing needs a writer (owner, admin, member);
//   - a view changes no task, so a viewer keeps views of their own;
//   - deleting or merging a label and changing workflow states need a workspace admin (owner, admin);
//   - outbound webhooks need a workspace admin, and of tokens only an `admin` one (ManagingSubject);
//   - a read token only reads; a write token writes but manages nothing; an admin token does what its owner may.
// The tokens belong to the workspace's owner. Writes `matrix-projects.json` and `matrix-projects.md`; exits non-zero on a
// mismatch or a 5xx.
import { api, log, ADMIN_EMAIL, PW } from "./lib.mjs";
import fs from "node:fs";

const sfx = Date.now().toString(36);
const SYS = (await api("POST", "/v1/auth/login", { body: { email: ADMIN_EMAIL, password: PW } })).j.access_token;
const org = (await api("POST", "/v1/organizations", { token: SYS, body: { name: "Projects " + sfx } })).j.id;
const other = (await api("POST", "/v1/organizations", { token: SYS, body: { name: "Elsewhere " + sfx } })).j.id;
async function person(tag, orgId, role) {
  const email = `${tag}-${sfx}@test.local`;
  const invitation = await api("POST", `/v1/organizations/${orgId}/invitations`, { token: SYS, body: { email, role } });
  if (!invitation.j?.token) { log("invite fail", tag, invitation.s, invitation.t); process.exit(1); }
  const made = await api("POST", "/v1/auth/register", { body: { email, display_name: tag, password: PW, invitation_token: invitation.j.token } });
  await api("POST", "/v1/invitations/accept", { token: made.j.access_token, body: { token: invitation.j.token } });
  return { t: made.j.access_token, id: made.j.user.id, email };
}
const P = { OWN: await person("own", org, "admin") };
// Whoever owns the organization owns its workspaces, and only a workspace's owner makes an administrator.
await api("POST", `/v1/organizations/${org}/transfer-ownership`, { token: SYS, body: { user_id: P.OWN.id } });
const W = (await api("POST", "/v1/workspaces", { token: P.OWN.t, body: { name: "Project work", organization_id: org } })).j.workspace.id;
P.ADM = await person("adm", org, "member");
P.MEM = await person("mem", org, "member");
P.VIEW = await person("view", org, "member");
P.OUT = await person("out", other, "member");
for (const [who, role] of [["ADM", "admin"], ["MEM", "member"], ["VIEW", "viewer"]]) {
  await api("PUT", `/v1/workspaces/${W}/members`, { token: P.OWN.t, body: { email: P[who].email, role } });
}
const token = async (scope) => (await api("POST", "/v1/profile/tokens", { token: P.OWN.t, body: { name: scope, scope, expires_in_days: 7, current_password: PW } })).j.secret;
P.READ = { t: await token("read") };
P.WRITE = { t: await token("write") };
P.ADMIN = { t: await token("admin") };
P.ANON = { t: undefined };

// What the rows act on, made by the owner. Rows that remove something make their own target.
const own = (method, path, body) => api(method, path, { token: P.OWN.t, body });
const project = (await own("POST", `/v1/workspaces/${W}/projects`, { name: "Target project" })).j.id;
const milestone = (await own("POST", `/v1/projects/${project}/milestones`, { name: "Target milestone", completion_rule: "manual" })).j.id;
const recurring = (await own("POST", `/v1/workspaces/${W}/recurring-tasks`, { title: "Target routine", priority: "low", schedule: { kind: "daily", interval: 1, start_date: new Date().toISOString().slice(0, 10) } })).j?.id;
const view = (await own("POST", `/v1/workspaces/${W}/task-views`, { name: "Target view", query: {} })).j?.id;
const label = (await own("POST", `/v1/workspaces/${W}/task-labels`, { name: "target" })).j.id;
const newLabel = async () => (await own("POST", `/v1/workspaces/${W}/task-labels`, { name: "l" + Math.random().toString(36).slice(2, 8) })).j.id;
const newState = async () => (await own("POST", `/v1/workspaces/${W}/workflow/states`, { name: "s" + Math.random().toString(36).slice(2, 8), category: "in_progress" })).j?.id;
const state = await newState();
const endpoint = (await own("POST", `/v1/workspaces/${W}/outbound-endpoints`, { name: "Target hook", url: "https://hooks.example.com/in", events: ["ping"] })).j?.endpoint?.id;
const name = () => "n " + Math.random().toString(36).slice(2, 8);

const ALL = ["OWN", "ADM", "MEM", "VIEW", "OUT", "READ", "WRITE", "ADMIN", "ANON"];
const reads = ["OWN", "ADM", "MEM", "VIEW", "READ", "WRITE", "ADMIN"];
const writes = ["OWN", "ADM", "MEM", "WRITE", "ADMIN"];
const admins = ["OWN", "ADM", "WRITE", "ADMIN"];
const manages = ["OWN", "ADM", "ADMIN"];
const rows = [
  ["Projects", "list projects", reads, (t) => api("GET", `/v1/workspaces/${W}/projects`, { token: t })],
  ["Projects", "open a project", reads, (t) => api("GET", `/v1/projects/${project}`, { token: t })],
  ["Projects", "create a project", writes, (t) => api("POST", `/v1/workspaces/${W}/projects`, { token: t, body: { name: name() } })],
  ["Projects", "edit a project", writes, (t) => api("PUT", `/v1/projects/${project}`, { token: t, body: { name: "Target project" } })],
  ["Milestones", "list milestones", reads, (t) => api("GET", `/v1/projects/${project}/milestones`, { token: t })],
  ["Milestones", "create a milestone", writes, (t) => api("POST", `/v1/projects/${project}/milestones`, { token: t, body: { name: name() } })],
  ["Milestones", "edit a milestone", writes, (t) => api("PUT", `/v1/milestones/${milestone}`, { token: t, body: { name: "Target milestone", completion_rule: "manual" } })],
  ["Recurring tasks", "list recurring tasks", reads, (t) => api("GET", `/v1/workspaces/${W}/recurring-tasks`, { token: t })],
  ["Recurring tasks", "pause a recurring task", writes, (t) => api("POST", `/v1/recurring-tasks/${recurring}/pause`, { token: t })],
  ["Task views", "list task views", reads, (t) => api("GET", `/v1/workspaces/${W}/task-views`, { token: t })],
  ["Task views", "save a view of one's own", reads.filter((who) => who !== "READ"), (t) => api("POST", `/v1/workspaces/${W}/task-views`, { token: t, body: { name: name(), query: {} } })],
  ["Task views", "share the owner's view", ["OWN", "WRITE", "ADMIN"], (t) => api("PUT", `/v1/task-views/${view}/sharing`, { token: t, body: { shared: true } })],
  ["Labels", "list labels", reads, (t) => api("GET", `/v1/workspaces/${W}/task-labels`, { token: t })],
  ["Labels", "create a label", writes, (t) => api("POST", `/v1/workspaces/${W}/task-labels`, { token: t, body: { name: "l" + Math.random().toString(36).slice(2, 8) } })],
  ["Labels", "rename a label", writes, (t) => api("PUT", `/v1/task-labels/${label}`, { token: t, body: { name: "target" } })],
  ["Labels", "delete a label", admins, async (t) => api("DELETE", `/v1/task-labels/${await newLabel()}`, { token: t })],
  ["Workflow states", "read the workflow", reads, (t) => api("GET", `/v1/workspaces/${W}/workflow`, { token: t })],
  ["Workflow states", "add a state", admins, (t) => api("POST", `/v1/workspaces/${W}/workflow/states`, { token: t, body: { name: "s" + Math.random().toString(36).slice(2, 8), category: "blocked" } })],
  ["Workflow states", "rename a state", admins, (t) => api("PUT", `/v1/workflow-states/${state}`, { token: t, body: { name: "Target state", category: "in_progress" } })],
  ["Outbound webhooks", "list endpoints", manages, (t) => api("GET", `/v1/workspaces/${W}/outbound-endpoints`, { token: t })],
  // Outbound webhooks are off unless the server names hosts (REPOMEMO_OUTBOUND_HOSTS): then only the list is tried.
  ["Outbound webhooks", "add an endpoint", manages, (t) => api("POST", `/v1/workspaces/${W}/outbound-endpoints`, { token: t, body: { name: name(), url: "https://hooks.example.com/in", events: ["ping"] } })],
  ["Outbound webhooks", "list deliveries", manages, (t) => api("GET", `/v1/outbound-endpoints/${endpoint}/deliveries`, { token: t })],
].filter((row) => endpoint || !["add an endpoint", "list deliveries"].includes(row[1]));
if (!endpoint) log("Outbound webhooks are off on this server: their add and delivery rows are skipped.");

const table = []; const bad = [];
for (const [group, label, allowed, act] of rows) {
  const cells = {};
  for (const who of ALL) {
    const answer = await act(P[who].t);
    const denied = answer.s === 401 || answer.s === 403 || answer.s === 404;
    cells[who] = { s: answer.s, allowed: !denied };
    const want = allowed.includes(who);
    if (want === denied || answer.s >= 500) bad.push({ group, label, who, expected: want ? "allow" : "deny", status: answer.s, body: answer.t.slice(0, 140) });
  }
  table.push({ group, label, cells });
}
fs.writeFileSync("matrix-projects.json", JSON.stringify({ rows: table, bad }, null, 1));
let out = "| Action | " + ALL.join(" | ") + " |\n|---|" + ALL.map(() => ":-:").join("|") + "|\n"; let group = "";
for (const row of table) {
  if (row.group !== group) { group = row.group; out += `| **${group}** |${ALL.map(() => "").join("|")}|\n`; }
  out += `| ${row.label} | ${ALL.map((who) => (row.cells[who].allowed ? "✓" : "·")).join(" | ")} |\n`;
}
fs.writeFileSync("matrix-projects.md", out); console.log(out);
console.log("MISMATCHES vs intended:", bad.length); bad.forEach((entry) => console.log(JSON.stringify(entry)));
if (!recurring || !view || !state) { console.log("FAIL a target could not be made", { recurring, view, state }); process.exitCode = 1; }
if (bad.length) process.exitCode = 1;
