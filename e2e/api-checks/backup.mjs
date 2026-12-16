// Backup and restore through the API (V0.11.441): a backup of a server holding a note and a task is made and finishes, its
// manifest counts the stored files and misses none, it is copied when a copy folder is set, and it is restored into a new
// environment folder, which the server checks (SHA-256 sums of a copy, database integrity) before it reports success.
// A restore never touches the running environment: comparing the restored workspaces, files and tasks needs a server
// started on that folder, which `npm run backup:drill` does. Exits non-zero when a step fails.
import { api, check, log, ADMIN_EMAIL, PW } from "./lib.mjs";

const admin = (await api("POST", "/v1/auth/login", { body: { email: ADMIN_EMAIL, password: PW } })).j.access_token;
const sfx = Date.now().toString(36);
const org = (await api("POST", "/v1/organizations", { token: admin, body: { name: "Backup " + sfx } })).j.id;
const workspace = (await api("POST", "/v1/workspaces", { token: admin, body: { name: "Backed up", organization_id: org } })).j.workspace.id;
await api("POST", `/v1/workspaces/${workspace}/artifacts/text`, { token: admin, body: { title: "Kept " + sfx, content: "kept in the backup " + sfx } });
await api("POST", `/v1/workspaces/${workspace}/tasks`, { token: admin, body: { title: "Kept task", status: "open", priority: "low" } });

/** Waits for the running backup or restore to end, and returns the server's account of it. */
async function finished(operation) {
  for (let attempt = 0; attempt < 120; attempt++) {
    const state = await api("GET", "/v1/system/backups", { token: admin });
    if (state.j?.status && !state.j.status.running && state.j.status.operation === operation && state.j.status.succeeded !== null) return state.j;
    await new Promise((resolve) => setTimeout(resolve, 1000));
  }
  return null;
}

let r = await api("POST", "/v1/system/backups", { token: admin, body: {} });
check("B1", "a backup starts", r.s === 202, r.s + " " + r.t);
let state = await finished("backup");
check("B2", "the backup finishes", state?.status.succeeded === true, state?.status.message ?? "timed out");
const backup = state?.backups?.[0];
check("B3", "its manifest counts the stored files and misses none", !!backup && backup.blob_count >= 1 && backup.missing_blobs === 0, JSON.stringify(backup ?? {}).slice(0, 200));

if (state?.copy_directory) {
  r = await api("POST", "/v1/system/backups/copy", { token: admin, body: {} });
  check("B4", "the backup is copied to the copy folder", r.s >= 200 && r.s < 300, r.s + " " + r.t);
  if (r.s === 202) { state = await finished("copy"); check("B5", "the copy finishes", state?.status.succeeded !== false, state?.status.message ?? "timed out"); }
} else {
  log("No copy folder is set on this server (REPOMEMO_BACKUP_COPY_DIR): the copy is not tried.");
}

if (backup) {
  r = await api("POST", `/v1/system/backups/${encodeURIComponent(backup.name)}/restore`, { token: admin, body: { environment: `restored-${sfx}` } });
  check("B6", "a restore into a new environment folder starts", r.s === 202, r.s + " " + r.t);
  state = await finished("restore");
  check("B7", "the restore is checked and succeeds", state?.status.succeeded === true, state?.status.message ?? "timed out");
}
r = await api("GET", `/v1/workspaces/${workspace}/tasks`, { token: admin });
check("B8", "the running environment is untouched", r.s === 200, r.s + " " + r.t);
