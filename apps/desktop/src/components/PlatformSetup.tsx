import { useEffect, useState } from "react";
import type { FormEvent } from "react";
import { WarningCircleIcon as AlertCircle, ArrowRightIcon as ArrowRight, CheckCircleIcon as CircleCheck, FolderIcon as Folder, LockIcon as Lock, ArrowsClockwiseIcon as Refresh, LockKeyIcon as ShieldLock } from "@phosphor-icons/react";
import { attachEnvironment, createEnvironment, getPlatformStatus, listEnvironments, SharedApiError, testEnvironmentDatabase } from "../lib/sharedApi";
import type { EnvironmentEntry, PlatformStatus } from "../lib/sharedApi";
import { ThemeToggle } from "./SharedLayout";
import { Button } from "./ui/button";
import { EmptyState } from "./ui/empty-state";
import { Field } from "./ui/field";
import { Input } from "./ui/input";
import { SegmentedControl } from "./ui/segmented-control";
import { showToast } from "./ui/toast";
import { ICON_SIZE } from "./ui/icon";
import { apiMessage } from "../web/format";

const STATUS_LABELS = { valid: "RepoMemo environment", empty: "Empty", invalid: "Cannot be attached" } as const;

/**
 * Shown while the server has no environment attached. The code from the server console unlocks the menu;
 * environments can only be created in, or chosen from, the server's environments folder, and the server verifies a
 * folder's structure before it attaches to it.
 */
