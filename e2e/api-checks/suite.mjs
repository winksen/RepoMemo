import { api, check, log, results } from "./lib.mjs";
import fs from "node:fs";
const PW = "Correct-Horse-Battery-9";
const not5 = (r) => r.s < 500;
const login = async (email, password = PW) => (await api("POST","/v1/auth/login",{body:{email,password}}));
const admin = (await login("admin@test.local")).j.access_token;

// ---------- setup: org, workspaces, users ----------
const org = (await api("POST","/v1/organizations",{token:admin,body:{name:"Suite Org"}})).j;
const wsA = (await api("POST","/v1/workspaces",{token:admin,body:{name:"Alpha",organization_id:org.id}})).j.workspace.id;
const wsB = (await api("POST","/v1/workspaces",{token:admin,body:{name:"Secret-B",organization_id:org.id,access_policy:"restricted"}})).j.workspace.id;
const org2 = (await api("POST","/v1/organizations",{token:admin,body:{name:"Other Org"}})).j;
const wsO = (await api("POST","/v1/workspaces",{token:admin,body:{name:"OtherOrgWS",organization_id:org2.id}})).j.workspace.id;

async function invite(email, role, orgId = org.id) {
  const r = await api("POST",`/v1/organizations/${orgId}/invitations`,{token:admin,body:{email,role}});
  if (r.s >= 300) { log("invite fail", email, role, r.s, r.t); return null; }
  const token = r.j?.token ?? r.j?.invitation_token ?? r.j?.link?.split("token=")[1];
  if (!token) { log("invite shape", JSON.stringify(r.j).slice(0,300)); return null; }
  const reg = await api("POST","/v1/auth/register",{body:{email,display_name:email.split("@")[0],password:PW,invitation_token:token}});
  if (reg.s >= 300) { log("register fail", email, reg.s, reg.t); return null; }
  const acc = await api("POST","/v1/invitations/accept",{token:reg.j.access_token,body:{token}});
  if (acc.s >= 300) log("accept fail", email, acc.s, acc.t);
  return reg.j.access_token;
}
const member = await invite("member3@test.local","member");
const viewer = await invite("viewer3@test.local","member"); await api("PUT",`/v1/workspaces/${wsA}/members`,{token:admin,body:{email:"viewer3@test.local",role:"viewer"}});
const outsider = await invite("outsider3@test.local","member",org2.id);
check("S0","setup of members/viewer/outsider",!!(member&&viewer&&outsider), "invite flow failed");
if (!(member&&viewer&&outsider)) { fs.writeFileSync("results.json",JSON.stringify(results,null,1)); process.exit(); }

