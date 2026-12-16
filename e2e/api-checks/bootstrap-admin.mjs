import { api, log, ADMIN_EMAIL, PW, SETUP_CODE } from "./lib.mjs";
let r=await api("POST","/v1/setup/admin",{body:{code:SETUP_CODE,email:ADMIN_EMAIL,display_name:"Admin",password:PW}}); log("admin",r.s);
if (r.s >= 300) { log("The server was set up already, or the code is wrong:", r.t); process.exit(1); }
const T=r.j.access_token; r=await api("POST","/v1/setup/complete",{token:T}); log("complete",r.s,r.t);