export function PlatformSetup({ folder, onAttached, pinned }: { folder: string; onAttached: (status: PlatformStatus) => void; pinned: string | null }) {
  const [code, setCode] = useState("");
  const [environments, setEnvironments] = useState<EnvironmentEntry[] | null>(null);
  const [name, setName] = useState("");
  const [database, setDatabase] = useState<"postgresql" | "sqlite">("postgresql");
  const [databaseUrl, setDatabaseUrl] = useState("");
  const [missing, setMissing] = useState<string[]>([]);
  const [isBusy, setIsBusy] = useState(false);
  const [progress, setProgress] = useState<string | null>(null);
  // The update of an older database can take minutes: the server says which step it is at.
  useEffect(() => {
    if (!isBusy) { setProgress(null); return; }
    const timer = window.setInterval(() => { getPlatformStatus().then((status) => setProgress(status.progress ?? null)).catch(() => undefined); }, 2000);
    return () => window.clearInterval(timer);
  }, [isBusy]);
  const isPostgres = database === "postgresql";

  async function load() {
    setIsBusy(true);
    try { setEnvironments(await listEnvironments(code)); }
    catch (error) {
      showToast("error", apiMessage(error, "The environments could not be listed."));
      if (error instanceof SharedApiError && error.status === 403) setEnvironments(null);
    }
    finally { setIsBusy(false); }
  }

  async function unlock(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    await load();
  }

  async function attach(entry: EnvironmentEntry) {
    setIsBusy(true);
    try {
      const status = await attachEnvironment(code, entry.name);
      showToast("success", `Attached to ${entry.name}.`);
      onAttached(status);
    } catch (error) { showToast("error", apiMessage(error, "The environment could not be attached.")); }
    finally { setIsBusy(false); }
  }

  async function create(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setIsBusy(true);
    try {
      const status = await createEnvironment(code, name.trim(), isPostgres ? databaseUrl.trim() : undefined);
      showToast("success", `Created ${name.trim()} in ${folder}/.`);
      onAttached(status);
    } catch (error) { showToast("error", apiMessage(error, "The environment could not be created.")); }
    finally { setIsBusy(false); }
  }

  async function testDatabase() {
    setIsBusy(true);
    setMissing([]);
    try {
      const check = await testEnvironmentDatabase(code, databaseUrl.trim());
      setMissing(check.missing);
      if (check.missing.length === 0) showToast("success", `${check.database} can be used.`);
      else showToast("error", `${check.database} cannot be used yet.`);
    } catch (error) { showToast("error", apiMessage(error, "The database could not be reached.")); }
    finally { setIsBusy(false); }
  }

  return <main className="rm-setup rm-platform">
    <header className="rm-setup-header">
      <div className="shared-brand"><img alt="RepoMemo" className="shared-brand-full" src="/RM-logofull.svg" /></div>
      <div className="rm-setup-header-actions"><ThemeToggle /></div>
    </header>
    <div className="rm-setup-body">
      <section className="rm-setup-panel" aria-live="polite">
        <div className="shared-auth-heading rm-setup-heading">
          <p className="shared-eyebrow">Platform</p>
          <h2>Choose the environment</h2>
          <p>The files, the key and the logs of this server live in one environment folder inside <code>{folder}/</code>. Its database is on PostgreSQL, or a file in that folder.</p>
        </div>
        {pinned
          ? <p className="rm-platform-note" role="note"><AlertCircle size={ICON_SIZE.md} /><span>This server starts with <code>{pinned}</code>, set by <code>REPOMEMO_SERVER_DATA_DIR</code>. The environment you choose here is used until the server restarts, then it goes back to <code>{pinned}</code>. To keep a choice made here, start the server without that variable.</span></p>
          : <p className="rm-platform-note" role="note"><CircleCheck size={ICON_SIZE.md} /><span>The environment you choose here is remembered: the server attaches it again when it restarts, until it is detached in System settings.</span></p>}
        {progress ? <p className="rm-platform-note" role="status"><Refresh size={ICON_SIZE.md} /><span>{progress}. Keep this page open; the server opens the environment when it is done.</span></p> : null}
        {environments === null ? <>
          <ul className="rm-setup-points">
            <li><ShieldLock size={ICON_SIZE.md} /> Enter the code printed on the server console when it started (or the value of <code>REPOMEMO_SETUP_CODE</code>).</li>
            <li><Lock size={ICON_SIZE.md} /> Until an environment is attached, the server answers nothing else.</li>
          </ul>
          <form className="shared-setup-form" onSubmit={unlock}>
            <Field label="Code" required><Input autoComplete="one-time-code" autoFocus onChange={(event) => setCode(event.target.value)} placeholder="ABCD-EFGH-JKLM" spellCheck={false} value={code} /></Field>
            <div className="rm-setup-actions"><span /><Button busy={isBusy} disabled={!code.trim()} type="submit" variant="main">Unlock</Button></div>
          </form>
        </> : <>
          <div className="rm-platform-heading"><h3>Existing environments</h3><Button busy={isBusy} onClick={() => void load()} variant="secondary"><Refresh size={ICON_SIZE.sm} /> Refresh</Button></div>
          {environments.length === 0
            ? <EmptyState description={<>There is no folder in <code>{folder}/</code> yet. Create the first environment below.</>} title="No environment yet" />
            : <ul className="rm-platform-list">{environments.map((entry) => <li className={`rm-platform-item ${entry.status}`} key={entry.name}>
              <span className="rm-platform-icon" aria-hidden="true">{entry.status === "invalid" ? <AlertCircle size={20} /> : entry.status === "valid" ? <CircleCheck size={20} /> : <Folder size={20} />}</span>
              <span className="rm-platform-text"><strong>{entry.name} <small>{STATUS_LABELS[entry.status]}</small></strong><span>{entry.detail}</span></span>
              <Button disabled={isBusy || entry.status === "invalid"} onClick={() => void attach(entry)} variant="secondary">Use <ArrowRight size={ICON_SIZE.sm} /></Button>
            </li>)}</ul>}
          <form className="shared-setup-form rm-platform-create" onSubmit={create}>
            <h3>Create a new environment</h3>
            <Field hint={<>It is created as <code>{folder}/{name.trim() || "name"}</code>. Letters, digits, "-", "_" and "." only.</>} label="Name" required><Input maxLength={48} onChange={(event) => setName(event.target.value)} pattern="[A-Za-z0-9][A-Za-z0-9._\-]*" placeholder="main" spellCheck={false} value={name} /></Field>
            <SegmentedControl aria-label="Database" onValueChange={setDatabase} options={[{ label: "PostgreSQL", value: "postgresql" }, { label: "SQLite", value: "sqlite" }]} value={database} />
            {isPostgres ? <>
              <Field hint="PostgreSQL 15 or later, an empty database. The address is kept encrypted in the environment folder." label="Database address" required><Input autoComplete="off" onChange={(event) => { setDatabaseUrl(event.target.value); setMissing([]); }} placeholder="postgres://user:password@host:5432/database" spellCheck={false} type="password" value={databaseUrl} /></Field>
              {missing.length > 0 ? <ul className="rm-setup-points">{missing.map((line) => <li key={line}><AlertCircle size={ICON_SIZE.md} /> {line}</li>)}</ul> : null}
            </> : <p className="rm-platform-note" role="note"><CircleCheck size={ICON_SIZE.md} /><span>One file in the environment folder, with nothing to install. Right for a small team on one machine.</span></p>}
            <div className="rm-setup-actions">{isPostgres ? <Button busy={isBusy} disabled={!databaseUrl.trim()} onClick={() => void testDatabase()} type="button" variant="secondary">Test connection</Button> : <span />}<Button busy={isBusy} disabled={!name.trim() || (isPostgres && !databaseUrl.trim())} type="submit" variant="main">Create and use</Button></div>
          </form>
        </>}
      </section>
    </div>
  </main>;
}
