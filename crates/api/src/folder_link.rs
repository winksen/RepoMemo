//! Linked folders (V0.15.61): a folder on the server read where it is, without
//! Git and without ever writing to it. It is a repository source whose metadata
//! says `folder`, so syncing, indexing, polling and unlinking are the
//! repository's. A fingerprint of its files stands in for the commit.

use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use repomemo_domain::{RepoAccessCheck, RepoCommit, RepoSettings, RepoSource, RepoSyncReport, Source};
use repomemo_indexer::INDEXER_VERSION;
use repomemo_ingestion::repo::{classify_repo_file, is_indexable_text, RepoFileRules, FORCED_MAX_FILE_BYTES};
use repomemo_storage::{RepoFileWrite, StorageEngine};
use serde_json::json;

use crate::folder_scan::{scan_folder, FolderScan};
use crate::repo_sync::{chrono_now, plan_changes, repo_name, Change, RepoSourceMetadata, SkipTally, PROGRESS_EVERY};
use crate::RepoMemoCore;

impl RepoMemoCore {
    /// Looks at a folder before it is linked: whether the server may read it, whether it is a Git checkout (which is
    /// linked as a repository instead), and how many of its files would be read. Nothing is stored.
    pub async fn check_folder_link(&self, workspace_id: &str, link: &str) -> Result<RepoAccessCheck> {
        if !self.storage.workspace_exists(workspace_id).await? {
            repomemo_domain::bail_not_found!("Workspace was not found.");
        }
        let folder = self.open_folder(link)?;
        let checkout = self.git_checkout_holding(&folder);
        let shown = checkout.as_deref().unwrap_or(&folder);
        let root_path = plain(shown);
        let mut check = RepoAccessCheck {
            already_connected: self
                .storage
                .repo_branch_connected(workspace_id, &root_path, None)
                .await?,
            root_path,
            remote: false,
            name: repo_name(shown),
            commit: folder_commit(String::new()),
            tracked_files: 0,
            indexable_files: 0,
            folder: true,
            is_git: checkout.is_some(),
            git_roots: Vec::new(),
        };
        if check.is_git {
            return Ok(check);
        }
        let scan = scan(folder).await?;
        let rules = folder_rules(&RepoSettings::default());
        check.tracked_files = scan.files.len();
        check.indexable_files = scan
            .files
            .iter()
            .filter(|file| classify_repo_file(&file.path, file.size_bytes, &rules).is_ok())
            .count();
        check.commit.sha = scan.fingerprint;
        check.git_roots = scan.git_roots;
        Ok(check)
    }

