import { api, log } from "./lib.mjs";
let r=await api("POST","/v1/setup/admin",{body:{code:"SETUPCODE12345",email:"admin@test.local",display_name:"Admin",password:"Correct-Horse-Battery-9"}}); log("admin",r.s);
const T=r.j.access_token; r=await api("POST","/v1/setup/complete",{token:T}); log("complete",r.s,r.t);
