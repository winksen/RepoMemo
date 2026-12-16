import { api, ADMIN_EMAIL, PW } from "./lib.mjs";
import fs from "node:fs";
const c=JSON.parse(fs.readFileSync(new URL("../../collections/RepoMemo.postman_collection.json", import.meta.url),"utf8"));
const A=(await api("POST","/v1/auth/login",{body:{email:ADMIN_EMAIL,password:PW}})).j.access_token;
const uuid=()=>crypto.randomUUID();
const reqs=[]; (function walk(i){ if(i.item) return i.item.forEach(walk); reqs.push(i.request); })(c);
const skip=/environment|restart|shutdown|logout-all|\/auth\/|setup|webhooks|events|stream|import|\/system\/(users|tokens)|backups\/(restore)|password/;
const out=[]; let n=0;
for(const r of reqs){
  let path=(r.url.raw||"").replace("{{baseUrl}}","").split("?")[0].replace(/\{\{[a-zA-Z]+\}\}/g,()=>uuid());
  if(skip.test(path)) continue;
  let body; try{ body=r.body?.raw?JSON.parse(r.body.raw):undefined;}catch{}
  const res=await api(r.method,path,{token:A,body:r.method==="GET"||r.method==="DELETE"?undefined:(body??{})}).catch(e=>({s:0,t:String(e)}));
  n++; if(res.s>=500||res.s===0) out.push(`${res.s} ${r.method} ${path.replace(/[0-9a-f]{8}-[0-9a-f-]{27}/g,"{id}")}  ${res.t.slice(0,90)}`);
}
console.log("requests sent:",n,"5xx:",out.length); out.forEach(x=>console.log(x));
if (out.length) process.exitCode = 1;