    /// Links a folder to a workspace. Nothing is read yet; start a sync to bring its files in.
    pub async fn connect_folder(&self, workspace_id: &str, link: &str, name: Option<String>) -> Result<RepoSource> {
        if !self.storage.workspace_exists(workspace_id).await? {
            repomemo_domain::bail_not_found!("Workspace was not found.");
        }
        let folder = self.open_folder(link)?;
        if self.git_checkout_holding(&folder).is_some() {
            repomemo_domain::bail_invalid!("This folder is in a Git repository. Link it as a repository instead.");
        }
        let root = plain(&folder);
        if self.storage.repo_branch_connected(workspace_id, &root, None).await? {
            repomemo_domain::bail_conflict!("This folder is already linked to the workspace.");
        }
        let name = name
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| repo_name(&folder));
        let metadata = RepoSourceMetadata {
            folder: true,
            ..Default::default()
        };
        let source = self
            .storage
            .create_repo_source(workspace_id, &name, &root, &metadata.to_value())
            .await?;
        self.repo_source(&source.id).await
    }

    /// The folder behind a link, resolved, once it is known the server may read it.
    fn open_folder(&self, link: &str) -> Result<PathBuf> {
        // "Copy as path" in Windows Explorer wraps the path in quotes.
        let link = link.trim().trim_matches('"').trim();
        let link = link.strip_prefix("file://").unwrap_or(link);
        if link.is_empty() {
            repomemo_domain::bail_invalid!("Enter a folder on the server.");
        }
        if link.contains("://") || link.starts_with("git@") {
            repomemo_domain::bail_invalid!("A linked folder is a folder on the server's disk, not an address.");
        }
        let path = PathBuf::from(link);
        // Before anything is read, so folders outside the allowed roots and network shares are never even probed.
        self.repo_policy.check(&path)?;
        if !path.is_dir() {
            repomemo_domain::bail_invalid!(
                "The folder {} does not exist on the server, or the server cannot see it.",
                path.display()
            );
        }
        let folder = match std::fs::canonicalize(&path).and_then(|folder| std::fs::read_dir(&folder).map(|_| folder)) {
            Ok(folder) => folder,
            Err(error) => {
                tracing::warn!(%error, folder = %path.display(), "A folder to link could not be opened");
                repomemo_domain::bail_invalid!(
                    "The server could not open the folder {}. Check that it is allowed to read it.",
                    path.display()
                )
            }
        };
        self.repo_policy.check(&folder)?;
        // The database, the keys and the copies of files must not become a workspace's evidence.
        let data = std::fs::canonicalize(self.storage.data_dir()).context("the server's data folder cannot be read")?;
        if folder.starts_with(&data) || data.starts_with(&folder) {
            repomemo_domain::bail_invalid!(
                "This folder holds the server's own data, or is inside it, and cannot be linked."
            );
        }
        Ok(folder)
    }

    /// The Git checkout this folder is in, when it is one that could be linked as a repository here.
    fn git_checkout_holding(&self, folder: &Path) -> Option<PathBuf> {
        folder
            .ancestors()
            .find(|at| at.join(".git").exists())
            .filter(|root| self.repo_policy.check(root).is_ok())
            .map(Path::to_path_buf)
    }

    /// The folder's "commit" now, for the automatic sync: only names, sizes and times are read.
    pub(crate) async fn folder_fingerprint(&self, source: &Source) -> Result<String> {
        let folder = self.open_folder(source.root_uri.as_deref().unwrap_or_default())?;
        Ok(scan(folder).await?.fingerprint)
    }

    /// [`RepoMemoCore::run_repo_sync`] for a linked folder.
    // shortcut: every file is read again when the fingerprint moves; keep each file's size and time if that is slow.
    pub(crate) async fn sync_folder(
        &self,
        source: &Source,
        mut metadata: RepoSourceMetadata,
        job_id: &str,
    ) -> Result<RepoSyncReport> {
        let source_id = source.id.as_str();
        let root = source.root_uri.clone().unwrap_or_default();
        self.storage
            .update_indexing_job(job_id, "running", "reading_repository", 0, None)
            .await?;
        let folder = self
            .open_folder(&root)
            .with_context(|| format!("the folder {root} could not be opened"))?;
        let scan = scan(folder.clone()).await?;
        let commit = scan.fingerprint;
        if let Some(report) = self.nothing_to_sync(source_id, &metadata, &commit).await? {
            metadata.last_synced_at = Some(chrono_now());
            metadata.last_report = Some(report.clone());
            metadata.last_error = None;
            self.save_repo_sync(source_id, &metadata, "ready", true).await?;
            return Ok(report);
        }
        let mut report = RepoSyncReport {
            commit_sha: commit.clone(),
            files_in_tree: scan.files.len() + scan.skipped.len() + scan.git_roots.len(),
            ..Default::default()
        };
        let mut skips = SkipTally::default();
        for (reason, path) in scan.skipped {
            skips.add(reason, &path);
        }
        for path in &scan.git_roots {
            skips.add("a Git repository, to be linked as one".to_owned(), path);
        }
        let mut unreadable = scan.unreadable;
        let rules = folder_rules(&metadata.settings);

        // What each file holds tells what changed, and pairs a renamed file with its old path.
        let mut wanted = Vec::new();
        for (position, mut file) in scan.files.into_iter().enumerate() {
            if position % PROGRESS_EVERY == 0 && self.storage.is_job_cancel_requested(job_id).await? {
                // With files not looked at, nothing can be said to have left: stop before comparing.
                report.cancelled = true;
                metadata.last_report = Some(report.clone());
                self.save_repo_sync(source_id, &metadata, "ready", false).await?;
                return Ok(report);
            }
            match classify_repo_file(&file.path, file.size_bytes, &rules) {
                Err(reason) => skips.add(reason, &file.path),
                Ok(kind) => match read_inside(&folder, &file.path).await? {
                    Ok(Some(bytes)) => {
                        file.blob_sha = StorageEngine::content_hash(&bytes);
                        wanted.push((file, kind));
                    }
                    Ok(None) => skips.add("larger than 10 MB".to_owned(), &file.path),
                    Err(_) => unreadable.push(file.path),
                },
            }
        }
        for path in &unreadable {
            skips.add("could not be read".to_owned(), path);
        }

        // What could not be read keeps its indexed copy: it is left out of the comparison.
        let mut records = self.storage.list_repo_files(source_id).await?;
        records.retain(|record| !is_within(&record.path, &unreadable));
        let (changes, mut removals) = plan_changes(&wanted, &records, &HashMap::new(), &mut report);

        let mut progress = 0_usize;
        self.storage
            .set_job_progress_total(job_id, (changes.len() + removals.len()) as i64)
            .await?;
        self.storage
            .update_indexing_job(job_id, "running", "storing_files", 0, None)
            .await?;
        let mut missed = !unreadable.is_empty();
        for (file, kind, change) in changes {
            if progress.is_multiple_of(PROGRESS_EVERY) && self.storage.is_job_cancel_requested(job_id).await? {
                report.cancelled = true;
                break;
            }
            let bytes = match read_inside(&folder, &file.path).await? {
                Ok(Some(bytes)) if !kind.needs_text_check || is_indexable_text(&file.path, &bytes) => bytes,
                Err(_) => {
                    skips.add("could not be read".to_owned(), &file.path);
                    missed = true;
                    progress += 1;
                    continue;
                }
                other => {
                    let reason = if matches!(other, Ok(None)) {
                        "larger than 10 MB"
                    } else {
                        "binary or not UTF-8 text"
                    };
                    skips.add(reason.to_owned(), &file.path);
                    // A file that can no longer be indexed leaves the index like a deleted one.
                    if let Change::Update { record } | Change::Rename { record } = change {
                        if !record.removed {
                            removals.push(record.path.clone());
                        }
                    }
                    progress += 1;
                    continue;
                }
            };
            let content_hash = StorageEngine::content_hash(&bytes);
            self.storage
                .store_blob(&content_hash, &bytes, kind.mime_type.as_deref())
                .await?;
            let write = RepoFileWrite {
                title: file.path.rsplit('/').next().unwrap_or(&file.path).to_owned(),
                path: file.path.clone(),
                artifact_type: kind.artifact_type.clone(),
                language: kind.language.clone(),
                mime_type: kind.mime_type.clone(),
                size_bytes: bytes.len() as i64,
                blob_sha: content_hash.clone(),
                // A folder has no commits: nothing shows one, and the file's history says "the linked folder".
                commit_sha: String::new(),
                metadata: json!({
                    "origin": "linked_folder",
                    "repo_root": root,
                    "blob_sha": content_hash,
                }),
                content_hash,
            };
            self.write_repo_change(&source.workspace_id, source_id, change, write, &mut report)
                .await?;
            progress += 1;
            if progress.is_multiple_of(PROGRESS_EVERY) {
                self.storage
                    .update_indexing_job(job_id, "running", "storing_files", progress as i64, None)
                    .await?;
            }
        }

        if !report.cancelled {
            for path in &removals {
                self.storage.remove_repo_file(source_id, path, "").await?;
                report.removed += 1;
                progress += 1;
            }
            if let Err(error) = self.refresh_workspace_mentions(&source.workspace_id).await {
                tracing::warn!(repository = %source_id, error = %format!("{error:#}"), "Mentions could not be refreshed");
            }
        }
        report.skipped = skips.total;
        report.skipped_by_reason = skips.into_counts();

        if !report.cancelled {
            metadata.last_synced_commit = Some(folder_commit(commit));
            // Left empty when something could not be read, so the next *Sync now* reads it again.
            metadata.last_synced_settings = (!missed).then(|| metadata.settings.clone());
            metadata.last_synced_indexer_version = Some(INDEXER_VERSION);
            metadata.last_synced_at = Some(chrono_now());
        }
        metadata.last_report = Some(report.clone());
        self.save_repo_sync(source_id, &metadata, "syncing", false).await?;
        if !report.cancelled {
            self.index_repo_files(source_id, job_id, &mut progress, &mut report, &HashMap::new())
                .await?;
            self.storage
                .update_indexing_job(job_id, "running", "indexing", progress as i64, None)
                .await?;
        }
        metadata.last_report = Some(report.clone());
        metadata.last_error = None;
        self.save_repo_sync(source_id, &metadata, "ready", !report.cancelled)
            .await?;
        Ok(report)
    }
}

