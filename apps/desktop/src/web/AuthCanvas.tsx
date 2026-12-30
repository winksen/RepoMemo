import { type FormEvent, useEffect, useState } from "react";
import { ChatCircleTextIcon as ChatCircleText, MagnifyingGlassIcon as MagnifyingGlass, UsersIcon as Users } from "@phosphor-icons/react";
import { DesktopServerNote } from "../components/DesktopServerNote";
import { type Instance, SharedApiError, fetchInstance, fetchSignInProvider, loginSharedUser, requestPasswordResetMail, signUpSharedUser, startProviderFlow } from "../lib/sharedApi";
import { Button } from "../components/ui/button";
import { Dialog, DialogCancel } from "../components/ui/dialog";
import { Field } from "../components/ui/field";
import { SegmentedControl } from "../components/ui/segmented-control";
import { Input } from "../components/ui/input";
import { Toast, showToast } from "../components/ui/toast";
import { ProviderSignIn } from "../components/ProviderSignIn";
import { AuthFrame } from "../components/AuthFrame";
import { type AuthMode } from "./constants";
import { apiMessage } from "./format";
import { navigate } from "./router";
import { ICON_SIZE } from "../components/ui/icon";

export function AuthCanvas({
  apiAvailable,
  initialMode,
  initialError,
  onAuthenticated,
  setupPending = false,
}: {
  apiAvailable: boolean | null;
  initialMode: AuthMode;
  initialError: string | null;
  onAuthenticated: (token: string) => void;
  /** The server's setup is not finished: only its system administrator can sign in to complete it. */
  setupPending?: boolean;
}) {
  const [mode, setMode] = useState<AuthMode>(setupPending ? "sign-in" : initialMode);
  const [displayName, setDisplayName] = useState("");
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const [isSubmitting, setIsSubmitting] = useState(false);
  const [error, setError] = useState<string | null>(initialError);
  const [forgotOpen, setForgotOpen] = useState(false);
  const [forgotEmail, setForgotEmail] = useState("");
  const [isSendingLink, setIsSendingLink] = useState(false);
  const [needsCode, setNeedsCode] = useState(false);
  const [mfaCode, setMfaCode] = useState("");
  const [provider, setProvider] = useState<string | null>(null);
  const [enforced, setEnforced] = useState(false);
  const [breakGlass, setBreakGlass] = useState(false);
  const [instance, setInstance] = useState<Instance | null>(null);

  useEffect(() => { void fetchSignInProvider().then((answer) => { setProvider(answer.name); setEnforced(answer.enforced); }).catch(() => setProvider(null)); }, []);
  useEffect(() => { void fetchInstance().then(setInstance).catch(() => undefined); }, []);
  // Enforced provider sign-in: the password form is only a break-glass door for administrators.
  const passwordHidden = enforced && !breakGlass && !setupPending;

  useEffect(() => {
    setMode(setupPending ? "sign-in" : initialMode);
    setError(initialError);
  }, [initialError, initialMode, setupPending]);

  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setIsSubmitting(true);
    setError(null);
    try {
      if (mode === "sign-up") {
        const answer = await signUpSharedUser({ email, displayName, password });
        if ("session" in answer) {
          onAuthenticated(answer.session.access_token);
        } else {
          // The server answers the same for every address: sign in next.
          showToast("success", answer.message);
          setPassword("");
          navigate("/login");
          setMode("sign-in");
        }
        return;
      }
      const response = await loginSharedUser({ email, password, ...(needsCode && mfaCode.trim() ? { mfa_code: mfaCode.trim() } : {}) });
      onAuthenticated(response.access_token);
    } catch (requestError) {
      // The password was right; the account also needs its second factor.
      if (requestError instanceof SharedApiError && requestError.code === "mfa_required") { setNeedsCode(true); setMfaCode(""); }
      setError(apiMessage(requestError));
    } finally {
      setIsSubmitting(false);
    }
  }

  async function sendResetLink() {
    if (!forgotEmail.trim()) { showToast("error", "Enter your email address."); return; }
    setIsSendingLink(true);
    try {
      const answer = await requestPasswordResetMail(forgotEmail.trim());
      showToast("success", answer.message);
      setForgotOpen(false);
    } catch (requestError) {
      showToast("error", apiMessage(requestError));
    } finally {
      setIsSendingLink(false);
    }
  }

  const signingIn = mode === "sign-in";

  return (
    <AuthFrame
      aside={instance && (instance.logo || instance.name || instance.description) ? <div className="shared-instance">
        {instance.logo ? <img alt="" src={instance.logo} /> : null}
        <div>
          {instance.name ? <h2>{instance.name}</h2> : null}
          {instance.description ? <p>{instance.description}</p> : null}
        </div>
      </div> : null}
      copy="Keep your team's files, decisions and notes in one place, and get answers that show where they come from."
      formLabel="Account access"
      introLabel="About RepoMemo"
      slogan="Evidence for All"
      trust={[
        { icon: <MagnifyingGlass size={ICON_SIZE.md} />, title: "Find it fast", text: "Search everything your team has saved." },
        { icon: <ChatCircleText size={ICON_SIZE.md} />, title: "Answers with sources", text: "Ask a question and check where the answer comes from." },
        { icon: <Users size={ICON_SIZE.md} />, title: "Work together", text: "Share notes, tasks and decisions with your team." },
      ]}
    >
      {setupPending || enforced ? null : <SegmentedControl aria-label="Account action" fill onValueChange={(next) => { navigate(next === "sign-in" ? "/login" : "/register"); setMode(next); setError(null); }} options={[{ label: "Sign in", value: "sign-in" }, { label: "Create account", value: "sign-up" }]} value={mode} />}
      <div className="shared-auth-heading">
        <h2>{setupPending ? "Finish setup" : signingIn ? "Welcome back" : "Create your account"}</h2>
        <p>{setupPending ? "Sign in with the administrator account to finish setting up RepoMemo." : signingIn ? "Sign in to continue to RepoMemo." : "Enter your details to get started."}</p>
      </div>
      {signingIn && provider ? <ProviderSignIn label={`Continue with ${provider}`} onDone={(session) => onAuthenticated(session.access_token)} start={() => startProviderFlow()} /> : null}
      {passwordHidden ? <p className="shared-auth-hint">Sign in with {provider} to continue. <Button className="shared-link-button" onClick={() => setBreakGlass(true)} type="button" variant="secondary">Administrator sign-in</Button></p> : <form className="shared-auth-form" onSubmit={submit}>
        {mode === "sign-up" ? <Field label="Name" required><Input autoComplete="name" onChange={(event) => setDisplayName(event.target.value)} placeholder="Ada Lovelace" value={displayName} /></Field> : null}
        <Field label="Email" required><Input autoComplete="email" onChange={(event) => setEmail(event.target.value)} placeholder="you@company.com" type="email" value={email} /></Field>
        <Field label="Password" required><Input autoComplete={signingIn ? "current-password" : "new-password"} minLength={12} onChange={(event) => setPassword(event.target.value)} placeholder={signingIn ? undefined : "At least 12 characters"} type="password" value={password} /></Field>
        {signingIn ? <div className="shared-auth-forgot"><Button className="shared-link-button" onClick={() => { setForgotEmail(email); setForgotOpen(true); }} type="button" variant="secondary">Forgot password?</Button></div> : null}
        {signingIn && needsCode ? <Field label="Authentication code" hint="From your authenticator app, or one of your recovery codes." required><Input autoComplete="one-time-code" autoFocus onChange={(event) => setMfaCode(event.target.value)} value={mfaCode} /></Field> : null}
        <Button busy={isSubmitting} type="submit" variant="main">{signingIn ? "Sign in" : "Create account"}</Button>
      </form>}
      <Toast kind="error" message={error ?? (apiAvailable === false ? "Can't reach the server. Try again in a moment." : null)} />
      {signingIn ? null : <p className="shared-auth-hint">Invited by a teammate? Open your invitation link instead.</p>}
      <DesktopServerNote signedIn={false} />
      <Dialog
        description="We'll email you a link to reset it. Nothing arriving? Ask your administrator."
        footer={<>
          <DialogCancel onClick={() => setForgotOpen(false)} />
          <Button busy={isSendingLink} type="submit" variant="main">Send reset link</Button>
        </>}
        onClose={() => setForgotOpen(false)}
        onSubmit={() => void sendResetLink()}
        open={forgotOpen}
        title="Reset your password"
      >
        <Field label="Email" required><Input autoComplete="email" onChange={(event) => setForgotEmail(event.target.value)} placeholder="you@company.com" type="email" value={forgotEmail} /></Field>
      </Dialog>
    </AuthFrame>
  );
}
