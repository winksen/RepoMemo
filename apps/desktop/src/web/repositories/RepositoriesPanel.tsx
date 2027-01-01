import { useState } from "react";
import { FolderSimpleIcon as FolderCode, GearIcon as Settings } from "@phosphor-icons/react";
import { cancelSharedJob, syncSharedRepository, updateSharedRepository } from "../../lib/sharedApi";
import type { RepoSource } from "../../types";
import { apiMessage } from "../format";
import { Button } from "../../components/ui/button";
import { SkeletonList } from "../../components/ui/skeleton";
import { showToast } from "../../components/ui/toast";
import { ICON_SIZE } from "../../components/ui/icon";
import { useRepositories } from "./useRepositories";
import { RepositoryCard } from "./RepositoryCard";

/** The Repositories section: each linked repository's sync state, its last
 *  sync, and the files it keeps in step with the repository. Links are added
 *  and changed in workspace Settings. */
export function RepositoriesPanel({
  accessToken,
  canManage,
  canSync,
  onChanged,
  onOpenArtifact,
  onOpenSettings,
  workspaceId,
}: {
  accessToken: string;
  canManage: boolean;
  canSync: boolean;
  onChanged: () => void;
  onOpenArtifact: (artifactId: string) => void;
  onOpenSettings: () => void;
  workspaceId: string;
}) {
  const { repositories: sources, load, track } = useRepositories(accessToken, workspaceId, onChanged);
  // Linked folders are in the Evidence ledger, not here.
  const repositories = sources?.filter((source) => !source.folder) ?? null;
  const [openFilesId, setOpenFilesId] = useState<string | null>(null);

  async function sync(repository: RepoSource) {
    try {
      const { job } = await syncSharedRepository(accessToken, repository.id);
      track(repository.id, job?.id);
      await load();
    } catch (error) {
      showToast("error", apiMessage(error, "The sync could not be started."));
    }
  }

  /** Takes a file over the size limit into the index and syncs. */
  async function force(repository: RepoSource, path: string) {
    try {
      const { settings } = repository;
      await updateSharedRepository(accessToken, repository.id, { ...settings, force: [...(settings.force ?? []), path] });
      await sync(repository);
    } catch (error) {
      showToast("error", apiMessage(error, "The file could not be chosen."));
    }
  }

  async function stop(repository: RepoSource) {
    if (!repository.active_job) return;
    try {
      await cancelSharedJob(accessToken, repository.active_job.id);
      await load();
    } catch (error) {
      showToast("error", apiMessage(error, "The sync could not be stopped."));
    }
  }

  if (!repositories) {
    return <section className="rm-repos" aria-busy="true"><SkeletonList label="Loading repositories" /></section>;
  }

  const count = repositories.length;
  return <section className="rm-repos">
    <div className="rm-map-toolbar">
      <span>{count ? `${count} ${count === 1 ? "repository" : "repositories"}` : "No repositories linked"}</span>
      {canManage ? <Button onClick={onOpenSettings} type="button" variant="secondary"><Settings size={ICON_SIZE.sm} /> Manage links in Settings</Button> : null}
    </div>

    {count ? <ul className="rm-repo-list">
      {repositories.map((repository) => <RepositoryCard
        accessToken={accessToken}
        canSync={canSync}
        filesOpen={openFilesId === repository.id}
        key={repository.id}
        onForce={canManage ? (path) => void force(repository, path) : undefined}
        onOpenArtifact={onOpenArtifact}
        onStop={() => void stop(repository)}
        onSync={() => void sync(repository)}
        onToggleFiles={() => setOpenFilesId((current) => current === repository.id ? null : repository.id)}
        repository={repository}
      />)}
    </ul> : <div className="shared-empty-state">
      <FolderCode size={25} />
      <strong>No repositories yet</strong>
      <span>{canManage ? "Add a repository link in this workspace's Settings. Its committed files are indexed and kept in step with each sync." : "Owners and administrators can link a git repository to this workspace in Settings."}</span>
      {canManage ? <Button onClick={onOpenSettings} type="button" variant="main">Add a repository link</Button> : null}
    </div>}
  </section>;
}