async fn scan(folder: PathBuf) -> Result<FolderScan> {
    tokio::task::spawn_blocking(move || scan_folder(&folder))
        .await
        .context("the folder could not be listed")?
}

/// A file of the folder: `None` when it has grown past the limit since it was listed. A path that now leads outside
/// the folder (a folder swapped for a link) is refused.
async fn read_inside(folder: &Path, path: &str) -> Result<std::io::Result<Option<Vec<u8>>>> {
    let (folder, path) = (folder.to_path_buf(), path.to_owned());
    tokio::task::spawn_blocking(move || {
        let real = std::fs::canonicalize(folder.join(path))?;
        if !real.starts_with(&folder) {
            return Err(std::io::Error::other("the path leads outside the linked folder"));
        }
        let mut bytes = Vec::new();
        std::fs::File::open(real)?
            .take(FORCED_MAX_FILE_BYTES + 1)
            .read_to_end(&mut bytes)?;
        Ok((bytes.len() as u64 <= FORCED_MAX_FILE_BYTES).then_some(bytes))
    })
    .await
    .context("a file of the folder could not be read")
}

fn folder_rules(settings: &RepoSettings) -> RepoFileRules {
    RepoFileRules {
        include: settings.include.clone(),
        exclude: settings.exclude.clone(),
        force: settings.force.clone(),
        folder: true,
    }
}

