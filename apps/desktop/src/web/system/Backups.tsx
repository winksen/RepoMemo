import { useEffect, useRef, useState } from "react";
import { ArrowsClockwiseIcon as ArrowsClockwise, ClockIcon as Clock, DatabaseIcon as Database, HardDrivesIcon as HardDrives } from "@phosphor-icons/react";
import { copySystemBackups, createSystemBackup, deleteSystemBackup, getSystemBackups, resealSystemBackup, restoreSystemBackup } from "../../lib/sharedApi";
import type { BackupManifest, BackupsOverview } from "../../types";
import { Badge } from "../../components/ui/badge";
import { Button } from "../../components/ui/button";
import { DataTable, FigureTiles } from "../../components/blocks";
import { PanelHeading } from "../../components/ui/panel-heading";
import { Dialog, DialogCancel } from "../../components/ui/dialog";
import { Field } from "../../components/ui/field";
import { Input } from "../../components/ui/input";
import { SkeletonTable } from "../../components/ui/skeleton";
import { showToast } from "../../components/ui/toast";
import { ICON_SIZE } from "../../components/ui/icon";
import { apiMessage, formatBytes, formatTime } from "../format";
import { count, Facts, useSystemData } from "./shared";
import { systemKeys } from "../../lib/queryClient";
import { LearnMore } from "../../components/ui/learn-more";

