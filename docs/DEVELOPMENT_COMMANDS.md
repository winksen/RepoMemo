# RepoMemo Development Commands

Run these from the repository root unless a command says otherwise.

## Install Dependencies

```powershell
npm.cmd install
```

Why: downloads the React, Vite, Tauri CLI, and UI icon dependencies declared in `package.json`.
Run this again whenever `package.json` changes, such as after adding a Tauri plugin.

## Typecheck The Frontend

```powershell
npm.cmd run typecheck
```

Why: verifies the TypeScript React shell and Tauri command client types.

## Build The Frontend

```powershell
npm.cmd run build
```

Why: verifies the production Vite bundle that Tauri will load in packaged builds.

## Run The Web Preview Shell

```powershell
npm.cmd run web:dev
```

Why: starts the React UI in browser-preview mode. This does not launch the native Tauri shell, but it lets you inspect the interface quickly.

## Verify The Rust Workspace

The icon set is committed (V0.4.51: made from the logo, `apps/desktop/public/RM-logo.svg`). Make it again only when the logo changes:

```powershell
npm run icons
```

Why: Tauri's own icon command draws every size the installer, Windows, macOS and Linux use from the logo; the Windows resource build needs `apps/desktop/src-tauri/icons/icon.ico`.

```powershell
cargo check
```

Why: verifies Rust crates, Tauri command wiring, SQLx migrations, and compile-time Rust dependencies.

This requires Rust/Cargo to be installed and available on `PATH`.
See `docs/WINDOWS_SETUP.md` if PowerShell reports `cargo` as not recognized.

`.cargo/config.toml` turns incremental builds off (V0.11.454): their cache grew `target/` past 50 GB. If `target/` is large anyway, `cargo clean` empties it, and `cargo clean --profile dev` empties only the debug builds.

## Package The Desktop App For One Server

```powershell
$env:REPOMEMO_PRESET_SERVER = "https://memo.example.com"
npm run tauri:build --workspace @repomemo/desktop
```

Why: the address is compiled into the app (V0.4.46). An app packaged this way opens on its server's sign-in page with no address field,
ignores any address saved by an earlier run and cannot be pointed elsewhere (*Change server* is gone and the shell refuses it). The
address is checked by the rules of a typed one (`https://`, or `http://` on your own network, nothing after the host), and a bad one
stops the app at start with a message that names it. Without the variable, the app asks for an address as before.

## Build The App With The Update Key

```powershell
$env:REPOMEMO_UPDATE_PUBKEY = "<the text of the .pub file of your signing key pair>"
npm run tauri:build --workspace @repomemo/desktop
```

Why: `REPOMEMO_UPDATE_PUBKEY` (V0.4.56) is the public key the project's release updates are signed with, compiled into the app so that the
person's *Check for updates* can look at the project's releases. Make the pair once with `npx tauri signer generate`; keep the private
key and its password as the repository secrets `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`, and put the public
text in the repository variable `REPOMEMO_UPDATE_PUBKEY`, which CI passes to the build and which decides whether a tag publishes the signed
update. A build without it never looks at the project's releases.

## Where The Desktop App Keeps Its Files

The configuration folder, the saved session, the web view's data and the (absent) logs, on each system, and how to find, change and remove each:
[DESKTOP_FILES.md](DESKTOP_FILES.md) (V0.4.61).

## The Desktop App On Linux