fn folder_commit(fingerprint: String) -> RepoCommit {
    RepoCommit {
        sha: fingerprint,
        summary: String::new(),
        author_name: String::new(),
        committed_at: chrono_now(),
        branch: None,
    }
}

/// A resolved path as people write it: without Windows' `\\?\` prefix, with the forward slashes git answers with.
fn plain(path: &Path) -> String {
    let text = path.to_string_lossy();
    if !cfg!(windows) {
        return text.into_owned();
    }
    let text = text.replace('\\', "/");
    match text.strip_prefix("//?/UNC/") {
        Some(share) => format!("//{share}"),
        None => text.strip_prefix("//?/").unwrap_or(&text).to_owned(),
    }
}

/// Whether a file's path is one of `paths` or sits below one of them.
fn is_within(path: &str, paths: &[String]) -> bool {
    paths.iter().any(|at| {
        path.strip_prefix(at.as_str())
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    })
}

#[cfg(test)]
mod tests {
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;

    fn unique_dir(label: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "repomemo-{label}-{}",
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
        ))
    }

    fn write(dir: &Path, path: &str, content: &str) {
        let path = dir.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }

    fn snapshot(folder: &Path, paths: &[&str]) -> Vec<(u64, SystemTime, Vec<u8>)> {
        paths
            .iter()
            .map(|path| {
                let path = folder.join(path);
                let metadata = std::fs::metadata(&path).unwrap();
                (
                    metadata.len(),
                    metadata.modified().unwrap(),
                    std::fs::read(path).unwrap(),
                )
            })
            .collect()
    }

    /// A booted core with one workspace, and a folder holding `files`.
    async fn linked(label: &str, files: &[&str]) -> (RepoMemoCore, String, PathBuf, PathBuf) {
        let folder = unique_dir(&format!("{label}-folder"));
        let data = unique_dir(&format!("{label}-data"));
        for file in files {
            write(&folder, file, &format!("{file}\n"));
        }
        let core = RepoMemoCore::boot(data.clone()).await.unwrap();
        let workspace = core.create_workspace(label.to_owned()).await.unwrap();
        (core, workspace.id, folder, data)
    }

    async fn sync(core: &RepoMemoCore, source_id: &str) -> RepoSyncReport {
        let job = core.begin_repo_sync(source_id).await.unwrap();
        core.run_repo_sync(source_id, &job.id).await.unwrap()
    }

    async fn clean_up(core: RepoMemoCore, folders: [PathBuf; 2]) {
        core.storage().close().await;
        for folder in folders {
            let _ = std::fs::remove_dir_all(folder);
        }
    }

    #[tokio::test]
    async fn a_linked_folder_is_indexed_and_left_untouched() {
        let files = ["a.md", "sub/b.txt"];
        let (core, workspace, folder, data) = linked("untouched", &files).await;
        let before = snapshot(&folder, &files);
        let link = folder.to_string_lossy();
        let check = core.check_folder_link(&workspace, &link).await.unwrap();
        assert!(check.folder && !check.is_git && !check.already_connected);
        assert_eq!((check.tracked_files, check.indexable_files), (2, 2));
        let source = core.connect_folder(&workspace, &link, None).await.unwrap();
        assert!(source.folder);
        assert!(core.connect_folder(&workspace, &link, None).await.is_err());
        assert_eq!(sync(&core, &source.id).await.added, 2);
        let listed = core.list_repo_files(&source.id).await.unwrap();
        assert!(listed.iter().all(|file| file.commit_sha.is_empty()));
        let figures = core
            .storage()
            .workspace_review_figures(&workspace, "2000-01-01")
            .await
            .unwrap();
        assert_eq!(figures.repositories, 0);
        assert_eq!(core.storage().system_statistics().await.unwrap().linked_folder_count, 1);
        core.remove_repo_source(&source.id).await.unwrap();
        assert_eq!(snapshot(&folder, &files), before);
        clean_up(core, [folder, data]).await;
    }

    #[tokio::test]
    async fn a_changed_added_and_removed_file_follow() {
        let (core, workspace, folder, data) = linked("follow", &["a.md", "b.md"]).await;
        let source = core
            .connect_folder(&workspace, &folder.to_string_lossy(), None)
            .await
            .unwrap();
        assert_eq!(sync(&core, &source.id).await.added, 2);
        write(&folder, "a.md", "a, rewritten\n");
        std::fs::remove_file(folder.join("b.md")).unwrap();
        write(&folder, "c.md", "c\n");
        let report = sync(&core, &source.id).await;
        assert_eq!((report.updated, report.removed, report.added), (1, 1, 1));
        assert!(sync(&core, &source.id).await.nothing_changed);
        clean_up(core, [folder, data]).await;
    }

    #[tokio::test]
    async fn a_git_checkout_is_not_linked_as_a_folder() {
        let (core, workspace, folder, data) = linked("checkout", &[".git/HEAD", "sub/a.md"]).await;
        let inside = folder.join("sub");
        let check = core
            .check_folder_link(&workspace, &inside.to_string_lossy())
            .await
            .unwrap();
        assert!(check.is_git);
        assert!(check.root_path.ends_with(&repo_name(&folder)));
        assert!(core
            .connect_folder(&workspace, &inside.to_string_lossy(), None)
            .await
            .is_err());
        clean_up(core, [folder, data]).await;
    }

    #[tokio::test]
    async fn a_missing_folder_keeps_what_was_indexed() {
        let (core, workspace, folder, data) = linked("missing", &["a.md"]).await;
        let source = core
            .connect_folder(&workspace, &folder.to_string_lossy(), None)
            .await
            .unwrap();
        sync(&core, &source.id).await;
        let moved = unique_dir("missing-moved");
        std::fs::rename(&folder, &moved).unwrap();
        let job = core.begin_repo_sync(&source.id).await.unwrap();
        assert!(core.run_repo_sync(&source.id, &job.id).await.is_err());
        assert_eq!(core.list_repo_files(&source.id).await.unwrap().len(), 1);
        assert_eq!(core.repo_source(&source.id).await.unwrap().status, "error");
        clean_up(core, [moved, data]).await;
    }

    #[tokio::test]
    async fn the_servers_own_data_is_not_linked() {
        let (core, workspace, folder, data) = linked("own-data", &["a.md"]).await;
        assert!(core
            .check_folder_link(&workspace, &data.to_string_lossy())
            .await
            .is_err());
        assert!(core
            .check_folder_link(&workspace, &std::env::temp_dir().to_string_lossy())
            .await
            .is_err());
        clean_up(core, [folder, data]).await;
    }

    #[test]
    fn what_is_within_a_folder() {
        let unreadable = ["sub".to_owned()];
        assert!(is_within("sub", &unreadable));
        assert!(is_within("sub/a.md", &unreadable));
        assert!(!is_within("subway/a.md", &unreadable));
    }
}
