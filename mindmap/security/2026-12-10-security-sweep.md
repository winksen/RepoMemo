# Security sweep: before 1.0 (V0.11.272)

> **Date:** 2026-12-10 · **Code:** V0.11.271 reviewed, fixes in V0.11.272 · **Line:** [RELEASES_0.11](../RELEASES_0.11.md) · **Plan row:** [BW](../plans/ship-briefs/bu-bw-shipping.md) · **Before it:** [the 0.11 security review](2026-12-05-0.11-security-review.md)

## Scope and method

The changes since V0.11.66 that open a new surface: the personal edition (its local server, device sign-in, lock, backups,
tray, model detection and the move to a team server), the Windows server installer and install script, setup mode, the identity
and session changes, the three new routes, and the release workflow. **Deep layers:** authentication and sessions (A), and the
Windows deployment part of dependencies, CI and deployment (G).

**This is a review by reading the code.** No server was started, no installer was run, no test was executed and nothing was
attacked or penetration-tested. The one thing tried is the new ownership check of the install scripts, run by itself against two
folders.

| Scanner | Outcome |
|---|---|
| cargo-deny (advisories, sources) | Passed |
| npm audit, production at *high*; with development tools at *moderate* | Passed, no vulnerability |
| osv-scanner over both lockfiles | 20 entries, triaged below |
| gitleaks over history | **Not covered**: not installed on this machine |
| zizmor 1.33.1, medium and above | No finding |
| `npm run container:check` | Passed |

**OSV triage.** `rsa`, `crypto-bigint`, `curve25519-dalek`, `chrono` and the six `zip` advisories are already accepted in
`deny.toml` with a reason and a date to look again. `rustix` 1.1.5 had a compatible fix (SW-6). The rest are notices that a crate
deep in the desktop app's or the document reader's tree is unmaintained (`proc-macro-error`, `ttf-parser`, `zbus_names`,
`zvariant`, `zvariant_derive`) or unsound in a function RepoMemo does not call (`glib`'s string iterator, Linux only).

## Findings

| # | Severity | Finding | Status |
|---|---|---|---|
| SW-1 | **High** | **The Windows installers trusted a data folder or settings file made by anyone.** Any account may make a folder under `C:\ProgramData`. A standard user who made `RepoMemo` there before the server was installed kept ownership of it (`icacls /grant:r` removes neither the owner nor other grants), and a `repomemo.env` left in it was used as it stood (`deploy/windows-msi/configure.ps1`, `deploy/direct/service/install.ps1`). The server would then run with their session key and settings: every account and file, once people used it | **Fixed:** both scripts refuse a folder or settings file that an administrator did not make (`configure.ps1:19`, `install.ps1:65`) |
| SW-2 | **High**, needs validation | **Releases are made in one repository and fetched from another.** The `origin` remote is `winksen/RepoMemo`, but the app's update feeds (`apps/desktop/src-tauri/src/updates.rs:23`), the quick start's `curl … \| sh` (`docs/INSTALL.md:25`), the default container images (`docker-compose.yml:37`) and the download verification commands (`docs/PERSONAL.md:101`) name `repomemo/repomemo`. If the maintainer does not control that organization and its package namespace, whoever does runs code on anyone who follows the guides. App updates are signed, so they cannot be forged this way, only withheld. **To validate:** who owns `github.com/repomemo` | **Open, the maintainer's decision.** Row V0.11.275; settle it before the 1.0 candidate is tagged |
| SW-3 | Medium, needs validation | **The installer's `PORT` property reached a command line that runs as SYSTEM unchecked.** It is a property a caller may set (`deploy/windows-msi/RepoMemo.wxs:49`); a value holding a quote added further parameters to `configure.ps1`, such as `-DataDir`, before the script checked the port. **To validate:** whether a standard user can pass it on a repair on a patched Windows | **Fixed:** the installer refuses a `PORT` that is not a number (`RepoMemo.wxs:23`) |
| SW-4 | Low | **The personal edition takes whatever answers its port to be its server.** The app picks a free port, starts the server and waits for any successful `/health` (`local_server.rs:325`), then sends the device secret there (`local_server.rs:432`). Another account on the same computer that took the port in that moment, or after the server stopped, would receive it. The port is random and the window short | **Fixed in V0.11.276:** the app asks the server to prove it holds a key given to that process only, before it sends anything |
| SW-5 | Info | The shell's sign-in for moving a workspace took any server address from the page in every build, though only a window working on this computer has a use for it (`move_workspace.rs:93`) | **Fixed:** refused unless the app works on this computer |
| SW-6 | Info | `rustix` 1.1.5 (RUSTSEC-2026-0486, unsound extended-attribute calls) in the console and desktop app. RepoMemo calls none of them | **Fixed:** the lockfile takes 1.1.6 |
| SW-7 | Info | The release's `draft` job, the one that may write to the repository, also compiles `cargo-cyclonedx` (`.github/workflows/release.yml:102`). The version is pinned and its lockfile used | Open: move the bill of materials to a job that only reads, when the workflow is next changed |

## Reviewed with no finding (by reading)

- **Device sign-in** (`personal.rs`). The route exists in the personal profile only. A browser page that is not the app is refused
  by its `Origin` before the secret is looked at; tries are limited to ten a minute; the secret is stored hashed; with the lock on,
  the password is asked too. The owner is made once from a file that is then removed.
- **Personal profile.** Whatever the environment says it listens on `127.0.0.1` only, registration, the setup pages, mail, public
  publications and trusted proxies are off, and the local model servers are allowed host by host. The shell removes every
  `REPOMEMO_` variable before starting it.
- **Setup mode.** Needs the setup pages on, a server with no administrator and the right code; wrong codes lock the address out.
- **Identity and sessions.** Nothing is linked, enrolled or synced until the confirmation step has seen the proof and code. A
  refresh with two sign-in cookies is refused and the cookie cleared.
- **Archived workspaces** are read-only through the one check every write passes; only the owner acts on them. Job retry needs a
  system administrator who may change things; archive and clean-up need the workspace's owner.
- **Shell commands.** A restore takes a backup's own name only and gets the key by environment, not on the command line. The move to
  a team server requires HTTPS off the local network, follows no redirect and checks ids before putting them in an address. The
  model probe asks three fixed loopback addresses and caps what it reads. Update installs check the signature before anything stops.
- **Preview cache.** File names come from the content hash and extension, reduced to letters and digits.
- **Release workflow.** Reads by default, one job writes, actions pinned by commit, secrets passed by name, nothing publishes by
  itself, and a published release is never rewritten.

## Not covered

- **PostgreSQL roles.** The PostgreSQL backend is not built (rows V0.11.168 to V0.11.198), so there are none to review.
- gitleaks, and the weekly sweep workflow's Semgrep, Trivy and released-image results.
- Running anything: the installers on a Windows machine, the personal edition with a second account, a live identity provider.
- The changes that were themselves fixes of the December audit (V0.11.99 to V0.11.140) were not audited a second time line by line.
- SW-1 and SW-3 have no automated test; nothing in the repository runs the installers.

## Rows

V0.11.275 (SW-2) and V0.11.276 (SW-4) in [RELEASES_0.11](../RELEASES_0.11.md). SW-7 goes with the next change to the release workflow.
