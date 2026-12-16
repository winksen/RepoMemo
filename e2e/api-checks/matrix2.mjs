import { api, log, ADMIN_EMAIL, PW } from "./lib.mjs";
const sfx=Date.now().toString(36);
const SYS=(await api("POST","/v1/auth/login",{body:{email:ADMIN_EMAIL,password:PW}})).j.access_token;
const org=(await api("POST","/v1/organizations",{token:SYS,body:{name:"M2 "+sfx}})).j; const O=org.id;
async function mk(tag,orgId,role,tok){const email=`${tag}-${sfx}@test.local`;const i=await api("POST",`/v1/organizations/${orgId}/invitations`,{token:tok,body:{email,role}});const g=await api("POST","/v1/auth/register",{body:{email,display_name:tag,password:PW,invitation_token:i.j.token}});await api("POST","/v1/invitations/accept",{token:g.j.access_token,body:{token:i.j.token}});return {t:g.j.access_token,id:g.j.user.id,email};}
const OWN=await mk("own",O,"admin",SYS); await api("POST",`/v1/organizations/${O}/transfer-ownership`,{token:SYS,body:{user_id:OWN.id}});
const ADM=await mk("adm",O,"admin",OWN.t), MEM=await mk("mem",O,"member",OWN.t);
const W=(await api("POST","/v1/workspaces",{token:OWN.t,body:{name:"W",organization_id:O}})).j.workspace.id;
const R=(await api("POST","/v1/workspaces",{token:OWN.t,body:{name:"R",organization_id:O,access_policy:"restricted"}})).j.workspace.id;
const cell=(label,r,want)=>{ if (want!==(!(r.s===401||r.s===403))) process.exitCode = 1; return log((want===(!(r.s===401||r.s===403)) ?"OK   ":"DIFF ")+label+" -> "+r.s+(r.s>=400?" "+r.t.slice(0,100):"")); };
// workspace guest by workspace invitation
const gi=await api("POST",`/v1/workspaces/${R}/invitations`,{token:OWN.t,body:{email:`guest-${sfx}@test.local`,role:"member"}}); log("workspace invitation:",gi.s,gi.t.slice(0,120));
const gr=await api("POST","/v1/auth/register",{body:{email:`guest-${sfx}@test.local`,display_name:"guest",password:PW,invitation_token:gi.j.token}}); const G=gr.j.access_token;
cell("guest accept ws invitation",await api("POST","/v1/invitations/accept",{token:G,body:{token:gi.j.token}}),true);
cell("GUEST reads R files",await api("GET",`/v1/workspaces/${R}/artifacts`,{token:G}),true);
cell("GUEST writes note in R",await api("POST",`/v1/workspaces/${R}/artifacts/text`,{token:G,body:{title:"g",content:"g"}}),true);
cell("GUEST reads shared W (must be denied)",await api("GET",`/v1/workspaces/${W}/artifacts`,{token:G}),false);
cell("GUEST lists org members (must be denied)",await api("GET",`/v1/organizations/${O}/members`,{token:G}),false);
cell("GUEST lists R members (member role: denied)",await api("GET",`/v1/workspaces/${R}/members`,{token:G}),false);
log("GUEST workspace list:",JSON.stringify((await api("GET","/v1/workspaces",{token:G})).j.map(w=>w.workspace.name)));
// privilege escalation inside a workspace
cell("ADM (ws admin) assigns ws role admin (owner only → deny)",await api("PUT",`/v1/workspaces/${W}/members`,{token:ADM.t,body:{email:MEM.email,role:"admin"}}),false);
cell("OWN assigns ws role admin",await api("PUT",`/v1/workspaces/${W}/members`,{token:OWN.t,body:{email:MEM.email,role:"admin"}}),true);
cell("MEM (now admin) lists ws members",await api("GET",`/v1/workspaces/${W}/members`,{token:MEM.t}),true);
await api("PUT",`/v1/workspaces/${W}/members`,{token:OWN.t,body:{email:MEM.email,role:"member"}});
cell("ADM demotes the workspace owner (deny)",await api("PUT",`/v1/workspaces/${W}/members`,{token:ADM.t,body:{email:OWN.email,role:"viewer"}}),false);
cell("ADM removes the workspace owner (deny)",await api("DELETE",`/v1/workspaces/${W}/members/${OWN.id}`,{token:ADM.t}),false);
cell("ADM makes self workspace owner (deny)",await api("PUT",`/v1/workspaces/${W}/members`,{token:ADM.t,body:{email:ADM.email,role:"owner"}}),false);
// org-level escalation
cell("org ADM demotes the org owner (deny)",await api("PUT",`/v1/organizations/${O}/members`,{token:ADM.t,body:{email:OWN.email,role:"member"}}),false);
cell("org ADM removes the org owner (deny)",await api("DELETE",`/v1/organizations/${O}/members/${OWN.id}`,{token:ADM.t}),false);
cell("org ADM makes self owner (deny)",await api("PUT",`/v1/organizations/${O}/members`,{token:ADM.t,body:{email:ADM.email,role:"owner"}}),false);
cell("org ADM invites another admin (owner only → deny)",await api("POST",`/v1/organizations/${O}/invitations`,{token:ADM.t,body:{email:`x1-${sfx}@test.local`,role:"admin"}}),false);
cell("org MEM promotes self to admin (deny)",await api("PUT",`/v1/organizations/${O}/members`,{token:MEM.t,body:{email:MEM.email,role:"admin"}}),false);
cell("org MEM removes the owner (deny)",await api("DELETE",`/v1/organizations/${O}/members/${OWN.id}`,{token:MEM.t}),false);
cell("org ADM removes a plain member (allowed)",await api("DELETE",`/v1/organizations/${O}/members/${MEM.id}`,{token:ADM.t}),true);
cell("removed MEM can no longer read W",await api("GET",`/v1/workspaces/${W}/artifacts`,{token:MEM.t}),false);
// token scopes vs role
const rd=(await api("POST","/v1/profile/tokens",{token:OWN.t,body:{name:"r",scope:"read",expires_in_days:7,current_password:PW}})).j.secret;
const wr=(await api("POST","/v1/profile/tokens",{token:OWN.t,body:{name:"w",scope:"write",expires_in_days:7,current_password:PW}})).j.secret;
const ad=(await api("POST","/v1/profile/tokens",{token:OWN.t,body:{name:"a",scope:"admin",expires_in_days:7,current_password:PW}})).j.secret;
cell("owner's read token reads",await api("GET",`/v1/workspaces/${W}/artifacts`,{token:rd}),true);
cell("owner's read token writes (deny)",await api("POST",`/v1/workspaces/${W}/artifacts/text`,{token:rd,body:{title:"x",content:"y"}}),false);
cell("owner's write token writes",await api("POST",`/v1/workspaces/${W}/artifacts/text`,{token:wr,body:{title:"x2",content:"y2"}}),true);
cell("owner's write token invites (managing → needs admin scope; deny)",await api("POST",`/v1/organizations/${O}/invitations`,{token:wr,body:{email:`x2-${sfx}@test.local`,role:"member"}}),false);
cell("owner's write token exports (deny)",await api("GET",`/v1/workspaces/${W}/export`,{token:wr}),false);
cell("owner's admin token invites",await api("POST",`/v1/organizations/${O}/invitations`,{token:ad,body:{email:`x3-${sfx}@test.local`,role:"member"}}),true);
cell("owner's admin token cannot reach System (deny)",await api("GET","/v1/system/users",{token:ad}),false);
cell("owner's admin token deletes workspace",await api("DELETE",`/v1/workspaces/${(await api("POST","/v1/workspaces",{token:OWN.t,body:{name:"d",organization_id:O}})).j.workspace.id}`,{token:ad}),true);
// archived workspace is read-only
await api("PUT",`/v1/workspaces/${W}/archive`,{token:OWN.t,body:{archived:true}});
{const r=await api("POST",`/v1/workspaces/${W}/artifacts/text`,{token:OWN.t,body:{title:"arch",content:"arch"}});log((r.s===409?"OK   ":"DIFF ")+"write to archived workspace -> 409 read-only");}
cell("read archived workspace",await api("GET",`/v1/workspaces/${W}/artifacts`,{token:OWN.t}),true);
// deactivated user
cell("sys admin deactivates a user",await api("POST",`/v1/system/users/${ADM.id}/deactivate`,{token:SYS}),true);
cell("deactivated user's token stops (deny)",await api("GET","/v1/workspaces",{token:ADM.t}),false);
cell("deactivated user cannot sign in (deny)",await api("POST","/v1/auth/login",{body:{email:ADM.email,password:PW}}),false);