/** Backups of the environment, and restoring one into a new environment folder. */
export function BackupsPanel({ accessToken, canChange }: { accessToken: string; canChange: boolean }) {
  // While a backup or restore runs, the list is read again every two seconds.
  const [overview, , reload, setOverview] = useSystemData<BackupsOverview>(systemKeys.backups(), () => getSystemBackups(accessToken), { failure: "Backups could not be listed.", refreshMs: (current) => current?.status.running ? 2_000 : false });
  const [restoring, setRestoring] = useState<BackupManifest | null>(null);
  const [databaseUrl, setDatabaseUrl] = useState("");
  const [deleting, setDeleting] = useState<string | null>(null);
  const [environment, setEnvironment] = useState("");
  const [isBusy, setIsBusy] = useState(false);
  const wasRunning = useRef(false);
  const running = overview?.status.running ?? false;

  useEffect(() => {
    // Say how a backup or restore ended, once, when it was running before.
    if (wasRunning.current && !running && overview?.status.message) showToast(overview.status.succeeded ? "success" : "error", overview.status.message);
    wasRunning.current = running;
  }, [running, overview]);

  async function backUp() {
    setIsBusy(true);
    try { setOverview(await createSystemBackup(accessToken)); showToast("success", "A backup was started."); }
    catch (error) { showToast("error", apiMessage(error, "The backup could not start.")); }
    finally { setIsBusy(false); }
  }
  async function copyNow() {
    setIsBusy(true);
    try { setOverview(await copySystemBackups(accessToken)); showToast("success", "Copying the backups was started."); }
    catch (error) { showToast("error", apiMessage(error, "The copy could not start.")); }
    finally { setIsBusy(false); }
  }
  async function reseal(name: string) {
    setIsBusy(true);
    try { setOverview(await resealSystemBackup(accessToken, name)); showToast("success", "Sealing the backup again with the current key was started."); }
    catch (error) { showToast("error", apiMessage(error, "The backup could not be sealed again.")); }
    finally { setIsBusy(false); }
  }
  async function restore() {
    if (!restoring) return;
    setIsBusy(true);
    try { setOverview(await restoreSystemBackup(accessToken, restoring.name, environment.trim(), restoring.postgres_schema ? databaseUrl.trim() : undefined)); setRestoring(null); setEnvironment(""); setDatabaseUrl(""); }
    catch (error) { showToast("error", apiMessage(error, "The restore could not start.")); }
    finally { setIsBusy(false); }
  }
  async function remove() {
    if (!deleting) return;
    setIsBusy(true);
    try { await deleteSystemBackup(accessToken, deleting); setDeleting(null); showToast("success", "Backup deleted."); await reload(); }
    catch (error) { showToast("error", apiMessage(error, "The backup could not be deleted.")); }
    finally { setIsBusy(false); }
  }

  const canRestore = Boolean(environment.trim()) && (!restoring?.postgres_schema || Boolean(databaseUrl.trim()));
  const status = overview?.status;
  return <section className="shared-settings-group">
    <PanelHeading description={running ? `${status?.operation ?? "backup"} running…` : undefined} icon={Database} title="Backups" />
    <p className="shared-muted-copy">A backup copies the database, files and key file. Copy it off this machine; a sealed one needs its key to restore. <LearnMore topic="backups-detail" /></p>
    {overview ? <FigureTiles tiles={[
      { icon: Database, label: "Backups kept", value: overview.backups.length },
      { icon: Clock, label: "Latest backup", value: overview.backups.length ? formatTime(overview.backups.reduce((latest, backup) => backup.created_at > latest ? backup.created_at : latest, "")) : "None yet" },
      { icon: ArrowsClockwise, label: "Automatic", value: overview.interval_hours ? `Every ${overview.interval_hours} h` : "Off" },
      { icon: HardDrives, label: "Free disk", value: overview.disk_free_bytes != null ? formatBytes(overview.disk_free_bytes) : "Unknown" },
    ]} /> : null}
    <Facts items={[
      ["Folder", <code key="dir">{overview?.directory ?? "—"}</code>],
      ["Automatic backups", overview ? (overview.interval_hours ? `every ${overview.interval_hours} h, ${overview.keep} kept` : `off, ${overview.keep} kept (Settings › Automatic backups)`) : "—"],
      ["Second copy", overview ? (overview.copy_directory ? <><code key="copy">{overview.copy_directory}</code>, each backup checked after it is copied</> : "off: set REPOMEMO_BACKUP_COPY_DIR to a folder on another disk or a share") : "—"],
      ["Encryption", overview ? (overview.encryption_enabled ? `on: new backups are sealed with REPOMEMO_BACKUP_KEY${overview.previous_key_set ? "; REPOMEMO_BACKUP_KEY_PREVIOUS opens the backups made before the key changed" : ""}` : "off: set REPOMEMO_BACKUP_KEY to seal new backups") : "—"],
      ["Free disk", overview?.disk_free_bytes != null ? formatBytes(overview.disk_free_bytes) : "unknown"],
      ["Last backup or restore", status?.finished_at ? `${formatTime(status.finished_at)} · ${status.message ?? ""}` : "none since the server started"],
    ]} />
    {canChange ? <div><Button busy={running} disabled={isBusy} onClick={() => void backUp()} variant="main"><Database size={ICON_SIZE.md} /> Back up now</Button>{overview?.copy_directory && overview.backups.some((backup) => !backup.copy) ? <Button disabled={isBusy || running} onClick={() => void copyNow()} variant="secondary">Copy to the second location now</Button> : null}</div> : <p className="shared-muted-copy">Only system administrators make, restore and delete backups.</p>}
    {overview ? <DataTable<BackupManifest>
      actions={canChange ? (backup) => [
        ...(backup.sealed_with === "previous" ? [{ label: "Seal again with the current key", onSelect: () => void reseal(backup.name) }] : []),
        { label: "Restore as a new environment…", onSelect: () => { setEnvironment(""); setDatabaseUrl(""); setRestoring(backup); } },
        { label: "Delete", onSelect: () => setDeleting(backup.name), destructive: true },
      ] : undefined}
      actionsLabel={(backup) => `Actions for ${backup.name}`}
      columns={[
        { key: "name", header: "Backup", rowHeader: true, render: (backup) => <>{backup.name}<Badge>{backup.trigger}</Badge>{backup.encryption ? <Badge>encrypted</Badge> : null}{backup.sealed_with === "previous" ? <Badge>previous key</Badge> : null}{backup.sealed_with === "neither" ? <Badge>key not available</Badge> : null}</> },
        { key: "made", header: "Made", render: (backup) => formatTime(backup.created_at), compare: (left, right) => left.created_at.localeCompare(right.created_at) },
        { key: "version", header: "Version", render: (backup) => backup.version },
        { key: "files", header: "Files", render: (backup) => <>{count(backup.blob_count)} · {formatBytes(backup.blob_bytes)}{backup.missing_blobs ? ` · ${count(backup.missing_blobs)} missing` : ""}</> },
        { key: "database", header: "Database", render: (backup) => formatBytes(backup.database_bytes) },
        { key: "key", header: "Key", render: (backup) => backup.includes_key ? "included" : "not in it" },
        ...(overview.copy_directory ? [{ key: "copy", header: "Second copy", render: (backup: BackupManifest) => backup.copy ? `checked ${formatTime(backup.copy.copied_at)}` : "waiting" }] : []),
      ]}
      empty={{ title: "No backups yet" }}
      rowKey={(backup) => backup.name}
      rows={overview.backups}
    /> : <SkeletonTable label="Loading backups" />}
    <Dialog description="Restoring makes a new environment, checked to open. The running one is not changed." footer={<><DialogCancel onClick={() => setRestoring(null)} /><Button busy={isBusy} disabled={!canRestore} type="submit" variant="main">Restore</Button></>} onClose={() => setRestoring(null)} onSubmit={() => { if (canRestore) void restore(); }} open={Boolean(restoring)} title={`Restore ${restoring?.name ?? "the backup"}`}>
      <Field label="New environment name"><Input onChange={(event) => setEnvironment(event.target.value)} placeholder="restored-2026-10" value={environment} /></Field>
      {restoring?.postgres_schema ? <Field hint="An empty PostgreSQL database. The address is kept encrypted in the new environment." label="Database address" required><Input autoComplete="off" onChange={(event) => setDatabaseUrl(event.target.value)} placeholder="postgres://user:password@host:5432/database" spellCheck={false} type="password" value={databaseUrl} /></Field> : null}
    </Dialog>
    <Dialog description="The backup is deleted from the backups folder. Other backups that share its stored files keep them." footer={<><DialogCancel onClick={() => setDeleting(null)} /><Button busy={isBusy} onClick={() => void remove()} variant="danger">Delete backup</Button></>} onClose={() => setDeleting(null)} open={Boolean(deleting)} title={`Delete ${deleting ?? "the backup"}?`} />
  </section>;
}
