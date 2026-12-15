import { api, check, log, results, B } from "./lib.mjs";
import fs from "node:fs";
const PW="Correct-Horse-Battery-9", sfx=Date.now().toString(36);
const not5=r=>r.s<500;
const A=(await api("POST","/v1/auth/login",{body:{email:"admin@test.local",password:PW}})).j.access_token;
const org=(await api("POST","/v1/organizations",{token:A,body:{name:"S2 Org "+sfx}})).j;
const org2=(await api("POST","/v1/organizations",{token:A,body:{name:"S2 Org other "+sfx}})).j;
const ws1=(await api("POST","/v1/workspaces",{token:A,body:{name:"W1",organization_id:org.id}})).j.workspace.id;
const ws2=(await api("POST","/v1/workspaces",{token:A,body:{name:"W2",organization_id:org.id,access_policy:"restricted"}})).j.workspace.id;
const wsX=(await api("POST","/v1/workspaces",{token:A,body:{name:"WX",organization_id:org2.id}})).j.workspace.id;
async function user(email,orgId=org.id,role="member"){const i=await api("POST",`/v1/organizations/${orgId}/invitations`,{token:A,body:{email,role}});const g=await api("POST","/v1/auth/register",{body:{email,display_name:email.split("@")[0],password:PW,invitation_token:i.j.token}});await api("POST","/v1/invitations/accept",{token:g.j.access_token,body:{token:i.j.token}});return {t:g.j.access_token,id:g.j.user.id,email};}
const mem=await user(`m-${sfx}@test.local`), oth=await user(`o-${sfx}@test.local`,org2.id), adm=await user(`a-${sfx}@test.local`,org.id,"admin");

// artifacts across workspaces
const a1=(await api("POST",`/v1/workspaces/${ws1}/artifacts/text`,{token:mem.t,body:{title:"Doc one",content:"alpha content"}})).j;
const a2=(await api("POST",`/v1/workspaces/${ws2}/artifacts/text`,{token:A,body:{title:"Restricted doc",content:"beta restricted"}})).j;
const aX=(await api("POST",`/v1/workspaces/${wsX}/artifacts/text`,{token:A,body:{title:"Other org doc",content:"gamma other"}})).j;
let r;
// IDOR on every artifact sub-resource by a member who is not in ws2
for (const [name,path] of [["get","/v1/artifacts/"+a2.id],["file","/v1/artifacts/"+a2.id+"/file"],["chunks","/v1/artifacts/"+a2.id+"/chunks"],["comments","/v1/artifacts/"+a2.id+"/comments"],["versions","/v1/artifacts/"+a2.id+"/versions"],["lifecycle","/v1/artifacts/"+a2.id+"/lifecycle"],["mentions","/v1/artifacts/"+a2.id+"/mentions"],["follow-ups","/v1/artifacts/"+a2.id+"/follow-ups"],["document-preview","/v1/artifacts/"+a2.id+"/document-preview"]]) {
  r=await api("GET",path,{token:mem.t}); check("I-"+name,`org member (not in restricted ws) cannot GET artifact ${name}`,r.s===403||r.s===404,r.s+" "+r.t.slice(0,120)); }
for (const [name,m,path,body] of [["rename","PUT","/v1/artifacts/"+a2.id,{title:"pwn"}],["delete","DELETE","/v1/artifacts/"+a2.id],["comment","POST","/v1/artifacts/"+a2.id+"/comments",{body:"x"}],["index","POST","/v1/artifacts/"+a2.id+"/index"],["move","PUT","/v1/artifacts/"+a2.id+"/folder",{folder_id:null}],["follow-up","POST","/v1/artifacts/"+a2.id+"/follow-up",{}],["new-version","POST","/v1/artifacts/"+a2.id+"/versions"]]) {
  r=await api(m,path,{token:mem.t,body}); check("I-w-"+name,`non-member cannot ${name} a restricted artifact`,r.s===403||r.s===404,r.s+" "+r.t.slice(0,120)); }