The *Desktop Linux* workflow (V0.4.59; run it by hand from the Actions page, or take a tag's) builds on Ubuntu 22.04 and keeps the artifact
`desktop-linux-x64`: `RepoMemo_<version>_amd64.AppImage`, `RepoMemo_<version>_amd64.deb`, `RepoMemo-<version>-1.x86_64.rpm` (for Fedora and RHEL-like systems; CI reads it but installs none), the bare `repomemo-desktop` program and
`SHA256SUMS`. Ubuntu 22.04 is used on purpose: it has the oldest glibc and WebKitGTK 4.1 that a current Ubuntu or Debian still carries, so
the AppImage runs on newer systems too. CI starts the AppImage and the installed `.deb` on a display of its own and requires a live window
titled RepoMemo, and checks that the package registers `repomemo://` links.

- **Libraries.** To *build*: `build-essential pkg-config file patchelf libssl-dev libgtk-3-dev librsvg2-dev libwebkit2gtk-4.1-dev
  libayatana-appindicator3-dev libxdo-dev`. To *run* the `.deb`, `apt` pulls what it names (`libwebkit2gtk-4.1-0`, GTK 3 and `xdg-utils`,
  which opens links outside the app). The AppImage carries most libraries but needs FUSE 2 (`sudo apt install libfuse2` on Ubuntu 22.04 and
  later), or run it with `APPIMAGE_EXTRACT_AND_RUN=1`.
- **The session** is kept in the Secret Service (GNOME Keyring or KWallet), so a desktop session with one running is needed to stay signed in.
- **Preset and file.** `REPOMEMO_PRESET_SERVER` at build time and `repomemo-desktop.json` work as on Windows; the file goes beside the program
  (next to the AppImage, or `/usr/bin` for the package) or in `~/.config/com.repomemo.desktop/`. `desktop:package --from` is Windows-shaped
  (a zip with an `.exe`); on Linux hand out the AppImage or the `.deb` with the file beside it.
- **The personal edition** (V0.15.21) is the `personal` job of the same workflow: the server is built first and packed beside the app
  (`tauri.personal.conf.json`), the files are named `RepoMemo-Personal_*` and kept as `desktop-linux-personal-x64`. CI opens it on Ubuntu, tries
  its server with `node scripts/try-personal.mjs <server program>`, and installs and removes the packages in Debian and Fedora containers.
- **Not yet.** Linux arm64. (Updates: the feeds list the AppImage, the `.deb` and the `.rpm` since V0.15.23; a package is installed with the person's
  password.)

## The Desktop App On macOS

The *Desktop macOS* workflow (V0.4.60; by hand from the Actions page, or a tag's) builds one **universal** `RepoMemo_<version>_universal.dmg` on
a macOS runner, a single app that runs on Apple silicon and on Intel, and keeps it with `SHA256SUMS` as the artifact `desktop-macos-universal`.
CI checks that the program holds both architectures (`lipo`), that the bundle is correctly signed (`codesign --verify --deep --strict`) and
registers `repomemo://` links, and opens it once. macOS 12 or later, the oldest supported; an older macOS says itself that the app
needs a newer one.

- **Signed and notarized, when the repository has the Apple credentials:** the secrets `APPLE_CERTIFICATE` (a base64 `.p12` of a *Developer ID
  Application* certificate), `APPLE_CERTIFICATE_PASSWORD` and `APPLE_SIGNING_IDENTITY` sign the app; adding `APPLE_ID`, `APPLE_PASSWORD` (an
  app-specific password) and `APPLE_TEAM_ID` has Apple notarize it, and CI then requires `spctl --assess` and `stapler validate` to pass. Only the
  build step reads them. The app then opens with a double click.
- **Without them** the app is signed *ad hoc* (an Apple-silicon Mac will not start a program with no signature at all) and is not notarized; the
  log says so. Gatekeeper then asks: control-click the app, *Open*, *Open*; or for a downloaded file, `xattr -dr com.apple.quarantine
  /Applications/RepoMemo.app`. IT can allow it by its team or by the hash in `SHA256SUMS`.
- **Preset and file.** `REPOMEMO_PRESET_SERVER` at build time and `repomemo-desktop.json` work as on the other systems; the file goes in
  `~/Library/Application Support/com.repomemo.desktop/`, or beside the program inside the bundle (`RepoMemo.app/Contents/MacOS/`, which breaks the
  signature, so prefer the folder). The session is kept in the Keychain.
- **Not yet.** Signed updates for macOS (the feed carries Windows only).

## Check That The Desktop App Stays The Web Client

```powershell
npm run desktop:check
```

Why: the app is the web client in a window (V0.4.58). The command fails when a file or a style exists for the desktop alone and is not listed,
with its reason, in `apps/desktop/desktop-only.json`; a listed entry that is gone, or has no reason, fails too. CI runs it with the other
checks, and `npm run desktop:parity:test` tests the command.

## Windows Code Signing And The SmartScreen Warning

**Signing (V0.4.57).** When the repository has the secrets `WINDOWS_CERTIFICATE` (a code-signing certificate as a base64 `.pfx`) and
`WINDOWS_CERTIFICATE_PASSWORD`, the *Desktop Windows* workflow imports it in the one step that needs it, builds with the certificate's
thumbprint (SHA-256, timestamped, so the signature outlives the certificate), and then **fails unless the program and both installers carry
a valid, timestamped signature**; the artifact's files then show your organisation as their publisher. Make the base64 with
`[Convert]::ToBase64String([IO.File]::ReadAllBytes("cert.pfx"))`. Without the secrets the build is unsigned, and the workflow says so in its
log. The configuration file and `desktop:package` change nothing in the program, so a handout built from a signed artifact stays signed.
The portable *zip* itself is not signed; the program inside it is.

**The warning when it is not signed.** Windows SmartScreen shows *Windows protected your PC* for a program it has no reputation for, which
every unsigned (and every newly signed) program is. It is not a finding about the file. For people:

- *More info*, then *Run anyway*. For a zip from the web, right-click it, *Properties*, *Unblock*, before unpacking (or
  `Unblock-File .\RepoMemo-Acme-Memo-portable.zip`).
- Installing per person, the installer needs no administrator rights, so there is no further prompt.

For IT, in order of preference: sign with your organisation's certificate and allow that publisher (Intune, AppLocker or WDAC publisher
rule); or allow the file by its hash from `SHA256SUMS`; or distribute through your software tool (the installer's `/S`). Check what you
have before allowing it: `Get-AuthenticodeSignature .\RepoMemo_<version>_x64-setup.exe | Format-List Status, SignerCertificate`, and the
hash against the release's `SHA256SUMS` and, for the images, [VERIFYING_IMAGES.md](VERIFYING_IMAGES.md).

## Configure The Desktop App With A File

The same executable can talk to different servers if it is given a file (V0.4.47): `repomemo-desktop.json`, beside the executable or in
the app's config folder (`%APPDATA%\com.repomemo.desktop` on Windows, `~/.config/com.repomemo.desktop` on Linux,
`~/Library/Application Support/com.repomemo.desktop` on macOS); the one beside the executable wins. A sample is
`deploy/desktop/repomemo-desktop.example.json`:

```json
{
  "server": "https://memo.example.com",
  "name": "Acme Memo",
  "locked": true,
  "support": "https://intranet.example.com/help/memo"
}
```

- `server`: the server's address, checked by the rules of a typed one. With `locked` true (the default when there is a server) it
  overrides what a person typed, no connect screen is shown and *Change server* is gone; with `"locked": false` it only fills in the
  connect screen's field. An address compiled into the app (`REPOMEMO_PRESET_SERVER`) wins over the file's.
- `name`: what the window and the page are called (one line, up to 60 characters).
- `support`: an `http(s)` address shown as a *Help* link on the connect screen and in the account area.
- `certificate`: a PEM file of the authority that signed the server's certificate, for a server behind a company's own CA (V0.4.55): a name
  beside `repomemo-desktop.json`, or a full path; one to ten certificates, at most 256 KB; it needs a `server`. The app then calls that
  server through a relay of its own on the loopback (the HTTP plugin cannot add a root), which checks the server's certificate against
  **this bundle alone** (the system's roots are not used for it), forwards only to that server's address and answers only the app that
  started it. **The same bundle trusts no other site:** the app asks the system's ordinary trust for any other address, and the window
  may call nothing but that one. A bundle that is missing, is not PEM certificates or is too large spoils the whole file, which is shown
  and not obeyed. Hand out the authority's certificate only: never its key (`desktop:package --certificate` refuses a file with one).
- `updates`: your own update feed (V0.4.56), `{ "feed": "https://updates.example.com/latest.json", "publicKey": "<the .pub file of your signing key pair>" }`. The app then looks
  for a newer version on its own, offers it, and installs it only when the person agrees. Every update is checked against that key before it
  is installed (an unsigned one, a wrongly signed one and one signed for another version are refused). The feed is a `latest.json` as
  `node scripts/update-feed.mjs` writes it. Without `updates`, an app built with the project's release key looks at the project's releases
  only if the person turns on *Check for updates* in the account area; an app without that key never looks.
- Nothing else is accepted. A file that is not valid JSON, names a field the app does not know, or holds a value that fails its rule is
  **named and not obeyed**: the app shows the file and the reason in place of everything else and connects to nothing, so a mistake
  cannot be gone around by typing an address.

## Hand A Team The Desktop App

```powershell
npm run desktop:package -- --server https://memo.example.com --name "Acme Memo" --support https://intranet.example.com/help/memo
```

Why: one command from an administrator's keyboard to the files a team needs, in `dist-desktop/` (V0.4.48): `RepoMemo-Acme-Memo-portable.zip`
(the program, `repomemo-desktop.json` and a readme; unpack it anywhere), `RepoMemo-Acme-Memo-setup.exe` (the per-person installer, when one is
there), the same `repomemo-desktop.json` for IT to place in `%APPDATA%\com.repomemo.desktop\`, and `SHA256SUMS`. The address, the name and the
help link are checked by the rules the app checks them by, and a mistake stops the command before anything is written. `--open` leaves the
server unlocked (the person may change it). `--certificate ca.pem` (V0.4.55) is for a server behind a company's own authority: the file is checked,
handed out as `repomemo-ca.pem` beside the configuration file, and named in it.

- **With Rust and the Tauri CLI installed,** the command builds the app with the address compiled in (the executable alone then talks to
  that server and no other), as the section above does, and packs the result.
- **Without Rust,** point it at the app CI builds (the *Desktop Windows* workflow: run it by hand from the Actions page, or take the one of a tag, and download the artifact `desktop-windows-x64`; it holds `repomemo-desktop.exe`, the per-person installer `RepoMemo_<version>_x64-setup.exe`, `RepoMemo_<version>_x64-offline.exe` which carries the WebView2 runtime for machines with no internet, and `SHA256SUMS`): `npm run desktop:package -- --server ... --name ... --from C:\path\to\artifact`, where
  the folder holds `repomemo-desktop.exe` (and `*-setup.exe`). It builds nothing; it adds the configuration file and packs the handout.
  Without a compiled-in address the program obeys the file beside it, which the person could delete: for a team that must not reach
  another server, build with Rust.

`npm run desktop:test` tests the command (checks, handout, reproducible zip).

### The Windows installer

`RepoMemo_<version>_x64-setup.exe` (V0.4.50) installs **for the person who runs it**: no administrator rights, into
`%LOCALAPPDATA%\RepoMemo`, recorded under that person's own uninstall list, with a Start menu entry and a desktop shortcut.

- **Silent install for IT:** `RepoMemo_<version>_x64-setup.exe /S` (add `/NS` for no shortcuts, and `/D=C:\path` last to choose the
  folder). Put `repomemo-desktop.json` in `%APPDATA%\com.repomemo.desktop\` or beside the installed program.
- **Uninstall:** from *Apps* in Settings, or `%LOCALAPPDATA%\RepoMemo\uninstall.exe`. Interactively it asks whether to also **forget
  the server and the sign-in** saved on the computer (the saved server and the session in the Windows credential store; the
  administrator's file is left alone); the default is to keep them. `uninstall.exe /S` asks nothing and keeps them, so an update that
  removes and installs again keeps the person signed in; to forget on a silent removal, run `RepoMemo.exe --forget-session` first (it
  opens no window).

## Versions And Continuous Integration

The product version lives in several files (Cargo, npm, Tauri). Set them all at
once, and check that they agree (CI runs the check on every push):

```powershell
npm run version:set -- 0.1.67
npm run version:check
```

Record what changed in `CHANGELOG.md` under the new version. The page of a release is written from that entry, so nobody edits it
by hand: `npm run notes` prints it for the version in `package.json` (or `-- --version 0.4.39`), and `npm run notes:test` tests the
script. The release workflows use the same script when a `v*` tag is pushed.

### Release tags

A release tag is `v` plus the version in `package.json`: `v0.6.17` for 0.6.17. That is the one form the release workflows start
from (`tags: ["v*"]`) and the one whose version they check (the tag must equal `v` plus the package version, or the run stops). Before
pushing one, `npm run tag:check -- v0.6.17` says whether it can start a release, and `npm run tag:check -- --existing` lists the tags in your
clone and which of them could (`npm run tag:test` tests the script). Neither creates or pushes anything.

The tags `RM-V0.2.0`, `RM-V0.3.0` and `RM-V0.4.0` were made in an earlier form. They stay as history and start no workflow, so no release
image, archive or installer was built from them. No release has been tagged in the `v` form yet.

## Dates, Numbers And Messages In The Web Client

Dates and numbers a person reads go through one module, `apps/desktop/src/lib/locale.ts` (`formatDateValue`, `formatDateTimeValue`, `formatDayMonth`, `formatNumber`), which follows the browser's language, so a date reads as its reader writes it. `web/format.ts` calls it, and the core-journey components (the getting-started checklist, My work and the reviewer, approval, history, changes, trash, template and request panels) call it instead of `toLocale*`; a test fails if one of them calls `toLocale*` directly. About 30 other files still do and move over as their screens are touched.

The words of the three core journeys (first value, My work, review) live in the message catalogue, `lib/messages.ts`, under stable keys such as `myWork.empty`; `t(key, {values})` fills in `{name}` values. English is the only catalogue that ships. `setMessages` replaces some or all messages (a test, or a future language), and a key a replacement leaves out falls back to English. **No translated language is shipped or claimed**: the groundwork keeps the strings movable, nothing more.

## Third-Party Notices

Every release build writes `THIRD_PARTY_NOTICES.md` (the crates and npm packages that are shipped, their licences and the texts) and
puts it in the server archives, the Windows installers, the desktop apps and the server and web images. To check the licences, or to
read the file:

```powershell
node scripts/third-party-notices.mjs --check
```

```powershell
node scripts/third-party-notices.mjs --out THIRD_PARTY_NOTICES.md
```

CI fails on a licence that is not on the list in `deny.toml`. The three fonts under the SIL Open Font License are named in the script.

## Make A Release

Check the tag, then push it. `release.yml` builds everything and leaves a **draft** release; nothing is public until you publish it,
which also pushes the container images.

```powershell
npm run tag:check -- v1.0.0-rc.1
```

The draft holds the server archives and Windows installer, the desktop and personal apps, the container files, one `SHA256SUMS`, the
software bills of materials (`*.cdx.json`), and `latest.json` when the repository has the update key (`REPOMEMO_UPDATE_PUBKEY` and
`TAURI_SIGNING_PRIVATE_KEY`). A tag ending in `-rc.N` is a candidate of the version in `package.json`: it is marked as a pre-release,
and publishing it pushes no images. Try a new tag in a fork first.

Publishing also starts `website.yml`, which has repomemo.com read the new release. For that, make a fine-grained token for
`RepoMemo/RepoMemo-Site` alone with *Actions: read and write*, and keep it here as the secret `SITE_WORKFLOW_TOKEN`. Without it the website
finds the release at its own hourly run.

## Run It In Containers

The server and a Caddy front door (TLS and the web app) as two containers, with the data in a volume:

```powershell
Copy-Item .env.example .env   # set REPOMEMO_JWT_SECRET and REPOMEMO_SECRET_KEY (32+ random characters each), and REPOMEMO_HOST
docker compose pull; docker compose up -d   # the released images; docker-compose.build.yml builds this checkout instead
docker compose logs server    # the first-run setup code
```

Why: this is the way to run RepoMemo for a team without building anything by hand; the production guide ("Running it in containers") explains the volumes, the second backup copy, upgrading and using your own proxy. `npm run container:check` compares the container files with each other and with the server's variables without starting Docker, asserts the git release of the server image, and refuses a base image or CI action that is not pinned (a digest or a commit).

## Web Client Tests And Generated Types

```powershell
npm run test:web          # Vitest + Testing Library (apps/desktop/src/test)
npm run types:generate    # rewrite apps/desktop/src/generated/domain.ts from crates/domain
npm run types:check       # fail when that file is out of date (CI runs this)
npm run styles:check      # stylesheet size and order, and no new bare element style, raw colour, raw layer, raw control height, width over 480 px, bare nowrap or raw spacing (CI runs this)
npm run lint              # ESLint on the web client (docs/CODE_QUALITY.md); what is owed is in apps/desktop/eslint-suppressions.json
npm run clippy:check      # the Rust rules with a backlog, in production code; what is owed is in scripts/clippy-baseline.json (counted on Windows, so it runs there)
npm run backlog:check     # neither of those two lists grew since the last commit (CI runs this; -- --base <ref> compares with another commit)
npm run backlog:test      # the tests of that check
npm run words:check       # help text of at most 120 characters, no narrating toast, no sparkle icon; what is owed is in scripts/words-owed.json
npm run words:test        # the tests of that check
npm run a11y:check        # accessibility rules, toolbars, the dialogs' skip link, button sizes and colour contrast, reading files only (CI runs this)
npm run migrations:check  # no released database migration was edited or removed, every one is locked (CI runs this)
npm run retrieval:eval   # load the made-up workspace of crates/api/tests/retrieval_eval and measure search on it; no server and no model
npm run cairn:eval -- --workspace <id> --provider <name> --model <name>   # run the 40 CAIRN evaluation cases against a real model and write mindmap/technical/cairn-eval-<version>-<model>.md (needs REPOMEMO_URL and REPOMEMO_TOKEN; the maintainer runs it)
npm run docs:check        # routes, settings, versions, releases, links, command examples and setup prerequisites of the documents agree with the code (CI runs this)
npm run bundle:check      # after `npm run build`: the first load's gzip size against scripts/bundle-budget.json plus 5%; --record writes a new budget (CI runs this)
npm run routes:check      # every server route is called by the web client or listed with a reason in scripts/api-only-routes.json (CI runs this; --list prints each route's status)
npm run routes:test       # the route check refuses an uncovered route, a stale entry and an entry with no reason (CI runs this)
npm run templates:check   # every workspace template file is valid, a changed one has a new version, and no template id is written in code (CI runs this; --base <ref> compares with another commit)
npm run templates:test    # the checker's own tests (Node's test runner; CI runs this)
```

**Performance runs** (release builds, `#[ignore]`d, they print timings): `cargo test -p repomemo-storage --release performance_at_scale -- --ignored --nocapture`, `cargo test -p repomemo-api --release map_and_health_at_scale -- --ignored --nocapture`, `cargo test -p repomemo-api --release repo_sync_at_scale -- --ignored --nocapture` (a repository of 100,000 files, `REPOMEMO_PERF_FILES`) and `cargo test -p repomemo-server --release ten_thousand_issues -- --ignored --nocapture` (10,000 issues through a connector, `REPOMEMO_PERF_ISSUES`). `cargo test -p repomemo-api --test retrieval_eval search_among -- --ignored --nocapture` asks the questions of the retrieval benchmark among 10,000 and 100,000 other passages (`REPOMEMO_RETRIEVAL_OTHERS` names the sizes, `REPOMEMO_RETRIEVAL_EVERY=3` asks one question in three). Targets, what each measures and where to record the figures: [mindmap/technical/performance.md](../mindmap/technical/performance.md).

A **database migration** that has shipped is never edited: a change goes into a new numbered file in `crates/storage/migrations/`, and `node scripts/check-migrations.mjs --lock` records it in `crates/storage/migrations.lock` with the release that ships it. `cargo test -p repomemo-storage an_environment_made_by_v0_2_0` runs the upgrade test (a 0.2.0 environment opened by the current code).

After changing a data transfer object in `crates/domain/src/lib.rs`, run
`types:generate` and commit the result. `src/types.ts` re-exports the generated
types that match; only types the client shapes differently are written by hand.

## What CI Checks, And When

| When | What runs | Workflow |
| --- | --- | --- |
| Every push to a pull request or to `main` | The checks of every push, below | `ci.yml` |
| A pull request with the label `full-check`, on adding the label and on each push while it is there | Everything | `ci.yml` |
| Each night that `main` has changed | Everything, and the release images for both processors | `nightly.yml` |
| A `v*` tag | Everything, beside the builds of the release; the draft waits for all of it | `release.yml` |
| By hand, on any branch | Everything | *Actions*, *CI*, *Run workflow* |
| Weekly | Whether the image reuses its built dependencies; the [security sweep](SECURITY_SWEEPS.md) | `image-cache.yml`, `security-sweep.yml` |

```powershell
gh pr edit <number> --add-label full-check      # ask for everything; --remove-label goes back to the short set at the next push
gh workflow run ci.yml --ref <branch>           # everything on a branch without a pull request
```

**The checks of every push:**

| Job | What it proves |
| --- | --- |
| Repository rules | Versions, migrations, documents, addresses, routes, templates, both lint backlogs, licences of what is shipped, and each check's own tests |
| Container files | The init scripts, the quick start, the compose files and the two proxy samples, with nothing built |
| Web client | Types, lint, generated types, OpenAPI and its clients, accessibility, tests, build, first load, production advisories |
| rustfmt and clippy | Format, and clippy with `-D warnings` |
| Rust tests | The workspace on Linux, with SQLite |
| Desktop shell tests | The app's own Rust code on Linux |
| Licenses, bans and advisories | `cargo deny` over the whole workspace (`deny.toml`) |
| Images | The server, web and proxy images of the commit, built once for every job that runs them |
| The stack | `docker compose up`, the first hour, the API as every role, the personal edition's rules |
| Browser journeys (advisory) | A person's first day in a browser, with a scripted AI provider |

**What the full check adds:**

| Jobs | What they prove |
| --- | --- |
| Rust tests and desktop shell tests on Windows, and the shell on macOS | The same code on the other systems |
| Storage and server on PostgreSQL 15 | The suites of both on the oldest supported PostgreSQL |
| Server | The archives, `.deb`, `.rpm` and `.msi`, built, installed as services and removed |
| Windows, Linux and macOS apps | The installers of both editions, built, installed, opened, updated and removed |
| Images for arm64 | Built and walked through the first hour on an arm64 machine |
| Upgrades and restores | From the previous release, from a single volume, by the upgrade script, and into a second stack |
| Ways to run it | Without the edge, with a certificate of one's own, the API alone, one address, two origins, Prometheus |
| Image scan | High and critical vulnerabilities in the four images |

**All checks** is the one result to require before a merge. It waits for every job of the level that ran and fails when one of them
failed or was cancelled; the browser journeys are left out while they are advisory.

A fault that only Windows, macOS or PostgreSQL shows is therefore found by the full check, not by each push: add the label before
merging a change of storage, of an installer or of a workflow.

## Check A Running Server

```powershell
node scripts/smoke-test.mjs https://memo.example.com
```

Why: health, readiness, security headers, the body limit and the webhook answer, and the web app of a server you just installed; `REPOMEMO_SMOKE_MAIL` (an address) also sends a test mail and waits for it, and `REPOMEMO_SMOKE_REMOTE_REPO` with `REPOMEMO_SMOKE_WORKSPACE` (and `REPOMEMO_SMOKE_REMOTE_TOKEN`) checks that a remote repository can be linked (the run before the tag is [mindmap/technical/clean-install.md](../mindmap/technical/clean-install.md)); with `REPOMEMO_SMOKE_EMAIL` and `REPOMEMO_SMOKE_PASSWORD` it also reads the overview and metrics (and makes a backup with `REPOMEMO_SMOKE_BACKUP=1`).

## Check The API As Every Role

```powershell
$env:REPOMEMO_API_URL = "http://127.0.0.1:3099"; $env:REPOMEMO_SETUP_CODE = "SETUPCODE12345"; npm run api:checks
```

Why: the scripts of `e2e/api-checks` call the API as every role and token scope: a sweep of every route of the Postman collection for server errors, the two permission matrices, the token scopes of the System area and the suites of the API test of 2026-12-15. Use a server made for it, as they create organizations, people and tokens. `REPOMEMO_API_URL` names the server, `REPOMEMO_ADMIN_EMAIL` and `REPOMEMO_ADMIN_PASSWORD` its first administrator (`admin@test.local` and the scripts' password by default), and `REPOMEMO_SETUP_CODE`, when set, sets a fresh server up first. The run exits non-zero when a check fails, a matrix cell differs from the rules or a route answers 5xx; the reports (`results.json`, `matrix.json`, `matrix.md`) land in the current folder. The mail check (`mail.mjs`) runs a small mail catcher on this computer and points the server's mail at it: it needs `REPOMEMO_MAIL_CATCHER_KEY` and `REPOMEMO_MAIL_CATCHER_CERT` (a certificate for `REPOMEMO_MAIL_CATCHER_HOST`, `mail.test` by default), a server that trusts its authority (`REPOMEMO_SMTP_CA_FILE`) and allows the host (`REPOMEMO_SMTP_ALLOWED_HOSTS`), and is skipped without them; CI's compose job sets this up with `e2e/api-checks/compose.checks.yml`. The repository check (`repository-webhook.mjs`) links `REPOMEMO_FIXTURE_REPO`, a git repository inside the server's `REPOMEMO_REPO_ROOTS`, and is skipped without it.

## List The API Routes

```powershell
node scripts/list-routes.mjs
```

Why: every route with its authentication extractor and the guard calls in its handler; `--markdown` writes the table behind `mindmap/technical/api-reference.md`. A route marked `check` shows no guard call, even through the helpers its handler calls (V0.11.449), which is right only for a person's own data or a catalogue; `--marked` lists them alone. `routes:check` fails on a marked route that `scripts/unguarded-routes.json` does not list with its reason (V0.11.450).

## Run Rust Tests

```powershell
cargo test
```

Why: runs unit tests for ingestion rules, content hashing, and future Rust core behavior.

`REPOMEMO_TEST_DATABASE_URL` names a PostgreSQL server the storage tests may use, for example
`postgres://postgres:throwaway-test@127.0.0.1:55432/postgres`. Each test makes a schema of its own there and drops it. Without it, the
PostgreSQL half of a test passes without doing anything. Never point it at a database that holds data; the
[porting recipe](architecture/postgres-porting.md#running-one-module-on-both) starts a throwaway one.

## Run The Desktop App

```powershell
npm.cmd run dev
```

Why: launches the Tauri desktop app with the React dev server and the Rust shell.

On first start the app asks for the address of a RepoMemo server (run one with the next section: `http://127.0.0.1:3020` is accepted because it is on your own machine) and keeps it in `server.json` in the app's config folder. The session is kept in the system credential store (entry *RepoMemo*); *Change server* in the left rail forgets both and restarts the app. The window can only show the bundled client, and it can only call the server you chose.

This requires Rust/Cargo and the platform dependencies required by Tauri. The Rust tests of the shell (address rules, which pages the window may show) run with `cargo test -p repomemo-desktop`; CI leaves that crate out because it needs the system web view libraries.

## Run The Shared API

```powershell
$env:REPOMEMO_JWT_SECRET = 'replace-this-with-a-random-development-secret-of-at-least-32-characters'
cargo run -p repomemo-server
```

The API binds to `127.0.0.1:3020` by default. It stores server-owned
development data in an *environment* folder, always directly inside
`workspace-data/` (git-ignored, so new projects are never tracked). Start the
server with no `REPOMEMO_SERVER_DATA_DIR` and the web app shows a menu, unlocked
by the code printed on the console, to create `workspace-data/<name>/` or to
reroute to an existing one; the folder is verified first. The choice is
remembered in `workspace-data/.last-environment` and attached again at the next
start; detaching it in System › Settings forgets it.

To pin the server to one environment instead, set
`REPOMEMO_SERVER_DATA_DIR=main` (or `workspace-data/main`): every start attaches
that folder. The value is verified at startup, and anything outside
`workspace-data/`, or a folder that is neither empty nor a RepoMemo environment,
stops the server. A pinned server can still be detached and pointed at another
environment from the web app, but only until it restarts; the web app warns
about this and names the environment it will go back to. `$env:` values last
for the PowerShell window they were set in, so a restart from the same window
keeps the pin. The server
exposes JWT-protected workspace routes. Import the collection
`collections/RepoMemo.postman_collection.json` (rebuild it with
`node scripts/build-postman-collection.mjs`; `npm run docs:check` fails when it differs from the routes, V0.11.455), set `baseUrl` and `accessToken` in its variables, and run its
folders in order to exercise authentication, workspace setup, evidence,
indexing, retrieval, team memory, workspace membership management, and (new in
v5) invitation links, password reset links and personal access tokens. For the
membership folder, register the teammate first, then set its email in the
`memberEmail` collection variable.

## Open The Admin Console In A Terminal

With the API running, system and app administrators can open the same console
as System › Console in the web app, with its logo, history, Tab completion and
usage hints:

```powershell
npm run console
```

This is `cargo run -q -p repomemo-console`. It asks for an email and password
(hidden) and keeps the session in memory only; earlier lines are kept in
`~/.repomemo/console-history.txt`. With a command it runs it once and exits,
which suits scripts (`--json` prints the raw answer):

```powershell
npm run console -- status
npm run console -- jobs list --status failed --json
```

| Setting | Default | Meaning |
|---|---|---|
| `--server` or `REPOMEMO_SERVER_URL` | `http://127.0.0.1:3020` | The server to talk to. |
| `--email` or `REPOMEMO_EMAIL` | asked | The account to sign in with; the password is always asked for. |
| `REPOMEMO_TOKEN` | unset | A personal access token (`rmp_…`, created in the web app under Profile › API tokens) to use instead of signing in, for scripts. A read-only token runs lookups and dry runs only. |
| `NO_COLOR` | unset | Any value turns colours off. |

Exit codes: `0` done, `1` the server refused the command, `2` sign-in or
connection problem.

### Optional server settings

Every setting below has a safe default; set only what you need. Invalid values
stop the server at startup with a message naming the variable. System
administrators can change the registration, token, protection, AI-quota and
background settings at run time in **System › Settings**; those changes are
stored in the database and override the values below until reset.

Four more variables are set by the server itself for the helper it starts and are
not settings: `REPOMEMO_GIT_ASKPASS`, `REPOMEMO_GIT_USERNAME` and
`REPOMEMO_GIT_SECRET` (the credential handed to one git command, through the server's own
program acting as git's askpass) and `REPOMEMO_READER_MEMORY_MB` (the memory cap of a document
reader). Do not set them. The performance runs read `REPOMEMO_PERF_PASSAGES`,
`REPOMEMO_PERF_FILES`, `REPOMEMO_PERF_ISSUES` and `REPOMEMO_PERF_LISTED_FILES` (the files of the file-list case, 100,000), only in tests.

**Secrets from files (V0.4.1).** `REPOMEMO_DATABASE_URL`, `REPOMEMO_DATABASE_OWNER_URL`, `REPOMEMO_JWT_SECRET`, `REPOMEMO_SECRET_KEY`, `REPOMEMO_BACKUP_KEY`, `REPOMEMO_BACKUP_KEY_PREVIOUS`, `REPOMEMO_SETUP_CODE`, `REPOMEMO_BUCKET_ACCESS_KEY` and `REPOMEMO_BUCKET_SECRET_KEY` can each be given as a file instead: set the same name ending in `_FILE` (for example `REPOMEMO_JWT_SECRET_FILE=/run/secrets/jwt`) to the path of a file that holds the value, as Docker and Kubernetes secrets are mounted. White space and the line ending around the value are dropped. A variable and a file for the same secret are refused at start, and so is a file that cannot be read or is empty. The same rules and limits apply as for the variable.

**The web app's own configuration (V0.4.14).** The built web app asks the host that serves it for `/config.json` when it starts and reads two things from it: `apiUrl` (the API's address; empty means the page's own host; absent keeps the address it was built with, `VITE_REPOMEMO_API_URL`) and `productName` (the browser tab's title). A host with no such file, or the Vite development server, leaves the build's values. The build writes a default `config.json` beside the page; the compose file's proxy serves its own from `REPOMEMO_WEB_API_URL` and `REPOMEMO_PRODUCT_NAME` (compose settings, not the server's; no quote or backslash in either). The page's content security policy still allows only its own host and the address it was built for, so an API on another address needs the web image (V0.4.17), which adds the API's origin to the policy it sends when it starts.

**Health check (V0.4.8).** `repomemo-server --health` asks the server on this machine (the address in `REPOMEMO_SERVER_ADDR`, with an all-interfaces address asked on the loopback) for `/health/ready` and exits `0` when it answers 200, else `1`. It is the container's health check, so the image needs no `curl`.

**Moving to PostgreSQL (V0.12.120).** `repomemo-server migrate-db --to <address>`, or `--to-file FILE` so that the password is not on the command line, reads the environment named by `REPOMEMO_SERVER_DATA_DIR` and an empty PostgreSQL database, prints every table with its rows and what stands in the way, and changes nothing. It exits 1 when something does. With `--copy` (V0.12.121) and the server stopped it copies everything, reads it back and compares it: see [the guide](POSTGRESQL.md#moving-a-server-from-sqlite).

**Checking a configuration (V0.4.2).** `repomemo-server --check-config` reads the environment as a start would, prints what it would use with the secrets hidden, checks that the data folder exists and is writable (or can be created), and exits without serving: `0` the configuration can start, `1` it is invalid, `2` the data folder cannot be used. In a container: `docker compose run --rm server --check-config`.

| Variable | Default | What it does |
|---|---|---|
| `REPOMEMO_SERVER_ADDR` | `127.0.0.1:3020` | Address and port the API listens on. The server speaks plain HTTP and has no connection or request timeouts of its own; put a TLS reverse proxy with header, body and idle timeouts in front of it before binding beyond loopback. |
| `REPOMEMO_SERVICE_NAME` | `repomemo-server` | Name reported by `/health`. |
| `REPOMEMO_BUILD_COMMIT`, `REPOMEMO_BUILD_DATE`, `REPOMEMO_IMAGE_TAG` | `unknown` | **Build-time only (V0.4.3), not read when the server runs:** set as build arguments of the Dockerfile (or as environment variables of `cargo build`), they are compiled in and reported by `/health` (`commit`, `built_at`, `image`) and by `repomemo-server --version`, next to the package `version`. The compose file passes the commit, the date and `REPOMEMO_VERSION` as the image tag; a build without them reports `unknown`. |
| `REPOMEMO_OFFICE_PREVIEWS` | `false` | Turns on layout-accurate Office previews through LibreOffice (V0.2.137). Off: nothing is converted and LibreOffice is never started, even when it is installed; text, table and slide previews are used. On: LibreOffice must report 26.2.5 or later on the 26.2 line, or 26.8.0 or later; an older or unreadable release is refused, named in System › Overview and the server check, and nothing is converted. |
| `REPOMEMO_TESSERACT` | unset | Turns on text recognition of scanned PDFs (V0.14.22) and of the words in pictures (V0.14.23) with Tesseract: the path of the program, or `auto` to look for it on `PATH` and where it is usually installed. Unset: scans keep no text, unless a vision model reads them. The languages are those installed with it; each workspace picks its own in Settings > Data > Scans. In a container, build with `--build-arg WITH_TESSERACT=true`. |
| `REPOMEMO_TRANSCRIBE` | unset | A speech program that runs on this machine (V0.14.155), for example a script around whisper.cpp. It is given the path of a recording as its only argument and prints VTT or SRT; it may take 30 minutes. Recordings indexed afterwards are searched by what is said. Unset: they are found by name. |
| `REPOMEMO_RERANK_URL` | unset | The whole address of a reranking model that answers `/v1/rerank`, such as `http://127.0.0.1:8012/v1/rerank` of `llama-server --reranking` (V0.14.97). It reads the question beside the first 50 results of every search and of CAIRN's, and puts the best first. The text of those passages goes to it, so only an address of this machine or its private network is accepted. When it fails or is late, the usual order stays. |
| `REPOMEMO_RERANK_MODEL` | empty | The name of that model, for a server that holds several. |
| `REPOMEMO_RERANK_BUDGET_MS` | `800` | How long a search waits for it, in milliseconds. |
| `REPOMEMO_SOFFICE` | found automatically | Path to LibreOffice's `soffice` for layout-accurate Office previews, used when `REPOMEMO_OFFICE_PREVIEWS` is on. Unset: looked up on `PATH` and in the usual install folder. |
| `REPOMEMO_SHUTDOWN_GRACE_SECONDS` | `30` | How long running requests get to finish once the server is asked to stop (SIGTERM or Ctrl+C), V0.4.6. Keep it under the time the service manager waits (`docker stop` waits 10 seconds unless `stop_grace_period` says more). |
| `REPOMEMO_DB_DIR` | unset: the data folder | Absolute path of the folder that holds the database file (`repomemo.sqlite` and its write-ahead log), so it can sit on its own volume (V0.4.4). Needs `REPOMEMO_SERVER_DATA_DIR`. A server with it set finds the same database again only with it set; moving the file is the operator's step (stop, move, set, start). |
| `REPOMEMO_DATABASE_URL` | unset: SQLite, in the data folder | Address of a PostgreSQL 15 or later database: `postgres://user:password@host:5432/database` (V0.12.105). It holds a password, so prefer `REPOMEMO_DATABASE_URL_FILE`; logs and `--check-config` name the user, host and database only. Needs `REPOMEMO_SERVER_DATA_DIR`, whose folder keeps the files and the key, and excludes `REPOMEMO_DB_DIR`. An address may name a schema (`?options=-c%20search_path%3Drepomemo`), made at the first start. For a database on another machine add `sslmode=verify-full` (or `verify-ca`): a certificate that is not the right one is refused with its reason. `sslrootcert=<file>` names an authority of your own; the public ones are known (V0.12.107). Without it the start and `--check-config` warn. `--check-config` connects and names what is missing, each with its fix: the version, the UTF-8 encoding, the right to make tables, the extensions `unaccent` and `pg_trgm` (V0.12.108). In preview: not run on a real installation yet. Backups need `pg_dump` of the same major version or later on the `PATH` of the server (V0.12.114): the image has those of PostgreSQL 17, and `--check-config` says when they are missing (V0.12.116). |
| `REPOMEMO_DATABASE_CONNECTIONS` | twice the processors, 8 to 32 | PostgreSQL connections for requests (1–500). Background work has a third as many besides, at least 2 (V0.12.106). Their sum must stay under the database's `max_connections`. |
| `REPOMEMO_DATABASE_ACQUIRE_TIMEOUT_SECONDS` | `5` | How long a request waits for a free PostgreSQL connection before it is refused with `503` and `Retry-After`. |
| `REPOMEMO_DATABASE_IDLE_TIMEOUT_SECONDS` | `600` | How long an unused PostgreSQL connection stays open (0 keeps it). |
| `REPOMEMO_DATABASE_OWNER_URL` | unset: the server's own role | Address of the same database with the role that owns the tables, or `REPOMEMO_DATABASE_OWNER_URL_FILE` (V0.12.109). It is used at start only, to run the migrations and to give the role of `REPOMEMO_DATABASE_URL` the right to read and write the tables; that role then needs no right to change the schema. |
| `REPOMEMO_DATABASE_ALLOW_SUPERUSER` | `false` | The server refuses to run as a superuser of the database; `true` lets it. |
| `REPOMEMO_BLOB_DIR` | unset: `<data folder>/blobs` | Absolute path of the folder that holds the stored files (V0.4.4). Files being received wait in `.incoming` inside it, so storing one stays a rename on one volume. Needs `REPOMEMO_SERVER_DATA_DIR`. |
| `REPOMEMO_BUCKET_URL` | unset: the files stay on the disk | Address of an S3-compatible bucket that keeps the stored files (V0.12.147), with the bucket's name as its path: `https://s3.eu-west-1.amazonaws.com/my-bucket`. New files go there, and those on the disk are moved there while they stay readable (V0.12.148). The server tries it at start and stops when it cannot write, find and delete a file in it. Each environment has a part of its own, `repomemo-<id>/`, named in the file `bucket-part` of its data folder: keep that file with the folder. See [the technical notes](../mindmap/technical/operations.md#files-in-a-bucket-v012147). |
| `REPOMEMO_BUCKET_REGION` | `us-east-1` | The region the bucket is in; most servers other than AWS take the default. |
| `REPOMEMO_BUCKET_ACCESS_KEY`, `REPOMEMO_BUCKET_SECRET_KEY` | unset | The keys of an account that may list the bucket and read, write and delete its objects; each can come from a file (`_FILE`). |
| `REPOMEMO_BUCKET_LEAVING` | `false` | `true` puts new files on the disk again and moves the ones in the bucket back while they stay readable. *System › Overview* says how many are left; at none, unset the bucket. |
| `REPOMEMO_BACKUP_DIR` | unset: `<data folder>/backups` | Absolute path of the folder backups are made and kept in (V0.4.4); its free space is the one System > Backups shows. Needs `REPOMEMO_SERVER_DATA_DIR`. |
| `REPOMEMO_ALLOWED_ORIGIN` | `http://127.0.0.1:3021` | Browser origins allowed to call the API. Comma-separated for several; `*` is refused. With a web app on another address (V0.4.17), list its origin here; credentials are allowed for the listed ones only. |
| `REPOMEMO_WEB_DIR` | unset | Absolute path of the built web app (`npm run build` makes `apps/desktop/dist`) for the server to serve itself (V0.4.20), for a single-process install: one program, one port. Off when unset. It must hold an `index.html`. Everything under `/v1/` and `/health` stays the API's; any other path is a file of the folder, or the page for a client route (a missing file with an extension is a 404), with the web image's headers and `Cache-Control` (hashed files under `/assets/` for a year, the rest `no-cache`) and the content security policy the build wrote. `/config.json` is made by the server: the API is this host. No compression of its own; a front door brings it. |
| `REPOMEMO_PRODUCT_NAME` | `RepoMemo` | The name `/config.json` gives the page (the browser tab's title) when the server serves the web app (V0.4.20). One line of 60 characters or fewer, no quote or backslash. |
| `REPOMEMO_COOKIE_SAMESITE` | `strict` | The sign-in cookie's `SameSite` attribute (V0.4.17). `strict`: the web app and the API on one site. `lax` or `none`: a web app on another address; then a request that presents the cookie from an origin not listed in `REPOMEMO_ALLOWED_ORIGIN` is refused with 403. `none` is accepted only with an `https://` `REPOMEMO_PUBLIC_URL`, since browsers take it only with `Secure` (and some block it as a third-party cookie, so prefer two subdomains of one domain with `lax`). |
| `REPOMEMO_SECRET_KEY` | unset | Key (32+ characters) used to encrypt AI provider API keys at rest. When unset, a random key is created in `<data dir>/secret.key`; back that file up with the database, or the saved keys must be entered again. |
| `REPOMEMO_ALLOW_REGISTRATION` | `false` | `true` opens sign-up to anyone who can reach the server; by default people join with invitation links. The very first account can still register, so a new server gets its owner. Email addresses are not verified, so keep it closed on a server others can reach. |
| `REPOMEMO_PUBLIC_URL` | unset | The address people use, such as `https://memo.example.com`. With `https://` the server may listen beyond loopback and sends `Strict-Transport-Security`. |
| `REPOMEMO_TRUST_PROXY` | `false` | Read the client address from `X-Forwarded-For` / `X-Real-IP`, but only when the TCP peer is loopback or listed in `REPOMEMO_TRUSTED_PROXIES`; the rightmost address no trusted proxy added wins. Also accepted as proof of a TLS proxy for non-loopback binds. |
| `REPOMEMO_TRUSTED_PROXIES` | unset | Comma-separated proxy addresses besides loopback whose forwarding headers are believed. |
| `REPOMEMO_ALLOW_INSECURE_HTTP` | `false` | Lets the server listen beyond loopback over plain HTTP with no proxy in front. For a trusted network only; without it (and without an `https://` public URL or proxy trust) the server refuses to start. |
| `REPOMEMO_MAX_UPLOAD_MB` | `10` | Largest file an upload or a new version accepts (1–4096). The web app sends files above 8 MB in parts, which go on after a dropped connection (V0.12.150). It is received into a temporary file in `<data dir>/tmp` and never held in memory. Every other request body stops at 1 MiB; an import has its own limit. |
| `REPOMEMO_UPLOAD_INFLIGHT_MB` | `512` | Uploads in flight at once, all senders together (1–1,048,576). An upload counts by the size it announces (the largest allowed when it announces none), and past the total a new one answers `503` with `Retry-After`. |
| `REPOMEMO_MAX_IMPORT_MB` | `2048` | Largest workspace archive an import accepts (1–1,048,576). The archive is received into a temporary file in `<data dir>/imports/`, not into memory, so the disk needs that much room while it is read; a proxy in front must allow a body this large on `POST /v1/workspaces/import`. |
| `REPOMEMO_REQUEST_TIMEOUT_SECONDS` | `120` | How long a request may take before it is answered `408`. Live event streams are not limited. `0` turns it off. |
| `REPOMEMO_HEADER_TIMEOUT_SECONDS` | `30` | How long a client has to send its request headers; a slower one is disconnected. `0` turns it off. |
| `REPOMEMO_WEB_TRUSTED_PROXIES` | `127.0.0.1/32` (compose: `172.29.0.2 172.29.0.1`) | Read by the **web image**, not the server: the addresses whose `X-Forwarded-For` it believes, space-separated. With a proxy of your own in front of the web image, name its address. |
| `REPOMEMO_PROFILE` | `team` | `personal` is the one-person server the desktop app runs (`--profile personal --bind 127.0.0.1:<port> --data <full path>` say the same): it listens on `127.0.0.1` only, closes registration, sends no mail, ignores `REPOMEMO_SYSTEM_ADMIN_EMAILS`, shows no setup pages, makes its own session key in `secrets/` beside the data folder, and, unless `REPOMEMO_AI_ALLOWED_HOSTS` is set, may reach LM Studio (`1234`) and llama.cpp (`8080`) on loopback besides the usual defaults. It backs up every 24 hours and keeps 14 unless `REPOMEMO_BACKUP_INTERVAL_HOURS` or `REPOMEMO_BACKUP_KEEP` say otherwise.

`repomemo-server restore-backup <backup folder> --data <data folder>` puts a backup in place of the data while no server runs on it, keeping what was there as `data.before-<time>`; a sealed backup needs `REPOMEMO_BACKUP_KEY`. |
| `REPOMEMO_EXIT_WITH_APP` | unset | Set to `1` by the desktop app for the server it starts: the server stops when its standard input closes, which is when the app ends in any way. Not for an operator to set. |
| `REPOMEMO_LOCAL_PROOF_KEY` | unset | Personal profile only: set by the desktop app each time it starts its server, which answers `GET /v1/local/proof` with it so the app knows the port is its own. Not for an operator to set. |
| `REPOMEMO_BOOTSTRAP_SECRET_FILE` | unset | Personal profile only: a file of at least 32 characters from which the owner's account is made on the first start. The file is removed once read. A later file replaces the secret the owner's app signs in with (`POST /v1/local/session`). |
| `REPOMEMO_IDLE_TIMEOUT_SECONDS` | `300` | A connection on which nothing moves either way for this long is closed. Keep it above `REPOMEMO_REQUEST_TIMEOUT_SECONDS`. `0` turns it off. |
| `REPOMEMO_HTTP2_KEEPALIVE_SECONDS` | `30` | How often an HTTP/2 connection is pinged; one that does not answer within 20 s is closed. `0` turns it off. |
| `REPOMEMO_TRACES_URL` | unset | The address of an OpenTelemetry collector (V0.12.192), in full: `http://collector:4318/v1/traces`. Each request and each indexed file is sent to it as OTLP over HTTP (JSON), with the time of the database statements and AI provider calls it waited for: names and times only, never an address, a text or a value. When the collector is away traces are dropped. |
| `REPOMEMO_MAX_CONNECTIONS` | `1024` | Connections the server holds at once; the next one waits to be accepted. `0` turns the limit off. |
| `REPOMEMO_MAX_EVENT_STREAMS_PER_USER` | `10` | Live event streams one account may hold open (one per open workspace page or System jobs page). |
| `REPOMEMO_INDEX_CONCURRENCY` | `2` | Artifacts indexed at once (1–16). Indexing may call a vision provider. |
| `REPOMEMO_EMBEDDING_CONCURRENCY` | `1` | Workspaces embedded at once (1–8). Raise it only for a provider that can take it. |
| `REPOMEMO_DB_READ_CONNECTIONS` | `4` | Read-only database connections (1–64). Writes always use one. |
| `REPOMEMO_MAX_IN_FLIGHT` | `64` (16 for each read connection, at least 32) | Requests served at once, all accounts together (0 for no limit). Past it a request is refused at once with `503` and `Retry-After`, instead of queuing until its timeout. Health checks, sign-in and the event streams are not counted. Shown in System › Overview; the count and the refusals are in the metrics. |
| `REPOMEMO_MAX_IN_FLIGHT_PER_ACCOUNT` | `32` (8 for each read connection, at least 16) | Requests served at once for one account or personal access token (0 for no limit). Past it a request is refused at once with `429` and `Retry-After`. Shown in System › Overview. |
| `REPOMEMO_SQLITE_CACHE_MB` | `32` | Page cache of each read connection, in MiB (0 keeps SQLite's own, about 2 MiB; at most 4,096). Four readers hold up to four times this. Shown in System › Overview. |
| `REPOMEMO_SQLITE_MMAP_MB` | `256` | How much of the database each read connection may map into memory, in MiB (0 turns it off; at most 65,536). It is address space shared with the page cache of the system, not memory the server holds. Shown in System › Overview. |
| `REPOMEMO_WORKSPACE_STORAGE_MB` | `20480` | Evidence one workspace may hold, in MiB; uploads and notes beyond it answer `413`. `0` is unlimited. Also a run-time setting. |
| `REPOMEMO_UPLOADS_PER_HOUR` | `600` | Files and new versions one person may upload per hour; `0` is unlimited. Also a run-time setting. |
| `REPOMEMO_WORKSPACES_PER_PERSON` | `25` | Workspaces one person may own; `0` is unlimited. Also a run-time setting. |
| `REPOMEMO_DISK_FLOOR_MB` | `1024` | Uploads answer `507` while less than this is free on the disk of the data folder; `0` turns the check off. Also a run-time setting. |
| `REPOMEMO_BACKUP_INTERVAL_HOURS` | `0` | The server backs up by itself when the newest backup is older than this (checked by the maintenance loop); `0` is off. Also a run-time setting. |
| `REPOMEMO_TEMPLATES_DIR` | unset | A folder of workspace template files (`*.json`) added to the built-in ones, read when the server starts and again when a file changes (V0.12.188). Each file is held to the rules of every template ([docs/TEMPLATES.md](TEMPLATES.md)): at most 64 KiB, at most 64 files, nested at most 8 deep, a link is not followed, a file is named after its id, and an id cannot be one of a built-in template or `general`. A file that fails is left out and named in System › Overview, in the server check and in the log; it never stops the server. Templates from the folder carry a *Custom* tag in the picker. Every signed-in account can read every template, so a file holds no secrets or personal data; its `focus` line is part of the prompt sent to a workspace's AI provider. |
| `REPOMEMO_BACKUP_COPY_DIR` | unset | A folder on another disk or a mounted share. After each backup the server copies it there and checks the copy (SHA-256 of every file, totals against the manifest); a failure shows in System › Backups and is retried. It must not be inside the backups folder. |
| `REPOMEMO_BACKUP_KEY` | unset | Passphrase (16+ characters) that seals every new backup with AES-256-GCM; restoring a sealed backup needs the same value, and a wrong one is refused before anything is written. Keep it apart from the backups: it is stored nowhere in them. |
| `REPOMEMO_BACKUP_KEY_PREVIOUS` | unset | The passphrase before the last change of `REPOMEMO_BACKUP_KEY` (16+ characters, different from it, and only with it set). It opens the backups made with it, which then show *previous key* in System › Backups and can be sealed again with the new one (`backup reseal`, the *Seal again with the current key* action). Leave it unset once none is left. |
| `REPOMEMO_BACKUP_KEEP` | `7` | Backups kept; older ones are deleted after a new one. Also a run-time setting. |
| `REPOMEMO_UPGRADE_BACKUP` | `true` | Before a new release updates an existing database, back it up (sealed when `REPOMEMO_BACKUP_KEY` is set) as `backup-<time>-<old version>-to-<new version>` in the backups folder. `false` updates without one, for a server that is backed up otherwise. PostgreSQL needs `pg_dump` on the server for it. |
| `REPOMEMO_VECTOR_PRECISION` | `byte` | How the in-memory vector indexes keep their values. `byte` (V0.14.102) takes a quarter of the memory of `full`: the nearest passages are found with one byte per dimension, then compared again with the full vectors of the database. `half` takes half and compares nothing again. The database always keeps full precision. |
| `REPOMEMO_VECTOR_INDEX_MB` | `512` | Memory for in-memory vector indexes of meaning search, in MiB. A workspace of 50,000 passages with 768-dimensional vectors takes about 40 MiB. `0` turns the indexes off (the database is scanned). A workspace that does not fit is scanned. From 5,000 passages the index is also kept in `vector-index` in the data folder, which can be deleted at any time, so a restart reads it back instead of reading every vector (V0.14.101). |
| `REPOMEMO_DOCUMENT_TIMEOUT_SECONDS` | `60` | How long reading one document may take before its reader process is killed and the file skipped. `0` for no limit. |
| `REPOMEMO_DOCUMENT_READERS` | processors, at least `2` | How many document readers may run at once on the whole server (V0.11.124). A reading waits for a place, at most as long as a reading may take, and is then refused with a message to try again. |
| `REPOMEMO_PREVIEW_CACHE_MB` | `256` | Size of the document preview cache in the data folder (`previews/`), kept by content so the same document opened again starts no reader. The oldest previews go first. `0` turns it off. |
| `REPOMEMO_DOCUMENT_MEMORY_MB` | `1024` | Memory one document reading may use before its reader process stops and the file is skipped. `0` for no limit. |
| `REPOMEMO_DOCUMENT_READER` | `process` | `process`: each reading runs in a child process (the server started with `--document-reader`, with an empty environment). `thread`: on a thread of the server, as before V0.2.44, with no memory limit and no way to kill an overrunning reading. |
| `REPOMEMO_HEAVY_REQUESTS_PER_MINUTE` | `240` | Searches, figures, map, health and file queries per person per minute; `0` is unlimited. Also a run-time setting. |
| `REPOMEMO_BACKGROUND_AI_PER_DAY` | `2000` | Image descriptions and embedding batches the server makes on its own per workspace per day (UTC); `0` is unlimited. Also a run-time setting. |
| `REPOMEMO_ACCESS_TOKEN_TTL_MINUTES` | `60` | Access-token lifetime (5–1440). |
| `REPOMEMO_REFRESH_TOKEN_TTL_DAYS` | `30` | Refresh-token lifetime (1–365). |
| `REPOMEMO_AUTH_REQUESTS_PER_MINUTE` | `30` | Sign-in and registration requests per client address (session refreshes get four times as many); `0` turns the limit off. |
| `REPOMEMO_LOGIN_MAX_FAILURES` | `10` | Consecutive failed sign-ins (per account and address) before a temporary lockout; the account is also locked after five times as many from all addresses. A device that still holds one of the account's sessions gets through. `0` turns it off. |
| `REPOMEMO_LOGIN_LOCKOUT_MINUTES` | `15` | Length of that lockout. |
| `REPOMEMO_AI_REQUESTS_PER_HOUR` | `120` | AI requests (Ask, overviews, summaries, assistant AI actions) per user per hour; `0` is unlimited. |
| `REPOMEMO_AI_ALLOWED_HOSTS` | Ollama on this machine (`127.0.0.1:11434`, `localhost:11434`, `[::1]:11434`), and on port 443 `openrouter.ai`, `ollama.com`, `api.anthropic.com`, `api.openai.com`, `generativelanguage.googleapis.com`, `api.moonshot.ai`, `api.mistral.ai`, `api.deepseek.com`, `api.groq.com`, `api.moonshot.cn`, `api.x.ai`, `dashscope-intl.aliyuncs.com`, `dashscope-us.aliyuncs.com`, `dashscope.aliyuncs.com`, `api.z.ai`, `api.minimax.io`, `api.cohere.ai`, `api.together.xyz`, `api.fireworks.ai`, `api.cerebras.ai`, `api.perplexity.ai`, `integrate.api.nvidia.com`, `router.huggingface.co` | Comma-separated hosts AI providers may be configured at, such as `127.0.0.1:11434,.openrouter.ai,llm.internal:8080` (a leading dot allows subdomains). An OpenAI-compatible provider (V0.9.36) is reached only at a host listed here, so add its host when it is not in the default (for example `llm.internal:8000`). What you set replaces the default: to close the cloud providers (open by default since V0.12.10), list only the hosts you use. An entry may end in `:port`, and then the provider's address must use it; an entry without a port allows any port. With the built-in default, an address is also a host and a port and nothing more: no path beyond the provider's own (`/api/v1` for OpenRouter, none for Ollama, its own for each cloud provider) and no query, so `http://localhost:11434/api/pull` or `http://127.0.0.1:3020` is refused (V0.2.139). A list that names only hosts of the default keeps those rules; any other list you write leaves paths and unlisted ports to you. `*` allows every host. Link-local and cloud-metadata addresses are always refused, and names are resolved and checked at connect time. |
| `REPOMEMO_AI_KEY_DIR` | none | A folder whose files hold keys of AI providers, such as mounted secrets. A CAIRN administrator enters `file:<name>` as the key of a connection; the file is read at each request, so a key or token renewed there is used at once, and no key is in the database. Keep only such keys in it: whoever adds connections can send any file of it to an allowed host |
| `REPOMEMO_AI_INSIDE_HOSTS` | none | Comma-separated hosts, written as in `REPOMEMO_AI_ALLOWED_HOSTS`, whose AI servers are inside your network. A connection to one needs no confirmation that content leaves, and nothing is masked for it, so name only servers you run. It must also be an allowed host |
| `REPOMEMO_AI_CA_FILE` | none | A PEM bundle of certificate authorities trusted for AI providers besides the public ones |
| `REPOMEMO_AI_PROXY` | none | `http://host:port` of a proxy that cloud AI providers are reached through; an address may carry a name and a password. Servers inside your network are reached directly. The proxy, and no longer this server, then checks which address a provider's name leads to. `HTTPS_PROXY` is not used for AI |
| `REPOMEMO_AI_SETUP_FILE` | none | A JSON file with the AI connections and models of a server that is set up without a browser. At each start the ones that are missing are added, and none that is there is changed. See [Setting up from a file](AI_PROVIDERS.md#setting-up-from-a-file) |
| `REPOMEMO_SMTP_ALLOWED_HOSTS` | unset | Mail servers allowed to be at private addresses, comma separated: a name or address, `.example.com` for a domain, or `*`. The mail server is set up in System › Settings › Mail; without this it must resolve to public addresses (link-local and cloud-metadata addresses are never allowed). |
| `REPOMEMO_SMTP_CA_FILE` | unset | A PEM file of certificate authorities trusted for the mail server besides the public ones, for a relay with a private certificate. |
| `REPOMEMO_REPO_ROOTS` | unset | Folders repository links must sit inside, separated like `PATH` (`;` on Windows, `:` elsewhere). **Unset turns repository links off.** Network shares are refused unless a root is on one. Who may link a folder is a System setting (*Who can link a local repository*, system administrators by default; V0.2.143). |
| `REPOMEMO_GIT_ALLOWED_HOSTS` | unset | Hosts remote repository links **and trackers (connectors)** may use, comma separated (`api.github.com` for GitHub, `gitlab.com` or the self-hosted host for GitLab, or a GitHub Enterprise host): `github.com`, `git.example.com:2222`, `*.corp.example` or `*`. Only `https` and `ssh`. **Unset turns remote links off.** Link-local and cloud-metadata addresses are never allowed, and a private address must be named. git resolves names itself, so for private targets use an egress rule too. |
| `REPOMEMO_OUTBOUND_HOSTS` | unset | Hosts an administrator may send **outbound webhooks** to (V0.8.4), comma separated, in the same form as the hosts above (`hooks.example.com`, `*.corp.example`). `https` only (`http` to this machine). **Unset turns outbound webhooks off.** The list is checked again at every send, link-local and cloud-metadata addresses are never allowed, redirects are not followed, and the connection is made only to the addresses that were checked, without an HTTP proxy. |
| `REPOMEMO_PUBLIC_PUBLISHING` | off | Turns on public snapshots (V0.8.16): an administrator can preview and publish the text of a file as a copy that is separate from the file. Off, the routes answer `404`. Nothing is served anonymously until the public reading routes of V0.8.18. |
| `REPOMEMO_GIT_SAFE_DIRECTORIES` | unset | Further folders git may read although another account owns them, separated like `PATH`. The repository folders are included. The server's git ignores the account's own `git config`. |
| `REPOMEMO_PREVIEW_ROOT` | unset (the data folder) | The folder that holds the `previews` folder: converted PDFs, the conversions' work folders and LibreOffice's profile. Set it to a volume of its own when LibreOffice runs in another container that must see only that (V0.2.148; the compose file sets it to `/var/lib/repomemo-previews`). |
| `REPOMEMO_SOFFICE_WRAPPER` | unset | A command LibreOffice is started through, split on spaces, with `{work}` (the conversion folder) and `{profile}` (its profile folder) replaced, for example `bwrap --ro-bind / / --bind {work} {work} --bind {profile} {profile} --unshare-net --die-with-parent`. Use it to run conversions without network and without the data folder. |
| `REPOMEMO_REPO_CLONE_MAX_MB` | `2048` | The most the server's copy of one remote repository may grow to; a clone or fetch that goes over is stopped. `0` is no cap. Also in System › Settings › Limits. |
| `REPOMEMO_REPO_CLONE_TIMEOUT_MINUTES` | `30` | The longest one clone or fetch of a remote repository may run before it is stopped. Also in System › Settings › Limits. |
| `REPOMEMO_REPO_POLL_SECONDS` | `300` | How often linked repositories are checked for new commits and synced; `0` turns automatic syncing off. |
| `REPOMEMO_MAINTENANCE_INTERVAL_MINUTES` | `60` | Background maintenance (token and job cleanup, blob garbage collection, retries, database checkpoint); `0` turns it off. |
| `REPOMEMO_BLOB_GC` | `true` | Delete stored files no evidence references any more. |
| `REPOMEMO_JOB_RETENTION_DAYS` | `90` | Finished jobs kept this long; `0` keeps them forever. |
| `REPOMEMO_INDEX_RETRY_HOURS` | `6` | How often indexing that failed for good is retried. |
| `REPOMEMO_SYSTEM_ADMIN_EMAILS` | unset | Comma-separated account emails made **system administrators** at startup, once: the first start that sees an address records it (since V0.11.121), and only an account that existed and had a verified address before that start is promoted. A later start does not promote an address registered afterwards, or one demoted since. Registering a listed address later does **not** grant the role (addresses are not verified); the server logs a warning instead, and an administrator grants it in System › Users. The first account created on a new server becomes one automatically; use this to name one on an existing server. |
| `REPOMEMO_SYSTEM_AUDIT_RETENTION_DAYS` | `365` | System administration events kept this long; `0` keeps them forever. |
| `REPOMEMO_CAIRN_MAX_STEPS` | `8` | The most model calls one CAIRN request makes in Agent mode (1 to 30); each uses one of the person's `REPOMEMO_AI_REQUESTS_PER_HOUR`. Also a System setting. |
| `REPOMEMO_CAIRN_MAX_RUN_TOKENS` | `0` | The most tokens, read and written, one CAIRN request uses in Agent mode (0 to 2000000); it then answers with what it has. `0` sets no limit. Also a System setting, and a CAIRN administrator changes it on the CAIRN administration page. |
| `REPOMEMO_PERSONAL_AI_KEYS` | `false` | People may add a key of their own for a cloud provider of the catalog, in their profile. Their own questions are then asked with it; what the server does in the background, and everybody else, uses the connection's key |
| `REPOMEMO_CAIRN_BACKGROUND_MAX_FILES` | `200` | The most files one analysis reads in Agent mode (8 to 1000), in batches of eight with one more call for each batch and a last one for the analysis; each call uses one of the person's `REPOMEMO_AI_REQUESTS_PER_HOUR`, and the analysis ends partial, listing the files not read, when the allowance runs out or the person presses Stop. |
| `REPOMEMO_CAIRN_MAX_RUN_SECONDS` | `90` | The longest one CAIRN request takes in Agent mode (10 to 600); it then answers with what it has. Also a System setting. |
| `REPOMEMO_CAIRN_EVAL_PASSED_MODELS` | empty | Comma-separated model ids with a passing live CAIRN evaluation report on record (`npm run cairn:eval`). Since V0.9.129 it no longer decides the mode: every model that takes tools runs in Agent mode unless Jobs was chosen. The list is kept for the model score shown where models are chosen. |
| `REPOMEMO_CAIRN_SUMMARY_MODEL` | none | The name of a catalog model, such as `claude-haiku-5-5`, that writes the short summaries of long chats, so that a large model is not used for them. It is used only in a workspace that offers it, and never in place of a local model when it is a cloud one; anywhere else the chat's own model writes them |
| `REPOMEMO_CAIRN_TRACE_DAYS` | `90` | How long what CAIRN did for each answer (the steps of its run, personal to the person who asked) is kept; `0` keeps it forever. A system administrator can change it under System › Settings, and maintenance removes older traces. |
| `REPOMEMO_SETUP_WIZARD` | `true` | A brand-new server (no account yet) opens the **onboarding** in the web app to create its first system administrator. `false` skips it: the first account to register becomes system administrator, as before. |
| `REPOMEMO_SETUP_CODE` | generated | The one-time code the onboarding asks for (at least 12 letters or digits). When unset, the server makes one at each start until setup is done and prints it on its console, in a framed block, never in the log files. |
| `RUST_LOG` | unset | A raw log filter (tracing syntax). When set, it is used instead of the per-category levels until a system administrator chooses levels in **System › Settings › Logging**; resetting those brings it back. |
| `REPOMEMO_LOG_FORMAT` | `text` | Console log format: `text`, `compact` or `json` (one JSON object per line, for log collectors). With `json`, the lines written before the logging is up (a refused configuration, a data folder that cannot be used) and by the container's entrypoint are JSON objects of the same shape too (V0.4.29), so every line parses. The compose files set it, with `REPOMEMO_LOG_TO_FILE=false`. |
| `REPOMEMO_LOG_TO_FILE` | `true` | Keep logs in daily files `<data dir>/logs/repomemo-YYYY-MM-DD.jsonl` (JSON lines, UTC days), browsable and downloadable in **System › Logs**. |
| `REPOMEMO_LOG_RETENTION_DAYS` | `14` | Daily log files older than this are deleted by maintenance; `0` keeps them forever. |

`GET /health/ready` answers 200 when the database responds and 503 otherwise,
for load balancers and service managers. Security-relevant events (sign-ins,
lockouts, password changes, provider keys) are logged under the `audit`
tracing target.

Run the React web client in a second terminal:

```powershell
npm.cmd run web:dev
```

Open `http://127.0.0.1:3021`. The web client reads `VITE_REPOMEMO_API_URL`,
which defaults to `http://127.0.0.1:3020`; copy `apps/desktop/.env.example` to
`apps/desktop/.env.local` to override it.

The web client keeps its refresh token in an `HttpOnly; SameSite=Strict`
cookie, so the web app and the API must be on one site: `127.0.0.1:3021` and
`127.0.0.1:3020` are (ports do not matter), and so is one host behind a
reverse proxy. Do not mix `localhost` and `127.0.0.1`. `npm run build`
writes `apps/desktop/dist/content-security-policy.txt`: send its content as the
`Content-Security-Policy` header from whatever serves `dist/`, after building
with `VITE_REPOMEMO_API_URL` set to the API address people will use.