// ---------- AUTH ----------
let r = await login("admin@test.local","wrong-password-1234");
const r2 = await login("nobody@test.local","wrong-password-1234");
check("A1","wrong password -> 401",r.s===401,r.s+" "+r.t);
check("A2","unknown user gives same status+message as wrong password (no enumeration)",r.s===r2.s&&JSON.stringify(r.j)===JSON.stringify(r2.j),r.t+" | "+r2.t);
r = await api("GET","/v1/workspaces"); check("A3","no token -> 401",r.s===401,r.s);
r = await api("GET","/v1/workspaces",{token:"garbage"}); check("A4","garbage token -> 401",r.s===401,r.s);
r = await api("GET","/v1/workspaces",{headers:{authorization:"Bearer "}}); check("A5","empty bearer -> 401 not 5xx",r.s===401,r.s);
r = await api("POST","/v1/auth/login",{raw:"{not json",headers:{"content-type":"application/json"}}); check("A6","malformed JSON -> 4xx",r.s>=400&&r.s<500,r.s+" "+r.t);
r = await api("POST","/v1/auth/login",{raw:"email=a",headers:{"content-type":"text/plain"}}); check("A7","wrong content type -> 4xx",r.s>=400&&r.s<500,r.s+" "+r.t);
r = await api("POST","/v1/auth/login",{body:{email:"a".repeat(70000),password:"x"}}); check("A8","oversized anonymous body -> 413",r.s===413,r.s+" "+r.t);
r = await api("POST","/v1/auth/register",{body:{email:"new@test.local",display_name:"N",password:PW}}); check("A9","open registration is closed by default -> 403/4xx",r.s>=400&&r.s<500,r.s+" "+r.t);
r = await api("POST","/v1/auth/login",{body:{email:null,password:123}}); check("A10","wrong types -> 4xx",r.s>=400&&r.s<500,r.s+" "+r.t);
r = await api("POST","/v1/auth/login",{body:{email:"admin@test.local' OR '1'='1",password:"x"}}); check("A11","SQL-ish email -> 401/4xx",r.s>=400&&r.s<500,r.s+" "+r.t);
const lg = await login("admin@test.local"); const rt = lg.j.refresh_token;
r = await api("POST","/v1/auth/refresh",{body:{refresh_token:rt}}); check("A12","refresh works",r.s===200,r.s+" "+r.t);
const rt2 = r.j?.refresh_token;
r = await api("POST","/v1/auth/refresh",{body:{refresh_token:rt}}); check("A13","reused (rotated) refresh token rejected (409 grace window is by design)",r.s===401||r.s===409,r.s+" "+r.t);
r = await api("POST","/v1/auth/refresh",{body:{refresh_token:rt2}}); check("A14","after reuse detection, the new token family is revoked (expected) or still valid",r.s===401||r.s===200,r.s);
// weak passwords via change password / invitation
const weak = await api("POST","/v1/organizations/"+org.id+"/invitations",{token:admin,body:{email:"weak3@test.local",role:"member"}});
const wtok = weak.j?.token;
if (wtok){ r = await api("POST","/v1/auth/register",{body:{email:"weak3@test.local",display_name:"w",password:"123",invitation_token:wtok}}); check("A15","weak password rejected",r.s===400||r.s===422,r.s+" "+r.t);
 r = await api("POST","/v1/auth/register",{body:{email:"not-an-email",display_name:"w",password:PW,invitation_token:wtok}}); check("A16","invalid email rejected (or mismatch with invite)",r.s>=400&&r.s<500,r.s+" "+r.t);
 r = await api("POST","/v1/auth/register",{body:{email:"other-address@test.local",display_name:"w",password:PW,invitation_token:wtok}}); check("A17","invitation for one address cannot be used by another address",r.s>=400&&r.s<500,r.s+" "+r.t);}

// ---------- AUTHORIZATION ----------
r = await api("GET",`/v1/workspaces/${wsA}/artifacts`,{token:outsider}); check("Z1","outsider (other org) cannot list workspace artifacts",r.s===403||r.s===404,r.s+" "+r.t);
r = await api("POST",`/v1/workspaces/${wsA}/artifacts/text`,{token:outsider,body:{title:"x",content:"y"}}); check("Z2","outsider cannot write",r.s===403||r.s===404,r.s+" "+r.t);
r = await api("POST",`/v1/workspaces/${wsA}/artifacts/text`,{token:viewer,body:{title:"viewer write",content:"y"}}); check("Z3","viewer cannot write",r.s===403,r.s+" "+r.t);
r = await api("GET",`/v1/workspaces/${wsB}/artifacts`,{token:member}); check("Z4","org member cannot read a RESTRICTED workspace they are not in",r.s===403||r.s===404,r.s+" "+r.t);
r = await api("DELETE",`/v1/workspaces/${wsA}`,{token:member}); check("Z5","member cannot delete workspace",r.s===403,r.s+" "+r.t);
r = await api("PUT",`/v1/workspaces/${wsA}`,{token:member,body:{name:"hijack"}}); check("Z6","member cannot rename workspace",r.s===403,r.s+" "+r.t);
r = await api("GET","/v1/system/users",{token:member}); check("Z7","member cannot list system users",r.s===403,r.s+" "+r.t);
r = await api("GET","/v1/system/overview",{token:viewer}); check("Z8","viewer cannot read system overview",r.s===403,r.s+" "+r.t);
r = await api("PUT",`/v1/organizations/${org.id}/members`,{token:member,body:{email:"member3@test.local",role:"owner"}}); check("Z9","member cannot promote self to owner",r.s===403||r.s===400||r.s===404,r.s+" "+r.t);
r = await api("POST",`/v1/organizations/${org.id}/invitations`,{token:viewer,body:{email:"x@test.local",role:"admin"}}); check("Z10","viewer cannot invite",r.s===403,r.s+" "+r.t);
r = await api("GET",`/v1/organizations/${org.id}/members`,{token:outsider}); check("Z11","outsider cannot list another org's members",r.s===403||r.s===404,r.s+" "+r.t);
r = await api("GET",`/v1/workspaces/${wsA}/export`,{token:member}); check("Z12","member cannot export a workspace (admin only)",r.s===403,r.s);
r = await api("GET",`/v1/workspaces/${wsA}/health`,{token:outsider}); check("Z13","outsider cannot read health",r.s===403||r.s===404,r.s);
r = await api("GET","/v1/workspaces",{token:outsider}); check("Z14","outsider's workspace list excludes other orgs' workspaces",!JSON.stringify(r.j).includes(wsA)&&!JSON.stringify(r.j).includes(wsB),r.t);
r = await api("GET","/v1/workspaces",{token:member}); check("Z15","member's list excludes the restricted workspace",!JSON.stringify(r.j).includes(wsB),r.t);
r = await api("GET","/v1/workspaces/not-a-uuid/artifacts",{token:admin}); check("Z16","bad workspace id -> 4xx",r.s>=400&&r.s<500,r.s+" "+r.t);