// cross-tenant
r=await api("GET","/v1/artifacts/"+aX.id,{token:mem.t}); check("I-x1","other org artifact not readable",r.s===403||r.s===404,r.s);
r=await api("GET","/v1/artifacts/"+a1.id,{token:oth.t}); check("I-x2","org A artifact not readable by org B user",r.s===403||r.s===404,r.s);
// existence oracle: 403 vs 404 for restricted vs nonexistent
const real=await api("GET","/v1/artifacts/"+a2.id,{token:mem.t}), fake=await api("GET","/v1/artifacts/00000000-0000-0000-0000-000000000000",{token:mem.t});
check("I-o","restricted-but-existing and non-existent give identical responses (no existence oracle)",real.s===fake.s&&real.t===fake.t,`real ${real.s} ${real.t.slice(0,90)} | fake ${fake.s} ${fake.t.slice(0,90)}`);
const real2=await api("GET",`/v1/workspaces/${ws2}/artifacts`,{token:mem.t}), fake2=await api("GET",`/v1/workspaces/00000000-0000-0000-0000-000000000000/artifacts`,{token:mem.t});
check("I-o2","restricted workspace vs non-existent workspace give identical responses",real2.s===fake2.s&&real2.t===fake2.t,`real ${real2.s} ${real2.t.slice(0,90)} | fake ${fake2.s} ${fake2.t.slice(0,90)}`);

// tasks: cross-workspace references
const mkTask=(ws,tok,extra={})=>api("POST",`/v1/workspaces/${ws}/tasks`,{token:tok,body:{title:"T",priority:"high",status:"open",...extra}});
r=await mkTask(ws1,mem.t); check("T-1","create task",r.s===201,r.s+" "+r.t.slice(0,150)); const t1=r.j;
r=await mkTask(ws1,mem.t,{artifact_id:a2.id}); check("T-2","task cannot link an artifact from a restricted workspace the author cannot read",r.s>=400&&r.s<500,r.s+" "+r.t.slice(0,150));
r=await mkTask(ws1,mem.t,{artifact_id:aX.id}); check("T-3","task cannot link an artifact from another org",r.s>=400&&r.s<500,r.s+" "+r.t.slice(0,150));
r=await mkTask(ws1,mem.t,{assignee_user_id:oth.id}); check("T-4","task cannot be assigned to a user outside the workspace",r.s>=400&&r.s<500,r.s+" "+r.t.slice(0,150));
const tx=(await mkTask(wsX,A)).j;
r=await mkTask(ws1,mem.t,{parent_task_id:tx.id}); check("T-5","task parent from another workspace/org rejected",r.s>=400&&r.s<500,r.s+" "+r.t.slice(0,150));
r=await api("POST",`/v1/tasks/${t1.id}/dependencies`,{token:mem.t,body:{depends_on_task_id:tx.id,task_id:tx.id,blocked_by:tx.id}}); check("T-6","dependency on another org's task rejected",r.s>=400&&r.s<500,r.s+" "+r.t.slice(0,150));
r=await api("GET","/v1/tasks/"+tx.id,{token:mem.t}); check("T-7","other org task not readable",r.s===403||r.s===404,r.s);
r=await api("PUT","/v1/tasks/"+t1.id,{token:mem.t,body:{title:"T",priority:"high",status:"done",version:0}}); log("  T-8 info: PUT with stale version 0 ->",r.s,r.t.slice(0,140));
r=await mkTask(ws1,mem.t,{status:"nonsense"}); check("T-9","invalid status rejected",r.s>=400&&r.s<500,r.s);
r=await mkTask(ws1,mem.t,{title:"x".repeat(100000)}); check("T-10","100k title: no 5xx",not5(r),r.s+" "+r.t.slice(0,120));
r=await api("POST",`/v1/tasks/${t1.id}/dependencies`,{token:mem.t,body:{}}); check("T-11","empty dependency body -> 4xx",r.s>=400&&r.s<500,r.s+" "+r.t.slice(0,120));
// self-parent cycle
r=await api("PUT","/v1/tasks/"+t1.id,{token:mem.t,body:{title:"T",priority:"high",status:"open",parent_task_id:t1.id}}); check("T-12","task cannot be its own parent",r.s>=400&&r.s<500,r.s+" "+r.t.slice(0,150));

// memory card revisions & cross-workspace
const c1=(await api("POST",`/v1/workspaces/${ws1}/memory-cards`,{token:mem.t,body:{title:"Card",body_markdown:"v1",source:"manual"}})).j;
r=await api("GET","/v1/memory-cards/"+c1.id+"/revisions",{token:oth.t}); check("C-1","other org cannot read card revisions",r.s===403||r.s===404,r.s);
r=await api("GET","/v1/memory-cards/"+c1.id+"/export",{token:oth.t}); check("C-2","other org cannot export card",r.s===403||r.s===404,r.s);
r=await api("POST",`/v1/workspaces/${ws1}/memory-cards/search`,{token:oth.t,body:{query:"Card"}}); check("C-3","other org cannot search cards",r.s===403||r.s===404,r.s);

