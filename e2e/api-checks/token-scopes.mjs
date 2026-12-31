import { api, log, ADMIN_EMAIL, PW } from "./lib.mjs";
const S=(await api("POST","/v1/auth/login",{body:{email:ADMIN_EMAIL,password:PW}})).j.access_token;
const mk=async sc=>(await api("POST","/v1/profile/tokens",{token:S,body:{name:sc,scope:sc,expires_in_days:7,current_password:PW}})).j.secret;
const R=await mk("read"), W=await mk("write"), A=await mk("admin");
// These two ask for the system scope: a whole audit trail, and the figures a monitor reads.
const SYSTEM_ONLY = ["/v1/system/audit/export","/v1/system/metrics"];
for (const p of ["/v1/system/users","/v1/system/overview","/v1/system/audit","/v1/system/audit/export","/v1/system/tokens","/v1/system/usage","/v1/system/backups","/v1/system/jobs","/v1/system/metrics","/v1/system/maintenance","/v1/cairn/connections"]) {
  const r=[await api("GET",p,{token:S}),await api("GET",p,{token:R}),await api("GET",p,{token:W}),await api("GET",p,{token:A})];
  log(p.padEnd(28),"session",r[0].s,"| read",r[1].s,"| write",r[2].s,"| admin",r[3].s);
  // V0.11.411: only an admin or system token reaches the System area and CAIRN administration.
  const systemOnly = SYSTEM_ONLY.includes(p);
  if (r[1].s !== 403 || r[2].s !== 403 || (r[3].s === 403) !== systemOnly) { log("FAIL", p, `read and write must be 403, admin ${systemOnly ? "too" : "not"}`); process.exitCode = 1; }
}
