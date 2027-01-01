# Linked folders in the Evidence ledger: design

Status: **approved** 2027-01-01, approach A (the server keeps a copy of each file).

## Why

Bring existing folders into a workspace without uploading a large number of files. RepoMemo keeps the
folder's path, reads everything in it that it supports, and never changes anything there.

## Approaches

| | How | Trade-off |
|---|---|---|
| **A. A new kind of source beside repositories (proposed)** | Reuse the repository machinery: allowed folders, permissions, sync jobs, extractors. A folder lister and reader take git's place. | Search, previews, citations and CAIRN work as they do now. The server keeps a copy of each file's bytes, as it does for repositories, so it takes disk space. |
| B. Keep paths only, read the disk on demand | Store the extracted text and the path; open the original when someone views or downloads it. | No second copy of the bytes. Every reader of a file's content has to change, and a moved or offline folder breaks previews. |

A is the smaller and safer change. B can follow if disk use turns out to matter.

## What the person sees

- The ledger's bar gets **Link folder** and **Link repository**, beside *Upload*.
- **Link repository** opens the form the Repositories page already has, in a dialog.
- **Link folder** asks for a path on the server and a name, then checks it:
  - the path is a Git checkout, or is inside one: a warning, and **Link as repository** with the path filled
    in. It is not linked as a plain folder.
  - it holds Git checkouts deeper down: they are listed, each with *Link as repository*; linking the folder
    leaves them out.
  - otherwise the check says how many files will be read, how many are left out and why.
- A linked folder shows in the ledger as a folder marked *Linked*, with its path. Its subfolders are browsed
  like any other.
- Files in it are read-only: no rename, move, edit or delete, and nothing can be added. The folder's menu has
  **Sync now** and **Unlink**. Unlink removes what RepoMemo indexed and touches nothing on disk.

## Rules

- **Never write.** Files are opened for reading only. A test links a folder and asserts its names, sizes and
  modification times are unchanged after a sync and an unlink.
- **Same guard as repositories:** `REPOMEMO_REPO_ROOTS`, *Who can link a local repository*, no network shares
  unless a root is on one. Links and junctions inside the folder are not followed, so it cannot reach outside.
- **Everything we support** is read: text, code, Markdown, Office, PDF, OneNote, mail and images, up to
  10 MiB a file. Left out, and reported: other types, larger files, hidden folders, dependency and build
  folders, and files that look like secrets (the repository rules).
- **Sync** runs on the repository polling interval and on *Sync now*. Size and modification time decide what
  to read again; the content hash decides what changed. A file gone from disk leaves the index.
- An unreadable or missing folder keeps what was indexed and shows the error.

## Not in this

- Picking a folder from the browser's own computer when the server is elsewhere: a browser cannot give a
  lasting path. A native folder picker in the desktop app can follow.
- Watching the disk for changes as they happen.
- Writing back to the folder, in any form.

## Left to the builder

The tables (extend the repository source with a kind, or a table of its own), the route names, and the split
into releases.
