# Linked folders: implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Link a folder on the server into a workspace: read everything supported, copy nothing back, change nothing.

**Architecture:** A linked folder is a repository source whose metadata has `folder: true`. It reuses `repo_files`
(`blob_sha` holds the content hash), sync jobs, polling, indexing and Unlink, so there is no migration. The
"commit" of a folder is a fingerprint of every file's path, size and modification time, so the unchanged-check
and the polling work as they are.

**Tech Stack:** Rust (ingestion, api, server crates), React.

**Spec:** [2027-01-01-linked-folders-design.md](2027-01-01-linked-folders-design.md)

## Global Constraints

- Never write, rename, touch or delete anything under a linked folder. Only `read_dir`, `symlink_metadata`, `read`.
- Same guard as repositories: `RepoLinkPolicy::check`, `require_local_link_right`.
- Symbolic links and junctions are skipped, files and folders alike.
- Up to 10 MiB a file (`FORCED_MAX_FILE_BYTES`). Images are read. `DEFAULT_REPO_EXCLUDES` and hidden folders are left out.
- The maintainer runs tests. Here: `cargo check`, `cargo fmt`, `cargo clippy -D warnings`, `npm run typecheck`. Tests are written, not run.
- One commit per task, `v0.15.N Title` with area bullets, release row and changelog. No push.

## Review Focus

- A very large folder (a home folder, a drive): the check must stop counting and refuse past 20,000 files (Task 2).
- A file locked or unreadable mid-sync: reported as left out, its indexed copy kept, the sync goes on (Task 3).
- The folder renamed or unplugged: the sync fails with the path and removes nothing (Task 3).
- The same folder linked twice: the check says it is already linked and connect refuses (Task 3).
- A folder that becomes a Git checkout after linking: it goes on syncing, and `.git` is never read (Task 2).

---

### Task 1: Which files a folder gives

**Files:** Modify `crates/ingestion/src/repo.rs` (rules and tests).

**Produces:** `RepoFileRules { folder: bool, .. }` (`Default` false).

- [ ] Test `a_linked_folder_reads_images_and_ten_megabytes`: with `folder: true`, `classify_repo_file("a.png", 10, &rules)` is `Ok` with `ArtifactType::Image`; `("a.md", 5 * 1024 * 1024)` is `Ok`; `("a.md", FORCED_MAX_FILE_BYTES + 1)` is `Err("larger than 10 MB")`; `(".cache/a.md", 10)` is `Err`. With `folder: false` the image and the 5 MB file stay `Err`.
- [ ] Implement in `classify_repo_file`.
- [ ] `cargo check -p repomemo-ingestion`; commit.

### Task 2: Reading a folder

**Files:** Create `crates/api/src/folder_scan.rs` (code and tests); modify `crates/api/src/lib.rs` (`mod folder_scan;`).

**Produces:**
```rust
pub(crate) struct FolderScan {
    pub files: Vec<TreeFile>,   // path relative, '/' separated; blob_sha empty; size_bytes set
    pub fingerprint: String,    // content_hash of "path\0size\0mtime\n" for every file, in path order
    pub git_roots: Vec<String>, // folders below the root that hold `.git`, left out of `files`
    pub unreadable: Vec<String>,
}
pub(crate) const MAX_FOLDER_FILES: usize = 20_000;
pub(crate) fn scan_folder(root: &Path) -> Result<FolderScan>;
```

- [ ] Tests over a temporary folder: `lists_nested_files_in_path_order`; `leaves_out_git_checkouts_below` (a `sub/.git` puts `sub` in `git_roots`, none of its files listed); `does_not_follow_links` (unix only); `fingerprint_changes_with_a_file_and_not_otherwise`; `refuses_more_than_the_most_files`.
- [ ] Implement with an explicit stack over `read_dir`; never descends into `.git` or a default-excluded folder. Called through `spawn_blocking`.
- [ ] `cargo check -p repomemo-api`; commit.

### Task 3: Linking and syncing

**Files:** Modify `crates/domain/src/lib.rs`, `crates/api/src/repo_sync.rs`; regenerate `apps/desktop/src/generated/domain.ts` (`npm run types:generate`).