// tokens
const tk=(await api("POST","/v1/profile/tokens",{token:mem.t,body:{name:"ro",scope:"read",expires_in_days:7}})).j; const ro=tk.secret;
r=await api("GET",`/v1/workspaces/${ws1}/artifacts`,{token:ro}); check("K-1","read token can read",r.s===200,r.s+" "+r.t.slice(0,100));
r=await api("POST",`/v1/workspaces/${ws1}/artifacts/text`,{token:ro,body:{title:"x",content:"y"}}); check("K-2","read token cannot write",r.s===403,r.s+" "+r.t.slice(0,100));
r=await api("POST",`/v1/workspaces/${ws1}/memory-cards`,{token:ro,body:{title:"x",body_markdown:"y",source:"m"}}); check("K-2b","read token cannot create card",r.s===403,r.s);
r=await api("POST",`/v1/workspaces/${ws1}/tasks`,{token:ro,body:{title:"x",priority:"high",status:"open"}}); check("K-2c","read token cannot create task",r.s===403,r.s);
r=await api("POST","/v1/profile/tokens",{token:ro,body:{name:"esc",scope:"write",expires_in_days:7}}); check("K-3","token cannot mint tokens",r.s===401||r.s===403,r.s+" "+r.t.slice(0,100));
r=await api("POST","/v1/profile/password",{token:ro,body:{current_password:PW,new_password:"New-Password-12345!"}}); check("K-4","token cannot change password",r.s===401||r.s===403,r.s+" "+r.t.slice(0,100));
r=await api("GET","/v1/profile/tokens",{token:ro}); log("  K-5 info: read token listing tokens ->",r.s);
r=await api("POST","/v1/profile/tokens",{token:mem.t,body:{name:"lim",scope:"write",expires_in_days:7}}); const lim=r.j.token.id, limSecret=r.j.secret;
r=await api("PUT",`/v1/profile/tokens/${lim}/workspaces`,{token:mem.t,body:{workspace_ids:[ws1]}}); check("K-6","limit token to a workspace",r.s<300,r.s+" "+r.t.slice(0,100));
const ws3=(await api("POST","/v1/workspaces",{token:mem.t,body:{name:"W3 mine",organization_id:org.id}})); const ws3id=ws3.j?.workspace?.id; log("  member creates workspace:",ws3.s,ws3.t.slice(0,100));
if(ws3id){ r=await api("GET",`/v1/workspaces/${ws3id}/artifacts`,{token:limSecret}); check("K-7","workspace-limited token cannot read another workspace",r.s===403||r.s===404,r.s); }
r=await api("GET","/v1/workspaces",{token:limSecret}); check("K-8","workspace-limited token's workspace list shows only allowed workspace",(r.j||[]).length===1,r.t.slice(0,200));
// revoke
await api("DELETE","/v1/profile/tokens/"+tk.token.id,{token:mem.t}); r=await api("GET",`/v1/workspaces/${ws1}/artifacts`,{token:ro}); check("K-9","revoked token stops working immediately",r.s===401,r.s);

