// Move to a team server (V0.11.258), on a workspace of the personal edition: sign in there, see what the import would do,
// then import it and archive the copy here with a note saying where it went.
import { useState, type FormEvent } from "react";
import { teamMove, type TeamSignIn } from "../lib/desktop";
import { createSharedTextArtifact } from "../lib/sharedApi";
import { useLocalMode } from "../lib/useLocalMode";
import type { ArchiveImportReport } from "../types";
import { apiMessage, formatBytes } from "../web/format";
import { Button } from "./ui/button";
import { Dialog, DialogCancel } from "./ui/dialog";
import { Dropdown } from "./ui/dropdown";
import { Field } from "./ui/field";
import { Input } from "./ui/input";
import { showToast } from "./ui/toast";

const reason = (error: unknown, otherwise: string) => (typeof error === "string" ? error : apiMessage(error, otherwise));

export function MoveWorkspace({ accessToken, onMoved, workspaceId, workspaceName }: { accessToken: string; onMoved: () => void; workspaceId: string; workspaceName: string }) {
  const local = useLocalMode();
  const [open, setOpen] = useState(false);
  const [server, setServer] = useState("");
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const [code, setCode] = useState("");
  const [team, setTeam] = useState<TeamSignIn | null>(null);
  const [organization, setOrganization] = useState("");
  const [report, setReport] = useState<ArchiveImportReport | null>(null);
  const [busy, setBusy] = useState(false);
  if (!local) return null;
  const signedIn = team !== null && !team.needs_code;
  const chosen = organization || team?.organizations[0]?.id || "";

  function close() {
    if (busy) return;
    setOpen(false);
    setTeam(null);
    setReport(null);
    setPassword("");
    setCode("");
    void teamMove.end().catch(() => undefined);
  }

  async function work(task: () => Promise<void>, otherwise: string) {
    setBusy(true);
    try { await task(); }
    catch (error) { showToast("error", reason(error, otherwise)); }
    finally { setBusy(false); }
  }

  function signIn(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    void work(async () => {
      const result = await teamMove.signIn(server, email, password, code.trim() || null);
      setTeam(result);
      if (!result.needs_code) { setPassword(""); setCode(""); }
    }, "Signing in did not work.");
  }

  const check = () => work(async () => setReport(await teamMove.check(workspaceId, accessToken, chosen)), "The workspace could not be checked.");

  const move = () => work(async () => {
    await teamMove.send(chosen);
    const name = team?.organizations.find((item) => item.id === chosen)?.name ?? "";
    const address = team?.origin ?? server;
    // Written before the workspace is archived, which makes it read-only.
    await createSharedTextArtifact(accessToken, workspaceId, {
      title: "Moved to a team server",
      content: `# Moved to a team server\n\n${workspaceName} was copied to ${address}, in the organization ${name}, on ${new Date().toLocaleDateString()}. Work on it there.\n`,
    }).catch(() => undefined);
    onMoved();
    showToast("success", `${workspaceName} is now on ${address}.`);
    setOpen(false);
    setTeam(null);
    setReport(null);
    await teamMove.end().catch(() => undefined);
  }, "The workspace could not be moved. Nothing changed here.");

  const footer = !signedIn
    ? <><DialogCancel onClick={close} /><Button busy={busy} form="rm-move-sign-in" type="submit" variant="main">Sign in</Button></>
    : !report
      ? <><DialogCancel onClick={close} /><Button busy={busy} disabled={!chosen} onClick={() => void check()} type="button" variant="main">Check</Button></>
      : <><DialogCancel onClick={close} /><Button busy={busy} disabled={!report.ok} onClick={() => void move()} type="button" variant="main">Move</Button></>;

  return (
    <div className="shared-danger-row">
      <div><h3 className="shared-part-title">Move to a team server</h3><p className="shared-muted-copy">Copies the workspace to a server your team uses, then archives it on this computer.</p></div>
      <Button className="shared-danger-action" onClick={() => setOpen(true)} type="button" variant="secondary">Move to a team server…</Button>
      {open ? (
        <Dialog footer={footer} onClose={close} open title="Move to a team server">
          {!signedIn ? (
            <form id="rm-move-sign-in" onSubmit={signIn}>
              <Field label="Server address" required><Input onChange={(event) => setServer(event.target.value)} placeholder="https://repomemo.example.com" value={server} /></Field>
              <Field label="Email" required><Input autoComplete="username" onChange={(event) => setEmail(event.target.value)} type="email" value={email} /></Field>
              <Field label="Password" required><Input autoComplete="current-password" onChange={(event) => setPassword(event.target.value)} type="password" value={password} /></Field>
              {team?.needs_code ? <Field hint="From your authenticator app." label="Code" required><Input autoComplete="one-time-code" autoFocus onChange={(event) => setCode(event.target.value)} value={code} /></Field> : null}
            </form>
          ) : !report ? (
            team.organizations.length
              ? <Field label="Organization"><Dropdown aria-label="Organization to move the workspace into" onValueChange={setOrganization} options={team.organizations.map((item) => ({ label: item.name, value: item.id }))} value={chosen} /></Field>
              : <p className="shared-muted-copy">You belong to no organization on that server.</p>
          ) : (
            <>
              <p>{report.workspace_name}: {report.counts.artifacts} files and notes, {report.counts.memory_cards} memory cards, {report.counts.tasks} tasks, {formatBytes(report.total_bytes)}.</p>
              {report.problems.map((problem) => <p key={problem}><strong>{problem}</strong></p>)}
              {report.warnings.map((warning) => <p className="shared-muted-copy" key={warning}>{warning}</p>)}
            </>
          )}
        </Dialog>
      ) : null}
    </div>
  );
}
