import { api, log, ADMIN_EMAIL, PW } from "./lib.mjs";
import fs from "node:fs";
const sfx=Date.now().toString(36);
const SYS=(await api("POST","/v1/auth/login",{body:{email:ADMIN_EMAIL,password:PW}})).j.access_token;
const boot=(await api("POST","/v1/organizations",{token:SYS,body:{name:"Bootstrap "+sfx}})).j;
async function mkUser(tag,orgId,role,tok=SYS){const email=`${tag}-${sfx}@test.local`;const i=await api("POST",`/v1/organizations/${orgId}/invitations`,{token:tok,body:{email,role}});if(!i.j?.token){log("invite fail",tag,i.s,i.t);process.exit(1);}const g=await api("POST","/v1/auth/register",{body:{email,display_name:tag,password:PW,invitation_token:i.j.token}});await api("POST","/v1/invitations/accept",{token:g.j.access_token,body:{token:i.j.token}});return {t:g.j.access_token,id:g.j.user.id,email};}
const P={};
P.SYS={t:SYS,email:ADMIN_EMAIL};
const org=(await api("POST","/v1/organizations",{token:SYS,body:{name:"Matrix "+sfx}})); const O=org.j.id;
P.OWN=await mkUser("own",O,"admin");
log("transfer ownership to a regular user:",(await api("POST",`/v1/organizations/${O}/transfer-ownership`,{token:SYS,body:{user_id:P.OWN.id}})).s);
log("own's org role now:",(await api("GET","/v1/organizations",{token:P.OWN.t})).j.map(o=>o.name+":"+o.role).join(","));
P.ADM=await mkUser("adm",O,"admin",P.OWN.t); P.MEM=await mkUser("mem",O,"member",P.OWN.t); P.VIEW=await mkUser("view",O,"member",P.OWN.t);
P.GUEST=await mkUser("guest",boot.id,"member"); P.GUEST.email=P.GUEST.email; P.OUT=await mkUser("out",boot.id,"member"); P.APP=await mkUser("app",boot.id,"member");
log("app-admin flag:",(await api("PUT",`/v1/system/users/${P.APP.id}/app-admin`,{token:SYS,body:{enabled:true}})).s);
P.ANON={t:undefined};
const W=(await api("POST","/v1/workspaces",{token:P.OWN.t,body:{name:"Shared W",organization_id:O}})).j.workspace.id;
const R=(await api("POST","/v1/workspaces",{token:P.OWN.t,body:{name:"Restricted R",organization_id:O,access_policy:"restricted"}})).j.workspace.id;
log("viewer role set:",(await api("PUT",`/v1/workspaces/${W}/members`,{token:P.OWN.t,body:{email:P.VIEW.email,role:"viewer"}})).s);
{const gi=await api("POST",`/v1/workspaces/${R}/invitations`,{token:P.OWN.t,body:{email:P.GUEST.email,role:"member"}});log("guest invited to R:",gi.s,"accepted:",(await api("POST","/v1/invitations/accept",{token:P.GUEST.t,body:{token:gi.j.token}})).s);}
const mem=(await api("GET",`/v1/workspaces/${W}/members`,{token:P.OWN.t})).j; log("W members:",mem.map(m=>m.user.display_name+":"+m.role).join(", "));
const rmem=(await api("GET",`/v1/workspaces/${R}/members`,{token:P.OWN.t})).j; log("R members:",rmem.map(m=>m.user.display_name+":"+m.role).join(", "));
// targets
const art=(await api("POST",`/v1/workspaces/${W}/artifacts/text`,{token:P.OWN.t,body:{title:"Target note",content:"matrix target content"}})).j.id;
const card=(await api("POST",`/v1/workspaces/${W}/memory-cards`,{token:P.OWN.t,body:{title:"Target card",body_markdown:"x",source:"manual"}})).j.id;
const task=(await api("POST",`/v1/workspaces/${W}/tasks`,{token:P.OWN.t,body:{title:"Target task",priority:"high",status:"open"}})).j.id;
const rart=(await api("POST",`/v1/workspaces/${R}/artifacts/text`,{token:P.OWN.t,body:{title:"R note",content:"restricted content"}})).j.id;
await api("POST",`/v1/workspaces/${W}/index`,{token:P.OWN.t}); await new Promise(r=>setTimeout(r,2500));
const ALL=["SYS","OWN","ADM","MEM","VIEW","GUEST","APP","OUT","ANON"];
const rd=["SYS","OWN","ADM","MEM","VIEW"], wr=["SYS","OWN","ADM","MEM"], ad=["SYS","OWN","ADM"], ow=["OWN"];
const mk=async(p)=>(await api("POST",`/v1/workspaces/${W}/artifacts/text`,{token:P.OWN.t,body:{title:"tmp "+Math.random(),content:"tmp "+Math.random()}})).j.id;
const A=[
 // [group,label,expectedAllowed,fn(token,persona)->response,realTarget]
 ["Workspace read","list files",rd,t=>api("GET",`/v1/workspaces/${W}/artifacts`,{token:t})],
 ["Workspace read","open a file",rd,t=>api("GET",`/v1/artifacts/${art}`,{token:t})],
 ["Workspace read","search the workspace",rd,t=>api("POST",`/v1/workspaces/${W}/search`,{token:t,body:{query:"matrix"}})],
 ["Workspace read","global search (sees only own workspaces)",ALL.filter(x=>x!=="ANON"),t=>api("POST","/v1/search",{token:t,body:{query:"matrix"}})],
 ["Workspace read","list tasks",rd,t=>api("GET",`/v1/workspaces/${W}/tasks`,{token:t})],
 ["Workspace read","open a task",rd,t=>api("GET",`/v1/tasks/${task}`,{token:t})],
 ["Workspace read","open a memory card",rd,t=>api("GET",`/v1/memory-cards/${card}`,{token:t})],
 ["Workspace read","knowledge map",rd,t=>api("GET",`/v1/workspaces/${W}/knowledge-map`,{token:t})],
 ["Workspace read","health",rd,t=>api("GET",`/v1/workspaces/${W}/health`,{token:t})],
 ["Workspace read","review queue",rd,t=>api("GET",`/v1/workspaces/${W}/review`,{token:t})],
 ["Workspace read","file chunks (index view)",ad,t=>api("GET",`/v1/artifacts/${art}/chunks`,{token:t}),true],
 ["Workspace write","create a note",wr,t=>api("POST",`/v1/workspaces/${W}/artifacts/text`,{token:t,body:{title:"m "+Math.random(),content:"c "+Math.random()}})],
 ["Workspace write","rename a file",wr,t=>api("PUT",`/v1/artifacts/${art}`,{token:t,body:{title:"Target note"}})],
 ["Workspace write","delete a file",wr,async t=>api("DELETE",`/v1/artifacts/${await mk()}`,{token:t})],
 ["Workspace write","comment on a file",wr,t=>api("POST",`/v1/artifacts/${art}/comments`,{token:t,body:{body:"hello"}})],
 ["Workspace write","create a task",wr,t=>api("POST",`/v1/workspaces/${W}/tasks`,{token:t,body:{title:"t",priority:"high",status:"open"}})],
 ["Workspace write","edit a task",wr,t=>api("PUT",`/v1/tasks/${task}`,{token:t,body:{title:"Target task",priority:"high",status:"open"}})],
 ["Workspace write","create a memory card",wr,t=>api("POST",`/v1/workspaces/${W}/memory-cards`,{token:t,body:{title:"c "+Math.random(),body_markdown:"x",source:"manual"}})],
 ["Workspace write","edit a memory card",wr,t=>api("PUT",`/v1/memory-cards/${card}`,{token:t,body:{title:"Target card",body_markdown:"x",source:"manual"}})],
 ["Workspace write","create a folder",wr,t=>api("POST",`/v1/workspaces/${W}/folders`,{token:t,body:{name:"f"+Math.random().toString(36).slice(2,7)}})],
 ["Workspace write","list trash",wr,t=>api("GET",`/v1/workspaces/${W}/trash`,{token:t})],
 ["Workspace admin","list workspace members",ad,t=>api("GET",`/v1/workspaces/${W}/members`,{token:t})],
 ["Workspace admin","re-index the workspace",ad,t=>api("POST",`/v1/workspaces/${W}/index`,{token:t})],
 ["Workspace admin","export the workspace",ad,t=>api("GET",`/v1/workspaces/${W}/export`,{token:t})],
 ["Workspace admin","read workspace template settings",rd,t=>api("GET",`/v1/workspaces/${W}/template`,{token:t})],
 ["Workspace admin","change the color",ad,t=>api("PUT",`/v1/workspaces/${W}/color`,{token:t,body:{color:"#336699"}})],
 ["Workspace admin","invite to workspace",ad,t=>api("POST",`/v1/workspaces/${W}/invitations`,{token:t,body:{email:`inv-${Math.random().toString(36).slice(2,7)}@test.local`,role:"member"}})],
 ["Workspace owner","rename the workspace",ow,t=>api("PUT",`/v1/workspaces/${W}`,{token:t,body:{name:"Shared W"}})],
 ["Workspace owner","archive / unarchive",ow,t=>api("PUT",`/v1/workspaces/${W}/archive`,{token:t,body:{archived:false}})],
 ["Workspace owner","delete the workspace",ow,async t=>{const w=(await api("POST","/v1/workspaces",{token:P.OWN.t,body:{name:"del",organization_id:O}})).j.workspace.id;return api("DELETE",`/v1/workspaces/${w}`,{token:t});}],
 ["Workspace owner","assign the workspace admin role",ow,async t=>{const r=await api("PUT",`/v1/workspaces/${W}/members`,{token:t,body:{email:P.MEM.email,role:"admin"}});await api("PUT",`/v1/workspaces/${W}/members`,{token:P.OWN.t,body:{email:P.MEM.email,role:"member"}});return r;}],
 ["Organization","list organization members",rd,t=>api("GET",`/v1/organizations/${O}/members`,{token:t})],
 ["Organization","organization overview",rd,t=>api("GET",`/v1/organizations/${O}/overview`,{token:t})],
 ["Organization","list workspaces visible to me",ALL.filter(x=>x!=="ANON"),t=>api("GET","/v1/workspaces",{token:t})],
 ["Organization","invite to the organization",ad,t=>api("POST",`/v1/organizations/${O}/invitations`,{token:t,body:{email:`oi-${Math.random().toString(36).slice(2,7)}@test.local`,role:"member"}})],
 ["Organization","list invitations",ad,t=>api("GET",`/v1/organizations/${O}/invitations`,{token:t})],
 ["Organization","create a workspace",ad,async t=>{const r=await api("POST","/v1/workspaces",{token:t,body:{name:"cw "+Math.random().toString(36).slice(2,6),organization_id:O}});return r;}],
 ["Organization","set a member's organization role",ad,t=>api("PUT",`/v1/organizations/${O}/members`,{token:t,body:{email:P.MEM.email,role:"member"}})],
 ["Organization","rename the organization",ow,t=>api("PUT",`/v1/organizations/${O}`,{token:t,body:{name:"Matrix "+sfx}})],
 ["Organization","transfer ownership",ow,t=>api("POST",`/v1/organizations/${O}/transfer-ownership`,{token:t,body:{user_id:"00000000-0000-0000-0000-000000000000"}}),false],
 ["Organization","organization templates (write)",ad,t=>api("GET",`/v1/organizations/${O}/templates/x/versions`,{token:t}),false],
 ["Restricted workspace R","list files",["SYS","OWN","GUEST"],t=>api("GET",`/v1/workspaces/${R}/artifacts`,{token:t})],
 ["Restricted workspace R","open a file",["SYS","OWN","GUEST"],t=>api("GET",`/v1/artifacts/${rart}`,{token:t})],
 ["Restricted workspace R","create a note",["SYS","OWN","GUEST"],t=>api("POST",`/v1/workspaces/${R}/artifacts/text`,{token:t,body:{title:"r "+Math.random(),content:"r "+Math.random()}})],
 ["Restricted workspace R","list its members",["SYS","OWN"],t=>api("GET",`/v1/workspaces/${R}/members`,{token:t})],
 ["System","list users",["SYS","APP"],t=>api("GET","/v1/system/users",{token:t})],
 ["System","server overview",["SYS","APP"],t=>api("GET","/v1/system/overview",{token:t})],
 ["System","audit log",["SYS","APP"],t=>api("GET","/v1/system/audit",{token:t})],
 ["System","list all tokens",["SYS"],t=>api("GET","/v1/system/tokens",{token:t})],
 ["System","run maintenance",["SYS","APP"],t=>api("POST","/v1/system/maintenance/run",{token:t})],
 ["System","make someone system admin",["SYS"],t=>api("PUT",`/v1/system/users/${P.OUT.id}/system-admin`,{token:t,body:{enabled:false}})],
 ["System","make someone app admin",["SYS"],t=>api("PUT",`/v1/system/users/${P.OUT.id}/app-admin`,{token:t,body:{enabled:false}})],
 ["System","CAIRN administration view",["SYS","OWN","ADM","APP"],t=>api("GET","/v1/cairn/admin",{token:t})],
 ["Account","read my profile",ALL.filter(x=>x!=="ANON"),t=>api("GET","/v1/profile",{token:t})],
 ["Account","create a personal token",ALL.filter(x=>x!=="ANON"),t=>api("POST","/v1/profile/tokens",{token:t,body:{name:"m",scope:"read",expires_in_days:7}})],
];
const rows=[]; const bad=[];
for (const [group,label,exp,fn,real] of A) {
  const cells={};
  for (const k of ALL) {
    const r=await fn(P[k].t,k);
    const denied = r.s===401||r.s===403||(r.s===404&&real!==false)||(r.s===400&&/Only organization|not allowed|cannot/i.test(r.t));
    cells[k]={s:r.s,allowed:!denied};
    const want=exp.includes(k);
    if (want===denied||r.s>=500) bad.push({group,label,persona:k,expected:want?"allow":"deny",status:r.s,body:r.t.slice(0,140)});
  }
  rows.push({group,label,exp,cells});
}
fs.writeFileSync("matrix.json",JSON.stringify({rows,bad},null,1));
const sym=c=>c.allowed?"✓":"·";
let out="| Action | "+ALL.join(" | ")+" |\n|---|"+ALL.map(()=>":-:").join("|")+"|\n"; let g="";
for(const r of rows){ if(r.group!==g){g=r.group;out+=`| **${g}** |${ALL.map(()=>"").join("|")}|\n`;} out+=`| ${r.label} | ${ALL.map(k=>sym(r.cells[k])).join(" | ")} |\n`; }
fs.writeFileSync("matrix.md",out); console.log(out);
console.log("MISMATCHES vs intended:",bad.length); bad.forEach(b=>console.log(JSON.stringify(b)));
if (bad.length) process.exitCode = 1;
