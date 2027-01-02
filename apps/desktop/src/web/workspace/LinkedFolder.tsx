// Linked folders in the Evidence ledger (V0.15.64): their cards, and browsing inside one. Everything inside is
// read-only; the folder on the server's disk is never changed.

import { useMemo } from "react";
import { ArrowsClockwiseIcon as Refresh, FolderSimpleIcon as FolderIcon, LinkBreakIcon as Unlink, LinkSimpleIcon as Linked, WarningCircleIcon as AlertCircle } from "@phosphor-icons/react";
import { ActionMenu } from "../../components/ui/action-menu";
import { Button } from "../../components/ui/button";
import { ICON_SIZE } from "../../components/ui/icon";
import { Truncate } from "../../components/ui/truncate";
import { listAt } from "../../lib/folderTree";
import { formatNumber } from "../../lib/locale";
import { repositoryKeys } from "../../lib/queryClient";
import { listSharedRepositoryFiles } from "../../lib/sharedApi";
import { useServerState } from "../../lib/useServerState";
import type { RepoFile, RepoSource } from "../../types";
import { fileCategoryIcon } from "../common";
import { artifactKindLabel, fileCategory, formatBytes } from "../format";

/** The orders a linked folder can be in: its files have no date of their own. */
export const LINKED_ORDERS = ["name", "largest", "smallest"] as const;

const nameOf = (path: string) => path.slice(path.lastIndexOf("/") + 1);

/** What a linked folder holds at `path`; with a search, every file below it that matches. */
export function useLinkedListing(accessToken: string, source: RepoSource | undefined, path: string, search: string, order: string) {
  const [files, , query] = useServerState<RepoFile[]>({
    key: repositoryKeys.files(source?.id ?? "", source?.last_synced_commit?.sha, source?.indexed_file_count ?? 0),
    fetch: () => listSharedRepositoryFiles(accessToken, source?.id ?? ""),
    initial: [],
    enabled: Boolean(source),
  });
  const listing = useMemo(() => {
    const prefix = path ? `${path}/` : "";
    const text = search.trim().toLowerCase();
    const found = text
      ? { folders: [], files: files.filter((file) => file.path.startsWith(prefix) && file.path.slice(prefix.length).toLowerCase().includes(text)) }
      : listAt(files, path);
    const sorted = [...found.files].sort((a, b) => order === "largest" ? b.size_bytes - a.size_bytes : order === "smallest" ? a.size_bytes - b.size_bytes : nameOf(a.path).localeCompare(nameOf(b.path)));
    return { folders: found.folders, files: sorted };
  }, [files, path, search, order]);
  return { ...listing, query };
}

function SyncStatus({ source }: { source: RepoSource }) {
  if (source.active_job) return <span aria-label="Syncing" className="shared-artifact-status" role="img" title="Syncing…"><span aria-hidden="true" className="rm-indexing"><i /><i /><i /></span></span>;
  if (source.status !== "error") return null;
  return <span aria-label="Sync failed" className="shared-artifact-status failed" role="img" title={source.last_error ?? "The last sync failed."}><AlertCircle size={ICON_SIZE.md} /></span>;
}

export function LinkedFolderCard({ onOpen, onSync, onUnlink, source }: { onOpen: () => void; onSync?: () => void; onUnlink?: () => void; source: RepoSource }) {
  const actions = [
    ...(onSync && !source.active_job ? [{ label: "Sync now", icon: <Refresh size={ICON_SIZE.sm} />, onSelect: onSync }] : []),
    ...(onUnlink ? [{ label: "Unlink", icon: <Unlink size={ICON_SIZE.sm} />, destructive: true, onSelect: onUnlink }] : []),
  ];
  return <article>
    <Button className="shared-artifact-entry shared-folder-entry" onClick={onOpen} type="button" variant="secondary">
      <span className="shared-artifact-file-icon category-folder"><Linked size={20} /></span>
      <span className="shared-artifact-entry-copy"><Truncate as="strong" text={source.name} /><Truncate text={source.root_path} /></span>
      <span className="shared-artifact-entry-meta"><span>Linked</span><span>{formatNumber(source.file_count)} {source.file_count === 1 ? "file" : "files"}</span></span>
      <SyncStatus source={source} />
    </Button>
    {actions.length ? <div className="shared-item-actions"><ActionMenu items={actions} label={`Actions for linked folder ${source.name}`} /></div> : null}
  </article>;
}

/** The cards inside a linked folder: folders first, then the files of one page. Nothing here can be changed. */
export function LinkedEntries({ files, folders, onOpenArtifact, onOpenFolder, typeLabels }: {
  files: RepoFile[];
  folders: Array<{ name: string; files: number }>;
  onOpenArtifact: (artifactId: string) => void;
  onOpenFolder: (name: string) => void;
  typeLabels?: Record<string, string> | null;
}) {
  return <>
    {folders.map((folder) => <article key={`folder:${folder.name}`}>
      <Button className="shared-artifact-entry shared-folder-entry" onClick={() => onOpenFolder(folder.name)} type="button" variant="secondary">
        <span className="shared-artifact-file-icon category-folder"><FolderIcon size={20} /></span>
        <span className="shared-artifact-entry-copy"><Truncate as="strong" text={folder.name} /></span>
        <span className="shared-artifact-entry-meta"><span>{formatNumber(folder.files)} {folder.files === 1 ? "file" : "files"}</span></span>
      </Button>
    </article>)}
    {files.map((file) => {
      const category = fileCategory(file);
      return <article key={file.artifact_id}>
        <Button className="shared-artifact-entry" onClick={() => onOpenArtifact(file.artifact_id)} type="button" variant="secondary">
          <span className={`shared-artifact-file-icon category-${category}`}>{fileCategoryIcon(category, 20)}</span>
          <span className="shared-artifact-entry-copy"><Truncate as="strong" text={nameOf(file.path)} /><Truncate text={file.path} /></span>
          <span className="shared-artifact-entry-meta"><span>{artifactKindLabel(file, typeLabels)}</span><span>{formatBytes(file.size_bytes)}</span></span>
          {file.indexed ? null : file.index_failure
            ? <span aria-label="Not indexed" className="shared-artifact-status failed" role="img" title={`Indexing failed: ${file.index_failure}`}><AlertCircle size={ICON_SIZE.md} /></span>
            : <span aria-label="Indexing" className="shared-artifact-status" role="img" title="Indexing…"><span aria-hidden="true" className="rm-indexing"><i /><i /><i /></span></span>}
        </Button>
      </article>;
    })}
  </>;
}
