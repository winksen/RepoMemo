// Two-step sign-in through the API (V0.11.440): enroll, sign in with a computed code and with a recovery code, reuse each,
// and an administrator's reset, each answering as the API guide says. Exits non-zero when one does not.
import { createHmac } from "node:crypto";
import { api, check, log, ADMIN_EMAIL, PW } from "./lib.mjs";

/** RFC 6238 with SHA-1, six digits, 30-second steps: what an authenticator app computes. */
function totp(secret, step) {
  const alphabet = "ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
  let bits = "";
  for (const character of secret.replace(/=+$/, "").toUpperCase()) bits += alphabet.indexOf(character).toString(2).padStart(5, "0");
  const key = Buffer.from(bits.match(/.{8}/g).map((byte) => parseInt(byte, 2)));
  const counter = Buffer.alloc(8);
  counter.writeBigUInt64BE(BigInt(step));
  const mac = createHmac("sha1", key).update(counter).digest();
  const offset = mac[mac.length - 1] & 0xf;
  return String((mac.readUInt32BE(offset) & 0x7fffffff) % 1_000_000).padStart(6, "0");
}
const step = () => Math.floor(Date.now() / 30_000);

const sfx = Date.now().toString(36);
const admin = (await api("POST", "/v1/auth/login", { body: { email: ADMIN_EMAIL, password: PW } })).j.access_token;
const org = (await api("POST", "/v1/organizations", { token: admin, body: { name: "Two-step " + sfx } })).j.id;
const email = `twostep-${sfx}@test.local`;
const invitation = await api("POST", `/v1/organizations/${org}/invitations`, { token: admin, body: { email, role: "member" } });
const made = await api("POST", "/v1/auth/register", { body: { email, display_name: "Two-step", password: PW, invitation_token: invitation.j.token } });
const session = made.j.access_token;
const userId = made.j.user.id;
const signIn = (mfa_code) => api("POST", "/v1/auth/login", { body: { email, password: PW, ...(mfa_code ? { mfa_code } : {}) } });

const started = await api("POST", "/v1/profile/mfa/start", { token: session });
check("M1", "enrollment starts with a secret and an otpauth address", started.s === 200 && !!started.j?.secret && started.j.otpauth_url?.startsWith("otpauth://totp/"), started.s + " " + started.t);
const secret = started.j.secret;
const now = step();
let r = await api("POST", "/v1/profile/mfa/confirm", { token: session, body: { code: "000000" === totp(secret, now) ? "111111" : "000000" } });
check("M2", "a wrong first code does not turn it on", r.s === 400 || r.s === 401, r.s + " " + r.t);
r = await api("POST", "/v1/profile/mfa/confirm", { token: session, body: { code: totp(secret, now) } });
const recovery = r.j?.recovery_codes ?? [];
check("M3", "the first right code turns it on and gives ten recovery codes", r.s === 200 && recovery.length === 10, r.s + " " + r.t);

r = await signIn();
check("M4", "a password alone is refused with mfa_required", r.s === 403 && r.j?.error?.code === "mfa_required", r.s + " " + r.t);
const next = totp(secret, now + 1);
r = await signIn(next);
check("M5", "a computed code signs in", r.s === 200 && !!r.j?.access_token, r.s + " " + r.t);
r = await signIn(next);
check("M6", "the same code is refused the second time", r.s === 401 || r.s === 403, r.s + " " + r.t);
r = await signIn(recovery[0]);
check("M7", "a recovery code signs in", r.s === 200, r.s + " " + r.t);
r = await signIn(recovery[0]);
check("M8", "a used recovery code is refused", r.s === 401 || r.s === 403, r.s + " " + r.t);
r = await api("GET", "/v1/profile/mfa", { token: session });
check("M9", "nine recovery codes remain", r.j?.recovery_codes_remaining === 9, r.t);

r = await api("POST", `/v1/system/users/${userId}/mfa-reset`, { token: session });
check("M10", "a person cannot reset their own two-step sign-in as an administrator", r.s === 401 || r.s === 403, r.s + " " + r.t);
r = await api("POST", `/v1/system/users/${userId}/mfa-reset`, { token: admin });
check("M11", "an administrator resets it", r.s >= 200 && r.s < 300, r.s + " " + r.t);
r = await signIn();
check("M12", "after the reset a password alone signs in", r.s === 200, r.s + " " + r.t);
log("two-step checks done");