**Consumes:** `scan_folder`, `RepoFileRules.folder`.

**Produces:**
- `RepoSource.folder: bool`; `RepoAccessCheck.folder: bool`, `.is_git: bool`, `.git_roots: Vec<String>`.
- `RepoSourceMetadata.folder: bool`.
- `RepoMemoCore::check_folder_link(&self, workspace_id: &str, link: &str) -> Result<RepoAccessCheck>`
- `RepoMemoCore::connect_folder(&self, workspace_id: &str, link: &str, name: Option<String>) -> Result<RepoSource>`

- [ ] Tests beside the repository sync tests: `a_linked_folder_is_indexed_and_left_untouched` (names, sizes and mtimes equal before and after sync and unlink); `a_changed_added_and_removed_file_follow`; `a_git_checkout_is_not_linked_as_a_folder` (check returns `is_git`, connect is an error); `a_missing_folder_keeps_what_was_indexed`.
- [ ] Check: policy, then `GitRepo::open` — success means `is_git: true` with `root_path` the repository root; otherwise scan and count what the rules keep. `commit` is the fingerprint, branch `None`.
- [ ] Sync: in `sync_repo` and `repo_head`, branch on `metadata.folder`: re-check the policy on the canonical root, scan, take the fingerprint as the commit, read with `std::fs::read`, set each file's `blob_sha` to its content hash before comparing (so renames pair by content), metadata `origin: "linked_folder"`, no git history, owners or overview.
- [ ] shortcut: every file is read again when the fingerprint moves; keep size and mtime per file if that is slow.
- [ ] `cargo check`; commit.

### Task 4: The routes

**Files:** Modify `apps/server/src/repositories.rs`, `apps/server/src/tests/` (repository tests), `docs/DEVELOPMENT_COMMANDS.md`.

**Produces:** `RepositoryLinkRequest.folder: bool` on the existing check and connect routes. No new route.

- [ ] Test `a_folder_link_needs_the_local_link_right`: a workspace administrator gets 403 unless `local_repository_linkers` is `workspace_admins`; a path outside `REPOMEMO_REPO_ROOTS` is refused with the same words as a repository.
- [ ] Route `folder: true` to the two new core functions after `require_local_link_right`; a remote address with `folder` is refused.
- [ ] `cargo check -p repomemo-server`; commit.

### Task 5: Linking from the ledger

**Files:** Create `apps/desktop/src/web/workspace/LinkDialogs.tsx`; modify `EvidenceSection.tsx`, `lib/api/repositories.ts`, `web/repositories/RepositoriesPanel.tsx` (folders left out of the list), `test/evidenceSectionPieces.test.tsx`.

**Produces:** `LinkFolderDialog` and `LinkRepositoryDialog({ open, onClose, initialLink, ... })`; the second uses `RepositoryFields`, `RepositoryCheckResult` and `connectSharedRepository`.

- [ ] Tests: `offers to link a git folder as a repository` (check returns `is_git` → warning, *Link as repository* opens with the path filled, no connect call for the folder); `lists the checkouts below`.
- [ ] Buttons *Link folder* and *Link repository* beside *Upload*, for those who can manage the workspace, as the Repositories page decides it.
- [ ] `npm run typecheck`; commit.

### Task 6: Browsing a linked folder

**Files:** Create `apps/desktop/src/lib/folderTree.ts` and `test/folderTree.test.ts`; modify `EvidenceSection.tsx`, `docs/USER_GUIDE.md`, `mindmap/FUNCTIONAL_MINDMAP.md`, `mindmap/TECHNICAL_MINDMAP.md`.

**Produces:** `listAt(files: RepoFile[], path: string): { folders: string[]; files: RepoFile[] }`.

- [ ] Test: `["a.md","x/b.md","x/y/c.md"]` at `""` gives folders `["x"]`, files `a.md`; at `"x"` gives `["y"]`, `b.md`.
- [ ] Top level shows each linked folder as a card marked *Linked* with its path; opening it browses with `listAt`, in the ledger's breadcrumb, back and forward. Its menu has *Sync now* and *Unlink* (confirm: "Nothing on disk is touched"). No select, rename, move, delete, new folder, note or upload inside.
- [ ] `npm run typecheck`; commit.
