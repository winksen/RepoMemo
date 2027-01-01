//! What a linked folder holds (V0.15.60).
//!
//! A linked folder is read where it is and never written to: this module only
//! lists folders and reads metadata. Symbolic links and junctions are not
//! followed, so a folder cannot reach outside what was linked. A Git checkout
//! below it is left out, to be linked as a repository.

use std::path::Path;
use std::time::UNIX_EPOCH;

use anyhow::{Context, Result};
use repomemo_git::TreeFile;
use repomemo_ingestion::repo::{classify_repo_file, RepoFileRules};
use repomemo_storage::StorageEngine;

/// A folder with more files than this is refused: linking a whole drive by mistake must not hold the server.
pub(crate) const MAX_FOLDER_FILES: usize = 20_000;

#[derive(Debug, Default)]
pub(crate) struct FolderScan {
    /// In path order, paths relative to the folder with `/` separators; `blob_sha` is empty until the file is read.
    pub files: Vec<TreeFile>,
    /// Changes whenever the path, size or modification time of a file that is read does: a folder's stand-in for a
    /// commit.
    pub fingerprint: String,
    /// Folders below the root that are Git checkouts, left out of `files`.
    pub git_roots: Vec<String>,
    /// Folders not entered, with why (hidden, dependency or build folders, links).
    pub skipped: Vec<(String, String)>,
    /// Files and folders that could not be read: what was indexed of them is kept.
    pub unreadable: Vec<String>,
}

pub(crate) fn scan_folder(root: &Path) -> Result<FolderScan> {
    scan_folder_up_to(root, MAX_FOLDER_FILES)
}

fn scan_folder_up_to(root: &Path, most: usize) -> Result<FolderScan> {
    let rules = RepoFileRules {
        folder: true,
        ..Default::default()
    };
    let mut scan = FolderScan::default();
    let mut stamps = Vec::new();
    let mut pending = vec![(root.to_path_buf(), String::new())];
    while let Some((directory, prefix)) = pending.pop() {
        let entries = match std::fs::read_dir(&directory) {
            Ok(entries) => entries,
            Err(error) if prefix.is_empty() => {
                return Err(error).with_context(|| format!("the folder {} cannot be read", root.display()));
            }
            Err(_) => {
                scan.unreadable.push(prefix.trim_end_matches('/').to_owned());
                continue;
            }
        };
        for entry in entries {
            // A listing cut short would look like files deleted, so it fails the whole scan.
            let entry = entry.with_context(|| format!("the folder {} cannot be listed", directory.display()))?;
            let name = entry.file_name();
            let Some(name) = name.to_str() else {
                let path = format!("{prefix}{}", name.to_string_lossy());
                scan.skipped.push(("name is not valid Unicode".to_owned(), path));
                continue;
            };
            if name == ".git" {
                continue;
            }
            let path = format!("{prefix}{name}");
            // `file_type` does not follow links, and junctions count as links.
            let Ok(file_type) = entry.file_type() else {
                scan.unreadable.push(path);
                continue;
            };
            if file_type.is_symlink() {
                scan.skipped.push(("a link, not followed".to_owned(), path));
            } else if file_type.is_dir() {
                // The rules that leave out a file's folder are asked about a file that would sit in it.
                match classify_repo_file(&format!("{path}/x.txt"), 0, &rules) {
                    Err(reason) => scan.skipped.push((reason, path)),
                    Ok(_) if entry.path().join(".git").exists() => scan.git_roots.push(path),
                    Ok(_) => pending.push((entry.path(), format!("{path}/"))),
                }
            } else {
                let Ok(metadata) = entry.metadata() else {
                    scan.unreadable.push(path);
                    continue;
                };
                if scan.files.len() >= most {
                    repomemo_domain::bail_invalid!(
                        "The folder holds more than {most} files. Link a folder below it instead."
                    );
                }
                // Only files that are read count towards the fingerprint: a log or a lock file that keeps changing
                // must not sync the folder over and over.
                if classify_repo_file(&path, metadata.len(), &rules).is_ok() {
                    let modified = metadata
                        .modified()
                        .ok()
                        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
                        .map_or(0, |since| since.as_nanos());
                    stamps.push(format!("{path}\0{}\0{modified}\n", metadata.len()));
                }
                scan.files.push(TreeFile {
                    path,
                    blob_sha: String::new(),
                    size_bytes: metadata.len(),
                });
            }
        }
    }
    scan.files.sort_by(|left, right| left.path.cmp(&right.path));
    scan.git_roots.sort();
    stamps.sort();
    scan.fingerprint = StorageEngine::content_hash(stamps.concat().as_bytes());
    Ok(scan)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    fn folder(name: &str, files: &[&str]) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!("repomemo-scan-{name}-{}-{nanos}", std::process::id()));
        for file in files {
            let path = root.join(file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, file).unwrap();
        }
        root
    }

    fn paths(scan: &FolderScan) -> Vec<&str> {
        scan.files.iter().map(|file| file.path.as_str()).collect()
    }

    #[test]
    fn lists_nested_files_in_path_order() {
        let root = folder("nested", &["b.md", "a/z.md", "a/b/c.md"]);
        let scan = scan_folder(&root).unwrap();
        assert_eq!(paths(&scan), ["a/b/c.md", "a/z.md", "b.md"]);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn leaves_out_git_checkouts_and_hidden_and_build_folders() {
        let root = folder(
            "out",
            &[
                "a.md",
                "sub/.git/HEAD",
                "sub/b.md",
                ".cache/c.md",
                "node_modules/d.js",
                ".git/HEAD",
            ],
        );
        let scan = scan_folder(&root).unwrap();
        assert_eq!(paths(&scan), ["a.md"]);
        assert_eq!(scan.git_roots, ["sub"]);
        let mut skipped = scan.skipped.iter().map(|(_, path)| path.as_str()).collect::<Vec<_>>();
        skipped.sort_unstable();
        assert_eq!(skipped, [".cache", "node_modules"]);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn does_not_follow_links() {
        let outside = folder("outside", &["secret.md"]);
        let root = folder("links", &["a.md"]);
        std::os::unix::fs::symlink(&outside, root.join("away")).unwrap();
        std::os::unix::fs::symlink(outside.join("secret.md"), root.join("secret.md")).unwrap();
        assert_eq!(paths(&scan_folder(&root).unwrap()), ["a.md"]);
        std::fs::remove_dir_all(root).unwrap();
        std::fs::remove_dir_all(outside).unwrap();
    }

    #[test]
    fn fingerprint_changes_with_a_file_and_not_otherwise() {
        let root = folder("print", &["a.md"]);
        let first = scan_folder(&root).unwrap().fingerprint;
        assert_eq!(scan_folder(&root).unwrap().fingerprint, first);
        std::fs::write(root.join("yarn.lock"), "left out").unwrap();
        assert_eq!(scan_folder(&root).unwrap().fingerprint, first);
        std::fs::write(root.join("a.md"), "longer than before").unwrap();
        assert_ne!(scan_folder(&root).unwrap().fingerprint, first);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn refuses_more_than_the_most_files() {
        let root = folder("many", &["a.md", "b.md", "c.md"]);
        assert!(scan_folder_up_to(&root, 3).is_ok());
        assert!(scan_folder_up_to(&root, 2).is_err());
        std::fs::remove_dir_all(root).unwrap();
    }
}
