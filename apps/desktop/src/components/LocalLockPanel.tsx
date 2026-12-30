// Profile › App lock, in the personal edition only (V0.11.254).
import { useEffect, useState, type FormEvent } from "react";
import { LockKeyIcon as LockKey } from "@phosphor-icons/react";
import { desktopServer } from "../lib/desktop";
import { platform } from "../lib/platform";
import { request } from "../lib/sharedApi";
import { apiMessage } from "../web/format";
import { Button } from "./ui/button";
import { Field } from "./ui/field";
import { Input } from "./ui/input";
import { PanelHeading } from "./ui/panel-heading";
import { showToast } from "./ui/toast";

export function LocalLockPanel({ accessToken }: { accessToken: string }) {
  const [enabled, setEnabled] = useState<boolean | null>(null);
  const [current, setCurrent] = useState("");
  const [password, setPassword] = useState("");
  const [busy, setBusy] = useState(false);
  useEffect(() => {
    if (!platform.choosesServer) return;
    let cancelled = false;
    Promise.resolve()
      .then(() => desktopServer.mode())
      .then((mode) => (mode === "local" ? request<{ enabled: boolean }>("/v1/local/lock", {}, accessToken) : null))
      .then((status) => { if (status && !cancelled) setEnabled(status.enabled); }, () => undefined);
    return () => { cancelled = true; };
  }, [accessToken]);
  if (enabled === null) return null;

  async function save(next: string | null) {
    setBusy(true);
    try {
      const status = await request<{ enabled: boolean }>("/v1/local/lock", { method: "PUT", body: JSON.stringify({ password: next, current_password: current || null }) }, accessToken);
      setEnabled(status.enabled);
      setCurrent("");
      setPassword("");
      showToast("success", status.enabled ? "RepoMemo asks for this password when it opens." : "The lock is off.");
    } catch (error) {
      showToast("error", apiMessage(error, "The lock could not be changed."));
    } finally {
      setBusy(false);
    }
  }

  function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    void save(password);
  }

  return (
    <section className="shared-profile-panel">
      <PanelHeading description={enabled ? "on" : "off"} icon={LockKey} title="App lock" />
      <p className="shared-muted-copy">Ask for a password when RepoMemo opens.</p>
      <form onSubmit={submit}>
        {enabled ? <Field label="Current password" required><Input autoComplete="current-password" onChange={(event) => setCurrent(event.target.value)} type="password" value={current} /></Field> : null}
        <Field label={enabled ? "New password" : "Password"} required><Input autoComplete="new-password" minLength={12} onChange={(event) => setPassword(event.target.value)} placeholder="At least 12 characters" type="password" value={password} /></Field>
        <Button busy={busy} disabled={password.length < 12 || (enabled && !current)} type="submit" variant="secondary">{enabled ? "Change password" : "Turn on"}</Button>
        {enabled ? <Button disabled={busy || !current} onClick={() => void save(null)} type="button" variant="secondary">Turn off</Button> : null}
      </form>
    </section>
  );
}
