import { api, log, B } from "./lib.mjs";
const PW="Correct-Horse-Battery-9";
const A=(await api("POST","/v1/auth/login",{body:{email:"admin@test.local",password:PW}})).j.access_token;
const org=(await api("POST","/v1/organizations",{token:A,body:{name:"S3 "+Date.now()}})).j;
const ws=(await api("POST","/v1/workspaces",{token:A,body:{name:"W",organization_id:org.id}})).j.workspace.id;
// duplicate content, different titles
const x=await api("POST",`/v1/workspaces/${ws}/artifacts/text`,{token:A,body:{title:"Alpha title",content:"same body text"}});
const y=await api("POST",`/v1/workspaces/${ws}/artifacts/text`,{token:A,body:{title:"Beta title",content:"same body text"}});
log("DUP same content/different title: ids equal?",x.j.id===y.j.id,"| titles:",x.j.title,"/",y.j.title,"| statuses",x.s,y.s);
const list=await api("GET",`/v1/workspaces/${ws}/artifacts`,{token:A}); log("  artifacts in workspace:",list.j.length, list.j.map(a=>a.title));
// optimistic locking on tasks
const t=(await api("POST",`/v1/workspaces/${ws}/tasks`,{token:A,body:{title:"T",priority:"high",status:"open"}})).j;
const u1=await api("PUT","/v1/tasks/"+t.id,{token:A,body:{title:"T1",priority:"high",status:"open",expected_version:1}});
const u2=await api("PUT","/v1/tasks/"+t.id,{token:A,body:{title:"T2-stale",priority:"high",status:"open",expected_version:1}});
log("LOCK task: first",u1.s,"stale second",u2.s,u2.t.slice(0,120));
// export/import round trip
const ex=await fetch(B+`/v1/workspaces/${ws}/export`,{headers:{authorization:"Bearer "+A}}); const buf=Buffer.from(await ex.arrayBuffer());
log("EXPORT:",ex.status,buf.length,"bytes",ex.headers.get("content-type"));
const dry=await api("POST",`/v1/workspaces/import?organization_id=${org.id}&dry_run=true`,{token:A,raw:buf,headers:{"content-type":"application/gzip"}}); log("IMPORT dry-run:",dry.s,dry.t.slice(0,200));
const imp=await api("POST",`/v1/workspaces/import?organization_id=${org.id}&name=Imported`,{token:A,raw:buf,headers:{"content-type":"application/gzip"}}); log("IMPORT:",imp.s,imp.t.slice(0,200));
const junk=await api("POST",`/v1/workspaces/import?organization_id=${org.id}`,{token:A,raw:Buffer.from("not an archive"),headers:{"content-type":"application/gzip"}}); log("IMPORT garbage:",junk.s,junk.t.slice(0,160));
// rename + unicode normalisation / control chars
const rn=await api("PUT","/v1/artifacts/"+x.j.id,{token:A,body:{title:"line1\nline2\u0007"}}); log("RENAME with control chars:",rn.s,JSON.stringify(rn.j?.title));
// upload content types
for (const [name,type,data] of [["a.exe","application/x-msdownload","MZ..."],["page.html","text/html","<script>alert(1)</script>"],["x.svg","image/svg+xml","<svg onload=alert(1)/>"]]) {
  const up=await api("POST",`/v1/workspaces/${ws}/artifacts/upload`,{token:A,raw:`--b\r\nContent-Disposition: form-data; name="file"; filename="${name}"\r\nContent-Type: ${type}\r\n\r\n${data}\r\n--b--\r\n`,headers:{"content-type":"multipart/form-data; boundary=b"}});
  let ct="-",csp="-",disp="-"; if(up.j?.id){const f=await fetch(B+`/v1/artifacts/${up.j.id}/file`,{headers:{authorization:"Bearer "+A}}); ct=f.headers.get("content-type"); csp=f.headers.get("content-security-policy"); disp=f.headers.get("content-disposition");}
  log("UPLOAD",name,"->",up.s,"| served as:",ct,"| disposition:",disp,"| csp:",csp);
}
// login cookie / headers
const lg=await fetch(B+"/v1/auth/login",{method:"POST",headers:{"content-type":"application/json"},body:JSON.stringify({email:"admin@test.local",password:PW})}); log("LOGIN set-cookie:",lg.headers.get("set-cookie")?.replace(/=[^;]+/,"=<v>"));
// token workspace limit with admin
const k=(await api("POST","/v1/profile/tokens",{token:A,body:{name:"lim",scope:"write",expires_in_days:7}})).j;
const ws2=(await api("POST","/v1/workspaces",{token:A,body:{name:"W-other",organization_id:org.id}})).j.workspace.id;
await api("PUT",`/v1/profile/tokens/${k.token.id}/workspaces`,{token:A,body:{workspace_ids:[ws]}});
log("TOKEN limited: other ws read ->",(await api("GET",`/v1/workspaces/${ws2}/artifacts`,{token:k.secret})).s,"; allowed ws ->",(await api("GET",`/v1/workspaces/${ws}/artifacts`,{token:k.secret})).s,"; search all ->",(await api("POST","/v1/search",{token:k.secret,body:{query:"same"}})).t.slice(0,100));
log("TOKEN limited: org-level listing ->",(await api("GET","/v1/organizations",{token:k.secret})).s,"; dashboard ->",(await api("GET","/v1/dashboard",{token:k.secret})).t.slice(0,120));
// registration enumeration
log("FORGOT unknown vs known:",JSON.stringify((await api("POST","/v1/auth/forgot-password",{body:{email:"nobody@test.local"}})).j),JSON.stringify((await api("POST","/v1/auth/forgot-password",{body:{email:"admin@test.local"}})).j));