// ---------- ARTIFACTS ----------
const mk = (t,c,token=member,ws=wsA)=>api("POST",`/v1/workspaces/${ws}/artifacts/text`,{token,body:{title:t,content:c}});
r = await mk("Runbook: restart the billing queue","To restart the billing queue run `systemctl restart billing-queue`. Owner: payments team. Postgres failover happens at 03:00 UTC.");
check("E1","member creates a note",r.s===201||r.s===200,r.s+" "+r.t); const art = r.j?.id;
r = await mk("","body"); check("E2","empty title gets a default name",r.s===201&&/^Pasted note/.test(r.j?.title||""),r.s+" "+r.t);
r = await mk("   ","body"); check("E3","whitespace title gets a default name",r.s===201&&/^Pasted note/.test(r.j?.title||""),r.s+" "+r.t);
r = await mk("t".repeat(5000),"body"); check("E4","5000-char title rejected or truncated (not 5xx)",not5(r),r.s+" "+r.t);
r = await mk("<script>alert(1)</script>","<img src=x onerror=alert(1)>"); check("E5","HTML in note accepted without 5xx",not5(r),r.s); const xss = r.j?.id;
if (xss) { const g = await api("GET",`/v1/artifacts/${xss}`,{token:member}); check("E5b","stored HTML is returned as JSON with nosniff (client must escape)",g.s===200&&g.h.get("x-content-type-options")==="nosniff",g.s); }
r = await mk("Unicode ✓ – 日本語 – 🚀","emoji and RTL: مرحبا"); check("E6","unicode title/content ok",r.s===201||r.s===200,r.s+" "+r.t);
r = await mk("nul","a\u0000b"); check("E7","NUL byte in content handled (no 5xx)",not5(r),r.s+" "+r.t);
r = await mk("Big","x".repeat(5*1024*1024)); check("E8","5 MB note handled without 5xx",not5(r),r.s+" "+r.t);
if (art){ r = await api("GET",`/v1/artifacts/${art}`,{token:member}); check("E9","read own note",r.s===200,r.s);
 r = await api("GET",`/v1/artifacts/${art}`,{token:outsider}); check("E10","outsider cannot read note by id (IDOR)",r.s===403||r.s===404,r.s+" "+r.t);
 r = await api("DELETE",`/v1/artifacts/${art}`,{token:outsider}); check("E11","outsider cannot delete note by id",r.s===403||r.s===404,r.s+" "+r.t);
 r = await api("DELETE",`/v1/artifacts/${art}`,{token:viewer}); check("E12","viewer cannot delete note",r.s===403,r.s+" "+r.t);
 r = await api("POST",`/v1/artifacts/${art}/comments`,{token:outsider,body:{body:"hi"}}); check("E13","outsider cannot comment",r.s===403||r.s===404,r.s+" "+r.t);
 r = await api("POST",`/v1/artifacts/${art}/comments`,{token:viewer,body:{body:"hi"}}); check("E14","viewer comment (policy: probably 403)",r.s===403||r.s===201||r.s===200,r.s+" "+r.t);
}
const f = await api("POST",`/v1/workspaces/${wsA}/artifacts/upload`,{token:member,raw:"--b\r\nContent-Disposition: form-data; name=\"file\"; filename=\"../../evil.txt\"\r\nContent-Type: text/plain\r\n\r\nhello upload\r\n--b--\r\n",headers:{"content-type":"multipart/form-data; boundary=b"}});
check("E15","upload with path-traversal filename handled (no 5xx)",not5(f),f.s+" "+f.t);
if (f.j?.id||f.j?.name) log("  uploaded name:",f.j.name??f.j.title,JSON.stringify(f.j).slice(0,200));

