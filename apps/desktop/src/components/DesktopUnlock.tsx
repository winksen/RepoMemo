import { useState, type FormEvent } from "react";
import { localServer } from "../lib/desktop";
import { apiMessage } from "../web/format";
import { AuthFrame } from "./AuthFrame";
import { Button } from "./ui/button";
import { Field } from "./ui/field";
import { Input } from "./ui/input";
import { showToast } from "./ui/toast";

/** The app's lock (V0.11.254): the password asked for before this computer signs in. */
export function DesktopUnlock({ onUnlocked }: { onUnlocked: () => void }) {
  const [password, setPassword] = useState("");
  const [busy, setBusy] = useState(false);

  async function unlock(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setBusy(true);
    try {
      if ((await localServer.signIn(password)) === "signed-in") onUnlocked();
    } catch (error) {
      showToast("error", typeof error === "string" ? error : apiMessage(error, "RepoMemo could not be unlocked."));
    } finally {
      setBusy(false);
    }
  }

  return (
    <AuthFrame copy="Your work is on this computer." eyebrow="Desktop app" formLabel="Unlock RepoMemo" introLabel="RepoMemo desktop" title="RepoMemo is locked." trust={[]}>
      <div className="shared-auth-heading">
        <p className="shared-eyebrow">Locked</p>
        <h2>Enter your password</h2>
      </div>
      <form className="shared-auth-form" onSubmit={unlock}>
        <Field label="Password" required><Input autoComplete="current-password" autoFocus onChange={(event) => setPassword(event.target.value)} type="password" value={password} /></Field>
        <Button busy={busy} disabled={!password} type="submit" variant="main">Unlock</Button>
      </form>
    </AuthFrame>
  );
}