// session lifecycle
const s1=(await api("POST","/v1/auth/login",{body:{email:mem.email,password:PW}})).j;
r=await api("POST","/v1/auth/logout-all",{token:s1.access_token}); r=await api("GET","/v1/workspaces",{token:s1.access_token}); check("S-1","access token stops working after logout-all",r.s===401,r.s+" (access tokens may stay valid until expiry; see report)");
r=await api("POST","/v1/auth/refresh",{body:{refresh_token:s1.refresh_token}}); check("S-2","refresh token dead after logout-all",r.s===401,r.s);
const s2=(await api("POST","/v1/auth/login",{body:{email:mem.email,password:PW}})).j;
r=await api("POST","/v1/profile/password",{token:s2.access_token,body:{current_password:PW,new_password:"Another-Strong-Pass-77!"}}); log("  password change ->",r.s,r.t.slice(0,100));
r=await api("GET","/v1/workspaces",{token:s2.access_token}); check("S-3","old access token after password change",r.s===401||r.s===200,r.s+" (info)");
r=await api("POST","/v1/auth/login",{body:{email:mem.email,password:PW}}); check("S-4","old password no longer works after change",r.s===401,r.s);
// removed member loses access
r=await api("DELETE",`/v1/organizations/${org.id}/members/${mem.id}`,{token:A}); log("  remove member ->",r.s);
const fresh=(await api("POST","/v1/auth/login",{body:{email:mem.email,password:"Another-Strong-Pass-77!"}})).j;
r=await api("GET",`/v1/artifacts/${a1.id}`,{token:fresh?.access_token}); check("S-5","removed org member loses access to artifacts immediately",r.s===403||r.s===404,r.s);
r=await api("GET",`/v1/artifacts/${a1.id}`,{token:s2.access_token}); check("S-6","removed member's still-valid old access token also loses access",r.s===403||r.s===404||r.s===401,r.s);

// trash / export
const d=(await api("POST",`/v1/workspaces/${ws1}/artifacts/text`,{token:A,body:{title:"To delete",content:"delete me please unique-xyz"}})).j;
r=await api("DELETE","/v1/artifacts/"+d.id,{token:A}); check("R-1","delete artifact",r.s<300,r.s);
r=await api("GET",`/v1/workspaces/${ws1}/trash`,{token:A}); const tid=(r.j||[]).find?.(x=>JSON.stringify(x).includes(d.id))?.id??(r.j||[])[0]?.id; check("R-2","deleted artifact appears in trash",r.s===200&&!!tid,r.t.slice(0,150));
r=await api("POST",`/v1/workspaces/${ws1}/trash/${tid}/restore`,{token:A}); check("R-3","restore from trash",r.s<300,r.s+" "+r.t.slice(0,120));
r=await api("GET","/v1/artifacts/"+d.id,{token:A}); check("R-4","restored artifact readable",r.s===200,r.s);
r=await api("GET",`/v1/workspaces/${ws1}/export`,{token:A}); check("R-5","export workspace",r.s===200,r.s+" "+r.t.slice(0,100));
// concurrency
const rs=await Promise.all(Array.from({length:30},(_,i)=>api("POST",`/v1/workspaces/${ws1}/artifacts/text`,{token:A,body:{title:"conc "+i,content:"concurrent content "+i}})));
check("P-1","30 parallel note creations all succeed (no 5xx / lock errors)",rs.every(x=>x.s===201),JSON.stringify(rs.map(x=>x.s)));
const ids=new Set(rs.map(x=>x.j?.id)); check("P-2","30 distinct ids",ids.size===30,ids.size);
const rs2=await Promise.all(Array.from({length:30},()=>api("POST",`/v1/workspaces/${ws1}/search`,{token:A,body:{query:"concurrent"}}))); check("P-3","30 parallel searches succeed",rs2.every(x=>x.s===200),JSON.stringify(rs2.map(x=>x.s)));
const rs3=await Promise.all(Array.from({length:10},()=>mkTask(ws1,A))); const nums=rs3.map(x=>x.j?.number); check("P-4","10 parallel tasks get unique task numbers",new Set(nums).size===10,JSON.stringify(nums));
// duplicate content
const dup1=await api("POST",`/v1/workspaces/${ws1}/artifacts/text`,{token:A,body:{title:"same",content:"identical body"}}), dup2=await api("POST",`/v1/workspaces/${ws1}/artifacts/text`,{token:A,body:{title:"same",content:"identical body"}});
log("  info: two identical notes -> ids equal?",dup1.j?.id===dup2.j?.id,dup1.s,dup2.s);
// pagination/limits
r=await api("GET",`/v1/workspaces/${ws1}/artifacts?limit=-1`,{token:A}); check("P-5","limit=-1 no 5xx",not5(r),r.s);
r=await api("GET",`/v1/workspaces/${ws1}/artifacts?limit=999999999`,{token:A}); check("P-6","huge limit no 5xx",not5(r),r.s);
// SSE
const sse=await fetch(B+"/v1/profile/events"); check("P-7","event stream requires auth",sse.status===401,sse.status); sse.body?.cancel();
fs.writeFileSync("results2.json",JSON.stringify(results,null,1));
log("\nTOTAL",results.length,"FAIL",results.filter(x=>!x.ok).length);