// ---------- SEARCH ----------
await api("POST",`/v1/workspaces/${wsB}/artifacts/text`,{token:admin,body:{title:"Secret salary plan",content:"SECRETWORD-ZEBRA salary bands"}});
await api("POST",`/v1/workspaces/${wsO}/artifacts/text`,{token:admin,body:{title:"Other org doc",content:"SECRETWORD-ZEBRA other org"}});
await api("POST",`/v1/workspaces/${wsA}/index`,{token:admin}); await api("POST",`/v1/workspaces/${wsB}/index`,{token:admin}); await api("POST",`/v1/workspaces/${wsO}/index`,{token:admin});
await new Promise(r=>setTimeout(r,4000));
const S=(q,token=member,ws=wsA)=>api("POST",`/v1/workspaces/${ws}/search`,{token,body:{query:q}});
r = await S("billing queue"); check("Q1","keyword search finds the runbook",r.s===200&&JSON.stringify(r.j).includes("billing"),r.s+" "+r.t);
r = await S("systemctl restart"); check("Q2","finds content text",r.s===200&&JSON.stringify(r.j).includes("billing"),r.s+" "+r.t);
r = await S(""); check("Q3","empty query -> 4xx or empty, not 5xx",not5(r),r.s+" "+r.t);
r = await S("\"unterminated"); check("Q4","unbalanced quote (FTS syntax) -> no 5xx",not5(r),r.s+" "+r.t);
r = await S("a AND OR NOT ( ) * ^ : -"); check("Q5","FTS operator soup -> no 5xx",not5(r),r.s+" "+r.t);
r = await S("x".repeat(20000)); check("Q6","20k-char query -> no 5xx",not5(r),r.s+" "+r.t);
r = await S("'; DROP TABLE artifacts; --"); check("Q7","SQL injection string -> no 5xx",not5(r),r.s+" "+r.t);
r = await S("日本語"); check("Q8","unicode query no 5xx",not5(r),r.s+" "+r.t);
r = await S("SECRETWORD-ZEBRA",outsider,wsA); check("Q9","outsider searching someone else's workspace -> 403/404",r.s===403||r.s===404,r.s+" "+r.t);
r = await api("POST","/v1/search",{token:member,body:{query:"SECRETWORD-ZEBRA"}}); check("Q10","global search by member does NOT leak restricted workspace or other org",!JSON.stringify(r.j).includes("salary")&&!JSON.stringify(r.j).includes("other org"),r.s+" "+r.t);
r = await api("POST","/v1/search",{token:outsider,body:{query:"billing"}}); check("Q11","global search by outsider does not return other org's content",!JSON.stringify(r.j).includes("billing"),r.s+" "+r.t);
r = await api("POST","/v1/search",{token:admin,body:{query:"SECRETWORD-ZEBRA"}}); check("Q12","admin global search finds both workspaces",r.s===200&&JSON.stringify(r.j).includes("salary"),r.s+" "+r.t);
r = await api("POST",`/v1/workspaces/${wsA}/ask`,{token:member,body:{question:"How do I restart billing?"}}); check("Q13","ask with no AI configured gives a clean 4xx/200, not 5xx",not5(r),r.s+" "+r.t);

// ---------- MEMORY CARDS / TASKS ----------
r = await api("POST",`/v1/workspaces/${wsA}/memory-cards`,{token:member,body:{title:"Billing restart",body_markdown:"Use systemctl.",source:"manual"}}); check("M1","create memory card",r.s===201||r.s===200,r.s+" "+r.t); const card=r.j?.id;
r = await api("POST",`/v1/workspaces/${wsA}/memory-cards`,{token:viewer,body:{title:"v",body_markdown:"x",source:"manual"}}); check("M2","viewer cannot create memory card",r.s===403,r.s+" "+r.t);
if(card){ r = await api("PUT",`/v1/memory-cards/${card}`,{token:outsider,body:{title:"pwn",body_markdown:"x",source:"manual"}}); check("M3","outsider cannot edit card",r.s===403||r.s===404,r.s+" "+r.t);
 r = await api("POST",`/v1/memory-cards/${card}/approval`,{token:viewer,body:{revision:1}}); check("M4","viewer cannot approve card",r.s===403,r.s+" "+r.t);
 r = await api("POST",`/v1/memory-cards/${card}/approval`,{token:member,body:{revision:999}}); check("M5","approve nonexistent revision -> 4xx",r.s>=400&&r.s<500,r.s+" "+r.t);}
