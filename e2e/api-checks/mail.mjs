// Mail through the API (V0.11.442): with the server's mail pointed at a catcher, an invitation, a password reset, a due
// reminder and the daily digest each arrive once, and each link works: the invitation's token registers, the reset's
// token sets a new password, and the reminder's and digest's pages open.
//
//   REPOMEMO_MAIL_CATCHER_HOST  the name the server reaches this computer by (and the certificate's), mail.test by default
//   REPOMEMO_MAIL_CATCHER_PORT  where the catcher listens, 2525 by default
//   REPOMEMO_MAIL_CATCHER_KEY, REPOMEMO_MAIL_CATCHER_CERT  its TLS key and certificate (PEM files); the server must trust
//                               the certificate (REPOMEMO_SMTP_CA_FILE) and allow the host (REPOMEMO_SMTP_ALLOWED_HOSTS)
// Without a key and a certificate the check says so and is skipped. Exits non-zero when a step fails.
import fs from "node:fs";
import { api, check, log, ADMIN_EMAIL, PW } from "./lib.mjs";
import { startCatcher } from "./mail-catcher.mjs";

const keyFile = process.env.REPOMEMO_MAIL_CATCHER_KEY;
const certFile = process.env.REPOMEMO_MAIL_CATCHER_CERT;
if (!keyFile || !certFile) {
  log("No mail catcher certificate (REPOMEMO_MAIL_CATCHER_KEY and REPOMEMO_MAIL_CATCHER_CERT): the mail checks are skipped.");
  process.exit(0);
}
const host = process.env.REPOMEMO_MAIL_CATCHER_HOST ?? "mail.test";
const port = Number(process.env.REPOMEMO_MAIL_CATCHER_PORT ?? 2525);
const catcher = startCatcher({ port, key: fs.readFileSync(keyFile), cert: fs.readFileSync(certFile) });
const sfx = Date.now().toString(36);
const person = `mail-${sfx}@test.local`;

/** Waits for a message to `to` whose text holds `marker`; returns it with the first link in it. */
async function arrival(to, marker, seconds = 120) {
  for (let waited = 0; waited < seconds; waited++) {
    const found = catcher.messages.find((message) => message.to.includes(to) && message.text.includes(marker));
    // A marker near the start leaves less than 200 characters before it; a negative start would count from the end.
    if (found) return { ...found, link: /https?:\/\/[^\s<>"]+/.exec(found.text.slice(Math.max(0, found.text.indexOf(marker) - 200)))?.[0] };
    await new Promise((resolve) => setTimeout(resolve, 1000));
  }
  return null;
}
const count = (to, marker) => catcher.messages.filter((message) => message.to.includes(to) && message.text.includes(marker)).length;
const opens = async (link) => { try { return (await fetch(link)).status === 200; } catch { return false; } };

try {
  const admin = (await api("POST", "/v1/auth/login", { body: { email: ADMIN_EMAIL, password: PW } })).j.access_token;
  let r = await api("PUT", "/v1/system/mail", { token: admin, body: { enabled: true, host, port, security: "starttls", username: "", from_address: "repomemo@test.local", from_name: "RepoMemo checks" } });
  check("E1", "mail is pointed at the catcher", r.s === 200, r.s + " " + r.t);

  // An invitation: its token registers the person.
  const org = (await api("POST", "/v1/organizations", { token: admin, body: { name: "Mail " + sfx } })).j.id;
  r = await api("POST", `/v1/organizations/${org}/invitations`, { token: admin, body: { email: person, role: "member" } });
  const invitation = await arrival(person, "/invite#");
  check("E2", "the invitation arrives with its link", !!invitation?.link, invitation ? invitation.text.slice(0, 200) : "nothing arrived");
  const inviteToken = invitation?.link?.split("#")[1];
  const made = await api("POST", "/v1/auth/register", { body: { email: person, display_name: "Mail", password: PW, invitation_token: inviteToken } });
  await api("POST", "/v1/invitations/accept", { token: made.j?.access_token, body: { token: inviteToken } });
  check("E3", "the invitation's link registers the person", made.s === 201, made.s + " " + made.t);

  // A password reset: its token sets a new password.
  r = await api("POST", "/v1/auth/forgot-password", { body: { email: person } });
  const reset = await arrival(person, "/reset-password#");
  check("E4", "the password reset arrives with its link", !!reset?.link, reset ? reset.text.slice(0, 200) : "nothing arrived");
  const newPassword = PW + "-new";
  r = await api("POST", "/v1/auth/password-reset", { body: { token: reset?.link?.split("#")[1], password: newPassword } });
  const signedIn = await api("POST", "/v1/auth/login", { body: { email: person, password: newPassword } });
  check("E5", "the reset's link sets a new password", r.s === 200 && signedIn.s === 200, r.s + " " + signedIn.s + " " + r.t);
  const session = signedIn.j?.access_token;

  // A due reminder: a task due today, assigned to the person, after a maintenance pass.
  const workspace = (await api("POST", "/v1/workspaces", { token: admin, body: { name: "Mail work", organization_id: org } })).j.workspace.id;
  await api("PUT", `/v1/workspaces/${workspace}/members`, { token: admin, body: { email: person, role: "member" } });
  const me = (await api("GET", "/v1/profile", { token: session })).j?.user?.id;
  const today = new Date().toISOString().slice(0, 10);
  await api("POST", `/v1/workspaces/${workspace}/tasks`, { token: admin, body: { title: "Due today " + sfx, status: "open", priority: "high", assignee_user_id: me, due_at: today } });
  await api("POST", "/v1/system/maintenance/run", { token: admin });
  const reminder = await arrival(person, "is due today");
  check("E6", "the due reminder arrives", !!reminder, "nothing arrived");
  check("E7", "the reminder's link opens", !!reminder?.link && (await opens(reminder.link)), reminder?.link ?? "no link");

  // The daily digest: asked for by mail, it carries the unread notices.
  await api("PUT", "/v1/profile/notification-preferences", { token: session, body: { kind: "daily_digest", channel: "mail" } });
  await api("POST", "/v1/system/mail/test", { token: admin, body: { to: "wake-" + sfx + "@test.local" } });
  const digest = await arrival(person, "/notifications");
  check("E8", "the daily digest arrives", !!digest, "nothing arrived");
  check("E9", "the digest's link opens", !!digest?.link && (await opens(digest.link)), digest?.link ?? "no link");

  // Each one once, after a last pass.
  await api("POST", "/v1/system/maintenance/run", { token: admin });
  await new Promise((resolve) => setTimeout(resolve, 5000));
  // The digest repeats the reminder's words, so the reminder is counted by its subject.
  const copies = { invitation: count(person, "/invite#"), reset: count(person, "/reset-password#"), digest: count(person, "/notifications"),
    reminder: catcher.messages.filter((message) => message.to.includes(person) && message.subject.includes("A task is due today")).length };
  for (const [label, copiesOf] of Object.entries(copies)) check("E10", `the ${label} arrived once`, copiesOf === 1, `${copiesOf} copies`);
} finally {
  catcher.close();
}
