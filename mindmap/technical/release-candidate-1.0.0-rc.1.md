# Release candidate 1.0.0-rc.1

> **State: not made.** No tag exists, nothing was pushed and no artifact was built. Tagging needs the maintainer's approval.
> Prepared 2026-12-10 at V0.11.274.

## Before tagging

| # | Step | State |
|---|---|---|
| 1 | Settle **SW-2** (row V0.11.275): the update feeds, quick start and images must name a repository the maintainer controls. An installed app keeps the feed address it was built with, so this cannot be corrected after people install | open |
| 2 | Push, and have CI pass, tests included | open |
| 3 | Do the walk of [the evidence record](release-evidence-0.11.273.md#the-walk) | open |
| 4 | Decide whether 1.0 ships without PostgreSQL (V0.11.168–198), knowledge depth (199–225) and decisions and glossary (226–233) | open |
| 5 | Add a `LICENSE` file, confirm the three OFL fonts, turn on private vulnerability reporting | open |
| 6 | Set the signing secrets, if the files are to be signed and the app is to update itself ([Make A Release](../../docs/DEVELOPMENT_COMMANDS.md#make-a-release)) | open |

## Making it

A tag must be `v` plus the version in `package.json`, and the release page is written from that version's changelog entry. So
the candidate is one commit and one tag:

1. Set the version, and add a `## V1.0.0 (date)` entry to `CHANGELOG.md` saying what 1.0 is.

   ```powershell
   node scripts/set-version.mjs 1.0.0
   ```

2. Commit, then check the tag.

   ```powershell
   npm run tag:check -- v1.0.0-rc.1
   ```

3. Tag and push. `release.yml` builds everything and writes a **draft**, marked as a pre-release. Publishing it pushes no
   container image.

## The candidate

| | |
|---|---|
| Commit | pending |
| Tag | `v1.0.0-rc.1`, pending |
| Workflow run | pending |

Copy every line of the draft's `SHA256SUMS` here:

| File | SHA-256 |
|---|---|
| pending | pending |

Expected among them: three server archives and the server MSI, the desktop installers and the personal edition's, the container
files and `quickstart.sh`, three `*.cdx.json` bills of materials, and `latest.json` with `latest-personal.json` when the update
key is set.

## Sign-offs

Each holds for the commit above only. **A later code change invalidates the sign-offs it touches**, and takes a new candidate
(`-rc.2`).

| Checked on this commit | By | Date |
|---|---|---|
| CI | | |
| The walk, team server | | |
| The walk, personal edition | | |
| Installers and update | | |
| Upgrade from 0.9.176 and 0.11.113 | | |
| Release notes and documentation | | |