r = await api("POST",`/v1/workspaces/${wsA}/tasks`,{token:member,body:{title:"Fix queue",priority:"urgent-ish"}}); check("T1","invalid priority rejected",r.s>=400&&r.s<500,r.s+" "+r.t);
r = await api("POST",`/v1/workspaces/${wsA}/tasks`,{token:member,body:{title:"Fix queue",priority:"high",status:"open"}}); check("T2","create task (priority 'high')",r.s===201||r.s===200,r.s+" "+r.t); const task=r.j?.id;
if(task){ r = await api("PUT",`/v1/tasks/${task}`,{token:outsider,body:{title:"x",priority:"high"}}); check("T3","outsider cannot edit task",r.s===403||r.s===404,r.s+" "+r.t);
 r = await api("POST",`/v1/tasks/${task}/move`,{token:member,body:{state_id:"does-not-exist"}}); check("T4","move to unknown state -> 4xx",r.s>=400&&r.s<500,r.s+" "+r.t);
 r = await api("POST",`/v1/tasks/${task}/references`,{token:member,body:{kind:"artifact",target_id:wsB}}); check("T5","task reference to a foreign id -> 4xx",r.s>=400&&r.s<500,r.s+" "+r.t);}
r = await api("POST",`/v1/workspaces/${wsA}/tasks/import`,{token:member,body:{csv:"title,priority\n\"unclosed,high\n"}}); check("T6","malformed CSV import -> no 5xx",not5(r),r.s+" "+r.t);

// ---------- TOKENS ----------
r = await api("POST","/v1/profile/tokens",{token:member,body:{name:"ro",scope:"read",expires_in_days:7}}); check("K1","create read token",r.s===201||r.s===200,r.s+" "+r.t); const ro=r.j?.secret;
if(ro){ r = await api("GET",`/v1/workspaces/${wsA}/artifacts`,{token:ro}); check("K2","read token can read",r.s===200,r.s+" "+r.t);
 r = await mk("by readonly token","x",ro); check("K3","read-scope token cannot write",r.s===403,r.s+" "+r.t);
 r = await api("POST","/v1/profile/tokens",{token:ro,body:{name:"escalate",scope:"write",expires_in_days:7}}); check("K4","token cannot mint a stronger token (session only)",r.s===403||r.s===401,r.s+" "+r.t);
 r = await api("GET","/v1/system/users",{token:ro}); check("K5","read token cannot reach admin",r.s===403,r.s);}
r = await api("POST","/v1/profile/tokens",{token:member,body:{name:"bad",scope:"root",expires_in_days:7}}); check("K6","unknown scope rejected",r.s>=400&&r.s<500,r.s+" "+r.t);
r = await api("POST","/v1/profile/tokens",{token:member,body:{name:"neg",scope:"read",expires_in_days:-5}}); check("K7","negative expiry rejected",r.s>=400&&r.s<500,r.s+" "+r.t);
r = await api("POST","/v1/profile/tokens",{token:member,body:{name:"forever",scope:"read",expires_in_days:0}}); log("  K8 info: expires_in_days:0 ->",r.s,r.t.slice(0,160));

// ---------- LOCKOUT / HEADERS / MISC ----------
let last; for (let i=0;i<6;i++) last = await login("viewer3@test.local","wrong-wrong-wrong-"+i);
check("L1","6 wrong passwords on one account (informational: lock status "+last.s+")",true,"");
r = await login("viewer3@test.local"); check("L2","correct password while locked is still refused (or lock is per-address)",r.s===429||r.s===200,r.s);
r = await api("GET","/health/ready"); check("H1","security headers present",!!r.h.get("x-frame-options")&&!!r.h.get("content-security-policy"),"");
r = await api("OPTIONS","/v1/workspaces",{headers:{origin:"http://evil.example","access-control-request-method":"GET"}}); check("H2","CORS preflight from foreign origin not allowed",!(r.h.get("access-control-allow-origin")||"").includes("evil"),r.h.get("access-control-allow-origin"));
r = await api("GET","/v1/does-not-exist",{token:admin}); check("H3","unknown route -> 404",r.s===404,r.s);
r = await api("DELETE","/v1/auth/login"); check("H4","wrong method -> 405",r.s===405,r.s);
fs.writeFileSync("results.json",JSON.stringify(results,null,1));
log("\nTOTAL",results.length,"FAIL",results.filter(x=>!x.ok).length);
