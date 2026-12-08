# Briefs: BU. Personal edition, BV. Team installs, BW. Shipping 1.0 (V0.11.248 to V0.11.274)

Procedure: [README](README.md). Design: [ship plan §7](../2026-12-09-0.11-ship.md#7-shipping-who-installs-what) and decisions D2 to D4, D14, D18 and D19.

**Building.** Nothing in these tracks is built on the maintainer's machine by the implementing session. The Tauri and server builds run in the workflows (`.github/workflows/desktop-windows.yml`, `server-archives.yml`, `release-images.yml`). A row that changes a workflow says in *Try it* which workflow to run by hand and what to look for in its artifact.

**The desktop app today.**
- `apps/desktop/src-tauri/src/` holds `connection.rs` (the server address and its rules, `is_local_url`), `config.rs` (the configuration file), `updates.rs`, `deeplink.rs`, `files.rs`, `notice.rs` and `trust.rs`.
- It already depends on `keyring` with `windows-native`, and on the deep-link, dialog, http, notification, single-instance, updater and window-state plugins.
- Windows builds use NSIS (`tauri.conf.json`, `windows/hooks.nsh`) and an offline variant (`tauri.offline.conf.json`).
- `scripts/package-desktop.mjs` makes the handout.

## V0.11.248 Personal edition design (ADR 0010)

Write `docs/decisions/0010-personal-edition.md`. It answers:
- the sidecar's lifecycle (start, health, one restart, stop);
- the port (free, loopback, passed by argument, never fixed);
- the data folder (`%LOCALAPPDATA%\RepoMemo\data`);
- the profile's fixed settings;
- the owner's device sign-in (D3);
- updates (the app and the sidecar update together, one installer);
- what is not included (Office previews, mail, provider sign-in);
- moving to a team server.

Name the threats and their answers:
- another local user's process calling the loopback server: device secret plus per-install origin checks;
- a web page in a browser calling `127.0.0.1`: CORS refused, no cookies for foreign origins, and the device route not reachable from a browser origin.

## V0.11.249 Personal server profile

- **Read:** `apps/server/src/config.rs`, `check_config.rs` and `setup.rs`.
- **Do:** `REPOMEMO_PROFILE=personal` sets:
  - the bind address `127.0.0.1` (refuse anything else);
  - SQLite in `REPOMEMO_SERVER_DATA_DIR`;
  - `REPOMEMO_REGISTRATION=closed`;
  - mail off;
  - no `REPOMEMO_SYSTEM_ADMIN_EMAILS`;
  - smaller defaults for document readers (V0.11.124) and indexing concurrency;
  - setup mode never entered.
  - On first start, `REPOMEMO_BOOTSTRAP_SECRET_FILE` creates the single owner as a system administrator, then the file is deleted.
- **Tests:** the profile refuses `0.0.0.0`; a second registration is refused; the bootstrap works once.

## V0.11.250 Server inside the app

- **Do:**
  - In `tauri.conf.json` add `bundle.externalBin: ["binaries/repomemo-server"]`. Tauri expects the file named `repomemo-server-x86_64-pc-windows-msvc.exe`.
  - In `desktop-windows.yml`, build `cargo build --release -p repomemo-server` first and copy it into `apps/desktop/src-tauri/binaries/` with that name.
  - Add `binaries/` to `.gitignore`.
  - Add the shell sidecar permission to `capabilities/default.json` for this binary only, with its fixed arguments pattern.
- **Watch:** the offline config and the macOS and Linux workflows must keep building. Either add their triples or scope `externalBin` to a Windows-only config file merged in the Windows workflow (`tauri.personal.conf.json`). The second is safer for this line.

## V0.11.251 The app runs its own server

- **Do:** a new `apps/desktop/src-tauri/src/local_server.rs`:
  1. pick a free port (bind `127.0.0.1:0`, read it, close it);
  2. spawn the sidecar with `--profile personal --bind 127.0.0.1:<port> --data <dir>`;
  3. poll `/health` up to 30 s, showing the existing loading screen;
  4. on exit, restart once and show a notice (`notice.rs`); a second exit shows the error with *Open logs*;
  5. kill the child on app exit (`RunEvent::Exit`), and on Windows also with a job object so a crash of the app does not leave it running.
  - Logs go to `data\logs\server.log` with rotation.
- **Tests:** the existing Rust unit tests of the desktop crate (`testdata/`) get the port picker and the restart policy as pure functions.

## V0.11.252 First-run choice

`connection.rs` gains a mode `Local` beside the server address. The first screen (`components/DesktopConnect.tsx`) offers *On this computer* (the default) and *Connect to a team server* (today's flow). The user menu gets *Switch to…*. The choice is stored in the app's configuration. A managed configuration file (DESKTOP_ADMIN) that names a server hides the choice.

## V0.11.253 Device sign-in route

- **Do:** in the personal profile only, add `POST /v1/local/session`:
  - it takes the device secret and returns the same session cookies as a sign-in;
  - the server stores only the hash, written at bootstrap;
  - it refuses requests with an `Origin` header other than the app's, and is limited to 10 a minute;
  - on any other profile the route is not mounted (404).
- **Tests:** 404 on a team server; a wrong secret is refused and counted; a browser-like request with a foreign `Origin` is refused.

## V0.11.254 Signed in by the device

- **Do:**
  - Generate the device secret at first run and store it with `keyring` under the service `com.repomemo.desktop.local`. Pass it to the bootstrap and use it for `/v1/local/session` at each start.
  - Add an optional lock (Profile › Security in local mode): a password whose Argon2 hash is stored by the server like any password. When it is set, the app asks for it before calling the route.
- **Watch:** never write the secret to a file or a log. The bootstrap file of V0.11.249 is written, read and deleted within the first start.

## V0.11.255 Local models (D18)

- **Do:**
  - The desktop app probes, on loopback only:
    - Ollama: `GET :11434/api/tags`;
    - LM Studio: `GET :1234/v1/models`;
    - llama.cpp: `GET :8080/v1/models`.
  - Each probe has a 500 ms timeout.
  - Pass what answers to the CAIRN setup (`web/cairn-admin/SetupPanel.tsx`), which proposes one text model and one embedding model. The catalog already speaks Ollama and OpenAI-compatible endpoints (`crates/ai/src/catalog.rs`, `openai.rs`).
  - In the personal profile, `REPOMEMO_AI_ALLOWED_HOSTS` allows these loopback addresses by default.
- **Watch:** V0.11.110 refuses loopback under `*`. The personal profile names the three addresses explicitly instead of widening `*`.

## V0.11.256 Personal backups

Reuse the server's backups (`apps/server/src/backup.rs`):
- a schedule setting (daily) and a destination folder chosen in the app (`tauri-plugin-dialog`);
- keep 14;
- *Restore…* in the user menu stops the sidecar, restores and starts it.

Sealing is on by default, with a key in the keyring. Tell the person once that without the key the backup cannot be read, and offer to export the key.

## V0.11.257 Tray and capture (D19)

- **Do:**
  - A tray icon (Tauri's `tray-icon` feature) with *Open*, *Capture…* and *Quit*. Closing the window keeps the app in the tray in local mode, and the first time it says so in a notice.
  - *Capture…* opens a small window: a text field (prefilled from the clipboard when it holds text), a workspace picker (last used first) and *Save*. Saving creates a note in the workspace's `Inbox` folder, created if missing, through the existing note route.
  - No global shortcut.

## V0.11.258 Move to a team server

- **Do:** on a workspace in local mode, *Move to a team server…*:
  1. sign in to a team server in a dialog, reusing the connection rules of `connection.rs`;
  2. export the archive locally (the existing export route);
  3. send it to the team server's import dry run and show the report;
  4. on confirmation, import it and mark the local workspace archived (V0.11.73) with a note naming where it went.
- **Watch:** large archives stream from disk; never hold one in memory. The team server's import limits apply.

## V0.11.259 Personal installer

- **Do:** in `desktop-windows.yml`, a job builds `RepoMemo-Personal_<version>_x64-setup.exe` with the personal configuration, per-user NSIS, and a portable zip whose `data\` sits beside the program (a `portable` marker file tells the app).
  - The NSIS uninstaller (`windows/hooks.nsh`) asks *Also remove my data?*, unticked by default.
  - Record the installer's size in the changelog.
- **Unsigned** (D4): the job writes `SHA256SUMS`.

## V0.11.260 Personal guide

Write `docs/PERSONAL.md` covering install, first run, local models (Ollama, LM Studio, llama.cpp), backups and the key, capture, moving to a team server, what is not included, and uninstalling. Add a section in USER_GUIDE.md and a line in README.md.

## V0.11.261 Server installer for Windows

- **Do:** a WiX v4 project in `deploy/windows-msi/`, built in `server-archives.yml` on the Windows runner. It wraps what `deploy/direct/service/install.ps1` does:
  - files to `Program Files\RepoMemo`;
  - `ProgramData\RepoMemo` with its access list;
  - generated secrets in `repomemo.env`, never overwritten;
  - the service registered through `repomemo-server service install`;
  - a firewall rule for the chosen port.
  - With no database set, the server starts in setup mode, and the MSI's last page opens the setup address with the one-time code from the log.
- **Watch:** upgrades are major upgrades with the same `UpgradeCode`. Data and `repomemo.env` survive uninstall.

## V0.11.262 Desktop MSI for IT

`scripts/package-desktop.mjs --msi` builds Tauri's WiX target (`--bundles msi`) per machine, with the configuration file installed beside the program. The guide (DESKTOP_ADMIN.md) gives the `msiexec` line and the Intune and Group Policy steps.

## V0.11.263 Capacity measured

- **Do:** a load script, `scripts/load-test.mjs` (or k6 if the maintainer prefers; ask), against a server the maintainer starts with the retrieval fixture multiplied to 100,000 passages. It measures at 50 and 200 concurrent virtual people: search, Ask without a model (retrieval only), uploads of 1 MB files, and the dashboard and Overview loads.
- **Record:** p50 and p95 on SQLite and on PostgreSQL in `mindmap/technical/performance.md`, and a sizing table in DEPLOYMENT.md.
- **Needs a test run** by the maintainer. The implementing session writes the script and the procedure only.

## V0.11.264 One install page

Write `docs/INSTALL.md` as one table (who, what to download, the guide) and three short paths. Open README.md with it. Remove contradictions in DEPLOYMENT.md and QUICK_START.md (`npm run docs:check`).

## V0.11.265 Third-party notices

Use `cargo about generate` with a template committed in `about.hbs` and an allowed-licence list in `about.toml`, plus `license-checker`-style output for the npm production dependencies. Write `THIRD_PARTY_NOTICES.md` in each artifact: server archives, images, desktop and personal installers. CI fails on a licence outside the list (MIT, Apache-2.0, BSD-2 and BSD-3, ISC, MPL-2.0, Zlib, Unicode-3.0, CC0; ask before adding others).

## V0.11.266 Unsigned releases, verifiable (D4)

- **Do:**
  - Every Windows artifact gets a SHA-256 line in the release's `SHA256SUMS`, and a GitHub artifact attestation (`actions/attest-build-provenance`, pinned by hash).
  - Add a *Verify and run an unsigned download* section in DESKTOP_ADMIN.md and PERSONAL.md: `Get-FileHash`, `gh attestation verify`, SmartScreen's *More info → Run anyway*, and allowing by hash in Defender for IT.
  - Add a signing step that runs only when a certificate secret is set, so a later certificate needs no other change.

## V0.11.267 One release workflow

- **Read:** `release-images.yml`, `server-archives.yml`, the three `desktop-*.yml`, `scripts/release-notes.mjs`, `scripts/update-feed.mjs`, `scripts/check-release-tag.mjs`.
- **Do:** add `release.yml` on `v*` tags. It calls the existing workflows as reusable workflows (add `workflow_call` to each), collects their artifacts, writes `SHA256SUMS`, an SBOM (`cargo cyclonedx` and `npm sbom`), the signed `latest.json` (`update-feed.mjs`) and release notes from the changelog (`release-notes.mjs`), and creates a **draft** release.
- **Watch:** nothing is published until the maintainer publishes the draft. Run it on `v1.0.0-rc.1` in a fork first.

## V0.11.268 Updates from the release

`updates.rs`: when no managed feed is configured, the default endpoint is the GitHub release's `latest.json`, with the public key compiled in. Show the release notes from the feed before updating. A managed feed still wins. The personal installer's update replaces the sidecar with the app.

## V0.11.269 1.x compatibility

The version-mismatch check (`components/VersionMismatch.tsx` and the server's `build_info.rs`) compares the major version from 1.0 on: `0.x` keeps comparing the minor. Add a *Stability* section to API.md: what a 1.x minor may add and never remove or change, how deprecations are announced (one minor ahead, in the changelog and a `Deprecation` header), and that `/v1` stays until 2.0.

## V0.11.270 Upgrade from 0.x

Extend `scripts/upgrade-test.mjs` with fixtures of a database and an archive saved by 0.10 and by 0.11.113, committed small. The test opens and migrates each on SQLite, then runs `migrate-db` into a PostgreSQL service in CI. Write the 1.0 section of UPGRADING.md.

## V0.11.271 Privacy, support and reporting

Write three files and link them from README.md and the app's About dialog:
- `PRIVACY.md`: no telemetry, and what leaves the machine (the AI providers an administrator sets, update checks, mail, webhooks, tracker syncs);
- `SUPPORT.md`;
- `SECURITY.md`: private reporting through GitHub's security advisories, and what is in scope.

## V0.11.272 1.0 security review

Run the weekly sweep and triage it. Then `/security-sweep` over the diff since V0.11.66, with extra depth on identity, the setup mode, the PostgreSQL roles, the device sign-in and the loopback server of the personal edition. Fixes are rows inserted before this one.

## V0.11.273 Line evidence

Walk every row from V0.11.69 on, on a server on SQLite, a server on PostgreSQL and the personal edition, plus the browser journeys, the capacity figures and the benchmark. Record the walk in `mindmap/technical/release-evidence-0.11.273.md`.

## V0.11.274 Release candidate

Tag `v1.0.0-rc.1` after the maintainer's approval, let `release.yml` build the draft, and record every artifact's hash in `mindmap/technical/release-candidate-1.0.0-rc.1.md`. Any later code change invalidates the affected sign-offs.
