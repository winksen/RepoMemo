import { api, log, B } from "./lib.mjs";
const PW="Correct-Horse-Battery-9";
const A=(await api("POST","/v1/auth/login",{body:{email:"admin@test.local",password:PW}})).j.access_token;
const org=(await api("POST","/v1/organizations",{token:A,body:{name:"S4 "+Date.now()}})).j;
const ws=(await api("POST","/v1/workspaces",{token:A,body:{name:"W",organization_id:org.id}})).j.workspace.id;
const ws2=(await api("POST","/v1/workspaces",{token:A,body:{name:"W-hidden-name",organization_id:org.id}})).j.workspace.id;
await api("POST",`/v1/workspaces/${ws2}/artifacts/text`,{token:A,body:{title:"hidden",content:"HIDDENWORD content"}});
await api("POST",`/v1/workspaces/${ws2}/index`,{token:A});
for (const [name,type,data] of [["a.exe","application/x-msdownload","MZ..."],["page.html","text/html","<script>alert(1)</script>"],["x.svg","image/svg+xml","<svg onload=alert(1)/>"],["..\\..\\evil.txt","text/plain","hi"],["con.txt","text/plain","hi"],["a".repeat(300)+".txt","text/plain","hi"],["","text/plain","hi"]]) {
  const up=await api("POST",`/v1/workspaces/${ws}/artifacts/upload`,{token:A,raw:data,headers:{"x-repomemo-filename":encodeURIComponent(name),"content-type":type}});
  let ct="-",csp="-",disp="-"; if(up.j?.id){const f=await fetch(B+`/v1/artifacts/${up.j.id}/file`,{headers:{authorization:"Bearer "+A}}); ct=f.headers.get("content-type"); csp=f.headers.get("content-security-policy"); disp=f.headers.get("content-disposition");}
  log("UPLOAD",JSON.stringify(name.slice(0,20)),"->",up.s,up.j?.path??up.t.slice(0,90),"| served as:",ct,"| disp:",disp,"| csp:",csp?.slice(0,40));
}
const k=(await api("POST","/v1/profile/tokens",{token:A,body:{name:"lim",scope:"read",expires_in_days:7}})).j;
await api("PUT",`/v1/profile/tokens/${k.token.id}/workspaces`,{token:A,body:{workspace_ids:[ws]}});
const s=await api("POST","/v1/search",{token:k.secret,body:{query:"HIDDENWORD"}}); log("LIMITED TOKEN global search for hidden ws word ->",s.s,s.t.slice(0,160));
const d=await api("GET","/v1/dashboard",{token:k.secret}); log("LIMITED TOKEN dashboard workspaces:",d.j?.workspaces?.length,"(allowed: 1)");
const o=await api("GET","/v1/workspaces",{token:k.secret}); log("LIMITED TOKEN workspace list:",o.j?.length);
const ov=await api("GET",`/v1/organizations/${org.id}/overview`,{token:k.secret}); log("LIMITED TOKEN org overview ->",ov.s,ov.t.slice(0,300));
const mm=await api("GET","/v1/memory-cards/search",{token:k.secret}); 
const ev=await api("GET",`/v1/organizations/${org.id}/members`,{token:k.secret}); log("LIMITED TOKEN org members ->",ev.s);
