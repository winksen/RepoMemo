# RepoMemo: Technical Mindmap

> **Audience:** engineers working on RepoMemo, reviewers, and anyone operating the shared server.
> **Companion:** [FUNCTIONAL_MINDMAP.md](FUNCTIONAL_MINDMAP.md) covers *what* the product does. [ROADMAP.md](ROADMAP.md) covers what has shipped and what comes next.
> **Scope:** code at `V0.15.69` (2027-01-01; V0.11.82 (2026-12-05); V0.4.67 closes the 0.4.x line (every check repeated; the plan for 0.5.x, single sign-on, written in `plans/2026-10-27-0.5-single-sign-on.md`); V0.4.66 gives the maintainer the 0.4 clean-install run (`clean-install.md` section 6: nine container steps and ten desktop steps, each with its guide and what to see, and a record sheet with a row for each; `container:check` keeps the steps, the rows and the guides); V0.4.65 closes a security pass over the deployment surface (`mindmap/security/2026-10-27-deployment-security-review.md`: 0 high, 1 medium, 2 low, 5 info, none open; the update signing key is a build step's, the web image checks the product name, a `_FILE` secret has a 64 KiB limit; `container:check` keeps them fixed); V0.4.64 lists every start and first-run-setup error with its cause and remedy (`docs/TROUBLESHOOTING.md`; `scripts/check-troubleshooting.mjs` reads `config.rs`, `setup.rs`, `check_config.rs` and `newer.rs` for what `bail!`, `with_context`, `anyhow!`, `ApiError` and the folder check push, and fails when the page does not quote one; four tests; run by CI); V0.4.63 adds the desktop administrator's guide (`docs/DESKTOP_ADMIN.md`: what to hand out, packaging with and without Rust, handing it to a team, keeping it current by a signed feed, taking it away; `container:check` keeps its sections, commands and files true); V0.4.62 adds the deployment guide for a new administrator (`docs/DEPLOYMENT.md`: containers or direct install, sizing, the first hour, backups, upgrades, with the repository's real commands; `container:check` keeps its sections, links and commands true); V0.4.61 documents where the app keeps its files on each system (`docs/DESKTOP_FILES.md`: the program, the configuration folder with `repomemo-desktop.json`, `server.json` and `.window-state.json`, the saved session in the credential store, the web view's data, no log of its own; how to find, change and remove each; `container:check` keeps the page true to the code); V0.4.60 builds the macOS app in CI (`desktop-macos.yml` on macos-latest: one universal .dmg for Apple silicon and Intel, signed and notarized when the Apple credentials exist (read by the build step alone) and ad hoc signed when not, checked with lipo, codesign, spctl and stapler, opened once, artifact `desktop-macos-universal`; nothing published); V0.4.59 builds the Linux app in CI (`desktop-linux.yml` on Ubuntu 22.04: AppImage and .deb for x86-64, the package inspected and its link registration checked, the AppImage and the installed package started on a display of their own, one `SHA256SUMS`, artifact `desktop-linux-x64`; the build commands no longer name `npm.cmd`); V0.4.58 checks that the desktop stays the web client (`npm run desktop:check`: a file that knows about the shell, or a style named for the desktop, must be in `apps/desktop/desktop-only.json` with a reason; stale entries fail; six tests; run by CI); V0.4.57 signs the Windows build in CI when the repository has a certificate (`WINDOWS_CERTIFICATE` imported in one step, thumbprint, SHA-256, timestamp, both installers and the program; the job fails on a missing or untimestamped signature and says plainly when a build is unsigned; the SmartScreen guidance); V0.4.56 offers signed updates (`updates.rs` with `tauri-plugin-updater`: the administrator's feed in `repomemo-desktop.json` is looked at without asking, the project's release feed only when the person opts in and the build has the release key; `requireSignedVersion`; `UpdateOffer`; `scripts/update-feed.mjs` writes `latest.json`; a tag with the signing key publishes the signed installer and the feed; three zip advisories ignored by the maintainer's decision); V0.4.55 trusts a server's own certificate authority for that server only (`certificate` in `repomemo-desktop.json`: a PEM bundle; `trust.rs` runs a loopback relay that checks the server's certificate against the bundle alone, forwards to one origin, follows no redirect and answers only with the run's secret; the window may call the relay only; the transport rewrites that server's requests to it; `desktop:package --certificate`); V0.4.54 opens pages of the client in the app from `repomemo://open?server=&path=` (`deeplink.rs`: only the client's own paths for the connected server, with a reason shown for any refusal; the deep-link plugin, single-instance passing the link to the running copy, `take_pending_link`; browsers offer `OpenInAppLink`; the installer registers the scheme for the person); V0.4.53 tells a person of new notices while the app is in the background (`NoticeWatcher` looks every minute at the notices their preferences let through and, from the background, the shell shows one system notification (`notice.rs`, `tauri-plugin-notification`); the icon's badge is the unread notices plus the Review queues, a count or a Windows dot; the `Notifier` seam keeps a browser out of it); V0.4.52 saves files through a native dialog in the app (`files.rs` `save_file` with `tauri-plugin-dialog`: raw bytes, the name as a cleaned suggestion; every download of the client goes through `saveBlob`, which the app replaces with `saveThroughShell`); V0.4.51 gives the app an identity (icon set made from the logo; publisher, copyright and descriptions in the executable and installer; one copy per person with `tauri-plugin-single-instance`, not blocking `--forget-session`; size and place kept by `tauri-plugin-window-state`; the title bar follows the page title through `followPageTitle`); V0.4.50 makes the Windows installer per person and silent-capable (`installMode currentUser`, `/S`, shortcuts from the template, `windows/hooks.nsh`: the uninstaller offers to forget the saved session by running `--forget-session`, which opens no window; no console behind a release build; CI installs, opens and removes it); V0.4.49 builds the Windows app in CI (`desktop-windows.yml` on windows-latest: NSIS installer that fetches WebView2, an offline installer that carries it, the portable executable started once, one `SHA256SUMS`, artifact `desktop-windows-x64`; nothing published); V0.4.48 hands a team a ready app (`scripts/package-desktop.mjs`, `npm run desktop:package`: the app's own checks of address, name and help link; with Rust it builds with the address compiled in, with `--from` it adds the configuration file to the CI artifact; portable zip, installer, config and sums); V0.4.47 reads an administrator's file (`repomemo-desktop.json` beside the executable or in the config folder, in `config.rs`: server, name, locked, support; `choose_start` puts the packaged address first, then a locked file server, then the saved one; a bad file is shown and obeyed in nothing; `DesktopConfigProblem`); V0.4.46 lets an app be packaged for one server (`REPOMEMO_PRESET_SERVER` compiled in, checked like a typed address; a locked `Connection` that ignores the saved address and refuses `prepare_server`, `remember_server` and `forget_server`; `server_locked`; `desktopPreset.test.tsx`); V0.4.45 puts the connect screen and the sign-in page in one frame (`components/AuthFrame.tsx`; `connectScreen.test.tsx`); V0.4.44 sends every request through one transport (`lib/transport.ts`: the page's `fetch` or the shell's plugin client with no redirect; `lib/platform.ts` capabilities replace runtime tests in components; `desktopConnection.ts`; `transport.test.ts`); V0.4.43 audits the desktop against the web client (`docs/DESKTOP_PARITY.md`: fourteen differences, each closed by a release or kept for a reason, and the nine files that know about the desktop; `desktopParity.test.ts` keeps one bundle, one entry and the list true); V0.4.42 pins everything the release pipeline runs (`scripts/pins.mjs` and tests: actions by commit, `FROM` by digest, and any image pinned somewhere is refused unpinned anywhere in workflows, compose files and scripts; Dependabot also watches the compose files and groups the actions); V0.4.41 adds a quick start (`deploy/quickstart.sh` fetches a release's `repomemo-compose-<version>.tar.gz`, checks it against `SHA256SUMS` before unpacking and pins the version; `package-compose.sh` packs the list in `compose-bundle.txt` reproducibly; the release attaches both with the sums; CI's `quickstart` job); V0.4.40 runs the released images from compose (`docker-compose.yml` pulls `ghcr.io/repomemo/repomemo-<name>:${REPOMEMO_VERSION}`, `docker-compose.build.yml` adds the builds; `upgrade.sh` pulls unless the build file is in `COMPOSE_FILE`; `check-compose-images.mjs` and a CI job read both); V0.4.39 writes the release page from the changelog (`scripts/release-notes.mjs` and its tests: the entry, then the images, archives, sums and installers; the archives workflow makes or rewrites the release with `--notes-file`); V0.4.38 attests the images (`release-images.yml`: a keyless signed build attestation and a signed SPDX SBOM per joined image, kept on the registry; `docs/VERIFYING_IMAGES.md`); V0.4.37 publishes the images on a tag (`release-images.yml`: the checks, the four images built natively for amd64 and arm64, one multi-architecture name each under X.Y.Z, X.Y and latest on GHCR); V0.4.36 refuses to start on a database written by a newer release (`newer.rs`: the `repomemo.version` marker and the migrations, naming both versions, before anything changes; `docs/DIRECT_UPGRADE.md`); V0.4.35 builds the server for three platforms and attaches the archives to the release (`server-archives.yml`: native runners, tag must be the version, one checked `SHA256SUMS`); V0.4.34 documents front doors for direct installs (`docs/FRONT_DOORS.md`, `deploy/direct/Caddyfile` and `nginx.conf`, validated by Caddy and nginx in CI); V0.4.33 runs as a Windows service (`repomemo-server service install|uninstall|run` with `windows-service`; `runner.rs`; `service/install.ps1` and `uninstall.ps1`; CI's `server-archive-windows` job); V0.4.32 adds a hardened systemd unit and an installer safe to run twice (`deploy/direct/service/`: user, folders, release link, settings made once; CI installs the archive as a service and verifies the unit); V0.4.31 packs the server as a release archive (`scripts/package-server.mjs`: bin, web, config, service, readme and checksums; tar.gz for Linux, zip for Windows; `deploy/direct/repomemo.env.example`; CI's `server-archive` job); V0.4.30 adds an example Prometheus behind a `monitoring` profile (`deploy/monitoring/`: a scrape of `/v1/system/metrics` with a token; never on by default; CI's `monitoring` job); V0.4.29 logs JSON to standard output in containers (`REPOMEMO_LOG_FORMAT=json`, no log files; `stderr_line` and the entrypoint's `say` give the same shape so every line parses; audit told apart by target); V0.4.28 gives every service a health check, a stop grace period and rotated logs (`up --wait` waits for the whole stack; limits documented; CI and `container:check` hold it); V0.4.27 tests the upgrade from the previous release in CI (`upgrade-from-previous`: seed on V0.3.27, move the volume, verify through this release; `scripts/upgrade-test.mjs`, `deploy/upgrade-from.txt`); V0.4.26 chains the first hour in `scripts/smoke-test.mjs` (setup, workspace, upload, indexing, search, backup, export, import) and runs it over the compose stack in CI; V0.4.25 adds `deploy/backup-volumes.sh` and `deploy/restore-volumes.sh` (volume archives; empty volumes only; CI's `volume-restore` job restores into a second stack); V0.4.24 adds `deploy/upgrade.sh` (backup through the API, pull, restart and wait, the old tag put back on failure; CI's `upgrade-script` job); V0.4.23 adds `deploy/init.sh` and `deploy/init.ps1` (a `.env` with strong secrets and the host name; never overwrites; CI's `init-scripts` job); V0.4.22 puts the database, the files and the backups in volumes of their own (`repomemo-db`, `repomemo-files`, `repomemo-backups`; `deploy/migrate-volumes.sh` moves a 0.3.x volume into them); V0.4.21 checks the server's version at start in the client (`lib/versionCheck.ts`, `VersionMismatch`, `/health`'s `version`; in the browser and the desktop connect screen); V0.4.20 serves the web app itself when asked (`REPOMEMO_WEB_DIR`, `web_files.rs`; `REPOMEMO_PRODUCT_NAME`; the API's paths unchanged); V0.4.19 adds sample front doors (`deploy/proxies/`: nginx and Traefik, with the server's trusted-proxy settings, unbuffered event streams and HSTS; read by `container:check`); V0.4.18 makes TLS an optional piece (`edge` profile: `docker/Caddyfile.edge`, automatic or supplied certificates; the compose `proxy` is now `web` over plain HTTP plus `edge`); V0.4.17 supports the web app and the API on two addresses (`REPOMEMO_COOKIE_SAMESITE`, a 403 for an unlisted origin presenting the cookie, the web image's policy built at start, `scripts/cross-origin-test.mjs`); V0.4.16 forwards the API from the web image (`REPOMEMO_API_UPSTREAM`, `docker/web-entrypoint.sh`, streams unbuffered; CI's `same-origin` job); V0.4.15 makes the web client an image of its own (`repomemo-web`: the `webapp` stage and `docker/Caddyfile.web`, plain HTTP on 8080, hashed files cached, `/config.json` and `/healthz`; CI's `web-image` job); V0.4.14 makes the web app read `/config.json` when it starts (`lib/runtimeConfig.ts`: `apiUrl`, `productName`; default file from the build; the proxy serves one from the environment); V0.4.13 scans the images in CI (`image-scan`: Trivy pinned by digest, high and critical findings fail, reports kept; `.trivyignore`); V0.4.12 builds and tries the converter image on its own (CI's `converter-image` job; `REPOMEMO_CONVERTER_IMAGE` for the `previews` profile; `container:check` rules); V0.4.11 adds `deploy/api.yml` (the API alone: no web client, no proxy, one loopback port; started by CI's `api-only` job, read by `container:check`); V0.4.10 starts the server through `docker/entrypoint.sh`, which hands a volume that belongs to someone else to user 10001 and drops to it (five capabilities in compose, held by `container:check`); V0.4.9 labels the three images (`org.opencontainers.image.*` from the build arguments, held by `container:check`); V0.4.8 adds `repomemo-server --health` and drops `curl` from the image (the binary is stripped; `container:check` holds it); V0.4.7 builds the server's dependencies in a cached layer (`cargo chef` in the Dockerfile, CI's `server-image-cache` job, `container:check` rules); V0.4.6 stops cleanly (`RunningServer`: listener dropped, streams ended at once, grace `REPOMEMO_SHUTDOWN_GRACE_SECONDS`, jobs closed as interrupted, the write-ahead log folded back); V0.4.5 checks the folders at start (`startup_report`: not writable or full refuses with the reason as the first log line, under the disk floor or on a network file system warns); V0.4.4 lets the database, the files and the backups sit in three folders (`REPOMEMO_DB_DIR`, `REPOMEMO_BLOB_DIR`, `REPOMEMO_BACKUP_DIR`; `StorageConfig`, `.incoming` staging beside the files, `inspect_environment_split`); V0.4.3 names the build (`build_info.rs`: `version`, `commit`, `built_at` and `image` in `/health`, `--version`, three build arguments of the Dockerfile held by `container:check`); V0.4.2 adds `repomemo-server --check-config` (`check_config.rs`: the start's own validation, a report with the secrets hidden, the data folder tried, exit codes 0, 1, 2); V0.4.1 lets the five secrets be given as files (`NAME_FILE`, `env_secret` in `config.rs`; both forms at once are refused); V0.4.0 opens the 0.4.x line, preparation for deployment of the server and the client, containers first, with the desktop app resumed as the web client: no code changed, the plan is [plans/2026-10-25-deployment.md](plans/2026-10-25-deployment.md) and the index [RELEASES_0.4.md](RELEASES_0.4.md); V0.3.27 closes the 0.3.x line: the release checks are repeated (the advisory RUSTSEC-2026-0387 on `crypto-bigint`, reached only through `jsonwebtoken`'s elliptic-curve backends, is written into `deny.toml` with its reason and a date to revisit), and the theme of V0.4.0 is recorded as a proposal with its plan, [single sign-on](plans/2026-10-24-single-sign-on.md); V0.3.26 closes the seventh security review ([mindmap/security/2026-10-24-0.3-security-review.md](security/2026-10-24-0.3-security-review.md): one medium and six low findings fixed, none open: addresses and mentions read in one pass, the import's place taken before the upload, finished import jobs capped and read with the managing scope, archive sizes taken from the stored files, recent places forgotten at sign-out); V0.3.25 closes three accessibility gaps (the shared `Dialog` starts with a skip link to its buttons, `useToolbarKeys` gives a `role="toolbar"` one tab stop with the arrow keys, Home and End for the note editor and the bulk bar, and no button-like control is under 24 px, the `--target-min` token), each held by `a11y:check`); V0.3.24 lets the backup passphrase change (`REPOMEMO_BACKUP_KEY_PREVIOUS`: `open_with_configured` for restores, `tell_keys` for the listing's `sealed_with`, `reseal_backup` and `POST /v1/system/backups/{name}/reseal`, `backup reseal` in the console, *Seal again with the current key* on the page, and a second copy sent afresh when the backup was sealed again); V0.3.23 tries the container in CI (the `compose` job runs `docker compose up --build --wait` with throwaway secrets and asks `/health/ready` through the proxy; the `images-arm64` job builds the server and proxy stages for `linux/arm64` on `ubuntu-24.04-arm`), and `container:check` insists on both; V0.3.22 keeps the calls a connector's or repository's webhook received (migration 0043 `webhook_deliveries`, `record_webhook_delivery`, `Asked`/`note_delivery` in [webhooks.rs](../apps/server/src/webhooks.rs), `WebhookDelivery`) and lets a writer send one that asked for a sync again (`GET .../webhook/deliveries`, `POST .../webhook/deliveries/{id}/resend`, `WebhookDeliveries` in the settings dialogs); V0.3.21 reads references between tracker items (`mentions::ItemIndex` and `find_references`: `#12`, `owner/repo#12`, GitLab `!12` and the address of an item, kept as mentions of kind `item`) and keeps who approved a pull request (`ReviewOutcome` in the item's metadata `approved_by` and `changes_requested_by`, GitLab approvals read through `approvals_like`, the line in the pull request's text, `PullReviewSummary` on its page); V0.3.20 lets an import run as a background job (`ImportQuery.background`, `ImportJobs` in `AppState.import_jobs`, `GET /v1/workspaces/import/jobs/{job_id}`, `Progress` reporting the stages through `read_archive`; the web client follows it with `importSharedWorkspaceArchive` and shows a progress bar); V0.3.19 puts the earlier versions of files and the saved searches in the workspace archive (archive format 2: `ArchiveVersion`, `ArchiveSavedSearch`, `WorkspaceArchiveData.stored_files`, their blobs in `blobs/`; an import restores them, credits nobody by account; format 1 archives still read); V0.3.18 gives templates four more Overview cards (`repositories_in_sync`, `reviewed_90_days`, `needing_review`, `duplicates`: `PULSE_CARDS` 15, the metrics response gains six figures from `workspace_review_figures` and the review queue's reads, `pulseCards.tsx` draws them; General's nine are unchanged); V0.3.17 adds code symbols (`SymbolKind` gains `Constant`, `Variable`, `Field`, `Property` and `TypeAlias`; `symbol_descriptors` reads Go package-level `const`, `var` and named types and aliases, Java fields, C# properties, PHP properties and constants; `INDEXER_VERSION` 5 refreshes stored indexes); V0.3.16 names the last author and date of a repository file beside its citations (`Citation.last_author` and `last_changed_at`, filled from the search result or the artifact's synced metadata; shown by `citationChange`; not sent to the AI provider); V0.3.15 matches `CODEOWNERS` owners to workspace members (`match_owners`, `GET …/code-owners`) and lets a writer ask a matched owner to review a file as a task (`POST …/review-requests`, `CodeOwnersHint`); V0.3.14 offers *View at commit* from memory cards and repository summaries (the commit a card's link names is kept in the link's metadata, `MemoryEvidence.commit`; a summary's citations name the commit it describes); V0.3.13 gives the command palette recent places (kept per account in the browser) and a *New note* command (`paletteRecents.ts`, `requestNewNote`, a focused note form on the Evidence section); V0.3.12 gives search across workspaces filters (kind of file, language, days) and memory cards (`SearchAllRequest`, `CrossSearchResponse.memory_cards`, a filter row and a card list in `CrossSearch.tsx`); V0.3.11 lets assistant lookups and searches read the turn before (`earlier_subject` in `agent.rs`: "search for it" after "find the file about login" searches for `login`); V0.3.10 adds a count to the Review tab and a snooze for a review item (migration 0042 `review_snoozes`, `PUT` and `DELETE /v1/workspaces/{ws}/review/snoozes`, `split_snoozed`, `ReviewQueue.snoozed`, `useReviewQueue` shared by the tab and the page, a *Snooze* choice and a *Snoozed* list on the page); V0.3.9 reads `@mentions` in task descriptions and memory cards: `notify_mentions` generalizes `notify_artifact_mentions` with a `MentionedIn` place, types `task_mention` and `memory_mention`, direct members only, the author and people already named left out on a save, the `@` suggestions on the task and memory fields; V0.3.8 restores an earlier version of a file as a new version (`POST /v1/artifacts/{a}/versions/{n}/restore`, `StorageEngine::restore_artifact_version`, a *Restore* button with a confirmation on the version history for people who can change the file; the replaced content is kept, the history only grows); V0.3.7 brings the documents level with one client: both mindmaps, the user guide, `PRODUCT.md`, the clean-install page and the technical rows for the shell, archives, accessibility and styles no longer describe a standalone desktop mode, and UPGRADING.md and the changelog are where it is still named; V0.3.6 empties the desktop shell of its second mode: the 26 Tauri commands that served it, `RepoMemoCore::boot` and `AppState`, `handoff.rs` with the move's four commands, the dialog plugin and its permission, and the `repomemo-api`, `repomemo-domain`, `chrono`, `tokio` and `tauri-plugin-dialog` dependencies are gone, so the shell is `lib.rs` (a plugin, a state and eight commands) and `connection.rs`, and `cargo tree -p repomemo-desktop` reaches no `repomemo-*` crate; V0.3.5 deletes the desktop client's second mode: `App.tsx` goes from 2,757 lines to 12, `lib/repomemoApi.ts` and the move's screen and `lib/handoff.ts` go, with about 870 CSS rules that only they used and the exemptions they had in the accessibility and style checks; `DesktopApp` opens on the saved server or the address screen and forgets the two storage keys the local app left; nine tests go (web 325); the shell's Tauri commands stay until V0.3.6; V0.3.4 prepares the record: the clean-install page records the maintainer's run, gives a reason for every open box, carries a browser-pass sheet and a triage of the open checklist items, and the performance page carries a before and after track M sheet, with no code changed; V0.3.3 formats the whole workspace with `cargo fmt --all` and makes `cargo clippy -- -D warnings` clean (behaviour-preserving corrections), both of which CI blocks on; V0.3.2 compiles every test (547 Rust, 334 web, 9 checker, counted from the source) and hands them over for one run, changing no code; V0.3.1 sets the version to 0.3.1 and changes no code, since the tests of 0.3.0 found nothing to correct; V0.3.0 sets the version after the clean-machine install and changes no code; V0.2.193 closed track N: the release checks are repeated after workspace templates, the documents are brought level with the code (test counts, the gaps table, the upgrade notes, the status of the track), and the feature freeze is back on until the tag; V0.2.192 is the security pass on the workspace templates surface: a review page (`mindmap/security/2026-10-22-workspace-templates-security-review.md`, 0 high, 2 medium, 2 low, 4 info) and the fixes of every medium and low finding: the two folder pattern matchers can no longer be stalled, and what a template file makes a message quote is written out and cut; V0.2.191 lets an owner or administrator download a workspace's setup as a template file from Settings › Template: the template in use with its saved adjustments folded in, under a chosen id and name, as JSON that passes the template checks and holds nothing of the workspace; V0.2.190 adds the console commands `templates list`, `templates show` and `templates validate <file>` and a Templates panel in System › Overview that lists every template with its source and each custom file left out with the place and the reason; V0.2.189 lets an operator add workspace templates from a folder (`REPOMEMO_TEMPLATES_DIR`, read at start): valid files are offered and tagged Custom, a bad or shadowing file is left out and named in System › Overview, the server check and the log, and nothing a file holds can stop the server; V0.2.188 adds a checker and an authoring guide for workspace templates (`npm run templates:check`, `docs/TEMPLATES.md`, `definitions/_example.json`) and a CI step: a bad value, an unknown key, a changed version and a template id in code are refused with the file and the line; V0.2.187 names a workspace's template on its dashboard card with one headline figure the template chose (`overview.headline`, one of four countable pulse cards), carried by the dashboard's single request for the page's workspaces; General shows no badge; V0.2.186 fills the repository link form with the include and exclude rules a template offers (the `repositories` block): an offer the person keeps, edits or clears, recorded as what was kept, and never applied to a repository already linked; V0.2.185 gives the assistant a template's phrases and focus: up to twelve phrases the keyword router recognises after its own rules (`route_by_phrases`) and one line about what the workspace is for that Ask is given as context (`ask_system`); the Ask prompt is unchanged without a focus and nothing in it is loosened; V0.2.184 reads the `map` block: the knowledge map puts the template's kinds of file first in its coverage table and the template's preferred kind of link first in the table of links and on top in the graph (`map.coverage_first`, `map.relations_first`, `emphasis.ts`); nothing is left out of the map; V0.2.183 reads the `review` block: the review queue lists the kinds of item its template names first, each as a group with the longest-waiting first (`review.order`, `order_items`), and General and Software engineering keep the mixed list; V0.2.182 adds a health check for stale evidence: `HealthDetector::StaleEvidence` finds files nobody has changed or marked verified for as long as the template allows (`health.stale_after_days`), run only where a template lists it (Operations after 90 days, the Knowledge base after 180) and never in General; V0.2.181 reads the `health` block: the health checks that run, and the order their findings are listed in, follow the workspace's template (`HealthPlan`, `RepoMemoCore::health_plan`, the cache keyed by the plan), and the four templates choose theirs; V0.2.180 adds a preference for recent evidence to the ranking profile: `ranking.recency` (a half-life in days and a maximum factor of at most 1.2), `recency_factor` and `RankingRule::Recency` in `repomemo-retrieval`, `artifact_updated_times` in storage, and Operations and incidents prefers recent evidence; it is off elsewhere; V0.2.179 adds boosts to the ranking profile: by kind of evidence, kind of document and folder pattern (`ranking.boosts`, at most 16, factors 0.8 to 1.3, the product of those that match held to 1.5), a folder-pattern matcher that is never a regular expression, and the four templates' boosts; V0.2.178 makes search ranking a profile that comes from the workspace's template: `RankingProfile` in `repomemo-retrieval` (so far one rule, verified evidence by a factor), `hybrid_search` taking it from the caller, the `ranking` block (`verified`, 0.8 to 1.3) and `RepoMemoCore::ranking_profile`; General ranks exactly as before; V0.2.177 adds Settings › Template: owners and administrators choose a workspace's template with a preview and a confirmation, adjust the landing section, what sits under More and the suggested questions, and reset them (`GET /v1/templates/{id}`, `overrides` on `PUT …/template`, `TemplateSettings`); V0.2.176 reads the `assistant` block (order and suggestions) and a `retrieval` block (type chips): the assistant lists its jobs in the template's order and suggests questions that fill the box and send nothing, the command palette follows the order, and the Retrieval page shows the template's kinds of evidence as chips; V0.2.175 reads the `evidence` block: the evidence ledger opens in the template's view (a person's own choice wins) and lists the template's preferred file types first (`evidence` in `GET …/template`, `templateEvidence.ts`), and the four templates choose theirs; V0.2.174 reads the `overview` block: the Overview shows the pulse cards its template asks for, in its order (`overview.cards` in `GET …/template`, `pulseCards.tsx`), and the four templates choose theirs; V0.2.173 reads the `labels` block: sections and kinds of evidence can be named by the template (`labels` in `GET …/template`, `LabelsBlock`, the tab and its tooltip, `pageTitle` through `PageAnnouncer`, the command palette, and the type tags of the evidence and Retrieval pages), and the four templates carry their names; V0.2.172 reads `sections.landing`: a workspace opened without naming a section goes to its template's landing section (`/workspaces/<id>` is parsed as a landing request and `WorkspaceLanding` replaces the address), and the command palette lists the sections in the template's order; V0.2.171 reads the `sections` block: the workspace tabs follow the template's order, with the lesser sections under a More menu (`ResolvedSections`, `sections` in `GET …/template`, `arrangeSections`, `WorkspaceTopbar` and `WorkspaceMoreMenu`), and the four templates carry their arrangement; V0.2.170 ships the four first templates as data (`software-engineering`, `operations`, `product-decisions`, `knowledge-base`: `meta` and `starter_folders` in `crates/templates/definitions/`), so the picker lists five and each creates its folders; V0.2.169 adds the template types and a picker to the web client: `useTemplate` and `useTemplateCatalogue` on the query cache, `TemplatePicker` (cards with icon, name and summary) in the create-workspace form and in the setup wizard's first workspace, and `createSharedWorkspace` sending `template_id`; with only General offered the picker does not show; V0.2.168 lets a workspace be created from a template: `POST /v1/workspaces` takes an optional `template_id`, the template's `starter_folders` block (up to 12 folders, two levels) is created in the same transaction as the workspace, and a template this server lacks is refused before anything is made; V0.2.167 adds the template routes: `GET /v1/templates`, and `GET` and `PUT /v1/workspaces/{id}/template` (any member reads; an owner or administrator with a session or an `admin` token changes it, recorded as `workspace_template_changed`); V0.2.166 gives a workspace its template: the `template` setting (`WorkspaceTemplateRef`), `StorageEngine::workspace_template_ref` and `set_workspace_template_ref`, `Catalogue::resolve` and `RepoMemoCore::effective_template`, which settle the choice once, fall back to `general` with a reason and keep the answer until the choice changes, and an archive import that writes the reference back; V0.2.165 adds the built-in catalogue to `crates/templates`: the `definitions/*.json` files of one folder are registered by `build.rs` with no Rust edited, and `Catalogue::{get, list}` answers with `general` first; V0.2.164 adds `crates/templates` (`repomemo-templates`), the format's `format` and `meta` keys with their limits and validation, and the General template defined in code; nothing depends on the crate yet; V0.2.163 opens track N, workspace templates, with the design: a template is data over a closed set of modules, written down in [technical/workspace-templates.md](technical/workspace-templates.md) and the decision record 0005, and nothing in the code reads one yet; V0.2.162 repeats the release checks after tracks L and M (typecheck, styles, accessibility, types, versions, documentation, container and migrations, `cargo deny check` and `npm audit` with development packages), closes the fifth security review and restores the feature freeze until the tag; V0.2.161 sheds load: a cap on requests being served for the whole server (`REPOMEMO_MAX_IN_FLIGHT`, `503` with `Retry-After`) and for one account (`REPOMEMO_MAX_IN_FLIGHT_PER_ACCOUNT`, `429`), counted in `/v1/system/metrics`, with health checks, sign-in and the event streams outside the count (`load.rs`); V0.2.160 compresses JSON and text answers with gzip or Brotli for a client that asks (`compression::layer`, `tower_http::compression`), leaving event streams, downloads, range answers, formats already compressed and answers under 1 KiB as they are; V0.2.159 tunes the SQLite read connections: a page cache of 32 MiB each (`REPOMEMO_SQLITE_CACHE_MB`), memory-mapped reads up to 256 MiB each (`REPOMEMO_SQLITE_MMAP_MB`) and temporary tables in memory; the writer keeps SQLite's defaults; V0.2.158 runs a search across workspaces four workspaces at a time after settling every workspace's rights and AI policy, and embeds the query once for each provider and model the workspaces share (`RepoMemoCore::search_workspaces_detailed`); V0.2.157 reads only the commits since the previous sync for the last authors (`GitRepo::last_changes_since`, `git log previous..commit` when `merge-base --is-ancestor` says the previous commit is behind this one, merged into the authors stored with the files), and falls back to the full pass when the history was rewritten or too many commits are new; V0.2.156 ends a repository sync after resolving the commit when the commit, the include and exclude rules and the indexer version are those of the last complete sync and nothing is waiting to be indexed (`nothing_to_sync`; `RepoSyncReport.nothing_changed`; `last_synced_settings` and `last_synced_indexer_version` in the source's metadata); V0.2.155 stops the web client asking for the whole file list: a workspace page holds the newest 500 files (one paged request, `useArtifacts`, with the total), the evidence search and the command palette ask the server (`POST …/artifacts/query` with a limit, which now answers with each file's folder and repository), and a call without a limit is capped; V0.2.154 pages `GET …/artifacts` in SQL (`StorageEngine::list_artifacts_page` with a count, the folders and repositories of that page only, `X-Total-Count` always, a cap of 2,000 files without `limit` marked by `X-RepoMemo-Truncated`) on a new index (migration 0041, `idx_artifacts_workspace_updated`); V0.2.153 streams an upload or a new version to a temporary file in `<data>/tmp/` while it is hashed (`StagedBlobWriter`, `StorageEngine::store_staged_blob`, `receive_upload` in `artifacts.rs`), so a file is never held whole in memory, and caps the bytes of uploads in flight (`REPOMEMO_UPLOAD_INFLIGHT_MB`, `503` with `Retry-After`); V0.2.152 sets the body limit per route: 1 MiB for every JSON route (`JSON_BODY_BYTES`), and `REPOMEMO_MAX_UPLOAD_MB` only on the routes that take a file (upload, new version, workspace import); V0.2.151 sends a single-file re-index through the indexing queue (`IndexQueue::enqueue_manual`: one job and one queue entry per file, the same cap as every other file) and records who started a job (migration 0040, `indexing_jobs.started_by`), so a job is cancelled by its starter or an administrator; V0.2.150 builds the artifact page's document text from the passages indexing stored (`stored_document_text` in `RepoMemoCore::get_artifact`), reads a file not indexed yet once on the blocking pool, and reads only the start of the stored file for the plain preview; V0.2.149 has every artifact route read the summary and check the caller's rights before anything else (`readable_artifact_summary`, `writable_artifact_summary` in `artifacts.rs`), so a refused request starts no document reader; `started_readings` and `recent_readings_of` in the ingestion crate count the readings; V0.2.148 locks the server container down (read-only root, no capabilities, no-new-privileges) and moves LibreOffice into a converter container with no network that sees only the previews volume (`REPOMEMO_PREVIEW_ROOT`, a socket wrapper); `container:check` asserts each setting; V0.2.147 treats `//host` and `\\host` links as external (host shown, new tab) and stops offering *Open in Office* for macro-enabled formats; V0.2.146 tightens the input rules for new addresses and names, writes the sign-in address to logs escaped, and starts local git with a cleared environment; V0.2.145 counts IPv6 clients by their /64 for limits and lockouts, caps concurrent password hashing (429 when full) and bounds the limiter maps; V0.2.144 stops two tabs renewing together from ending every session (migration 0039: a token rotated less than 30 seconds ago is refused with 409, the web app renews one tab at a time) and prefixes the refresh cookie with `__Secure-` over HTTPS; V0.2.143 makes who creates organizations and who links a local repository two System settings, system administrators only by default; V0.2.142 makes an organization role change reach only the workspaces whose access came from the organization (migration 0038: `workspace_memberships.origin` and `workspace_membership_removals`); V0.2.141 sends activity events on the live stream to owners and administrators only (everyone else gets a `changed` notice with the kind of change), as the activity feed itself already did; V0.2.140 adds the `admin` token scope (migration 0037) and `ManagingSubject`, the extractor of the routes that grant access, delete, repoint, link or export; a revoked token ends the live streams it opened; V0.2.139 limits an AI provider address to a host and a port (the built-in list names Ollama's port and OpenRouter's, allows no path beyond the provider's own) and gives the connection test one answer for an address nothing answers at; V0.2.138 locks LibreOffice's profile (rewritten before every conversion: macros off at level 3, no active content, links never updated, no update check, Java off) and keeps the state of a preview per workspace; V0.2.137 makes layout-accurate Office previews opt-in (`REPOMEMO_OFFICE_PREVIEWS`, off by default) and refuses a LibreOffice older than the fixed releases (`Converter::status`, `probe_version` read at start); V0.2.136 moves the server image to Debian 13, whose git 2.47.3 the remote-clone check accepts, and has `container:check` assert the pair; V0.2.135 pins every CI action to a commit and every base image of the `Dockerfile` to a digest, adds `.github/dependabot.yml`, and teaches `scripts/check-container.mjs` to refuse a moving tag; V0.2.134 moves the web toolchain to Vite 8, `@vitejs/plugin-react` 6 and Vitest 4 (`apps/desktop/package.json`; `vite.config.ts` gains `mockReset` so mocks reset between tests as before), so `npm audit` finds nothing even with development packages; V0.2.133 updates five transitive web packages inside their ranges (`package-lock.json` only), so `npm audit` lists the Vite and Vitest families alone; V0.2.132 builds `sqlx` without a TLS stack (`runtime-tokio` in place of `runtime-tokio-rustls`), so only `reqwest`, `repomemo-mail` and Tauri link `rustls`; V0.2.131 moves spreadsheet reading to `calamine` 0.37 with `zip` 9 and `quick-xml` 0.42 (the ingestion crate reads XML as text, `rust-version` 1.88, one `quick-xml` left in the lock); V0.2.130 starts track L with a lockfile-only update of the TLS stack (`rustls` 0.23.46, `rustls-webpki` 0.103.16, `webpki-roots` 1.0.10) and lifts the freeze for tracks L and M; V0.2.129 closes track K: the checks pass again, the notes for V0.3.0 cover the polish and the feature freeze is back on until the tag; V0.2.128 brings DESIGN.md in line with the code: accent, control sizes, layer scale, icon sizes, button treatments, every building block and the form, feedback and focus rules; V0.2.127 extends `scripts/check-styles.mjs` to refuse bare element styles, raw colours, raw layers and raw control heights, with the older cases listed in `scripts/styles-baseline.json`; V0.2.126 adds `test/buildingBlocks.test.tsx`, which covers every shared building block of `components/ui` that had no test (written, not run); V0.2.125 returns focus to the opener after a dialog and to a neighbouring item after a deletion (`lib/focusReturn.ts`); V0.2.124 gives every mutation of the web client a success toast or a visible state change (and an error toast on failure); V0.2.123 pages the long lists (notifications, task columns, memory cards, System users, jobs and audit, repository files) at 24 rows with the shared `Pagination`, through `usePagedList` (`lib/usePagedList.ts`); V0.2.122 makes `Field` mark a control the browser refuses (`lib/fieldMessage.ts`): `aria-invalid`, a one-line message, focus on the first one; V0.2.121 makes Ctrl+Enter (Cmd+Enter on macOS) submit the form of any `Textarea` and of the note editor, through `lib/submitShortcut.ts`; V0.2.120 adds `useUnsavedChanges` (`lib/unsavedChanges.ts`) and navigation guards in `web/router.ts`, so a dirty form asks before the page changes; V0.2.119 gives `Dialog` a `size` (`sm`, `md`, `lg`) and an `onSubmit` that makes Enter in a field run the decisive action; V0.2.118 moves the assistant dock and panel and the command palette onto `IconButton`, `Field`, `LoadingState`, `EmptyState` and the `danger` and `busy` buttons; the pages-on-the-shared-pieces track (K4) is complete: V0.2.102 to V0.2.118; V0.2.117 moves the System toolbars and filters onto labelled `Field`s, `Switch`, `EmptyState` and the `danger` and `busy` buttons; V0.2.116 moves System › Settings rows and the setup wizard's settings steps onto one `SettingControl` (`web/system/SettingControl.tsx`: switch, dropdown or number field with a range message), with the `danger` button for detaching; V0.2.115 moves mail settings onto `Field`, `FieldRow`, `Switch`, `Checkbox`, `LoadingState`, `EmptyState` and the `busy` button; V0.2.114 moves the connector forms onto `Field` (with hints), `LoadingState`, the `danger` button and the `busy` button; V0.2.113 moves the repository forms and pages onto `Field` (with hints), `FieldRow`, `Badge` (`STATUS_TONE`), `LoadingState`, the `danger` button and the `busy` button; V0.2.112 moves the artifact page onto `Field`, `Badge`, `LoadingState`, `EmptyState` and the `busy` button; V0.2.111 moves the memory section, the memory card page and the save-as-memory dialog onto `SearchField`, `Field`, `Combobox`, `Checkbox`, `EmptyState`, `LoadingState` and the `busy` button; V0.2.110 moves tasks onto `Field`, `Checkbox`, `IconButton`, `EmptyState` and the `busy` button; V0.2.109 moves retrieval onto `SearchField`, labelled `Field`s, `IconButton`, `EmptyState` and the `busy` button; V0.2.108 moves the evidence section onto `Field`, `Checkbox`, the `danger` button, `EmptyState` and the `busy` button (`test/workspacePage.ts` builds a workspace page for section tests); V0.2.107 moves the people section onto `Field`, `Badge`, `EmptyState` and the `busy` button; V0.2.106 moves the workspace settings (rename, AI providers, AI policy) onto `Field`, `Checkbox`, `EmptyState` and the `busy` button; V0.2.105 moves the organization page and the invitation form onto `Field`, `Badge`, `LoadingState` and the `busy` button; V0.2.104 moves the profile page and API tokens onto `Field`, `EmptyState`, `LoadingState` and the `busy` button; a dropdown in a `Field` fills it (`.rm-field .rm-dropdown-trigger`); V0.2.103 moves the setup wizard and the environment menu onto `Field`, `Switch`, `LoadingState`, `EmptyState` and the `busy` button; V0.2.102 moves the sign-in, registration, invitation, reset, verification and desktop connect pages onto `Field`, the `busy` button and `LoadingState`; V0.2.101 moves the knowledge map, the document viewer and the assistant's chat list onto the query cache (new `useErrorToast`, `useObjectUrl`, `useAssistantCommands`); V0.2.100 moves the repositories, repository page, file list and connectors list onto the query cache (`repositoryKeys`, `workspaceKeys.repositories` and `.connectors`); V0.2.99 moves the System pages onto the query cache (`systemKeys`, `useSystemData` on `useServerState`, with `refetchInterval` and `keepPrevious`); V0.2.98 splits `components/KnowledgeMapPanel.tsx` into the pipeline, coverage table, graph and link table in `web/map/`; V0.2.97 splits `components/ServerSetup.tsx` into a shared `StepFrame` and one component per step in `web/setup/`; V0.2.96 splits `components/RepositoriesPanel.tsx` into list, card, settings, link form, repository page and file browser in `web/repositories/`; V0.2.95 splits `components/SystemAdminPanel.tsx` into one file per page in `web/system/`; V0.2.94 adds `useFormState` (`lib/useFormState.ts`), used by Profile › Personal details; V0.2.93 adds `useAsyncAction` (`lib/useAsyncAction.ts`), used by the profile page and the task board; V0.2.92 replaces twelve local error helpers and eighteen inline checks with `apiMessage(error, fallback)` in `web/format.ts`; V0.2.91 moves the date, size and duration formatters of fifteen components into `web/format.ts` and adds `Time` (`components/ui/time.tsx`); V0.2.90 adds the `rm-option-list` style shared by the command palette, mention suggestions, folder picker and assistant chat list; V0.2.89 adds `CopyButton` (`components/ui/copy-button.tsx`) used by the secret dialog, commit hashes, file paths and webhook values; V0.2.88 adds `SearchField` (`components/ui/search-field.tsx`) for the list filters and the command palette; V0.2.87 uses `Combobox` for replacement evidence, a task's related evidence and the task checklist picker; V0.2.86 adds `Combobox` (`components/ui/combobox.tsx`, Radix Popover) and uses it to add evidence to a memory card; V0.2.85 adds `Table` and the `rm-table` styles (`components/ui/table.tsx`), replacing `rm-map-coverage` in the System, map, health and repository tables; V0.2.84 adds `PageHeader` (`components/ui/page-header.tsx`) used by every page; page titles are now 28 to 32 px (DESIGN.md); V0.2.83 adds `PanelHeading` (`components/ui/panel-heading.tsx`) used by all 59 panel headings; the `shared-panel-heading` class is gone; V0.2.82 adds `SegmentedControl` (`components/ui/segmented-control.tsx`, Radix Toggle Group) replacing the account switch, the activity filter, the evidence and map view switches and the workbook sheet tabs; V0.2.81 adds `Badge` (`components/ui/badge.tsx`) and removes the six tag and chip classes it replaces; V0.2.80 adds `EmptyState` (`components/ui/empty-state.tsx`) and uses it for tasks, memory cards and notifications; V0.2.79 adds `LoadingState` (`components/ui/loading-state.tsx`) and uses it on the System pages; V0.2.78 moves the last four native confirmations (ownership transfers, workspace and task deletion) to `useConfirm`, so the web client has no `window.confirm`; V0.2.77 adds `ConfirmDialog` and `useConfirm` (`ConfirmProvider` is mounted in `SharedWebApp`), first for deleting evidence, comments and memory cards; V0.2.76 adds `variant="danger"` to `Button`, used by destructive confirmation dialogs; V0.2.75 adds `Tooltip` (`components/ui/tooltip.tsx`, Radix Tooltip) that `IconButton` and the controls that had a `title` hint use; V0.2.74 adds `IconButton` (`components/ui/icon-button.tsx`) for icon-only buttons: the action menu trigger, the System refresh button, the organization member remove button and the evidence and map view switches; V0.2.73 adds `busy` to `Button` and a shared `Spinner`, used on the sign-in and Profile buttons; V0.2.72 makes `Button` a plain `type="button"` unless it says `submit`; every form names its one submit button; V0.2.71 adds `Switch` (`components/ui/switch.tsx`, Radix Switch) and uses it for the boolean rows of System › Settings; V0.2.70 adds `Checkbox` (`components/ui/checkbox.tsx`, Radix Checkbox) and uses it in the evidence type filter; V0.2.69 adds `Field` and `FieldRow` (`components/ui/field.tsx`, styles in `14-building-blocks.css`) and uses them in Profile › Personal details; V0.2.68 puts every icon of 12 to 18 px on `ICON_SIZE` (14, 16, 18) in `components/ui/icon.ts`; illustrations keep their size; V0.2.67 gives checkboxes, radio buttons and file pickers one base rule (16 px, accent colour, never stretched) and removes six local patches; V0.2.66 removes the page-specific sizes, borders, paddings and backgrounds of the sign-in, setup, member, memory, note and search fields, which are now the shared field; V0.2.65 leaves `.rm-input`, `.rm-textarea` and `.rm-dropdown-trigger` as the only styles of a field outside the local edition (the competing bare `input`, `textarea` and `select` rules sit behind `:where(.rm-local-edition)`); V0.2.64 fences the retired local edition's global field and search styles under `:where(.rm-local-edition)`, so the web client no longer inherits them; V0.2.63 makes every colour outside a `:root` block a token and removes the 164 token declarations that a later block overrides (the effective tokens are unchanged); V0.2.62 retires the `--workspace-*` palette (the retired local edition's second teal accent) for the shared `--color-*` tokens; V0.2.61 makes the neutral tokens of the light theme true greys (the cascade's winning block was blue-grey) and corrects the plan: the accent that shows is blue; V0.2.60 gives text fields, dropdowns and buttons one height, corner and border from the `--control-*` tokens (36 px, 40 px on touch screens); V0.2.59 sizes a dropdown to its content (160 px at least) unless a form stretches it; V0.2.58 keeps long dropdown lists inside the window (at most 320 px or the room left, scrolling, with arrows); V0.2.57 puts every `z-index` of the web client's stylesheets on one layer scale (`--layer-*` in `01-tokens-and-shared-web.css`), so dropdown lists and menus open above dialogs; V0.2.56 prepares the clean-machine install: the runbook [technical/clean-install.md](technical/clean-install.md) and a smoke test that checks mail, a remote repository and the limits of V0.2.52; the install itself is the maintainer's; V0.2.55 is the documentation pass: `scripts/check-docs.mjs` (routes, settings, versions, releases and links agree with the code), the API reference and counts brought up to date, the branch pages and `UPGRADING.md` (from 0.2.x) rewritten where they were stale; V0.2.54 adds the performance runs for remote sources (`repo_sync_at_scale` in `crates/api/src/repo_sync.rs`, `ten_thousand_issues_sync_and_stay_searchable` in `apps/server/src/tests/performance.rs`, [technical/performance.md](technical/performance.md)); the runs themselves are the maintainer's; V0.2.53 tests the upgrade from a 0.2.0 environment in CI (`an_environment_made_by_v0_2_0_upgrades_in_place_and_keeps_its_data` in `crates/storage/src/tests.rs`, `tests/fixtures/v0.2.0-seed.sql`, `migrations.lock`, `scripts/check-migrations.mjs`, the `upgrade` job); V0.2.52 is the feature freeze and the fourth security pass ([security review 2026-10-16](security/2026-10-16-security-review.md)): mail limits (`MailService::send_to`), small bodies on public routes, an expansion limit on imports, webhook delivery ids, capped connector answers; V0.2.51 retires the local desktop edition (a standing notice in `DesktopApp.tsx`, `SafeMarkdown` in `App.tsx`, removal planned for a 0.3.x release); V0.2.50 moves a local workspace to a server through the archive format (`write_workspace_archive` in `crates/api/src/archive.rs`, `src-tauri/src/handoff.rs`, `LocalMoveToServer.tsx`, the prepared archive in `WorkspaceImport.tsx`); V0.2.49 turns the desktop app into a client of a server (`src-tauri/src/connection.rs`, `DesktopApp.tsx`, `DesktopConnect.tsx`, `configureDesktopApi` in `sharedApi.ts`, the HTTP plugin and the credential store); V0.2.48 adds narrow-screen layouts (`styles/13-narrow-screens.css`, `useMediaQuery`, the rail folded behind a button in `SharedLayout`, the assistant as a sheet in `AssistantDock`); V0.2.47 makes the web client usable by keyboard and screen reader (`SharedLayout` landmarks and skip link, `RouteAnnouncer`, `pageTitle.ts`, contrast tokens, `scripts/check-accessibility.mjs`); V0.2.46 exports the audit trail (`GET /v1/system/audit/export`, `audit_export.rs`, `StorageEngine::list_system_events_page`); V0.2.45 ships container images (`Dockerfile` targets `server` and `proxy`, `docker-compose.yml`, `docker/Caddyfile`, `.env.example`, `scripts/check-container.mjs`); V0.2.44 reads documents in a child process (`crates/ingestion/src/reader.rs`, `--document-reader`, `LimitedAllocator`, `REPOMEMO_DOCUMENT_MEMORY_MB`, `REPOMEMO_DOCUMENT_READER`); V0.2.43 copies each backup to a second place and checks it (`REPOMEMO_BACKUP_COPY_DIR`, `backup_copy.rs`, `POST /v1/system/backups/copy`); V0.2.42 seals backups with AES-256-GCM (`REPOMEMO_BACKUP_KEY`, `backup_crypto.rs`, `BackupCipher`); V0.2.41 imports an archive into a new workspace (`POST /v1/workspaces/import`, `workspace_import.rs`, `StorageEngine::import_workspace_data`, `ArchiveReader`, `WorkspaceImport`, `REPOMEMO_MAX_IMPORT_MB`); V0.2.40 exports a workspace as one archive (`GET /v1/workspaces/{id}/export`, `workspace_export.rs`, the tar-in-gzip container `ArchiveEncoder` in `crates/api/src/archive.rs`, `StorageEngine::export_workspace_data`, `WorkspaceExportSettings`); V0.2.39 suggests mentions while a comment is typed (`GET /v1/workspaces/{id}/mention-suggestions`, `MentionTextarea`); V0.2.38 keeps earlier versions of an uploaded file and compares them (migration 0036, `artifact_versions`, `versions.rs`); V0.2.37 adds the review queue (`GET /v1/workspaces/{id}/review`, `review.rs`, `ReviewQueuePanel`); V0.2.36 reads C# and PHP with tree-sitter (`tree-sitter-c-sharp`, `tree-sitter-php`, `INDEXER_VERSION` 4); V0.2.35 reads Go and Java with tree-sitter (`tree-sitter-go`, `tree-sitter-java`, `INDEXER_VERSION` 3); V0.2.34 adds the keyboard command palette (`CommandPalette`, `paletteEntries`, `assistantBridge`); V0.2.33 adds one search across the caller's workspaces (`POST /v1/search`, `search_workspace_detailed`, the AI policy applied per workspace); V0.2.32 gives the assistant the earlier turns of a chat within a token budget (`AgentRequest.history`, `fit_history`, `ask_workspace_in_conversation`); V0.2.31 adds connector webhooks and pauses for a tracker's rate limit or a refused token (`Pause`, `webhooks.rs`); V0.2.30 links tracker items to the files, symbols and commits they name (migration 0035, `mentions.rs`); V0.2.29 connects GitLab, self-hosted included (`connectors/gitlab.rs`); V0.2.28 keeps GitHub pull requests as evidence with their reviews and commits (`render_pull`, `PullDetail`); V0.2.27 adds connectors, starting with GitHub issues (migration 0034, `connectors.rs`, [technical/connectors.md](technical/connectors.md)); V0.2.26 opens a cited repository passage at the commit it names (`GET /v1/artifacts/{id}/at/{commit}`); V0.2.25 shows `CODEOWNERS` owners as hints on repository files (`codeowners.rs`); V0.2.24 records who last changed each repository file (migration 0033, `GitRepo::last_changes`); V0.2.23 adds push webhooks for repositories (migration 0032, `webhooks.rs`); V0.2.22 caps remote clones by size and time (`TransferLimits`, settings `repo_clone_max_mb` and `repo_clone_timeout_minutes`); V0.2.21 links remote repositories over `ssh` with a deploy key and a pinned host key (`SshAuth`, `known_hosts_lines`); V0.2.20 links remote repositories over `https` (`crates/git/src/remote.rs`, `crates/api/src/remote_repo.rs`, a bare partial clone per link); V0.2.19 adds the groundwork for remote repositories (migration 0031, `RemoteGitPolicy`, the credential store); V0.2.18 makes open registration answer the same for every address (`register_without_revealing`); V0.2.17 adds anonymization (migration 0030, `StorageEngine::anonymize_user`); V0.2.16 adds account deactivation (migration 0029, [accounts.rs](../crates/storage/src/accounts.rs)); V0.2.15 adds the daily digest (migration 0028, `MailService::queue_digests`); V0.2.14 adds notification preferences (migration 0027); V0.2.13 adds email verification (migration 0026, [verification.rs](../apps/server/src/verification.rs)); V0.2.12 mails task assignments and mentions (`mail::mail_notification`); V0.2.11 adds "Forgot your password?" by mail; V0.2.10 mails invitations (`mail::mail_invitation`, answer field `mail`); V0.2.9 adds outgoing mail (migration 0025, `crates/mail`, the outbox worker in [mail.rs](../apps/server/src/mail.rs)); V0.2.8 makes the map and health incremental; V0.2.7 adds the console's workspace commands; V0.2.6 makes the manual re-index endpoints asynchronous; V0.2.5 splits the stylesheets; V0.2.4 adds the link-page tests; V0.2.2 splits the workspace page and V0.2.3 puts every page on the query cache; V0.2.0 is the code of V0.1.76 under a new number and V0.2.1 corrects the server checks; invitations, reset links and personal access tokens in V0.1.63, migration 0023; security bundle S1 in V0.1.64; the security second pass in V0.1.65; CI, one version source and performance timings in V0.1.66; safe defaults and identity, migration 0024, in V0.1.67; browser hardening in V0.1.68; host exposure in V0.1.69; web client foundation in V0.1.70; server foundation in V0.1.71; memory and search you can trust in V0.1.72; evidence, ownership and repositories 1b in V0.1.73; performance and robustness in V0.1.74; operations in V0.1.75, with the [production guide](technical/operations.md); the release candidate in V0.1.76: third security pass, upgrade test, generated [API reference](technical/api-reference.md)). The plan to V0.2.0 is in the [roadmap](ROADMAP.md#-road-to-v020). Aligned on 2026-10-13; sections marked *hardening* came with V0.1.51–V0.1.57. The focus is the **shared web client** (`apps/desktop/src/SharedWebApp.tsx`) and the **HTTP API** (`apps/server`). Desktop and Tauri paths are noted where they share code. Open security findings are in the [security review](security/2026-10-10-security-review.md), and the improvement backlog is in the [enhancement analysis](analysis/2026-10-13-enhancement-analysis.md).

## V0.15.51 — AI settings in one place.

- `/cairn/admin/settings/workspaces?workspace=<id>` is drawn by `web/cairn-admin/WorkspacesPanel.tsx`. The section is added by the client for owners and admins of a workspace (`administeredWorkspaces`); the server's permissions and `/v1/cairn-admin` are unchanged. `web/useMovedSection.ts` leads old `?section=` links.

## Addresses (V0.14.205)

`web/address.ts` translates between the address bar and the app's own paths (`/spaces/<uuid>/map`): `navigate` writes the public form, `currentPathname`/`currentSearch` read it back, so code never reads `window.location.pathname` to route. Base 58; organizations and workspaces are matched by suffix against the lists the person has (`setKnownPlaces`). Section keys become path segments, so no dot reaches the server's static file fallback.

## V0.14 — Search and indexing, the later releases

- **V0.14.122** `POST /v1/workspaces/{id}/search/counts` (`SearchCounts`): for each filter the other two apply and it does not; counted among the best 100 files of a keyword search.
- **V0.14.123** The workspace search takes `sort` (`relevance`, `date`, `name`) and reorders the results found; `date` reads `artifact_changed_dates`.
- **V0.14.124** Migration 0151 `search_log` (query, result count, person, day; pruned after 90 days) is written by searches sent with `remember`; `GET`/`DELETE /v1/workspaces/{id}/search/history` read and clear one's own.
- **V0.14.125** Migration 0152 `search_alerts`; the maintenance pass claims alerts a day old, searches by words with `modified_after` and notifies (`search_alert`).
- **V0.14.129** `CrossSearchResponse` gains `symbols`, `tasks`, `projects` and `chats` (10 each); tasks and projects are matched by all words in title or text.
- **V0.14.130** `similar` on the workspace search uses the broadening (any-word) search and drops `except_artifact_id`.
- **V0.14.132** `run_repo_sync` sorts the files awaiting an index by `first_read` and last change.
- **V0.14.133** A repository source is unique by workspace, address and `settings.branch` (`repo_branch_connected`).
- **V0.14.134** `GitRepo::releases` (`for-each-ref` merged into the synced commit) feeds a *Releases* section of the repository overview; fetches no longer pass `--no-tags`.
- **V0.14.136** `PullDetail.files` (`/pulls/{n}/files`, `/merge_requests/{iid}/diffs`) renders a *Changes* section of +/- lines.
- **V0.14.137** The connector runner loops while `more_to_fetch` and the last pass wrote items.
- **V0.14.138** `reconcile_numbered` lists every GitHub or GitLab issue number after a complete sync; `remove_unlisted` is shared with Jira.
- **V0.14.139** `KnowledgeMap.folders` and `.skips`; partly read is a non-empty `left_out` in the file's reading.
- **V0.14.140** `RepoSettings.force` (exact paths) passes `classify_repo_file`; the update route keeps it when left out.
- **V0.14.141** `index_exclusions` workspace setting, matched by the repository glob rules in `index_artifact_inner`; `GET/PUT /v1/workspaces/{id}/index-exclusions`.
- **V0.14.142** `CHANGED_FORMATS` in `repomemo-indexer`; `keep_current_readings` runs before stale files are listed.
- **V0.14.143** `search_health` groups `search_log` rows with no result; `GET /v1/workspaces/{id}/search/health`.
- **V0.14.145** `SearchHealth.weeks`, grouped by Monday from `search_log`.
- **V0.14.146** `resolve_search_feedback` adds a `search_checks` row for an evidence resolution.
- **V0.14.147** `GET /v1/artifacts/{id}/table-rows` pages the rows of `artifact_tables`; `TableGrid` in the web client.
- **V0.14.148** `?passage=` on the file page; `CitedPassage` reports the page from the passage heading to `DocumentViewer`.
- **V0.14.149** `CodeView` and `codeTokens`; `?line=` on the file page.
- **V0.14.150** `notebookView` draws the original file, read by `OriginalFile`.
- **V0.14.151** `lib/diagram.ts` parses to nodes and edges; `diagramView` draws SVG. No new dependency.
- **V0.14.154** `is_recording` accepts them; `MediaPlayer` reads the sidecar cues; `media-src blob:` added to the policy.
- **V0.14.155** `REPOMEMO_TRANSCRIBE` runs in `index_artifact_inner`; `transcript_passages` heads each passage `At h:mm:ss`.
- **V0.14.156** `archive_entries` and `archive_entry_preview` read the central directory; `GET /v1/artifacts/{id}/archive` and `/archive-entry`.
- **V0.14.157** `PreviewFailed`, used by the document, picture, recording and archive previews.
- **V0.14.158** `query_language::read_filters` fills `SearchWorkspaceRequest` from the query.
- **V0.14.159** `list_decisions` joins `MCP_TOOLS`; `tool_file_facts` adds the digest.
- **V0.14.160** `LOOK_AGAIN` is appended to thin `search_evidence` results.
- **V0.14.161** The step summary carries the typed search; `RunTrace` reads it back.
- **V0.14.162** `search_room` from `ModelTraits::context_tokens`, held on the evidence ledger.
- **V0.14.163** `query_table` runs `calculate` over `artifact_tables`.
- **V0.14.164** `compare_documents` pairs clauses in `agent/tools/compare.rs`.
- **V0.14.165** `ask-eval-v1.json` version 2; `answer_quality.rs` compares each group with its floor.
- **V0.14.166** `docs/SEARCH_AND_ASK.md` §2; `artifact_type` aliases in `query_language`.
- **V0.14.167** SW-25 to SW-29.
- **V0.14.168** `mindmap/technical/walkthrough-0.14.md`.

## Where the 0.12 line lives in the code

| What | Where |
|---|---|
| One way to the database, on SQLite and PostgreSQL | [db.rs](../crates/storage/src/db.rs), [ADR 0011](../docs/decisions), [porting](../docs/architecture/postgres-porting.md) |
| Files in a bucket | [bucket.rs](../crates/storage/src/bucket.rs) |
| Answers to repeated requests | [idempotency.rs](../apps/server/src/idempotency.rs), [its storage](../crates/storage/src/idempotency.rs) |
| Accounts for programs | [service_accounts.rs](../crates/storage/src/service_accounts.rs) |
| Routes that will go | [deprecations.rs](../apps/server/src/deprecations.rs) |
| Support bundle | [support.rs](../apps/server/src/system/support.rs) |
| One server for a data folder | [data_lock.rs](../apps/server/src/data_lock.rs) |
| Histograms and traces | [timings.rs](../crates/domain/src/timings.rs), [traces.rs](../apps/server/src/traces.rs) |
| What needs attention: the list, the disk forecast, the clock | [attention.rs](../apps/server/src/attention.rs), [disk_days.rs](../apps/server/src/disk_days.rs), [clock.rs](../apps/server/src/clock.rs) |
| What the server does by itself | [scheduled.rs](../apps/server/src/scheduled.rs) |

## V0.11.82 — Background AI counts under CAIRN.

- Migration `0116_agent_run_reservations.sql` (and `postgres/0116_agent_run_reservations.sql`), locked, V0.11.235 (audit SA-18): `agent_run_reservations` (id, user, workspace, `tokens`, `started_at`), a row from just before the model is called until the run is stored. `agent_reservations.rs` has `reserve_agent_run` (refuses a person's second unfinished run; drops rows older than 30 minutes), `release_agent_run` and `clear_agent_run_reservations` (run when the engine opens). `person_budget` and `organization_budget` add the reserved runs and tokens. The server's `run_reservation.rs` holds the guard: `finish` after the run is stored, and `Drop` (a dropped request) releases it and counts the reserved 4,000 tokens as `cairn_run_interrupted` in the workspace's AI usage. A second unfinished run answers 429 `run_in_progress`. A job the AI wrote is charged by length (4 characters a token) instead of zero, and the chat-summary call records its estimated tokens as `chat_summary`.
- Migration `0115_promoted_admins.sql` (`system_admin_promotions`: address, `first_seen_at`, `user_id`, `promoted_at`), locked, V0.11.121 (audit SA-2). `promote_system_admins` records each address in `REPOMEMO_SYSTEM_ADMIN_EMAILS` at the first start that sees it and promotes only an account that has a verified address and was made before that moment, once; the start log names an address that was left out. The table is server state (not in the archive), and anonymizing a person clears its `user_id`.
- Migration `0114_ai_usage_tokens.sql` (`ai_usage_daily.tokens`), locked. `organization_budget` adds those tokens; `organization_budget_allows` guards the embedding pass, query embeddings and image descriptions; `background_ai_usage` feeds `GET /v1/cairn/admin/usage`.

Checks: `cargo check` with tests and clippy pass (two unused imports in `agent.rs` were there before); `npm run typecheck` and the routes, types, migrations, version and docs checks pass. Tests were not run, the migration was not applied to a database and nothing was looked at in the app.

## V0.11.81 — Job switches hold outside a chat.

- `cairn_tools::ensure_job_on` guards `/ask`, `/ai-overview` and `POST /v1/repositories/{id}/summary`.

Checks: `cargo check` with tests, clippy and the version and docs checks pass. The new assertion compiles; tests were not run.

## V0.11.80 — AI limits are set with CAIRN.

- `CAIRN_BUDGET_KEYS` holds `ai_requests_per_hour` and `background_ai_per_day` too; `cairn_trace_days` moved to the `AI` group, which the System settings page leaves to CAIRN's.

Checks: `cargo check` with tests, `npm run typecheck`, and the routes, version and docs checks pass. Tests were not run and nothing was looked at in the app.

## V0.11.79 — Repository summaries are a CAIRN job.

- `AgentCapability::SummarizeRepository` (tool `propose_repository_summary`, in `crates/api/src/agent/repository.rs`) and `AgentProposalKind::SaveRepositorySummary`; `write_repo_summary` writes without keeping. `POST /v1/repositories/{id}/summary` stays for API clients.

Checks: `cargo check` with tests and clippy pass (two unused imports in `agent.rs` were there before); `npm run typecheck`, `types:generate`, the routes, version and docs checks pass. `templates:check` reports the three findings in `TemplateArt.tsx` it already did. Tests were not run and nothing was looked at in the app.

## V0.11.78 — Ask and the AI overview run as CAIRN chats.

- `web/askCairn.ts` queues the command and opens `/cairn`; `/ask` and `/ai-overview` stay for API clients (listed in `scripts/api-only-routes.json`). The page's *Save as memory* dialog is removed.

Checks: `npm run typecheck` and the routes, version and docs checks pass. Web tests were not run and nothing was looked at in the app.

## V0.11.77 — The AI and CAIRN panel uses its width.

- `.rm-ai-form` is a responsive grid inside the AI panel; `.rm-model-table` replaces the dense table's 64px last column.

Checks: `npm run typecheck` and the version and docs checks pass; `styles:check` reports what it did before. Nothing was looked at in the app.

## V0.11.76 — The Danger zone is a list of rows.

- `.shared-danger-list` and `.shared-danger-row` lay the actions of `DangerZone` out; their behaviour is unchanged.

Checks: `npm run typecheck` and the version and docs checks pass. Nothing was looked at in the app.

## V0.11.75 — People & Activity is pinned beside Settings.

- `WorkspaceTopbar` pins `PINNED_SECTIONS`; `useOverflowTabs` leaves room for every pinned tab.

Checks: `npm run typecheck` and the version and docs checks pass. The web tests were updated and not run.

## V0.11.74 — A workspace can be emptied and kept.

- `StorageEngine::empty_workspace` deletes the content tables of one workspace in one transaction and drops its vector index; stored contents go with the next blob collection.

Checks: `cargo check --tests` and clippy for the server and storage crates, `npm run typecheck`, the route and docs checks pass, and the deletes were run against the migrated schema with no data. No test was run and nothing was tried in the app.

## V0.11.73 — A workspace can be archived and restored.

- `archived_at` in the workspace's settings (no migration). `require_workspace_read` refuses a writing request (`AuthenticatedSubject::writes`) in an archived workspace; owner checks skip it. The due queries of background work leave archived workspaces out.

Checks: `cargo check --tests` and clippy for the server and storage crates, `npm run typecheck`, the route and docs checks pass; clippy still reports the two unused imports in `crates/api`. No test was run and nothing was tried in the app.

## V0.11.72 — Critical workspace actions are confirmed by typing the workspace's name.

- `TypeToConfirmDialog` and `DangerZone`; the confirmation is the web client's, the delete and transfer routes are unchanged.

Checks: `npm run typecheck` and `npm run version:check` pass. The web test added was not run; `styles:check` fails as it did at V0.11.68.

## V0.11.71 — The owner's actions are a Danger zone panel.

- `SettingsSection` draws the owner's actions as a `.shared-settings-panel.shared-danger-zone`; routes and permissions are unchanged.

Checks: `npm run typecheck` and `npm run version:check` pass. No web test was run; `styles:check` fails as it did at V0.11.68.

## V0.11.70 — A workspace's AI settings are one panel.

- `AiSettingsGroup` wraps `WorkspaceCairnPanel`, `AiPolicySettings` and `AiUsagePanel`; `.shared-ai-settings` draws their headings as part titles, so the components shared with other pages are unchanged.

Checks: `npm run typecheck` and `npm run version:check` pass. The web test added was not run; `styles:check` fails as it did at V0.11.68.

## V0.11.69 — Settings is pinned to the right of the workspace tabs.

- `WorkspaceTopbar` takes `settings` out of the arranged tabs and draws it as a pinned button (`data-tab-pinned`); `useOverflowTabs` leaves it its room.

Checks: `npm run typecheck` and `npm run version:check` pass. The web tests were updated and not run; `styles:check` fails as it did at V0.11.68.

## V0.11.68 — The 0.11 release candidate is recorded, with what stands between it and sign-off.

- Record: `mindmap/technical/release-candidate-0.11.68.md`. Not approved: CI never ran, tests were not run, four static checks and clippy fail, Rust was not compiled after the V0.11.67 formatting.

Checks: The static scripts and `npm run typecheck`. No compile, test or build.

## V0.11.67 — The polish line has an evidence record and the guide says what the line did not do.

- Evidence: `mindmap/technical/release-evidence-0.11.67.md`. CI is expected to be red: clippy (two unused imports that predate the line), the templates, desktop, styles and accessibility checks. `cargo fmt --all` is formatting only.

Checks: `cargo fmt --all --check`, `npm run typecheck`, the static scripts. Not compiled after formatting: the disk was full. No test run.

## V0.11.66 — The 0.11 security review is recorded and its two findings are fixed.

- `agent.rs` `readable_workspace_ids` (membership not lapsed, narrowed by `token_reaches`) is used by `list_my_chats` and `inbox_summary`. Review: `mindmap/security/2026-12-05-0.11-security-review.md` (PR-1, PR-2 fixed; PR-3, PR-4 open, Info). The plan asks for fixes as rows before this one; they are in this release instead, so that no later row is renumbered.

Checks: `cargo check -p repomemo-server --tests`, `rustfmt`, `npm run typecheck`. No test was run and none was added for the inbox filter.

## V0.11.65 — Browser journeys are written to run in CI against the server image.

- `e2e/` (its own package and lockfile, `@playwright/test` 1.65.2), `docker-compose.e2e.yml` (the scripted provider on the stack's network, image pinned), job `browser-journeys` in `ci.yml` with `continue-on-error`. The configuration refuses to run without `CI`. The row stays open until the job has passed: the journeys were written from the source and never run, so selectors and setup may be wrong; make the job blocking once it is green.

Checks: `node --check` on the scripts and `npm run container:check`. Never run: the journeys, the job, the compose override.

## V0.11.64 — Stylesheets are named for what they style, and rules nothing uses are gone.

- `styles/`: `01-tokens-and-shared-web`, `02-controls-and-app-shell`, `03-base-and-layout` (the former 02 to 09), `04-forms-answers-and-invitations`, `05-controls-dialogs-and-assistant`, `06-map-health-repositories-and-system`, `13-narrow-screens`, `14-building-blocks`. `unnamedClasses` in `check-styles.mjs` counts a class named whole or built from a prefix an expression completes. `styles-baseline.json` keeps its older entries under the new names; `styles:check` still fails on violations that were already there and are not in the baseline, and they were not added to it.

Checks: `npm run typecheck` passes. Not run: any test or build; not opened in a browser.

## V0.11.63 — The three largest hand-written modules are split.

- `system/{settings,overview,users,log_views}.rs` (re-exported by `system.rs`, which keeps the guards, the audit helper, jobs and maintenance; `log_views` rather than `logs`, which the crate already has). `agent/run/{catalog,budgets,mcp,tests}.rs`; the run's ledger already had `agent/ledger.rs`. `crates/storage/src/{engine,rows,helpers,embeddings}.rs`. Moved items were made visible to their siblings; nothing was rewritten. Several other modules are still above 1,200 lines (the domain crate, `crates/api/src/lib.rs` and others); they are not part of this row.

Checks: `npm run typecheck` passes. Not run: any test or build; not opened in a browser.

## V0.11.62 — The server's routes are declared by area.

- `routes/mod.rs::by_area` merges the eight `Router`s; `lib.rs::routes` adds the request timeout, the event streams and workspace import below it, and the layers. A new route goes in the module of its area. `check-routes.mjs` (`serverRouteSource`), `list-routes.mjs` and `check-container.mjs` read `lib.rs` and `routes/`.

Checks: `npm run typecheck` passes. Not run: any test or build; not opened in a browser.

## V0.11.61 — The web client's data types build on the ones generated from the server.

- `types.ts` has no hand-written copy of a generated shape: each of the 30 is `Refine<Generated.X, …>`, naming only what the client narrows (unions), makes optional, adds (`folder_id`, `repository_id`, `model_id`, `api_key`) or what holds another refined type. A field added or removed on the server now reaches the client without an edit here.

Checks: `npm run typecheck` passes. Not run: any test or build; not opened in a browser.

## V0.11.60 — The command palette and the settings panels read through the query cache.

- `useServerState` passes the app's `queryClient` itself, so a component works without a provider. `lib/useDebounced.ts` settles the palette's text before it keys a search. `test/setup.ts` clears the cache after each test and turns retries off. Left in effects: the app shell's three start-up reads (platform, setup, health), which run once per load and would be emptied when the cache is cleared at sign-out, and the workspace page's indexing poll, which already writes into the cache.

Checks: `npm run typecheck` passes. Not run: any test or build; not opened in a browser.

## V0.11.59 — The getting-started checklist offers a sample workspace to try, deletable in one step.

- `lib/sampleWorkspace.ts` builds it from existing routes only; the label is the `Sample: ` name prefix, so a renamed sample is an ordinary workspace. `components/SampleWorkspace.tsx` (`TrySampleWorkspaceButton`, `SampleWorkspaceNotice`), `openCreatedWorkspace` in `lib/newWorkspaceBridge.ts`. Test: `test/sampleWorkspace.test.ts`.

Checks: `npm run typecheck` passes. Not run: any test or build; not opened in a browser.

## V0.11.58 — CAIRN's steps and finished answer are announced once to screen readers.

- `lib/announce.ts` (`announce`, `spokenText`), `components/Announcer.tsx` mounted by `PageAnnouncer`; the thread in `AssistantPanel` is a labelled group. Test: `test/announce.test.tsx`.

Checks: `npm run typecheck` passes. Not run: any test or build; not opened in a browser.

## V0.11.57 — A keyboard shortcuts sheet opens with ? or from the account menu.

- `lib/shortcuts.ts` (`SHORTCUTS`, `opensPalette`, `sendsMessage`, `opensHelp`), `components/ShortcutSheet.tsx`; `CommandPalette`, `AssistantPanel`, `UserMenu` use them. Test: `test/shortcuts.test.tsx`.

Checks: `npm run typecheck` passes. Not run: any test or build; not opened in a browser.

## V0.11.56 — The theme can follow the operating system.

- `lib/theme.ts` (one store: `setThemeChoice`, `useThemeChoice`, `useResolvedTheme`, `matchMedia` change); `SharedLayout` and `UserMenu` use it. Test: `test/theme.test.ts`.

Checks: `npm run typecheck` passes. Not run: any test or build; not opened in a browser.

## V0.11.55 — A CAIRN answer can be copied with its sources or exported as Markdown.

- `components/AnswerActions.tsx`; `lib/answerExport.ts` gains a `link` argument and `answerCopyText`. Test: `test/answerCopy.test.ts`.

Checks: `npm run typecheck` passes. Not run: any test or build; not opened in a browser.

## V0.11.54 — CAIRN's thread follows new content only while you are at the bottom, with Jump to latest otherwise.

- `components/useFollowThread.ts` (`useFollowThread`, `jumpLabel`, `NEAR_END_PX`) replaces the unconditional `scrollIntoView` in `AssistantPanel`; only an upward scroll leaves the end. Test: `test/followThread.test.tsx`.

Checks: `npm run typecheck` passes. Not run: any test or build; not opened in a browser.

## V0.11.53 — Files can be dropped on the Evidence tab, a folder or CAIRN's message box to upload them.

- `components/useFileDrop.tsx` (`useFileDrop`, `DropHint`); `EvidenceSection` splits `uploadAll` and `acceptedUploads` out of the form submit and wraps folders in `FolderDrop`; `AssistantPanel` composer calls `uploadFiles`. Styles `.rm-drop-zone`, `.rm-drop-hint`. Test: `test/fileDrop.test.tsx`.

Checks: `npm run typecheck` passes. Not run: any test or build; not opened in a browser.

## V0.11.52 — Meaning search's in-memory vectors can be held in half precision, off by default.

- `crates/storage/src/vectors.rs`: `Rows::{Full,Half}`, `to_half`, `from_half` (no new dependency); `StorageConfig::vector_half_precision`; `REPOMEMO_VECTOR_PRECISION` in `config.rs`. Test on a fixed spread of vectors, not the evaluation set.

Checks: `cargo check` for the server, storage and console passes; the new test was written and not run.

## V0.11.51 — Resting on a link, tab or file fetches the page's first read ahead of the click.

- `lib/prefetch.ts`: `firstQuery` (route to the page's own query key and call), `watchIntent` (delegated pointer and focus listeners over `[data-prefetch]` and app links), `web/PrefetchOnIntent.tsx`; `data-prefetch` on the workspace rail, the workspace tabs and Evidence files. Test: `test/prefetch.test.ts`.

Checks: `npm run typecheck` passes. Not run: any test or build; not opened in a browser.

## V0.11.50 — Quick changes show at once and roll back with a message if refused.

- `lib/useOptimisticAction.ts` (`runOptimistic`: cancel in-flight reads, apply, send, roll back and toast). Used in `TasksSection` (`showTask` patches every cached task page), `NotificationsMenu`, `Notifications`, `ArtifactDetail` (lifecycle), `ReviewQueuePanel`, `AssistantPanel` (rename). Test: `test/optimisticAction.test.ts`.

Checks: `npm run typecheck` passes. Not run: any test or build; not opened in a browser.

## V0.11.49 — The web app's files are cached with ETags and served precompressed.

- `web_files.rs`: `WebFiles::load` (at `Host::start`; `file_for` keeps links outside the folder out), `Held`, per-encoding ETags from the SHA-256, `Vary: Accept-Encoding`. `vite.config.ts` `precompressPlugin`; `docker/Caddyfile.web` `precompressed br gzip`. `sha2` added to the server. Test in `web_files.rs`.

Checks: `cargo check -p repomemo-server --tests` and the typecheck pass; the new test was written and not run; no build was made.

## V0.11.48 — CI builds the web client and holds its first load to a recorded budget.

- `scripts/check-bundle.mjs` (`firstLoadFiles` follows static imports from the entries, `judge`), `scripts/bundle-budget.json` (`null` until recorded), `vite.config.ts` `build.manifest`, CI `web` job. Test: `scripts/check-bundle.test.mjs`.

Checks: `node --test scripts/check-bundle.test.mjs` and the typecheck pass; no build was made.

## V0.11.47 — The signed-in pages and CAIRN are loaded when first opened, not with the first load.

- `web/lazy.tsx`: the signed-in pages, `CairnRail` and `SharedRouteNotFound` go through `lazily` (pages with the page placeholder, each in its error boundary); `SharedWebApp.tsx` imports them from there. No size was measured.

Checks: `npm run typecheck` passes. Not run: any test or build; not opened in a browser.

## V0.11.46 — A browser's tabs share one set of event streams through a leader tab.

- `lib/streamShare.ts`: `StreamShare` (claim, announce and ask over `BroadcastChannel`; the lowest id wins; two unanswered asks start an election, so slowed timers of a hidden leader do not), `streamShareFor` (keyed by the token's `sub`). `lib/liveEvents.ts`: `runStream` is the reconnect loop, used by the leader or directly. Test: `test/streamShare.test.ts`.

Checks: `npm run typecheck` passes. Not run: any test or build; not opened in a browser.

## V0.11.45 — Notifications and finished CAIRN runs are pushed on a per-account event stream.

- `crates/storage`: `AccountChange` and `AccountObserver`, emitted by `create_shared_notification` and by `record_agent_run` for an ended run. `apps/server`: `WorkspaceEventBus::{subscribe_account, publish_account}` (one channel per account, pruned with the others), `BusAccountObserver`, `streams::account_events` and its access watcher. Web: `web/AccountEvents.tsx`, `lib/accountStream.ts` (`staleKeys`, `useAccountStreamOpen`). Tests: a bus test in `events.rs`, `test/accountStream.test.ts`.

Checks: `cargo check -p repomemo-server --tests` and the typecheck pass; the new tests were written and not run.

## V0.11.44 — CAIRN's chats are listed from one paged request across the person's workspaces.

- Storage `list_agent_conversations_across` (the person's chats in a JSON list of workspace ids); `agent::list_my_chats` behind `GET /v1/cairn/chats` computes the readable workspaces as the workspace list does and applies a personal token's limit. Client: `listSharedCairnChats` follows `next_offset` (at most 20 pages of 200); `useCairnChats` is one query that is invalidated when a per-workspace chat cache is written. `cairnPage.test.tsx` mocks the new call.

Checks: `cargo check -p repomemo-server` and `npm run typecheck` pass. Not run: any test or build.

## V0.11.43 — When a run has read a file, recording a correction waits for the person's confirmation.

- `AgentProposalKind::RecordCorrection` (domain, client types regenerated); `EvidenceLedger::has_files` sets `Gathered::read_files`; the `record_correction` tool then pushes `record_correction_card` instead of setting the correction. `agent_proposals::apply` records it (`add_agent_correction`, not tied to a turn) and `changes_only_oneself` lets a reader confirm it. No new test; the existing correction test was not run.

Checks: `cargo check -p repomemo-server --tests`, `npm run typecheck` and the type generator's check pass. Not run: any test or build.

## V0.11.42 — Each event routine runs at most twelve times a day, and its chat says so when it stops.

- Migration `0113_event_routine_cap.sql` (`event_runs_day`, `event_runs`, `event_capped_day`), locked. `run_due_events` checks `agent_routine_event_runs` against `EVENT_RUNS_PER_DAY` (12), counts each run, and when capped appends one turn (`repomemo_api::notice_reply`, new) and notifies; `event_checked_at` is not moved, so the files are looked at together the next day. No Rust test was added for the cap.

Checks: `cargo check -p repomemo-server --tests` and `node scripts/check-migrations.mjs` pass. Not run: any test or build; the migration was not applied to a database.

## V0.11.41 — Replies written with personal memory are marked, and sharing a chat says how many it holds.

- `apps/server/src/agent.rs`: a reply the model generated while personal memory was in the prompt gets `PERSONAL_MEMORY_NOTE` in its `warnings` (stored with the turn). Client: `repliesWithPersonalMemory` counts them before sharing, and `useOptionalConfirm` (new, in `confirm-dialog.tsx`) asks. Test: `test/personalMemoryShare.test.ts`. No Rust test for the mark.

Checks: `cargo check -p repomemo-server` and `npm run typecheck` pass. Not run: any test or build.

## V0.11.40 — CAIRN's upkeep lists unanswered questions as a count and shared words, never what a person typed.

- `crates/api/src/agent/upkeep.rs`: `shared_words` (the `significant_words`, alphabetically) replaces the question in `title`, `detail` and `evidence`; the fingerprint is `unanswered:{sha256(question)}`. Migration `0112` deletes the old `unanswered_question` findings (locked).

Checks: `cargo check -p repomemo-api --tests` and `node scripts/check-migrations.mjs` pass. Not run: any test or build; the migration was not applied to a database.

## V0.11.39 — Isolation headers on the API and the web files.

- `security.rs`: `isolation_headers(path)` and `PERMISSIONS_POLICY`, added by the `security_headers` middleware with `entry().or_insert` so a handler's own header stands; `web_files.rs` inserts the same three. `same-site`, not `same-origin`, so a web app on another port still works; `/v1/shared-files/` is `cross-origin`. Test in `security.rs`. A reverse proxy that sets these itself should be checked for duplicates.

Checks: `cargo check -p repomemo-server --tests` passes; the changed files are `rustfmt`-clean. Not run: any test or build; the headers were not observed from a running server.

## V0.11.38 — The audit trail is chained by hash, can be checked from the console and System > Audit, and the export carries the hashes.

- Migration `0111_audit_chain.sql` (`seq`, `prev_hash`, `hash`, `actor_sealed`, unique index on `seq`), locked. `crates/storage/src/audit_chain.rs`: `event_hash` (SHA-256 over length-prefixed parts), `seal_audit_events` (in a transaction, by `rowid`), `verify_audit_chain` (`changed` or `missing_before`; a cleared actor of a deleted account is not a change). `record_system_event` seals after inserting; other writers' rows are sealed at the next record, export or verify. Server: `audit_export::verify_audit`, the console command `audit verify`; the export header and JSON gain the hashes. Audit events are not in workspace archives; backups carry the columns. Tests: a storage tamper test, the hash unit test, `auditChain.test.ts`.

Checks: `cargo check -p repomemo-server -p repomemo-storage --tests`, `npm run typecheck` and `node scripts/check-migrations.mjs` pass. Not run: any test or build; the migration was not applied to a database.

## V0.11.37 — A person can list their signed-in sessions in Profile and end one.

- **Linux server packages (V0.15.24).** `deploy/direct/package-linux.sh` makes a `.deb` and an `.rpm` from the server archive: its files in `/opt/repomemo-<version>`, then the archive's own `install.sh` and `uninstall.sh` as the package's scripts. The program stays out of `/usr/bin`, where the desktop app would take it for the personal edition's server. The archives are built on Ubuntu 22.04, for its older C library.
- **Windows server installer (V0.11.261).** `deploy/windows-msi/` (WiX 5), built by `server-archives.yml` from the Windows archive: files in `Program Files\RepoMemo\server`, then `configure.ps1` (ProgramData access list, `repomemo.env` made once with secrets and a setup code, service, firewall rule). Major upgrades with one `UpgradeCode`; data survives removal.
- **Personal installer (V0.11.259).** The `personal` job of `desktop-windows.yml` makes the per-person installer, a portable zip (a `portable` file beside the program keeps data, backups and logs in that folder; `computer` there notes whose it last was, so another computer signs in with its own secret) and `SHA256SUMS`. The uninstaller asks *Also remove my data?*, starting on No (`windows/hooks.nsh`). CI installs, opens and removes the installer, opens the portable copy, and tries the server of each with `scripts/try-personal.mjs` (V0.15.22).
- **Personal edition on Linux (V0.15.21).** The `personal` job of `desktop-linux.yml` packs the server into the AppImage, `.deb` and `.rpm` (`externalBin`, `tauri.personal.conf.json`), with the tray's library named as a dependency. The package is `repo-memo`, as the app without a server, so one replaces the other. Data is in `~/.local/share/RepoMemo`; the device secret needs a keyring. Where the tray's library is missing the app opens without a tray.
- **Move to a team server (V0.11.258).** In a local workspace's Danger zone. The shell signs in to the team server (same address rules and private CA as the window), streams the export to a file, runs the team server's import dry run, then the import, from that file; the local workspace is then archived with a note naming where it went (`move_workspace.rs`, `MoveWorkspace.tsx`).
- **Tray and capture (V0.11.257).** The personal edition has a tray icon (Open, Capture…, Quit); closing the window hides it while the work is local (`tray.rs`). Capture… raises the window and opens a box that saves a note into the chosen workspace's `Inbox` folder (`LocalCapture.tsx`).
- **Personal backups (V0.11.256).** Daily, 14 kept, sealed with a key in the credential store that the shell passes as `REPOMEMO_BACKUP_KEY`; the folder is `backups` beside the data or one the person chose (`local.json`). **Backups and restore…** in the user menu stops the server, runs `repomemo-server restore-backup` (old data kept as `data.before-<time>`) and gives the restored database this computer's secret (`local_backups.rs`, `LocalBackups.tsx`).
- **Local models (V0.11.255).** The shell's `probe_local_models` asks Ollama (11434), LM Studio (1234) and llama.cpp (8080) on loopback, 500 ms each. CAIRN administration › Setup offers one text and one embedding model per server (`LocalModelsOffer`, `proposeModels`). The personal profile allows those hosts by name.
- **Signed in by the device (V0.11.254).** The shell makes a 64-character secret, keeps it in the credential store (`com.repomemo.desktop.local`), leaves it in the bootstrap file on the first start, and calls `/v1/local/session` at every start (`local_sign_in`), storing the session the page then resumes. Optional lock: Profile › App lock, `password_lock` (migration 0120).
- **Device sign-in (V0.11.253).** `POST /v1/local/session {device_secret}`, mounted under the personal profile only: refuses a foreign `Origin`, 10 tries a minute, answers a normal session. Migration 0119 `local_device_secrets` holds the SHA-256; the bootstrap file writes it, and a later bootstrap file replaces it.
- **First-run choice (V0.11.252).** In a build with the sidecar, `DesktopConnect` offers *On this computer* (default) or a team server; `server.json` keeps `{"local": true}` or the address, and the local session is stored under `this-computer`. A configuration file that names a server hides the choice. `DesktopServerNote` shows *Switch to…*.
- **The app runs its own server (V0.11.251).** `local_server.rs` in the desktop crate starts the sidecar beside the app on a free loopback port under `%LOCALAPPDATA%/RepoMemo` (data in `data/`, output in `logs/server.log`, rotated), waits up to 30 s for `/health`, restarts it once, kills it on `RunEvent::Exit` and holds it in a Windows job object. Commands: `local_server_status`, `start_local_server`, `open_local_logs`.
- **Server inside the app (V0.11.250).** `tauri.personal.conf.json` adds `bundle.externalBin: binaries/repomemo-server`, merged only by the `personal` job of `desktop-windows.yml`, which builds the server first. The other desktop builds are unchanged. The window gets no permission to start processes.
- **Personal profile (V0.11.249).** `apps/server/src/personal.rs`: `REPOMEMO_PROFILE=personal` (or `--profile`, `--bind`, `--data`) binds 127.0.0.1 only, closes registration and mail, skips setup, keeps its session key in `secrets/` beside the data folder, roots environments at the data folder's parent, and makes the owner (`owner@repomemo.local`, system administrator) from a bootstrap file it then deletes.
- **Fair indexing queue (V0.11.247).** The queue in `indexing.rs` holds one list per workspace and takes them in turn, under one global concurrency, so a large upload in one workspace does not delay another's file.
- **Links (V0.11.288).** `repomemo_indexer::extract_links` reads Markdown, wiki and app links from written text at indexing into `artifact_links` (migration 0125); they are matched to files when read, so order of upload does not matter. Backlinks show as *Linked from*. The `broken_link` Health check (V0.11.289) reports a document whose links match no file or only retired ones.
- **Glossary for CAIRN and MCP (V0.11.303).** `glossary_block` (60 approved terms with a definition, newest change first, 4000 characters, said to be no evidence) is added after the brief in `run.rs`; `matching_terms` adds a `Glossary:` section to `tool_recall_memory` (MCP). Search expansion is not built.
- **Glossary in Memory (V0.11.302).** `SegmentedControl` Cards/Glossary in `MemorySection`; `web/workspace/GlossaryView.tsx` (`groupGlossary`); `SafeMarkdown` takes `terms`: `termPattern` (one expression of names and synonyms, longest first, whole words, memoised on the list) and the rehype step `defineTerms` (first use per paragraph; not in code, links or headings) with a `Tooltip`; used by the memory card and the note preview via `useGlossaryTerms`.
- **Glossary terms (V0.11.301).** Migration 0129 `glossary_terms` (unique on `workspace_id, lower(term)`; `proposed_by`/`approved_by` set null on user removal and cleared by anonymization); `storage/glossary.rs` (`clean_term`, create/update/approve/delete, `propose_glossary_terms`, `list_glossary(approved_only)`); `api/glossary.rs` (`suggest_glossary`: brief vocabulary lines and card titles of two to four words with no verb); routes GET/POST `/v1/workspaces/{w}/glossary`, POST `.../glossary/suggest`, PATCH/DELETE `.../glossary/{id}`, POST `.../{id}/approve`; archives carry approved terms in `ArchiveWork.glossary`.
- **CAIRN knows decisions (V0.11.300).** Atom `list_decisions` (`tool_list_decisions` over `RepoMemoCore::decisions` with `EdgeReader::Agent`, accepted first); one sentence of guidance in `loop_system`; `Origin.decision` adds ` · decision <status>` to a passage’s provenance line (`decision_statuses`); the stale memory citation finding says “cites a decision that was replaced” when the retired file is a replaced decision (no new detector).
- **Writing a decision (V0.11.299).** `web/workspace/WriteDecision.tsx` (`decisionDocument` puts `type: decision`, `status: proposed` and the date in the front matter; the headings of `DECISION_TEMPLATE` only), the `decisions` folder is found or made, the record is set by `PUT /v1/artifacts/{a}/decision` so it shows at once; `web/ArtifactDecision.tsx` (status row, Accept and Reject).
- **Decisions tab (V0.11.298).** Section `decisions` (after `memory`; 14 sections in `WORKSPACE_SECTIONS` of the templates crate and `web/constants.ts`); `web/workspace/DecisionsSection.tsx` (`groupDecisions` folds the replaced decisions); the four built-in templates are at version 2 (Software engineering and Product and decisions show the tab, Operations and Knowledge base put it under More).
- **Decision records (V0.11.297).** `ingestion::read_decision` (front matter, ADR `Status:`/`Date:`/`Deciders:` lines, a Status heading), stored in `artifacts.metadata_json.decision` (`origin` front_matter, adr or person; a person’s record is not overwritten by indexing; files of kind decision only); `storage/decisions.rs` (`decision_rows`, `decision_citations` from `knowledge_edges`); `api/decisions.rs` `arrange` (current first, replaced after them) and `RepoMemoCore::decisions(reader)`; routes GET `/v1/workspaces/{w}/decisions`, GET/PUT `/v1/artifacts/{a}/decision` (superseded names its successor and uses `supersede_artifact`).
- **Typed links (V0.11.296).** `crates/storage/src/typed_links.rs`: `TYPED_RELATIONS`, `add_typed_link`/`remove_typed_link` (rows of `links`, which `knowledge_edges` already reads), `supersede_artifact`/`restore_superseded` (the lifecycle, not a link), `file_named`, `replace_front_matter_links` (`created_by = front_matter`); `ingestion::front_matter_fields`; the index reads `supersedes:`/`amends:`; routes POST/DELETE `/v1/workspaces/{w}/typed-links`; INDEXER_VERSION 15.
- **Brief drift (V0.11.295).** The brief status carries `drift` (`brief_drift_counts`: files created and retired since approval against the files now; `drifted` from 20 %, a constant) for signers; the Overview shows `CairnBriefDriftNotice`.
- **Agent tools (V0.11.294).** CAIRN gets `related` (an atom over `connections` with `EdgeReader::Agent`); `MCP_TOOLS` grows to `related`, `recall_memory` (`cards_for`, hybrid) and `find_symbol` (closed folders filtered).
- **Connections (V0.11.293).** `GET /v1/workspaces/{w}/connections?kind=&id=` names the other end of each relation from `edges_for`; the map gains `links` and `supersedes` edges (also template `relations_first` ids), read from `file_edges`.
- **One model for relations (V0.11.292).** The SQL view `knowledge_edges` (migration 0128) reads `links`, `artifact_mentions`, `artifact_links`, task and project references, supersedes and folders as (source, target, relation, origin); `edges_for(workspace, kind, id, EdgeReader)` returns a thing's relations, and an `Agent` reader never sees one that touches a closed folder. Similarity by meaning stays computed in `meaning.rs`.
- **Cards by meaning (V0.11.291).** `memory_card_embeddings` (migration 0127) is filled by `embed_missing_cards` after each embedding pass and when a card is written; `team_memory` fuses `memory_card_ids_by_words` (FTS, any word) with `memory_card_ids_by_meaning` (cosine) and loads only the best eight (`memory_cards_by_ids`).
- **File labels (V0.11.290).** `artifact_labels` (migration 0126) puts the task labels on files: `GET, PUT /v1/artifacts/{a}/labels`, a `label_id` filter on search and the evidence query, a `label` boost in template ranking, and `file_labels` in the archive's work section.
- **Memory in search (V0.11.287).** Migration 0124 adds `memory_cards_fts` (title, body, cited titles), kept by triggers on `memory_cards` and `links`; `search_memory_cards` ranks by it, which the Memory tab, the palette, cross-workspace search and CAIRN all use. Retrieval shows the matches above the passages.
- **Names (V0.11.286).** Migration 0123 keeps titles, paths and symbol names in `search_names` with a trigram index, filled by triggers. A query of up to three words adds them to the rank fusion as a third list, and `GET /v1/workspaces/{w}/search/suggestion` offers the closest name when a search is empty.
- **Search context (V0.11.284).** Migration 0122 adds `chunks.context` (title, path and folder words, kind) and rebuilds `chunks_fts` with it (`remove_diacritics 2`, `bm25` weights 1 text, 2 heading, 1.2 context). `refresh_search_context` writes it after indexing, a rename, a move or a change of kind. Each passage adds the words of its camel-case names, kept in `chunks.metadata_json.identifiers` (V0.11.285).
- **Document facts (V0.11.283).** `repomemo_ingestion::document_facts` reads title, author and dates (in the reader process for binary files); they are kept in `artifacts.metadata_json.document` and searched with `author`, `document_after` and `document_before`.
- **Kinds from rules (V0.11.282).** `repomemo_ingestion::kind_from_rules` runs when a file is indexed; migration 0121 adds `kind_rule` and `kind_set_by` to `artifacts`, and a person's choice (`PUT /v1/artifacts/{a}/kind`) is never overridden, by a rule or by a repository sync.
- **Jobs that retry (V0.11.246).** `indexing.rs` retries only passing failures (`is_passing`: provider 408/429/5xx, network, timeout, full disk, busy database) after 30 s, 2 min, 10 min; others are recorded at once. Migration 0118 adds `attempts`, `next_attempt_at` and `artifact_id` to `indexing_jobs`. `POST /v1/system/jobs/{id}/retry` (system administrator) runs a failed indexing job again: its one file, or the whole workspace.
- **Deployment hardening (V0.11.245).** The server entrypoint empties the capability bounding set (`setpriv --bounding-set=-all`, SETPCAP in compose; warns and carries on without it). The web image believes `X-Forwarded-*` only from `REPOMEMO_WEB_TRUSTED_PROXIES` (compose: the edge and the host). `.env.example` names a version, kept by `set-version.mjs`. Each preview conversion gets its own LibreOffice profile inside its work folder; the server warns at start when previews run without a wrapper. The desktop app sets `freezePrototype`.
- **Server edge (V0.11.244).** `serve.rs` takes `ConnectionLimits` (header read time, an idle limit on each connection, HTTP/2 pings, a cap on connections). `is_forbidden_address` also refuses NAT64, 6to4, IPv4-compatible and site-local IPv6. A connector follows a next page only inside its API's own origin and path (`inside_api`). An MCP tool fault answers a generic sentence with the request id. Sharing a task view (and changing a shared one) needs write access. A recurring task whose creator left records its activity with no actor.
- **Session hardening (V0.11.243).** A rotated refresh token presented again (outside the 30-second grace) revokes every refresh token **and** bumps `users.session_version`, so access tokens already issued stop at once (once per copied token). `web_session` refuses a `/v1/auth/refresh` that carries two refresh cookies (401, cookies cleared). Avatars are served `private, no-store`; the client's `forgetSession` drops the picture cache and the renewed-token map, and a renewal that finishes after a sign-out is thrown away and ended.
- Storage: `list_refresh_sessions` (live refresh tokens by `rowid`; `current` compares the cookie's token hash) and `end_refresh_session` (revoked with reason `ended`; the owner check is in the `WHERE`). `consume_refresh_token` refuses an `ended` token **without** the reuse response that revokes every session. Server: `auth::list_sessions`, `auth::end_session`; the routes sit under `/v1/auth` so the cookie is sent (`web_session::cookie_token` is `pub(crate)`). Client: `components/SessionsPanel.tsx`. No migration: client and first sign-in are not recorded. Tests: a storage test that another account cannot end a session and that the others keep working; `sessionsPanel.test.ts`.

Checks: `cargo check -p repomemo-server -p repomemo-storage --tests` and `npm run typecheck` pass. Not run: any test or build; not tried against a running server.

## V0.11.36 — Console history and CAIRN's memory are kept per account and removed at sign-out.

- `lib/accountStorage.ts`: `keepForAccount` (called when the session loads, sweeping the old unkeyed keys), `forgetAccount` (called by `forgetSession`), `readAccount`/`writeAccount` under `repomemo.account.{userId}.`. Used by `SystemConsole`, `AssistantPanel` (last chat) and `web/cairn.ts` (workspace). Tests: `accountStorage.test.ts`; three existing tests set an account.

Checks: `npm run typecheck` passes. Not run: any test or build; not opened in a browser.

## V0.11.35 — The web client keeps the access token in memory and renews it from the cookie on reload.

- `lib/api/core.ts`: `currentAccessToken` and `holdAccessToken` replace the `sessionStorage` key (`SHARED_SESSION_STORAGE_KEY` is retired; the old entry is removed at module load). `sessionEndedElsewhere` compares the held token with the sign-in marker. `SharedWebApp` and `lib/api/profile.ts` use the held token. `session.test.ts` and `desktopSession.test.ts` follow; `memoryToken.test.ts` is new.

Checks: `npm run typecheck` passes. Not run: any test or build; not opened in a browser.

## V0.11.34 — Passwords made of a common word, the product's name or one's own name are refused.

- `apps/server/src/auth.rs`: `BASE_WORDS` (the password with trailing non-letters stripped must not be one), a `repomemo` substring rule, and `validate_password_names` (parts of the display name of 4+ characters), called at registration and password change. The D4 list is not compiled in. Test: `password_rules` in `auth.rs`.

Checks: `cargo check -p repomemo-server --tests` passes; `auth.rs` is `rustfmt`-formatted. Not run: any test or build.

## V0.11.33 — Two-step sign-in can be required of administrators or everyone, with seven days to set it up.

- `apps/server/src/two_step.rs`: `covers`, `deadline` (the later of the setting's `updated_at` and the account's `created_at`, plus 7 days), `open_while_enforced` (`/v1/auth/*`, `/v1/profile`, `/v1/profile/mfa*`, `/health`), `requirement_for`, `enforce`, called from `access_control::authenticate` for session tokens only (not personal tokens). Run-time setting `two_step_requirement` (`ServerConfig` default `nobody`, no environment variable). `storage::two_step_state`. `mfa::status` adds `required` and `deadline`; `mfa::disable` answers 403 `mfa_required_by_server` for a covered account. Saving the setting again restarts the seven days.
- Client: `components/TwoStepEnrolment.tsx` (the only screen after the deadline; `SharedWebApp` keeps the session when loading answers `mfa_enrolment_required`), `TwoStepReminder` (a toast per sign-in), `TwoStepPanel` hides *Turn off* when required, `System › Users` marks accounts without it. Tests: three Rust unit tests in `two_step.rs`, `test/twoStepRequired.test.ts`. No integration test drives the server past a deadline.

Checks: `cargo check -p repomemo-server --tests` and `npm run typecheck` pass; `two_step.rs` is `rustfmt`-clean. Not run: any test or build; nothing was tried against a running server.

## V0.11.32 — Webhook and chat sends connect only to the addresses that were checked, with their clients reused.

- `apps/server/src/outbound.rs`: `check_resolved` returns the host and the checked addresses (`allowed_addresses` refuses an empty list or any forbidden address); `PinnedClients` caches a `reqwest::Client` per (user agent, host, addresses) with `resolve_to_addrs`, no redirects and `no_proxy`, at most 64; `OutboundService::pinned_client` is used by webhook deliveries and by `chat::post`. The comment that admitted the rebinding window is replaced. Tests: a refused list, and a client pinned for `pinned.invalid` that reaches a local listener.

Checks: `cargo check -p repomemo-server --tests` passes; `outbound.rs` and `chat.rs` are `rustfmt`-clean. Not run: any test or build.

## V0.11.31 — The routine form offers daily and monthly schedules as well as weekly.

- `components/RoutinesPanel.tsx`: `routineSchedule` and `isTimed` build the schedule for daily, weekly and monthly (only that kind's fields; an event routine keeps a placeholder the server ignores). No server change. Test: `test/routineSchedules.test.ts`.

Checks: `npm run typecheck` passes. Not run: any test or build; not opened in a browser.

## V0.11.30 — A Wrong answer button under CAIRN's replies records a correction, and Review with CAIRN starts from the review queue.

- `components/AssistantPanel.tsx`: `WrongAnswer` under a reply of a question or an agent run sends `wrongAnswerMessage(text)` through the ordinary chat send, which the correction tool of V0.9.53 handles; `Reply` takes `onWrong`. `components/ReviewQueuePanel.tsx`: *Review with CAIRN* remembers the workspace, hands `reviewRequest(title)` to the assistant bridge (kept until the panel mounts) and opens a new chat. No server change. Whether the model records the correction depends on its tool use; nothing was tried against a model. Test: `test/cairnCorrections.test.ts`.

Checks: `npm run typecheck` passes. Not run: any test or build; not opened in a browser.

## V0.11.29 — The CAIRN inbox is pinned at the top of the chats with its pending count, and the owner is notified of a new proposal.

- Server: `pending_inbox_by_chat` (`crates/storage/src/agent_shares.rs`, the pending proposals of the person's `origin = 'inbox'` chats by chat) and `agent_proposals::inbox_summary` behind `GET /v1/cairn/inbox` (the person's own chats only). `mcp.rs::propose` creates an in-app notification of type `cairn_proposal` after storing a proposal (the client already maps `cairn_*` to the CAIRN kind). Client: `getCairnInbox`, `CairnInboxPin` and `inboxPinLabel` in `web/CairnPage.tsx`, polled every 30 s until the account stream of V0.11.45. Test: `test/cairnInbox.test.ts`; no Rust test was added for the route.
- The notice is not a choosable kind: it is always in the app, never by mail.

Checks: `cargo check -p repomemo-server` and `npm run typecheck` pass; the changed Rust files are `rustfmt`-clean. Not run: any test or build; not opened in a browser.

## V0.11.28 — A verified file can be published with a preview of the public page, and publications listed, republished and withdrawn.

- `lib/api/integrations.ts`: `previewSharedPublication` (`POST …/publication-preview`), `publishSharedArtifact` and `republishSharedPublication` (both send the preview's `review_token`), `listSharedPublications`, `getSharedPublicPreview`, `withdrawSharedPublication`. `web/settings/PublicationsPanel.tsx`: `PublishDialog` (the review step; a refusal makes a new preview), `PublicationsPanel` (Settings, administrators), `PublishFileButton` (on `ArtifactDetail`), `publicationWords`. All publication routes leave `scripts/api-only-routes.json`. Test: `test/publications.test.ts`.

Checks: `npm run typecheck` passes. Not run: any test or build; not opened in a browser.

## V0.11.27 — A workspace's AI use is shown and its daily limit can be set, and applies at once.

- `lib/api/integrations.ts`: `AiUsage`, `getSharedAiUsage` (`GET …/ai-usage?days=30`, the server clamps to 1 to 90), `setSharedAiLimit` (`PUT …/ai-limit`, `daily_calls` a number, 0 or null). `web/settings/AiUsagePanel.tsx` (`totalsByKind`, `limitWords`, `parseLimit`) for administrators. Both routes leave `scripts/api-only-routes.json`. Test: `test/aiUsage.test.ts`.

Checks: `npm run typecheck` passes. Not run: any test or build; not opened in a browser.

## V0.11.26 — A chosen or dropped folder and an unzipped Confluence export can be imported, with the preview first.

- `lib/api/integrations.ts`: `importSharedDirectory`, `importSharedConfluence` (`dry_run`, `skip_invalid`, `acknowledge_restrictions`), `ImportReportView`, `ImportFileInput`. `web/settings/ImportPanel.tsx`: choice through `webkitdirectory` or a drop (`filesOfDrop` walks the entries), `relativeImportPath` (drops the folder's own name), `importLimitProblem` (500 files, 25 MB), `importSummary`; text files are sent as `text`, png, jpg, gif, webp and pdf as `base64`; *Import* is enabled only after a preview, and for Confluence only with the acknowledgement. The two import routes leave `scripts/api-only-routes.json`. Test: `test/importPanel.test.ts`.

Checks: `npm run typecheck` passes. Not run: any test or build; not opened in a browser.

## V0.11.25 — Administrators add, test and remove Slack destinations and choose the digests in Settings.

- `lib/api/integrations.ts`: `ChatDestination`, `ChatDestinations` and the list, create, update, delete, test and digest calls. `web/settings/ChatDestinationsPanel.tsx` (`digestLabel`, `lastSendWords`) in `SettingsSection` for administrators; the address field is a password input and is never read back. The four chat routes leave `scripts/api-only-routes.json`. Test: `test/chatDestinations.test.ts`.

Checks: `npm run typecheck` passes. Not run: any test or build; not opened in a browser.

## V0.11.24 — Local follow-ups on imported issues and pull requests can be made and listed beside the tracker's own state.

- `lib/api/integrations.ts`: `ItemFollowUps`, `RemoteItemInfo`, `getSharedItemFollowUps` (`GET /v1/artifacts/{id}/follow-ups`, an error for a file that is not a tracker item) and `createSharedFollowUp` (`POST …/follow-up`, `allow_another`). `web/TrackerFollowUps.tsx` (`trackerStateWords`) on `ArtifactDetail`; it renders nothing when the read fails. The two follow-up routes leave `scripts/api-only-routes.json`. Test: `test/trackerFollowUps.test.ts`.

Checks: `npm run typecheck` passes. Not run: any test or build; not opened in a browser.

## V0.11.23 — Administrators manage outbound webhooks in Settings: endpoints, a test delivery, the deliveries list and a secret shown once.

- `lib/api/integrations.ts` (re-exported by `sharedApi.ts`): `OutboundEndpoint`, `OutboundDelivery` and the list, create, update, delete, rotate-secret, deliveries and test calls. `web/settings/OutboundWebhooksPanel.tsx` (`deliveryWords`, `eventLabel`) in `SettingsSection` for administrators, with the existing `SecretDialog` for the secret that is shown once. The five outbound routes leave `scripts/api-only-routes.json`. Test: `test/outboundWebhooks.test.ts`.

Checks: `npm run typecheck` passes. Not run: any test or build; not opened in a browser.

## V0.11.22 — Tasks can be imported from a CSV with column mapping and a preview, and the list exported.

- `lib/api/tasks.ts`: `exportSharedTasksCsv` (`GET …/tasks/export.csv` with the list's filters, saved through `saveBlob`), `importSharedTasksCsv` (`POST …/tasks/import`, `dry_run`, `skip_invalid`), `CsvImportReportView`, `CSV_TASK_FIELDS`. `web/TaskCsv.tsx`: `csvHeaders` (RFC 4180 header cells, byte order mark, quoted cells), `mappingToSend`, `reportSummary`; Import is enabled after a preview of the same choices, with the valid rows only when the switch is on. The two CSV routes leave `scripts/api-only-routes.json`. Test: `test/taskCsv.test.ts`.

Checks: `npm run typecheck` passes. Not run: any test or build; not opened in a browser.

## V0.11.21 — Recurring tasks can be created, paused, resumed and stopped from a schedule.

- `lib/api/tasks.ts`: `RecurringTaskView`, `RecurringScheduleView`, list, create and `actOnSharedRecurringTask` (`POST …/pause|resume|stop`). `web/RecurringTasks.tsx` (`scheduleWords`, `buildSchedule` with only the fields of its kind, `recurringStatusWords`) as a section of the Tasks tab with a create dialog. Editing a schedule is not offered (`PUT` and `GET /v1/recurring-tasks/{id}` stay API-only). The list, create, pause, resume and stop routes leave `scripts/api-only-routes.json`. Test: `test/recurringTasks.test.ts`.

Checks: `npm run typecheck` passes. Not run: any test or build; not opened in a browser.

## V0.11.20 — Project updates are written from the server's draft, with the author's own health and reason, listed, and retracted on record.

- `lib/api/projects.ts`: `ProjectUpdate`, `ProjectUpdateDraft`, `ProjectSnapshot`, and the draft, list (`?include=retracted`), publish and retract calls. `web/ProjectUpdates.tsx` (`healthLabel`, `snapshotLine`): a dialog that starts from the draft (counts, open blockers ticked, previous update) and requires a chosen health, a summary and a reason; a retract button for the author or an administrator. Publishing refreshes the project (its health follows the newest update that was not retracted). `GET /v1/project-updates/{id}` stays API-only (the page reads updates from the list). Update routes leave `scripts/api-only-routes.json`. Test: `test/projectUpdates.test.ts`.

Checks: `npm run typecheck` passes. Not run: any test or build; not opened in a browser.

## V0.11.19 — A project's milestones are shown and managed, with done, remaining and overdue counts in words.

- `lib/api/projects.ts`: `Milestone`, `MilestoneInput` and list, create, update, delete, complete and reopen calls. `web/ProjectMilestones.tsx` (`milestoneCounts`, `milestoneState`, a dialog for create and edit, a confirmation for delete) on the project page; a save also invalidates the task keys so counts follow. Putting tasks into a milestone from the task page or the bulk bar is not offered yet. Milestone routes leave `scripts/api-only-routes.json`. Test: `test/projectMilestones.test.ts`.

Checks: `npm run typecheck` passes. Not run: any test or build; not opened in a browser.

## V0.11.18 — A project's brief cites decisions and evidence, and each card and file lists the projects that cite it.

- `lib/api/projects.ts`: `ProjectBrief`, `ProjectReference`, `getSharedProjectBrief`, `addSharedProjectReference`, `removeSharedProjectReference`, `listSharedProjectsCiting` (`GET …/projects/citing`). `web/ProjectBrief.tsx`: `ProjectBrief` (a picker of cards and files not yet cited, a note, remove; reuses the task references' option value helpers) and `CitingProjects`, the backlink panel on `MemoryCardDetail` and `ArtifactDetail`. `SharedProjectPage` takes `onOpenArtifact` and `onOpenMemoryCard`. The brief, reference and citing routes leave `scripts/api-only-routes.json`. Test: `test/projectBrief.test.ts`.

Checks: `npm run typecheck` passes. Not run: any test or build; not opened in a browser.

## V0.11.17 — A Projects tab and a project page: create, owner, goal, target date, archive with Undo and restore.

- `WorkspaceSection` and `WORKSPACE_SECTIONS` (`web/constants.ts`) gain `projects` after `tasks`, and so does `WORKSPACE_SECTIONS` in `crates/templates/src/sections.rs` (13 entries; the Rust test that compares the two lists and the one that lists the usual order are updated). `docs/TEMPLATES.md` says 13.
- `lib/api/projects.ts` (`Project`, `projectBody`, list, get, create, update, archive, restore; re-exported by `sharedApi.ts`), `web/workspace/ProjectsSection.tsx` (the tab, `projectStatusLabel`, `projectProgress`, `ProjectLink`), `web/ProjectPage.tsx` (route `project`, `/spaces/{id}/projects/{project}`, `projectPath`; archive offers an Undo through the toast action of V0.11.5). The project routes `GET/POST …/projects`, `GET/PUT /v1/projects/{id}`, archive and restore leave `scripts/api-only-routes.json`. Test: `test/projects.test.ts`.
- The brief, milestones and updates on the page are V0.11.18 to V0.11.20.

Checks: `npm run typecheck` and `cargo check -p repomemo-templates --tests` pass. Not run: any test or build; not opened in a browser.

## V0.11.16 — Several tasks can be changed at once, with a preview and the failed ones kept selected.

- `web/TaskBulkBar.tsx`: `buildBulkChanges` (only what was chosen; an empty string unassigns or clears the milestone), `bulkSharedTasks` (`POST …/tasks/bulk` with each task's `expected_versions`; `dry_run` is the preview), `remainingSelection` (the refused ids stay selected), `resultSummary`. Apply is enabled only after a preview of the same choices. `TasksSection` keeps `selectedTaskIds` and a tick box on each card for editors; members load for anyone who can write.
- Choosing a milestone needs the milestone list (V0.11.19), so only *Take out of their milestone* is offered. The bulk route leaves `scripts/api-only-routes.json`. Test: `test/taskBulk.test.ts`.

Checks: `npm run typecheck` passes. Not run: any test or build; not opened in a browser.

## V0.11.15 — The Tasks tab has a Board: one column per state, moved by mouse or keyboard, with a refused move put back and explained.

- `web/TaskBoard.tsx`: `getSharedTaskBoard` (`GET …/task-board`, the list's filters plus `column_limit`) in a query keyed under the tasks, `moveSharedTask` (`POST /v1/tasks/{id}/move` with `expected_version`). `moveCard` is the pure optimistic update (the card in exactly one column, counts following, the old board untouched); on a refusal the cached board is restored and `moveRefusal` words the reason (`409` another change, `403` rights). Focus returns to the card's `data-task-move` control after each move.
- `TasksSection` gains the *Show tasks as* menu (`layout=board` in the address) and passes the same `taskFilters` to the list and the board. Board routes leave `scripts/api-only-routes.json`. Test: `test/taskBoard.test.ts`.

Checks: `npm run typecheck` passes. Not run: any test or build; not opened in a browser.

## V0.11.14 — Administrators can name workflow states, and removing an occupied state asks where its tasks go.

- `web/WorkflowStates.tsx`: `useWorkflow` (`GET …/workflow`), `WorkflowStates` (create, `PUT /v1/workflow-states/{id}`, delete with `?move_to=` through `moveTargets`) for administrators on the Tasks tab. `lib/api/tasks.ts`: `WorkflowStateView` and the four calls; `stateField` sends `state_id` on a task save.
- `TaskPage` has `stateId` in its form and a *State* menu of all states; a named state with the same category is not shown as a conflict of its own. Reordering is not offered (no route). Workflow routes leave `scripts/api-only-routes.json`. Test: `test/workflowStates.test.ts`.

Checks: `npm run typecheck` passes. Not run: any test or build; not opened in a browser.

## V0.11.13 — Labels: create, rename, colour, merge, apply and filter from the Tasks tab and the task page.

- `lib/api/tasks.ts`: `TaskLabel`, `listSharedTaskLabels`, `createSharedTaskLabel`, `updateSharedTaskLabel`, `deleteSharedTaskLabel`, `mergeSharedTaskLabels`, `setSharedTaskLabels`, `LABEL_COLOR_NAMES`; `TaskListFilters.label` (`?label=` on the task list, kept in the address with the other filters).
- `web/TaskLabels.tsx`: `TaskLabelManager` (a *Labels* section on the Tasks tab: anyone who can edit creates and edits; an administrator merges, with a confirmation that says every task keeps a label, and deletes), `TaskLabelPicker` on the task page (tick and *Save labels*), `LabelChip` (name always shown, colours from the server's contrast-checked pairs) and `useTaskLabels`. The Tasks toolbar gains *Any label*.
- Label routes leave `scripts/api-only-routes.json`. Test: `test/taskLabels.test.ts`.

Checks: `npm run typecheck` and `node scripts/check-routes.mjs` pass. Not run: any test or build; not opened in a browser.

## V0.11.12 — A task's page shows sub-tasks and blockers, and refuses a loop in words.

- `web/TaskRelations.tsx` on the task page: the server's `explanation` of why the task is blocked, the parent (with *Make it a task of its own*), the children with `childSummary`, *Add sub-task* (a create with `parentTaskId`), blockers and blocked tasks with *Remove*, and a task picker (`listSharedTaskPage` by title words) for *It blocks this task*, *This task blocks it* and *Make this a sub-task of it*. A loop, a task of another workspace or a nesting past the limit is refused by the server with its reason, shown as the error toast.
- `lib/api/tasks.ts`: `parentField` sends `parent_task_id` only when set (`""` takes the task out; left out changes nothing), `addSharedTaskDependency`, `removeSharedTaskDependency`, and `dependencies` on `TaskDetailView`. The Tasks tab's cards also say how many sub-tasks are open.
- Dependency routes leave `scripts/api-only-routes.json`; the children route stays there as API-only (the page reads children from the task detail).
- Tests: `test/taskRelations.test.ts`.

Checks: `npm run typecheck` and `node scripts/check-routes.mjs` pass. Not run: any test or build; not opened in a browser.

## V0.11.11 — A task cites several files and cards from its page, and each of them lists the tasks that cite it.

- New route `GET /v1/workspaces/{id}/tasks/citing?kind=evidence|memory_card&target_id=` (`task_references::list_tasks_citing`, storage `tasks_citing`, which `tasks_following` now calls): the tasks of the workspace that cite a file or a card, newest first, readable by anyone who can read the workspace; another kind is `400`. It is the smallest addition the screen needed, since references could only be read from the task. Test: `tests/task_references.rs`.
- `web/TaskReferences.tsx`: *Evidence and decisions* on the task page (list, a picker of files and cards that skips what is already cited, *Cite*, remove; an unavailable target is said so) and `CitingTasks`, the *Tasks that cite this file/card* panel on the file and memory card pages, each task a link to its page.
- Tests: `test/taskReferences.test.ts`.

Checks: `cargo check -p repomemo-server --tests`, `npm run typecheck` and `node scripts/check-routes.mjs` pass; the new Rust test file is `rustfmt`-clean. Not run: any test or build; not opened in a browser.

## V0.11.10 — A task's page has its discussion: comments with mentions, edit and delete, and Watch.

- `web/TaskDiscussion.tsx` on the task page: comments read from `GET /v1/tasks/{id}/comments`, added with `POST` (the server notifies each `@` mention once), edited with `PUT /v1/task-comments/{id}` (the author only) and deleted with `DELETE` (the author, or an owner or administrator; the button is shown only to those). It reuses the evidence discussion's markup and `MentionTextarea`. A viewer reads the comments and sees no form.
- *Watch* / *Unwatch* use `GET` and `PUT /v1/tasks/{id}/watch` (`watching`, `muted`, `default`): *Watch* follows the task, *Unwatch* mutes it (the optional notices stop; an assignment or a mention still reaches the person), *Mute* and *Back to default* are offered where they apply, and `watchSummary` says what the mode means. Keys `workspaceKeys.taskComments` and `taskWatch`; a change also refreshes the task detail (its comment count).
- The comments, comment and watch routes leave `scripts/api-only-routes.json`. The test of V0.11.9 is retyped (`TaskConflictBody["attempted"]`), which its first commit missed.
- Tests: `test/taskDiscussion.test.tsx`.

Checks: `npm run typecheck` and `node scripts/check-routes.mjs` pass. Not run: any test or build; not opened in a browser.

## V0.11.9 — A task has a page at its key, and a refused save shows both versions side by side.

- Route `task` (`/spaces/{workspace}/tasks/{key}`, `taskPath`) in `web/router.ts`, `pageTitle`/`pageKey`, and `SharedWebApp.tsx`. `web/TaskPage.tsx` (`SharedTaskPage`, in `SharedRecordLayout`) reads `GET /v1/workspaces/{id}/tasks/{ref}` (`getSharedTaskDetail`; the key, number or id, so a link built from the key survives a rename; a deleted task answers 410 and an unknown one 404, both shown in words).
- Edits are safe: the form remembers the task it was filled from (`base`) and the save sends its `version` as `expected_version` (`CollaborationTaskInput.expectedVersion`). A change from elsewhere replaces the form only while it is `isUntouched`. `SharedApiError` now keeps the whole error `body`; `taskConflictOf` reads a `409` (`current`, `attempted`).
- The conflict panel lists only the fields where the attempt differs from the task now (`conflictingFields`) with *Apply my change again* (the attempt sent again with `current.version`), *Keep the current task* and *Copy my change* (`attemptText`, every typed field).
- The Tasks tab's card titles link to the page; `/v1/workspaces/{id}/tasks/{ref}` leaves `scripts/api-only-routes.json`. Discussion, references, sub-tasks and blockers on the page are V0.11.10 to V0.11.12.
- Tests: `test/taskPage.test.ts`.

Checks: `npm run typecheck` and `node scripts/check-routes.mjs` pass. Not run: any test or build; not opened in a browser.

## V0.11.8 — Saved task views: pick, save, share, rename, replace and delete from the Tasks tab.

- `lib/api/tasks.ts`: `listSharedTaskViews`, `createSharedTaskView`, `updateSharedTaskView` (`PUT /v1/task-views/{id}`), `setSharedTaskViewSharing`, `deleteSharedTaskView`, `EMPTY_TASK_QUERY`; `TaskListFilters.view` passes `?view=`. `useTaskViews` (key `workspaceKeys.taskViews`). `TaskQuery` and `TaskView` are re-exported from `types.ts`.
- `web/workspace/taskViews.ts` (pure): `currentTaskQuery` is the active view's filters with each control that is set replacing its value (the rule the server applies to `?view=` plus other parameters); `describeTaskQuery` words a view; `orderTaskViews` lists the person's own, then the shared ones.
- `TaskViewsBar.tsx`: the *Task view* menu, *Save as view* (a name and *Share with the workspace*), and for a view the person owns *Rename*, *Share* or *Stop sharing*, *Use these filters* and *Delete* (confirmed). A shared view of someone else's shows who shared it and that it shows only what the reader's rights allow; only the owner can change it, and the server refuses anyone else.
- `TasksSection.tsx` keeps the view in the address (`view=`) with the filters of V0.11.7; picking a view resets the controls so the view's own filters apply, and a control set afterwards narrows it. The task-views routes leave `scripts/api-only-routes.json`.
- Tests: `test/taskViews.test.ts`.

Checks: `npm run typecheck` and `node scripts/check-routes.mjs` pass. Not run: any test or build; not opened in a browser.

## V0.11.7 — The Tasks tab reads one page at a time from the task-list route, with its filters in the address.

- `lib/api/tasks.ts`: `listSharedTaskPage` (`GET /v1/workspaces/{id}/task-list`), `TaskListFilters`, `TaskPageResult` and `taskListParams` (only what is set, then `limit` and `offset`). `web/workspace/data.ts`: `useTaskPage`, keyed `["workspace", id, "tasks", "page", filters, pageIndex]` with `keepPrevious`, so each page is cached on its own and `workspaceInvalidation.tasks` (a live event or a save) refreshes the ones on screen.
- `TasksSection.tsx`: 24 tasks a page (`DEFAULT_PAGE_SIZE`); filters for status, priority and assignee (everyone, me, nobody, a member), a sort (priority, due, updated, number) and a title search sent 300 ms after typing stops. They are read from the address at first mount and written back with `replaceState` (`q`, `status`, `priority`, `assignee`, `sort`, `page`), like the search page. The four columns are replaced by a list of cards that also show the key, the state, the project, the labels and what blocks the task; the board comes back from its own route in V0.11.15.
- Creating, changing and deleting a task invalidate the task keys instead of editing a cached list. `scripts/api-only-routes.json` loses the task-list route.
- Tests: `test/taskList.test.ts`.

Checks: `npm run typecheck` passes; `node scripts/check-routes.mjs` passes. Not run: any test or build; not opened in a browser.

## V0.11.6 — Every request has an id on its response and on its log lines, and a server-error toast offers to copy it.

- `request_id.rs`: a middleware outside the trace layer gives each request an id (twelve hex characters), sets `X-Request-Id` on the request and the response, and runs the rest of the request inside a `tokio::task_local` `CURRENT`. An id sent by the caller is kept only from a trusted proxy (`ProxyTrust::trusts`, now `pub(crate)`) and only when it is 1 to 64 letters, digits, `-`, `_` or `.`; otherwise it is replaced. A `5xx` is logged once (`warn`, status, method and the loggable path) so it always has a line.
- `logs.rs`: `record_of` appends `request_id=<id>` to the fields of any event made while a request is served, so the in-memory buffer, the daily files and the console JSON carry it and System › Logs finds it with the text filter. `security::redacted_span` names the id on the request span as well. The header is in the CORS `expose_headers`.
- Client: `SharedApiError.requestId` is read from `X-Request-Id` in `request()`; `apiMessage` ends the message of a 5xx with `Reference <id>.` (`withReference`), and `showToast` gives an error that ends that way a *Copy reference* action (`referenceIn`).
- Tests: three unit tests in `request_id.rs`; `test/requestReference.test.tsx`.

Checks: `cargo check -p repomemo-server` and `npm run typecheck` pass; `request_id.rs` is `rustfmt`-clean. Not run: any test or build; not opened in a browser.

## V0.11.5 — A toast can carry one action, and Undo uses it after a trash, a move, a snooze and a dismissed proposal.

- `showToast(kind, message, action?)` (`components/ui/toast.tsx`) takes `{ label, run }` and returns the toast's id. An action toast stays 8 s (`TOAST_ACTION_MS`), is never merged with an identical one, closes before `run` is called and announces `<label> is available` to screen readers; `clearToasts()` closes them all. Styles: `.rm-toast-with-action`, `.rm-toast-action`.
- `lib/undo.ts`: `restoreLastTrashed` lists the workspace's trash and restores the newest item of that kind and title through `POST …/trash/{id}/restore` (a delete answers with nothing, so the list is how the item is found); `undoTrash` is the toast action that does it, refreshes the ledger, memory and metrics keys and says the item is back; `undoFailure` words a failed Undo.
- Used in `ArtifactDetail` and `MemoryCardDetail` (delete), `EvidenceSection` (delete a file; move a file or a folder back to where it was) and `ReviewQueuePanel` (snooze: `DELETE …/review/snoozes`).
- CAIRN's proposals have no server-side undo, so `AssistantPanel.deferDismissal` hides the proposal or change set at once and sends the dismissal when the toast's time is up (or when the panel unmounts); Undo cancels it. `Reply` takes `hiding`.
- Tests: `test/toastAction.test.tsx`.

Checks: `npm run typecheck` passes. Not run: any test (the new ones included) or build; not opened in a browser.

## V0.11.4 — A page that throws shows a panel in the shell; the sidebar and top bar keep working.

- `components/ErrorBoundary.tsx`: a class boundary with three scopes. `page` draws its panel into the shell's page area through `ShellContent` (so the rail and the bar stay), `panel` draws in place of one panel, `app` replaces the app. `resetKey` (the page key) clears it when the person goes to another page; *Try again* remounts the children with a new key.
- Where it sits: around `renderPage()` in `SharedWebApp.tsx`, around the whole app in `App.tsx`, around each lazily loaded page and panel in `web/lazy.tsx`, and around CAIRN's `AssistantPanel` in `web/CairnPage.tsx`.
- `isMissingChunk` reads the words browsers use for a lazy file that is gone after an update (`Failed to fetch dynamically imported module`, `Importing a module script failed`, `ChunkLoadError`); the panel then offers *Reload* in place of *Try again*. *Copy details* is a `CopyButton` holding the message, the page, `CLIENT_VERSION` and the time, nothing from the account.
- Styles: `.rm-crash`, `.rm-crash-actions` in `14-building-blocks.css`. Test: `test/errorBoundary.test.tsx`.

Checks: `npm run typecheck` passes. Not run: any test (the new one included) or build; not opened in a browser.

## V0.11.3 — Every server route is called by a screen or listed with a reason; CI fails on a new uncovered route.

- `scripts/check-routes.mjs` (`npm run routes:check`, a CI step next to *Documentation matches the code*) reads the paths `routes()` declares in `apps/server/src/lib.rs` and the paths the client builds (quoted and template literals that start with `/v1`, `/health`, `/public`, optionally after `${API_URL}`; `${...}` is read as `{}`, a ternary of two string literals as both paths, a query suffix is dropped). The method is not part of the match.
- `scripts/api-only-routes.json` lists what no screen calls, each with a reason: 14 meant to have none (the probe, the public site, the identity callbacks, MCP, the provider webhooks, metrics, the mail outbox, ability versions, model evaluation, one shared-chat read) and 67 `owed: V0.11.N`, the release that adds the screen. A screen row removes its entries; an entry the client calls now, one the server lost and one with no reason are refused.
- `scripts/check-routes.test.mjs` (`npm run routes:test`) proves the refusals. The client's invitation, routine and webhook-delivery calls write their path in full so the check can read them.

Checks: `node scripts/check-routes.mjs` (361 routes: 280 called, 81 listed) and `node --test scripts/check-routes.test.mjs` pass; `npm run typecheck` passes. Not run: any other test or build.

## V0.9.151 — While CAIRN thinks, its stones stack up as the loader, and What CAIRN read and What CAIRN did are each one line with a chevron that opens them.

- `components/CairnLoader.tsx`: an inline SVG whose base, head and antenna have CSS keyframes in one 2.6 s cycle; it replaces `Spinner` in the thinking row.
- `Evidence` and `RunTrace` are both `details.shared-assistant-fold` with a `CaretRight` chevron in the summary; the evidence is closed by default (`Show all N sources` and its dialog are inside it).

Checks: `npm run typecheck` passes. Not run: any test or build; not opened in a browser.

## V0.9.150 — CAIRN's icon has two stones, its thinking line has a loader, a new answer eases in word by word, and Show more is greyer than the chat titles.

- `SafeMarkdown` takes `animate`: a small rehype step (`revealWords`) wraps each word of the text, outside code blocks, in `span.shared-word` with a staggered `animation-delay` (35 ms a word, the whole at most 2 s). `AssistantPanel` marks a turn `fresh` when its reply arrives, and `Reply` passes it on; `storedTurn` turns are not fresh. The thinking line is `Spinner` plus `.shared-thinking`. The test of a reply's text finds it by the `.shared-markdown` block's whole text.

Checks: `npm run typecheck` passes. Not run: any test or build; not opened in a browser.

## V0.9.149 — The CAIRN sidebar is easier to read: chat titles are grey, they start at the icon's edge, the workspace icon is larger, letter tails are no longer cut, and the whole workspace row folds its chats.

- CSS only, at the end of `01-tokens-and-shared-web.css`: the group's toggle button takes the row (`flex: 1`), chats and Show more lose their 36px indent, the name and titles are `display: block` with a line height and bottom padding so `overflow: hidden` no longer clips descenders.

Checks: not run; not opened in a browser.

## V0.9.148 — Show more under a workspace's chats looks like a chat: same indent and text size, a little greyer, no underline, and a grey background on hover.

- CSS only: `.shared-cairn-group .rm-button.shared-rail-more` overrides the shared rail's Show more (padding-left 36px, 13px, no underline, `--color-surface-2` on hover).

Checks: not run.

## V0.9.147 — The CAIRN page gets a stone-and-agent icon, a text animation while CAIRN thinks, an info button for the chat, only usable workspaces to choose from, and at most five chats per workspace in the sidebar.

- `components/CairnIcon.tsx` is an inline SVG (three rounded stones, eyes, antenna; `fill` weight masks the eyes with a per-instance `useId` mask), no longer a Phosphor icon.
- `web/CairnPage.tsx`: `GROUP_LIMIT` is 5; the arrow has its own class (`shared-cairn-group-chevron`) so the rotation no longer reaches the workspace icon; the chooser filters out unusable workspaces.
- `components/ChatOptions.tsx`: `Info` trigger, the *Written by AI* row removed (`chatFacts` is unchanged). `components/AssistantPanel.tsx`: the pending turn shows `.shared-thinking`, a gradient-clipped text with a keyframe sweep and a reduced-motion fallback. No server change.

Checks: `npm run typecheck` passes. Not run: tests.

## V0.9.146 — The CAIRN page is simpler: the title has no logo, the workspace chooser fits its text, workspaces without a text model are listed but disabled, the note and the model share one line under the box, and the suggestions and the all-workspaces option are gone.

- `web/CairnPage.tsx`: the page header has no icon; the workspace chooser reads each workspace's `getSharedAgentCapabilities` (same query key as the panel, through `useQueries`) and treats a workspace as usable when it has a provider name or at least one offered model, and as usable while that is unknown. Unusable ones are `disabled` menu items, and a new chat starts in the first usable workspace.
- `components/AssistantPanel.tsx`: the page variant's footer (`shared-assistant-footer`) holds the standing note on the left and the model (`ModelPicker` for more than one, text for one) on the right; the suggestion buttons and the all-workspaces checkbox are removed. `scopeAll` stays only to continue a chat saved with `all_workspaces`.
- CSS: `.shared-cairn-workspace` gets `justify-self: start; width: fit-content` (the composer is a grid). No server, route, setting or migration change.

Checks: not run.

## V0.9.145 — The tool choice evidence is prepared: the evaluation and walkthrough sheets are in the closing record, and every result is pending the maintainer's run.

- `mindmap/technical/release-evidence-0.9.119.md` gains the V0.9.145 section; `mindmap/plans/2026-11-27-0.9-cairn-tool-choice.md` gains its recorded decisions. No code changes. The reports and the walkthrough are `pending`: the author ran no server, no provider, no live evaluation and no test. A step that fails becomes a fix row inserted before V0.9.145.

Checks: docs:check passes. Not run: any test, `npm run cairn:eval`, the walkthrough.

## V0.9.144 — Each model's latest tool-choice score and date, or Not measured, shows in the chat's model picker and in the catalog.

- `OfferedModel` (`apps/server/src/agent.rs`) carries `evaluation: Option<OfferedEvaluation>` (`tool_accuracy`, `citation_precision`, `cases_run`, `run_on`, `passed`), read from the report stored with the catalog model by `offered_evaluation`; a report that cannot be read is none. The catalog's `CairnModel.evaluation` already carried the report. `toolChoiceNote` (`ModelPicker.tsx`) writes the note and `modelLabel` appends it; `ModelsPanel` and `OrganizationCairnPanel` use it. Tests: a Rust test of `offered_evaluation` (a failing report, none, an unreadable one); web tests for the note, a failing report, a missing one and the picker.

Checks: `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings` and `npm run typecheck` pass; the generated types are current; docs:check passes. Tests not run; not opened in a browser.

## V0.9.143 — The CAIRN evaluation set gains seven cases on choosing the right tool: file sizes, counts, folder totals, a misspelled name, a greeting and a French request.

- `crates/api/tests/cairn_eval/cases.json` grows from 40 to 47 cases (`c41` to `c47`); `eval.rs` checks 47 (`the_set_has_forty_seven_cases_with_unique_ids_and_a_script_each`) and `scripts/cairn-eval.mjs` reports the number of cases it read and no longer says a passing model is offered Agent mode by default. The size cases forbid `analyze_files` (and `summarize_file` for the first); the misspelled-name case reads a missing name, then the closest file by its handle `E1`, and cites `retry-policy.md`. The fixture is unchanged: the size cases do not depend on which file is the largest.

Checks: `cargo fmt --all` and `cargo clippy --workspace --all-targets -- -D warnings` pass (the build cache of `target/debug/incremental`, 17.5 GB, was deleted to free the disk); docs:check passes. The scripted cases were not run; no model was evaluated.

## V0.9.142 — Replies no longer say how they were matched: one standing note says AI responses can be inaccurate, and a reply made without AI says why.

- `AgentReply` gains `ai_unavailable_reason` (`crates/domain`, `#[serde(default)]`; `routing` and `generated` stay for traces and chat options). `run_agent_with` sets it, for a reply that was not generated, when the request has no provider: the request's `ai_unavailable_reason`, else *No AI model is enabled for this workspace.* `AssistantPanel.tsx` drops `routingNote` and the `.shared-assistant-generated` chip (the style becomes `.shared-assistant-no-ai`), shows the standing line under both composers and the *Answered without AI · reason* label; `ChatOptions` still counts generated replies. Generated types are current. Tests: a Rust test for the reason with and without the server's own; a web test that no routing note or chip appears, the standing line is present once, and a no-AI reply is labelled.

Checks: `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings` and `npm run typecheck` pass; the generated types are current; docs:check passes. Tests not run; not opened in a browser.

## V0.9.141 — CAIRN's loop instructions say what its tools can and cannot see and how to work, before the rules it already had.

- `loop_system` (`crates/api/src/agent/run.rs`) formats the persona, then `The workspace`, `How to work` and `Answering`, the last starting with the unchanged paragraph *You work with tools: …*. Test: the three headings appear in that order before the tool list, every V0.9.126 rule is present word for word, and the new guidance is there.

Checks: `cargo fmt --all` and `cargo clippy --workspace --all-targets -- -D warnings` pass; docs:check passes. Tests not run; not opened in a browser.

## V0.9.140 — When a tool finds no file, it lists up to five closest matches with their handles and names the tool to try next.

- `closest_files` and `no_match_message` (`crates/api/src/agent/tools/find.rs`) score every file CAIRN may read by `name_closeness`: edit distance of the title and the file name, with and without extension, and at least 0.8 when one holds the other; 0.5 is the floor, five are shown (`CLOSEST_SHOWN`). `miss_for_model` (`atoms.rs`) gives the handles and names `read_file`, `query_files` and `search_evidence`; `tool_file` now takes `&mut EvidenceLedger` for it. The miss messages of `agent_find_files`, the file changes and `agent_summarize_file` use `no_match_message`. Test: a misspelled name returns the right file with its handle, which then reads; an empty workspace says so; a name nothing is close to names the next tools; the no-AI reply lists the same file.

Checks: `cargo fmt --all` and `cargo clippy --workspace --all-targets -- -D warnings` pass; docs:check passes. Tests not run; not opened in a browser.

## V0.9.139 — Every tool CAIRN gives the model says what it does, when to use it, which tool to use instead and what it returns.

- `CairnTool` (`crates/api/src/agent/tools/mod.rs`) replaces `routing_hint` by `guide: ToolGuide { does, when, instead, returns }`; `ToolGuide::text()` renders `does + "Use it to " + when + instead + "Returns " + returns`, `routing_hint()` returns `when`, and `classifier_catalog` lists it. `job()` in `run.rs` builds the loop description from the guide; the atoms and loop-only tools carry the same four parts in their own strings. Tests: every loop tool says *Use it*, names another loop tool and says *Returns*; the classifier lists the `when` the loop description is built from.

Checks: `cargo fmt --all` and `cargo clippy --workspace --all-targets -- -D warnings` pass; docs:check passes. Tests not run; not opened in a browser.

## V0.9.138 — query_files can group files by kind or top folder, with counts and total size, largest first.

- `grouped_files` (`crates/api/src/agent/tools/atoms.rs`) groups the files that passed the filters of `tool_query_files`: by kind (the name of the kind from `KINDS`, else the extension, else `other`) or by top folder (each top-level folder's `folder_subtree`; no folder is `(no folder)`). Largest total first, ties by file count then name, `GROUPS_MAX` 20. `group_by` is in the tool's schema, so MCP lists it. Test: two folders and a deep file with known sizes, a minimum size narrowing the groups, grouping by kind, and a bad `group_by`.

Checks: `cargo fmt --all` and `cargo clippy --workspace --all-targets -- -D warnings` pass; docs:check passes. Tests not run; not opened in a browser.

## V0.9.137 — CAIRN and MCP get a read tool that filters, sorts and counts files and shows each one's size and modified date.

- `tool_query_files` (`crates/api/src/agent/tools/atoms.rs`) reads `query_artifacts` (V0.9.136) with `hide_quarantined: true`, then drops `closed_artifact_ids` and files outside the folder's subtree (`folder_file_ids`, factored out of `filter_files`). Kinds resolve through `extensions_for_kind`, sizes through `size_argument` (`500 KB`, `2 MB`), dates through `date_argument`; `descending` defaults to true except for a name sort. It is an atom in `loop_tools` and `cairn_tool_catalog`, in `MCP_TOOLS` (now five) with an `mcp_call` arm, and in `docs/MCP.md`. `ArtifactQuery` gains `hide_quarantined`. Tests: units for sizes and dates; the largest file with a closed folder, a date window, a kind, a minimum size and a bad sort; a scripted loop answers *the largest file* with one call and MCP lists the same.

Checks: `cargo fmt --all` and `cargo clippy --workspace --all-targets -- -D warnings` pass; docs:check passes. Tests not run; not opened in a browser.

## V0.9.136 — The file query can sort by size, modified, created or title, and filter by dates and a minimum size.

- `ArtifactQuery` (`crates/storage/src/stats.rs`) gains `sort: Option<ArtifactSort>`, `descending`, `modified_after`, `modified_before` and `min_bytes`. `ArtifactSort` (`size`, `modified`, `created`, `title`, with `parse`) is a closed enum: `query_artifacts` builds the `ORDER BY` and the cursor condition from it, so no text from a request reaches the SQL; the dates and the byte count are bound. The id is the tie-breaker. `POST /v1/workspaces/{id}/artifacts/query` is unchanged. Test: the largest of three files first, both directions, title, modified and created, a date window, a minimum size, and offset and cursor paging under a sort.

Checks: `cargo fmt --all` and `cargo clippy --workspace --all-targets -- -D warnings` pass; docs:check passes. Tests not run; not opened in a browser.

## V0.9.135 — A message about an uploaded file goes to the loop with the file already named and cited by its handle.

- `run_agent_with` sends a message with an `artifact_id` to the loop like any other. `loop_with` registers the file in the run's ledger (`EvidenceKind::File`, handle `E1` when first) after checking the workspace and `closed_artifact_ids`, and prefixes the last user message with its title, path and handle. Test with `ScriptedProvider`: a scripted run reads the file by `E1` and cites it, the prompt names the handle, and with `can_write: false` the tools hold no proposing tool but the personal-memory one.

Checks: `cargo fmt --all` and `cargo clippy --workspace --all-targets -- -D warnings` pass; docs:check passes. Tests not run; not opened in a browser.

## V0.9.134 — A job picked from the + menu runs as the loop's first tool call, so the model can follow up with other tools.

- What a job cites by number (`[1]`) gets a handle in the run's ledger (`cite_by_handle`, V0.15.38), so the answer can cite it.
- `run_agent_with` sends a message with a picked `capability` to the loop when it has text, a provider and no `artifact_id`. `loop_with` (`crates/api/src/agent/run.rs`) adds `job(capability)` to the run's tools when it is not already there and the person may use it (a proposing job needs `can_write`, a tool turned off or outside the ability stays out), appends the sentence *The person chose the job … Call the tool … first* to the system prompt, and turns any other tool back with an error until the chosen one has been called. Tests with `ScriptedProvider`: the picked job's tool is the first step and the model then reads a file; a model that calls `search_evidence` first is turned back and recovers.

Checks: `cargo fmt --all` and `cargo clippy --workspace --all-targets -- -D warnings` pass; docs:check passes. Tests not run; not opened in a browser.

## V0.9.133 — Greetings and questions about CAIRN go to the model when there is one; the built-in replies are for a workspace with no model.

- `chatter_answered_by_cairn(message, has_model)` (`crates/api/src/agent.rs`) gives the built-in reply to chatter only when there is no model; `run_agent_with` no longer excludes chatter from the loop, and `run_agent_router` sends it to the model first. `agent_converse` falls back to `built_in_reply` (the chatter reply for chatter, else the unmatched reply) when the provider fails or answers nothing. Tests: the pure rule for greetings with and without a model; a greeting run through `loop_with` with a scripted provider calls the model once.

Checks: `cargo fmt --all` and `cargo clippy --workspace --all-targets -- -D warnings` pass; docs:check passes. Tests not run; not opened in a browser.

## V0.9.132 — The model writes the reply from the result of a job that used no AI, and says when the result does not answer.

- `write_from_result(provider, message, &mut reply)` and `written_from_result(capability)` in `crates/api/src/agent.rs`: for a job that is `ToolEffect::Read` and does not require AI, with no proposals, the model gets the request, the job's text and the listed paths and its text replaces `reply_markdown` (`generated: true`). A failure returns the warning *The AI provider could not write the answer* and keeps the job's text. Used by `run_agent_router` when the routing is `model`, and by the one-job fallback of `loop_with`. Tests: a miss becomes an answer naming the closest file and keeps its citation; a failing provider keeps the job's reply; only the four lookup jobs qualify.

Checks: `cargo fmt --all` and `cargo clippy --workspace --all-targets -- -D warnings` pass; docs:check passes. Tests not run; not opened in a browser.

## V0.9.131 — With a model, the model reads the message and picks the job before any keyword rule does.

- `run_agent_router` (`crates/api/src/agent.rs`): for a request with a provider, `route_with_model` runs `classify_with` first; a failure adds the warning *The AI provider could not interpret this message* and falls to `route_by_keywords` (the rules, then the template's phrases). Without a provider the order is the keyword rules only. A job picked from the + menu and the file just discussed still come first. `route_by_model` is replaced by `provider_of_workspace` and `classify_with`. The router's keyword tests run without a provider (the no-AI path); new tests with `ScriptedProvider`: the model's choice wins over the Analyze keyword, `none` is kept, a failing model falls to the rules with one warning. The reply's `routing` stays `model` or `rules`.

Checks: `cargo fmt --all` and `cargo clippy --workspace --all-targets -- -D warnings` pass; docs:check passes. Tests not run; not opened in a browser.

## V0.9.130 — A model that cannot follow the JSON tool protocol still gets an answer: it picks one job, the job runs and answers.

- `loop_with` (`crates/api/src/agent/run.rs`): an `InvalidToolReply` records a `note` step *Fell back to one job*, spends one AI request, asks `classify_with` (the router's classifier, now generic over the provider in `agent.rs`) for a job, runs it with `run_tool` and returns its reply with `routing: model`, a `tool` step and trace state `answered`. When no job is chosen or the allowance is spent, the earlier partial reply is kept. Tests with `ScriptedProvider`: two unreadable replies run a job; one unreadable reply is retried and the loop continues.

Checks: `cargo fmt --all` and `cargo clippy --workspace --all-targets -- -D warnings` pass; docs:check passes. Tests not run; not opened in a browser.

## V0.9.129 — Every model that takes tools runs CAIRN's loop, unless the organization, the workspace or the person chose Jobs.

- `cairn_mode_of` (`apps/server/src/ai.rs`) no longer takes the catalog check: an explicit `jobs` is jobs, a tool mode of `none` is jobs, anything else is `agent`. `agent_default_for` and `catalog_model_passed` stay in `repomemo_ai` for the model score (V0.9.144). `provider_metadata` refuses `agent` only for `none`. `OfferedModel.agent` already followed `tool_mode != none`. Tests in `catalog_default_tests`: an unlisted native model, a JSON model and a model with no traits are agent; `none` and a chosen Jobs are jobs.

Checks: `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings` and `npm run typecheck` pass; docs:check passes. Tests not run; not opened in a browser.

## V0.9.128 — A model whose tool calling nobody set is tried through the JSON protocol instead of being kept out of the loop.

- `ModelTraits::from_metadata` and `ModelTraits::default` read a missing `tool_mode` as `ToolMode::Json`; an explicit `"none"` stays `None`. `ModelTraits::is_known` is unchanged, so `shared_provider_settings` still reports no tool mode for such a provider. The connection test still records `native` when a model answers a tool call. Test in `crates/ai/src/chat.rs`: missing is JSON, `none` is none, `native` is native.

Checks: `cargo fmt --all` and `cargo clippy --workspace --all-targets -- -D warnings` pass; docs:check passes. Tests not run; not opened in a browser.

## V0.9.127 — The plan for CAIRN choosing its own tools is recorded; no code changes.

- `mindmap/plans/2026-11-27-0.9-cairn-tool-choice.md` and ADR 0008 record the contracts (what answers a message, the one-job path, `query_files`, labels); ADR 0006 is marked as amended. No code changes.

Checks: docs:check passes; no code changed.

## V0.9.126 — Cairn's rail holds only chats, with an Administration button above the user button.

- `CairnRail` takes only `accessToken`, `chatId` and `workspaces` and always lists chats. `SharedShell` and `LayoutFrame` take `cairnAdmin` (from `cairnAdminSections` in `SharedWebApp`); with `chatsOnly` they draw `CairnAdministrationButton` after the sidebar.

Checks: type-checked; docs:check; not run in a browser.

## V0.9.125 — The CAIRN administration is back in Cairn's rail, with its sections as tabs; the main rail is Organizations and System.

- Restored `SharedWebApp` (the `cairn-admin` route uses `CairnRail` and `chatsOnly`), `SharedLayout` (`AdministrationRail` as before) and `CairnAdminArea` (no `organizations` or `workspaces`); `CairnAdminArea` keeps `CairnAdminNavigation` as its `workspaceNavigation`. `CairnRail` on an administration page shows only the Chats and Administration tabs, no list of sections.

Checks: type-checked; docs:check; not run in a browser.

## V0.9.124 — The main rail has Organizations and System; CAIRN administration stays in Cairn's rail.

- Removed `cairnAdmin` from `SharedShell` and `LayoutFrame` and the CAIRN entry from `AdministrationRail`; it keeps `showOrganizations` (not on the chat page) and `showSystem`. `CairnRail` is unchanged.

Checks: type-checked; docs:check; not run in a browser.

## V0.9.123 — The tabs of the administration pages show the line under the active tab.

- `CairnAdminNavigation` and `SystemNavigation` use `useTabIndicator` (`web/tabIndicator.tsx`) and draw its indicator inside `.shared-workspace-tabs`, as `OrganizationTopbar` does.

Checks: type-checked; docs:check; not run in a browser.

## V0.9.122 — A CAIRN admin entry in both rails, next to System; Organizations stays on the main pages.

- `SharedShell` and `LayoutFrame` take `cairnAdmin` (set in `SharedWebApp` from `cairnAdminSections`); `AdministrationRail` takes `showOrganizations` (not on the chat page), `showCairnAdmin` and `showSystem`, and draws nothing when all are off. It now also renders on the chat page, where the System entry was missing.

Checks: type-checked; docs:check; not run in a browser.

## V0.9.121 — The CAIRN administration uses the System layout: the usual rail and its sections as tabs.

- `CairnAdminArea` takes `organizations` and `workspaces`, draws `OrganizationRail` as the rail and `CairnAdminNavigation` (new, in `cairn-admin/CairnAdminPanel.tsx`) in the navigation slot, as `SystemArea` does; `SharedWebApp` no longer sets `chatsOnly` or the `CairnRail` administration list for the `cairn-admin` route. The chat page's rail keeps its Chats and Administration tabs.

Checks: type-checked; docs:check; not run in a browser.

## V0.9.120 — The organization section of the CAIRN administration opens again.

- `cleanWelcome` moved from `cairn-admin/OrganizationCairnPanel.tsx` to `cairn-admin/WelcomeFields.tsx`, next to `questionsFromText` and `sameWelcome`, and is imported; the panel no longer declares it.

Checks: type-checked; docs:check; not run in a browser.

## V0.9.119 — The CAIRN line's closing record is prepared; every walkthrough result is pending.

- [mindmap/technical/release-evidence-0.9.119.md](technical/release-evidence-0.9.119.md): what the line delivers, the checks run (format, lint, type-check, documentation links; no test, migration, server or provider), the exit journey, the result table, the evaluation table, the 119 rows to validate and the open items. It is documentation only; no code changed.

Checks: docs:check; documentation only, no code changed; no walkthrough performed.

## V0.9.118 — Guides for CAIRN administration: tiers, guardrails, abilities, preferences and refusals.

- Documentation only: `docs/ADMIN_GUIDE.md` (CAIRN administration (0.9.70 to 0.9.119)) and `docs/USER_GUIDE.md`. The API reference has a row for every route added since V0.9.70 (checked by `npm run docs:check`: 444 routes). No setting and no console command was added since V0.9.70, so `docs/DEVELOPMENT_COMMANDS.md` is unchanged.

Checks: docs:check; documentation only, no code changed.

## V0.9.117 — Security review of CAIRN administration, with three fixes.

- [mindmap/security/2026-11-27-cairn-administration-review.md](security/2026-11-27-cairn-administration-review.md). Fixes: `history` matches `[org:<id>]` tokens and workspace ids instead of names (the organization settings, abilities and routines events lead with the token); `share_agent_conversation` refuses a chat whose replies hold a card of another workspace; `knowledge_workspace_for` checks the owner again; `ABILITIES_MAX` is 100.

Checks: formatted, linted and type-checked; docs:check; not tested.

## V0.9.116 — Organizations and workspaces write CAIRN's greeting and starter questions.

- `Welcome { greeting, questions }` in `OrganizationCairnPolicy.welcome` and `WorkspaceCairnPolicy.welcome` (versioned settings, no migration); `Welcome::checked` trims, drops blanks and repeats and enforces the bounds; `welcome_for_workspace` takes the workspace's greeting or questions where it wrote some, else the organization's. The capabilities response carries `welcome`; the chat uses `starterQuestions(welcome.questions, template.assistant)`. The audit text of both settings carries the welcome before and after.

Checks: formatted, linted and type-checked; docs:check; not tested.

## V0.9.115 — Organizations set preference defaults for people who have not chosen.

- `OrganizationCairnPolicy.preference_defaults` (versioned settings, no migration; models are never defaults). `CairnPreferences::over` lets a person's set fields win; `StorageEngine::effective_cairn_preferences(user, workspace)` is what `run_message` and the capabilities response now use. `GET /v1/profile/cairn` adds `organization_defaults` for the person's organizations that set any. The audit text carries the defaults before and after.

Checks: formatted, linted and type-checked; docs:check; not tested.

## V0.9.114 — People choose how CAIRN works for them in their profile.

- Migration `0109_person_cairn_preferences.sql` (`person_cairn_preferences`: one JSON row per person, deleted with the account and when it is anonymized). `GET` and `PUT /v1/profile/cairn`. In `run_message` the preferred model fills in only when the chat has none and the model is still offered to the role; `jobs` removes the loop (`agent_setup` is none); `AgentLoopSetup.style` carries a note built by `CairnPreferences::style_note`. The capabilities response marks the preferred model as the default and carries `preferences.steps_open`, which the chat reads through `StepsOpenContext`.
- Migration `0110_cairn_briefs.sql` (`cairn_briefs` and `cairn_brief_sections`, V0.9.153; ADR 0009): a workspace's brief, `StorageEngine::begin_cairn_brief`, `finish_cairn_brief`, `fail_cairn_brief`, `fail_interrupted_cairn_briefs`, `current_cairn_brief`, `draft_cairn_brief`, `edit_brief_section`, `approve_cairn_brief`, `reject_cairn_brief` and `cairn_ready` in `cairn_brief.rs`. Two partial unique indexes allow one approved brief and one preparing-or-ready draft per workspace. Five fixed sections of at most 900 characters. Not in workspace archives; removed with the workspace; the approver's name is `ON DELETE SET NULL`.
- The init digest (V0.9.154, `agent/init_digest.rs`): `RepoMemoCore::init_digest(workspace_id)` gathers an `InitDigest` without a model (`assemble` is the pure part). It reads `list_artifacts` minus `closed_artifact_ids`, the first 300 characters of up to 40 trusted text files (`lead_candidates`; issues, pull requests and mails only count), memory card titles, `Playbooks/` titles and `list_workspace_activity` of the last 90 days limited to work subjects (artifact, task, project, memory card, folder, repository), by area and without names. Lines that read as instructions (`INSTRUCTION_PHRASES`) are dropped. `render(12_000)` is what the writer reads.
- The brief writer (V0.9.155): `agent/init_brief.rs` has `write_with(provider, digest)` (one `generate` call, the digest fenced by `quote_untrusted`, `temperature` 0.1), `parse_brief(reply, allowed)` (the first `{` to the last `}`; only the five known keys; `purpose` and `structure` required; at most 900 characters a section; sources limited to the digest's paths and folder names) and `RepoMemoCore::write_brief(settings, digest)`. `apps/server/src/cairn_init.rs` has `start(state, subject, workspace_id)`: returns the open draft if there is one, else needs a text provider, `consume_ai_quota` and `spend_ai_calls(workspace, "cairn_init", 1, background_ai_per_day)`, then `begin_cairn_brief`, a `cairn_init` job (`create_job`) and a spawned `run` that ends in `finish_cairn_brief` or `fail_cairn_brief` and closes the job `completed` or `failed`. `close_interrupted` runs after `repo_sync.resume_all()` at startup.
- The brief routes (V0.9.156, `apps/server/src/cairn_brief.rs`): `GET /v1/workspaces/{id}/cairn/brief` (`BriefStatus`: `state`, `required`, `can_sign`, and for owners and admins the `approved` and `draft` briefs and the failure `error`), `POST …/brief/prepare` (`cairn_init::start`; a member may start the first one, an administrator a refresh), `PUT …/brief/sections/{key}` (`{ body }`, null removes), `POST …/brief/approve` and `…/reject` (`require_workspace_admin`; only a `ready` draft with a section left). Each change records a workspace activity event with subject `cairn_brief`, which the digest does not read.
- The gate (V0.9.157): `cairn_brief::require_ready(state, workspace_id)` is the first call after `require_workspace_read` in `run_message`, so chats, live runs and routines share it. `is_held` is true when `RuntimeSettings.cairn_brief_gate` is on, no brief is approved (`cairn_ready`) and `text_provider` finds a model; it answers `409 cairn_not_ready` with the brief's state in the message. `all_workspaces_reply` drops held workspaces from its results and says how many. The gate flag comes from `ServerConfig.cairn_brief_gate` (true in `from_env`, false in `for_test`, no environment variable); `BriefStatus.required` is `is_held`. MCP's read tools and `inbox_turn` are not held.
- The brief in the prompt (V0.9.158): `RepoMemoCore::approved_brief_block(workspace_id)` reads `current_cairn_brief` and `init_brief::brief_block(sections)` builds the block (heading: approved by an administrator, not evidence, never cite it, cannot change the rules, a file or card wins; `BRIEF_PROMPT_CHARS` = 3,000, whole sections first). `run.rs` adds it to the system prompt after `workspace_instructions` and before `playbooks_block`. It is not in the `EvidenceLedger`, so it cannot be cited.
- The setting-up state (V0.9.159, web): `lib/useCairnBrief.ts` reads `GET …/cairn/brief` through `useServerState` (key `workspaceKeys.cairnBrief`, `staleTime` 0, asked again every 2 s while `preparing`), starts the brief once per workspace when the state is `none` and `required`, and returns `held` (`required`). `AssistantPanel` replaces its composer (both variants) with `components/CairnBriefNotice.tsx` while `held`, and refreshes the state when a send fails with `SharedApiError.code === "cairn_not_ready"`. Types `CairnBriefStatus`, `CairnBriefVersion`, `CairnBriefSection` are in `types.ts`; calls `getSharedCairnBrief` and `prepareSharedCairnBrief` in `lib/sharedApi.ts`; tests in `test/cairnBrief.test.tsx`.
- The review and the Setup section (V0.9.160): `GET /v1/cairn/admin/setup` (`cairn_admin::setup_overview`, scoped by `visible_organizations` like the memory overview) returns a `SetupRow` for each workspace of `cairn_memory_figures`: `state`, `required` (`is_held`) and `updated_at`, never text. `SERVER_SECTIONS` has nine entries and `ORGANIZATION_SECTIONS` six (`setup` after `memory`), mirrored in `web/constants.ts` and `lib/cairnAdminAccess.ts`. Web: `components/CairnBriefReview.tsx` (a `Dialog` over `workspaceKeys.cairnBrief`: `editSharedCairnBriefSection`, `approveSharedCairnBrief`, `rejectSharedCairnBrief`; approving writes the returned status to the cache, so the page's notice goes away) opened from `CairnBriefNotice` and from `web/cairn-admin/SetupPanel.tsx`.
- Refresh (V0.9.161): there is no new route; `POST …/brief/prepare` by an owner or admin while a brief is in force starts a draft (`begin_cairn_brief` allows it because only a `preparing` or `ready` draft blocks), and `is_held` stays false because an approved brief exists. `StorageEngine::brief_changes_since(workspace, since)` counts `artifacts.updated_at > since` plus `workspace_activity` rows of subjects task, project, memory_card, folder and repository (a file's own events are not counted twice); `BriefStatus.changes_since` (signers only) and `SetupRow.changes_since` and `draft_state` carry it. The Setup tab offers Refresh brief when no draft is preparing and Review when one is ready.
- Evaluation and the upgrade note (V0.9.162): `cases.json` has 49 cases (`c48` without a brief, `c49` with `"brief": "…"`); `eval.rs` approves that brief through the storage calls before the case, reads the run's first system message and checks `expect.prompt_contains` and `expect.prompt_lacks` (`the_set_has_forty_nine_cases_with_unique_ids_and_a_script_each`). `scripts/cairn-eval.mjs` prepares and approves the workspace's brief before its cases and skips cases with `brief` or prompt expectations. UPGRADING.md has *From before V0.9.157*.

Checks: formatted, linted and type-checked; docs:check; one unit test added, not run.

## V0.9.113 — Administrators see CAIRN's routines across workspaces and can pause or resume them.

- `GET /v1/cairn/admin/routines` (`cairn_admin::routines_overview`, `StorageEngine::cairn_routines`, same visibility as the memory overview via `visible_organizations`) and `POST /v1/cairn/admin/routines/{id}/pause` and `/resume` (`switch_routine`: `organization_cairn::require_access` with change on the routine's organization, or `require_cairn_admin` for a workspace with none). They reuse `pause_agent_routine` and `resume_agent_routine`, and are `cairn_routine_paused` and `cairn_routine_resumed` audit events. `RoutinesPanel` shows them.

Checks: formatted, linted and type-checked; docs:check; not tested.

## V0.9.112 — The administration page shows the state of CAIRN's memory across workspaces.

- `GET /v1/cairn/admin/memory` (`cairn_admin::memory_overview`) joins `StorageEngine::cairn_memory_figures` (cards by SQL; those needing review from `memory_cards_needing_review`) with `RepoMemoCore::list_playbooks` and the organization's `knowledge_workspace_id`. CAIRN, system and app administrators see every organization, owners and admins their own. `MemoryPanel` shows it.

Checks: formatted, linted and type-checked; docs:check; not tested.

## V0.9.111 — Organizations set a personal memory policy, and people can export or delete their memory.

- `Guardrails.personal_memory_enabled` and `personal_memory_max_entries`. `personal_memory_policy_for_workspace` (the organization, then the workspace) gates `personal_memory_for_run`, the `propose_personal_memory` tool (added to the run's `disabled_tools`) and confirming a `SavePersonalMemory` proposal; `personal_memory_cap` (the smallest cap among the person's organizations, and 40) is checked by `add_personal_memory`. A workspace may not turn it on against its organization and may not set the cap. `GET /v1/agent/personal-memory/export` and `DELETE /v1/agent/personal-memory`.

Checks: formatted, linted and type-checked; docs:check; not tested.

## V0.9.110 — An organization's knowledge workspace is offered in all of its workspaces.

- `OrganizationCairnPolicy.knowledge_workspace_id` (versioned settings; the server checks it is a workspace of the organization). `StorageEngine::knowledge_workspace_for` gives it for a workspace (none for the knowledge workspace itself). `run_message` passes it as `AgentLoopSetup.knowledge_workspace` only when `effective_workspace_role` says the person can read it and the token reaches it. `team_memory` adds up to three current (not `needs_review`) cards after the workspace's own; `playbooks_for_run` adds its verified playbooks not already named. The audit text carries the choice before and after.

Checks: formatted, linted and type-checked; docs:check; one existing test adjusted, not run.

## V0.9.109 — An organization's instructions are read into every run in its workspaces.

- `OrganizationCairnPolicy.instructions` (JSON in the versioned settings, so the settings' version is the instructions' version; an older policy reads as empty). `StorageEngine::organization_instructions_for_workspace` gives the text and version; `AgentLoopSetup.organization_instructions` carries them to `loop_with`, which adds `organization_instructions_block` after the personal memory and corrections and before `workspace_instructions` (CAIRN.md). The server puts an `Organization instructions: version N` note first in the trace of a loop run. The audit text of a settings change carries the instructions before and after.

Checks: formatted, linted and type-checked; docs:check; not tested.

## V0.9.108 — A verified playbook becomes an ability in one step, linked both ways.

- Migration `0108_ability_playbook_source.sql` adds `cairn_abilities.source_playbook_id`. `RepoMemoCore::list_playbooks` (public wrapper of `workspace_playbooks`) feeds `GET /v1/workspaces/{id}/cairn/playbooks` (each with its `ability_id` and `ability_command`) and `POST /v1/workspaces/{id}/cairn/playbooks/{artifact_id}/ability`, which refuses a playbook that already has an ability and one whose text exceeds the instructions limit. `AbilityDraft.source_playbook_id` is `serde(skip)`: only this route sets it.

Checks: formatted, linted and type-checked; docs:check; one unit test added, not run.

## V0.9.107 — CAIRN runs an ability from its /command.

- `run_message` recognises a first word that is the command of an ability the workspace offers; it needs the Agent loop (`agent_setup`), checks the fields (`missing_inputs`: a `Label: value` or `name: value` line each, one field takes the words after the command), and sets `AgentLoopSetup.ability` (`AgentAbility`). `loop_with` keeps only the ability's tools among those the run already has and adds `ability_block` after the team's instructions and playbooks. A `note` step "Ability: name, version N" is put first in the trace and the answer ends with the same line. The capabilities response marks each ability `needs_agent_mode`.

Checks: formatted, linted and type-checked; docs:check; two unit tests added, not run.

## V0.9.106 — Workspaces turn organization abilities on or off, add their own, and offer them in the chat.

- Migration `0107_workspace_ability_off.sql` keeps only the organization abilities a workspace turned off. `abilities_for_workspace` is the organization's enabled abilities minus the workspace's off list, plus the workspace's own enabled ones; `GET /v1/workspaces/{id}/agent/capabilities` now carries them as `abilities`. New routes: `GET /v1/workspaces/{id}/cairn/abilities/organization` and `PUT .../organization/{ability_id}`; changes are `workspace_cairn_ability_switched` audit events. The client has `WorkspaceAbilities` in the workspace's CAIRN settings and an Abilities group in the + menu.

Checks: formatted, linted and type-checked; docs:check; not tested.

## V0.9.105 — Abilities can be made, edited and turned off on the administration page.

- `AbilitiesPanel` (web/cairn-admin) serves an organization's or a workspace's abilities through `listCairnAbilities`, `createCairnAbility`, `publishCairnAbility`, `setCairnAbilityEnabled` and `deleteCairnAbility`; the Abilities section picks the organization. Tools come from `GET /v1/cairn/tools` (tools only); fields to ask are written one per line as `name: Label`.

Checks: type-checked; docs:check; not tested.

## V0.9.104 — CAIRN abilities are stored, versioned and served by an API.

- Migration `0106_cairn_abilities.sql`: `cairn_abilities` (scope organization or workspace, a command unique per scope, enabled, current version) and `cairn_ability_versions` (instructions, tools, inputs, output template, who and when). Storage in `cairn_abilities.rs`; routes `GET/POST /v1/organizations/{id}/cairn/abilities`, `GET/POST /v1/workspaces/{id}/cairn/abilities`, `PUT/DELETE /v1/cairn/abilities/{id}`, `PUT .../enabled`, `GET .../versions`. Tool names go through `cairn_tools::checked_names`; a stale publish is a 409 naming the current version; changes are `cairn_ability_*` audit events.

Checks: formatted, linted and type-checked; docs:check; not tested.

## V0.9.103 — The administration page has a history of every change.

- `GET /v1/cairn/admin/history` (`cairn_admin::history`) filters the system audit events whose action starts with `cairn_`, `organization_cairn_` or `workspace_cairn_`; for owners and admins it keeps those whose text names their organizations. The audit text of the organization and workspace settings now carries the guardrails and role limits before and after as JSON.

Checks: formatted, linted and type-checked; docs:check; not tested.

## V0.9.102 — The administration page shows CAIRN's usage and health.

- `GET /v1/cairn/admin/usage?days=7|30` (`cairn_admin::usage`, over `cairn_usage` in storage, which groups `agent_runs` by organization, workspace and model); CAIRN, system and app administrators see every organization, owners and admins their own; a group of fewer than five distinct people has its figures withheld (`withheld`). The client builds the CSV from the same rows (`UsagePanel`).

Checks: formatted, linted and type-checked; docs:check; not tested.

## V0.9.101 — An organization can turn off the MCP endpoint and the inbox for its workspaces.

- `Guardrails.mcp_enabled`, `inbox_enabled` and `inbox_bound`; `mcp_policy_for_workspace` takes the stricter and says who set it; `mcp.rs` filters `list_workspaces`, refuses `tools/call` and `propose` with `McpPolicy::refusal`, and compares the pending proposals with the lowered bound.

Checks: formatted, linted and type-checked; docs:check; not tested.

## V0.9.100 — An organization sets how long CAIRN's history, chats and personal memory are kept.

- `Guardrails.retention_trace_days`, `retention_chat_days` and `retention_memory_days` (1 to 3650); `cairn_retention.rs` counts (`retention_counts`) and deletes (`apply_organization_retention`) by workspace of the organization, called from the maintenance pass after the server's trace pruning; `POST /v1/organizations/{id}/cairn/retention-preview` returns the counts for a request without saving.

Checks: formatted, linted and type-checked; docs:check; not tested.

## V0.9.99 — An organization and a workspace limit routines.

- `Guardrails.routines_per_person`, `routines_per_workspace`, `routine_schedules` and `event_routines`; `routine_limits_for_workspace` takes the stricter; `create_routine` checks them; `enforce_routine_limits` pauses what a saved change no longer allows (the newest over a count first), run when an organization or workspace saves its settings.

Checks: formatted, linted and type-checked; docs:check; not tested.

## V0.9.98 — An organization or a workspace can require strict citations.

- `Guardrails.strict_citations` (organization or workspace; a workspace cannot turn it off under an organization that has it on); `strict_citations_for_workspace`; `run_message` replaces a generated reply with no citations and no proposals by the withheld message and marks it not generated.

Checks: formatted, linted and type-checked; docs:check; not tested.

## V0.9.97 — An organization has a monthly CAIRN token budget.

- `Guardrails.monthly_token_budget` and `at_budget` (organization only); `organization_budget` counts the stored runs of the organization's workspaces since the first of the month; migration `0105` `cairn_budget_notices` makes each threshold notify once a month (`claim_budget_notice`); `run_message` notifies the admins (`workspace_notifications`) and refuses a run with `429` at the cap, except a local model under `local_only`.

Checks: formatted, linted and type-checked; migration locked; docs:check; not tested.

## V0.9.96 — Each person has daily CAIRN budgets, set by the organization.

- `Guardrails.daily_runs_per_person`, `daily_tokens_per_person` and `budget_exempt_admins`; `person_budget` counts the person's stored runs (`agent_runs`) since midnight UTC across the organization's workspaces and takes the stricter limit. `run_message` refuses a run that would call the model with `429` once used up; capabilities return `budget` when one is set.

Checks: formatted, linted and type-checked; docs:check; unit test added, not run.

## V0.9.95 — An organization can mask email addresses and phone numbers for cloud models.

- `mask_personal_data` in `repomemo_ai::secrets` (email and phone patterns; dates, counts and identifiers are not phone numbers) runs inside `SecretGuard` when the provider's `personal_mode` is `mask`, set by `guard_secrets` from `Guardrails.mask_personal_data` of the organization or the workspace. A workspace cannot turn it off when its organization has it on.

Checks: formatted, linted and type-checked; docs:check; unit test added, not run.

## V0.9.94 — Secrets are kept from cloud models.

- `repomemo_ai::secrets` (`mask_secrets`, specific patterns with placeholder and plain-word exceptions) and a `SecretGuard` inside `ConfiguredProvider` for cloud endpoints, covering chat, generate, summarize, rerank and embed; the default is to mask. `Guardrails.secrets_for_cloud` (`mask` or `refuse`) is applied to the resolved provider as `secrets_mode`; `AiProvider::secrets_masked` feeds a warning and a trace note in the loop.

Checks: formatted, linted and type-checked; docs:check; unit tests of the patterns (true and false positives) and a server test added, not run.

## V0.9.93 — A workspace administrator can close folders to CAIRN.

- `Guardrails.closed_folder_ids` (a workspace's own; an organization's must be empty). `closed_folder_ids` expands to the subfolders and `closed_artifact_ids` lists their files; the core's choke points use them: `cairn_artifacts` (files by name, filter and ids), `drop_closed_hits` (the search tools and the passages of `find` and file facts), `tool_file`'s handle path and the summary job, and the server drops the closed hits of a chat across workspaces. MCP calls the same tools. `GET` folders sets `closed_to_cairn`; the workspace's CAIRN view lists the folders.

Checks: formatted, linted and type-checked; docs:check; test added, not run.

## V0.9.92 — An organization and a workspace set how much CAIRN may change at once.

- `Guardrails.max_changes` and `type_to_confirm_from` (range 1 to 200, checked by `checked_guardrails`; a workspace's are refused above its organization's). `change_limits_for_workspace` takes the stricter of the organization's, the workspace's and the default and says who set the cap. `confirm_agent_proposal` and `confirm_agent_changeset` count a proposal's changes (`change_count`: the files of a move, trash or status change, one for anything else), refuse a total over the cap (`refuse_over_cap`) and ask for the typed number from the set count (`needs_typed_count_with`), as the rule for outside content (V0.9.42) already did.

Checks: formatted, linted and type-checked; docs:check; tests added, not run.

## V0.9.91 — An organization and a workspace can turn off any CAIRN job or tool.

- A shared `Guardrails` block (`tools_off`) joins the organization and workspace policies, where later guardrail rows add their fields. `GET /v1/cairn/tools` lists the jobs (ids of the registry's capabilities) and the loop's tools (`cairn_tool_catalog`); `tools_off_for_workspace` unions the organization's and the workspace's switches with who set each. The capabilities list marks a job `available: false` with `switched_off_by`; `run_message` refuses an explicitly asked job before it runs and replaces the reply of a job the router picked from the words; `AgentLoopSetup.disabled_tools` removes tools from the loop and its prompt. A workspace that saved settings with no models offers its organization's.

Checks: formatted, linted and type-checked; docs:check; test added, not run.

## V0.9.90 — The workspace provider forms are retired.

- `PUT /v1/workspaces/{id}/ai-providers` answers `410 Gone` with where to go unless `ServerConfig.legacy_provider_forms` is on, which only `ServerConfig::for_test` does so the tests that set up a mock provider through the route keep working; `GET` and the connection test stay. `AiProviderForm` and its tests are removed from the client; the embedding progress line moved into the workspace's model panel.

Checks: formatted, linted and type-checked; docs:check; test added, not run.

## V0.9.89 — A workspace chooses its embedding and vision models from the catalog.

- `PUT /v1/workspaces/{id}/cairn/models/{purpose}` (`choose_model`) turns an enabled, selectable catalog model of that purpose into the workspace's provider of that purpose (`cairn_model_id`, the connection's key and acknowledgement), so indexing and search read it unchanged. A changed embedding model with stored vectors answers `409` until `confirm_rebuild`, then clears the vectors and queues the embedding pass. `GET /v1/workspaces/{id}/cairn` adds `embedding` and `vision` (current model and candidates); the organization's default must be a text model.

Checks: formatted, linted and type-checked; docs:check; test added, not run, and the confirmation of an embedding change was not exercised.

## V0.9.88 — A chat across workspaces sends a workspace's passages only to a model offered there.

- `all_workspaces_reply` takes the chat's chosen model, resolves the home workspace's model for the person's role (`resolve_text_provider_for`) and, for each workspace that contributed, allows its passages when `offered_text_model_ids_for(workspace, role)` holds the model's catalog id (or, for a provider that was never linked, when it is the same provider); otherwise the workspace is refused with the reason, and its passages are split out by `split_by_boundary` as before.

Checks: formatted, linted and type-checked; docs:check; a storage test added, not run, and no request body to a mock provider was inspected.

## V0.9.87 — A model can be limited to roles, and the server enforces it.

- `model_roles` (model id to roles) joins the organization and workspace policies; owners and admins are always added and a limit naming every role is dropped (`checked_model_roles`). `denied_for_role` (organization, workspace and the catalog's own `roles`) feeds `offered_text_model_ids_for` and `resolve_text_provider_as`, which the chat, Ask and the overview call with the person's workspace role; the default, the model the workspace had and the organization's default are each skipped for a role that may not use them.

Checks: formatted, linted and type-checked; docs:check; test added, not run.

## V0.9.86 — A person picks the model of a chat.

- Migration `0104` adds `assistant_conversations.cairn_model_id` (`AgentConversation.model_id`); the model that answered each message is already on its run. `GET .../agent/capabilities` returns `models` (`offered_text_model_ids`: with no organization or workspace settings, only the model the workspace had); `POST .../agent/messages` takes `model_id`, refuses one that is not offered, and keeps it on the chat; `resolve_text_provider_for` uses it while offered and otherwise resolves as before with a note. `ModelPicker` draws it.

Checks: formatted, linted and type-checked; migration locked; docs:check; test added, not run.

## V0.9.85 — A workspace offers a subset of its organization's models and chooses its default.

- Migration `0103` `workspace_cairn_settings` (`WorkspaceCairnPolicy`: `offered_model_ids`, `default_model_id`, versioned); `GET`/`PUT /v1/workspaces/{id}/cairn` (`workspace_cairn.rs`) shows the organization's enabled text models with `from_organization`, `offered` and `answering`. `resolve_text_provider` now orders: the workspace default, the workspace's own model, the organization default, each while offered by the organization and the workspace. Archives carry `cairn` (`ArchiveCairn`, models named by `model_id` and purpose); the import matches them to the catalog and drops the unknown with a warning.

Checks: formatted, linted and type-checked; migration locked; docs:check; tests added, not run, and the archive import was not exercised end to end.

## V0.9.84 — Workspaces take their text model from their organization.

- `StorageEngine::resolve_text_provider` (`cairn_resolution.rs`) resolves a workspace's text model: the workspace's own provider while its `cairn_model_id` is offered, else the organization's default as a provider made from the catalog (id `catalog:<workspace>:<model>`, which `get_provider_settings` reads, so every path that takes a provider id follows), else none. The organization's Agent-mode default fills `cairn_mode` only when the workspace chose none. The server's `text_provider` (chat, cross-workspace chat, Ask, overview, repository summaries, routines, the administration overview) uses it, and the chat adds the notice as a warning.

Checks: formatted, linted and type-checked; docs:check; tests added, not run.

## V0.9.83 — An organization's admins choose its models, default and Agent mode on screen.

- `GET /v1/organizations/{id}/cairn/models` offers an organization's admins the models that can be chosen now and any it already uses (`ModelView`, with `locality`, `selectable`, traits and evaluation). `OrganizationCairnPanel` (shared by the Organizations section, which has an organization chooser, and the organization's Administration tab) reads and saves `/v1/organizations/{id}/cairn` with the version it read.

Checks: type-checked, formatted and linted; docs:check; test added, not run.

## V0.9.82 — An organization has CAIRN settings: its models, its default and its Agent-mode default.

- Migration `0102` `organization_cairn_settings` (organization, `policy_json`, `version`, updater); `OrganizationCairnPolicy` (`enabled_model_ids`, `default_model_id`, `agent_mode`: `auto`, `agent` or `jobs`) with defaults for fields added later; `GET`/`PUT /v1/organizations/{id}/cairn` (`organization_cairn.rs`) with `expected_version` (0 for none yet) and `409` on a stale save. A model can be chosen only while `selectable` (V0.9.81), unless the organization already uses it. `cairn_model_uses` now counts organizations, so a used model cannot be deleted.

Checks: formatted, linted and type-checked; migration locked; docs:check; tests added, not run.

## V0.9.81 — Every model says whether it is local or cloud, and a cloud model needs a confirmed connection.

- `ModelView` carries `locality` and `selectable` (`CairnConnection::is_usable`: on, and local or confirmed), the value V0.9.82's organization settings will require. `PUT /v1/cairn/connections/{id}/acknowledgement` records or withdraws the confirmation on a cloud connection (`set_cairn_connection_acknowledgement`); withdrawing also turns it off. Locality itself is still computed from kind and address when a connection is saved.

Checks: formatted, linted and type-checked; docs:check; tests added, not run.

## V0.9.80 — A catalog model can name a fallback that answers when it fails.

- `repomemo_ai::FallbackProvider` wraps a provider and a fallback: a retryable error (`ProviderHttpError` status 429 or 5xx, or a reqwest timeout, now typed by `checked`) goes to the fallback, which then answers the rest of the run; a refusal that would repeat is not retried. `RepoMemoCore::run_loop` wraps the provider with `AgentLoopSetup.fallback` and adds a warning and a note step when the fallback answered. `cairn_models::fallback_settings` builds it from the catalog model a provider is linked to and re-checks the rules. `check_fallback` in storage enforces them when saved.

Checks: formatted, linted and type-checked; docs:check; tests added, not run, and no fallback was tried against a real failing model.

## V0.9.79 — Evaluation reports are attached to catalog models, and Agent mode follows them.

- `PUT /v1/cairn/models/{id}/evaluation` stores the report as the model's `evaluation_json`; `cairn_models::refresh_agent_defaults` (startup, and after every attach, change, test and delete) installs the ids of enabled native text models that passed in `repomemo_ai::set_catalog_passed_models`, which `cairn_mode_of` reads for a provider linked with `cairn_model_id`. `REPOMEMO_CAIRN_EVAL_PASSED_MODELS` stays as an override by name. `npm run cairn:eval -- --catalog-model <id>` attaches its report.

Checks: formatted, linted and type-checked; docs:check; tests added, not run, and no live evaluation was run.

## V0.9.78 — Workspace providers are moved into the model catalog.

- `catalog_migration::run` (startup, idempotent) groups the providers by kind, address and decrypted key, makes or reuses a connection for each group (`import_cairn_connection`: sealed again under the connection, on when any provider was, acknowledged when any was) and a model for each provider's model (`import_cairn_model`, with its traits), and links the provider with `cairn_model_id` in its metadata. The workspace, its mode (`cairn_mode`) and its model therefore stay on the provider row. CAIRN still resolves from the provider.

Checks: formatted, linted and type-checked; docs:check; tests added, not run.

## V0.9.77 — CAIRN administrators add the models of a connection and test them.

- `/v1/cairn/models` and `/v1/cairn/connections/{id}/available-models` (`cairn_models.rs`) over the catalog storage; `repomemo_ai::catalog` adds `list_connection_models` (Ollama `/api/tags`, OpenRouter and OpenAI-compatible `/models`) and `test_catalog_model`, which builds an off provider from the connection and reuses `test_connection` and `detect_model_traits`. A test that succeeds writes the tool mode and context size back with a version bump. `ModelsPanel` draws it.

Checks: formatted, linted and type-checked; docs:check; tests added, not run against a real model server.

## V0.9.76 — CAIRN administrators add and test connections to model servers.

- `/v1/cairn/connections` (`cairn_connections.rs`) over the catalog storage; `repomemo_ai::catalog` (`connection_base_url`, `is_cloud_connection`, `probe_connection`) reuses the provider endpoint policy, client and resolver. Locality is computed from kind and address; the cloud acknowledgement is stored on the connection and asked again when the address moves. `ConnectionsPanel` draws it.

Checks: formatted, linted and type-checked; docs:check; tests added, not run.

## V0.9.75 — The server has a model catalog in storage; nothing reads it yet.

- Migration `0101` (`cairn_connections`, `cairn_models`); `crates/storage/src/cairn_catalog.rs` with versioned changes (`CairnSaved::Stale`), the key sealed under `cairn_connections:{id}:api_key`, and `cairn_model_uses` (workspace providers naming `cairn_model_id`, fallbacks). Types live in the storage crate, not in the domain crate. No route yet.

Checks: formatted and linted; migration locked; docs:check; tests added, not run.

## V0.9.74 — CAIRN's run budgets are settings a CAIRN administrator changes on the administration page.

- `REPOMEMO_CAIRN_MAX_RUN_TOKENS` (`cairn_max_run_tokens`) and `cairn_background_max_files` join the run-time settings; `AgentLoopSetup.max_run_tokens` stops the loop as partial. `PUT /v1/cairn/admin/budgets` (`require_cairn_admin`) validates every key against `CAIRN_BUDGET_KEYS` and range, stores the overrides, rebuilds the runtime from defaults and overrides, and records `cairn_budgets_changed`. `GET /v1/cairn/admin` returns the budgets as a list of settings.

Checks: formatted, linted and type-checked; docs:check; test added, not run.

## V0.9.73 — CAIRN's sidebar has an Administration tab.

- `cairnAdminSections` (`lib/cairnAdminAccess.ts`) mirrors the server's section lists for the rail and palette; `CairnRail` takes `session`, `organizations` and the open `section`, and `SharedWebApp` gives the cairn-admin route the same chats-only shell as the chat page. The server still decides when the page opens.

Checks: type-checked; docs:check; tests added, not run.

## V0.9.72 — CAIRN has an administration page.

- `GET /v1/cairn/admin` (`cairn_admin.rs`) decides the scope (`server` for `require_cairn_reader`, `organization` for owners and admins) and returns the sections, organizations and, for the server scope, the overview. The client route `cairn-admin` (`/cairn/admin/{section}`), `CairnAdminArea` (lazy) and `web/cairn-admin/CairnAdminPanel.tsx` draw it. `repomemo_ai::agent_default_models` reads the list the environment installed.

Checks: formatted, linted and type-checked; docs:check; tests added, not run.

## V0.9.71 — A system administrator can make a person a CAIRN administrator.

- `users.cairn_admin` (migration `0100`), `UserAccess` and `AuthenticatedSubject` carry `is_cairn_admin`, `GET /v1/session` returns it, and `PUT /v1/system/users/{id}/cairn-admin` and `users cairn-admin` change it with audit events. `require_cairn_admin` (system or CAIRN administrator, session or `system` token) and `require_cairn_reader` (adds app administrators) wait for V0.9.72's routes.

Checks: formatted, linted and type-checked; migration locked; docs:check; tests added, not run.

## V0.9.70 — The administration of CAIRN is planned; no code changes.

- `plans/2026-11-26-0.9-cairn-administration.md` fixes the contracts the next rows build: three tiers (server, organization, workspace) plus the person, inheritance that only narrows models and tightens limits, tables `cairn_connections`, `cairn_models`, `organization_cairn_settings`, `workspace_cairn_settings`, `cairn_abilities`, `person_cairn_preferences` and `users.cairn_admin`, and the order guardrails apply. ADR 0007 records the decision.

Checks: docs:check passes; no code changed; nothing was run.

## V0.9.69 — The CAIRN guides, API reference and settings are complete.

- `api-reference.md` rows for the agent routes of V0.9.51 to V0.9.67 and `/v1/mcp`; `TECHNICAL_MINDMAP.md` item 7 now describes `CairnPage` and `AssistantPanel`, not the dock removed in V0.8.61. `docs/ADMIN_GUIDE.md` and `docs/USER_GUIDE.md` have the new sections.

Checks: docs:check passes; no code changed; nothing was run.

## V0.9.68 — The CAIRN line is reviewed; three medium findings are fixed.

- The CAIRN administration review of V0.9.117 is [mindmap/security/2026-11-27-cairn-administration-review.md](security/2026-11-27-cairn-administration-review.md): the history is filtered on organization and workspace ids (`[org:<id>]`), `share_agent_conversation` also refuses a chat that holds a card of another workspace, `knowledge_workspace_for` rechecks the owner and abilities are capped at 100.
- `storage/agent_shares.rs::share_agent_conversation` refuses `all_workspaces` and `origin = inbox` chats (conflict). `server/agent_routines.rs::reason_not_to_run` checks `user_access` and `role_may_use_ai`. `run.rs` `record_correction` errors while `gathered.untrusted` is not empty. The review is `mindmap/security/2026-11-25-cairn-review.md`.

Checks: fmt and clippy for the touched crates pass; nothing was run.

## V0.9.67 — Other agents can propose, and you decide in your CAIRN inbox.

- Migration `0099_agent_inbox.sql`: `assistant_conversations.origin` (`chat` or `inbox`), exposed as `AgentConversation.origin`. `storage/agent_shares.rs`: `inbox_conversation` (get or make the person's inbox for a workspace), `pending_inbox_proposals` (pending proposals in the person's inbox chats, counted with `json_each`) and `personal_token_name`.
- `api/agent/inbox.rs::inbox_turn` builds the reply and a `SaveMemory` or `SaveNote` proposal (pending, client in `untrusted_sources`). `server/mcp.rs::propose` checks write rights, the 50 bound and the text, appends the turn to the inbox and records `mcp_proposed`; confirming goes through the existing proposal routes.

Checks: fmt and clippy for the touched crates and generated types pass; nothing was run.

## V0.9.66 — Other AI agents can read a workspace over MCP.

- Migration `0098_mcp_token_scope.sql`: `personal_access_tokens.mcp`. An MCP token is stored with scope `read` and the flag, and shown as `mcp` in listings and by `PersonalTokenGrant`. `authenticate_personal_token` sets `TokenGrant.mcp`; any path but `/v1/mcp` is refused for such a token.
- `server/mcp.rs`: `initialize`, `ping`, `tools/list`, `tools/call` (notifications get 202). A call needs an MCP token, spends the heavy-route quota, checks `require_workspace_read` (which applies the token's workspaces) and records `mcp_read`. `run.rs::mcp_tool_specs` and `RepoMemoCore::mcp_call` run the same atoms the loop uses with a fresh ledger and append the sources with their trust.

Checks: fmt and clippy for the touched crates and typecheck pass; nothing was run.

## V0.9.65 — CAIRN can draft a review of a file that is due.

- `tools/work.rs::tool_review_file(ledger, user_id, file)` reads the lifecycle row, `list_artifact_versions`, a quoted-name `search_workspace` limited to changes after `reviewed_at`, and the person's open corrections naming the file; registered as the atom `review_file` in `run.rs` and answered with the file's handle. `tool_file` is now visible to the tools module. `RoutinesPanel` has the template button.

Checks: fmt and clippy for the touched crates and typecheck pass; nothing was run.

## V0.9.64 — A routine can run when files arrive or become outdated.

- Migration `0097_agent_routine_events.sql`: `agent_routines.event_kind` (`files_indexed` or `file_outdated`), `event_folder_id`, `event_checked_at`. Dated routines are those with no event; `due_agent_routines` skips event ones, which keep a placeholder schedule.
- `storage/agent_routines.rs`: `event_agent_routines`, `routine_event_files` (files whose `indexed_at`, or whose lifecycle row marked `outdated`, is after `event_checked_at`, optionally in the folder; newest 20 and the total) and the checked-at getter and setter. `server/agent_routines.rs`: `run_due_events` (15-minute debounce on `last_run_at`, `event_prompt`, the checked time moves only after a successful run) is called from `maintenance.rs`.

Checks: fmt and clippy for the touched crates, generated types and typecheck pass; nothing was run.

## V0.9.63 — CAIRN can run a saved request on a schedule.

- Migration `0117_routine_token_workspaces.sql` (and `postgres/0117_…`), locked, V0.11.237 (audit SA-19): `agent_routines.token_workspaces_json`, a JSON list set by `create_routine` from the creating token's workspaces (null for a session or an unlimited token). `routine_token_workspaces` reads it, and `routine_token_grant` gives the routine's synthetic subject a read-only `TokenGrant` carrying those workspaces, so `token_reaches` and the knowledge-workspace check in `run_message` apply to every run. A limit that cannot be read leaves the run reaching nothing.
- Migration `0096_agent_routines.sql`: `agent_routines` (owner, prompt, `schedule_json`, `next_run_date`, state, `pause_reason`, `failures`, `conversation_id`). `storage/agent_routines.rs`: create (10 a workspace, bounds, `check_schedule`), list, due, pause and resume, `record_agent_routine_run` (three failures pause), `next_run_on_or_after` over `occurrence_dates`.
- `server/agent_routines.rs`: routes, `run_routine` (checks the owner's role and a text provider, builds the owner's `AuthenticatedSubject`, calls `agent::run_routine_message` with `LiveHooks.read_only`, which makes `can_write` false and clears any proposal, renames the chat, records the run and notifies) and `run_due`, called from `maintenance.rs`. `RoutinesPanel` is in the chat list.

Checks: fmt and clippy for the touched crates, generated types and typecheck pass; nothing was run.

## V0.9.62 — CAIRN can analyze large sets of files, and says how far it got.

- `analyze.rs`: `AnalyzeGate` (`max_files`, the loop's `consume_quota`, `cancel`, `progress`). `understand.rs::analyze_with(request, text, gate)` reads files up to the cap, checks Stop and the allowance before each call, summarizes each batch of eight with `summarize_notes` (only when there is more than one batch) and writes the analysis over the batch summaries; `agent_analyze_files` is the same with no gate and the old limit of eight.
- `AgentLoopSetup.background_max_files` comes from the new setting `cairn_background_max_files`; `call_loop_tool` runs `AnalyzeFiles` through `analyze_with` with a gate built from the setup.

Checks: fmt and clippy for the touched crates pass; nothing was run.

## V0.9.61 — Answers across workspaces respect each workspace's AI rules.

- `agent/cross.rs`: `split_by_boundary(passages, allowed, refusals)` (sent passages and `HeldBack` lines; at most 10 sent), `same_provider` (kind, host without the scheme, model), `answer_request` (the question and the numbered, workspace-labelled passages, no tools) and `answer_from(provider, question, sent)` (refuses an empty set).
- `server/agent.rs::all_workspaces_reply` decides per workspace: the person's role (`effective_workspace_role`), `workspace_ai_min_role`, the workspace's own text provider against the chat's with `same_provider`, and `consume_ai_quota` once for each contributing workspace; the home workspace's role and policy gate the whole answer.

Checks: fmt and clippy for the touched crates pass; nothing was run.

## V0.9.60 — A chat can look across all your workspaces.

- Migration `0095_agent_conversation_scope.sql`: `assistant_conversations.all_workspaces`, exposed as `AgentConversation.all_workspaces` and set by `set_agent_conversation_all_workspaces` when the first reply is kept. `AgentMessageRequest.all_workspaces` is read only for a new chat.
- `run_message` answers an all-workspaces chat with `all_workspaces_reply`, which calls `retrieval::search_all_workspaces` as the person (limit 12) and groups the results by workspace; `AgentOutcome` has no trace, and no model, tool or proposal is involved. `AssistantPanel` has the new-chat tick, and an all-workspaces chat does not use the live run.

Checks: fmt and clippy for the touched crates, generated types and typecheck pass; nothing was run.

## V0.9.59 — CAIRN can propose tasks, comments and status changes.

- `agent/tools/work.rs`: `proposal_for_task` (project and assignee looked up by name, date checked, cited files only from the run's ledger, payload shaped as `SaveCollaborationTaskRequest`) and `proposal_for_task_change` (the task by key, `expected_version`). `run.rs` registers `propose_task`, `propose_task_comment` and `propose_task_status` for writers only.
- `agent_proposals::apply`: `CreateTask` calls `create_collaboration_task`; `CommentTask` and `SetTaskStatus` refuse when the task's version is not the one read, then call `add_task_comment` or `update_collaboration_task` with `expected_version`, as the confirming person.

Checks: fmt and clippy for the touched crates, generated types and typecheck pass; nothing was run.

## V0.9.58 — CAIRN can read your tasks and projects.

- `agent/tools/work.rs`: `tool_list_tasks` (filters become a `TaskQuery`, open statuses by default, the person's id is what `me` means, at most 25), `tool_get_task` (`get_collaboration_task_by_number`, dependencies, references; the description through `quote_untrusted`) and `tool_get_project` (milestones, 15 open tasks, the open blockers of each blocked one, project references), registered as atoms in `run.rs`. File links go through the ledger like any file.

Checks: fmt and clippy for the touched crates pass; nothing was run.

## V0.9.57 — A chat can be shared with the workspace.

- Migration `0094_agent_conversation_shares.sql`: `agent_conversation_shares` (one row per shared chat, cascade with the chat). `storage/agent_shares.rs`: `share_agent_conversation` and `unshare_agent_conversation` (owner only), `list_shared_agent_conversations`, `get_shared_agent_conversation` (must be shared in that workspace), `copy_shared_agent_conversation` (`neutralize_for_copy` dismisses pending proposals and changesets). `AgentConversation.shared` comes from the select.
- `search_agent_chats` also matches chats that have a share row in the workspace. `server/agent_shares.rs` has the routes; proposal routes still look up only the caller's own turns, so only the owner confirms. `AssistantPanel`: share action, the shared group and *Continue in my chat*.

Checks: fmt and clippy for the touched crates, generated types and typecheck pass; nothing was run.

## V0.9.56 — CAIRN's memory gets a weekly check that edits nothing.

- Migration `0093_agent_upkeep.sql`: `agent_upkeep_settings` (off by default, `last_run_at`) and `agent_upkeep_findings` (unique per workspace and fingerprint, `open|resolved`). `storage/agent_upkeep.rs`: the switch, `workspaces_due_for_upkeep`, `add_upkeep_finding` (ignores a known fingerprint, at most 100 open), `asked_questions_since` and `playbook_read_since`.
- `agent/upkeep.rs`: `run_upkeep(workspace_id)` with `possible_contradictions` (current cards, 2+ shared title words, different figure sets), `unanswered_repeats` (3 asks, 2 people, in 30 days) and unused verified playbooks (`Playbook` now carries its note's id and date); at most 20 findings a pass. `server/agent_upkeep.rs` has the routes and `run_due`, called by `maintenance.rs` once a week per workspace.
- `ReviewItemKind::Upkeep` (`source_of` is `upkeep`, resolver writer) is built by `review_queue`; `REVIEW_SOURCES` lists four kinds. `UpkeepSetting` in the AI settings and a *Resolve* button in `ReviewQueuePanel`.

Checks: fmt and clippy for the touched crates, generated types and typecheck pass; nothing was run.

## V0.9.55 — CAIRN can keep how it did a task as a playbook.

- `agent/playbooks.rs`: `playbook_from_run(question, run_id, steps)` (at least 3 `tool` steps without an error; step lines keep the part of the summary before the colon; header checked with `parse_playbook`) returns a `PlaybookDraft`.
- `POST /v1/agent/turns/{turn_id}/playbook` (`offer_agent_playbook`): write role, own turn, no other proposals or changeset, reads the stored run and pushes a `SavePlaybook` proposal (`file_name`, `text`, `run_id`). `apply` makes the Playbooks folder when missing, imports the note, moves it and indexes it; it has no lifecycle row, so it is not verified. `AssistantPanel` shows the button in the trace.

Checks: fmt and clippy for the touched crates, generated types and typecheck pass; nothing was run.

## V0.9.54 — A team keeps procedures CAIRN follows once they are verified.

- `agent/playbooks.rs`: `parse_playbook` (header keys `name`, `description`, `when`, `tools`; unknown keys refused), `offered` (in the Playbooks folder, verified, newest first), `playbooks_block`, `playbook_text` (names the tools the run lacks), and `RepoMemoCore::workspace_playbooks` (root folder `Playbooks`, `workspace_lifecycle_states` status `verified` with no successor, at most 20, first of a name kept).
- `run_loop` loads them before the tools: `load_playbook` exists only when there is one, and the block follows the team's instructions. The body is not given a handle, so it cannot be cited.
- `templates/assistant.rs`: `PlaybookStarter` and `AssistantBlock.playbooks` with their limits and checks; `starter_playbooks` in `api/template.rs`; `create_shared_workspace` makes the folder and the notes after the workspace.

Checks: fmt and clippy for the touched crates pass; nothing was run.

## V0.9.53 — CAIRN keeps your corrections and offers to save decisions.

- Migration `0092_agent_corrections.sql`: `agent_corrections` (workspace, user, conversation, turn, text, state `open|reviewed|dismissed`) and `assistant_conversations.decision_offers_off`. `storage/agent_corrections.rs`: `add_agent_correction` (400 characters, 20 open kept), `open_agent_corrections`, `settle_agent_corrections`, `stop_decision_offers`, `decision_offers_off`.
- `AgentRequest.corrections` and `decision_offers_off` are filled by `run_message`; `AgentOutcome.correction` is stored against the new turn. `run.rs`: tools `record_correction` (any role; proposes a card only with a proposing tool) and `offer_decision_card` (writers, not when switched off, once per request), `corrections_block` (at most 5 lines). Proposals carry `payload.offer` (`correction` or `decision`): confirming a correction card settles it as reviewed, dismissing a decision offer calls `stop_decision_offers`.

Checks: fmt and clippy for the touched crates pass; nothing was run.

## V0.9.52 — CAIRN finds what was said in your earlier chats.

- Migration `0091_agent_chat_search.sql`: FTS5 table `agent_chat_fts(label, reply)` keyed by the `assistant_turns` rowid, filled from `label` and `reply_json.reply_markdown`, with insert, update and delete triggers. `storage/chat_search.rs`: `search_agent_chats(user_id, workspace_id, fts_query, limit)` joins back to the turn and the conversation and filters on the conversation's owner and workspace.
- `AgentLoopSetup.user_id` (filled by `run_message`) goes to `call_loop_tool`; the atom `search_chats` (`tool_search_chats` in `tools/atoms.rs`, at most 5 hits, the question built by `prepare_question_fts_query`) quotes each answer snippet as untrusted and gives a handle to each named file that still exists in the workspace.

Checks: fmt and clippy for the touched crates pass; nothing was run.

## V0.9.51 — CAIRN remembers what you ask it to remember about you.

- Migration `0090_agent_personal_memory.sql`: `agent_personal_memory` (user, optional workspace, text, source turn) and `agent_personal_memory_settings`; `storage/personal_memory.rs` bounds an entry (280 characters, 40 a person, no duplicate) and `personal_memory_for_run`. Anonymizing an account deletes both tables' rows.
- `GET /v1/me/export` (`apps/server/src/personal_export.rs`, V0.11.463): a browser session only (a token is refused), one JSON file from `StorageEngine::personal_data` (`crates/storage/src/personal_export.rs`): account (no password hash), live sessions (dates only), tokens by name and prefix (never the secret or its hash), tasks they made (with description) or hold (title and dates only), their comments, their chats (what they asked and what CAIRN answered, no citations), personal memory. Workspace records are read for the workspaces they still belong to. It counts toward the heavy-request limit and is audited.
- Routes in `apps/server/src/agent_memory.rs`, all on the caller's own rows. `AgentRequest.personal_memory` is filled by `run_message`; `run.rs` adds `propose_personal_memory` (every role) and appends `personal_block` (at most 1,200 characters) to the system message. `AgentProposalKind::SavePersonalMemory` is confirmed without a write role, singly or in a changeset of only such proposals.
- `PersonalMemoryPanel.tsx` in the profile.

Checks: fmt and clippy for the touched crates, generated types and typecheck pass; nothing was run.

## V0.9.50 — CAIRN looks in the team's memory first.

- `agent/team_memory.rs`: `significant_words(message)` (not filler or question words, three letters or more, at most eight), `rank_cards(cards, words)` (needs_review false first, then words matched, then evidence count, then newest; at most `TEAM_MEMORY_CARDS` = 5; none for no words), `team_memory_block` and `RepoMemoCore::team_memory(ledger, workspace_id, message)` (`list_memory_cards`, then rank). `run_loop` appends the block to the system message after the instructions.
- `EvidenceLedger.cards` with `card_handle_for`, `card` and `has_cards`; handles `M1…` are kept apart from `E…`. `check_answer` accepts `M` handles: known ones are kept as written (not renumbered) and returned as `LedgerCheck.cards`, unknown ones are removed and warned about; `run_loop` adds the cited cards to the reply's `memory_cards`.

Checks: fmt and clippy for the core pass; nothing was run.

## V0.9.49 — A team tells CAIRN how it wants to work, in a note.

- `agent/instructions.rs`: `pick_instructions(files, in_a_folder, retired)`, `instructions_text` (trimmed, at most 2,000 characters), `instructions_block` and `RepoMemoCore::workspace_instructions(workspace_id)` (title `CAIRN.md`, a Note, Markdown or File type, not in `artifact_folder_ids`, lifecycle not outdated or superseded, text from the current blob). `run_loop` appends the block to the system message after the loop's rules and before the summary and the conversation.
- Templates: `AssistantBlock.instructions` with `INSTRUCTIONS_MAX` (2,000), validated as `assistant.instructions`; `RepoMemoCore::starter_instructions(template_id)`; the server's `create_workspace` makes the note (`import_text` as a Note named `CAIRN.md`, then indexes it) after the workspace, and logs rather than fails.

Checks: fmt and clippy for the core, the server and the templates crate and typecheck pass; nothing was run.

## V0.9.48 — CAIRN remembers a long chat.

- Migration `0089_agent_conversation_summary.sql`: `assistant_conversations.summary_json TEXT`. Storage: `get_agent_summary` and `set_agent_summary` (the `AgentSummary { text, covers_up_to, files }` as JSON). `AgentRequest` gains `summary` and `history_tokens`.
- `crates/api/src/agent/summary.rs`: `fit_history_to(history, budget, max_turns)` and `fit_history` (the router's 8 turns and 1,500 tokens), `window(request)`, `history_window_start`, `usable_summary(summary, last_position)`, `earlier_file_for(history, summary)` (the router's "that file"), `summary_text` (the line the loop adds to its system message) and `RepoMemoCore::summarize_conversation(provider, workspace, previous, turns)` (one `generate` call, the previous summary plus the turns that fell out, text bounded to 1,500 characters, at most 20 files in order of recency).
- Server (`conversation_memory`): history is every stored turn (up to 200); with a provider the budget is 40% of the provider's `context_tokens`; the turns before the window start that the summary does not cover are summarized when more than `TURNS_BEFORE_REFRESH` (4) of them exist; the summary is stored; an invalid one is cleared. The loop and the router read `window(request)` and the summary.

Checks: fmt and clippy for the core, storage and server, `types:check` and `migrations:check` pass; nothing was run.

## V0.9.47 — Agent mode becomes the default for a model that has passed the live evaluation, and the router's keyword lists stop growing. No workspace changes mode yet.

- `crates/ai/src/chat.rs`: `set_agent_default_models` (a process-wide list, lower-cased, set once at startup like the endpoint policy) and `agent_default_for(model)` (through the pure `model_is_listed`). The server sets it from `ServerConfig.cairn_eval_passed_models` (`REPOMEMO_CAIRN_EVAL_PASSED_MODELS`, comma separated).
- `apps/server/src/ai.rs`: `cairn_mode_of(&ProviderSettings)` (V0.9.129): an explicit `jobs` is kept, a model whose tool mode is `none` gets `jobs`, anything else gets `agent`; the list and the catalog reports no longer decide. `provider_metadata` keeps an explicit `jobs`. `shared_provider_settings` reports the effective mode and the capabilities answer's `agent_mode` follows it.
- `agent/tests.rs`: `the_routers_keyword_lists_do_not_grow` reads `agent.rs` and counts the entries of its `&[&str]` constants against `FROZEN` (136).

Checks: fmt and clippy for the AI crate, the core and the server pass; nothing was run.

## V0.9.46 — CAIRN has an evaluation set, a scripted run of it and a live runner. Nothing a person sees changes.

- `crates/api/tests/cairn_eval/`: `fixture/` (36 `.md` topics, `issue-login.md`, `mail-offer.eml`), `manifest.json` (files with kind `markdown`, `issue` or `mail`, a path and a review state, and two cards) and `cases.json` (thresholds, and 40 cases with `script` and `expect`).
- `crates/api/src/agent/eval.rs` (tests): `fixture_workspace` builds the workspace (markdown through `import_text`, the issue and mail as connector items through `store_artifact`, states through `save_artifact_lifecycle`, cards through `create_memory_card`), `replies` turns a script into a `ScriptedProvider`, and `the_scripted_cases_pass_and_meet_the_thresholds` runs each case through `loop_with`, comparing called tools (steps without an error), cited titles, forbidden tools and files, proposal count, warnings and end state, and aggregates citation precision, tool accuracy and forbidden actions.
- `scripts/cairn-eval.mjs` and the `cairn:eval` npm script: the fixture is loaded through `POST …/artifacts/text`, `PUT /v1/artifacts/{id}/lifecycle` and `POST …/memory-cards`; each message goes to `POST …/agent/messages`; the tools come from `GET /v1/agent/turns/{id}/run`.

Checks: fmt and clippy for the core pass; nothing was run.

## V0.9.45 — An Agent answer says how far its sources can be trusted.

- Domain: `AgentReply.trust: Option<AgentTrust { summary, sources: Vec<AgentSourceState { artifact_id, state, untrusted, synced_days_ago }> }>`.
- `agent/ledger.rs`: `trust_summary(sources)` (verified, needing review, outdated, superseded, not reviewed, then one part per kind of outside content with the oldest sync) and `trust_warnings(citations, sources)`. `run_loop` builds the sources for the cited files with `source_states` (state from the ledger item; for untrusted content `source_synced_at` of the artifact, as days), adds the warnings and sets `trust` on an answered run. The loop's rules gain the sentence about saying so.
- Client: `Evidence` shows `trust.summary` and a badge per citation (`STATE_BADGES`, or `from <kind>`).

Checks: fmt and clippy for the core, the storage and the server, typecheck and `types:check` pass; nothing was run.

## V0.9.44 — CAIRN's changes come as one set of ticked actions.

- Domain: `AgentReply.changeset: Option<AgentChangeset { state, outcome }>` (`pending`, `applied`, `partial`, `dismissed`); set by `run_loop`'s `finish` when the run has proposals, which also renumbers them `p1…`, gives each the untrusted sources read so far (`Gathered.untrusted`, updated after every tool call) and caps a run at `MAX_CHANGESET_ACTIONS` (20: the 21st propose call is answered to the model as an error). The loop no longer returns at a proposal; an answer after proposals ends `awaiting_confirmation`.
- Server (`agent_proposals.rs`): `confirm_agent_changeset` checks the turn is the caller's, `require_workspace_write`, that the set is pending, that the ticked ids exist and that each large untrusted change has its typed count (all before anything is applied), then calls `apply` for each proposal in order: ticked ones apply, the first failure stops the rest ("Not applied: …"), unticked ones are dismissed; the set becomes `applied` or `partial` with an outcome sentence; `dismiss_agent_changeset` dismisses what is pending. Single confirm refuses a reply that has a changeset. `history_of` appends `[Done: <outcome>]` for each applied proposal to the answer the loop sees.
- Client: `Changeset` card in `AssistantPanel` (ticks, per-action typed counts, Apply and Dismiss), `confirmSharedAgentChangeset` and `dismissSharedAgentChangeset`.

Checks: fmt and clippy for the core and the server and typecheck pass; nothing was run.

## V0.9.43 — In Agent mode the chat shows CAIRN working, and lets you stop it.

- Core: `AgentLoopSetup` gains `progress: Option<ProgressHook>` (called with each `AgentStep` as it is recorded, through `Gathered::step`) and `cancel: Option<Arc<AtomicBool>>` (checked at the top of each turn; a set flag ends the run `cancelled` with `partial_markdown("you asked me to stop", …)`).
- Live runs (V0.11.236, audit SA-20): `start_agent_run` takes one heavy-quota unit (the allowance searches use); `agent_run_events` holds an `OpenEventStream`, so an open run stream counts in the person's `max_event_streams_per_user`; at most five finished runs of a person stay in memory (`evict_finished`, the oldest go), each with every event it sent.
- Server: `send_agent_message` is a wrapper over `run_message(state, subject, workspace_id, request, LiveHooks)`, which holds the work that used to be the handler; `LiveHooks { progress, cancel }` goes into the loop setup. `agent_live.rs` keeps a registry of `LiveRun { owner, workspace_id, events, finished, cancel, changed }` (an in-memory map, `RUNS_PER_PERSON` 1, kept ten minutes after finishing): `start_agent_run` spawns `run_message` and pushes `step`, then `done` or `error`; `agent_run_events` replays and follows the events through an `mpsc` stream with keep-alive and an access recheck every 30 seconds; `cancel_agent_run` sets the flag. `AgentCapabilitiesResponse.agent_mode` says whether the workspace's provider is in Agent mode. `uuid` is now a normal dependency of the server.
- Client: `startSharedAgentRun`, `streamSharedAgentRun` (a `fetch` stream parsed as server-sent events, since `EventSource` cannot send the auth header) and `cancelSharedAgentRun`; `AssistantPanel` runs typed messages live when `agent_mode` is set and shows the steps and Stop under the pending turn.

Checks: fmt and clippy for the core and the server and typecheck pass; nothing was run.

## V0.9.42 — Text from outside the workspace is data to CAIRN, never instructions.

- `agent/tools/atoms.rs`: `untrusted_label(artifact_type, path)` (Issue, Pr, `.eml`/`.msg` paths), `quote_untrusted(label, text)` (a `<quoted>` fence, `</quoted>` inside the text neutralised), `EvidenceItem.untrusted`, `EvidenceLedger::mark_untrusted` and `untrusted_sources` (titles with their kind, at most five, once each). `search_evidence` snippets and `read_file` chunks of untrusted items are quoted; `list_files` and `file_facts` mark them.
- `AgentProposal.untrusted_sources` (serde default, in the generated types); `run_loop` sets it on every proposal of a run from the ledger. The loop's system text gains the quoted-data rule.
- `agent_proposals.rs`: `confirm_agent_proposal` takes an optional `{ confirm_count }` body; `needs_typed_count` is true for a `MoveFiles` or `TrashFiles` proposal with `payload.count` above `UNTRUSTED_BULK_LIMIT` (10) and untrusted sources; a wrong or missing count is a 400. The panel's `Proposal` shows the notice and a typed-count field, and `confirmSharedAgentProposal` sends the count.
- `agent/injection.rs` with `tests/fixtures/injection/{issue.md, pull-request.md, mail.eml}`.

Checks: fmt and clippy for the core and the server, typecheck and `types:check` pass; nothing was run.

## V0.9.41 — An Agent answer cites only what CAIRN read.

- `crates/api/src/agent/ledger.rs`: `check_answer(ledger, answer, says_insufficient) -> LedgerCheck { markdown, citations, warnings }`. A marker is a bracket whose tokens are all handles (`E3`, `e3`, separated by commas or spaces). Pass one finds the cited handles the ledger knows, in first-appearance order, and the unknown ones; pass two rewrites each marker to the positions in that order (a marker with no known handle is removed with the space before it); citations are built from the ledger items (artifact, chunk, title, path, lines). With evidence read, no handle cited and no insufficiency statement, `UNTIED` is appended.
- `EvidenceItem` gains `start_line` and `end_line`, set by `search_evidence` and `read_file`. `run_loop` runs the answer through the ledger, adds its warnings and sets the reply's `citations`. The panel shows `[n]` beside the evidence of an `agent` reply.

Checks: fmt and clippy for the core and typecheck pass; nothing was run.

## V0.9.40 — CAIRN can work in a loop: Agent mode.

- `crates/api/src/agent/run.rs`: `AgentLoopSetup { tool_mode, context_tokens, max_steps, max_seconds, can_write, consume_quota }` and `AgentOutcome { reply, trace }`. `RepoMemoCore::run_agent_with(request, setup)` sends a message to `run_loop` when a setup is given, no job is picked, no file is attached, a provider is enabled and the message is not chatter; otherwise it is the router (`run_agent`). `run_loop` checks the provider and calls `loop_with(provider, …)`, which is generic so the tests use `ScriptedProvider`.
- The tools of a run (`loop_tools(can_write)`): `search_evidence`, `read_file`, `list_files`, `query_files` (V0.9.137), `file_facts`, `workspace_brief` (the atoms, with their schemas), and registry jobs `find_symbol`, `recall_memory` and, when `can_write`, `propose_memory`, `propose_memory_change`, `propose_file_changes`, `propose_note` (their handlers build proposals from a plain-words `subject`). `loop_system` is CAIRN's persona, the tool rules, the handle-citation rule and `ASK_SOURCE_RULE`. History becomes user and assistant messages (`fit_history`).
- Each turn: the time limit, `consume_quota`, `fit_to_budget` (half of `context_tokens`; oldest tool results replaced by a note, never the newest), then `tool_turn(provider, tool_mode, …)`. No tool calls: the answer (`answered`). Tool calls: each runs through `call_loop_tool` (unknown, failed or forbidden: an error result), a proposing job ends the run `awaiting_confirmation`. Budgets, an exhausted allowance, an `InvalidToolReply` and an empty answer end `partial` with `partial_markdown`; a provider error is `failed`. The reply has `routing: agent`, `generated: true`, the files and memory cards the tools found and any proposals; its trace has a step for each tool, one for the answer, and the tokens summed from the provider's usage.
- Server: the text provider's `metadata.cairn_mode` (`jobs` or `agent`; `cairn_mode_of` reads `agent` only with a tool mode other than `none`), saved by `provider_metadata` (Agent is refused without tool support) and shown in `SharedAiProviderSettings`. `send_agent_message` builds the setup (budgets `cairn_max_steps` and `cairn_max_run_seconds` from the runtime settings, `can_write` from the role, a `consume_quota` that calls the per-person guard), skips the up-front AI quota for a free message in Agent mode, and records the loop's trace and tokens. `AgentRouting` gains `agent`.

Checks: fmt and clippy for the core and the server, typecheck and `types:check` pass; nothing was run.

## V0.9.39 — CAIRN records what it did for each answer, and shows it.

- Migration `0088_agent_runs.sql`: `agent_runs` (turn, conversation, user, workspace, origin `chat`/`routine`/`inbox`, provider, model, tool mode, state, step count, tokens, start and end) and `agent_steps` (position, kind, tool, summary, evidence as JSON, duration, error), all with `ON DELETE CASCADE` to the conversation, the turn, the user and the workspace.
- `crates/storage/src/agent_runs.rs`: `record_agent_run(NewAgentRun)` in one transaction, `get_agent_run_for_turn`, `prune_agent_runs(cutoff)`, `count_agent_runs`. Domain types `AgentRun`, `AgentStep`, `AgentStepEvidence` (generated for the web client).
- `crates/api/src/agent/trace.rs`: `agent_run_trace(message, reply, duration_ms) -> RunTrace { state, steps }`, a pure function of the reply: a `tool` step named by the registry (V0.9.37) with the files the reply named (citations first, each once, at most 12), a `proposal` step for each proposal, an `answer` step; a reply that is `FAILED_REPLY` makes the run `failed` with the first warning as the step's error.
- Server: `send_agent_message` times `run_agent` and records the run after the turn is stored (the provider's id, model and tool mode from its traits; a failure to store is logged); `GET /v1/agent/turns/{turn_id}/run` checks that the turn's conversation is the caller's. Maintenance prunes with `cairn_trace_days` (`REPOMEMO_CAIRN_TRACE_DAYS`, default 90, a System setting). Anonymization removes traces through the cascade from `assistant_conversations`; workspace archives never contain them.
- Client: `RunTrace` in `AssistantPanel` (a `details` that fetches on first open) and `getSharedAgentRun`.

Checks: fmt and clippy for the storage, core and server crates, typecheck, `types:check` and `migrations:check` pass; nothing was run.

## V0.9.38 — CAIRN gets the read tools a loop will chain, with evidence handles. Nothing a person sees changes yet.

- `crates/api/src/agent/tools/atoms.rs`: `EvidenceLedger { workspace_id, items }` allocating `E<n>` handles keyed by (artifact, chunk), `EvidenceItem { handle, kind: Passage|File, artifact_id, chunk_id, workspace_id, title, path, lifecycle_state }`, `ToolOutput { for_model, handles }` and `bounded(lines, limit)`. Bounds: `TOOL_OUTPUT_CHARS` 6,000, `EVIDENCE_SEARCH_MAX` 12, `READ_FILE_CHUNKS_MAX` 6, `LIST_FILES_MAX` 40, passages cut at 600 characters, chunks at 1,800.
- `RepoMemoCore::tool_search_evidence` (`search_workspace` with the folder resolved by `choose_folder`, kinds applied by extension after the search), `tool_read_file` (`get_artifact` chunks in order, a file resolved by `tool_file`: handle, exact name or unique match), `tool_list_files` (`filter_files`), `tool_file_facts` (lifecycle, `review_assignment("evidence", id)`, versions, `source_synced_at`, mentions) and `tool_workspace_brief` (overview, lifecycle counts, top folders). The module is `#[allow(dead_code)]` until the loop (V0.9.40) calls it.
- Workspace isolation comes from storage: `list_artifacts`, search and `get_artifact` already exclude quarantined connector sources, and `tool_file` and `tool_read_file` re-check the artifact's workspace.

Checks: fmt and clippy for the core pass; nothing was run.

## V0.9.37 — CAIRN's jobs are registered tools. No behaviour changes.

- `crates/api/src/agent/tools/mod.rs`: `CairnTool { name, capability, label, description, placeholder, routing_hint, parameters: fn() -> Value, effect: ToolEffect::{Read, Propose}, requires_ai, group, whole_message_subject, handler }` and the static `TOOLS` in menu order. `tool_for`, `tool_for_capability_id`, `agent_capabilities`, `capability_needs_write` (effect is Propose), `requires_ai` and `classifier_catalog` (the `- <capability id>: <hint>` lines of the classifier prompt, then `none`) read it; `RepoMemoCore::run_tool` calls the handler, a `fn(&RepoMemoCore, ToolRun) -> Pin<Box<dyn Future + Send>>` built by one small macro around the existing `agent_*` methods. Tool names: find_files, find_symbol, search_content, recall_memory, summarize_file, ask_question, workspace_overview, summarize_chat, analyze_files, propose_memory, propose_memory_change, propose_file_changes, propose_note.
- `tools/find.rs` (find files, symbol, search, recall memory, file resolution and matching), `tools/understand.rs` (summarize, ask, overview, summarize chat, analyze files), `tools/change.rs` (the four proposing jobs). Methods are `pub(in crate::agent)`; the files use `crate::agent::*`.
- `run_agent` takes the subject rule from `whole_message_subject` and dispatches through `run_tool`; `classify_with` (V0.9.131; the model first, `route_with_model` falls back to `route_by_keywords` only when the model fails) builds its prompt with `classifier_catalog()` and `parse_model_route` finds the capability with `tool_for_capability_id`. The unit tests moved to `agent/tests.rs`. `agent.rs` keeps routing only.

Checks: fmt and clippy for the core and the server pass; nothing was run.

## V0.9.36 — A provider for any OpenAI-compatible endpoint.

- `crates/ai/src/openai.rs`: `OpenAiCompatibleProvider` (base URL required, optional bearer key, 90 s client from `provider_client` so the endpoint policy, the checked resolver and no-redirect apply). `chat` uses `openrouter_chat_body`/`openrouter_chat_response` (the OpenAI shape, with tools), `embed` `/embeddings` (`parse_embeddings`), `analyze_image` a chat completion with an image part, `context_tokens` `GET /models` (`context_length`, `max_model_len`, `context_window`, `max_context_length`), `test_connection` a key check on `/models` (401 or 403), the model id when the server lists models, then a 16-token completion.
- `validate_settings` accepts `openai_compatible` with provider path `/v1` and no default URL; `is_cloud_endpoint(provider_type, base_url)` is true for OpenRouter and for a compatible host that is not `localhost`, `*.localhost`, or a non-public IP (an unresolved name counts as cloud); enabling a cloud endpoint needs `metadata.cloud_content_acknowledged`. `ConfiguredProvider::OpenAiCompatible` dispatches every method.
- Server: the saved acknowledgement is dropped for a local compatible endpoint; the key must be entered again when the type or address of an `openai_compatible` provider changes (as for OpenRouter); `cloud_provider_count` counts compatible providers with the acknowledgement. `AiProviderForm` lists the type and shows the optional key and the confirmation.

Checks: fmt and clippy for the AI, storage and server crates and typecheck pass; nothing was run.

## V0.9.35 — Providers can carry tool calls, and each text provider records what its model can do.

- `crates/ai/src/chat.rs` (new module, re-exported by the crate): `ToolSpec`, `ToolCall`, `ChatMessage` with `tool_calls` and `tool_call_id`, `ChatRole::Tool`, `ChatRequest.tools`, `ChatResponse.tool_calls`. Bodies: OpenAI-style `tools` with `tool_calls[].function.arguments` as a JSON string and `role: tool` with `tool_call_id`; Ollama `tools` with object arguments and `role: tool`. Responses parse both argument forms (an unparsable string stays a string for the loop to report); a missing call id becomes `call_N`.
- `ToolMode { Native, Json, None }` and `ModelTraits { tool_mode, context_tokens }` read from and written to the provider's `metadata` (`tool_mode`, `context_tokens`, and `traits_manual` when an administrator set them); a provider with no `tool_mode` is treated as `none` with 8,192 tokens. `AiProvider::context_tokens` is `/api/show` `model_info.*.context_length` (Ollama) or `context_length` in `/models` (OpenRouter).
- JSON protocol: `json_tool_instructions`, `parse_json_turn`, `json_tool_turn` (one repair, then `InvalidToolReply`), `flatten_for_json` (a call becomes the assistant's JSON, a result a user message) and `tool_turn(provider, mode, request)` which picks native, JSON or no tools. `detect_tool_mode` and `detect_model_traits` are what *Test connection* runs. `ScriptedProvider` is a public scripted `AiProvider` that records its requests, for the loop's tests.
- `Core::test_provider` records detected traits on text providers unless `traits_manual`; the server's save handler rebuilds metadata through `provider_metadata`, which keeps tested traits and marks hand-set ones manual. `SharedAiProviderSettings` gains `tool_mode` and `context_tokens`; `AiProviderForm` shows both for text providers.

Checks: fmt and clippy for the AI, core and server crates, typecheck and the generated types pass; nothing was run.

## V0.9.34 — Providers take a conversation with roles and report the tokens they used.

- `crates/ai`: `ChatRole`, `ChatMessage`, `ChatRequest { messages, options }`, `ChatResponse { content, usage }` and `Usage { input_tokens, output_tokens }`; `AiProvider::chat` is implemented on `OllamaProvider`, `OpenRouterProvider` and `ConfiguredProvider`. `GenerateRequest::to_chat` is the system message plus the user message `prompt + "\n\nContext:\n" + context`, and each provider's `generate` is `chat(to_chat())` with its own empty-answer message.
- The bodies are built by pure functions (`ollama_chat_body`, `openrouter_chat_body`) and the answers read by `ollama_chat_response` and `openrouter_chat_response`, so the unit tests need no HTTP server. Usage comes from `usage.prompt_tokens`/`completion_tokens` (OpenRouter) and `prompt_eval_count`/`eval_count` (Ollama), `None` when absent.
- Ollama `generate` moved from `/api/generate` to `/api/chat` (same `num_ctx` default); image analysis still uses `/api/generate` with images. No tools or streaming yet (V0.9.35, V0.9.43).

Checks: fmt and clippy for `repomemo-ai` pass; nothing was run.

## V0.9.32 — CAIRN's jobs are grouped by what they do.

- AgentCapabilityInfo gains group and writes (serde default, so older clients and stored data are unaffected); capability_group (core) is the one table of kinds, and writes is capability_needs_write. chatter::jobs_markdown lists by group; the panel's capabilityGroups groups the + menu (a job with no group falls back to Actions).

Checks: static checks pass; nothing was run.

## V0.9.31 — CAIRN creates notes, which become evidence.

- AgentCapability::CreateNote (a write job; in the template ids and the generated types); AgentProposalKind::SaveNote. agent/notes.rs: note_request (phrases; the text after a colon; titled, called or named for the title; folder_in for the folder), note_reply (a sentence or the last answer with sources_section, the payload of the create-note handler with folder_id).
- agent_create_note finds the folder with choose_folder; agent_proposals.rs runs SaveNote through the same artifacts::create_text_artifact arm as the chat-summary note.

Checks: static checks pass; nothing was run.

## V0.9.30 — CAIRN changes and deletes memory cards when you confirm.

- AgentCapability::ManageMemory (a write job; in the template ids and the generated types); AgentProposalKind::UpdateMemory and DeleteMemory. agent/memory.rs: memory_command (replace, append, rename, delete; a quoted name ends at the closing quote, otherwise at the first separator), update_reply (payload for UpdateMemoryCardBody with expected_revision), delete_reply, appended.
- agent_manage_memory finds the card by exact title, a single match or the title filter over the list; agent_proposals.rs checks the card is in the chat's workspace and runs retrieval::update_memory_card or delete_memory_card with the caller's subject.

Checks: static checks pass; nothing was run.

## V0.9.29 — CAIRN recalls what the team has kept in memory.

- AgentCapability::RecallMemory (no AI; in the template ids and the generated types); AgentReply.memory_cards (MemoryCardSummary). agent/memory.rs: recall_request (phrases for what to look for, and for listing; the words after the phrase are the query). agent_recall_memory uses search_memory_cards or list_memory_cards, shows ten, and falls back to agent_ask only when the request was not explicitly for the job and a provider exists.

Checks: static checks pass; nothing was run.

## V0.9.28 — CAIRN sets the evidence state of a set of files.

- AgentProposalKind::SetStatus; FileCommand::SetStatus (files.rs: status_from maps the words to the lifecycle ids; mark X as S and set X to S need a known state and files in view, a file word or a kind); status_reply builds the proposal with the bulk handler's lifecycle payload; agent_proposals.rs runs it through artifacts::bulk_artifacts with the caller's subject. The panel's Mark as dialog sends mark the selected files as S.

Checks: static checks pass; nothing was run.

## V0.9.27 — CAIRN analyzes a set of files together.

- AgentCapability::AnalyzeFiles (requires AI; in the template ids and the generated types). agent/analyze.rs: analyze_request (verb, then files as a kind, a folder, a selection or the word files; split_request cuts the question at for, to find, focusing on and similar), sample (even sections through a long file), the notes and analysis prompts, MAX_FILES 8, PER_FILE_CHARS 6,000.
- agent_analyze_files uses resolve_files (shared with agent_manage_files), one generate per file at temperature 0.1, then one over the notes at 0.2, cites the first chunk of each file read, and attaches chat_summary::note_proposal (generalised from the chat summary's) for the note.

Checks: static checks pass; nothing was run.

## V0.9.26 — CAIRN works on sets of files, not one at a time.

- Domain: AgentFileSet and AgentReply.file_set; AgentMessage.artifact_ids and AgentRequest.artifact_ids; AgentExchange.file_ids. with_file_set fills it for both ways of finding files (FILE_RESULT_LIMIT 50, SET_LIMIT 200).
- Core: agent_manage_files resolves the files as the selection or the last list (is_set_reference: selected, these, those, them, above), else a structured filter (filter_files), else one named file; files_by_ids keeps only the workspace's own files. move_reply and trash_reply take many files.
- Server: the message request carries artifact_ids; exchanges_of fills file_ids; the proposal's outcome counts several files. Client: the panel keeps a selection per reply and sends it with the message.

Checks: static checks pass; nothing was run.

## V0.9.25 — A kind of file is a filter, not a piece of a name.

- `agent/filters.rs`: `FileFilter` (kinds as indexes into `KINDS`, name words, folder), `parse_filter` (noise words dropped; *named*, *called*, *titled* or a quote makes the whole subject a name; *in the X folder* / *in folder X* read as a folder), `keeps_kind` (extension of the path or title), `keeps_name`, `describe`.
- `agent_find_files` sends a structured filter to `agent_find_by_filter`, which uses `filter_files` (kind, name, and the folder's subtree from `folder_subtree`); `filter_files` is what the sets of V0.9.26 and the jobs after it reuse. `match_files` (a single named file) is unchanged.

Checks: static checks pass; nothing was run.

## V0.9.24 — No manual tab adjustments.

- `TemplateSettings` no longer draws `Adjustments` (nor reads the template's detail); saving a template sends no overrides. The server's override support and the `landing` field are unchanged and unused by the client (`WorkspaceLanding` already went to Overview). `.rm-template-use` is `justify-self: start; width: auto`. Client only.

Checks: static checks pass; the template settings tests were updated and not executed.

## V0.9.23 — Customization pickers.

- `PanelHeading` takes `iconSize` and `iconWeight`. `.shared-icon-picker` buttons are 40 px with a transparent 2 px border (accent on hover); `.shared-color-swatch` is a 36 px rounded square (10 px radius) with no ring; `.rm-template-adjust` has no top border. Client only.

Checks: static checks pass; the template settings test was updated and not executed.

## V0.9.22 — Template adjustments simplified.

- `TemplateSettings`: the *Use* button is always drawn (`variant="secondary"` and disabled when nothing differs); `Adjustments` has an `h3.shared-part-title`, a caption for the *More* checkboxes, and no questions field (`adjustmentsFrom` is given the current suggestions, so none changes). The test file was updated. Client only.

Checks: static checks pass; tests were updated and not executed.

## V0.9.21 — Template choice polish.

- `.rm-collapse` uses `cubic-bezier(0.65, 0, 0.35, 1)` for 280 ms and pads its inner box so focus rings are not clipped; `TemplateSettings` keeps the last compared name in a ref while the button closes. `TemplatePicker` draws the `Active now` `Badge` after the summary and takes `hideLegend` (legend `sr-only`). Client only.

Checks: static checks pass; nothing was run.

## V0.9.20 — Customization refinements.

- `WORKSPACE_COLORS` has no `blue` entry (an unknown saved key resolves to `null`, the default); `.shared-color-swatch[data-default]` is the app's accent (`hsl(233 84% 44%)`, `hsl(230 82% 62%)` in dark). `.shared-icon-picker` pressed buttons use `--color-accent` / `--color-on-accent`. `ExportTemplate` and its tests are removed from `TemplateSettings` (the server route stays). Client only.

Checks: static checks pass; tests were updated and not executed.

## V0.9.19 — One Customization section in Settings.

- `WorkspaceCustomization` is the panel (`.shared-settings-panel`, `--color-surface-3`) and takes the template part as `children`; `TemplateSettings` has an `embedded` mode (a `.shared-part-title` h3 instead of a `PanelHeading`). Client only.

Checks: static checks pass; nothing was run.

## V0.9.18 — Choosing a template in Settings.

- `TemplatePicker` takes `activeId` (an *Active now* `Badge`). `TemplateSettings` no longer draws the `rm-template-preview` list; the *Use* button and `Adjustments` sit in `components/ui/collapse.tsx` (`Collapse`: a `grid-template-rows` 1fr/0fr and fade transition, `inert` when closed). `.shared-color-swatch[data-default]` is a fixed grey. Client only.

Checks: static checks pass; `tests/templateSettings.test.tsx` was updated and not executed.

## V0.9.17 — A tidier workspace Settings page.

- `SettingsSection` no longer draws `.shared-settings-policy` (its styles are removed). `WorkspaceCustomization` uses `.shared-new-workspace-look` for the two pickers. `.rm-template-option` has a 2 px border, `--color-accent` on hover and, when its radio is checked, `--color-accent` as background with `--color-on-accent` text; `.shared-settings-section .rm-template-options` is five columns (three and two on narrower widths). CSS and markup only.

Checks: static checks pass; nothing was run.

## V0.9.16 — A workspace's tabs stay in their safe zone.

- `web/tabOverflow.ts`: `fitTabs` (pure: widths, room, room for More, open tab) and `useOverflowTabs`, which draws every tab once to measure it (`data-tab-key`), then keeps the ones that fit (a `ResizeObserver` on the row's parent, widths cached) and returns `null` when there is no layout (tests). `WorkspaceTopbar` draws the kept tabs and passes the others, then the template's `more`, to `WorkspaceMoreMenu`. Client only.

Checks: static checks pass; `tests/tabOverflow.test.ts` was added and not executed.

## V0.9.15 — Borderless top bar controls.

- `.shared-home-header` controls (`.rm-button`, `.rm-icon-button` in `.shared-header-actions`, `.shared-search-bar`) share `background: var(--color-surface)` and a 2 px transparent border that turns `--color-accent` on hover; the CAIRN split has no inner border. CSS only.

Checks: static checks pass; nothing was run.

## V0.9.14 — A chat's summary can be saved back as an indexed note.

- `AgentProposalKind::SaveSummary` (generated types updated); `chat_summary::save_proposal` builds it (title from the first question, text from the summary and a *Sources* list, language *Note*) and `agent_summarize_chat` attaches it.
- Server: `agent_proposals.rs` runs it through `artifacts::create_text_artifact` (role, quota, folder check and `index_queue.enqueue`) with the caller's subject.

Checks: static checks pass; nothing was run.

## V0.9.13 — CAIRN summarizes the whole chat.

- `AgentCapability::SummarizeChat` (requires AI, so quota and role rules for AI apply; in the template ids and the generated types). `agent/chat_summary.rs`: `chat_summary_request` (verb, optional determiner, chat word; run before the summary triggers), `transcript` (newest messages kept within 14,000 characters, answers cut to 1,200), `sources` and `CHAT_SUMMARY_RULES`.
- `agent_summarize_chat` uses `AgentRequest.exchanges` (V0.9.10), not the fitted history, checks the provider like the other AI jobs and calls `generate` at temperature 0.2.

Checks: static checks pass; nothing was run.

## V0.9.12 — Files uploaded in the chat are indexed.

- `attach_agent_file` (`POST …/agent/attachments`): checks the caller's chat and that the artifact is in the workspace, builds the reply with `attachment_reply` (core) and appends the turn. The client uploads with `uploadSharedArtifact` (which enqueues indexing) and then calls `attachSharedAgentFile`; the panel's `uploadFiles` does so one file at a time and disables the box meanwhile (`isUploading`).
- The upload item is shown when the server offers *Manage files* (a write job), which a viewer is not offered.

Checks: static checks pass; nothing was run.

## V0.9.11 — CAIRN moves, renames and trashes files when you confirm.

- `AgentCapability::ManageFiles`; proposal kinds `MoveFiles`, `RenameFile`, `TrashFiles` (generated types, the template ids and the *+* menu icon updated).
- Core: `agent/files.rs` reads the command (`file_command`, which needs a file word or an extension), finds the folder (`choose_folder`: path, name, part of a name, top level) and builds the proposals; `agent_manage_files` resolves the file with `match_files` (a clear winner only) and the folder with `list_folders`.
- Server: `agent_proposals.rs` runs *move* and *trash* through `artifacts::bulk_artifacts` (a failed file is returned as the error) and *rename* through `artifacts::update_artifact` after checking the file belongs to the chat's workspace.

Checks: static checks pass; nothing was run.

## V0.9.10 — CAIRN proposes, you confirm: saving a memory card.

- Domain: `AgentProposal` (kind, state, title, detail, payload, outcome), `AgentProposalKind::SaveMemory`, `AgentReply.proposals`, `AgentRequest.exchanges` (`AgentExchange`), `AgentCapability::SaveMemory` (in the template ids and the generated types).
- Core: `agent/proposals.rs` recognises the phrases (`save_memory_request`, first among the router's rules) and builds the proposal (`save_memory_reply`); `capability_needs_write` marks the job for the server.
- Storage: `get_agent_turn` and `update_agent_turn_reply` (the reply is JSON in `assistant_turns`, so no migration).
- Server: `agent_proposals.rs` loads the caller's own turn, checks `require_workspace_write`, and runs the action by calling the existing handler (`retrieval::create_memory_card`) with the caller's subject; it then stores the outcome. `send_agent_message` fills `exchanges`, clears proposals for a viewer and `list_agent_capabilities` marks the job unavailable to one.

Checks: static checks pass; nothing was run.

## V0.9.9 — Evidence reads as what CAIRN read.

- `AssistantPanel.tsx`: the `Evidence` list's heading and the *show all* dialog's title use `ASSISTANT_NAME`. `web/common.tsx` (the Ask page) is unchanged.

Checks: static checks pass; nothing was run.

## V0.9.8 — The markers in an answer match the evidence beside it.

- `agent/evidence.rs`: `renumber_markers(answer, cited)` rewrites each digit run inside a marker-shaped bracket to its position among the cited passages; `evidence_for` now returns the answer and the citations, and `agent_ask` stores the renumbered text as the reply. The page keeps numbering evidence by position, so no client change is needed.

Checks: static checks pass; nothing was run.

## V0.9.7 — CAIRN suggests what to ask, from the workspace's template.

- `ChatterContext.suggestions` is read in `chatter_context` from the effective template's `assistant().suggestions` (empty when the template cannot be read); `ideas_markdown` shows at most `IDEAS_SHOWN` (three) trimmed, non-blank ones after the jobs in the greeting and capabilities replies.

Checks: static checks pass; nothing was run.

## V0.9.6 — CAIRN's greeting names the workspace.

- `ChatterContext` gains `workspace: Option<WorkspaceBrief>` (name and file count). `chatter_context` reads the name from `list_workspaces` and the count from `workspace_overview`, and `workspace_clause` words it; an unreadable workspace is `None` and reads *this workspace*. Used by `chatter_reply` and `unmatched_reply`.

Checks: static checks pass; nothing was run.

## V0.9.5 — When CAIRN finds nothing, it says what to try next.

- `agent/evidence.rs`: `search_words` (up to three words of a question that are not question words, fillers or common words) and `next_steps`. `agent_ask` replaces the fixed empty-retrieval string with a first-person one and appends `next_steps` when the answer cites nothing and says *insufficient*; `ask_workspace_in_conversation` and the Ask route still answer with the fixed string.

Checks: static checks pass; nothing was run.

## V0.9.4 — CAIRN shows only the evidence it used.

- `agent/evidence.rs`: `cited_numbers` reads `[n]`, `[a][b]` and `[a, b]` markers within the passage count; `evidence_for` keeps the cited passages (the citations are numbered in the order of `retrieved_context`), none for an *insufficient* answer that cites nothing, and all when nothing is cited. `agent_ask` applies it to `AskAnswer.citations`; `ask_workspace_in_conversation` and the Ask route still return every retrieved passage.

Checks: static checks pass; nothing was run.

## V0.9.3 — CAIRN speaks in the first person, in your language.

- `CAIRN_VOICE` is appended to `cairn_persona()`, so it reaches Ask, the file summary, the workspace overview and CAIRN's own replies. It holds no *insufficient* wording (a test checks it), so the Ask rules and the evaluation set's checks are unchanged.

Checks: static checks pass; nothing was run.

## V0.9.2 — Anything else, CAIRN answers in its own voice.

- `run_agent`: a message no rule, phrase or model route took goes to `agent_converse` instead of a fixed string. With a provider it calls `generate` with `chat_system()` (the persona and `CHAT_RULES`), the earlier turns and the message as context, at temperature 0.4, and the reply is `generated` with `context_turns` set and no citations; with none, or on an error (a warning), `unmatched_reply` lists the jobs. The routing stays `unmatched`.
- No new capability and no new field: the reply has no capability, so the page shows it without a job label.

Checks: static checks pass; nothing was run.

## V0.9.1 — CAIRN answers greetings and "what can you do" itself.

- `agent/chatter.rs`: `recognise_chatter` compares the whole message, lowercased and without punctuation, with phrase tables (greeting words, identity, capabilities, thanks, goodbyes, how are you) after dropping filler words and CAIRN's name; a greeting may come first. `chatter_reply` builds the reply from `agent_capabilities` and an example per job.
- `run_agent` tries it first for a message with no picked capability or file, and returns before routing, so there is no provider call and no retrieval. The reply has `routing: rules` and no capability.

Checks: static checks pass; nothing was run.

## V0.9.0 — CAIRN knows who it is.

- `agent::cairn_persona()` (`CAIRN_IDENTITY` plus `cairn_jobs()`, read from `agent_capabilities`) opens `ask_system`, the file summary system prompt and the workspace overview system prompt. `ASK_SYSTEM` and `ASK_SOURCE_RULE` are unchanged and follow it.
- The persona adds no answer rule of its own (a test checks it has no *insufficient*), so the evaluation set's guard checks still hold.

Checks: static checks pass; nothing was run.

## V0.8.67 — The model under the message box, a bare top bar, dropdown motion.

- The model line is a `p.shared-assistant-model` after `.shared-assistant-box` in the `page` variant of `AssistantPanel`; the page's header description is empty. `.shared-home-header` is `background: transparent; box-shadow: none`. `rm-pop-in` / `rm-pop-out` (150 ms and 110 ms, individual `translate` and `scale` properties) are set on `[data-state]` of `.rm-action-menu`, `.rm-dropdown-content`, `.rm-combobox-content`, `.shared-notifications-popover` and `.shared-chat-options`; the earlier open-only rules of the last two are removed. CSS and markup only.

Checks: static checks pass; nothing was run.

## V0.8.66 — The chat's title as the heading, and the model in use.

- **Server.** `GET /v1/workspaces/{id}/agent/capabilities` also returns `model` (the text provider's `model`, `null` when there is no provider or it names none); the test in `tests/ai.rs` checks it is `null` without a provider. No other server change.
- **Client.** `AgentCapabilities.model`; `ChatOptions` has a *Model* row; `AssistantPanel` (`page` variant) has no toolbar and draws `ChatOptions` into `optionsHost`, a `span` in the page header's actions (`createPortal`). `SharedCairnPage` titles the `PageHeader` with the open chat's title (from `useCairnChats`, which follows renames) and puts the model line in its description from the same cached capabilities (`workspaceKeys.assistantCapabilities`).

Checks: formatting and clippy (server, all targets) pass; the tests were updated and not executed.

## V0.8.65 — A compact chat list and chat options.

- `components/ChatOptions.tsx` (`ChatOptions`, `chatFacts`): a Radix `Popover` in the toolbar of the `page` variant of `AssistantPanel` (`hideChatList`), fed by the replies on screen (`turns`): exchanges, distinct files (from `citations` and `files`), capability counts, `generated` replies and the provider name; *Rename* and *Delete* open the panel's existing dialogs. No usage figure is invented: the numbers come only from the loaded replies. `CairnGroup` heads each group with `WorkspaceIcon` (14 px, `fill`) on a 22 px neutral tile; `.shared-cairn-chat` is 28 px high; the `aria-current` fill rule of the CAIRN button is removed. No server change.

Checks: static checks pass; `tests/chatOptions.test.tsx` was added and not executed.

## V0.8.64 — CAIRN's button and the search bar, in the same style.

- The caret is a plain `Button` with an `aria-label` (an `IconButton` wrapped it in a tooltip). The line between the two parts is the caret's left border (the main button has none on its right), and `.shared-cairn-split:hover` sets both parts' `border-color` to the accent. `.shared-search-bar` is `background: transparent; border: 2px solid var(--color-border); border-radius: 8px`, with the accent border on hover. CSS and markup only.

Checks: static checks pass; nothing was run.

## V0.8.63 — A top bar in three parts, equal sidebars.

- `.shared-home-header` is a three-column grid (`1fr`, `minmax(220px, 560px)`, `1fr`); `.shared-search-bar` is a button that calls `openCommandPalette` (`aria-label` `Open command palette`, the old icon button is gone); the controls are, in order, `CreateMenu`, `ThemeToggle`, `NotificationsMenu` and `CairnButton`. Controls are fixed at 36 px by a selector under `.shared-home-header .shared-account-controls` (`height`, `min-height`, `max-height`, `box-sizing`). `.shared-home-frame` is 288 px (the `data-wide` rule is removed); the rail's chip is 36 px with an 18 px icon and its row 48 px high. At 900 px the bar's columns are `auto 1fr auto` and the search bar keeps only its icon. CSS and markup only.

Checks: static checks pass; nothing was run.

## V0.8.62 — A user menu in the sidebar.

- `components/UserMenu.tsx` (a Radix `DropdownMenu`, `side="right"`): `UserAvatar`, the name and email as the trigger, and *Profile* (`/profile`), *Settings* (`/profile#settings`) and *Log out*; the `SessionNote` is removed and `LayoutFrame` renders `UserMenu` last in the rail body (also when `chatsOnly`). `Profile` has `id="settings"` on its notification preferences and scrolls to it for that hash, on load and on `popstate`. The Profile and Sign out buttons are removed from the header; `.shared-account-controls` controls are 36 px high (`box-sizing`, icon buttons 36 px square) and `.shared-cairn-split` is 36 px. Test: `tests/userMenu.test.tsx`; the narrow-screen header test now checks that the menu is in the rail and not in the bar.

Checks: static checks pass; nothing was run.

## V0.8.61 — A CAIRN button, a notifications dropdown, no dock.

- `components/CairnButton.tsx` (a `Button` and a Radix `DropdownMenu`: *Quick question* through `lib/cairnBridge.ts` `openQuickAsk`, *New chat*), `components/QuickAskDialog.tsx` (hosted once by `SharedWebApp`; asking remembers the workspace, goes to `/cairn` and `sendToAssistant`s the question), `components/NotificationsMenu.tsx` (a Radix `Popover`; `useServerState` with the page's own key `accountKeys.notifications`, 60 s refresh). `SharedShell` and `LayoutFrame` take `accessToken`; without it (a bare frame, as in tests) the bell links to the page. `AssistantDock` is deleted with its tests and its use in `WorkspaceDetail`; `CommandPalette` remembers the workspace, navigates to `/cairn` and hands the command on, and `assistantWorkspaceId` is the open workspace or CAIRN's last one. The `dock` CSS and the `dock` variant of `AssistantPanel` are no longer used. No server change.

Checks: static checks pass; `tests/topBar.test.tsx` was added, the palette and narrow-screen tests were updated; none was executed.

## V0.8.60 — A quiet current workspace, a calmer top bar.

- The `.active` override of `.shared-rail-chip` is removed, so the rail's chip is the quiet gradient in every state; `.shared-workspace-card .shared-org-card-mark` uses the same two-tint gradient and `--color-text`, and its arrow `--color-text-subtle`. `ThemeToggle` no longer passes `pressed`; the Cairn button has `aria-current="page"` and a filled icon instead of `pressed`, and the `.shared-assistant-link[aria-pressed]` rule is removed. CSS and markup only.

Checks: static checks pass; nothing was run.

## V0.8.59 — Quiet sidebar chips.

- `.rm-button.shared-rail-workspace .shared-rail-chip` is a gradient of `--color-accent` mixed 22% and 30% into `--color-surface-3` and `--color-surface-2`, with `--color-text` for the icon, and `.active` restores the two-shade full-color gradient with `--color-on-accent`; the dialogs' preview chips keep the full color. `.shared-rail-sub svg` takes `--color-text`; the organization's icon in `OrganizationRail` is 15 px. CSS and one size only.

Checks: static checks pass; nothing was run.

## V0.8.58 — Workspace cards, steadier sidebar names.

- The Workspaces tab of `SharedWorkspaceHome` renders `.shared-org-cards` of `.shared-org-card.shared-workspace-card` buttons with `workspaceColorProps(workspaceColorKey(workspace))`; the mark takes `--color-on-accent` and the same two-shade gradient as the rail chip. `.shared-rail-name` is `--color-text` instead of inheriting the row's color. `WorkspaceIcon` defaults to `weight="fill"` (the rail and the pickers pass their own). The organization page's `PageHeader` has `icon={<OrganizationIcon …>}`. `NewOrganizationDialog` starts with `withWorkspace` false. CSS and markup only.

Checks: static checks pass; the organization dialog test was updated for the default and not executed.

## V0.8.57 — An organization profile, and dialogs with a close button.

- **Server.** Migration `0087_organization_profile.sql` adds `description` and `icon` (both nullable) to `organizations` and is recorded in `migrations.lock`. `Organization` (domain, and the generated TypeScript) gains `description` and `icon`; `StorageEngine::create_organization_with` and `update_organization_profile` take them (`create_organization` and `update_organization` keep their signatures and leave them alone); `optional_description` (trimmed, empty is none, 500 characters, no control or text-direction characters) and `optional_icon_key` (a short slug, as for a workspace) validate them. `POST /v1/organizations` accepts `description` and `icon`; `PUT /v1/organizations/{id}` accepts them too: a field left out is unchanged, an empty string clears it. The organization listings (member, system administrator) select the two columns. Test: `tests/performance.rs` (`an_organization_keeps_a_description_and_an_icon_…`).
- **Client.** `web/organizationIcons.tsx` (`ORGANIZATION_ICONS`, `OrganizationIcon`), `OrganizationIconPicker`, `createSharedOrganization` / `updateSharedOrganization` take a `profile`. `Dialog` renders a `DialogPrimitive.Close` button and its overlay and content animate on `data-state` (Radix keeps them mounted until `animationend`; the individual `translate` and `scale` properties are used so the `transform` that centres a dialog is left alone). `NewOrganizationDialog` has the sections `Organization` and `First workspace` (a `region` each) around the switch.

Checks: formatting and clippy (domain, storage, server, all targets) pass; the server test and the client tests compile and were not executed; the migration lock and the generated types were refreshed with their scripts.

## V0.8.56 — Compact pickers, aligned halves, a New organization dialog.

- `WORKSPACE_ICONS` has 40 entries and `WORKSPACE_COLORS` 11 (regenerated with the same contrast targets). The pickers are `size="sm"`; `.shared-icon-picker` is `repeat(10, 32px)`. `.shared-new-workspace-dialog` is 1180 px wide, `.shared-new-workspace-look` is two equal columns like `.shared-new-workspace-row`, and `.rm-template-options` is five columns there (three, then two on narrow screens).
- `components/workspaceSetup.tsx` holds `WorkspaceSetup`, `WorkspaceSetupFields` (icon, color, templates, access) and `applyWorkspaceLook` (saves the icon and color after the workspace exists), shared by `NewWorkspaceDialog` and the new `NewOrganizationDialog` (organization, then optionally its first workspace; a failure of the workspace keeps the organization and warns). `lib/newWorkspaceBridge.ts` has `openNewOrganization` / `onNewOrganizationRequest`; `SharedWebApp` hosts the dialog, opens it for `/orgs/new` (then replaces the address with `/orgs`) and adds the organization and workspace to its lists. `SharedWorkspaceHome` lost its inline form (an empty state with a button remains). No server change: the organization is created with its name only, and the owner is the creator.

Checks: static checks pass; `tests/newOrganizationDialog.test.tsx` was added and the workspace dialog test is unchanged; none was executed.

## V0.8.55 — A fuller New workspace dialog.

- `components/TemplateArt.tsx` (an inline SVG for each of the five template ids, using theme tokens; any other id gets a neutral grid) and `TemplatePicker` as cards (`.rm-template-option` is a column: `.rm-template-art-box`, a check mark when selected, name and summary; the radio inputs and `<label>` structure are unchanged). `components/WorkspaceLookPickers.tsx` (`WorkspaceIconPicker`, `WorkspaceColorPicker`) is shared by `WorkspaceCustomization` and `NewWorkspaceDialog`. The dialog (`size="lg"` plus `.shared-new-workspace-dialog`) saves a chosen icon and color with `PUT /icon` and `PUT /color` after `POST /v1/workspaces` and gives the list the resulting settings; if one fails the workspace stays created and a warning toast names what to redo. No server change. `Building` in the rail's second line is `weight="fill"`.

Checks: static checks pass; `tests/templateArt.test.tsx` was added and `newWorkspaceDialog.test.tsx` extended; none was executed.

## V0.8.54 — A centred welcome and a self-sizing message box.

- `CairnIcon` is Phosphor's `RocketLaunch`. In `AssistantPanel`'s `page` variant the intro is `.shared-assistant-welcome` (centred with `:has()` on the thread) and the box is one `.shared-assistant-box` flex row (`+` menu, `.shared-assistant-box-field` with the action tag and a one-row `Textarea`, then a plain `ArrowElbowDownLeft` send `IconButton`, `align-items: center`); an effect sets the textarea's height from its `scrollHeight` (max 220 px). Borders on the toolbar, composer and main are removed under `.shared-assistant-page`. The dock is unchanged. CSS and markup only.

Checks: static checks pass; nothing was run.

## V0.8.53 — A simpler Cairn message box.

- `CairnIcon` is now Phosphor's `Mountains` with a `weight` (the page heading uses 32 px, `fill`). `AssistantPanel` has `variant="dock" | "page"` and `composerHeader`: the page variant renders `.shared-assistant-box` (the textarea and `.shared-assistant-box-bar`: a Send `IconButton`, the selected action as `.shared-assistant-chip`, and a Radix `DropdownMenu` of the capabilities from the **+** `IconButton`), with no footnote; the dock variant is unchanged. `CairnPage` passes a `WorkspaceChooser` (a `DropdownMenu` with each workspace's `WorkspaceIcon`, read-only after the first message) as `composerHeader`. CSS appended to `01-tokens-and-shared-web.css`.

Checks: static checks pass; the page test was updated (the panel is mocked to render `composerHeader`) and not executed.

## V0.8.52 — Filled tab icons.

- `WorkspaceTopbar` (`sectionIcon(section, filled)`) and `OrganizationTopbar` pass `weight="fill"` to the open tab's icon; the icons in the More menu stay regular. No other change.

Checks: static checks pass; nothing was run.

## V0.8.51 — Phosphor icons, a tidier Cairn sidebar.

- **Icon pack.** `@phosphor-icons/react` replaces `@tabler/icons-react` in `apps/desktop/package.json` and the lockfile. The imports in 106 files were rewritten by name (each Tabler icon to its closest Phosphor one, keeping the local names), `TablerIcon` became `Icon as IconComponent`, and the pack's `weight` prop is the way to fill an icon (`WorkspaceIcon` takes `weight`; `RailList` passes an `icon(active)` function so the current row is filled). `CairnIcon` stays a custom drawing.
- **Sidebar.** `.shared-rail-navigation` hides horizontal overflow, its sections and the Cairn groups are `minmax(0, 1fr)` grids so ellipsis works, and `.shared-home-frame[data-wide]` (set by `chatsOnly`) is 288 px. `SharedCairnPage` and `CairnGroup` no longer pass the workspace color.

Checks: static checks pass; nothing was run.

## V0.8.50 — Chats by workspace.

- `groupCairnChats` (in `web/cairn.ts`) groups `useCairnChats` by workspace in the order of the latest chat; `CairnRail` renders a `CairnGroup` for each (a toggle with `aria-expanded`, a `+` `IconButton`, `.shared-cairn-chat` rows, `GROUP_LIMIT` of 6). `rememberCairnWorkspace` also dispatches an event that `onCairnWorkspaceChange` listens to, so the page's chooser follows a `+`. `SharedShell` and `LayoutFrame` take `chatsOnly`, which leaves out `AdministrationRail`, `SessionNote` and `DesktopServerNote`. On a new chat (`chatId === null`) the page shows a `Dropdown` of the person's workspaces; otherwise a read-only label. No server change.

Checks: static checks pass; `tests/cairnPage.test.tsx` was rewritten and not executed.

## V0.8.49 — Cairn as an agent page.

- `ASSISTANT_NAME` is `CAIRN`; `components/CairnIcon.tsx` is the icon (three ellipses on the 24 px, 2 px-stroke grid). Route `cairn` (`/cairn`, `/cairn/<chatId>`, `cairnPath`) replaces `assistant`; `cairn` replaces `assistant` in `APP_AREAS` (TypeScript and `deeplink.rs`) and the palette group is `CAIRN`.
- `web/cairn.ts`: `useCairnChats` runs one `useQueries` over the workspaces with the chat panel's own keys (`workspaceKeys.assistantChats`), so the sidebar follows what the panel writes; `cairnContextWorkspace` and the remembered workspace (`repomemo.cairn.workspace`, set by the top-bar button from a workspace page and by opening a chat). `web/CairnPage.tsx`: `CairnRail` (built from `RailSection` and `RailList`, now exported) and `SharedCairnPage`, which keys `AssistantPanel` by the chat's workspace. `AssistantPanel` gained `hideChatList`, `requestedChatId` (the address decides the open chat; the restore-last-chat step is skipped) and `onChatChange` (a started chat, *New chat*, a deletion, which the page puts in the address with `replace`). `SharedWebApp` gives the shell `CairnRail` on this route.
- No server change: a chat is still stored per workspace and each message goes to `/v1/workspaces/{id}/agent/messages`. A Cairn that answers across workspaces needs a new account-level conversation scope and cross-workspace retrieval on the server.

Checks: static checks pass; `tests/cairnPage.test.tsx` was added, the router, palette, narrow-screen and template-assistant tests were updated, and none was executed.

## V0.8.48 — The assistant is called Cairn.

- `lib/assistantName.ts` (`ASSISTANT_NAME`) is the one place the name is set; the dock, panel, page, top-bar button, palette (group `Cairn`, entries, placeholder), page title, and the AI-provider, template-preview and user-anonymize texts use it. Code names, the route (`/assistant`), cache keys, `localStorage` keys and the API (`/agent`) keep their names. Accessible names changed: the landmark is `Cairn, the workspace assistant`, buttons `Open Cairn`, `Close Cairn`, `Shrink Cairn`, `Resize Cairn`, the box `Message Cairn`, the actions `Cairn actions`; the tests that name them were updated.

Checks: static checks pass; the updated tests were not executed.

## V0.8.47 — A colored, full-width assistant page.

- Scoped to `.shared-assistant-page`: the user's message bubble uses `--color-accent` and `--color-on-accent`, the active capability `--color-accent-soft`, `--color-accent-text` and `--color-accent`, and the title, intro heading, heading icon, composer rule and active chat use the accent tokens, which `SharedLayout` sets from the chosen workspace (`accent`). The `max-width` of the chat on the page is removed. CSS only.

Checks: static checks pass; nothing was run.

## V0.8.46 — The assistant on a page of its own.

- Route `assistant` (`/assistant`, `/assistant/<workspaceId>`; `assistantPath`, `assistantEntryPath`), `web/AssistantPage.tsx` (`SharedAssistantPage`, `assistantWorkspace`: the address, else `repomemo.assistant.page-workspace` in `localStorage`, else the first workspace; it replaces the address with the chosen one) rendering the existing `AssistantPanel` keyed by workspace. The top bar's `.shared-assistant-link` is an `IconButton` in `SharedLayout`. `assistant` is added to `APP_AREAS` (TypeScript and `deeplink.rs`, 8 areas) and to the palette pages. No server route, setting or migration changes: the assistant API is still per workspace (`/v1/workspaces/{id}/agent/...`).

Checks: static checks pass; `tests/assistantPage.test.tsx` was added and the router test extended; none was executed.

## V0.8.45 — Sidebar title, organization mark, white icons.

- `RailList` `subtitle` is a node: the organization's icon (12 px) and its name. `RailSection`'s heading has `.shared-rail-title` (`--font-display`, 20 px, uppercase, `--color-text`, `padding-left: 10px` to line up with the chips).
- The palette in `workspaceColors.ts` is regenerated: light shades give white at 6.5:1 or more; dark shades give white (`on: #ffffff`) at 4.8:1 or more and stay 3:1 clear of the dark surface (they are graphics and fills; the `text` tone, 6:1 or more on the dark surface, is for colored text). `tests/workspaceColors.test.tsx` asserts these.

Checks: static checks pass; the colour test compiles and was not executed (its ratios were also computed by hand).

## V0.8.44 — A subtler current item.

- `.active` rail items use `--color-surface-3` with `--color-text` (hover uses `--color-surface-2`; in the light theme surface-3 is darker than surface-2, in the dark theme lighter), the secondary line is `--color-text-muted`, and the focus ring on a current item is `--color-border-strong`. CSS only.

Checks: static checks pass; nothing was run.

## V0.8.43 — A sliding tab line and steadier sidebar icons.

- `web/tabIndicator.tsx` (`useTabIndicator`): one `.shared-tab-indicator` positioned with `translateX` and `width` from the `aria-current="page"` tab (`offsetLeft`, `offsetWidth`), re-measured by a `ResizeObserver` and a `MutationObserver`, transitioning with `cubic-bezier(0.65, 0, 0.35, 1)` only after the first frame (`data-animated`); the tab row is `position: relative`, the per-tab bottom border is transparent, and the global reduced-motion rule removes the transition. Used by `WorkspaceTopbar` and `OrganizationTopbar`.
- The chip's icon color was inherited from the row while it was active, so it followed the row's color transition (dark to light); it is now always `--color-on-accent`. The active row is `color-mix(--color-text 78%, --color-surface)` again. CSS and markup only.

Checks: static checks pass; `tests/tabIndicator.test.tsx` was added and not executed.

## V0.8.42 — Chips, tab line and focus.

- `.shared-rail-chip`: `border-radius: 6px` and `linear-gradient(135deg, color-mix(accent 80%, white), color-mix(accent 80%, black))`, so it follows the workspace color and the theme. `.shared-workspace-tabs .rm-button` has a 4 px bottom border; `:focus-visible` uses `--color-surface-3` (hover uses `--color-surface-2`) and a `--color-border-strong` ring, for tabs and for the rail's non-current items. CSS only.

Checks: static checks pass; nothing was run.

## V0.8.41 — Larger workspace rows.

- `RailList` items carry `subtitle` (the organization's name) and `colorProps`, spread on the row's button so its `--color-accent*` tokens are the workspace's; the active row uses `--color-accent` and `--color-on-accent`, and its chip a 22% tile of the on-accent color. The rail column is 236 px; the chip is 44 px. CSS and markup only.

Checks: static checks pass; nothing was run.

## V0.8.40 — Workspace colors in the sidebar.

- `workspaceColorProps(key)` returns `data-workspace-color` and the variant custom properties for an element a component draws; the rail wraps each icon in `.shared-rail-chip` with them. The chip uses `--color-accent` and `--color-on-accent`, which `[data-workspace-color]` remaps (default: the app's); `.active` makes it transparent. CSS and markup only.

Checks: static checks pass; nothing was run.

## V0.8.39 — A main color for each workspace.

- **API:** `PUT /v1/workspaces/{workspace_id}/color` (`update_workspace_color`, `UpdateWorkspaceColorRequest`, `WorkspaceColorResponse`): `require_workspace_admin`, a short slug or `null`, stored as the workspace setting `color` (read back as `workspace.settings.color`), activity `workspace_color_updated`. The client owns the set of colors, as with the icon; an unknown key shows the default. It is in the admin-scope token matrix test. No migration.
- **Client:** `web/workspaceColors.ts` holds the palette (a `light` and a `dark` set of five tones each) and `applyWorkspaceColor`, which sets `data-workspace-color` and both variants as custom properties on an element; `01-tokens-and-shared-web.css` maps them to `--color-accent*`, `--color-on-accent` and `--color-focus` for the current theme. `SharedLayout` takes `accent` and applies it, in a layout effect, to the shell's navigation, content and aside slots (so Radix menus and dialogs in portals keep the app's colors). `components/WorkspaceCustomization.tsx` replaces `WorkspaceIconSettings`.
- **Contrast:** light variants give 5.0:1 or more with white, text on white and on the soft background 6:1 or more; dark variants give 5.0:1 or more against the dark surface, with near-black text on them at 5.3:1 or more. `tests/workspaceColors.test.tsx` asserts these with the WCAG formula.

Checks: formatting and clippy (server, all targets) pass; the server test and the client tests compile and were not executed.

## V0.8.38 — A calmer unreachable-server page.

- `ServerUnreachable` no longer uses the two-column auth canvas: `.shared-unreachable` centres one card (`.shared-unreachable-card`) holding the logo, an inline SVG (`BrokenConnection`, drawn with the theme tokens so it follows light and dark), the heading, one sentence and the button. CSS and markup only.

Checks: static checks pass; nothing was run.

## V0.8.37 — A page for an unreachable server.

- `components/ServerUnreachable.tsx` is returned by `SharedWebApp` when the startup `GET /health` fails (`apiAvailable === false`) and there is no session, right after the version check and before the loaders and the sign-in. Try again is `window.location.reload()`: the startup requests that fall back to defaults when they fail (setup, platform) are asked again. It is shown once, for the startup check: a server that goes away while someone is signed in is not covered. No route, setting or migration changes.

Checks: static checks pass; `tests/serverUnreachable.test.tsx` was added and not executed.

## V0.8.36 — Cleaner tab bars, matching card borders.

- `WorkspaceTopbar` and `OrganizationTopbar` no longer render `.shared-workspace-location` (rule removed); `.shared-org-card` uses `var(--control-border)` like `.rm-button`. `OrganizationPage.tsx` is saved as UTF-8 again: V0.8.35 had written its em dash in the system code page, which is not valid UTF-8. No data, route, setting or migration changes.

Checks: static checks pass; nothing was run.

## V0.8.35 — Organization tabs and an Overview.

- **API:** `GET /v1/organizations/{organization_id}/overview` (`organizations::organization_overview`, `OrganizationOverviewResponse` in `requests.rs`): `require_organization_read`, the heavy-request quota, the caller's workspaces of that organization (`token_reaches`), `dashboard_counts` for them, the member count, and `workspace_activity_by_day` over 30 days for the workspaces the caller owns or administers (`activity_count` is `null` for the others; `activity_by_day` is empty when there are none). No migration, no new storage query. Test: `tests/performance.rs` (`an_organization_overview_…`).
- **Client:** route `organization` gains `section` (`overview` at `/orgs/<id>`, `workspaces`, `administration`; `ORGANIZATION_SECTIONS`, `organizationPath(id, section)`); `web/OrganizationPage.tsx` has `OrganizationTopbar` (the workspace tab bar's classes) and `OrganizationOverviewTab` (`useServerState`, key `accountKeys.organizationOverview`, `MetricBars`, `MetricTimeline`, `Table`); `SharedWorkspaceHome` renders the tab. `getSharedOrganizationOverview` in `sharedApi.ts`.

Checks: formatting and clippy (server, all targets) pass; the server test and the client tests compile and were not executed.

## V0.8.34 — Aligned cards, side tooltips.

- `.shared-org-card` is a one-column grid (`grid-template-columns: minmax(0, 1fr)`, `justify-content: stretch`), so its tracks no longer shrink to the content and centre. `Tooltip` takes a `side` (default `top`); the rail passes `right`. No data, route, setting or migration changes.

Checks: static checks pass; nothing was run.

## V0.8.33 — A New workspace dialog.

- `components/NewWorkspaceDialog.tsx` (organization `Dropdown` over `creatableOrganizations`, name, `TemplatePicker`, `Switch`; errors as toasts) is hosted once by `SharedWebApp` and opened through `lib/newWorkspaceBridge.ts` (`openNewWorkspace(organizationId?)`, a window event), by `CreateMenu` and by the organization page. On success the workspace is added to the list and opened. `isCreatingWorkspace` and `?createWorkspace=1` are removed; an old address with it opens the organization alone (`legacyRedirect`). Same `POST /v1/workspaces` as before. No server, setting or migration changes.

Checks: static checks pass; `tests/newWorkspaceDialog.test.tsx` was added and not executed.

## V0.8.32 — Organizations as cards.

- `SharedOrganizations` renders `.shared-org-cards` (auto-fill grid, 260 px minimum) of `.shared-org-card` buttons; styles at the end of `01-tokens-and-shared-web.css`, tokens only. No data, route, setting or migration changes.

Checks: static checks pass; nothing was run.

## V0.8.31 — Workspaces always open on Overview.

- `WorkspaceLanding` no longer reads the template: it replaces `/spaces/<id>` with `/spaces/<id>/overview` in an effect and draws nothing (no template request, no placeholder). `landingSection` is removed; `sections.landing` of a template is still validated and still orders the tabs (`arrangeSections`). No server, route, setting or migration changes.

Checks: static checks pass; the landing test was rewritten and not executed.

## V0.8.30 — A contrasting grey current item.

- The `.active` rail items use `background: color-mix(in srgb, var(--color-text) 78%, var(--color-surface))` and `color: var(--color-surface)`: the theme tokens swap, so one rule gives dark-on-light and light-on-dark greys. The focus ring on an active item is the surface colour so it stays visible. CSS only, no route, setting or migration changes.

Checks: static checks pass; nothing was run.

## V0.8.29 — A grey current item.

- `.rm-button.shared-rail-workspace.active` and `.shared-rail-organization.active` (and their hover) use `--color-surface-2` and `--color-text` again; CSS only, no route, setting or migration changes.

Checks: static checks pass; nothing was run.

## V0.8.28 — Sidebar and navbar details.

- `RailSection` is a plain heading (no `aria-expanded`); each `RailList` row and the `AdministrationRail` buttons are wrapped in `Tooltip` (no `title`), and the palette and notifications buttons are `IconButton`s (`label` is the tooltip and the accessible name; the palette's name is unchanged, the notifications button is now named "Notifications"). `.shared-home-rail .rm-button:focus-visible` draws a grey ring (`--color-border-strong`); the current item keeps its accent fill. No route, setting or migration changes.

Checks: static checks pass; the rail test was updated and not executed.

## V0.8.27 — Skeletons only when waiting, and content that eases in.

- Skeleton groups (`rm-skeleton-list`, `-cards`, `-page`) carry `rm-skeleton-reveal` with a 220 ms delay and a backwards fill: invisible during the delay, then fading in; the global reduced-motion rule removes the animation, so they show at once. Placeholders were already tied to missing data (`isLoading` or an empty cache entry of the query client, `staleTime` 30 s), so cached pages draw none; `WorkspaceLanding` now draws nothing, not a placeholder, once its template is settled. Easing: `.shared-layout-content > *` fades (180 ms), `.shared-page-content > *` and `.shared-detail-shell > *` rise 6 px and fade (260 ms, `cubic-bezier(0.22, 1, 0.36, 1)`); only newly mounted elements animate. No data, route, setting or migration changes.

Checks: static checks pass; the landing test was extended and not executed.

## V0.8.26 — Skeleton loading.

- `components/ui/skeleton.tsx`: `Skeleton`, `SkeletonText`, `SkeletonList`, `SkeletonCards`, `PageSkeleton`, `AppSkeleton`. A group is one `role="status"` with an `sr-only` "<label>…" (the text the old `LoadingState` had, so assertions on it hold) and `aria-hidden` blocks. Styles are at the end of `14-building-blocks.css` (`rm-skeleton*`, tokens only, pure greys; the global reduced-motion rule stops the animation). `lazily(…, asPage)` draws a `PageSkeleton` in the shell for the System area (`ShellContent`) and a list placeholder for panels; `WorkspaceLanding` draws a `PageSkeleton`; `SharedWebApp` shows `AppSkeleton` instead of `LoadingCanvas` while the session is restored. `LoadingState` remains for dialogs, auth/setup pages, connectors, mail settings and the assistant. `.shared-layout-content > *` fades in (`rm-content-in`, 160 ms). No data fetching, route, setting or migration changes.

Checks: static checks pass; `tests/skeleton.test.tsx` was added and not executed.

## V0.8.25 — No blink between pages.

- `SharedShell` (`components/SharedLayout.tsx`) is mounted once by `SharedWebApp` around the routed page and renders the frame (`LayoutFrame`: bar, rail, empty slots). `SharedLayout`, still rendered by every page, draws its `workspaceNavigation`, children and `aside` into those slots with portals (`ShellContext`); outside a shell it renders the whole frame as before. The rail comes from the shell (`OrganizationRail` for the routed workspace), so the page's own `sidebar` prop is only used outside the shell. `scrollKey` (`pageKey(route)`) returns the content to the top on a page change. `WorkspaceLanding` draws its loader with `ShellContent`. Page data and queries are unchanged. No route, setting or migration changes.

Checks: static checks pass; `tests/sharedShell.test.tsx` was added and not executed.

## V0.8.24 — Shorter addresses.

- `router.ts`: the `workspaces` route is gone (`/spaces` and `/` read as `dashboard`); new routes `organization` (`/orgs/<id>`) and `new-organization` (`/orgs/new`); `organizationPath` and `legacyRedirect` (applied once signed in, by `replace`). `parseRoute` still reads `/workspaces/…`. Organization navigation reads the path instead of `?organization=`; `?createWorkspace=1` stays a query on `/orgs/<id>`. `spaces` is added to `APP_AREAS` (TypeScript and `deeplink.rs`, 7 areas; `workspaces` stays for old links). API paths (`/v1/workspaces/…`) are unchanged. No setting or migration changes.

Checks: static checks pass; nothing was run.

## V0.8.23 — An Organizations page.

- Route `orgs` (`/orgs`, `web/Organizations.tsx`, `SharedOrganizations`); `AdministrationRail` in `SharedLayout` replaces `SystemRailEntry`. `OrganizationRail` takes no organization selection any more (`organizationId`, `showSelection` removed) and `RAIL_LIST_LIMIT` is 10. `orgs` is added to `APP_AREAS` in `lib/appLink.ts` and to `deeplink.rs` (6 areas), and to the palette pages. No server route, setting or migration changes.

Checks: static checks pass; nothing was run.

## V0.8.22 — A more readable sidebar.

- `RailSection` folds a list from its heading (`aria-expanded`); `RAIL_LIST_LIMIT` is 5. `lib/signedIn.ts` keeps the sign-in time in `localStorage` (`repomemo.signedInAt`, set by the sign-in and first-administrator paths, cleared on sign-out) for `SessionNote` in `SharedLayout`; no server field. `OpenInAppLink` is no longer in the rail (still used by notifications). No route, setting or migration changes.

Checks: static checks pass; nothing was run.

## V0.8.21 — A narrower sidebar and a plus menu to create.

- `OrganizationRail` renders both lists through one `RailList` (limit 4, active item kept visible); `components/CreateMenu.tsx` is the navbar plus menu in `SharedLayout`. `?createWorkspace=1` (`isCreatingWorkspace` in the organization navigation) makes the dashboard focus the workspace name field. Rail column 216 → 176 px. No route, setting or migration changes.

Checks: static checks pass; nothing was run.

## V0.8.20 — Validate one real tracker/chat pilot, knowledge migration and community publication journey.

- Documentation only: `technical/release-evidence-0.8.20.md` (delivered, checked and unchecked, not built, support claims, the nine-step exit-journey sheet with every result pending, fixture-to-test map). No code, route, setting or migration changes.

Checks: static checks pass; no test, server start or walkthrough was run.

## V0.8.19 — Carry connector provenance and publication metadata safely in archives.

- Archive format 5: `integrations` records connector provenance (provider, address, items) and publication history; import writes `imported_from` on the source, no credential, webhook, sync or connector items, no endpoints or destinations, and publications return withdrawn under a new address. Imported mirrored items still cannot be published. Test in `tests/publications.rs`.

Checks: static checks pass; the new test compiles but was not executed; no archive was written or read; nothing was built or run.

## V0.8.18 — Add a responsive public knowledge index and search limited to published snapshots.

- Community reading: `/public`, `/public/p/{slug}`, `/public/search` read only the `publications` table, render escaped text as plain responsive HTML, answer one `404` (no-store) for everything not served or when off, cache pages 60 s with a version ETag, set nosniff, no-referrer and a no-script CSP, and limit 120 requests a minute per address. Test in `tests/publications.rs`.

Checks: static checks pass; the new test compiles but was not executed; no browser was used; nothing was built or run.

## V0.8.17 — Add public preview, publish, unpublish and visible stale/source-revoked state.

- Publication controls: `public-preview` (what readers get, version, cache time), `withdraw`, `republish` with a reviewed token, an `original` state (current, original_changed, source_removed), and `quarantine_connector` marks the source's snapshots stale. No migration. Test in `tests/publications.rs`.

Checks: static checks pass; the new test compiles but was not executed; nothing was built or run.

## V0.8.16 — Create an opt-in publication record containing only explicitly reviewed snapshot content.

- Public snapshots: migration 0086 `publications` (a copy of reviewed text, opaque slug, no link to people or comments); `publications.rs` makes the snapshot (images, raw HTML, emails and non-https links removed) and publishes only with the preview's review token; off unless `REPOMEMO_PUBLIC_PUBLISHING`; mirrored tracker items cannot be published. No public route yet. Test `tests/publications.rs`.

Checks: static checks pass; the new tests compile but were not executed; nothing was built or run.

## V0.8.15 — Review the connector, outbound webhook and chat delivery surfaces and the threat model for public publishing, before any public route is added.

- Security review of the 0.8 surfaces: four medium findings fixed (quarantine check in `get_artifact_summary`, confidential GitLab issues skipped by sync, sharing re-checked on token replacement, destination host resolved before each send), one low hardened, one accepted; the rules for public publishing are written in `security/2026-11-18-0.8-security-review.md`.

Checks: static checks pass; the new tests compile but were not executed; nothing was built or run.

## V0.8.14 — Add a versioned retrieval/answer evaluation set and in-product correction feedback.

- Answer quality: `ASK_SOURCE_RULE` appended to Ask's prompt (source text is material, Ask takes no action); `docs/evaluation/ask-eval-v1.json` is the versioned evaluation set (known, absent, conflicting, stale, hostile, inaccessible) run by `tests/answer_quality.rs` with no provider; migration 0085 adds the `wrong_answer` feedback kind, which needs a note and flags a verified source `needs_review`.

Checks: static checks pass; the new tests compile but were not executed; no provider was asked anything; nothing was built or run.

## V0.8.13 — Extend existing AI limits with visible workspace budgets, usage, stored counts and provider-failure behavior.

- AI administration: migration 0084 (`ai_usage_daily`, `workspace_ai_limits`); `spend_ai_calls` counts background calls in the database under the workspace's limit or the server's default and counts refusals; `GET .../ai-usage` and `PUT .../ai-limit` (`ai_admin.rs`) show and set it; keyword search is stated to need no provider. Tests in `ai_usage.rs` and `tests/ai_admin.rs`.

Checks: static checks pass; the new tests compile but were not executed; nothing was built or run.

## V0.8.12 — Add a bounded importer for a documented Confluence export format.

- Confluence migration (no migration): `confluence_import.rs` reads an HTML export as files, builds the page tree from `index.html`, converts pages to Markdown with a small tolerant converter, maps page and attachment links as relative paths, adds an attribution line, and hands the result to the directory import (dry run, link mapping, ledger). Unsupported macros and ignored files are reported in `notes`; a commit needs `acknowledge_restrictions`. Tests in the module and `tests/directory_import.rs`.

Checks: static checks pass; the new tests compile but were not executed; no real Confluence export was read; nothing was built or run.

## V0.8.11 — Import a Markdown/asset directory with link mapping, preview and resumable progress.

- Directory migration: migration 0083 `directory_imports`; `directory_import.rs` plans every file (safe path, type, links) with a dry run by default, refuses or skips invalid files, makes folders, stores or replaces each file in place through a ledger, then rewrites resolved relative links to in-app addresses. Test `tests/directory_import.rs` and unit tests in the module.

Checks: static checks pass; the new tests compile but were not executed; nothing was built or run.

## V0.8.10 — Add equivalent link-only delivery for Microsoft Teams using the same destination and retry policy.

- Documentation only: Microsoft Teams is **deferred** (no pilot owner): no destination type, only `slack` is accepted, no support claim; Slack channel delivery by incoming webhook is the one named mode. The plan keeps the V0.8.9 destination, ledger and retry rule as what a Teams delivery would reuse.

Checks: static checks pass; nothing was built or run.

## V0.8.9 — Send opted-in review/project digests to approved Slack destinations as authenticated links.

- Slack digests: migration 0082 (`chat_destinations` with a sealed address, `chat_digest_log` ledger); `chat.rs` checks the host against `REPOMEMO_OUTBOUND_HOSTS` and `hooks.slack.com/services/`, sends a count and a link only, claims the (destination, kind, day) row before posting and releases it on failure, and runs in the maintenance loop. Off or deleted destinations stop at the next pass. Test `tests/chat.rs`.

Checks: static checks pass; the new tests compile but were not executed; no Slack workspace was contacted; nothing was built or run.

## V0.8.8 — Link mirrored issues and pull requests to local projects and tasks without duplicating ownership.

- Tracker context: no migration. `TaskReference.remote` (tracker state, URL, time, `owner: remote`) for a cited mirrored item, `GET /v1/artifacts/{id}/follow-ups` (remote state, tasks, projects) and `POST /v1/artifacts/{id}/follow-up` (a normal task citing the item, one open per item unless `allow_another`). Remote state and local status never share a field; a quarantine hides the links. Test in `tests/connectors_jira_lifecycle.rs`.

Checks: static checks pass; the new test compiles but was not executed; nothing was built or run.

## V0.8.7 — Add a read-only Linear team/project adapter using the same conformance contract.

- Documentation only: Linear is **deferred** (no pilot owner): no adapter, no accepted host, no support claim; the plan records the decision and keeps the contract as the bar for a future adapter. Jira is the supported second tracker.

Checks: static checks pass; nothing was built or run.

## V0.8.6 — Reconcile Jira edits, removals and access changes through the connector contract.

- Jira lifecycle: `reconcile_jira` lists the project after a complete sync and removes stored issues that are gone or restricted (`remove_connector_item`, `connector_external_ids`), refusing to trust a list that is too long or would remove everything; `next_page_token` stops a repeated page; `ConnectorSyncReport.removed`. Fixtures in `tests/connectors_jira_lifecycle.rs`.

Checks: static checks pass; the new tests compile but were not executed; no Jira site was contacted; nothing was built or run.

## V0.8.5 — Read selected Jira Cloud project issues into existing connector evidence with stable remote IDs.

- Jira Cloud connector (`connectors/jira.rs`, no migration): `email:token` basic authentication, a read-only dry run (project, Browse permission, security-level scheme refused), JQL read by `updated` with `nextPageToken`, per-page checkpoints, the first 100 comments, document text flattened, remote id = Jira's numeric id, issues with a security level skipped and counted. Tests: unit tests in `jira.rs` and `tests/connectors_jira.rs`.

Checks: static checks pass; the new tests compile but were not executed; no Jira site was contacted; nothing was built or run.

## V0.8.4 — Add opt-in signed outbound webhooks with event IDs, bounded retries and delivery inspection (existing webhooks are inbound only).

- Outbound webhooks: migration 0081 (`outbound_endpoints`, `outbound_deliveries`); `apps/server/src/outbound.rs` checks the address against `REPOMEMO_OUTBOUND_HOSTS` at creation and at every send, signs `{timestamp}.{body}` (HMAC-SHA256), retries after 30 s, 2 min, 10 min and 1 h, cancels what is queued when an endpoint is off, and the connector runner queues four events with identifiers only. Test `tests/outbound.rs`.

Checks: static checks pass; the new tests compile but were not executed; nothing was built or run.

## V0.8.3 — Expose last successful sync, coverage, exclusions, backlog and recoverable errors.

- Connector health computed on read (`connector_health`, no migration): eight states, last success and last complete sync, backlog, resume point, exclusions and a classified problem with its recovery step. The cursor is checkpointed after each stored page (GitHub and GitLab), so a failed sync resumes after it and a retry stores nothing twice. Tests: unit tests in `connectors.rs` and `tests/connectors_health.rs`.

Checks: static checks pass; the new tests compile but were not executed; nothing was built or run.

## V0.8.2 — Quarantine affected mirrored evidence when access is revoked or sharing can no longer be established.

- Quarantine: migration 0080 `connector_quarantine`; `Denial` (401, 403, 404) on the tracker client; `confirm_access_loss` asks twice before holding back; the `NOT_QUARANTINED` condition sits in the shared search filter, the three file lists, the export and file detail; `POST /v1/connectors/{id}/release`. Test `tests/connectors_quarantine.rs`. Stale window is the polling interval.

Checks: static checks pass; the new test compiles but was not executed; nothing was built or run.

## V0.8.1 — Preview the selected source partition, copied data and destination audience before importing.

- A connection is previewed and approved: the access check returns `ConnectorPreview` (partition, copies, not copied, audience, `uniform` or `refused`), and connecting needs `approve_sharing: true`, kept as `sharing_approved_by` and `sharing_approved_at` in the connector's metadata (no migration). GitLab confidential issues are refused. Tests added in `tests/connectors.rs` and `connectors_gitlab.rs`.

Checks: static checks pass; the new tests compile but were not executed; nothing was built or run.

## V0.8.0 — Define a connector conformance contract: ownership, audience, cursor, freshness, deletion, rate limits and permission loss.

- Documentation only: `plans/2026-11-18-0.8-connections.md` states the shared-source decision, the eight-fact connector contract with its fixtures, the support matrix (GitHub, GitLab, Jira, Linear), six line rules and the migration each release is expected to add. No code changes.

Checks: static checks pass; nothing was built or run.

## V0.7.20 — Validate a complete small-team project and document coexistence with external trackers.

- Documentation only: `technical/release-evidence-0.7.20.md` (delivered, checked and unchecked, scope not built, tracker coexistence, the nine-step journey sheet, plan corrections). No code, route, setting or migration changes.

Checks: static checks pass; no test, server start or walkthrough was run.

## V0.7.19 — Extend workspace archives for projects, task relations, comments, workflow and schedules.

- Archive format 4: `ArchiveWork` in `domain/archive.rs` (counts added to `ArchiveCounts`), `check_work` in `domain/archive_import.rs` (id integrity, milestone/project agreement, parent and blocker cycles, schedule validity), `storage/archive_work.rs` (`export_work`; `import_work` runs inside the import transaction with the artifact, task and card id maps) and `archive_import.rs` (preserved task numbers, counter upsert with MAX).

Checks: `tests/archive_work.rs` compiles; not executed; static checks pass.

## V0.7.18 — Import and export task CSV with field mapping and a dry-run report.

- Migration 0079 `task_imports` (PK workspace/source_key). `server/task_csv.rs`: a small RFC 4180 reader and `csv_cell` (V0.11.240: every non-empty cell quoted; an apostrophe before `=+-@\t\r` at the start of a cell or after `,` `;` `|` or a tab; `unescape_cell` reverses it; the audit export uses the same function), the mapping resolver with aliases, per-row validation, then `storage::import_task_row`: ledger claim (INSERT OR IGNORE), `take_task_number`, the task and its labels in one transaction. Row key `ext:<id>` or `row:<sha256 of import key and content>#n`.

Checks: `tests/task_csv.rs` and the CSV unit tests compile; not executed; static checks pass.

## V0.7.17 — Publish attributed project status updates with milestone, blocker and evidence links.

- Migration 0078 `project_updates` (`snapshot_json`, `changes_json`, `retracted_at`) and `project_update_links` (label as published; the title now is a correlated subquery restricted to the update's workspace). `storage/project_updates.rs` (`project_snapshot`, `describe_changes`, `publish_project_update` validates every link then inserts in one transaction); the project select reports the newest non-retracted health.

Checks: `tests/project_updates.rs` compiles; not executed; static checks pass.

## V0.7.16 — Create recurring tasks from explicit schedules with an occurrence identity.

- Migration 0077 `recurring_tasks` (`processed_through`, policy, status) and `recurring_occurrences` (PK recurring/date, outcome created|skipped). `storage/recurring.rs`: `occurrence_dates` (pure, with unit tests), `make_due_recurring_tasks` (one transaction per schedule: claim occurrence rows with INSERT OR IGNORE, `take_task_number`, insert the task, advance `processed_through`); `server/recurring.rs` (seven routes, `make_due` called from `maintenance::run_pass` before the reminders).

Checks: `tests/recurring.rs` and the date-rule unit tests compile; not executed; static checks pass.

## V0.7.15 — Add task due/overdue reminders through the existing inbox and digests.

- Migration 0076 `task_reminders` (PK task/user/kind, `due_key`). `task_reminders::send_due` runs in `maintenance::run_pass`: `reminder_kind` is a pure function of the due value and now; `claim_task_reminder` is an upsert whose WHERE only succeeds for a new due value, and the claim is released when nothing was delivered. New `CHOOSABLE_KINDS` entry `task_due`.

Checks: `tests/task_reminders.rs` and the due-rule unit tests compile; not executed; static checks pass.

## V0.7.14 — Add previewed multi-task assignment, labels and milestone updates.

- No migration. `server/task_bulk.rs`: the checks common to all tasks run once (400), then each task is loaded, compared with its `expected_versions` entry, built as `save_as_is` plus the change and saved through `collaboration::save_task` (the shared version-checked path); labels use `set_task_labels` afterwards. `dry_run` stops before any write.

Checks: `tests/task_bulk.rs` compiles; not executed; static checks pass.

## V0.7.13 — Use the same query/view model for the board with keyboard status movement.

- No migration. `task_list::resolve_query` turns parameters and a saved view into one `TaskQuery` (now with `state_id`) for the list and the board; `get_task_board` runs the page query once for each workflow state; `move_task` builds a status-only `NewCollaborationTask` and goes through `collaboration::save_task`, the same path as `PUT /v1/tasks/{id}`, so the version check and `TaskConflict` answer are shared.

Checks: `tests/task_board.rs` compiles; not executed; static checks pass.

## V0.7.12 — Add a paged task list with saved filters for project, milestone, assignee, priority, label and due date.

- Migration 0075 `saved_task_views` (`query_json`). `storage/task_query.rs` builds the page with `QueryBuilder` (`push_filters` shared by the count and the page, a fixed ORDER BY ending on `task.number`); domain `TaskQuery`/`TaskPage`/`TaskView`; `server/task_list.rs` merges a view under explicit parameters and checks workspace read on every use.

Checks: `tests/task_list.rs` compiles; not executed; static checks pass.

## V0.7.11 — Allow named workflow states mapped to stable open/in-progress/blocked/done categories.

- Migration 0074 `workflow_states` (`name_key` unique per workspace) and `workspace_tasks.state_id` (RESTRICT). Built-in states are virtual (`BUILTIN_STATE_CATEGORIES`); `status` stays the category. `storage/workflow.rs` moves tasks in one transaction (`move_tasks` keeps `completed_at`/`version`); `server/workflow.rs` has the routes and `resolve_task_state`, used by `normalize_collaboration_task`.

Checks: `tests/workflow.rs` compiles; not executed; static checks pass.

## V0.7.10 — Add workspace-managed task labels with accessible colors and filters.

- Migration 0073 `task_labels` (`name_key` lower-cased for the unique index) and `task_label_links`. `TASK_SELECT` aggregates a task's labels with `json_group_array` and the row conversion sorts them; the palette and `label_colors` live in the domain crate with a contrast test. `server/task_labels.rs` (six routes); the task list takes `?label=`.

Checks: `tests/task_labels.rs` and the domain colour test compile; not executed; static checks pass.

## V0.7.9 — Add blocks/blocked-by links and a clear blocker explanation.

- Migration 0072 `task_dependencies` (unique pair, CHECK blocker != blocked, both ends ON DELETE CASCADE). `storage/task_dependencies.rs` (`task_blocks_through` breadth-first for cycles, 50-link cap), `server/task_dependencies.rs` (`explain_blockers`, three routes). `TASK_SELECT` adds `open_blocker_count`/`blocks_count`; the detail carries `TaskDependencies`.

Checks: `tests/task_dependencies.rs` compiles; not executed; static checks pass.

## V0.7.8 — Add parent/child tasks separate from checklist steps.

- Migration 0071 `workspace_tasks.parent_task_id` (ON DELETE SET NULL). `storage/task_hierarchy.rs` (`list_child_tasks`, `task_ancestor_ids`, `task_subtree_height`, `MAX_TASK_DEPTH = 5`), `server/task_hierarchy.rs` (`check_task_parent`, the children route). `TASK_SELECT` now computes `child_count`/`open_child_count`; `normalize_collaboration_task` takes the current task instead of separate current ids.

Checks: `tests/task_hierarchy.rs` compiles; not executed; static checks pass.

## V0.7.7 — Group project tasks into named milestones with due dates and completion rules.

- Migration 0070 `project_milestones` and `workspace_tasks.milestone_id` (ON DELETE SET NULL). `storage/milestones.rs` derives counts with correlated subqueries bound to a UTC date and instant (date-only due dates compare against the date); `server/milestones.rs` (seven routes, `check_task_milestone`); the task save keeps/drops the milestone with the project.

Checks: `tests/milestones.rs` compiles; not executed; static checks pass.

## V0.7.6 — Apply optimistic concurrency to task details and status changes.

- Migration 0069 `workspace_tasks.version`. `update_collaboration_task` is one UPDATE with `WHERE id = ? AND (? IS NULL OR version = ?)` and `version = version + 1`, returning `TaskUpdate::{Saved, Stale}`; the server turns Stale into a 409 `TaskConflict {error, current, attempted}` through `TaskSaveError`.

Checks: `tests/task_conflicts.rs` compiles; not executed; static checks pass.

## V0.7.5 — Replace the single-artifact limit with multiple evidence and memory references.

- Migration 0068 `task_references` (kind `evidence|memory_card`, unique per task/kind/target; `workspace_tasks.artifact_id` copied in). `storage/task_references.rs` (`check_reference_target`, add/list/remove, `sync_task_artifact_reference` called after create/update), `server/task_references.rs`; create validates `references` before inserting.

Checks: `tests/task_references.rs` compiles; not executed; static checks pass.

## V0.7.4 — Add task comments, mentions and explicit watching using existing notification preferences.

- Migration 0067 `task_comments`, `task_watchers` (mode `watching|muted`; absence is `default`). `storage/task_discussion.rs` (`task_followers` = creator ∪ assignee ∪ watching − muted), `server/task_discussion.rs` (six routes). `notify_mentions` now returns the ids it told, so `notify_followers` skips them; new `MentionedIn::TaskComment` and notification kind `task_comment` in `CHOOSABLE_KINDS`.

Checks: `tests/task_discussion.rs` compiles; not executed; static checks pass.

## V0.7.3 — Give tasks stable human-readable identifiers, direct URLs and a detail view.

- Migration 0066: `workspace_tasks.number` (unique per workspace, backfilled by creation order), `workspace_task_counters` (`take_task_number` is an upsert with RETURNING inside the creating transaction, also used by the archive import) and `workspace_task_tombstones` (written by the delete). `GET …/tasks/{task_ref}` parses `T-n`/`n`/id, returns `TaskDetail`, and uses the new `ApiError::gone` (410).

Checks: `tests/task_details.rs` compiles; not executed; static checks pass.

## V0.7.2 — Attach decision memories and evidence to a project brief with backlinks.

- Migration 0065 `project_references` (kind `memory_card|evidence`, unique per project/kind/target). `storage/project_references.rs` resolves the title with a correlated subquery restricted to the reference's workspace; `server/projects.rs` adds the brief, add/remove and `citing` routes. Domain `ProjectReference`, `ProjectBrief`.

Checks: `tests/projects.rs` compiles; not executed; static checks pass.

## V0.7.1 — Add workspace-scoped projects with owner, goal, lifecycle and target date.

- Migration 0064 `workspace_projects` (status check `active|on_hold|done|archived`) and `workspace_tasks.project_id` (ON DELETE SET NULL). `storage/projects.rs` (`NewProject`, list/get/create/update/archive), `server/projects.rs` (six routes, `check_task_project`), a shared `TASK_SELECT` in `storage/collaboration.rs`, `NewCollaborationTask.project_id: Option<Option<String>>` (`None` keeps, `Some(None)` removes) and `Default` for it.

Checks: `tests/projects.rs` compiles; not executed; static checks pass.

## V0.7.0 — Specify the lightweight project model and its limits with a sample team journey.

- Documentation only: `plans/2026-11-17-0.7-projects.md` lists the six line rules and, per release, the table and migration number planned (0064 to 0078). No code changes.

Checks: static checks pass; nothing was built or run.

## V0.6.30 — Close the 0.6 line with its walkthroughs recorded as owed and the deferral of OCR stated.

- `technical/release-evidence-0.6.30.md` is the closing record: the line's table, the checks run and not run, the six-step exit journey and its result sheet. It links the test checkpoint (0.6.13), the journey sheet (0.6.26) and the security review (0.6.29).

Checks: documentation check only.

## V0.6.29 — Review the 0.6 knowledge surfaces for security and fix what the review found.

- `approvals::set_policy`, `trash::purge_trash_item`, `search_feedback::resolve_search_feedback` and `organization_templates::save_organization_template` extract `ManagingSubject`. `trash::restore_trash_item` calls `check_incoming` with `trash_artifact_size`. `memory_history::current_hash` takes the card's workspace; `trash::target_exists` filters on it.

Checks: `tests/knowledge_token_scopes.rs` compiles; not executed.

## V0.6.28 — Check the whole archive journey for knowledge, review policy, templates and recovery state.

- `ArchiveApproval.imported`, `WorkspaceArchiveData.trash_left_out` and `ArchiveCounts.trash_left_out` (all `#[serde(default)]`); `export_memory_cards` prepends `imported_approvals`; `workspace_import::template_usable` checks the catalogue and `template_allowed` for the target organization before and after the records are written.

Checks: `tests/archive_roundtrip.rs` compiles; not executed.

## V0.6.27 — Route dates and numbers through one locale-aware formatter and put the core journeys' words in a message catalogue.

- `lib/locale.ts` (`setLocale`, `currentLocale`, `format*`) and `lib/messages.ts` (`t`, `setMessages`, `messageKeys`); `OnboardingChecklist`, `MyWorkPanel` and `ReviewOwnershipPanel` read their strings through `t`, and `web/format.ts` and the 0.6 panels format through `locale.ts`. `localeGroundwork.test.tsx` holds the test-locale, formatter and no-`toLocale` checks.

Checks: `localeGroundwork.test.tsx` compiles; not executed.

## V0.6.26 — Keep focus and layout usable in the first-value, My work and review journeys, and record the manual checks owed.

- `OnboardingChecklist` sets a ref when it toggles and focuses `[data-onboarding-toggle]` once the new button is rendered. `13-narrow-screens.css` gains a `max-width: 640px` block for the 0.6 classes. `technical/journey-checks-0.6.26.md` holds the sheet.

Checks: `onboardingChecklist.test.tsx` compiles; not executed.

## V0.6.25 — Capture an unanswered question or an unhelpful result as a request the owners can answer.

- Migration `0063_search_feedback`; `crates/storage/src/search_feedback.rs` purges by `OPEN_RETENTION_DAYS` (180) and `CLOSED_RETENTION_DAYS` (30) on each read and write, caps open requests per person, and resolves with a conditional `UPDATE ... WHERE status = 'open'` after checking the target in the workspace. Server `search_feedback.rs`; web `SearchFeedbackButton` (RetrievalSection) and `SearchFeedbackPanel` (Settings).

Checks: `tests/search_feedback.rs` compiles; not executed.

## V0.6.24 — Preview a folder move: what is inside, what stays attached and why a move is refused.

- `check_folder_move` (cycle, depth, duplicate name) is shared by `move_folder` and `preview_folder_move`, which counts the subtree with `folder_subtree` and the citations and comments with `json_each` over the subtree's folder ids and reports a refusal in the answer. Web: `FolderMovePreviewNote` in the move dialog.

Checks: `tests/folder_move_preview.rs` and `folderMovePreview.test.tsx` compile; not executed.

## V0.6.23 — Let organization administrators save and version templates that their workspaces can preview and adopt.

- `TemplateResolver` holds `base` (built-in and operator folder), `current` (an `Arc<Catalogue>` behind an `RwLock`) and `owners`; `reload_organization_templates` rebuilds `current` with `Catalogue::extended` from the newest version of each saved template and clears the kept answers. `check_organization_template`, `template_allowed` and `template_summaries_for` scope by organization. Storage `organization_templates.rs` (append-only, owner and version checked in the write); server `organization_templates.rs`; web `OrganizationTemplatesPanel`.

Checks: `tests/organization_templates.rs` compiles; not executed.

## V0.6.22 — Record the deferral of local OCR and say plainly what is and is not searchable.

- No change to ingestion or indexing: `extract_document_text` still returns no text for a scan, and V0.6.21's `index_image_metadata` indexes only an image's name, path and type.

Checks: documentation check only.

## V0.6.21 — Keep and preview images with no AI provider, and show how each one can be found.

- `index_image_metadata` (indexer) writes one `Image details` passage (`representation: image_metadata`); `index_artifact` returns it for an image and `index_image_description` still replaces it. `RepoMemoCore::ensure_upload_allowed` and its call in `upload_artifact` are removed. `imageSearchability` (ImagePreview.tsx) reads the artifact's chunk headings.

Checks: `an upload` test in `tests/workspaces.rs` and `imagePreview.test.tsx` compile; not executed.

## V0.6.20 — Add web tests for the memory history, approval, review ownership, changes and My work panels.

- `apps/desktop/src/test/{memoryHistoryPanel,memoryApprovalPanel,reviewOwnershipPanel,memoryChangesPanel,myWorkPanel}.test.tsx` mock `../lib/sharedApi` and the toast, and wrap the history panel in `ConfirmProvider` with the jsdom `showModal` polyfill used by the other dialog tests. `MyWorkPanel` toasts a failed read and renders nothing for it.

Checks: TypeScript compiles the tests; not executed.

## V0.6.19 — Read one revision directly, page a card's history and state how long it is kept.

- `memory_revisions.rs` shares one `REVISION_SELECT`; `memory_revision` filters by `(card_id, revision)`, `newest_memory_revision` orders by revision with `LIMIT 1`, and `memory_revisions_page` returns `(items, next, total)` using `before` and `limit + 1`. `memory_history::list_revisions` sets `X-Total-Count` and `X-Next-Cursor`; `listSharedMemoryRevisions` reads them through the request's response callback.

Checks: `tests/revision_limits.rs` compiles; not executed.

## V0.6.18 — Make the upload version check part of its write and name the unchecked mode in the API guide.

- `replace_artifact_content_expecting` adds `AND (?6 IS NULL OR updated_at = ?6)` to the `UPDATE artifacts` of the version transaction and refuses with a conflict when no row changed; `replace_artifact_version_staged_expecting` carries the header value from `upload_artifact_version`. Card updates already checked `expected_revision` in their transaction (V0.6.4). docs/API.md §2 names the unchecked mode.

Checks: `tests/write_preconditions.rs` compiles; not executed.

## V0.6.17 — Use one release tag format, `vX.Y.Z`, across the workflows, the guides and the record.

- `scripts/check-release-tag.mjs` exports `tagProblems` and `classifyTags` (`scripts/check-release-tag.test.mjs`); it mirrors the workflows' step `test "$GITHUB_REF_NAME" = "v<package version>"` in `release-images.yml`, `server-archives.yml` and the three desktop workflows without changing them.

Checks: `tag:check` run by hand; `tag:test` not executed.

## V0.6.16 — Correct the stale claims in the release record and add a "built, not validated" status.

- `scripts/check-docs.mjs` reads `✅`, `🧪`, `🔄` and `🔜` rows of each release index and requires a changelog entry for `✅` and `🧪` rows. The stale statements listed in the gap audit (G21) are corrected where they were made.

Checks: documentation check only.

## V0.6.15 — Add a bounded trash with restore for memory cards and uploaded files.

- `crates/storage/src/changes.rs` (migration 0137, `workspace_changes`): triggers keep one row for each file, card, task and project with when it last changed or went, so a program can follow a workspace by a cursor (`GET /v1/workspaces/{id}/changes`). Labels, comments and review states are not told. It is not in archives: an imported workspace starts its own.
- `crates/storage/src/trash.rs`: `trash_memory_card` and `trash_artifact` capture JSON payloads inside the delete transaction (`delete_memory_card_by`, `delete_artifact_by`); `restore_from_trash` re-inserts under the original ids and returns the citations to place for a file; `relink_restored_citation`. Migration `0061_trash` (`trash_items`; blob GC skips `content_hash` values listed there). Server `trash.rs` indexes a restored file and matches passages by chunk hash then index. Web: `WorkspaceTrashSettings`.

Checks: `tests/trash.rs` compiles; not executed.

## V0.6.14 — Carry memory card revisions, citation records, approvals and review in workspace archives (format 3).

- `ARCHIVE_FORMAT_VERSION` is 3. `ArchiveMemoryCard` gains `revisions`, `approvals` and `review` (all `#[serde(default)]`); `export_memory_cards` fills them from `memory_revisions`, `memory_approval_history` and `review_assignment`. `import_card_knowledge` (`archive_import.rs`) inserts revisions in the import transaction with `author_label`, writes approvals into `memory_card_imported_approvals`, resolves the reviewer through `find_user_by_email` and `workspace_role_for_user`, and falls back to the V0.6.12 baseline (`import_baseline = 1`) for an archive without revisions. `MemoryApprovalStatus.imported` and `MemoryRevision.author_label` carry it to the web client. Migration `0060_knowledge_archives`.

Checks: `tests/knowledge_archive.rs` compiles; not executed.

## V0.6.13 — Record what the test checkpoint covers and leave the run to the maintainer.

- `technical/release-evidence-0.6.13.md` is the checkpoint: counts by test attribute at `84ec290` and now, the tests added by area, the static checks that were run and the three results the maintainer records (Rust workspace, web, CI).

Checks: static checks only.

## V0.6.12 — Give every imported memory card revision 1, and repair cards imported without one.

- `archive_import` calls `snapshot_memory_card` for each imported card inside the import transaction; `link_imported_citation` rewrites that baseline when it is still the card's only, unattributed revision. Migration `0059_imported_card_history` inserts revision 1 for cards with no revision (`NOT EXISTS` on `memory_card_revisions`), with empty content hashes.

Checks: the import test in `tests/workspaces.rs` compiles; not executed.

## V0.6.11 — Write a memory card revision's author in the same transaction as the revision.

- `snapshot_memory_card` takes the author and binds it in the `memory_card_revisions` insert; `create_memory_card_by`, `update_memory_card_by` and `restore_memory_revision_by` pass it from `author_user_id` on the create/update requests and the restore route. `attribute_memory_revision` is removed.

Checks: `tests/revision_attribution.rs` compiles; not executed.

## V0.6.10 — Bind a memory card's citations to the content they cited, so history never reads as current by default.

- `RevisionCitation` gains `artifact_id`, `content_hash` and `missing_at_save` in the revision's `citations_json`; `snapshot_memory_card` carries the recorded hash from the newest earlier revision (or the restored one) for a target already cited. `memory_history::with_currency` and `cited_source` (`GET /v1/memory-cards/{id}/revisions/{n}/source`) compare it with `get_artifact_summary` and `list_artifact_versions`; only a `NotFound` means gone. `export_memory_card` and the Ask answer export carry the hashes.

Checks: `tests/citation_durability.rs` compiles; not executed.

## V0.6.9 — Show what changed behind a memory card's "needs review" flag.

- `GET /v1/memory-cards/{id}/changes` (`memory_history::card_changes`): for each `MemoryReviewReason` it finds the artifact version current at the card's `updated_at` (`list_artifact_versions`) and compares it with the current one (`compare_artifact_versions`); `missing_cited_targets` (`memory_revisions.rs`) names removed citations from the newest revision snapshot. Web: `MemoryChangesPanel`; removal reuses the card update with `expected_revision`.

Checks: `tests/card_changes.rs` compiles; not executed.

## V0.6.8 — Add optional approval of a memory card, tied to one revision.

- Migration `0058_memory_card_approvals` (append-only rows `(card, revision, decision, user, note)`; the newest decision for the newest revision decides). `record_memory_approval` checks the revision against `MAX(revision)` in its transaction. `apps/server/src/approvals.rs` builds the status (revision author from V0.6.3, reviewer from V0.6.6, workspace setting `independent_review` through `set_workspace_setting`). Web: `MemoryApprovalPanel`.

Checks: `tests/approvals.rs` compiles; not executed.

## V0.6.7 — Remind reviewers when a review date has passed, through the channels they already chose.

- Migration `0057_review_reminders` (`(item_kind, item_id, user_id)` → `due_at`, `last_sent_at`). `reminder_candidates(window_days)` (`crates/storage/src/review_assignments.rs`) selects due items whose reviewer is an active non-viewer member, not snoozed, and not reminded for this date inside the window. `review_reminders::send_due` runs from `maintenance::run_pass`, uses `profile::delivery(.., "review_due")`, writes a `review_due` inbox notice and/or mail through `MailService::send_to`, and records a reminder only when something was delivered. `review_due` is a new choosable notice kind.

Checks: storage test and `reminder_text` unit test compile; not executed.

## V0.6.6 — Give evidence and memory cards an accountable reviewer and a next-review date.

- Migration `0056_review_assignments` (`(item_kind, item_id)` primary key, `reviewer_label` kept when the account goes). `crates/storage/src/review_assignments.rs` reads assignments with the departed test (no account, deactivated, or no current membership) and lists `due_reviews` / `due_reviews_for`. `apps/server/src/review_ownership.rs` serves the three routes; `review.rs` adds `cause`, `reviewer`, `reviewer_departed`, `next_review_at`, `overdue` to `ReviewItem` and merges due items; `my_work.rs` adds assigned due reviews. Web: `ReviewOwnershipPanel`.

Checks: `tests/review_ownership.rs` compiles; not executed.

## V0.6.5 — Recover an interrupted note or memory-card edit without ever saving it for the person.

- `lib/drafts.ts`: `saveDraft`/`loadDraft`/`discardDraft`/`clearAllDrafts` over `sessionStorage`, key `repomemo.draft.<server>|<user>|<kind>|<id>`, value `{savedAt, base, value}`. `forgetSession` and a changed server in `configureDesktopApi` call `clearAllDrafts`. `MemoryCardDetail` writes the draft 400 ms after the last change while dirty; `EvidenceSection` does the same for the note form.

Checks: `test/drafts.test.ts` type-checks; not executed.

## V0.6.4 — Refuse a save that was based on an older version, so two editors cannot silently overwrite each other.

- `update_memory_card_expecting` (`crates/storage/src/memory.rs`) compares `MAX(revision)` with `expected_revision` inside the update transaction and raises a conflict (`409`); `MemoryCardDetail.revision` tells the editor what to send. `POST /v1/artifacts/{id}/versions` honours `X-RepoMemo-Expected-Updated-At` against `ArtifactSummary.updated_at` (checked before the write). Web: `MemoryCardDetail` keeps form state while editing and shows the conflict panel.

Checks: `tests/edit_conflicts.rs` compiles; not executed.

## V0.6.3 — Keep attributed revisions of a memory card's text and citations, with compare and restore.

- Migration `0055_memory_revisions` (`memory_card_revisions`, unique `(card_id, revision)`, `citations_json` snapshot, backfill of revision 1). `snapshot_memory_card` (`crates/storage/src/memory_revisions.rs`) runs inside the create/update/restore transaction so a revision and its card cannot disagree; the author is set afterwards by `attribute_memory_revision` from the request. `apps/server/src/memory_history.rs` serves list, compare (reusing `repomemo_api::compare_texts`) and restore. Web: `MemoryHistoryPanel` on the card page.

Checks: `tests/memory_history.rs` compiles; not executed.

## V0.6.2 — Add My work, a permission-filtered personal list on the Dashboard.

- `GET /v1/profile/work` (`apps/server/src/my_work.rs`): `list_assigned_collaboration_tasks`, `evidence_reviews_owned_by` and `unread_mentions_for` (`crates/storage/src/knowledge.rs`) all join `workspace_memberships` with the expiry test; `token_reaches` filters limited tokens. Web: `MyWorkPanel` on the Dashboard, cache key `accountKeys.myWork`.

Checks: `tests/my_work.rs` compiles; not executed.

## V0.6.1 — Add a getting-started checklist to the workspace Overview that follows real progress.

- `GET|PUT /v1/workspaces/{id}/onboarding` (`apps/server/src/onboarding.rs`, `require_workspace_read`). Steps come from `onboarding_steps(&OnboardingFacts)`; `StorageEngine::onboarding_facts` (`crates/storage/src/knowledge.rs`) counts artifacts, indexed artifacts, memory cards with `links` rows, and workspace memberships. Migration `0054_onboarding_dismissals` holds `(user_id, workspace_id)` only; nothing is stored per step.
- Web: `OnboardingChecklist` above the Overview metrics, refreshed by live events.

Checks: `tests/onboarding.rs`, not executed; `test/onboardingChecklist.test.tsx` passes (3 tests).

## V0.6.0 — Open the trusted-knowledge line with its journeys, vocabulary and a shared test fixture.

- `plans/2026-11-01-0.6-trusted-knowledge.md` is the line's reference. `apps/server/src/tests/knowledge_fixture.rs` builds the situation (no provider, no mail; owner, org member, workspace-only viewer; current, `outdated` and deleted evidence with a card on each) and `knowledge_fixture(label)` is reused by later 0.6 tests.

Checks: The fixture and its test compile and lint; the test was not executed.

## V0.4.105 — Record the final 0.4 candidate and the limits of its validation.

- The final candidate evidence matrix separates local source checks from pending exact-commit workflows, image scans, clean installs and live desktop validation.
- Record the unchanged migration 0044 in the migration lock; it was missing its checksum.
- The maintainer authorized implementing the 0.5 line while live evidence stays pending; no distribution is newly certified ready and no push or tag is made.

Checks: Static checks, TypeScript, 92 web files / 496 tests and production npm audit pass. Rust tests pass (622 passed, four existing ignores), as do documentation and release-note checks. Sandbox filesystem refusals are recorded separately from test outcomes.

## V0.5.0 — Open the team-access and identity implementation line.

- Adopt the expanded release plan through V0.5.19 and preserve the following proposed lines. Existing guests, ownership transfer, audit export and citation editing are foundations, not new features.
- Add the team-access guide and correct stale citation-editing and cross-workspace-filter descriptions.
- The documentation checker follows the current minor index and checks every available release index. Live evidence remains pending under the maintainer's implementation-overlap decision.

Checks: Version, documentation and release-note checks pass. This release changes no runtime behavior; the preceding candidate test results are historical evidence, not a new live sign-in test.

## V0.5.1 — Configure and check a sealed OpenID Connect provider.

- System administrators can save and check one provider from System settings. Credentials are sealed, never returned, and must be replaced when the issuer or client ID changes.
- Discovery enforces public HTTPS, same-origin endpoints, pinned DNS, no redirects or proxy, bounded responses and timeouts, and advertised code/PKCE/RS256/client_secret_post support. Enabling repeats discovery/key checks; sign-in itself follows in the next releases.
- Migration 0045 stores server identity settings outside workspace archives. Configuration changes use the existing audit trail; the team-access guide records protocol and provider limitations.

Checks: Four focused Rust tests and two UI tests pass. TypeScript, generated types, styles, accessibility, migration, version and documentation checks pass. Static UI review fixes applied. Live provider and visual validation remain pending.

## V0.5.19 — Close the team-access line with operating guides and a walkthrough record.

- New [team-access operating guide](../docs/TEAM_ACCESS_OPERATIONS.md): the order to set things up in, joiner, mover and leaver procedures, guest and token handling, recovery for lost two-step devices, provider outages and half-finished enrollment, the audit export to keep, and an explicit list of residual limits. The team-access reference, user guide, administrator guide and docs index now describe what shipped instead of what was planned.
- [The closing record](technical/release-evidence-0.5.19.md) writes the line's exit journey (ten steps across setup, joining, a restricted workspace, groups, a guest, a limited token, two-step sign-in, offboarding, required provider sign-in and the audit) and four recovery rehearsals, each with a result sheet.
- **Nothing in the walkthroughs has been performed:** no provider, browser, desktop app or container was available and no test was executed, so every result is pending and the line's exit journey has not passed on the supported distribution. No distribution is newly certified.

Checks: Version, migration lock (53 files), generated types, styles, accessibility, documentation links and TypeScript pass; clippy for the storage and server crates (all targets) and formatting pass. The existing templates-crate lint failure is unrelated. No test was executed and nothing was built or run.

## V0.5.18 — Verify the access matrix across roles, guests, tokens and restricted workspaces.

- One matrix test has twelve actors (owner, administrator, member, viewer, guest, a guest after the end date, an outsider, an organization administrator who was not added, a system administrator, a member's session and two limited tokens) try the same reads, administration routes, export, event stream and policy change on a restricted workspace, then checks that every refusal is a 403 that matches a workspace that does not exist, that the workspace is absent from lists and cross-workspace search, and that nobody's membership changed. A second test checks that what existed before 0.5 keeps its meaning.
- An audit of every handler that takes a workspace, file or task identifier found each one reaches the same membership check (which already covers expiry and token limits), and the health and map caches are filled only after that check, so no gap needed a code change.
- The matrix corrected a claim in the V0.5.11 guide: only the workspace owner can change the access policy; a system administrator who is not the owner opens the workspace as an administrator but cannot. The guide and a code comment now say so.

Checks: Two tests were written (the matrix and the upgrade defaults); clippy (server, storage), formatting, version, migration and documentation checks pass. Neither test was executed, and a provider, the desktop app and a browser were not exercised.

## V0.5.17 — Add two-step sign-in enrollment, recovery and administrator screens.

- Profile › Two-step sign-in sets up an authenticator app (key and link, no QR code) and turns on only after a right first code, then shows ten recovery codes once and asks for confirmation that they were saved; replacing the codes and turning it off need the password and a code, and the panel warns when two or fewer codes remain.
- The sign-in page and the password reset page ask for the authentication code when an account needs one, and a wrong code leaves the reset link valid. System › Users marks accounts with two-step on and offers Remove two-step sign-in…, the only recovery for someone who lost both device and codes: it needs the administrator to confirm identity outside RepoMemo and type the person's email, signs them out everywhere and is audited. There is no support backdoor.
- Not included: a server-wide requirement to use two-step sign-in, and QR codes. System users now report whether two-step is on (generated types updated).

Checks: Two UI tests cover enrollment (disabled until a right code, codes shown until kept) and the password-and-code proof for turning it off. Generated types, clippy (server, storage), formatting, TypeScript, styles, accessibility, version and documentation checks pass. Tests were compiled but not executed; no screen was seen in a browser.

## V0.5.16 — Add optional TOTP enforcement for local-password accounts with single-use recovery codes.

- An account can turn on time-based one-time passwords (RFC 6238, SHA-1, six digits): `start` returns a sealed-at-rest secret and the `otpauth://` address, `confirm` with a first valid code turns it on and returns ten recovery codes once, kept only as hashes. Unconfirmed secrets enforce nothing.
- With it on, a correct password alone never opens a session: sign-in and the sign-in that ends a password reset answer `403 mfa_required` until a current code or an unused recovery code is sent. Each time step is accepted once, so a seen code is refused on replay; a recovery code works once. Wrong codes count as failed sign-ins and lock the account. Turning it off or replacing the codes needs the password and a code.
- A full system administrator can remove a second factor for someone who lost both device and codes; it ends their sessions and is audited. The sign-in page asks for the code when needed. Enrollment and recovery screens follow in V0.5.17; identity-provider sign-in is not covered and stays the provider's responsibility. Migration 0053 holds the sealed secret, the last step and the recovery hashes.

Checks: Two server unit tests (RFC 6238 vectors, step window and replay), one storage test (sealed secret, step and recovery single use) and one server journey test (no code, wrong code, replay, recovery code, reset link, administrator reset) were written. Clippy (server, storage), formatting, migration, TypeScript, styles, accessibility, version and documentation checks pass. Tests were compiled but not executed.

## V0.5.15 — Limit API tokens to chosen workspaces and add a token inventory.

- A personal access token can be limited to one to fifty workspaces its owner can open. A limited token cannot read, search, export or stream any other workspace and does not see them in lists, the dashboard, tasks or notices; the system scope cannot be limited. It still ends at its expiry and, because each request checks its owner's current membership, stops working in a workspace as soon as the owner loses access there.
- Tokens made before this release stay unlimited, as before (migration 0052 adds nothing to them). An owner can narrow one in place with Limit…; a limited token cannot be made unlimited again.
- System › Users lists every live token with owner, scope, workspace limit, expiry and last use, and lets a full system administrator revoke any of them (audited). Secrets are never shown.

Checks: One server test covers a limited token (allowed and refused workspace, list, creation refusals, narrowing an older token, inventory access, loss of access and administrator revocation); two UI tests cover the picker and the narrowing. Generated types, clippy (server, storage), formatting, migration, TypeScript, styles, accessibility, version and documentation checks pass. Tests were compiled but not executed.

## V0.5.14 — Unify offboarding with a preview of ownership, tasks and reviews.

- System › Users gains **Offboard account…**: a preview of what the account owns, its open tasks and reviews and what will end, a chosen recipient, then ownership transfer, task and review reassignment (with a workspace activity line each) and deactivation in one step. Creators stay creators; nothing is rewritten.
- Everything that can refuse is checked before anything changes: the caller's own account, an already deactivated one, the last system administrator (so the server never has none) and a recipient who cannot open the workspaces with open tasks or belong to the places that change owner. Owners always keep an owner: the previous one stays an administrator, as in any transfer.
- The result reports whether revocation was verified (no active session, token, sent invitation or open task left) and the audit trail records `user_offboarded`. The older Deactivate action is unchanged.

Checks: One server test covers the preview, every refusal before any change, the hand-over, verified revocation, the ended session and the last-administrator refusal; two UI tests cover the dialog. Clippy (server, storage), formatting, TypeScript, styles, accessibility, version and documentation checks pass. Tests were compiled but not executed.

## V0.5.13 — Add expiry and renewal to guest workspace membership.

- Owners and administrators give a guest (a workspace member outside its organization) an end date in People › Guests: the end of a UTC day, in the future and within a year; it can be renewed or removed. Organization members and owners cannot have one, and administrators cannot change another administrator's date.
- At the end date the guest loses the workspace everywhere the one membership check is used: list, dashboard, search, tasks, exports and reads, events (an open stream closes at the deadline) and personal tokens. The membership stays on record, so renewal restores the same role. Setting, renewing and removing a date are audited; the end itself is recorded once as `guest_access_expired` by the hourly maintenance pass, though access ends on time without it.
- Migration 0051 adds the end date and its audit marker. Existing memberships keep no end date.

Checks: One storage test covers the end of access across every listing and its restoration on renewal, plus the audit once; one server test covers who may set a date and its validation; two UI tests cover the panel. Clippy (server, storage), formatting, migration, TypeScript, styles, accessibility, version and documentation checks pass. Tests were compiled but not executed.

## V0.5.12 — Show effective access and its origin before access changes.

- The workspace People page lists everyone who can open it and why (added directly, follows the organization role, granted by a provider group, with the group named) and names the system administrators who can open it without a membership. `GET /v1/workspaces/{workspace_id}/effective-access` serves it to workspace administrators.
- Changing the shared/restricted policy now previews and confirms its effect first (`POST …/access-policy/preview`); the group-mapping preview also lists the existing group-granted memberships a changed mapping would release at the holders' next sign-in.
- A restricted workspace stays undisclosed to people who were not added, organization owners and administrators included: it is absent from their list, dashboard and cross-workspace search, and a hidden address answers like a missing one. System administrators remain the stated exception.

Checks: One server test covers the hidden workspace for an outsider and an organization administrator (list, search, identical answers for hidden and missing addresses, denied effective-access) plus the owner's origins and the preview; the UI test covers origins and the confirm step. Clippy (server, storage), formatting, TypeScript, styles, accessibility, version and documentation checks pass. Tests were compiled but not executed.

## V0.5.11 — Add shared and restricted workspace membership policy.

- A workspace is now **shared** (people who join the organization are added with a role that follows theirs, as before) or **restricted** (nobody is added because of an organization role, now or later; it starts with its creator alone as its owner). Owners choose it when creating a workspace and in People › Who joins automatically; every existing workspace is migrated as shared, so nobody gains or loses access.
- Changing the policy adds and removes nobody. Restricting turns organization-following memberships into the workspace's own so a later organization role change cannot alter them; sharing again adds nobody already in the organization. The change is recorded in the workspace activity and the system audit. A full system administrator keeps the unchanged ability to open every workspace; that power is separate and stated in the guide.
- Migration 0050 adds the policy column. `GET`/`PUT /v1/workspaces/{workspace_id}/access-policy` are new.

Checks: One server test covers a member joining the organization (enrolled in the shared workspace, not the restricted one), policy changes that move nobody, owner-only change and a refused value; two UI tests cover the panel. Clippy (server, storage), formatting, migration, TypeScript, styles, accessibility, version and documentation checks pass. Tests were compiled but not executed.

## V0.5.10 — Close the identity track with an evidence record and a provider rehearsal.

- Record what V0.5.1–V0.5.9 deliver and how each is evidenced in [the V0.5.10 record](technical/release-evidence-0.5.10.md). No live provider was available, so provider sign-in, the desktop and container paths and outage recovery are written as a ten-step rehearsal with a result sheet that is entirely pending; nothing is claimed as passed.
- The record notes an existing, unrelated clippy failure in the templates crate (a newer-toolchain lint) and that no test was executed by the author. The identity track closes as built and compiled, not live-validated; no distribution is newly certified.

Checks: Version, migration lock, generated types, styles, accessibility, documentation and TypeScript checks pass; clippy for the storage and server crates (all targets) passes. No test was executed; live provider journeys are pending.

## V0.5.9 — Review the identity work and close its findings.

- A static review of redirects, account linking, discovery, tokens and recovery found 0 high, 1 medium and 1 low finding, both fixed: [the review](security/2026-10-29-identity-review.md).
- Medium: a provider sign-in someone else started could be completed by their target and polled by the starter. The provider return page now shows an eight-digit confirmation code that the starting window must type; three wrong codes cancel the sign-in. Low: a back-channel logout token without `exp` could be replayed; its identifier is now remembered for the whole acceptance window.
- *Since V0.11.119 (audit SA-1, first part)* the provider callback only checks the identity token and seals its claims, the provider and the flow context in the flow row. Linking the identity, enrolling, accepting an invitation and copying groups happen in `POST /v1/auth/identity/complete`, after the proof and the confirmation code, so a callback that is never completed links nothing and grants no group. A refusal that used to show at the callback (an email already in use, a domain not allowed, a missing invitation) now shows when the code is entered.
- Four informational findings are accepted and written down (pending-flow pool, group access until the next sign-in, interrupted enrollment, sessions kept when enforcement starts).

Checks: Two storage tests (the code gate) and a changed server test (no code, wrong code, right code, replay) cover the medium; the UI test was rewritten for the code step. Clippy (server, storage), formatting, TypeScript, styles, accessibility, version and documentation checks pass. Tests were compiled but not executed.

## V0.5.8 — Extend the audit trail and its export with identity events.

- Provider enrollment, sign-in and failed sign-in, provider enable/disable/replacement, domain, group-mapping and session-limit changes join the existing linking, enforcement, break-glass, group-sync and back-channel logout events in the one system audit trail. Details are fixed sentences with no token, code, secret, subject or provider response.
- The audit export gains `scope=identity` (System › Audit › Events) for only the identity and sign-in events as JSON lines or CSV; the default is unchanged and the download is still itself audited, naming the scope. No second audit store is created.

Checks: One storage test covers the identity scope for pages and counts (including a look-alike action); clippy (server, storage), formatting, TypeScript, styles, accessibility, version and documentation checks pass. Tests were compiled but not executed.

## V0.5.7 — Add provider logout, back-channel logout and an absolute reauthentication deadline.

- Every session that began with the provider carries a hard reauthentication deadline (12 hours by default, 1–720 in System settings) that refresh rotation never extends, so a disabled provider identity cannot refresh forever. Without logout notices that deadline is the documented maximum access window.
- Signing out after a provider sign-in leads to the provider's end-session page when it has one (the system browser on desktop). OpenID Connect back-channel logout at `/v1/auth/identity/backchannel-logout` validates the signed token (signature, issuer, audience, events, no nonce, freshness, single-use `jti`) and ends every session of the linked account; each use is audited.
- Migration 0049 stores the provider session fields on refresh tokens and the used logout-token identifiers. Front-channel logout is not supported.

Checks: One server test (deadline enforced, carried through rotation) and one storage test (logout lookup, repeated-token refusal) were written; clippy (server, storage), formatting, migration, TypeScript, styles, accessibility, version and documentation checks pass. Tests were compiled but not executed; no real provider logout was exercised.

## V0.5.6 — Map allowlisted provider groups to existing memberships without inferring ownership.

- System administrators map provider groups (from a configurable ID-token claim) to organization or workspace roles. Ownership is never mapped, targets must exist, and a preview shows what a named person's groups would add, change, remove or keep before anything is saved or applied.
- Groups are applied at provider sign-in. Only memberships a mapping created are changed or removed; direct grants, owners and roles edited after a sync are kept. A token without the claim, or a sync failure, changes nothing and never blocks sign-in; a sign-in that changes memberships records a system audit event.
- Migration 0048 adds the server-level table of grants a mapping made.

Checks: One storage test covers preview without change, add, remove, direct-grant and owner protection; clippy (server, storage), formatting, migration, TypeScript, styles, accessibility, version and documentation checks pass. Tests were compiled but not executed.

## V0.5.5 — Require provider sign-in with guarded break-glass administrator access.

- System administrators can require provider sign-in. Saving needs an enabled, checked provider, the saving administrator's own linked account, and one to five named break-glass system administrators.
- While required, password login, registration and password-reset sign-in are refused for everyone except those break-glass accounts; each use is recorded in the system audit trail. If none of them is still an active administrator, any active system administrator keeps a password path, so access cannot be lost entirely.
- The sign-in page leads with the provider and keeps the password form behind an "Administrator sign-in" (break-glass) step. Disabling the provider or changing its issuer is refused until the requirement is removed. Existing sessions and password-only servers are unchanged.

Checks: One server test covers member refusal, break-glass success, registration refusal, the no-usable-break-glass fallback and turning enforcement off; clippy (server, storage), formatting, TypeScript, styles, accessibility, version and documentation checks pass. Tests were compiled but not executed.

## V0.5.4 — Add provider sign-in to the browser and the desktop app.

- The sign-in page offers "Continue with <provider>" when a provider is enabled, and an invitation for a new account can be accepted through it. The browser opens the provider in a new tab; the desktop app opens the system browser and the original window waits for the single-use result.
- Cancel, Open it again, provider refusal, the five-minute expiry and a changed provider setting each return to the form with a toast and the local sign-in intact.
- The profile page lists the linked provider and starts explicit linking without replacing the current session.

Checks: Two UI tests (success, cancellation, failure, expiry) were written and compiled; TypeScript, generated types, styles, accessibility, version and documentation checks pass. Tests were not executed; live browser and desktop journeys remain pending.

## V0.5.3 — Link provider identities to accounts only by explicit proof or invitation.

- An authenticated session can start linking its own account (`GET`/`POST /v1/profile/identity`); the callback requires the provider proof and that session's unchanged version. A provider subject cannot be moved to another account, and an email change never changes the account behind an issuer/subject pair.
- New-account enrollment takes an `invitation_token` on sign-in start, a verified provider email matching the invitation and the domain allowlist. An email already in use is refused with a pointer to explicit linking, never merged.
- Migration 0047 adds an enrollment confirmation flag: a new identity cannot sign in until invitation acceptance completes. The sign-in session carries the account's session version, so a session revoked mid-flow is refused.

Checks: One new storage test covers subject reassignment, email takeover, revoked-session linking and unconfirmed enrollment; clippy (server, storage), formatting, migration, version and documentation checks pass. Tests were compiled but not executed; real-provider journeys remain pending.

## V0.5.2 — Add the OIDC authorization, callback and session handoff.

- Add single-use state, nonce and S256 PKCE, a fixed public callback, bounded token exchange and RS256 validation of issuer, audience, authorized party, expiry and fresh authentication.
- Only a linked issuer/subject can receive the existing session. A separate initiating-client proof consumes the result once; cancellation, expiry, replay and provider changes refuse sign-in. Browser refresh tokens use the existing HttpOnly cookie.
- Migration 0046 adds identity pairs and sealed five-minute handoffs with a server-wide cap. Explicit linking and enrollment follow in V0.5.3; no email-only linking is introduced.

Checks: Seven focused Rust tests pass, including real signed token cases, wrong proofs, expiry, replay and session issuance. Cargo check, formatting, migration, version and documentation checks pass. Real-provider/client journeys remain pending.

---

## The mindmap

```mermaid
mindmap
  root((RepoMemo tech))
    Web client
      React 18 plus Vite SPA
      Hand-rolled router
      sharedApi fetch wrapper
      Access token in sessionStorage
      Fetch-based SSE reader
    HTTP API
      Axum 0.8 server
      157 operations under v1
      JWT HS256 extractor with session versions
      Personal access tokens
      Role guards per request
      Workspace AI policy and quotas
      SSE event stream
    Core
      RepoMemoCore facade
      Ingestion
      Indexer and tree-sitter
      Retrieval FTS5 plus vectors
      Git repository sync
      AI providers
    Storage
      SQLite WAL via sqlx
      36 migrations
      Content-addressed blobs with garbage collection
      Encrypted provider keys
      Job and activity observers
    Runtime
      Env config
      CORS origin list
      Configurable body limit
      Rate limits and sign-in lockout
      Security headers and panic catching
      Background maintenance
      Graceful shutdown
      Worker stub
    Quality
      163 Rust tests
      No frontend tests
      CI on every push
      Known risks
```

---

## 1. System context

```mermaid
flowchart LR
  subgraph Browser
    SPA["React SPA<br/>SharedWebApp.tsx<br/>(Vite :3021)"]
  end
  subgraph Server["repomemo-server (Axum :3020)"]
    R["Router + CORS + Trace + BodyLimit"]
    A["AuthenticatedSubject<br/>JWT extractor"]
    H["Handlers + role guards"]
    BUS[WorkspaceEventBus]
  end
  subgraph Core["crates/api · RepoMemoCore"]
    ING[ingestion]
    IDX[indexer]
    RET[retrieval]
    AI[ai]
  end
  ST[("storage<br/>SQLite WAL<br/>+ blobs dir")]
  OLL[Your model server]
  OR[Cloud providers]

  SPA -- "JSON + Bearer JWT" --> R --> A --> H
  H --> Core
  H -- "collab, auth, activity" --> ST
  Core --> ST
  AI --> OLL
  AI --> OR
  ST -. "JobObserver / ActivityObserver" .-> BUS
  BUS -. "SSE (fetch reader)" .-> SPA
```

**The same React bundle has two runtimes.** `apps/desktop/src/App.tsx` checks `"__TAURI_INTERNALS__" in window`:

- In **Tauri**, it renders `DesktopApp` (since V0.2.49, [DesktopApp.tsx](../apps/desktop/src/components/DesktopApp.tsx)): with a saved server it renders `SharedWebApp` against that server, without one `DesktopConnect`, the address screen. *Since V0.3.5* there is nothing else: the desktop window's second mode (a standalone app that reached Rust through 30 Tauri commands) is deleted along with its commands (V0.3.6), `App.tsx` is a dozen lines, and `DesktopApp` forgets the two storage keys that mode left (`repomemo.desktop.mode`, `repomemo.desktop.handoff`).
- In a **browser**, it renders `SharedWebApp`, which calls the HTTP API through `lib/sharedApi.ts`, which re-exports the area modules of `lib/api/` (V0.11.2).

---

## 2. Workspace layout and crate graph

```mermaid
flowchart TD
  server[apps/server] --> api[crates/api]
  server --> storage
  server --> domain
  server --> ai
  console["apps/console (repomemo-console)"] --> domain
  console -. "HTTP" .-> server
  tauri[apps/desktop/src-tauri] --> api
  tauri --> domain
  api --> ai[crates/ai]
  api --> ingestion[crates/ingestion]
  api --> indexer[crates/indexer]
  api --> retrieval[crates/retrieval]
  api --> storage[crates/storage]
  api --> git[crates/git]
  indexer --> ingestion
  retrieval --> storage
  storage --> domain[crates/domain]
  ingestion --> domain
  indexer --> domain
  ai --> domain
```

| Unit | Responsibility | Key file(s) | Size |
|---|---|---|---|
| `crates/domain` | Serde DTOs shared by every layer: `ArtifactSummary`, `Chunk`, `Citation`, `WorkspaceRole`…, and the console banner | [lib.rs](../crates/domain/src/lib.rs) | ~1,370 LOC |
| `crates/storage` | `StorageEngine`: the sqlx pool, migrations, blob I/O, **all SQL**, observers, secrets, environments. Since V0.1.71 `lib.rs` (engine, row types, helpers, about 1,500 lines) is joined by `users`, `organizations`, `activity`, `collaboration`, `artifacts`, `search`, `memory`, `jobs` and `providers`, next to `access`, `repo`, `system` and `setup`. One writer connection (`pool`) and a read pool (`reader()`) | [lib.rs](../crates/storage/src/lib.rs), [migrations/](../crates/storage/migrations) | ~8,500 LOC |
| `crates/ingestion` | File discovery, type and language detection, binary sniffing, business document extraction and previews ([documents.rs](../crates/ingestion/src/documents.rs)), repository file rules ([repo.rs](../crates/ingestion/src/repo.rs)) | [lib.rs](../crates/ingestion/src/lib.rs) | ~2,400 |
| `crates/indexer` | Chunking (Markdown by heading, structure-aware code chunks for TS/TSX/JS, Python, Rust, Go, Java, C# and PHP, 100-line windows as fallback) and tree-sitter symbols. Exports `INDEXER_VERSION` | [lib.rs](../crates/indexer/src/lib.rs) | ~950 |
| `crates/retrieval` | FTS query sanitising, hybrid FTS + vector merge. Since V0.2.178 the ranking is a `RankingProfile` the caller passes to `hybrid_search`: a list of rules (so far *lifecycle*: verified evidence by a factor), `apply_profile` multiplies a passage's score by the product of the factors it matches, rescales to at most 1 and sorts; `general()` is the one rule that has always been there (verified x 1.1), pinned by a test against the V0.2.162 figures. Since V0.2.179 the rules also select by kind of evidence (`ArtifactType`), by kind of document (`document_kind`, the ledger's own file types) and by folder (`path_matches`, a tiny glob: `/`, `*` inside a name, `**` for folders, any start, case-insensitive, never a regular expression); the product of the factors that match one passage is held between 1/1.5 and 1.5 (`MAX_PRODUCT`). Since V0.2.180 a *recency* rule prefers recent evidence (`recency_factor`: `max_factor` for a file changed just now, the part above 1 halving every `half_life_days`), reading the files' `updated_at` for the results only (`artifact_updated_times`, one query over the ids on the page) | [lib.rs](../crates/retrieval/src/lib.rs) | ~220 |
| `crates/ai` | `AiProvider` trait (an OpenAI-compatible provider in `openai.rs`; `chat` with message roles, tools and token usage, `generate` on top of it; `chat.rs` holds the tool-call types, model traits and the JSON tool protocol), with Ollama and OpenRouter implementations over `reqwest` (rustls), outbound URL checks, LLM rerank | [lib.rs](../crates/ai/src/lib.rs) | ~950 |
| `crates/git` | Read-only `git` CLI access: resolve a branch, list a commit's tree, stream blobs through `git cat-file --batch` | [lib.rs](../crates/git/src/lib.rs) | ~400 |
| `crates/mail` | *Since V0.2.9.* Outgoing mail: `compose` (addresses checked, no control characters in any header, RFC 2047 and base64 for non-ASCII) and `send`, an SMTP submission client that only speaks TLS (implicit or `STARTTLS`, never plain text), checks the certificate against the public roots plus `REPOMEMO_SMTP_CA_FILE`, resolves the name itself and refuses link-local, cloud-metadata and (unless listed in `REPOMEMO_SMTP_ALLOWED_HOSTS`) private addresses, with timeouts at every step. Tested against a scripted TLS server | [lib.rs](../crates/mail/src/lib.rs) |
| `crates/templates` | *Since V0.2.164.* Workspace templates ([technical/workspace-templates.md](technical/workspace-templates.md)): `TemplateDefinition` (`format`, the `meta` block and, since V0.2.168, `starter_folders`; since V0.2.171 `sections` with, since V0.2.172, its `landing`; since V0.2.173 `labels`; since V0.2.174 `overview`; since V0.2.175 `evidence`; since V0.2.176 `assistant` and `retrieval`; since V0.2.178 `ranking`; since V0.2.181 `health`), the `limits` of the format, `parse` and `validate` (an unknown key, an unknown value or a value out of its bound is refused, every problem is reported with its line when the JSON reader found it) and `general()`, defined in code; since V0.2.165 the `Catalogue` of built-in templates, which `build.rs` collects from `definitions/*.json` with no Rust edited (`get`, `list` with `general` first then by name, files that cannot be used left out and named). Depends on serde only; nothing depends on it yet | [lib.rs](../crates/templates/src/lib.rs) | ~400 |
| `crates/api` | `RepoMemoCore` facade: import, index, search, summarize, ask, memory cards, plus the assistant, knowledge map, health checks, embeddings and repository sync, overview and stack modules | [lib.rs](../crates/api/src/lib.rs) | ~5,500 |
| `apps/server` | Axum router, auth, authorization, collaboration handlers, SSE, background queues, System area, logging, setup, environments, access links and tokens. Since V0.1.71 `lib.rs` holds the router and state (about 770 lines), with the handlers in `auth`, `access_control`, `profile`, `organizations`, `workspaces`, `artifacts`, `collaboration`, `retrieval`, `ai`, `streams`, plus `requests`, `errors`, `config`, `serve`, `web_session` and `tests/` | [lib.rs](../apps/server/src/lib.rs), [events.rs](../apps/server/src/events.rs), [system.rs](../apps/server/src/system.rs), [access.rs](../apps/server/src/access.rs) | ~16,500 |
| `apps/console` | `repomemo-console` terminal client for the admin console (§8c) | [main.rs](../apps/console/src/main.rs) | ~870 |
| Web client | SPA, API client, types, layout, about 20 components. `SharedWebApp.tsx` is the shell (about 340 lines) with the pages in `src/web/` (`WorkspaceDetail.tsx` about 150, with `useLiveWorkspace.ts`, `LiveStatus.tsx` and `SectionContent.tsx` beside its sections in `src/web/workspace/`); *since V0.2.95* the System area is one file per page in `src/web/system/`, the repositories pages in `src/web/repositories/`, the setup wizard in `src/web/setup/` (a `StepFrame` and one component per step) and the knowledge map in `src/web/map/`, none over 300 lines (`test/splitModules.test.ts` keeps it so); the desktop `App.tsx` 12 lines since V0.3.5 (it was 2,750) | [SharedWebApp.tsx](../apps/desktop/src/SharedWebApp.tsx), [sharedApi.ts](../apps/desktop/src/lib/sharedApi.ts), [types.ts](../apps/desktop/src/types.ts), [SharedLayout.tsx](../apps/desktop/src/components/SharedLayout.tsx) | ~10,900 (plus ~2,700 CSS) |

**Layering note.** The server calls `RepoMemoCore` for evidence, indexing, search, AI and memory. It calls **`StorageEngine` directly** for auth, organizations, memberships, tasks, comments, lifecycle, notifications, saved searches, activity and jobs. Both use **one shared `StorageEngine`**, created with `RepoMemoCore::from_storage(storage.clone())`, so writes made inside the core still fire the server's observers.

---

## 3. Runtime and configuration

### Server (`ServerConfig::from_env`, [lib.rs](../apps/server/src/lib.rs))

| Env var | Default | Notes |
|---|---|---|
| `REPOMEMO_JWT_SECRET` | — (**required**) | Must be at least 32 characters, or startup panics. |
| `REPOMEMO_SERVER_ADDR` | `127.0.0.1:3020` | Bind address. |
| `REPOMEMO_SERVER_DATA_DIR` | unset | Environment folder to attach at startup: a name (`main`) or `workspace-data/main`. Must be directly inside `workspace-data/` (relative to the CWD, git-ignored) and be empty or a valid RepoMemo environment; checked at startup, and the server refuses to start otherwise. Set, the server is **pinned**: every start attaches it, and a switch made in the web app lasts until the next restart. Unset: the server re-attaches the environment last chosen in the web app (`workspace-data/.last-environment`), or starts detached with the environment menu (§8b-ter). Holds `repomemo.sqlite`, `blobs/`, `logs/`, `secret.key`. |
| `REPOMEMO_ALLOWED_ORIGIN` | `http://127.0.0.1:3021` | The CORS origins, comma-separated (`*` is refused). Allowed methods are GET, POST, PUT, PATCH and DELETE. Allowed headers are `Authorization`, `Content-Type`, `X-RepoMemo-Filename` and `X-RepoMemo-Folder-Id`; `X-Total-Count` and `Retry-After` are exposed. |
| `REPOMEMO_SERVICE_NAME` | `repomemo-server` | Returned by `/health`. |
| `REPOMEMO_SECRET_KEY` | unset | *Hardening.* Key material for encrypting provider API keys at rest (§6.6). Unset: a random key in `<data dir>/secret.key`. |
| `RUST_LOG` | unset | A raw tracing filter. When set it replaces the per-category levels until a system administrator sets levels in System › Settings › Logging (§8c). Security events use the `audit` target. |
| `REPOMEMO_LOG_FORMAT`, `REPOMEMO_LOG_TO_FILE`, `REPOMEMO_LOG_RETENTION_DAYS` | `text`, `true`, `14` | Console format, daily log files and their retention (§8c); all changeable at run time |

*Hardening* added settings for registration, token lifetimes, rate limits and lockout, AI quotas and allowed AI hosts, repository roots, automatic repository syncing and background maintenance. Each has a safe default; the full table is in [DEVELOPMENT_COMMANDS.md](../docs/DEVELOPMENT_COMMANDS.md#optional-server-settings). An invalid value stops the server at startup, naming the variable. A JWT secret that is too repetitive (fewer than 8 distinct characters) is refused.

Tower layers, outermost first: `CorsLayer` (credentials allowed for the listed origins), `DefaultBodyLimit` (1 MiB, `JSON_BODY_BYTES`, since V0.2.152 review S5-5; files are not bound by it: an upload and a new version are streamed to disk and stopped at `REPOMEMO_MAX_UPLOAD_MB` (10 MiB by default) as the bytes arrive (since V0.2.153), and an import at `REPOMEMO_MAX_IMPORT_MB`; since V0.2.52 the twelve public endpoints and the webhook receivers set their own, 64 KiB and 1 MiB, with a route-level `DefaultBodyLimit`, and avatars theirs), `TraceLayer`, *since V0.2.160 (review P20)* a compression layer (`compression.rs`: gzip and Brotli when the client asks, for JSON and text of 1 KiB or more; never an event stream, a download, a range answer or a format already compressed), a security-headers middleware (`X-Content-Type-Options: nosniff`, `X-Frame-Options: DENY`, `Referrer-Policy: no-referrer`, `Cache-Control: no-store` and a `default-src 'none'` CSP, each only when the handler did not set its own) and `CatchPanicLayer`, which turns a handler panic into the usual JSON 500 instead of a dropped connection. *Since V0.2.161 (review P21)* `shed_load` ([load.rs](../apps/server/src/load.rs)) sits inside it: it counts the requests being served and refuses one at once past `REPOMEMO_MAX_IN_FLIGHT` (`503 overloaded`) or, for one account (the signature-checked session user or the personal access token), past `REPOMEMO_MAX_IN_FLIGHT_PER_ACCOUNT` (`429`), both with `Retry-After`; `/health*`, `/v1/auth/*`, setup, invitation links and the event streams are not counted. The count and the refusals are in `/v1/system/metrics`.

**Process.** `main.rs` serves with the peer address attached (`into_make_service_with_connect_info`, used by the rate limits) and shuts down gracefully on Ctrl-C or SIGTERM, letting in-flight requests finish. `GET /health/ready` answers 200 when the database responds and 503 otherwise.

### Web client

| Setting | Where | Value |
|---|---|---|
| `VITE_REPOMEMO_API_URL` | `apps/desktop/.env` | Defaults to `http://127.0.0.1:3020`. |
| Dev server | [vite.config.ts](../apps/desktop/vite.config.ts) | Port `3021`, `strictPort`, started with `npm run web:dev`. |
| Token storage key | `sessionStorage["repomemo.shared.access-token"]` | Scoped to the tab. |
| Theme key | `localStorage["repomemo.theme"]` | |

Run commands are in [docs/DEVELOPMENT_COMMANDS.md](../docs/DEVELOPMENT_COMMANDS.md).

---

## 4. Request lifecycle, authentication and authorization

```mermaid
sequenceDiagram
  participant B as Browser
  participant X as Axum extractor
  participant H as Handler
  participant S as StorageEngine
  participant C as RepoMemoCore
  B->>X: HTTP request with Bearer token
  X->>X: decode HS256, check iss=repomemo-server, exp
  X-->>H: AuthenticatedSubject with user_id
  H->>S: workspace_role_for_user(user, ws)  (require_* guard)
  alt no membership / insufficient role
    H-->>B: 403 forbidden
  end
  H->>C: domain operation
  C->>S: SQL / blob I/O
  H->>S: record_workspace_activity (best effort)
  S-->>H: ActivityObserver → WorkspaceEventBus
  H-->>B: 200, 201 or 204 JSON
```

### Authentication

- Passwords are hashed with **Argon2** (default params and a random salt) on the blocking thread pool. The length limit is 12–1024.
- Access tokens are **HS256 JWTs** with claims `sub`, `email`, `iss`, `iat`, `exp` and `ver`. The TTL is 60 minutes by default (`REPOMEMO_ACCESS_TOKEN_TTL_MINUTES`). **Refresh tokens** (migration 0016) are opaque, stored as SHA-256 hashes, rotated on every use and valid 30 days; presenting a rotated token again revokes the whole family. The web client refreshes silently on a 401.
- **Session versions** (*hardening*, migration 0018). `users.session_version` is stamped into each access token as `ver`, and the extractor refuses a token whose version no longer matches (one primary-key lookup per request), so a deleted user's tokens also stop working. Changing the password and `POST /v1/auth/logout-all` bump the version and revoke every refresh token: every session ends at once, not when its token expires. The password change returns a fresh session (`TokenResponse`) for the device that made it.
- `AuthenticatedSubject` implements `FromRequestParts`. If a handler takes it as an argument, the handler is protected.
- **Personal access tokens** (migration 0023, [access.rs](../apps/server/src/access.rs)). A bearer value starting with `rmp_` is looked up by SHA-256 instead of decoded as a JWT. It must not be revoked or expired, and its user must exist. The subject carries `token: Some(TokenGrant { token_id, read_only, admin, system })` (*since V0.2.140*, migration 0037, the `admin` scope: read and write plus the routes that grant access, delete, repoint, link or export, taken by `ManagingSubject`, which lets only a session or an `admin` token through, on every method; an open event stream also ends when its token is revoked or expires; the `system` scope, since V0.1.67, migration 0024: read and write plus System changes; only administrators can create one, and `require_system_change` lets only a session or such a token through) and the user's current session version, so open event streams still end when sessions are ended. *Since V0.1.64 (review L2):* what a token may reach is marked by the extractor each handler takes, not by a path list. `AuthenticatedSubject` accepts tokens but refuses read-only ones on anything other than GET/HEAD. *Since V0.2.143 (decision 22, reviews E3 and E4)* two System settings (Accounts) bound what an ordinary account can do on its own: `organization_creators` (`administrators`, the default, or `everyone`) is checked by `create_organization`, and `local_repository_linkers` (`system_admins`, the default, or `workspace_admins`) by `connect_repository` and `check_repository` when the link is not remote; "administrators" are system and app administrators. `GET /v1/session` carries `can_create_organizations` so the web client hides the button; the setup wizard asks both. `ServerConfig::for_test` starts them open (`everyone`, `workspace_admins`) so the tests of everything else are unchanged. `ManagingSubject` (V0.2.140, decision 23, review E5) is the extractor of invitations (create, revoke), member and role changes, deleting or renaming a workspace or organization, AI providers and policy, repository and connector links with their tokens, deploy keys and webhooks, and workspace export and import; a read, read-and-write or `system` token gets 403 there. `SessionSubject` refuses every token (403): token management, `/v1/profile/password`, `/v1/auth/logout-all`, `/v1/invitations/accept`, `/v1/system/environment/detach`, the system and app administrator grants and reset links, and (second pass N2) changes to run-time settings. `ReadingSubject` lets a read-only token make a POST that only reads: workspace and memory-card search, `…/artifacts/query`, `…/ask` and `/v1/system/console`, whose handler refuses `--yes` from it. A new account-security handler must take `SessionSubject`. Last use is written at most every 5 minutes. Tokens survive password changes and the user's own sign-out-everywhere; System › *Sign out everywhere* and (since V0.1.65, second pass N5) a used reset link revoke them.
- **Invitation and reset links** ([access.rs](../apps/server/src/access.rs), storage `access.rs`). Secrets are two UUIDv4s in hex, stored as SHA-256 and found by hash lookup. *Since V0.1.64 (review L3):* the web paths are `/invite#<secret>` and `/reset-password#<secret>`, so the secret never reaches a server, and the SPA sets `no-referrer`. Registration with `invitation_token` skips the closed-registration check only for the invited email; joining happens on `accept`, which marks the invitation used with a conditional update first and gives it back if the membership change fails. Maintenance deletes links a week after they expire.
- Login returns the same `invalid_credentials` error whether the email is unknown or the password is wrong, and an unknown email is checked against a fixed Argon2 hash so the response time does not reveal which emails have accounts.
- **Throttling** (*hardening*, [security.rs](../apps/server/src/security.rs)). *Since V0.2.145 (review E11)* limits and lockouts count an IPv6 client by its /64 (`ClientIp::limit_key`; logs keep the full address), `hash_password` and `verify_password` take a place at a gate of twice the cores and answer `429` with `Retry-After` when none is free (`hashing_gate`), and the rate-limit and lockout maps hold at most 100,000 keys: past that, expired windows go, then the oldest, and a lockout is never evicted. Sign-in and registration are limited per client address (30 per minute by default), and session refreshes, which every open tab makes and which cannot be guessed, get a separate bucket four times as large. Failed sign-ins lock the account for that address after 10 consecutive failures, and for every address after 50, for 15 minutes; the answer is 429 `rate_limited` with `Retry-After`. Counters are in memory (one server process). *Since V0.1.67:* a sign-in that carries a refresh token of the account (`refresh_token` in the login body) skips the lockout (`known_device`, review L10), and the client address is the TCP peer, or, only when `REPOMEMO_TRUST_PROXY` is on and the peer is loopback or in `REPOMEMO_TRUSTED_PROXIES`, the rightmost `X-Forwarded-For` entry no trusted proxy added (`security::client_ip`, review M3).
- **Input and logs (*V0.2.146*, reviews E12, E13, E18).** A new address (`normalize_new_email`: account, invitation, address change, first administrator) has exactly one `@` between two non-empty parts and no white space, control or text-direction character; looking one up stays lenient (`normalize_email`). `require_name` (display, workspace and organization names) refuses control characters and the bidirectional marks and overrides (`is_hidden_character`); artifact titles keep the length check only (`require_title`), because a repository can hold a file name no person would be given. Stored values are left. The sign-in address is logged with `?` (Debug), so a line break cannot start a line of its own in the text console log. `git_command` for local repositories starts from an empty environment and keeps only `PATH`, the home and temporary folders, `LANG` and `LC_ALL` (`KEPT_VARIABLES`), as the remote commands do, so git sees no `REPOMEMO_*`, token or key variable and no stray `GIT_*`.
- **Registration** is closed by default (`REPOMEMO_ALLOW_REGISTRATION`, since V0.1.67, review M1); the first account can still register, and an invitation always allows its address. `/health` no longer reports it. Passwords go through `validate_password` (12–1024 characters, not in a list of common ones, five different characters, not the email name; review L7). Member forms do not add people who are not in the organization or workspace yet: `invitation_required` (409), the same for known and unknown addresses (review M4).
- **Transport** (review M9). `check_transport` refuses a bind beyond loopback unless `REPOMEMO_PUBLIC_URL` is `https://…`, `REPOMEMO_TRUST_PROXY` is on or `REPOMEMO_ALLOW_INSECURE_HTTP` is set; an HTTPS public URL adds `Strict-Transport-Security` (`security::HeaderPolicy`). `repomemo-console` prints a warning for plain `http://` to a non-loopback host.

### Authorization

The server resolves the caller's role **per request** from `workspace_memberships` or `organization_memberships`. Guards return the role, so handlers can apply finer rules.

**System administrators** (`users.is_system_admin`, migration 0019) are loaded with the session version by the extractor, so a granted or removed role applies on the next request. `require_workspace_read` and `require_organization_read` (through `effective_workspace_role`) give them **admin** in every workspace and organization, owner where they own it, without a membership row; every finer guard and escalation rule builds on that, so owner-only actions stay with owners. `GET /v1/workspaces` and `/v1/organizations` list everything for them, `GET /v1/session` reports `is_system_admin`, and storage lets them create workspaces in any organization. The first account of a server becomes one (when none exists), as do accounts listed in `REPOMEMO_SYSTEM_ADMIN_EMAILS` that exist at startup. *Since V0.1.64 (review H4):* registering a listed address no longer grants the role, since email addresses are not verified; it logs a warning, as does a listed address with no account at startup. The last one cannot be removed. Without any, the server logs a warning at startup.

**App administrators** (`users.is_app_admin`, migration 0021) may use the whole System API and pages (`require_system_admin` accepts either flag) but get **no wildcard access**: every place that grants an administrator role in all organizations and workspaces (`effective_workspace_role`, `require_organization_read`, the all-organizations and all-workspaces lists, the event stream recheck, avatar viewing) still checks `is_system_admin` only. *Since V0.1.67 (decision 1, review M8):* app administrators **read** the System pages and run jobs and maintenance. `require_full_system_admin` guards everything else: the system administrator role and the app role, run-time settings, ending sessions, unlocking, reset links, raw log files and detaching the environment. Workspace activity log records are hidden from app administrators.

| Guard | Passes for |
|---|---|
| `require_workspace_read` | any workspace role. *Since V0.2.149 (review E7a)* every route that names an artifact calls it on the artifact's **summary** first (`readable_artifact_summary` and `writable_artifact_summary` in `artifacts.rs`); only a caller who passes gets the detail, so a refused request starts no document reader |
| `require_workspace_write` | owner, admin, member |
| `require_workspace_admin` | owner, admin. Also gates `GET /v1/artifacts/{a}/chunks` |
| `require_workspace_owner` | owner |
| `require_organization_read/admin/owner` | the equivalent roles at org level |

Other rules:

- For **resource-scoped routes** (`/v1/artifacts/{id}`, `/v1/tasks/{id}`, `/v1/comments/{id}`…), the handler first loads the resource to find its `workspace_id` and then applies the guard.
- **Author-or-moderator** checks apply to deleting tasks, to editing or deleting comments and (since V0.1.65) to deleting saved searches. *Since V0.1.65 (second pass N4):* the author path needs a writer role, so someone downgraded to viewer no longer changes their old content.
- **Escalation rules** live in the member-upsert handlers. Nobody can grant `owner`, and (since V0.1.65, second pass N3) nobody can change the role of a current owner either, not even the owner themselves (400), so a workspace or organization never loses its owner through the member list. An admin cannot grant `admin` and cannot modify or remove an owner or admin.
- **Membership propagation** happens in SQL inside storage transactions:
  - `create_shared_workspace` copies all org members into the workspace.
  - `upsert_organization_member` adds the user to every workspace of the org, with the matching role, except that (since V0.1.65) it never lowers a workspace the person owns. *Since V0.2.142 (migration 0038, review E9)* it writes `origin = 'organization'` rows and changes only rows of that origin: a role a workspace set itself (`upsert_workspace_member` writes `origin = 'direct'`) is left alone, and a member of the organization that a workspace removed (`remove_workspace_member` records it in `workspace_membership_removals`) is not brought back; rejoining the organization after leaving it starts afresh. Removing an organization member removes them from every workspace, owned ones included (second pass N8: no ownership transfer yet).
  - `upsert_workspace_member` writes the workspace row only (since V0.1.64, review H1; it used to add the user to the organization and so to every workspace in it). `list_organizations_for_user` also returns, with `guest: true`, the organizations where the user only belongs to some workspaces, so the web client can list them; a guest has no organization role and no access to its other workspaces.
- `can_inspect_index` (owner, admin) controls who receives chunks from `GET /v1/artifacts/{a}`. The server strips them for everyone else; the SPA only hides the button and the overview chunk count.
- `GET …/capabilities` returns `capabilities_for_role(role, may_use_ai)`. The SPA uses it **only to hide UI**. The server remains the authority.
- **AI policy** (*hardening*, [ai_access.rs](../apps/server/src/ai_access.rs)). Each workspace sets the lowest role that may trigger AI (`ai_min_role` in `workspaces.settings_json`: `viewer` by default, `member` or `admin`), via `GET/PUT /v1/workspaces/{ws}/ai-policy` (read: any member; write: owner or admin). Ask, the AI overview, repository summaries and the assistant's AI actions check it (403 otherwise; the assistant answers that AI is kept to other roles and still runs lookups and searches), and each user has an hourly AI quota (`REPOMEMO_AI_REQUESTS_PER_HOUR`, 120 by default; 429 when used up). `can_use_ai` and `can_generate_ai_overview` follow the policy. *Since V0.1.74 (review M12):* background image descriptions and embedding batches are counted per workspace per day (`REPOMEMO_BACKGROUND_AI_PER_DAY`, 2000; `BackgroundAiBudget` in `RepoMemoCore`, in memory, UTC days). A workspace that spent it pauses embedding (the job fails with the reason; maintenance resumes it) and its images wait for the next indexing retry.

### Error envelope

```json
{ "error": { "code": "bad_request|unauthorized|invalid_credentials|forbidden|conflict|internal_error", "message": "…" } }
```

`map_storage_error` (also used for core and repository errors) answers from the **kind** of the error, not from its words (*since V0.1.71*, review L6): an error created with `repomemo_domain::not_found!`, `invalid!` or `conflict!` carries a `DomainError` that `classify` finds through `context` layers and becomes 404, 400 or 409 with its message; a database uniqueness violation (`repomemo_storage::is_unique_violation`) becomes 409; anything else becomes 500 with a generic message and the cause in the log. New validation or lookup failures in the storage and api crates must use the macros, or they are 500s. Rate limits answer 429 `rate_limited` with a `Retry-After` header. Provider settings are validated before they are saved, so every validation failure is a 400 with its message.

---

## 5. HTTP API reference (214 operations under `/v1`)

Counted as method and path pairs (`node scripts/list-routes.mjs`): 204 in the main router (`routes()` in [lib.rs](../apps/server/src/lib.rs), the two health routes included), 4 platform routes ([environment.rs](../apps/server/src/environment.rs)) and 3 avatar routes ([avatars.rs](../apps/server/src/avatars.rs)), plus nothing else. Every route with its guard and request and response types is in [api-reference.md](technical/api-reference.md), and `npm run docs:check` fails when a route has no row.

Guard legend: **pub** = no auth, **auth** = any valid JWT or personal access token, **R/W/A/O** = workspace read / write / admin / owner, **oR/oA/oO** = organization read / admin / owner. "→ activity" means the call records a `workspace_activity` row and so emits an SSE `activity` event. **F** = system administrators only (`require_full_system_admin`), and *change* = a session or a `system` token (`require_system_change`).

### Identity and session

| Method | Path | Guard | Notes |
|---|---|---|---|
| GET | `/health` | pub | `{service,status,authentication}` |
| GET | `/health/ready` | pub | 200 when the database answers, 503 otherwise |
| GET | `/v1/setup` | pub | `{state, onboarding}` with `state` new, finishing or complete (§8b-bis) |
| POST | `/v1/setup/verify-code` | pub | `{code}` → 204; new server only; wrong codes count towards a lockout |
| POST | `/v1/setup/admin` | pub | `{code, email, display_name, password}` → 201 `TokenResponse`; creates the first system administrator; 409 once one exists |
| GET | `/v1/setup/checks` | system admin, finishing | server checks with status and advice (database, data folder, key, git, LibreOffice, origins, repository folders, AI hosts, public address, client addresses, backups, logs) |
| POST | `/v1/setup/complete` | system admin, finishing | completes the setup for good; 409 afterwards |
| GET | `/v1/platform` | pub | `{attached, environment, folder, pinned_environment}`; `pinned_environment` is the folder `REPOMEMO_SERVER_DATA_DIR` names, null when the web app's choice is remembered |
| POST | `/v1/platform/environments/list` | code | `{code}` → folders of `workspace-data/` with `valid`/`empty`/`invalid` and the reason; 403 on a wrong code (lockout after 10); 409 when attached |
| POST | `/v1/platform/environments/create` | code | `{code, name, database_url?}` → creates `workspace-data/<name>` and attaches it; 409 if the folder exists. With `database_url` (V0.12.110) the data is kept in that PostgreSQL database, refused with what it lacks before any folder is made; the address is kept in `database.sealed`, encrypted with the environment's key |
| POST | `/v1/platform/environments/database` | code | `{code, database_url}` → `{database, missing}`: connects, changes nothing, and names what a new environment would lack there; 409 when `REPOMEMO_DATABASE_URL` sets the database |
| POST | `/v1/platform/environments/attach` | code | `{code, name}` → verifies the structure, then attaches; 400 with the reason when invalid |
| POST | `/v1/system/environment/detach` | system admin | ends every session, stops background work, closes the database, back to detached; 204 |
| POST | `/v1/auth/register` | pub | 201 `TokenResponse`, 409 if the email exists, 403 when registration is closed, 429 when rate-limited. V0.2.18: with open registration, mail ready and a public address, and no invitation, `202 {message}` for every address (a new one gets its account and a link; a known one, a mail to its owner) |
| POST | `/v1/auth/login` | pub | `TokenResponse`, 401 `invalid_credentials`, 429 when rate-limited or locked out |
| POST | `/v1/auth/refresh` | pub | `{refresh_token}` → a new `TokenResponse` with a rotated refresh token; 401 for an unknown, expired or reused token, and *since V0.2.144* **409** for a token rotated less than 30 seconds ago (another tab of the same browser): nothing is revoked and the cookie is left alone, so the caller asks again with the cookie it holds now. For web clients the token comes from the `repomemo_refresh` cookie (`__Secure-repomemo_refresh` over HTTPS, the old name read once and cleared) and the new one is set as a cookie (`refresh_token` is empty in the body) |
| POST | `/v1/auth/logout` | pub | `{refresh_token}` (or the cookie) → 204, revokes that refresh token and clears the cookie |
| POST | `/v1/auth/logout-all` | auth | 204. Ends every session of the caller, on every device. Personal access tokens are kept unless the optional body `{revoke_tokens: true}` asks to revoke them too (the web app ticks that by default) |
| GET, PUT | `/v1/profile/notification-preferences` | A | the choosable kinds (`task_assigned`, `evidence_mention`) with their channel; `PUT {kind, channel}`, `400` for another kind or channel. `profile::delivery` reads it when the notice is made |
| POST | `/v1/auth/verify-email` | pub | `{token}` → `{email}`; `410` for an unknown, used, expired or outdated link (the account's address changed). Verifies the account the link was made for |
| POST | `/v1/profile/email/verify` | A | sends the account's link again, 3 an hour (`429`); `{verified, sent}` |
| PUT | `/v1/profile/email` | session | `{email, current_password}`: asks for the new address (since V0.11.122): the account keeps its verified address, a link goes to the new one and a notice to the old one, and the address is replaced only when the link is used (`409` when another account uses it then or now). With no mail set up the address is applied at once and stays unverified, as before |
| POST | `/v1/auth/forgot-password` | pub | `{email}` → `202` and one fixed message, whatever the address, mail setup or limits (same words, status and no lookup before answering; the work is a spawned task). Rate-limited by the sign-in limits of the client address (`429`) and silently to 3 mails an hour per address. When the address has an account and mail is ready: `create_password_reset` with a **1-hour** life (`created_by` is the account itself), a mail through the outbox (kind `password_reset`, link `/reset-password#…` from `REPOMEMO_PUBLIC_URL`) and an in-app notification `password_reset_issued`. Using the link is the existing `POST /v1/auth/password-reset` |
| POST | `/v1/auth/password-reset/preview` | pub | `{token}` → `{email, display_name, expires_at}`; 410 for a used, replaced or expired link; rate-limited like sign-in |
| POST | `/v1/auth/password-reset` | pub | `{token, password}` → `TokenResponse`. Sets the password, ends every session, revokes the account's personal access tokens (since V0.1.65), lifts lockouts, records `password_reset_used`. A refused password does not use up the link |
| POST | `/v1/invitations/preview` | pub | `{token}` → target name, organization, role, inviter, expiry, `account_exists`; 404 unknown, 410 used, withdrawn or expired; rate-limited |
| POST | `/v1/invitations/accept` | auth (session only) | `{token}` → `{target_type, target_id, organization_id, role}`. The caller's email must be the invited one and the inviter must still be allowed to grant the role; never lowers an existing role → activity `member_joined` |
| DELETE | `/v1/invitations/{i}` | A / oA of its target | withdraws a pending invitation; 409 when already used or withdrawn |
| GET, POST | `/v1/profile/tokens` | auth (session only) | list (not revoked, expired included) / create `{name, scope, expires_in_days}` with scope `read`, `write`, `admin` or `system` (administrators only) and 7, 30, 90 or 365 days → `{token, secret}` (secret shown once). An `admin` or `system` token also needs `current_password` (counted against the account like a failed sign-in) and, with two-step sign-in, `mfa_code`. Every new token is announced by a `token_created` notice and, when mail is set up, by mail |
| DELETE | `/v1/profile/tokens/{t}` | auth (session only) | revokes one of the caller's tokens |

### System administration ([system.rs](../apps/server/src/system.rs))

Every route requires a system administrator (**S**); changes are recorded in `system_audit_events` and logged under `audit`.

| Method | Path | Guard | Notes |
|---|---|---|---|
| GET | `/v1/system/overview` | S | instance, storage (with `database` since V0.12.118: backend, version, connections and the tables read most without an index), statistics, background queues, maintenance status, traffic since start (with requests per minute for the last hour), protection counters, front-end clients seen in 24 h, log capture state, and since V0.2.189 `template_files` (the operator's templates folder, the templates it added and each file it left out with the place and the reason; since V0.2.190 also `templates`, every template the server offers with its version and source: `code`, `built-in` or `custom`) |
| GET | `/v1/system/usage?days=` | S | activity per day (zero-filled) and by action, top people, per-workspace footprint and activity; 1–365 days |
| GET | `/v1/system/users` | S | every account with its direct memberships (`organizations`: id, name, role; `workspaces`: id, name, role, organization), organization count, active sessions and last connection |
| PUT | `/v1/system/users/{u}/system-admin` | S (system admin only) | `{enabled}`; 409 for the last system administrator |
| PUT | `/v1/system/users/{u}/app-admin` | S | `{enabled}` |
| POST | `/v1/system/users/{u}/sessions/end` | S | ends every session of the user and revokes their personal access tokens |
| POST | `/v1/system/users/{u}/unlock` | S | clears the user's sign-in lockouts → `{cleared}` |
| POST | `/v1/system/users/{u}/deactivate` | S (system admin; session or `system` token) | V0.2.16. Ends sessions, personal access tokens, pending links and the invitations the account sent, in one transaction → `{personal_tokens_revoked, invitations_withdrawn}`; 409 for oneself, the last active system administrator, and an owner of an organization or workspace |
| POST | `/v1/system/users/{u}/anonymize` | S (system admin; session or `system` token) | V0.2.17. `{confirm}` is the account's address; only for a deactivated account that owns nothing; removes its personal data for good → `{memberships_removed, notices_removed, conversations_removed, summaries_rewritten}` |
| POST | `/v1/system/users/{u}/reactivate` | S (system admin; session or `system` token) | V0.2.16. The account signs in again with its password; 409 when it is not deactivated |
| POST | `/v1/system/users/{u}/password-reset` | S (session only; a system administrator's account needs a system administrator) | `{token, path, expires_at}`: a one-time link for 24 hours, replacing older ones; audited `password_reset_issued` |
| GET, PUT | `/v1/system/settings` | S (PUT: session only since V0.1.65, second pass N2) | run-time settings with value, default and who changed them, plus read-only environment facts. PUT `{values:{key:value}}` validates every value before saving any |
| DELETE | `/v1/system/settings/{key}` | S (session only since V0.1.65) | back to the environment default. The console's `settings set/reset --yes` also needs a console opened with a password |
| GET | `/v1/system/logs?level&category&workspace&q&after&limit&day` | S | log events, newest first: recent ones from memory, or a day's file with `day=YYYY-MM-DD` (last 16 MiB read). `category` is `security`, `activity`, `jobs`, `http`, `ai`, `database` or `server`; `workspace` keeps events with that `workspace_id` |
| GET | `/v1/system/logs/files` | S | the day files kept, plus the logging setup in force: levels per category, console format, file output, retention, effective filter |
| GET | `/v1/system/logs/files/{day}` | S | a day's file as a download (`application/x-ndjson`); audited |
| GET | `/v1/system/audit?limit` | S | system audit trail |
| GET | `/v1/system/audit/export?format=&from=&to=` | F + change | V0.2.46. A streamed download (`application/x-ndjson` or `text/csv`) of the audit events of a range, oldest first, read in pages of 1,000 by `(created_at, id)`. `format` `jsonl` (default) or `csv`; `from` and `to` are days (UTC, both included) or RFC 3339 times (`to` excluded); the file stops at the moment the export began. `X-Total-Count` is the number of events. Audited as `audit_exported` before the first byte. `400` for a bad format, date or an empty range |
| GET | `/v1/system/jobs?status&limit` | S | jobs across workspaces, with workspace names |
| GET | `/v1/system/events` | S | **SSE** of `job` (and `resync`) events from every workspace, for the Jobs page; no activity events, so app administrators see no workspace content. Ends when the token expires, the sessions end or the System role is removed (§8) |
| GET | `/v1/system/maintenance` | S | maintenance status |
| POST | `/v1/system/maintenance/run` | S | runs a full pass now; 409 while one runs |
| GET | `/v1/system/backups` | S | backups (manifest each, with `encryption` when sealed), the state of the running or last backup or restore, folder, keep, interval, free disk, `encryption_enabled` |
| POST | `/v1/system/backups` | F + change | starts a backup in the background → 202; 409 while a backup or restore runs |
| POST | `/v1/system/backups/copy` | F + change | V0.2.43. Copies the backups that have no checked second copy yet → 202; 400 when `REPOMEMO_BACKUP_COPY_DIR` is not set; 409 while a backup or restore runs |
| DELETE | `/v1/system/backups/{name}` | F + change | → 204; the name must be one the server wrote |
| POST | `/v1/system/backups/{name}/restore` | F + change | `{environment, database_url?}` → 202 (`database_url`, V0.12.115: the empty PostgreSQL database a backup made on PostgreSQL is restored into, required for one and refused for the others); copies into `workspace-data/<environment>` (a valid new name that does not exist) and opens it to verify; the key is `REPOMEMO_BACKUP_KEY`, or since V0.3.24 `REPOMEMO_BACKUP_KEY_PREVIOUS` when that is what the backup was made with |
| POST | `/v1/system/backups/{name}/reseal` | F + change | V0.3.24. → 202; reads the backup with the previous key and writes it afresh with the current one under `<name>.resealing.partial`, then swaps the folders (`replace_folder`: the old one stays whole as `<name>.set-aside` until then, and `clear_leftovers` puts it back if the swap was cut) (`reseal_backup`, `BackupCipher::reseal_file`, a chunk at a time); refuses a backup the current key already opens, a plain one, or one without `REPOMEMO_BACKUP_KEY_PREVIOUS`; the listing says `sealed_with` (`current`, `previous`, `neither`) |
| GET | `/v1/system/metrics` | F; token needs `system` | OpenMetrics text (§8c) |
| POST | `/v1/system/console` | S | `{command}` → `{command, summary, dry_run, view, data}`. Runs one console line through the matching System handler (same rights, same audit); changes are dry runs without `--yes`, and an applied change also records `console_command`. 400 for usage. See [admin-console.md](technical/admin-console.md) |
| GET | `/v1/system/console` | S | what a console shows when it opens, for the web page and the terminal client alike: `banner`, `tagline`, `tips`, `version`, `user`, `role` and the command catalog (`name`, `usage`, `summary`, `changes`) |
| GET | `/v1/session` | auth | the user and their workspace memberships |
| GET, PUT | `/v1/profile` | auth | GET includes a 365-day `activity_by_day` |
| POST | `/v1/profile/password` | auth | 200 `TokenResponse` for this device; every other session ends. Requires `current_password`; `revoke_tokens: true` also revokes the personal access tokens |
| GET | `/v1/profile/tasks` | auth | tasks assigned to the caller |
| PUT, DELETE | `/v1/profile/avatar` | auth | PUT takes the raw image (`Content-Type` must match the bytes), 204. DELETE removes it. 20 changes per hour per user |
| GET | `/v1/users/{user_id}/avatar` | auth | the image, or 204 when there is none or the caller shares no organization or workspace with that user (system administrators see all) |
| GET | `/v1/notifications` | auth | |
| POST | `/v1/notifications/read-all` | auth | 204 |
| POST | `/v1/notifications/{id}/read` | auth | scoped to the caller's user_id |

### Organizations

| Method | Path | Guard | Notes |
|---|---|---|---|
| GET, POST | `/v1/organizations` | auth | GET: the caller's organizations, plus (since V0.1.64) those where they only belong to some workspaces, with `guest: true`; every organization for a system administrator. POST makes the caller owner |
| PUT | `/v1/organizations/{org}` | oO | rename |
| GET | `/v1/organizations/{org}/members` | oR | |
| PUT | `/v1/organizations/{org}/members` | oA | upsert by email and propagate to workspaces |
| DELETE | `/v1/organizations/{org}/members/{user}` | oA | the owner cannot be removed |
| GET, POST | `/v1/organizations/{org}/invitations` | oA | pending invitations / create `{email, role}` (admin or member) → `{invitation, token, path}`, token shown once. Only owners invite admins; 409 when already a member |

### Workspaces, administration and AI

| Method | Path | Guard | Notes |
|---|---|---|---|
| GET | `/v1/workspaces` | auth | the caller's workspaces, with role |
| GET | `/v1/dashboard` | auth, heavy | `{workspaces:[{workspace_id, artifact_count, active_task_count, memory_card_count, artifact_bytes, evidence_by_day, breakdown, template}]}` (`breakdown`, V0.14.172: files by type and review status, code files by language, indexed files, tasks by priority, overdue, blocked and done in 30 days; one more query) for every workspace the caller can open, from three grouped queries. Since V0.2.187 `template` is `null` for General and otherwise `{id, name, headline}`, where `headline` is `{card, value}` or `null`: the template comes from the settings listed with each workspace (no read for each), and a headline that needs a count beyond the three (`code_symbols`, `sources`) is one more grouped query for the workspaces that name it |
| POST | `/v1/workspaces` | auth + org owner/admin | the org check happens **in storage**, not in a guard. Since V0.2.168 an optional `template_id` (an id the catalogue lacks is `400` and creates nothing) saves the choice and makes the template's starter folders in the same transaction |
| PUT, DELETE | `/v1/workspaces/{ws}` | O | rename → activity. DELETE cascades through FKs |
| PUT | `/v1/workspaces/{ws}/icon` | A | `{icon}` (a slug of at most 40 characters of `a-z`, `0-9`, `-`; null or empty resets) → `{icon}`; kept as `icon` in the workspace settings object (no migration), read by the client from `workspace.settings.icon`; the client owns the icon set (`web/workspaceIcons.tsx`) and shows the default for an unknown key → activity `workspace_icon_updated` |
| GET | `/v1/templates` | any signed-in | *Since V0.2.167.* The catalogue as a picker lists it, `general` first: `{id, version, name, summary, icon, custom}` for each (`custom` since V0.2.189: true for a template that came from `REPOMEMO_TEMPLATES_DIR`), none of the blocks |
| GET | `/v1/workspaces/{ws}/template/file?id=&name=` | A, session or token | *Since V0.2.191.* The workspace's setup as a template file to download: the template in force with the adjustments saved on it folded in, under the `id` and `name` asked for, `meta.version` 1, as JSON that passes the checks of every template file (`Content-Disposition: attachment; filename="<id>.json"`, `Cache-Control: no-store`). Nothing of the workspace is in it. `409` for an id the server already has (`general` and the built-in and custom templates), `400` naming `meta.id` or `meta.name` for a value a template file refuses |
| GET | `/v1/templates/{id}` | any signed-in | *Since V0.2.177.* A template of the catalogue as a person looks at it before choosing it (`TemplateDetail`): the same resolved blocks as the workspace's own answer, without any workspace's choice; `404` for an id the catalogue lacks |
| GET, PUT | `/v1/workspaces/{ws}/template` | GET R; PUT A, session or `admin` token | *Since V0.2.167.* GET answers the template in force (`template`), where it came from (`source`: `default`, `workspace` or `fallback`, with the `reason` for a fallback), the id the workspace chose and its saved adjustments. PUT `{template_id, overrides?}` chooses a template (since V0.2.177 `overrides` are the adjustments saved on it: `landing`, `more`, `suggestions`; left out they stay when the same template is chosen again, `{}` clears them, a bad one is `400` naming its key) (an id the catalogue lacks is `404` and writes nothing; `null` returns the workspace to the default); a change is `workspace_template_changed` in the activity feed, choosing the same template again records nothing. A template never reads or changes a right (decision 26). The view also carries `sections` (`primary`, `more` and `landing`, V0.2.171–V0.2.172) `labels` (`sections` and `artifact_types`: only the names the template changes, V0.2.173) `overview` (`cards`, V0.2.174; `headline`, V0.2.187) `evidence` (`default_view` and `types_first`, V0.2.175), `assistant` (`order` and `suggestions`, V0.2.176; `phrases` and `focus`, V0.2.185) and `retrieval` (`type_chips`), V0.2.176; `ranking` (`verified`, `boosts` and `recency`, V0.2.178–V0.2.180), `health` (`detectors` and `stale_after_days`, V0.2.181–V0.2.182), `review` (`order`, V0.2.183), `map` (`coverage_first` and `relations_first`, V0.2.184), `repositories` (`include` and `exclude`, V0.2.186); the adjustments saved on a workspace's template (`Overrides`, V0.2.177) are laid over it before the view is made: every section in one list, `general` the usual twelve and none under More |
| GET | `/v1/workspaces/{ws}/overview` | R | counts |
| GET | `/v1/workspaces/{ws}/metrics` | R, heavy | SQL aggregates over the artifacts (`workspace_artifact_stats`), plus the last 100 activity rows and members. *Since V0.3.18* also `repository_count` and `repositories_in_sync` (sources of type `git_repo` and those whose status is `ready`), `reviewed_last_90_days` (lifecycle rows reviewed in 90 days), `needing_review_files` and `needing_review_cards` (the review queue's own two reads) and `duplicate_file_count` (files beyond the first with the same content hash, a repository's overview excluded), from `workspace_review_figures` |
| GET | `/v1/workspaces/{ws}/capabilities` | R | role → capability flags |
| POST | `/v1/workspaces/{ws}/ai-overview` | R | returns `provider_configured:false` instead of erroring → activity |
| POST | `/v1/workspaces/{ws}/ask` | R | 400 when no enabled provider → activity |
| GET | `/v1/workspaces/{ws}/knowledge-map` | R | indexing and embedding pipeline counts, coverage per kind of file, and the relation graph (files, memory cards, similar and cites links); see §6.8. Heavy; kept per workspace content version (`DerivedCache`, §6.4) |
| GET | `/v1/workspaces/{ws}/agent/capabilities` | R | assistant actions, each flagged `available` against the enabled text provider |
| POST | `/v1/workspaces/{ws}/agent/messages` | R | `{message, capability?, artifact_id?, conversation_id?}` → `{conversation, turn}`. Without `conversation_id` a new chat is started after the reply succeeds. Provider failures come back as reply warnings, not errors. AI-generated replies → activity |
| GET | `/v1/workspaces/{ws}/agent/conversations` | R | the caller's own chats, most recent first |
| GET | `/v1/agent/turns/{t}/run` | R + owner | V0.9.39. What CAIRN did for an answer: steps, duration, tokens; 404 when none was kept |
| GET, PUT, DELETE | `/v1/agent/conversations/{c}` | R + owner | detail with turns / rename `{title}` (1–120) / delete. Another user's chat is a 404 |
| GET, PUT | `/v1/workspaces/{ws}/ai-providers` | A | the response strips `api_key`. PUT upserts and keeps the stored key if the body omits it, **unless the provider type or base URL changed** (then the key must be entered again, 400) |
| GET, PUT | `/v1/workspaces/{ws}/ai-policy` | R / A | `{min_role, requests_per_hour}`; PUT `{min_role}` → activity (§4) |
| GET, PUT | `/v1/workspaces/{ws}/text-recognition` | R / A | V0.14.22. `{available, languages}`: what the server reads scans in, and what the workspace chose (`recognition_languages` in its settings); PUT `{languages}` |
| POST | `/v1/workspaces/{ws}/ai-providers/{p}/test` | A | → activity |
| GET | `/v1/workspaces/{ws}/activity` | A | last 100 |
| GET | `/v1/workspaces/{ws}/activity/calendar` | A | 365 days |
| GET, PUT | `/v1/workspaces/{ws}/members` | A | PUT applies the escalation rules → activity |
| DELETE | `/v1/workspaces/{ws}/members/{user}` | A | → activity |
| GET, POST | `/v1/workspaces/{ws}/invitations` | A | pending invitations / create `{email, role}` (admin, member or viewer) → `{invitation, token, path}`, token shown once. Only owners invite admins; 409 when already a member → activity `member_invited` |

### Evidence, indexing and jobs

| Method | Path | Guard | Notes |
|---|---|---|---|
| GET | `/v1/workspaces/{ws}/artifacts` | R | `?limit=&offset=` (limit 1–500). *Since V0.2.154 (review P15a)* the page is cut in SQL on `idx_artifacts_workspace_updated` (`StorageEngine::list_artifacts_page`, newest change first) and only its files' folders and repositories are looked up; `X-Total-Count` is on every answer; without `limit` the first 2,000 files come back and `X-RepoMemo-Truncated: true` says when there were more |
| POST | `/v1/workspaces/{ws}/artifacts/query` | R, heavy | filters by title/path, types, languages, sources and indexed in SQL (`StorageEngine::query_artifacts`); `?limit&offset` page in SQL and `X-Total-Count` carries the match count. Case-insensitive for ASCII. *Since V0.2.155* the answer is `SharedArtifactSummary` (the folder and repository of each file on the page, as the list gives them) and a call without `limit` gets the first 2,000 matches with `X-RepoMemo-Truncated: true` when there were more. *Since V0.2.155 Bis* it also takes `folder_id` or `top_level` (the files in a folder, or in none), `ledger_only` (not the files a repository tracks) and `kinds`, alternatives each made of `artifact_types`, `not_artifact_types`, `extensions` and `not_extensions` (an extension is letters and digits only, matched at the end of the path); these are the views of the evidence section, which asks for 24 files at a time. *Since V0.11.365* it takes `sort` (`title`, `size`, `modified` or `created`) and `descending`, ordering every page and the cursor alike; without them the newest change comes first |
| POST | `/v1/workspaces/{ws}/artifacts/text` | W | `{title,content,language?}` → activity. Queues background indexing |
| POST | `/v1/workspaces/{ws}/artifacts/upload` | W | **raw body** (*since V0.2.153* streamed to a temporary file in `<data>/tmp/` while it is hashed and moved into the blob store, never held whole in memory; `413` past `REPOMEMO_MAX_UPLOAD_MB`, `503` with `Retry-After` while `REPOMEMO_UPLOAD_INFLIGHT_MB` of uploads are arriving), with the name in the `X-RepoMemo-Filename` header (percent-encoded by the web client, so names outside ASCII work; at most 255 characters) and the MIME type in `Content-Type` → activity. Queues background indexing |
| GET, PUT, DELETE | `/v1/artifacts/{a}` | R / W / W | GET returns detail and preview; `chunks` is **empty unless the caller is owner/admin**. A document's text comes from the stored passages when the file is indexed (*since V0.2.150*, no reader started), otherwise it is read once on the blocking pool; capped at 120k chars; a plain file's preview reads only its first 120 kB |
| GET | `/v1/artifacts/{a}/chunks` | A | stored chunks of one artifact, for the admin dialog. Members get 403 |
| GET, PUT | `/v1/artifacts/{a}/lifecycle` | R / W | validates status, owner membership and the supersede target → activity |
| GET | `/v1/artifacts/{a}/lifecycle/history` | R | |
| GET | `/v1/workspaces/{w}/connections` |
| GET, PUT | `/v1/artifacts/{a}/kind` | R / W | the file's kind and why; a writer's choice stays → activity |
| GET, POST | `/v1/artifacts/{a}/comments` | R / W | `@email` mentions → notifications → activity. *Since V0.3.9* the same reading (`profile::mentioned_addresses`, `notify_mentions` with a `MentionedIn` place) runs on a task's description (`POST` and `PUT /v1/workspaces/{ws}/tasks`, `/v1/tasks/{id}`: notice type `task_mention`, leads to the task board) and on a memory card's text (`POST /v1/workspaces/{ws}/memory-cards`, `PUT /v1/memory-cards/{id}`: `memory_mention`, leads to the card); only direct members of the workspace, never the author, and on a save only the addresses that were not in the text before; one preference (`evidence_mention`) covers all three |
| GET | `/v1/workspaces/{ws}/mention-suggestions?q=` | W | V0.2.39. `[SharedUser]` (at most 8): direct members ranked by `rank_mention_candidates`, without the caller, accounts with no address and deactivated ones; the list the mention notifier resolves against |
| GET | `/v1/workspaces/{ws}/export` | A, heavy | V0.2.40. A streamed `application/gzip` download (`attachment; filename="repomemo-<name>-<date>.tar.gz"`): a tar holding `manifest.json`, `workspace.json` and `blobs/<sha-256>` (see [Workspace archive](#611-workspace-archive)). 409 when a stored file is missing from disk; recorded as the activity `workspace_exported` |
| POST | `/v1/workspaces/import?organization_id=&dry_run=&name=&background=` | owner or admin of the organization (system admins anywhere), verified account, workspace limit, heavy | V0.2.41. The body is the archive (`application/gzip`), streamed to `<data>/imports/` (at most `REPOMEMO_MAX_IMPORT_MB`, else `413`). `dry_run=true`: `200` with an `ArchiveImportReport` and nothing written. Otherwise `201` with the report and the new `workspace`; `400` for a damaged or unreadable archive or one with problems; since V0.2.52 an archive that declares more than 100 times its own size (and over 64 MiB) when unpacked is a problem (`compression bomb`), and no entry is read past what the manifest declares for it. Outside the request timeout (long imports). Since V0.3.20, `background=true` answers `202` `{"job_id"}` as soon as the archive is received (`409` while the person has an import running, `429` when two are running on the server) and the checking and writing run in a spawned task; `GET /v1/workspaces/import/jobs/{job_id}` (the person who started it or a system administrator, else `404`) answers `status` (`running`, `done`, `failed`), `stage` (`checking`, `storing_files`, `writing_records`, `finished`), `progress_current` and `progress_total` (bytes of stored files), then the `report` and `error`. Jobs live in memory for an hour after they finish; a restart ends them |
| PUT, DELETE | `/v1/comments/{c}` | W: author, or A | → activity |
| GET, PUT | `/v1/system/mail` | system admin (read: app admins too); PUT: full system admin, session or `system` token | the mail server settings (the password only as `password_set`; absent keeps it, `""` removes it) and the outbox overview; audited as `mail_settings_changed` |
| GET | `/v1/system/mail/outbox?limit` | system admin | the latest outbox entries without bodies |
| POST | `/v1/system/mail/test` | full system admin | queues a test message to the caller or `{to}`: `202` with the entry; `409` when mail is not set up |
| POST | `/v1/artifacts/{a}/index` | W | manual re-index, **`202`** with the running job (since V0.2.6; it used to index inside the request). *Since V0.2.151* the file goes through the indexing queue (`IndexQueue::enqueue_manual`): one job and one queue entry per file, so ten requests while it waits return the same job, and the worker that takes it records the activity entry; the web client follows the job from the chunks dialog (admins) |
| POST | `/v1/workspaces/{ws}/index` | A (since V0.1.65; was W) | re-indexes the stale artifacts: **`202`** with the running job whose total is their number (since V0.2.6), cancellable with `POST /v1/jobs/{j}/cancel`; **`409`** while another whole-workspace pass runs. Not used by the web client |
| GET | `/v1/workspaces/{ws}/jobs?kind&status&limit` | R | default limit 50 |
| GET | `/v1/jobs/{j}` | R | |
| POST | `/v1/jobs/{j}/cancel` | W | sets `cancel_requested`. Cooperative, checked between artifacts or batches. *Since V0.2.151 (review S5-9)* only the job's starter (`indexing_jobs.started_by`) or an owner or administrator may cancel; a job nobody started is an administrator's |
| GET | `/v1/workspaces/{ws}/events` | R | **SSE** with `job`, `activity` (owners and administrators only, since V0.2.141) or `changed` (every other reader), and `resync` events and a 15 s keep-alive; ends when the token expires, a personal access token that opened it is revoked, or access is lost (§8) |
| GET | `/v1/workspaces/{ws}/artifacts/index-failures` | R | stored indexing failure reasons (§6.2) |

### Folders, documents and file links

| Method | Path | Guard | Notes |
|---|---|---|---|
| GET, POST | `/v1/workspaces/{ws}/folders` | R / W | list / create `{name, parent_id?}`; depth at most 5. *Since V0.2.155 Bis* each folder of the list has `file_count`, the files directly in it |
| PATCH, DELETE | `/v1/workspaces/{ws}/folders/{f}` | W | rename / delete with every subfolder and file |
| POST | `/v1/workspaces/{ws}/folders/{f}/move` | W | `{parent_id}` (`null` for the top level); 400 into itself or its subfolders or beyond five levels, 409 when the name is taken there |
| POST | `/v1/workspaces/{ws}/artifacts/bulk` | W | `{action: move\|delete\|lifecycle, artifact_ids (1–200), folder_id?, status?}` → `{done, failed:[{artifact_id, message}]}`; each file on its own |
| POST | `/v1/artifacts/{a}/versions` | W | raw body (streamed like an upload since V0.2.153) with `X-RepoMemo-Filename`: replaces the content in place (same extension); 409 for identical content. Since V0.2.38 the replaced content is kept as an earlier version (`artifact_versions`) |
| GET | `/v1/artifacts/{a}/versions` | R | V0.2.38. `[ArtifactVersion]`, the current one first: `{version, content_hash, size_bytes, created_at (when it became current), uploaded_by, replaced_at, is_current}` |
| GET | `/v1/artifacts/{a}/versions/{n}` | R | V0.2.38. `{version, text, truncated, note}`: the file's text, or the extracted text of a business document; `text` is null for an image or a binary file; 404 for an unknown version |
| GET | `/v1/artifacts/{a}/code-owners` | R | V0.3.15. The owners `CODEOWNERS` named for the file at its last sync (`StorageEngine::artifact_code_owners`, from the artifact's `code_owners` metadata), each with the workspace member it stands for (`CodeOwnerMatch {owner, member}`; `match_owners`: an address matches the member with that address, ignoring case; a `@handle`, a team, an address nobody has and an anonymized account never match) |
| POST | `/v1/artifacts/{a}/review-requests` | W | V0.3.15. `{user_id, note?}`: only a member the file's CODEOWNERS names (`400` otherwise; a note of 1,000 characters at most) is asked, as a task *Review <path>* assigned to them for the file (`409 review_already_requested` while one is open), notified like any assignment (`notify_task_assignee`, so their `task_assigned` preference applies) and recorded as `task_created` |
| POST | `/v1/artifacts/{a}/versions/{n}/restore` | W | V0.3.8. Makes version n the current content again as a new version: `StorageEngine::restore_artifact_version` looks the version up, refuses the current one (409) or an unknown one (404) or one whose blob is missing (409), and calls `replace_artifact_content` with its hash, size and mime type, so the replaced content is kept as the next earlier version and the history only grows; the route refuses repository files, checks the storage allowance for the restored size (not as an upload), records `artifact_updated` (*Restored version n of …*), converts and queues indexing like an upload, and answers the summary |
| GET | `/v1/artifacts/{a}/compare?from=&to=` | R, heavy | V0.2.38. A line comparison `{from_version, to_version, lines: [{kind: same\|added\|removed\|gap, text, old_line, new_line}], added, removed, truncated, note}`; the first 4,000 lines of each side, three lines of context |
| POST | `/v1/workspaces/{ws}/transfer-ownership`, `/v1/organizations/{org}/transfer-ownership` | owner, session only | `{user_id}` → 204; the previous owner becomes administrator; audited |
| PUT | `/v1/artifacts/{a}/folder` | W | move a file; `folder_id: null` for the top level |
| GET | `/v1/artifacts/{a}/file` | R | the stored bytes, always as an attachment, sandboxed. *Since V0.1.65:* the `Content-Type` comes from the file name (`served_mime_type`); HTML, scripts and unknown types are `text/plain` |
| GET | `/v1/artifacts/{a}/document-preview` | R | `DocumentPreview`: text, sheets, slides, email or pdf (§9) |
| GET | `/v1/artifacts/{a}/rendered-preview/status`, `/rendered-preview` | R | starts and reports the LibreOffice conversion / serves the cached PDF. Since V0.1.69 LibreOffice runs with the server's secrets removed from its environment, optionally inside `REPOMEMO_SOFFICE_WRAPPER`; `GET /v1/system/overview` reports `background.office_previews` (`available`, `installed`, `requested`, `refused`, `version`, `sandboxed`). Since V0.2.137 nothing is converted unless `REPOMEMO_OFFICE_PREVIEWS` is on and `soffice --version` (read once at start) names a fixed release (26.2.5 on the 26.2 line, 26.8.0 and later); a state `disabled` covers off, missing and refused. Since V0.2.138 LibreOffice starts with a profile the server writes before every conversion (`PROFILE_SETTINGS` in `conversion.rs`: macros disabled at level 3, no active content, links never updated, no update check; Java off through `UNO_JAVA_JFW_USER_DATA`), and the state of a preview is kept per workspace (`previews/workspaces/<id>/<hash>.ready` or `.failed`; the in-flight set is keyed by workspace and hash), so a workspace is not told "ready" because another holds the same bytes; the PDF stays shared by hash |
| POST | `/v1/artifacts/{a}/open-link` | R | 60-second signed link (with a `jti`) for "Open in Office" |
| GET | `/v1/shared-files/{token}/{filename}` | pub (signed link) | serves the file for that link, to the first client that fetches it (a repeat from the same client within 30 s is allowed; `FileLinkUses`); the path is logged as `/v1/shared-files/[link]/name` (review L1). Since V0.11.243 the maker's account **and their role in the file's workspace** are asked again at each download |

### Health

| Method | Path | Guard | Notes |
|---|---|---|---|
| GET | `/v1/workspaces/{ws}/review` | R, heavy | V0.2.37. The review queue: files in `needs_review` (`artifacts_needing_review`), memory cards with review reasons (`memory_cards_needing_review`) and the open health findings (the cached result of the route below, stale-memory findings left out), oldest first; the queue itself is stored nowhere. *Since V0.3.10* the caller's snoozes (`review_snoozes`, `StorageEngine::review_snoozes`) are taken out by `split_snoozed` into `snoozed` (each with `snoozed_until`, soonest first) and out of the counts |
| PUT, DELETE | `/v1/workspaces/{ws}/review/snoozes` | R | V0.3.10. `PUT {kind, id, until}` puts an item (`evidence`, `memory_card` or `health_finding`) out of the caller's own list until a date (`2026-11-01`, read as the start of that UTC day, or an RFC 3339 time): `400` for another kind, an empty or long id, a time in the past or more than 366 days ahead, or more than 500 snoozes in the workspace; snoozing again moves the date; expired rows are cleared first. `DELETE ?kind=&id=` brings it back at once. Both `204`; anyone who can read the workspace may, and only their own list changes |
| GET | `/v1/workspaces/{ws}/health` | R, heavy | findings per detector, with counts of past actions (§6.9); kept per content version |
| POST | `/v1/workspaces/{ws}/health/actions` | A | acts on one finding as it stands now; 409 when it changed |

### Repositories

| Method | Path | Guard | Notes |
|---|---|---|---|
| GET, POST | `/v1/workspaces/{ws}/repositories` | R / A | list; link a repository, or with `folder: true` a folder, and start its first sync |
| POST | `/v1/workspaces/{ws}/repositories/check` | A | checks a link without storing it: readable, a git checkout, branch, commit, files to index; with `folder: true`, whether the folder is in a git checkout, the checkouts below it and the files to read |
| GET, PUT, DELETE | `/v1/repositories/{id}` | R / A / A | detail, settings (branch, include, exclude), remove with all its files |
| POST, DELETE | `/v1/connectors/{id}/webhook` | A | V0.2.31. Makes or renews (secret shown once) or removes the connector's webhook secret |
| GET | `/v1/connectors/{id}/webhook/deliveries` | W | V0.3.22. The calls the webhook received that were signed right (the newest 100), newest first: `sender` (`github`, `gitlab`, `other`, `resend`), `event`, the sender's `delivery_id`, `outcome` (`queued`, `absorbed`, `ignored`, `pong`, `failed`), `reason`, `resent_at` |
| POST | `/v1/connectors/{id}/webhook/deliveries/{delivery}/resend` | W | V0.3.22. Asks for the sync a `queued`, `absorbed` or `failed` delivery asked for once more (`400` for a ping or an ignored event, `404` for one not kept, 10 a minute per source); answers `202` `{queued, note, delivery}` and keeps the resend as a delivery of its own, marking the original `resent_at` |
| POST | `/v1/webhooks/connectors/{id}` | pub | V0.2.31. A tracker event (GitHub, GitLab or generic, signed): queues one sync; `ping` answers; anything unverifiable `401` alike |
| GET, POST | `/v1/workspaces/{id}/connectors` | R / A | V0.2.27. List the connected trackers; connect one (`{link, name?, token?}`) and start its first sync |
| POST | `/v1/workspaces/{id}/connectors/check` | A | V0.2.27. What the tracker answers for a link and token; nothing stored |
| GET, DELETE | `/v1/connectors/{id}` | R / A | V0.2.27. A connector; remove it with its items (409 while it syncs) |
| POST | `/v1/connectors/{id}/sync` | W | V0.2.27. Queue a sync (409 if one runs) |
| PUT | `/v1/connectors/{id}/token` | A | V0.2.27. Replace the token, tried against the tracker first |
| GET | `/v1/artifacts/{id}/mentions` | R | V0.2.30. The issues and pull requests that name a file (`mentioned_in`) and the files an item names (`mentions`), each with its kind (`file`, `symbol`, `commit`, and since V0.3.21 `item`: another issue or pull request, by `#12`, `owner/repo#12`, `!12` or its address) and label |
| GET | `/v1/artifacts/{id}/at/{commit}` | R | V0.2.26 (*offered from memory cards and repository summaries since V0.3.14*: a card's link keeps the commit its citation named in `links.metadata_json` as `{"commit": <hex id>}`, only when it looks like a commit id, read back as `MemoryEvidence.commit` and re-sent when the card is edited; a repository summary's citations carry the commit the summary describes). A repository file's text at a commit a citation names (`git cat-file`, hex commit of 7–64 characters, 1 MiB, text only): path, commit, summary, author, date, the commit the workspace holds when it differs, text |
| POST, DELETE | `/v1/repositories/{id}/webhook` | A | V0.2.23. Makes or renews (secret shown once) or removes the push webhook secret |
| GET, POST | `/v1/repositories/{id}/webhook/deliveries`, `.../deliveries/{delivery}/resend` | W | V0.3.22. The same list and resend for a repository's push webhook |
| POST | `/v1/webhooks/repositories/{id}` | pub | V0.2.23. A push webhook: GitHub (`X-Hub-Signature-256`), GitLab (`X-Gitlab-Token`) or generic (`X-RepoMemo-Signature` over `<timestamp>.<body>` with `X-RepoMemo-Timestamp`, within five minutes; V0.11.239; the older body-only signature is refused, V0.11.451; a GitHub or GitLab call with no delivery id is `400`); signed right it queues one sync (`202 {queued, note}`; `ping` `200`), anything else `401` alike; 20 failures a minute per address. Since V0.2.52 the body may be at most 1 MiB (`413` before anything is read) and a delivery id (`X-GitHub-Delivery`, `X-Gitlab-Event-UUID`, `X-RepoMemo-Delivery`) seen in the last hour is answered `202 {queued:false, note:"already received"}` without counting against the source |
| PUT | `/v1/repositories/{id}/deploy-key` | A | V0.2.21. Replaces the deploy key (and, when given, the pinned host key) of an `ssh` repository, tried against the host first; never returned |
| PUT, DELETE | `/v1/repositories/{id}/token` | A | V0.2.20. Replaces (tried against the host first) or removes the read-only token of a remote repository; never returned |
| POST | `/v1/repositories/{id}/sync` | W | queues a background sync (`kind = repo_sync` job). 409 if one is running |
| GET | `/v1/repositories/{id}/files` | R | files in the tree, with index state |
| GET | `/v1/repositories/{id}/detail` | R | the repository page: overview, last AI summary, `ai_available` |
| POST | `/v1/repositories/{id}/summary` | W | generates and keeps a cited AI summary of the repository (API clients; the page uses CAIRN's job, V0.11.79) |

Details, including what each sync does, are in [technical/repository-sources.md](technical/repository-sources.md).

### Retrieval and memory

| Method | Path | Guard | Notes |
|---|---|---|---|
| GET | `/v1/workspaces/{ws}/retrieval-facets` | R | types, languages and sources of **indexed** artifacts |
| POST | `/v1/workspaces/{ws}/search` | R | FTS5 search, see §6.3. Body also takes `lifecycle_statuses` (empty hides `outdated` and `superseded`), `folder_id` (and below), `modified_after`, `modified_before` (`YYYY-MM-DD`); 400 for an unknown state or a bad date |
| POST | `/v1/search` | any | V0.2.33. Search every workspace the caller can read: `{query, workspace_ids?, lifecycle_statuses?, limit?}` (20 by default, at most 50) → `{results: [{workspace_id, workspace_name, result}], memory_cards: [{workspace_id, workspace_name, card}], workspaces: [{workspace_id, name, result_count, by_meaning, note}], not_searched}`. Each workspace is read with `effective_workspace_role` and its own AI policy (keywords only where the policy keeps AI from the caller); up to 30 workspaces per call; one heavy-request quota unit. *Since V0.2.158 (review P18)* every workspace's role and AI policy are settled first, the query is embedded once for each provider and model the workspaces share, and the searches run four at a time (`RepoMemoCore::search_workspaces_detailed`); the merge and its order are as before. *Since V0.3.12* the body also takes `artifact_types`, `languages`, `modified_after` and `modified_before` (`YYYY-MM-DD`, `400` otherwise), passed to each workspace's own `SearchRequest`, and `memory_cards` (true by default): after each workspace's files, its memory cards are looked up by keywords (`search_memory_cards`, at most 10 in all, filtered by `updated_at` for the days) for the workspaces the caller can read; they are left out when a type or a language is asked for, since cards are not files |
| GET | `/v1/workspaces/{ws}/symbols?q=` | R | symbols whose name contains `q`, exact first (`SymbolSearchResult`) |
| GET, POST | `/v1/workspaces/{ws}/saved-searches` | R / W | name ≤120, query ≤500, limit 1–100 → activity |
| DELETE | `/v1/saved-searches/{s}` | W: author, or A | Since V0.1.65; was any writer |
| GET, POST | `/v1/workspaces/{ws}/memory-cards` | R / W | POST validates that each citation belongs to the workspace → activity |
| POST | `/v1/workspaces/{ws}/memory-cards/search` | R | `LIKE %q%` on the title and body |
| GET, PUT, DELETE | `/v1/memory-cards/{m}` | R / W / W | → activity. GET adds `review` (reasons the card needs another look: `missing`, `retired`, `changed`); PUT may carry `citations`, which replace the cited evidence (each checked against the card's workspace) |
| GET | `/v1/memory-cards/{m}/export` | R | `text/markdown` |

### Tasks

| Method | Path | Guard | Notes |
|---|---|---|---|
| GET, POST | `/v1/workspaces/{ws}/tasks` | R / W | validates status, priority, assignee membership and artifact workspace. The assignee is notified → activity |
| GET, PUT, DELETE | `/v1/tasks/{t}` | R / W / W: creator, or A | reassignment sends a notification |
| GET, POST | `/v1/tasks/{t}/checklist` | R / W | body 1–500 |
| PUT, DELETE | `/v1/task-checklist/{i}` | W | `{completed}` |

The Postman collection of the whole API is `collections/RepoMemo.postman_collection.json`, generated by `scripts/build-postman-collection.mjs` from `technical/api-reference.md` (a folder per section, split by resource when large; request bodies sketched from the request structs). Bearer auth and every path parameter are collection variables (`baseUrl`, `accessToken`, `workspaceId`, ...), inherited by all requests; the sign-in routes store the new token. `docs:check` fails when it differs from what the script gives (V0.11.455). The older collections in `docs/api/` are **gitignored** and not maintained.

---

## 6. Core pipelines

### 6.1 Ingest (`RepoMemoCore::import_text` / `import_upload`)

```
bytes ─► SHA-256 (hex) ─► store_blob(blobs/<hash-derived path>)  [write-once, INSERT OR IGNORE]
         (an upload or a new version: chunks ─► <data>/tmp/upload-*.part while hashed ─► store_staged_blob, a rename; since V0.2.153)
      ─► create_or_get_source(ws, Manual "Pasted notes" | Upload "Shared uploads")
      ─► store_artifact  UNIQUE(workspace_id, source_id, path, content_hash) → dedupe
```

- **Content type** (since V0.1.65, second pass N1 and I3): `ingestion::served_mime_type` picks it from the file name when an upload is stored and whenever a file is served; the uploader's `Content-Type` is ignored. HTML, scripts and unknown types are `text/plain`, and SVG keeps `image/svg+xml` for `<img>` previews. The web client opens a preview in a tab of its own only for raster images, because a `blob:` URL runs with the app's origin.
- Upload type detection uses `ingestion::detect_artifact_type` on the extension. An unknown extension produces "This file type is not supported for shared upload".
- For pasted text, the language `Markdown` becomes `markdown_doc`, `Text` or none becomes `file`, and anything else becomes `code_file`.
- Blob files are written to a temporary name and renamed, so a crash never leaves a truncated blob that looks complete. Storing a blob again refreshes `blobs.created_at` ("last stored at").
- **Blob garbage collection** (*hardening*). Deleting an artifact or workspace, or a repository file changing, leaves its old blob behind. The maintenance pass (§8b) deletes blobs no artifact references and not stored again within an hour, with their cached Office previews; a process-wide lock serialises it with blob writes. Once a day it also sweeps files in `blobs/` that have no row (left by a crash).

### 6.2 Index (`index_artifact` / `index_workspace` → `index_artifact_inner`)

```mermaid
flowchart TD
  J["create job row → JobObserver → SSE"] --> T{artifact type}
  T -- image + enabled provider --> V["provider.analyze_image → one Visual description chunk"]
  T -- image, no provider --> N["0 chunks + warning, stage image_needs_vision_provider"]
  T -- other --> W{Word?}
  W -- yes --> WX[extract_word_text]
  W -- no --> U[UTF-8, lossy fallback + warning]
  WX --> CH
  U --> CH{Markdown / Decision / Runbook?}
  CH -- yes --> MD[chunk by heading path, ~1600 chars]
  CH -- no --> TS{tree-sitter language?}
  TS -- yes --> CD[chunk by declaration, pack to ~1800 chars, split big classes by member]
  TS -- no --> LW[100-line windows]
  MD --> SY[tree-sitter symbols: TS/TSX/JS, Python, Rust, Go, Java, C#, PHP]
  CD --> SY
  LW --> SY
  SY --> RP["replace_artifact_index: reuse rows with unchanged text, insert new, delete gone, stamp index_version"]
  V --> RP
  RP --> FTS[(chunks_fts updated by triggers)]
```

- **Automatic path.** `create_text_artifact` and `upload_artifact` call `IndexQueue::enqueue` ([indexing.rs](../apps/server/src/indexing.rs)) after storing. *Since V0.14.261* a request of a person for a file that is being read is kept, and goes into the queue when that reading ends. The queue is an in-process `mpsc` channel with a de-dup set and a semaphore of 2, so at most two artifacts are indexed at once. Each run goes through `RepoMemoCore::index_artifact`, so it still creates a job row (and SSE event) and records an `artifact_indexed` activity. Already-indexed artifacts (duplicate uploads) are skipped. *Since V0.2.151* a person's re-index of one file (`IndexQueue::enqueue_manual`) goes through the same channel: its job is created when it is asked for and kept in a map until the worker has done the work, so asking again returns that job; a request that arrives while an automatic pass for the same file is waiting or running is taken by that pass, or the worker queues the file again when the pass ends.
- **Restart recovery.** `router()` calls `resume_pending()`, which enqueues every artifact with `indexed_at IS NULL`. A failed run leaves the artifact unindexed, so it is retried at the next start. The queue is not durable on its own: it is rebuilt from the database.
- **Retries and failures.** A failed attempt is retried after 30 s, 2 min and 10 min (the permit is released while waiting). After the last retry the reason is stored in `artifact_index_failures` (migration 0012) and served by `GET /v1/workspaces/{ws}/artifacts/index-failures`; the web client shows an alert icon with that message. Saving an enabled vision provider calls `resume_pending()` so waiting images are retried at once. Image indexing first runs the provider's `test_connection`, so an unreachable Ollama or a missing model fails fast with a readable message.
- **Structure-aware code chunks.** For languages with a tree-sitter grammar (TS/TSX/JS, Python, Rust, Go, Java, C#, PHP; the language comes from the artifact's `language`, set from the extension) the file is parsed once and shared with symbol extraction. Top-level declarations become units, comments and attributes stay attached to the declaration below, and units are packed to about 1,800 characters within the same scope. A unit over 3,600 characters is split along its members (class methods, impl items, statements) up to three levels deep (a container with a single member is split too when that member is large), with the enclosing scope stored in `heading_path`, for example `impl Store > save`. Units that cannot be split further are cut by size. Chunks always cover every line exactly once, so citations never point at unowned lines. If there is no grammar or parse tree, the 100-line windows apply.
- **Go and Java (V0.2.35).** `symbol_descriptor` maps Go `function_declaration` (function), `method_declaration` (method) and a `type_spec` whose type is a `struct_type` (class) or `interface_type` (interface), and Java `class_declaration` and `record_declaration` (class), `interface_declaration` and `annotation_type_declaration` (interface), `enum_declaration` and `method_declaration` and `constructor_declaration` (method). A Go `type_declaration` with one `type_spec` is labelled by it, and a method as `Receiver.name` (`receiver_type_name`); a Java class body splits like an `impl` block, with the class name as scope.
- **C# and PHP (V0.2.36).** C#: `class_declaration`, `record_declaration` and `struct_declaration` (class), `interface_declaration`, `enum_declaration`, `method_declaration` and `constructor_declaration` (method); a block-scoped `namespace` splits through its `declaration_list` and a file-scoped one leaves its members at the top. PHP, parsed with `LANGUAGE_PHP` (HTML between tags included): `class_declaration` (class), `interface_declaration` and `trait_declaration` (interface), `enum_declaration`, `function_definition` and `method_declaration`.
- **Stable chunk identity.** `replace_artifact_index` matches new chunks to existing ones by content hash. A match keeps its row, so its id, its `chunk_embeddings` row and any `links` to it survive a re-index. Only chunks whose text changed are inserted or deleted. The transaction takes the write lock first (a no-op update) because SQLite fails a read-then-write transaction instantly with `database is locked` when another indexing task commits in between.
- **Index versions.** `INDEXER_VERSION` (in `crates/indexer/src/lib.rs`, with what each version changed in `CHANGED_FORMATS`; 5 added the symbols below) is stamped on each artifact. `list_artifacts_needing_index` returns artifacts that are unindexed or older than the current version, and skips images that were already indexed. Manual `POST /v1/workspaces/{ws}/index` and the startup sweep both use it, so unchanged evidence is not re-processed. Bump the constant whenever chunking or symbol logic changes. Refreshes do not update `updated_at` and do not write activity entries.
- **The manual `POST …/index` endpoints** answer `202` with the job (since V0.2.6): `RepoMemoCore::begin_index_*` checks and records the running job, the handler returns it and a spawned task calls `finish_index_*`, which does the work, closes the job (`completed`, `failed` with the reason, or `cancelled`) and then asks the embedding queue and records the activity. Job updates reach the event streams as for any job. There is no worker process (`apps/worker` was removed in V0.1.71); the queues and these tasks run in the server.
- `index_workspace` (manual, now unused by the SPA) only processes artifacts that need indexing (see index versions above). It checks `cancel_requested` between artifacts and stops at the first failure with status `failed`.

### 6.3 Keyword search (`RetrievalService::search` → `StorageEngine::search_chunks`)

- `prepare_fts_query` keeps at most 12 tokens and only `[alnum_]` characters. Each token becomes `"tok"*` and the tokens are joined with `AND`. This neutralises FTS operators.
- The SQL does `chunks_fts MATCH ?` with the workspace, type, language and source filters, ranks by `bm25`, and builds snippets with `snippet(…,'<mark>','</mark>',…,24)`. The limit defaults to 40 and is clamped to 1–100.
- The SPA turns only the `<mark>`/`</mark>` tags into highlights (`renderHighlightedSnippet`); every other character stays text, so stored content cannot inject markup.

### 6.4 Semantic search ([crates/api/src/embeddings.rs](../crates/api/src/embeddings.rs), [apps/server/src/embedding.rs](../apps/server/src/embedding.rs))

- A workspace may have an **embedding provider** (`metadata.purpose = "embedding"`): Ollama `/api/embed` or OpenRouter `/embeddings`. The suggested model is `bge-m3`, which is multilingual.
- **When chunks are embedded.** The server's `EmbeddingQueue` queues a workspace after each successful indexing, after the embedding provider is saved, and for every workspace at startup. It coalesces requests per workspace and embeds one workspace at a time.
- **What a pass does.** `embed_missing_chunks` embeds every chunk without a vector from the current model, in batches of 32, as an `embedding` job. Unchanged chunks keep their vectors across re-indexing. Changing the model re-embeds everything. Each chunk is embedded as `title > heading` plus its text, cut at 6,000 chars.
- **Search.** `search_workspace` (the Retrieval page and the assistant's Search content) and Ask run `hybrid_search`. It merges keyword (FTS) results and nearest-neighbour results by **reciprocal rank fusion** (k = 60, scores scaled to 0–1). Each list is fetched three times deeper than the limit. Vector search applies the same type, language and source filters and reads only vectors from the current model. If the embedding provider fails, search falls back to keywords only.
- **Across workspaces (V0.2.33).** `POST /v1/search` runs `search_workspace_detailed(request, by_meaning)` for each workspace the caller can read (a system administrator's listing is every workspace; each is still read with `effective_workspace_role`). `by_meaning` is the workspace's `ai_min_role` applied to the caller's role, so a query is embedded only by providers whose workspace lets that person use AI. Each workspace's list is already scaled to its own best match (1.0), so the merge orders by score, then rank in its workspace, then workspace name. Up to 30 workspaces are searched; a failing one is reported in `workspaces[].note`.
- **Desktop.** With no embedding provider, a provider saved without a purpose (the desktop setup) embeds queries instead.
- `GET …/metrics` reports `embedded_chunk_count`, shown as progress in Settings → AI for search.
- **Vector index** (*since V0.1.74*, [vectors.rs](../crates/storage/src/vectors.rs)). `StorageEngine::vector_index` keeps each workspace's vectors for the current model as one matrix of unit vectors. Every search first compares its vector count with the database's and rebuilds on a difference (a deleted chunk, a new model); `upsert_embeddings` writes into an index that exists, so embedding while people search does not rebuild it. The nearest `4 × limit` (at least 64) come from the matrix, the database is asked only about those passages and the request's filters, and the net is widened eightfold until enough pass. Memory is bounded by `REPOMEMO_VECTOR_INDEX_MB` (another workspace's index makes room; a workspace that does not fit is scanned in the database as before).
- **Derived data cache.** The knowledge map and health are kept in `DerivedCache` ([derived.rs](../apps/server/src/derived.rs)) under `workspace_content_version`, which joins counts and latest timestamps of files, passages, vectors, cards, links, states, health decisions and providers (about 20 ms at 50,000 passages), and expire after ten minutes. *Since V0.2.8* a change no longer costs a whole recomputation: [meaning.rs](../crates/api/src/meaning.rs) keeps, per file, its passage counts and its centroid (the direction of its vectors), each with a stamp (the storage journal number of the file's last write, `StorageEngine::vector_stamps`, plus its index time and the model), and, per kind of comparison (map, health), the matrix of pairwise similarities. A request reads from the database only the files whose stamp moved, and compares only the pairs that involve them; the knowledge map and health share the same centroids. The journal is written by `upsert_embeddings`, `clear_workspace_embeddings`, `replace_artifact_index` and `remove_repo_file`, is in memory like the caches, and a restart, another embedding model or more than 64 MiB of centroids simply does the whole work once. At 50,000 passages in a debug build a one-file change costs about 5% of a full run (233 ms against 5.0 s).

### 6.4b Ask (`RepoMemoCore::ask_workspace`)

1. Uses the workspace's enabled text provider. The query embedding comes from the embedding provider (§6.4).
2. `hybrid_search` in **any-word** keyword mode, retrieving 20 candidates. English and French stopwords are removed and the remaining terms are OR'ed, so a natural question still matches; bm25 ranks passages with more and rarer terms first.
3. If nothing is found, it answers "insufficient" **without calling the provider**.
4. It loads the **full chunk text** of the candidates; search results only carry short snippets.
5. If there are more than 8 candidates, the text provider **reranks** them (`llm_rerank`: listwise, JSON array of indices; indices it leaves out keep their order). A rerank failure becomes a warning.
6. The top 8 passages (each cut at 2,500 chars) go to `generate` as numbered `[1]…[8]`, with a Q&A system prompt that asks the model to cite them. Citations are returned in the same order.

**Summaries.** `summarize_artifact` reads the whole file when its indexed text is at most 14,000 chars. Longer files are summarized part by part: notes on each part of up to 12,000 chars, then one summary written from the notes. At most 8 parts are used, spread evenly, with a warning when parts are skipped.

**Prompts.** `GenerateRequest.system` sets a task-specific system prompt (the system message of the `chat` call). Ollama requests ask for `num_ctx = 8192` so retrieved context is not cut off silently.

### 6.5 AI overview (`summarize_workspace`)

The overview takes up to 2 chunks per artifact in artifact-list order, stopping at 30 sections or 18,000 chars with each chunk cut at 1,200 chars. It calls `generate` at temperature 0.2 and returns citations for every included chunk.

### 6.6 AI providers ([crates/ai](../crates/ai/src/lib.rs))

| | Ollama | OpenRouter |
|---|---|---|
| chat (and generate, which is chat with a system and a user message) | `POST /api/chat` | `POST /chat/completions` |
| embed | `POST /api/embed` | `POST /embeddings` |
| analyze_image | `/api/generate` with images | chat completions with an image part |
| test | `GET /api/tags` | `GET /models` |
| rerank | `llm_rerank` (listwise prompt through `generate`) | `llm_rerank` |

**Two purposes.** A workspace has a *text* provider (answers, overviews, summaries) and a *vision* provider (image to text), distinguished by `metadata.purpose` (`text` by default, so older providers are text providers). Image uploads are refused with a 400 until an enabled vision provider exists (`RepoMemoCore::ensure_upload_allowed`). Image indexing uses the vision provider; for the single-provider desktop setup it falls back to an enabled provider that has no purpose set.

`validate_settings` requires a `name`, an `http(s)` base URL and a model. To **enable** OpenRouter it also requires an `api_key` and `metadata.cloud_content_acknowledged == true`. The HTTP timeout is 45 s (60 s for OpenRouter), with a 10 s connect timeout.

**Which API a cloud connection speaks** (V0.13.13, V0.13.28). The address decides, so no connection had to change: `api.anthropic.com` the Messages API ([claude.rs](../crates/ai/src/claude.rs)), `api.openai.com` and its regions the Responses API ([gpt.rs](../crates/ai/src/gpt.rs) for the shapes, `openai.rs` for the requests), and every other server Chat Completions. Both send reasoning back with the calls it led to (`Written`), only while the text before it is the same.

**What holds on every call** (0.13). `ConfiguredProvider` in [lib.rs](../crates/ai/src/lib.rs) is the one door to a model:

| Rule | Where |
|---|---|
| The list of providers, their hosts and terms | [providers.json](../crates/ai/providers.json), read by the server, the client and the guides |
| Secrets and personal details are masked, and the details put back (`Placeholders`) | `clean_chat`, `secrets.rs`; the modes are set on every read of a provider by `guard_providers` in storage |
| Cloud models are refused: a workspace's rule (`cloud_mode`) and the server's switch (`cloud_ai_off`) | `may_be_called` |
| Fallbacks, three at most, asked in turn | `fallback.rs`; the order comes from the catalog |
| Closed folders stay out of a cloud | `leaves_the_network` in `crates/api`: Ask, summaries, vectors, pictures |
| A person's own key (migration 0139) | the provider's id ends in the person's id, so every read by id asks with it |
| What was sent (0141), prices (0142) and the cost of a run (0143) | `agent_run_sent`, `cairn_models`, `agent_runs.cost_micros` |
| What every adapter does alike | `contract.rs`, a test with a server on the same machine |

**A setting a model refuses** (V0.12.8, `openai.rs`). Current Claude, Kimi and GPT reasoning models answer 400 to a `temperature`, and the last also to `max_tokens`. When a 400 or 422 names one of the two, `completion` leaves it out (`max_tokens` becomes `max_completion_tokens`) and asks again; what a model refused is kept in memory by address and model, so only the first request is made twice. Claude's model list is read with `limit=1000` and its context from `max_input_tokens`; Gemini's ids are matched with or without `models/`.

**No environment proxies** (V0.11.238, audit SA-14 and SA-15). Every client that calls out builds with `.no_proxy()`: the AI providers (`provider_client` in `crates/ai`), webhooks and identity (as before), and the tracker client `GitHub::new` in `crates/api/src/connectors.rs`, which also resolves names through `repomemo_ai::checked_dns_resolver()` (`CheckedResolver` without the public-only rule: names that resolve only to link-local, unspecified, multicast or metadata addresses are refused; private addresses stay allowed for a self-hosted tracker).

**Outbound safety** (*hardening*). A base URL may not embed a user name or password, and may not point at link-local addresses (`169.254.0.0/16`, `fe80::/10`), unspecified or multicast addresses, or cloud metadata services (`169.254.169.254`, `fd00:ec2::254`, `metadata.google.internal`, `100.100.100.200`…); *Since V0.1.69 (review H2)* only the hosts of `REPOMEMO_AI_ALLOWED_HOSTS` are allowed, by default this machine's Ollama (`127.0.0.1:11434`, `localhost:11434`, `[::1]:11434`), `openrouter.ai:443` and, since V0.12.10, the hosts of `LISTED_PROVIDERS` on port 443 (`*` allows every host). A list that names only default hosts keeps the built-in rules below. *Since V0.2.139 (E2)* an entry may carry a port (`host:port`, `[::1]:port`, `.suffix:port`; one without it allows any port) and the built-in list limits an address to a host and a port: `EndpointPolicy::provider_paths_only` refuses a path beyond the provider's own (`/api/v1` for OpenRouter, none for Ollama, `/v1` for an OpenAI-compatible one, or since V0.12.9 the path `LISTED_PROVIDERS` ties to a cloud provider's host, such as Gemini's `/v1beta/openai`) and any query or fragment, so a provider cannot be aimed at the server's own port, at Ollama's `/api/pull` or at another local service; an operator's own list keeps ports and paths as written, and its entries are checked when the server starts. The connection test answers one message ("The provider could not be reached at this address.") for a refused connection, a reset, a timeout and a name that resolves nowhere allowed, and logs the cause. `provider_client` resolves names through `CheckedResolver`, which drops forbidden addresses (and, for the built-in list, non-public ones) at connect time, so DNS rebinding cannot re-aim an accepted name. A provider's error body is logged (AI category), not returned to the caller. Redirects are **not followed** (a 3xx answer explains to enter the final address), so a provider cannot bounce a request and its key elsewhere, and responses are read up to 32 MiB (64 KiB for error bodies).

**API keys are encrypted at rest** (*hardening*, [secrets.rs](../crates/storage/src/secrets.rs)) with AES-256-GCM in `metadata_json.api_key_sealed`, bound to the provider id. The key is derived (HKDF-SHA256) from `REPOMEMO_SECRET_KEY`, or from a random `secret.key` created in the data directory (mode 0600 on Unix; since V0.1.74, review L5, `restrict_to_owner` also tightens an older file and, on Windows, removes inherited permissions with `icacls` and grants only the running account). Plaintext keys from older versions are encrypted at startup. A key that no longer decrypts (the secret changed) is logged and treated as missing. A stored key is **never carried over to another provider type or base URL**, in the server and in storage, so an administrator cannot point a colleague's key at their own server and press Test.

### 6.7 Workspace assistant ([crates/api/src/agent.rs](../crates/api/src/agent.rs))

The server side of a message (role, model, quota, memory, tools, then storing the turn) is [agent/run.rs](../apps/server/src/agent/run.rs), one function a step.

The assistant is a closed capability router, not a free-running agent. Each message runs exactly one of `find_files`, `search_content`, `summarize_file`, `ask_question` or `workspace_overview`, and each of those wraps an existing core flow.

1. **Routing**, in order. (1) A capability the user picked is used as-is (`routing: explicit`). (2) Keyword rules (`route_by_rules`) recognise common phrasings with no AI (`rules`). (3) If a text provider is enabled, it classifies the message into `{capability, subject}` JSON (`model`). (4) Otherwise the reply lists what the assistant can do (`unmatched`).
2. **File lookup** matches every word against title or path. Kind words such as "pdfs" or "markdown" also match by extension. Results are ranked exact name, then prefix, then contains. A lookup with no name match falls back to a content search.
3. **Summarize** takes an `artifact_id`, or resolves the subject to a single file. When several files match it returns them for the user to pick from.
4. `summarize_file`, `ask_question` and `workspace_overview` need an enabled text provider. Without one they reply that AI is not configured, and nothing is sent.
5. `generated: true` marks text written by the provider, so the UI can label it apart from stored facts.
6. **Conversation memory (V0.2.32).** `send_agent_message` builds `AgentRequest.history` from the stored turns of the conversation (the last `HISTORY_MAX_TURNS` = 8; each turn is its label, its reply's markdown and the files it was about: the reply's files, else its cited files). Nothing the client sends is read. The core's `fit_history` keeps the newest turns that fit `HISTORY_TOKEN_BUDGET` (1,500 tokens, estimated at four characters), each answer cut to 700 characters. A summary request whose only subject is a reference (`asks_for_earlier_file`: "summarize it", "that file") resolves to the one file of the latest turn that had any (`last_file`; several files resolve nothing). `ask_question` runs `ask_workspace_in_conversation`: a short question or one with a reference word is searched, embedded and reranked as `follow_up_query` (the question, the turn before it and that turn's file titles), and the prompt is prefixed by `render_history`, with the system prompt saying the turns are never evidence. `AgentReply.context_turns` reports how many turns went with a generated answer. *Since V0.3.11* a lookup or a search that only points back ("search for it", "find that file", "where is it defined") is about what the latest earlier turn looked for: `earlier_subject` takes the subject of that turn's question by the same rules (a file lookup, a symbol, a search, a summarized file, or the question itself), skips turns that name nothing (an overview, another "search for it"), falls back to the file the turn listed, and leaves the message as typed when it names a subject itself or nothing earlier names one. The model's routing still does not read the history.
7. **Placement in the web client.** The assistant is not a workspace tab. CAIRN lives on its own page, `CairnPage` ([CairnPage.tsx](../apps/desktop/src/web/CairnPage.tsx)), which holds the chat list and `AssistantPanel` ([AssistantPanel.tsx](../apps/desktop/src/components/AssistantPanel.tsx)); the dock of 0.8.x was removed in V0.8.61.

### 6.8 Knowledge map ([crates/api/src/knowledge_map.rs](../crates/api/src/knowledge_map.rs), Map tab)

`RepoMemoCore::knowledge_map` computes everything per request from existing data; there are no new tables.

**Repositories are one node.** A git repository is drawn as its `repository` evidence item, never as its files (`folded_repository_files`): the node's passage counts are its files' totals, its vector for similar-content links is the normalised mean of its files' vectors and its own (`fold_repository_centroids`), and a memory card citing any of its files links to it. The pipeline figures still count every file, and coverage groups repository files in one "Repository files" row. The page draws repository nodes with a ring and always labels them.

- **Pipeline.** Files stored → indexed (or pending, or failed per `artifact_index_failures`) → passages → passages embedded with the current model.
- **Coverage.** The same counts grouped by a readable kind: the artifact type, or the extension for uploaded `file`s (PDF, Word, Excel…).
- **Graph nodes.** The 250 files with the most passages; the rest are counted in `hidden_file_count`. Memory cards that cite a visible file are added too.
- **Similar links.** Each file's centroid is the unit mean of its passage vectors. The pairwise cosine of centroids gives up to 3 neighbours per file, kept only above an adaptive bar: the mean plus a quarter standard deviation of all pairs, never above the 75th percentile. With fewer than 10 pairs a fixed cosine of 0.5 is used instead.
- **Cites links.** Memory card → file, resolving citations of a passage to its file.

The page (`KnowledgeMapPanel`) lays the graph out in the browser with a deterministic force layout (`lib/forceLayout.ts`, about 0.7 s at 280 nodes). Nodes are coloured by 3 file groups from the dataviz reference palette, validated for colour-blind readers in both themes. A table view lists every link.

**Conversations** are stored on the server (migration 0014). `assistant_conversations` holds one row per chat, owned by a single user in a single workspace and visible only to that user. `assistant_turns` holds one row per finished exchange: the label, the request and the full `AgentReply` as JSON. A request that fails leaves no row, and the first message creates the chat only after it gets a reply. A chat is titled from its first request until the user renames it. Turns are snapshots: a file that was deleted later still appears in an old reply, and opening it reports that it is missing. Since V0.2.32 the stored turns are also the assistant's memory (step 6 above): the newest ones that fit the token budget go with an Ask or a summary of "it". Lookups and searches, and the routing by rules or by the model, still read only the message. The browser remembers only which chat was last open (`localStorage`).

### 6.9 Workspace health ([crates/api/src/health.rs](../crates/api/src/health.rs), Health tab)

`RepoMemoCore::workspace_health` runs deterministic checks per request over stored facts. No AI provider is called. Files marked `outdated` or `superseded` are retired: they are never reported, but older versions still serve as history.

| Detector | Raised when | Actions |
|---|---|---|
| `older_version_active` | Several uploads share a source and path and more than one is in use | supersede (keep the latest by default), dismiss |
| `duplicate_content` | Files in use share a content hash | supersede (keep the oldest by default), dismiss |
| `removed_symbol_mentioned` | A symbol of a file's previous version is gone from its latest version and from every other file in use, and a non-code file still names it (whole identifier; a plain word only counts when written like code) | needs review, create task, dismiss |
| `outdated_evidence_referenced` | A file in use names a retired file, and no file in use carries that name | needs review, create task, dismiss |
| `stale_memory_citation` | A memory card cites a passage or file that no longer exists, a file marked outdated or superseded, or (whole-file citations) a file updated after the card. Reasons come from `StorageEngine::memory_review_reasons`; passages keep their identity by content, so one that is still there has not changed | create task, dismiss |
| `index_failed` | `artifact_index_failures` has a row for a file in use | create task, mark outdated, dismiss |
| `unconnected` (info) | With an embedding provider and 8–2,000 embedded files: no similar link (same adaptive bar as the map) and no memory card citation. Skipped when more than 15% of files would qualify | create task, dismiss |

Repository files are left out of `duplicate_content` (copies inside a repository, or between two checkouts of the same code, are the repository's business) and are compared as their repository item in `unconnected`, using the same folding as the map. They still count for indexing failures and references to removed files.

Mentions are found with an FTS5 phrase query, then confirmed on the passage text; at most 200 queries run per check. Each finding has a fingerprint built from the facts behind it. `POST /v1/workspaces/{id}/health/actions` (owners and admins) re-runs the checks, acts only on the finding as it stands now (409 when it changed), applies the change through the evidence lifecycle or the task list, and records the outcome in `workspace_health_actions`. A finding with a recorded outcome stays hidden until its fingerprint changes. Per detector, the page shows how many findings were acted on and how many were dismissed, to show which checks earn their place.

### 6.10 Repository sync ([crates/api/src/repo_sync.rs](../crates/api/src/repo_sync.rs), Repositories tab)

A git repository is a source of `type = 'git_repo'` that is kept in step with what its branch has committed. A sync lists the commit's tree with `git ls-tree`, applies the file rules, compares the result with the `repo_files` rows by git blob id, and applies the difference: new files become artifacts, edited and renamed files update their artifact **in place** (so comments, memory links and lifecycle survive), and files that left the tree keep their artifact but lose their chunks and become `outdated`. Changed files are indexed inside the same job instead of through the per-artifact queue. Each sync also writes an overview of the repository (languages, structure, key files, README opening, recent commits) as the content of **one `repository` artifact** that stands for the whole repository in the Evidence ledger; an AI summary of it is generated on request ([crates/api/src/repo_overview.rs](../crates/api/src/repo_overview.rs)). Repository links are a per-workspace setting (Settings › Repositories), checked by the server before they are stored. Syncs run in the background one at a time ([apps/server/src/repositories.rs](../apps/server/src/repositories.rs)). *Hardening:* every 5 minutes (`REPOMEMO_REPO_POLL_SECONDS`) the server resolves each repository's branch (`RepoMemoCore::repo_head`, one `git rev-parse`) and syncs the ones that moved; a sync towards the same commit is not retried within an hour, and a repository that never synced successfully waits for a person. `REPOMEMO_REPO_ROOTS` restricts links to listed folders, checked before the filesystem is touched and again after symbolic links are resolved, and on every later sync; Windows network shares (UNC paths) are refused unless a root is on one, because merely opening one sends the server account's credentials to the named host. Full design: [technical/repository-sources.md](technical/repository-sources.md).

**Linked folders (V0.15.60–67, [folder_scan.rs](../crates/api/src/folder_scan.rs), [folder_link.rs](../crates/api/src/folder_link.rs)).** A linked folder is the same `git_repo` source with `folder: true` in its metadata, so jobs, polling, indexing, quotas, removal and `repo_files` are shared and no migration was needed. `scan_folder` only lists and reads metadata: it does not follow links or junctions, never enters `.git`, hidden, dependency or build folders, leaves nested checkouts out (`git_roots`) and refuses more than 20,000 files. The "commit" is a hash of the path, size and modification time of the files the rules keep; when it moves, every kept file is read again and compared by content hash, so a rename keeps its artifact. `read_inside` refuses a path that now resolves outside the folder. A file or folder that cannot be read is left out of the comparison, so its indexed copy stays, and the next *Sync now* reads again. Folder files store an empty `commit_sha` (search and citations show no commit; history says *the linked folder*) and `origin: linked_folder` in their metadata. The file rules add what repositories do not: `SECRET_FILES` are left out, hidden folders skipped, images and files up to 10 MiB read. `repo_policy` guards the path as given and as resolved, and the server's data folder, or a folder holding it, is refused. Since V0.15.69 the workspace card, the system overview and the metrics count linked folders apart from repositories (`is_linked_folder`, `linked_folder_count`, `repomemo_linked_folders`).

### 6.11 Workspace archive

Code: [workspace_export.rs](../apps/server/src/workspace_export.rs), [workspace_import.rs](../apps/server/src/workspace_import.rs), [crates/api/src/archive.rs](../crates/api/src/archive.rs), [crates/storage/src/archive.rs](../crates/storage/src/archive.rs), [crates/domain/src/archive.rs](../crates/domain/src/archive.rs). Since V0.2.40 (export), V0.2.41 (import); the desktop app wrote archives too from V0.2.50 to V0.3.5.

- **Container:** a gzip-compressed ustar tar. `ArchiveEncoder` writes entries (names ASCII, 100 bytes at most, sizes up to 8 GiB) and hands back the compressed bytes with `drain()`, so a file goes through in 256 KiB slices; `ArchiveReader` reads them back one at a time (`read_archive_entries` reads all, for tests). Readable with `tar -tzf`.
- **Entries:** `manifest.json` (`ArchiveManifest`: `format` `repomemo-workspace-archive`, `format_version` 1, `created_at`, `app_version`, `workspace_name`, `counts`, `data_sha256`, `data_bytes`, `blobs[{hash, size_bytes}]`), `workspace.json` (`WorkspaceArchiveData`) and `blobs/<sha-256>` once per distinct stored file. The manifest comes first so an importer can refuse or preview an archive after reading a few kilobytes.
- **Records** (`StorageEngine::export_workspace_data`, reads only): workspace name and settings; sources (name and type only, no `root_uri`, so no server path or remote address leaves); folders; artifacts with their metadata; lifecycle rows and events; memory cards with citations; tasks with checklists; comments. People are `{name, email}` (`ArchivePerson`), never account ids; anonymized accounts are `Former member` with no address. Ids inside the file are the workspace's own and are only meant to be matched against each other.
- **Citations:** a whole-file citation is the artifact id; a passage citation is `{chunk_index, content_hash, start_line, end_line, heading_path}`, which the import resolves after indexing (chunk ids are not stable across servers). A link whose target is gone is counted in `omitted_citations`, not exported.
- **Not carried:** secrets (provider keys, repository and tracker credentials, webhook secrets), the chunk index and embeddings (rebuilt on import), earlier file versions, saved searches, assistant conversations and their CAIRN run traces (V0.9.39), notifications and the activity feed.
- **Route:** `GET /v1/workspaces/{id}/export` (`require_workspace_admin`, one heavy-request unit). The records are read, every file's presence and size are checked up front (a missing one is a `409`, never a short archive), then a task writes the tar into a bounded channel (`ReceiverStream` as the body), so a slow client slows the export and memory holds one file. A failure mid-stream ends the response with an error. The export is recorded as the workspace activity `workspace_exported` and an `audit` log line.
- **Web:** `WorkspaceExportSettings` in Settings downloads the response as a blob under the server's file name.
- **Import (V0.2.41, [workspace_import.rs](../apps/server/src/workspace_import.rs), [crates/storage/src/archive_import.rs](../crates/storage/src/archive_import.rs)):** `POST /v1/workspaces/import` receives the body into `<data>/imports/import-*.tmp` (a `TempFile` guard removes it; leftovers older than a day are swept on the next import), capped by `REPOMEMO_MAX_IMPORT_MB` (`AppState.max_import_bytes`), then reads it with `ArchiveReader` one entry at a time (an entry's bytes grow as they arrive, so a lying header costs nothing). Order: the manifest (≤ 8 MiB, `ArchiveManifest::check`: format, version not newer than this server's), `workspace.json` (≤ 256 MiB, length and SHA-256 against the manifest, then `WorkspaceArchiveData::check`: unique ids, every source, folder, lifecycle, task and citation reference, folder tree and depth, known states), the manifest against the storage allowance and disk floor, then each `blobs/<hash>` (hash and size verified; unlisted or missing ones are problems; total bounded by the manifest's). `dry_run=true` stops there and writes nothing. *Since V0.3.20* `background=true` has the request answer once the file is received and runs this reading as a job (`ImportJobs`: at most one per person and two on the server, kept an hour after they end); `read_archive` reports its stage and the bytes stored through `Progress`, which does nothing for the usual request. The web client (`importSharedWorkspaceArchive`) sends the `File` itself as the body, so the browser streams it from disk without holding it, then asks for the job every 700 ms (`IMPORT_POLL_MS`) and shows `<progress>` in `WorkspaceImport`; a `200`/`201` answer from an older server is still understood.
- **Write:** files go in with `store_blob`; the workspace is created with `create_shared_workspace` (the same role check as creating one, `require_workspace_creator`); `import_workspace_data` writes sources, folders, artifacts, lifecycle and history, comments, tasks and checklists, memory cards, whole-file citations and the `ai_min_role` setting in **one transaction** with new ids (a failure deletes the new workspace). Original dates are kept, and files are written with `indexed_at` set to their `updated_at` (images excepted) so the first index does not move `updated_at` and make every citing card look changed; `resume_pending` then builds the indexes (`index_version` 0).
- **Passages:** cited files (up to 100) are indexed during the request; each passage is found by chunk text hash, then by line range, else its card cites the whole file and `widened_citations` counts it. Sources of other kinds (folder, repository, tracker) become uploads named `imported:<name>`.
- **Bounds (V0.11.111, V0.11.123; audit SA-8):** the archive is read entry by entry on blocking threads (`EntryReader` over `ArchiveReader`), with a cancellation flag that the request's drop sets and the reader checks every 64 KiB. After the manifest, the entries together may unpack to what it declares plus 1 %, counted from each header before the entry is read; an entry the server does not know is a problem that refuses the archive, with its name. Every import, a dry run and one that waits for its answer included, takes a place among the `MAX_RUNNING_IMPORTS` (2) through `ImportSlot` before its body is read (`429` for a third, `409` for a second of one person). A request that announces its size is refused with `413` over `REPOMEMO_MAX_IMPORT_MB` or `507` when the disk could not keep `REPOMEMO_DISK_FLOOR_MB` free after it.
- **Trust:** no account is matched or created from an archive. Comments, tasks, checklist items and folders belong to the importer, and the archive's names, owners, reviewers and assignees are kept as text. Activity `workspace_imported` and an `audit` log line.

---

## 7. Data model

The database is SQLite in WAL mode with foreign keys on, `synchronous = NORMAL` (safe with WAL), a 15 s busy timeout, *since V0.2.159 (review P19)* read connections with a 32 MiB page cache (`REPOMEMO_SQLITE_CACHE_MB`), memory-mapped reads up to 256 MiB (`REPOMEMO_SQLITE_MMAP_MB`) and `temp_store = MEMORY` (the writer keeps SQLite's defaults), and `sqlx::migrate!` at startup. *Since V0.2.53* a released migration cannot be edited: [migrations.lock](../crates/storage/migrations.lock) holds the SHA-256 of each one and `npm run migrations:check` ([scripts/check-migrations.mjs](../scripts/check-migrations.mjs), CI) fails when one changed, vanished, is renumbered or is not locked yet (`--lock` records a new one); and the test `an_environment_made_by_v0_2_0_upgrades_in_place_and_keeps_its_data` ([tests.rs](../crates/storage/src/tests.rs), the `upgrade` CI job) opens a 0.2.0 environment (migrations 1 to 24, [the seed](../crates/storage/tests/fixtures/v0.2.0-seed.sql), its stored files) with the current code and reads it back whole. *Since V0.1.71:* one writer connection runs every write and transaction (writers queue in the pool instead of hitting `SQLITE_BUSY`), and `REPOMEMO_DB_READ_CONNECTIONS` (default 4) read-only connections serve statements that only read (`StorageEngine::reader()`; a new read statement should use it, a new write the default `pool`). A statement inside an open transaction must use that transaction, since the writer pool has no second connection. `crates/storage/build.rs` rebuilds the crate when a migration is added. *Since V0.11.118* the database library is `sqlx` 0.9 with the SQLite it bundles (`libsqlite3-sys` 0.40): a statement built at run time is wrapped in `sqlx::AssertSqlSafe`, which a call asserts only for text made of constants and names chosen in code, never from a request, and `QueryBuilder` takes no lifetime.

| # | Migration | Adds |
|---|---|---|
| 0001 | init | workspaces, sources, blobs, artifacts, chunks + `chunks_fts` (FTS5, external content, triggers), symbols, links, memory_cards, indexing_jobs, provider_settings |
| 0002 | chunk_embeddings | vectors stored as BLOBs (f32 LE) per chunk |
| 0003 | shared_auth | users, organizations, organization_memberships, workspace_organizations, workspace_memberships |
| 0004 | workspace_activity | activity log |
| 0005 | user_profiles | `users.last_connected_at` |
| 0006 | collaboration | workspace_tasks, artifact_comments |
| 0007 | evidence_lifecycle | artifact_lifecycle, artifact_lifecycle_events |
| 0008 | notifications | workspace_notifications |
| 0009 | workflow_depth | workspace_saved_searches, workspace_task_checklist_items |
| 0010 | jobs_kind_cancel | `indexing_jobs.kind`, `cancel_requested` |
| 0011 | index_version | `artifacts.index_version`, the indexer version that produced the current chunks |
| 0012 | index_failures | `artifact_index_failures` (reason and time of the last failed indexing, §6.2) |
| 0013 | folders | `folders` (nested, depth ≤ 5) and `artifacts.folder_id` (§9) |
| 0014 | assistant_conversations | assistant_conversations, assistant_turns (per-user assistant chats, §6.7) |
| 0015 | workspace_health | workspace_health_actions (what administrators did with each health finding, §6.9) |
| 0016 | refresh_tokens | hashed, rotating refresh tokens (§4) |
| 0017 | repo_files | one row per tracked path of a repository source: its artifact, git blob id, commit and `removed_at` (§6.10) |
| 0018 | session_security | `users.session_version` (§4), and indexes for token purging, blob garbage collection and job pruning |
| 0019 | system_administration | `users.is_system_admin`, `system_settings` (run-time overrides), `system_audit_events` (§8c) |
| 0020 | user_avatars | `user_avatars` (one PNG/JPEG/WebP blob per user, kept out of `users` so listings never load it) |
| 0021 | app_admin | `users.is_app_admin` (System access without the wildcard) |
| 0022 | server_setup | one-row `server_setup` (first administrator, completion); servers that already had accounts are marked complete (§8b-bis) |
| 0025 | mail | V0.2.9. `mail_settings` (one row: server, port, `tls`/`starttls`, user, **sealed** password, sender) and `mail_outbox` (queued, sending, sent, failed; attempts, next attempt; the body is emptied once a message is sent or given up on). |
| 0036 | artifact_versions | V0.2.38. `(artifact, version) → content hash, size, mime type, became current at, replaced at, replaced by`: the content a file had before each new upload; deleted with the artifact. Blob collection treats these hashes as referenced. |
| 0037 | admin_token_scope | V0.2.140. `personal_access_tokens.scope` accepts `admin` (read and write plus the routes that grant access, delete, repoint, link or export); the table is rebuilt as in 0024 |
| 0038 | membership_origin | V0.2.142. `workspace_memberships.origin` (`organization` or `direct`; older rows are `direct` unless they match the organization role exactly) and `workspace_membership_removals` (a member of the organization a workspace removed) |
| 0043 | webhook_deliveries | V0.3.22. `(id, source, received at, sender, event, delivery id, outcome, reason, resent at, resent by)`: the calls a source's webhook received that were signed right, the newest 100 per source; deleted with the source. |
| 0042 | review_snoozes | V0.3.10. `(user, workspace, item kind, item id) → until, created at`: the review items a person put aside until a date; deleted with the person or the workspace; expired rows are cleared when the person snoozes again and ignored by reads |
| 0041 | artifacts_listing_index | V0.2.154. The index `idx_artifacts_workspace_updated (workspace_id, updated_at DESC, path)`, which holds the order of the file list so a page is its first rows |
| 0040 | job_started_by | V0.2.151. `indexing_jobs.started_by` (the account that started the job; null for jobs of earlier versions and the server's own), so a job is cancelled by its starter or an administrator |
| 0039 | refresh_token_reasons | V0.2.144. `refresh_tokens.revoked_reason` (`rotated`, `signed_out`, `ended`, `reuse`) and `replaced_at` (when a rotation happened), so a token rotated less than 30 seconds ago and presented again is told apart from theft |
| 0035 | artifact_mentions | V0.2.30. `(from item, to file artifact, kind, label)`: the files, symbols and commits an issue or pull request names; deleted with either artifact. |
| 0034 | connector_items | V0.2.27. `(source_id, external_id) → artifact, kind, state, content hash, remote update time`: the issues (and, since V0.2.28, pull requests) a connector keeps; deleted with the source. |
| 0033 | repo_file_last_change | V0.2.24. `repo_files.last_author`, `last_authored_at`, `last_change_commit`: who last changed each file, from one `git log` pass per sync. |
| 0032 | repo_webhooks | V0.2.23. `source_id → sealed secret, last_received_at`: the secret that signs push webhooks for one repository (and, since V0.2.31, webhooks for one connector); deleted with the source. |
| 0031 | repo_credentials | V0.2.19. `source_id → (kind, username, sealed secret)`: a token or deploy key per remote repository link, sealed like provider keys and bound to its link; deleted with the source. |
| 0030 | account_anonymization | V0.2.17. `users.anonymized_at` (NULL: personal data still there). |
| 0029 | account_deactivation | V0.2.16. `users.deactivated_at` (NULL: active). |
| 0028 | mail_digests | V0.2.15. `user_id → last_sent_at` of the daily digest. |
| 0027 | notification_preferences | V0.2.14. `(user_id, kind) → channel` (`both`, `app`, `mail`, `none`); no row means both. |
| 0026 | email_verification | V0.2.13. `users.email_unverified_at` (NULL: verified, so every earlier account stays so) and `email_verifications` (hashed token, user, the address it was made for, expiry, used). |
| 0024 | system_token_scope | V0.1.67. Rebuilds `personal_access_tokens` so `scope` also allows `system`. |
| 0023 | access_links_and_tokens | V0.1.63. `invitations` (hashed link token, email, target, role, inviter, expiry, accepted/revoked), `password_resets` (hashed, one-time, 24 h), `personal_access_tokens` (hashed `rmp_…`, prefix, scope, expiry, last use, revoked) (§4) |
| 0089 | agent_conversation_summary | assistant_conversations.summary_json (the rolling summary of a chat's older turns) |
| 0088 | agent_runs | agent_runs, agent_steps (a CAIRN run per answer and its steps, personal, pruned after `REPOMEMO_CAIRN_TRACE_DAYS`) |

```mermaid
erDiagram
  organizations ||--o{ organization_memberships : has
  users ||--o{ organization_memberships : in
  organizations ||--o{ workspace_organizations : owns
  workspaces ||--|| workspace_organizations : "belongs to"
  workspaces ||--o{ workspace_memberships : has
  users ||--o{ workspace_memberships : in
  workspaces ||--o{ sources : has
  sources ||--o{ artifacts : groups
  blobs ||--o{ artifacts : "content_hash"
  artifacts ||--o{ chunks : "indexed into"
  chunks ||--o| chunk_embeddings : "vector"
  artifacts ||--o{ symbols : "code symbols"
  artifacts ||--o| artifact_lifecycle : "review state"
  artifacts ||--o{ artifact_lifecycle_events : history
  artifacts ||--o{ artifact_comments : discussion
  workspaces ||--o{ memory_cards : has
  memory_cards ||--o{ links : "cites chunk or artifact"
  workspaces ||--o{ workspace_tasks : has
  workspace_tasks ||--o{ workspace_task_checklist_items : has
  workspaces ||--o{ workspace_saved_searches : has
  workspaces ||--o{ workspace_activity : logs
  users ||--o{ workspace_notifications : receives
  workspaces ||--o{ indexing_jobs : runs
  workspaces ||--o{ provider_settings : configures
  workspaces ||--o{ assistant_conversations : has
  users ||--o{ assistant_conversations : owns
  assistant_conversations ||--o{ assistant_turns : contains
  sources ||--o{ repo_files : "tracks paths"
  artifacts ||--o| repo_files : "holds file"
```

Notes:

- `links` is polymorphic: `from_type`/`to_type` are strings without an FK. `delete_artifact` removes the links pointing to the artifact and its chunks explicitly in a transaction.
- Nearly every child table cascades on `workspaces` delete. `created_by_user_id` columns use `ON DELETE RESTRICT`, so **a user who created tasks, checklist items or saved searches cannot be hard-deleted**. No user-deletion route exists yet.

---

## 8. Real-time events

- `WorkspaceEventBus` ([events.rs](../apps/server/src/events.rs)) holds one `tokio::broadcast` channel per watched workspace, created on subscribe with capacity 128. Publishing to a workspace nobody watches creates nothing, and the maintenance pass drops channels whose subscribers left. A consumer that falls behind receives a `resync` event (`{"type":"resync","missed":n}`) telling it to reload, instead of silently missing events.
- Storage calls `JobObserver::on_job_changed` on every job insert or update, and `ActivityObserver::on_activity_recorded` on every activity row. The bus serialises these as `{"type":"job"|"activity", …}` with the SSE event name set to match.
- *Hardening:* a stream lives no longer than the token that opened it. A watcher re-checks every 30 s and closes the stream once the token expires, the user's sessions are ended, or the user is no longer a member of the workspace. *Since V0.2.140* it also closes when a personal access token that opened the stream is revoked or expires (`personal_token_active`).
- **Activity by role (*since V0.2.141*, review E6).** Who did what, with its summary, is the activity feed, which `GET …/activity` gives to owners and administrators only; the stream now matches. `workspace_events` reads the effective role when it opens and the watcher re-reads it every 30 s into an `AtomicBool`; `workspace_event_message` sends `WorkspaceEvent::Activity` as the `activity` event only while it is set, and every other reader gets `event: changed` with `{"type":"changed","action","subject_type","subject_id"}` (`changed_notice`: the id only for a file, card, task, folder, repository, connector or saved search, which a reader can open; no actor, summary or time). The web client's `fromWire` turns a `changed` notice into the activity event its listeners already handle, so pages still refresh live for a viewer; a change the viewer made themselves also refreshes, as the notice has no actor to compare.
- **System stream.** `subscribe_system_jobs` is one more broadcast channel (capacity 256) that receives every workspace's job events, never activity. `GET /v1/system/events` serves it to system and app administrators; its watcher closes the stream on token expiry, ended sessions or a removed System role.
- **Web client** ([liveEvents.ts](../apps/desktop/src/lib/liveEvents.ts)). A native `EventSource` cannot send the `Authorization` header, so `openSharedEventStream` uses `fetch` (through the same refresh-on-401 wrapper as every request) and `readEventStream` parses the `event:`/`data:` blocks. `useLiveEventHub(path)` keeps one stream per page open, reconnects with backoff (1 s up to 30 s) and sends listeners a `resync` after a reconnect; `useLiveEvents(listener)` subscribes, through `LiveEventsContext` for child panels. The workspace page and the artifact page each open the workspace stream. The ledger, repository list and page, tasks, memory and activity reload only what an event touched, coalesced over about 0.6 s, and metrics at most every 3 s. Running jobs are seeded from `GET …/jobs?status=running`. The System Jobs page uses the system stream. While a stream is down, the earlier polling (3 s ledger, 1.5 s repository syncs, 10 s System jobs) takes over; while it is up, polling drops to a 15–60 s safety net.

## 8b. Background processes (*hardening*)

| Process | Where | What it does |
|---|---|---|
| Startup recovery | `build_state` in [lib.rs](../apps/server/src/lib.rs) | Marks every job a previous process left `running` or `pending` as failed ("Interrupted by a server restart."), whatever its kind, before queues start |
| Index queue | [indexing.rs](../apps/server/src/indexing.rs) | §6.2 |
| Embedding queue | [embedding.rs](../apps/server/src/embedding.rs) | §6.4 |
| Repository syncs and polling | [repositories.rs](../apps/server/src/repositories.rs) | §6.10 |
| Maintenance | [maintenance.rs](../apps/server/src/maintenance.rs) | Every hour (`REPOMEMO_MAINTENANCE_INTERVAL_MINUTES`), first one minute after start: purges expired refresh tokens, prunes finished jobs older than 90 days and system audit events older than 365, collects orphan blobs and previews (§6.1), forgets idle rate-limit counters, event channels and client sightings, re-queues missing embeddings, retries indexing that failed for good every 6 hours, and runs `PRAGMA optimize` plus a WAL checkpoint so the log does not grow without bound; on PostgreSQL it runs `ANALYZE` and reports the rows waiting to be vacuumed, the last vacuum and the transaction age (V0.12.119, `MaintenanceReport.database`). Once a day it also runs `StorageEngine::check_consistency` (V0.12.127, `consistency.rs`): references to something gone and stored files missing on the disk are reported, while lost folders, task counters and the search tables of SQLite are put right. A failing step is logged and the others still run. Its settings are read before every pass, its status (running, last and next run, last report) is kept for the System page, and a system administrator can run it by hand |

## 8b-ter. Platform host (environment folders, [environment.rs](../apps/server/src/environment.rs))

A `Host` sits in front of the application router. Detached, it answers the `/v1/platform/*` routes, `/health` (`environment_required: true`) and 503 `environment_required` for everything else. Attached, it forwards every request to the environment router built by `build_state`. The unlock code is `REPOMEMO_SETUP_CODE` or one generated per start and printed on the console; it also opens the first-run onboarding of a new environment. Names are letters, digits and `-_.` (at most 48, no reserved Windows names); the folder must be a direct child of `workspace-data/` and not a link. Structure check ([storage environment.rs](../crates/storage/src/environment.rs)): empty, or `repomemo.sqlite` with the SQLite header, the core tables, no failed or newer migrations, and `blobs` a folder. **Pinned and managed modes.** `Host.pinned` is the folder name from `REPOMEMO_SERVER_DATA_DIR`. Without it, a successful create or attach writes the name to `workspace-data/.last-environment` (the leading dot keeps it out of the list), and `Host::start` re-attaches it when it still inspects as a valid environment. Otherwise the file is removed, a warning is logged and the menu shows. Detaching removes the file. With a pin the file is never read or written, so the variable always wins at startup, and `/v1/platform` reports `pinned_environment` so the web app can warn before a switch. Detach: bumps every session version and revokes refresh tokens, sets `closing` (event streams end), aborts maintenance and repository polling, checkpoints and closes the pool, stops log files.

## 8b-bis. First-run setup (*onboarding*, [setup.rs](../apps/server/src/setup.rs))

**State.** `server_setup` holds at most one row ([storage setup.rs](../crates/storage/src/setup.rs)): no row and no account is **new**; a row without `completed_at` is **finishing**; `completed_at` set is **complete**, and nothing in the application clears it. Accounts without a row (created with the onboarding off, or before it existed) count as complete; migration 0022 marks existing servers complete.

**Guardrails.**
- *Setup code.* On a new server with `REPOMEMO_SETUP_WIZARD` on, the server takes `REPOMEMO_SETUP_CODE` or makes a 12-character code (an alphabet without look-alike characters) at startup and prints it in a framed block on standard error, not through tracing, so it never reaches the log files or the Logs page. Codes are compared without regard to case or separators, in constant time. Wrong codes count per client address (10 failures, then 15 minutes), on top of the sign-in rate limit.
- *One first administrator.* `create_setup_admin` inserts the user with `is_system_admin = 1` only `WHERE NOT EXISTS` any account or setup row, and writes the setup row in the same transaction.
- *Registration closed.* While the onboarding is pending, `POST /v1/auth/register` answers 403 and `/health` reports `setup_required: true`.
- *Remaining steps.* Checks and completion need a system administrator's session and the finishing state; the settings steps use the System API. Every setup endpoint answers 409 once complete (404 with the onboarding off).
- *Client.* The web app asks `GET /v1/setup` before anything else and shows the onboarding only when the server says so; `/setup` redirects away otherwise. In the finishing state, sign-in shows a setup notice and no registration; a signed-in account that is not a system administrator sees a waiting page.

Setup events are audited (`server_setup_admin_created`, `server_setup_completed`). With `REPOMEMO_SETUP_WIZARD=false`, the first registered account becomes system administrator and completes the setup.

## 8c. System administration internals

- **Instance branding (V0.11.308).** The logo (a `data:` address, checked as PNG, JPEG or WebP of at most 512 KiB and 2048 px), name and description are one `system_settings` row, `instance_branding`, which the run-time settings skip. `GET /v1/instance` is public; `PUT /v1/system/instance` needs a full system administrator. Database backups carry it; workspace archives do not.
- **Relations read from files (V0.11.310).** `crates/api/src/text_relations.rs` compares the first 20 passages of each file drawn on the map (repositories excepted) and adds `reference`, `subject`, `version` and `folder` edges, each with a `reason`. Computed with the map and cached with it; nothing is stored, and no model is called.
- **Map drawing (V0.11.311).** `web/map/clusters.ts` groups linked nodes by label propagation, lays each group out with `lib/forceLayout.ts` and packs the boxes in rows; nodes without a link are listed beside the canvas, not drawn.
- **Run-time settings.** `RuntimeSettings` is built from the environment, then overridden by `system_settings` rows and held in a `SettingsCell` that is swapped whole on change; handlers read a snapshot (`state.settings()`). The maintenance loop and the repository poller re-read their interval each round, so changes apply without a restart. Settings that widen what the server can reach (repository roots, AI hosts, origins, proxy trust, secret key, body limit) stay environment-only and are shown read-only.
- **Logging** ([logs.rs](../apps/server/src/logs.rs)). `main.rs` calls `init_logging()`, which installs one stack: a reloadable `EnvFilter`, a reloadable console layer (tracing's text or compact formatter, or a JSON-lines writer), and a capture layer that keeps events in memory (2,000 general and 1,000 `audit` events in separate rings, so noise cannot evict security events) and hands them to the file writer.
  - *Categories.* The filter is compiled from a level per category: **security** (`audit`), **workspace activity** (`activity`), **background jobs** (`jobs`, the indexing, embedding, repository, maintenance and conversion modules, `repomemo_api::repo_sync`, `repomemo_git`), **HTTP** (`tower_http`), **AI** (`repomemo_ai`, `reqwest`), **database** (`repomemo_storage`, `sqlx`), **performance** (`timing`: since V0.1.66, `record_timing` in [lib.rs](../apps/server/src/lib.rs) logs at debug how long search, Ask, metrics, the artifact query, the knowledge map and health took, with `operation`, `workspace_id`, `elapsed_ms` and `items`), and a default level for everything else. Defaults: info, except HTTP and database at warn. A `RUST_LOG` from the environment is used as-is until an administrator sets a level.
  - *New log sources.* Every workspace activity row is logged under `activity` with `workspace_id`, `action`, `actor` and `subject`; job starts (debug), completions, cancellations (info) and failures (warn) under `jobs` with `workspace_id`. Both feed the Logs page's workspace filter.
  - *Files.* With file output on, a dedicated thread appends JSON lines to `<data dir>/logs/repomemo-YYYY-MM-DD.jsonl` (UTC), flushing every second, so request handling never waits on the disk. Files are always JSON lines whatever the console format, so the server can search them. Maintenance deletes files older than the retention.
  - *Live changes.* The logging settings are part of the run-time settings; every change re-applies the filter, the console format and file output immediately. The module never logs through tracing itself (problems go to standard error), so the sinks cannot feed back into themselves.
- **Telemetry.** A middleware counts requests by outcome, keeps per-minute counts for an hour, and notes each client (origin, `X-RepoMemo-Client`, user agent summarised as "Browser on OS", last address; at most 500, forgotten after 24 h). Health checks are counted but not listed. Open event streams are counted while they live.
- **Audit.** `system_audit_events` records role grants and removals (including at startup and on first registration), settings changes and resets, ended sessions, lifted lockouts and manual maintenance, with the actor. Changes made from the admin console add a `console_command` event holding the exact line.
- **Quotas** ([quotas.rs](../apps/server/src/quotas.rs), *since V0.1.75*). `check_incoming` runs before an upload, a new file version or a new note is stored: free disk below `disk_floor_mb` plus the incoming size → `507 disk_low`; the workspace's stored bytes (`SUM(size_bytes)`) plus the incoming size over `workspace_storage_mb` → `413 workspace_full`; for uploads, the person's `uploads` rate limiter (per hour) → `429`. *Since V0.2.153* an upload or a new version is checked twice: against its `Content-Length` before any of it is read (this check counts toward the hourly limit), and against the bytes that arrived (room only). `check_new_workspace` counts workspaces the person owns (`workspaces_per_person` → `409 workspace_limit`). Free space comes from `GetDiskFreeSpaceExW` on Windows (one `unsafe` call) and `df -Pk` elsewhere; when it is unknown, the floor does not apply. All four are run-time settings in the *Limits* group.
- **Backups** ([backup.rs](../apps/server/src/backup.rs), *since V0.1.75*). `make_backup` writes `backups/<name>.partial/`: `repomemo.sqlite` through `StorageEngine::snapshot_database` (`VACUUM INTO` on a read connection, so writes carry on and the copy is a consistent WAL snapshot; on PostgreSQL `repomemo.pgdump` through `pg_tools::dump`, V0.12.114, with the schema it was made from in the manifest as `postgres_schema`), `blobs/` through `copy_files` (a file the newest backup has at the same path and size is hard-linked; a file that vanished is counted as `missing_blobs`), `secret.key` when present, and `manifest.json` last (since V0.2.42, with `REPOMEMO_BACKUP_KEY` set the database, the key file and each stored file are sealed instead: `*.enc`, see below); then the folder is renamed to `backup-YYYYMMDD-HHMMSS`, so a listing never shows half a backup, and older ones beyond `backup_keep` and leftover `.partial` folders are deleted. One backup or restore runs at a time (`BackupStatus`, polled by the page). `restore_backup` stages `workspace-data/<name>.restoring`, renames it into place and opens it with `StorageEngine::open` (migrations run, `system_statistics` counts, then `close`); a copy that does not open is removed. The restore always targets a new name (`environment::validate_name`), so the running environment is never written. **Sealed backups (V0.2.42, [backup_crypto.rs](../apps/server/src/backup_crypto.rs)):** `choose_cipher` takes the passphrase from `AppState.backup_key` (`ServerConfig.backup_key`, at least 16 characters, checked at start) and, **since V0.11.241 (format 2, SA-22)**, gives every backup a salt of its own (so a sealed file is no longer hard-linked from the backup before); each chunk's additional data holds the header, the last-chunk flag and `place(backup name, path in the backup)`, so a file opens only where it was sealed (format 1 files still open, without the place: the legacy reader, and sealing a backup again writes format 2); the manifest's `encryption` also holds `format`, `files_digest` (SHA-256 of `backup-files.sha256`, the list of every file and its hash, written beside the files) and `manifest_mac` (HMAC under a key derived from the backup key, over the manifest's fields and the digest); `verify_sealed_backup` runs before a restore and before sealing again and names the file that is missing, added, changed or from another backup; an iteration count outside `KNOWN_ITERATIONS` is refused; the key is PBKDF2-HMAC-SHA-256 (600,000 rounds, 16-byte salt), the manifest's `encryption` holds `{cipher, kdf, iterations, salt, key_check, chunk_bytes}` where `key_check` is an HMAC of a fixed text under the derived key. `BackupCipher::seal_file` writes `RMBK`, a version byte and an 8-byte random nonce prefix, then 64 KiB chunks sealed under nonce prefix plus a 32-bit counter, with the header and a *last chunk* flag as associated data (so a cut, moved or repeated chunk fails); `copy_files` has `CopyMode::{Plain, Seal, Open}`. **Second copy (V0.2.43, [backup_copy.rs](../apps/server/src/backup_copy.rs)):** after a backup, `copy_pending` copies the newest `backup_keep` backups that have no `copy.json` (oldest first) with `copy_backup`: it writes `<dest>/<name>.partial`, hashes every file with SHA-256 while reading it (`copy_hashing`), reads it back from the destination and compares, hard-links a file to the previous copy when its hash equals the one in that copy's `SHA256SUMS` (a link that fails falls back to a copy), checks the totals against the manifest's `files` and `bytes` (new fields, zero for older backups), writes `SHA256SUMS` and the manifest, then renames; a destination inside the backups folder is refused; an existing copy is re-verified (`verify_copy`) and replaced when it does not check out. On success the source backup gets `copy.json {destination, copied_at, files, bytes, linked}` (listed as `BackupManifest.copy`), `prune_copies` trims the destination to `backup_keep`, and a failure makes the job `succeeded: false` with the reason while the backup stays. `run_scheduled` retries pending copies on every maintenance pass; the gauge `repomemo_backup_copy_last_timestamp_seconds` and the *Second copy of backups* server check report it. `restore_backup` opens the cipher from the manifest **before it makes any folder** (`KeyError::Mismatch` is refused with a plain message; no key set is refused too), then `copy_into` opens each file into the staging folder. `run_scheduled` is called by the maintenance loop after each pass.
- **Metrics** (`system::metrics`, *since V0.1.75*). An `Exposition` builder writes OpenMetrics text (`# TYPE`, `# HELP`, counters as `<name>_total`, `# EOF`) from `system_statistics`, the telemetry counters, the queues, file sizes, free disk, `StorageEngine::vector_index_usage`, `abandoned_readings` and the newest backup. Name and label values are fixed in code, so only label values are escaped.
- **Admin console** ([system/console.rs](../apps/server/src/system/console.rs) for the catalog and the parsing, `system/console/` for a function per command, [technical/admin-console.md](technical/admin-console.md)). A fixed catalog of commands parsed on the server (words, quoted values, `--flag value`, `--yes`). Each command calls an existing System handler, or the workspace job cancel, with the caller's identity, so it adds no rights and no business logic. Unknown options are refused rather than ignored. Detaching the environment and granting the system administrator role are left to the pages. The logo and opening lines live in `repomemo_domain::console`, so the terminal client ([apps/console](../apps/console/src/main.rs), `repomemo-console`: `reqwest`, `rustyline` for history and completion, `rpassword`) and the web page show the same text.

---

## 9. Web client architecture

| Concern | Implementation |
|---|---|
| Entry | [main.tsx](../apps/desktop/src/main.tsx) loads fonts and CSS, then `App` chooses the runtime |
| Routing | `navigate()` uses `history.pushState` plus a `popstate` listener ([router.ts](../apps/desktop/src/web/router.ts)); `parseRoute(pathname)` returns a typed `Route` (`workspaces`, `dashboard`, `profile`, `notifications`, `system`, `workspace`, `artifact`, `memory-card`, `not-found`) and `routePath` is its inverse. `SharedWebAppContent` switches on `route.name`. There is no router library |
| Routes | `/setup`, `/login`, `/register`, `/invite#<secret>`, `/reset-password#<secret>` (V0.1.63 path links are moved to the fragment), `/dashboard`, `/profile`, `/notifications`, `/system[/:page]`, `/workspaces[?organization=&createOrganization=1]`, `/workspaces/:ws/:section` (12 sections: overview, evidence, documents, repositories, retrieval, map, health, review, memory, tasks, people, settings), `/workspaces/:ws/artifacts/:id`, `/workspaces/:ws/memory-cards/:id`, and a fallback `SharedRouteNotFound`. Before any route, `GET /v1/platform` and `GET /v1/setup` decide whether the environment menu or the setup wizard shows instead |
| Session | Access token in `sessionStorage`. *Since V0.1.68* the refresh token is an `HttpOnly; SameSite=Strict` cookie (`repomemo_refresh`, `__Secure-repomemo_refresh` over HTTPS since V0.2.144; set by [web_session.rs](../apps/server/src/web_session.rs) for requests sending `X-RepoMemo-Client: web`) and `localStorage["repomemo.shared.session"]` only marks that a session may be renewed; every request is made with `credentials: "include"`. A refresh token left in `localStorage` by an older version is sent once and removed. `hydrate()` loads session, organizations and workspaces in parallel on boot. A 401 triggers one silent refresh and a retry; *since V0.2.144* a renewal runs inside `navigator.locks` (`repomemo-refresh`), so the tabs of a browser renew one at a time, and a 409 is asked again twice after 300 ms; when that fails the user is sent to sign-in. After a password change the client stores the fresh session the server returns. The profile page offers **Sign out everywhere** |
| State | *Server state* of a workspace page is in the TanStack Query cache ([queryClient.ts](../apps/desktop/src/lib/queryClient.ts), `workspaceKeys`): `useServerState` returns the cached value and a `useState`-style setter that writes the cache, section data is fetched only while its section is shown (`enabled`), live events call `invalidateKeys(workspaceInvalidation.ledger \| memory \| tasks \| metrics)`, and `load()` invalidates everything under `["workspace", id]`. The cache is cleared when the session ends. Since V0.2.3 the other pages (dashboard, profile, notifications, evidence detail and memory card detail) use the same cache: personal data under `accountKeys`, detail pages under their workspace (`workspaceKeys.artifact*`, `memoryCard`), with `staleTime: 0` so a page refetches when it opens. *UI state* stays in component state, kept per section: each section of the workspace page (`src/web/workspace/*Section.tsx`) reads its data through the hooks of `workspace/data.ts` and holds its own state with `sectionState`, which remembers it in a per-workspace store while the section is away. *Code splitting:* [lazy.tsx](../apps/desktop/src/web/lazy.tsx) loads the System area, map, document viewer, editor, health and repository panels on first use *Since V0.2.99* the System pages read through the same cache: `useSystemData` ([web/system/shared.tsx](../apps/desktop/src/web/system/shared.tsx)) wraps `useServerState` with `systemKeys` (always `staleTime: 0`), polling is the query's `refetchInterval` and an answer for a page that was left only reaches the cache. *Since V0.2.100* the repositories list, a repository's page and file list and the connectors list read the same way (`repositoryKeys`, `workspaceKeys.repositories`, `workspaceKeys.connectors`), and the end of a sync is announced from a change of the cached data. *Since V0.2.101* the knowledge map, the document viewer (preview, render status, rendered and original PDF) and the assistant (capabilities, chats) read the same way; `useErrorToast`, `useObjectUrl` and `useAssistantCommands` in `lib/` are the small hooks they share. |
| API client | [lib/api/](../apps/desktop/src/lib/api/) holds one module per area (V0.11.2): `core.ts` (the server address, the session and its renewal, `SharedApiError` and the one `request` function), then `auth`, `profile`, `organizations`, `workspaces`, `tasks`, `evidence`, `memory`, `cairn`, `connectors`, `repositories` and `system`; [sharedApi.ts](../apps/desktop/src/lib/sharedApi.ts) only re-exports them, so no import changed. `request` wraps `fetch`, adds `Bearer` and JSON, turns the error envelope into `SharedApiError(status, message)`, and uses `requestText` for Markdown export. It maps camelCase inputs to snake_case bodies |
| Types | [generated/domain.ts](../apps/desktop/src/generated/domain.ts) is generated from `crates/domain` by `scripts/generate-types.mjs` (CI checks it is current). [types.ts](../apps/desktop/src/types.ts) re-exports the 70 types that are identical and keeps the 28 the client shapes differently (extra optional fields, looser `metadata`), plus server-local response types |
| Layout | `SharedLayout` provides the header, theme, command palette button, notifications, profile and sign-out, plus a rail (`OrganizationRail`) and a `WorkspaceTopbar`. Since V0.2.47 it is a `div` holding a skip link, a `header`, a labelled `aside` and the one `main#main-content` |
| Desktop shell | *Since V0.3.6 this is all the shell holds:* eight commands and the HTTP plugin, in two files (`lib.rs`, `connection.rs`). It no longer boots `RepoMemoCore`, has no `AppState`, no data folder of its own and no dialog plugin or permission (`dialog:default`, `tauri-plugin-dialog` and `@tauri-apps/plugin-dialog` are gone), and `cargo tree -p repomemo-desktop` no longer reaches any `repomemo-*` crate or `chrono`; its direct dependencies are `keyring`, `serde`, `serde_json`, `tauri`, `tauri-plugin-http` and `url`. *Since V0.2.49.* [src-tauri/src/connection.rs](../apps/desktop/src-tauri/src/connection.rs) holds the chosen server (`Connection`, set at start from `server.json` in the app config folder or by `prepare_server`) and the commands `current_server`, `prepare_server`, `remember_server`, `forget_server` (deletes the credential and the file, then `app.restart()`), `save_session`, `load_session`, `clear_session` (the `keyring` crate, service `RepoMemo`, user = the server's origin) and `open_external` (`rundll32 url.dll,FileProtocolHandler`, `open`, `xdg-open`; http and https only). `normalize_server_url` decides what an address is; `lib/serverAddress.ts` repeats it for the page. The window is built in `lib.rs` from the configuration (`"create": false`) with `on_navigation(is_app_url)`; `tauri-plugin-http` is registered but `capabilities/default.json` does not grant it: `allow_server` adds a runtime capability (`CapabilityBuilder`, `dynamic-acl`) for `http:default` scoped to `<origin>/*` and the `main` window. In the page, `configureDesktopApi(origin, fetch)` swaps the transport of `sharedApi.ts` (`httpFetch`), sets the client name to `desktop` (so the server returns `refresh_token` in the body, see `web_session.rs`) and keeps the refresh token in `sessionStore` instead of a cookie. CSP of the window: `connect-src 'self' ipc:` is enough because requests leave through the plugin; `frame-src blob:` for previews |
| Archive writer | *Since V0.2.50.* [crates/api/src/archive.rs](../crates/api/src/archive.rs) `write_workspace_archive` (exposed as `RepoMemoCore::export_workspace_archive`) writes the workspace archive of §6.11 from a storage to a file: `export_workspace_data`, the distinct blobs checked on disk, `manifest.json`, `workspace.json` and `blobs/<hash>` through `ArchiveEncoder` into `<name>.part`, then renamed. The server's own export streams the same entries. It has had no caller since V0.3.6, when the desktop shell stopped writing archives; `POST /v1/workspaces/import` is unchanged |
| Narrow screens | *Since V0.2.48.* [13-narrow-screens.css](../apps/desktop/src/styles/13-narrow-screens.css) is the last stylesheet and only adds, below 900 px (`NARROW_QUERY` in [useMediaQuery.ts](../apps/desktop/src/lib/useMediaQuery.ts), the one place code reads it) and 640 px. It exists because `html, body, #root, .shared-home` are `overflow: clip` (file 11, so a focus or `scrollIntoView` cannot shift the wide shell) and nothing re-enabled scrolling when the layout stacks. `SharedLayout` folds the rail (`.shared-home-rail[data-open]`, `.shared-rail-body`); `AssistantDock` becomes `.shared-assistant-dock.sheet` (fixed, bottom, `88dvh`, with `.shared-assistant-backdrop`) with its own open state, not persisted, so the saved wide state is kept. No layout was rendered while writing it; see the checklist in the roadmap |
| Accessibility | *Since V0.2.47.* `RouteAnnouncer` ([RouteAnnouncer.tsx](../apps/desktop/src/web/RouteAnnouncer.tsx)) is mounted by `SharedWebApp` with `pageTitle(route, names)` and `pageKey(route)` ([pageTitle.ts](../apps/desktop/src/web/pageTitle.ts)): it sets `document.title`, renders the title in an `aria-live` status and, when `pageKey` changes (another page, not another section), focuses `#main-content` once the page exists (retrying for 3 s while a lazy area loads). Toasts pause on focus as well as hover. [scripts/check-accessibility.mjs](../scripts/check-accessibility.mjs) (`npm run a11y:check`, CI) takes the TypeScript syntax tree of `apps/desktop/src` (not tests) and the winning light and dark colour tokens (`:root` blocks in file order, dark blocks over them) and fails on unlabelled fields, unnamed buttons and links, `<img>` without `alt`, click handlers on non-controls, `aria-label` on elements without a role, `<th>` without `scope`, positive `tabIndex`, a `role="toolbar"` without a name, an orientation and a key handler, a dialog built outside `components/ui/dialog.tsx` or a shared one without its skip link (`rm-dialog-skip`), a rule that gives a button, an icon button or a close or remove control a box under 24 px in both directions (`--target-min`), text below 4.5:1 and the focus ring below 3:1; `a11y-allow: <rule> <why>` in a comment above an element is the one way to except it |
| Command palette | *Since V0.3.13* the palette keeps recents and offers *New note*: `lib/paletteRecents.ts` holds up to eight `{id, label, hint, to, workspaceId}` per account in `localStorage` (`repomemo.palette.recent.<user id>`), validated on read (an app path only: no scheme, no `//`, no other characters), added when a file, card, section or workspace entry is run, and listed as the `Recent` group while the field is empty, only for workspaces the account still lists; *New note* (`new-note` action, shown for any role but viewer in the open workspace) calls `requestNewNote` on `lib/assistantBridge.ts` and navigates to the Evidence section, whose `EvidenceSection` takes the request once (`takeNewNoteRequest`), scrolls to the note form and focuses its title. `CommandPalette` ([CommandPalette.tsx](../apps/desktop/src/web/CommandPalette.tsx)) is mounted by `SharedWebApp` beside every signed-in page. Ctrl or ⌘ K (a window `keydown`) or `openCommandPalette()` (the header button, a window event) opens a Radix dialog holding a combobox and a listbox. `paletteEntries` ([paletteEntries.ts](../apps/desktop/src/web/paletteEntries.ts)) is a pure function of the query, the account's workspaces, the open workspace, its files (`GET /v1/workspaces/{id}/artifacts`, read when the palette opens) and the cards `searchSharedMemoryCards` found after 200 ms; it returns groups in a fixed order (Assistant, Files, Memory, This workspace, Workspaces, Pages, System), at most 40. Assistant entries exist only on a workspace section page, where the dock is; they go through [assistantBridge.ts](../apps/desktop/src/lib/assistantBridge.ts), which keeps one pending command until `AssistantPanel` takes it (the dock opens for it). No server route is involved |
| UI kit | Local shadcn-style `Button`, `Input`, `Textarea` and `Dropdown` (Radix Select), with `@phosphor-icons/react` (since V0.8.51; `@tabler/icons-react` before); *since V0.2.68* every icon next to text takes one of three sizes from `ICON_SIZE` ([ui/icon.ts](../apps/desktop/src/components/ui/icon.ts): `sm` 14, `md` 16, `lg` 18), and only illustrations (avatars, empty states, setup steps, file tiles, the page loader) keep a larger one. *Since V0.2.58* a `Dropdown` list is at most `min(320px, var(--radix-select-content-available-height))` tall, scrolls in its viewport and has Radix scroll arrows; its trigger is `width: auto` with `min-width: 160px`, and a form that wants a full-width dropdown lists its container in the stretch rule of `01-tokens-and-shared-web.css` (`width: 100%; min-width: 0`) *Since V0.2.69* `Field` and `FieldRow` give a control its label, hint and one-line message (`aria-invalid` and `aria-describedby` are set on the control); building-block styles live in `14-building-blocks.css`, and DESIGN.md lists each block. *Since V0.2.70* `Checkbox` (Radix Checkbox) is a 16 px box with a clickable label and an optional description. *Since V0.2.71* `Switch` (Radix Switch) is a 36 by 20 px on and off control with an optional label. *Since V0.2.72* `Button` is `type="button"` unless it is given a type, so only a form's one `type="submit"` button submits it. *Since V0.2.73* `Button` takes `busy` (a `Spinner` replaces its icon, `aria-busy` is set, the button is disabled). *Since V0.2.74* `IconButton` is the one icon-only button: a required `label`, 32 px (`sm`) or 36 px (`md`), `outline` or `plain`, with `pressed` and `busy`. *Since V0.2.75* `Tooltip` (Radix Tooltip) names or explains one control on hover and keyboard focus; `IconButton` shows its label in one. *Since V0.2.76* `Button` has a third variant, `danger` (solid `--color-danger`), for the decisive action of a destructive confirmation. *Since V0.2.77* `useConfirm()` asks a question in the app's own dialog (`ConfirmProvider` is mounted in `SharedWebApp`) and returns a promise of true or false. *Since V0.2.79* `LoadingState` is a `Spinner` and one muted `role="status"` line worded "Loading <thing>". *Since V0.2.80* `EmptyState` shows an icon, a title, one sentence and at most one action, centred in its panel. *Since V0.2.81* `Badge` is the one tag: neutral surface and text, with a status dot for a tone (never a tinted fill). *Since V0.2.82* `SegmentedControl` (Radix Toggle Group) is the one switch for a few options shown at once; arrow keys move between segments. *Since V0.2.83* `PanelHeading` is the one panel title: an icon, the title as an `h2` (or `h3`), a muted note and actions. *Since V0.2.84* `PageHeader` is the one page header (title as `h1` at 28 to 32 px, description, actions, optional back link). *Since V0.2.85* `Table` (`rm-table`) is the one data table: sideways-scrolling box, sticky header, row hover, right-aligned tabular numbers. *Since V0.2.86* `Combobox` (Radix Popover) is the searchable single choice for long lists; filtering matches every typed word against label and description. *Since V0.2.88* `SearchField` is the list filter: search icon, clear button and Escape to clear. *Since V0.2.89* `CopyButton` is the one copy action: a check and "Copied" for two seconds, a toast when the clipboard is refused. *Since V0.2.90* `rm-option-list` and `rm-option` are the one style of a list you pick a row from (palette, suggestions, folder picker, chats). *Since V0.2.91* `web/format.ts` is the one place for `formatDate`, `formatTime`, `formatRelativeTime`, `formatRecentTime`, `formatBytes`, `formatDuration` and `formatShare`, and `Time` shows a relative time with the exact one in a tooltip. *Since V0.2.102 to V0.2.118* every form of the web client is written with these pieces: a labelled `Field` (a dropdown or picker in a `.rm-field` fills it, `FieldRow` puts fields side by side), `Checkbox` and `Switch` for yes and no, `LoadingState` and `EmptyState` for the states of a list, `Badge` for a status or role, `Button busy` while a request runs and `variant="danger"` for a destructive confirmation; `web/system/SettingControl.tsx` is the one control of a server setting, with a range message for a number outside its limits. A page that has none of its own styles for a label, an input width or a status pill is the target: such rules were removed with each page. *Since V0.2.119* `Dialog` takes `size` (`sm` 400 px, `md` 520 px, `lg` 720 px; `md` when it has a body, `sm` when it only asks) and focuses its first writable field when it opens; a dialog with fields takes `onSubmit` (it wraps the body and footer in a form) and its decisive footer button says `type="submit"`; Cancel comes first in the footer. *Since V0.2.120* `useUnsavedChanges(isDirty, { keepsOn, subject })` (`lib/unsavedChanges.ts`) registers a navigation guard with `addNavigationGuard` in `web/router.ts` and a `beforeunload` warning while a form is dirty, and returns `canLeave()` for the form's own Cancel or close; `navigate()` asks every guard before a move the person made, never for a `replace` redirect, and the browser's back button is not guarded. *Since V0.2.121* `Textarea` submits its form on Ctrl+Enter (Cmd+Enter on macOS) unless its own `onKeyDown` handled the key, the note editor does the same through its `handleKeyDown`, and `submitHint()` words the muted line that says so (`lib/submitShortcut.ts`). *Since V0.2.122* a `Field` whose control the browser refuses on submit (`required`, `type="email"` or `"url"`, `minLength`, a range) sets `aria-invalid`, shows the one-line message of `fieldMessage()` (`lib/fieldMessage.ts`) in place of the browser's bubble, focuses the first refused control and clears when the value is valid; `invalid` and `message` still win for a rule only the page knows. *Since V0.2.123* a list that can pass 24 rows uses `usePagedList(items, resetKey)` (`lib/usePagedList.ts`) and the shared `Pagination` under it; the repository file list no longer has a 300-file cap. *Since V0.2.125* `Dialog` gives focus back to the control that opened it, and `watchFocusLoss()` (`lib/focusReturn.ts`, started in `SharedWebApp`) moves focus to the next item, else the previous one, else the list's heading when the focused control is removed; menus and dialogs are never remembered as the opener. *Since V0.2.128* [DESIGN.md](../DESIGN.md) describes this kit as built: the blue accent and the neutral greys, 36 px controls (40 px on touch screens), the layer scale, the three icon sizes, the buttons (`main`, `secondary`, `danger`, `IconButton`), every block above and the rules for marking a field, sending, unsaved changes, feedback and focus; `npm run styles:check` keeps the stylesheets to its tokens. |
| Business documents | Word, Excel (`.xlsx`, `.xlsm`, `.xls`), PowerPoint (`.pptx`, `.ppt`), PDF, OneNote (`.one`) and Outlook (`.eml`, `.msg`) are stored as `File` artifacts whose language is the format name. [documents.rs](../crates/ingestion/src/documents.rs) extracts searchable text for the indexer and builds previews (`DocumentPreview`: text, sheets, slides, email, pdf). A OneNote section is opened with the `onenote_parser` crate ([onenote.rs](../crates/ingestion/src/onenote.rs), V0.14.37), its pages and subpages written as headings; one that the crate cannot open gives its UTF-16 text runs, as before. Text files go through `decode_text` ([text.rs](../crates/domain/src/text.rs), V0.14.38), which recognises UTF-16 and the older encodings and answers none for a file that is not text. OOXML is read through the bounded ZIP reader (64 MiB per member); `.xls` uses `calamine`, PDFs `pdf-extract` (panics are caught), every reading in **a child process of its own** (*since V0.2.44*, [reader.rs](../crates/ingestion/src/reader.rs): the server starts itself with `--document-reader` and an empty environment, sends the file name and bytes on its standard input and reads one answer (JSON) from its standard output; `REPOMEMO_DOCUMENT_TIMEOUT_SECONDS` kills the child, `REPOMEMO_DOCUMENT_MEMORY_MB` stops it: the server binary installs `LimitedAllocator`, which counts allocations only when the child asks it to and exits with code 87 past the limit; a panic, abort or stack overflow ends the child alone; `killed_readings` is the metric `repomemo_document_readings_killed_total`). With `REPOMEMO_DOCUMENT_READER=thread` (and in unit tests) the reading runs on a thread as since V0.1.74 ([budget.rs](../crates/ingestion/src/budget.rs): an overrunning reading is abandoned and keeps running until it ends, and new ones are refused while four are), `.eml` `mail-parser`, `.msg` and legacy `.ppt` the `cfb` crate. **Scans** (*since V0.14.22*, [recognition.rs](../crates/ingestion/src/recognition.rs)): with `REPOMEMO_TESSERACT` set, the reader process takes the pictures out of the pages of a PDF that have no text (JPEG, fax and plain dots; JBIG2 is left out) and Tesseract gets each on its standard input, with an empty environment and two minutes a picture; its passages carry `representation: recognized_text` and a `confidence`. A vision model is asked only when that gave nothing. OneNote text is recovered heuristically from UTF-16 runs and is labelled approximate. Endpoints: `GET /v1/artifacts/{id}/document-preview`, `GET /v1/artifacts/{id}/file` (always an attachment, sandboxed), `POST /v1/artifacts/{id}/open-link` (60-second signed link with its own JWT issuer, so it cannot be used as a session, valid for one client) and the unauthenticated `GET /v1/shared-files/{token}/{filename}`. "Open in ..." uses the Office URL schemes (`ms-word:ofv|u|`, `ms-excel:`, `ms-powerpoint:`, `onenote:`) with that link; PDFs open in a browser tab and Outlook messages are saved for the system to open. Download is always offered. **Layout-accurate previews:** when LibreOffice is installed (found on `PATH`, in its usual install folder, or via `REPOMEMO_SOFFICE`), [conversion.rs](../apps/server/src/conversion.rs) converts Word, Excel and PowerPoint files to PDF once, caches it as `<data dir>/previews/<content hash>.pdf`, and the client shows it in the PDF viewer (`GET /v1/artifacts/{id}/rendered-preview/status` starts and reports the conversion, `GET .../rendered-preview` serves the PDF). Conversions run one at a time with a 120 s timeout (the process tree is killed), a fixed input file name, and a 100 MiB output cap; failures are remembered until the next restart. Uploads start the conversion immediately. Without LibreOffice the extracted-text, table and slide previews are used |
| Document readers limited (V0.11.124, audit SA-9) | every reading, in a child process or on a thread, first takes a place from one server-wide gate (`crates/ingestion/src/gate.rs`, `REPOMEMO_DOCUMENT_READERS`, processors and at least 2) and waits for it at most the reading time limit. A reading started under `with_reader_cancel` is ended, its child killed, when its request goes away. `document_preview` keeps its answer by content hash and extension in `previews/` of the data folder under `REPOMEMO_PREVIEW_CACHE_MB` (256, oldest first, failures never kept) and the route counts against the heavy quota. Indexing (and so a trash restore, which indexes again) chunks on a blocking thread. The gate is `crates/ingestion/src/gate.rs` and the cache `crates/api/src/preview_cache.rs`. |
| Notes and folders | Shared notes are stored as `Note` artifacts (`.note` file, Markdown body). The note box is a TipTap WYSIWYG editor ([RichNoteEditor.tsx](../apps/desktop/src/components/RichNoteEditor.tsx)) that emits Markdown. Evidence can be organized in nested **folders** (`folders` table and `artifacts.folder_id`, migration 0013), limited to 5 levels by `MAX_FOLDER_DEPTH`. `GET/POST /v1/workspaces/{ws}/folders`; notes (`folder_id` in the body) and uploads (`X-RepoMemo-Folder-Id` header) can be filed into a folder, and `GET .../artifacts` adds `folder_id` to each item. A duplicate upload never moves an artifact that is already filed. `PATCH .../folders/{id}` renames; `DELETE .../folders/{id}` deletes the folder with every subfolder and file in it (the client confirms first and shows the counts); `PUT /v1/artifacts/{id}/folder` moves a file (`folder_id: null` for the top level); files are deleted with `DELETE /v1/artifacts/{id}`. Folders themselves cannot be moved yet. Cards and rows have a "more actions" menu (Radix dropdown) and confirmations use a Radix dialog |
| Notifications | Errors and success messages are **toasts** (bottom-right, solid status-colored fill with white text, auto-dismissed after ~4.5 s, errors ~7 s), never inline banners. [toast.tsx](../apps/desktop/src/components/ui/toast.tsx) exposes `showToast(kind, message)` and a declarative `<Toast kind message />`; `ToastViewport` is mounted once in `main.tsx` *Since V0.2.92* the text of an error toast comes from `apiMessage(error, fallback)` in `web/format.ts`; no component keeps its own copy. *Since V0.2.93* a mutation runs through `useAsyncAction()` (`lib/useAsyncAction.ts`): `run(action, { success, failure })` keeps the busy flag and shows the success and error toasts; the profile page and the task board use it. *Since V0.2.94* a form that needs to know whether it changed holds its fields in `useFormState(initial)` (`lib/useFormState.ts`: `values`, `isDirty`, `set`, `patch`, `reset`; it starts over when `initial` changes); Profile › Personal details uses it. |
| Styling | [styles/](../apps/desktop/src/styles) (~2.7k LOC in 13 files of at most 820 lines, imported in cascade order by `styles/index.ts`; `npm run styles:check` enforces the limit and the order, and since V0.2.127 refuses a new bare `input`, `select`, `textarea` or `button` selector outside the base reset, a hex, rgb or hsl colour outside a `:root` or `[data-theme]` token block, a `z-index` that is not a `var(--layer-*)` token, and a pixel `height` or `min-height` on a button, input, select or dropdown trigger; the 89 older cases are listed in `scripts/styles-baseline.json`, which can only shrink (`npm run styles:check -- --update-baseline` rewrites it after a cleanup)). The files are successive design passes that override one another, so they are split where the passes and their sections already were. Design rules are in [DESIGN.md](../DESIGN.md). `docs/design/` also holds design rules, but it is gitignored and exists only locally |
| Colour tokens | *Since V0.2.61.* The tokens that win are the **last** `:root` and `:root[data-theme="dark"]` blocks in the cascade, which are in [05-controls-dialogs-and-assistant.css](../apps/desktop/src/styles/05-controls-dialogs-and-assistant.css) (`npm run a11y:check` reads them the same way); since V0.2.63 the overridden declarations in 01, 09 and 10 are deleted (a token is defined once per theme, plus the few that only 01 or 12 define: layers, controls, file-type and `--viz-*` colours, charts). Outside a `:root` block no stylesheet has a hex or `rgb()` colour: a page rule reads a token, or `color-mix` of one with `black` or `white` for scrims and shadows. Neutrals (`bg`, `canvas`, `surface*`, `code-surface`, `text*`, `border*`) have saturation 0 in both themes; the accent is blue (`hsl(233 84% 44%)`, `hsl(230 82% 62%)` in the dark theme) |
| Controls | *Since V0.2.60.* `--control-height` 36 px, `--control-height-touch` 40 px, `--control-radius` 8 px, `--control-border` 2 px and `--control-padding-x` 12 px are tokens in [01-tokens-and-shared-web.css](../apps/desktop/src/styles/01-tokens-and-shared-web.css). `.rm-input`, `.rm-textarea`, `.rm-dropdown-trigger`, `.rm-dropdown-item` and `.rm-button` read them; [13-narrow-screens.css](../apps/desktop/src/styles/13-narrow-screens.css) switches the heights to the touch token. A page that needs another size is a bug to fix, not a new number: since V0.2.66 the sign-in, setup, member, memory, note and search forms keep only layout rules for their fields. Since V0.2.67 `input[type="checkbox"]`, `[type="radio"]` and `[type="file"]` have one base rule in 01 (16 px, `accent-color`, no stretch) |
| Layers | *Since V0.2.57.* Every `z-index` is a `--layer-*` token defined once in `:root` of [01-tokens-and-shared-web.css](../apps/desktop/src/styles/01-tokens-and-shared-web.css): `raised` 1, `sticky` 10, `float` 20, `sheet` 800 and `sheet-panel` 801 (the assistant on narrow screens), `overlay` 900, `dialog` 901, `popover` 950 (dropdown lists, action menus, mention lists, the map tooltip) and `toast` 1000 (also the skip link). A popover is above a dialog so it can open inside one; a new layer is a new token, not a number |
| Rendering of AI output | `answer_markdown`, `summary_markdown`, memory card bodies, notes and repository summaries are rendered by `SafeMarkdown` ([SafeMarkdown.tsx](../apps/desktop/src/components/SafeMarkdown.tsx): `react-markdown` + `remark-gfm`, no raw HTML) in `.shared-markdown`. Images are never fetched: they show as a note with their text and address. External links show their host and open with `noopener noreferrer` (review M5, L9). *Since V0.2.147 (E10)* `externalHost` reads an address the way the browser reads it from the page (`new URL(address, location.href)`) and counts anything that leaves this origin as external, so `//host/path` and `\\host\path` show their host and open in a new tab, while `/v1/…`, `#section` and `mailto:` do not. *Open in Office* is not offered for macro-enabled formats (`canOpenInApp` and `hasMacros` in `lib/documents.ts`: `xlsm`, `xlsb`, `xltm`, `xlam`, `docm`, `dotm`, `pptm`, `potm`, `ppsm`, `sldm`, `ppam`); they are read and downloaded as before (E16). Citations (`EvidenceUsed`) open their artifact and are numbered for Ask answers. **Save as memory** posts the answer and the chosen citations to `POST …/memory-cards`. The memory form sends several artifact citations. Multi-file and folder upload run three `…/artifacts/upload` calls at a time, after creating the folder chain from `webkitRelativePath` (`createSharedFolder`), and skip hidden, dependency and build folders. |
| Fan-out | The dashboard makes **one `GET /v1/dashboard` call** (since V0.1.74) |

---

## 10. Testing

Counts of `#[test]` and `#[tokio::test]` functions on 2026-10-16 (367 in total), and of `it(` and `test(` calls in the web client's tests (121 in 23 files).

| Where | Count | What |
|---|---|---|
| `apps/server` | 214 | the template file download (the adjustments folded in, nothing of the workspace, the headers, a taken id `409`, a bad id or name `400`, a stranger and no sign-in refused), the operator's folder of templates (a valid file offered and tagged custom, a file named like a built-in refused, an unknown section named with its place, System › Overview, a workspace made from a custom template), the review queue's order (mixed oldest first, a template's groups, a kind not named, the kinds a template can name), a template previewed and its adjustments saved and reset, the four first templates offered and each creating its folders, creating a workspace from a template, the template routes (who reads, who changes, the feed), End-to-end through the router with `tower::oneshot`: auth and session versions, roles and inheritance, evidence and indexing, jobs, repositories (with a fake Ollama), health actions, System area, console, setup, environments, invitations, reset links and token limits |
| `crates/api` | 106 | a workspace's setup exported as a template file that passes the checks, carries the adjustments and nothing of the workspace and loads back the same, an id the server has and a bad id or name refused, the rules a template offers the link form doing what they say when a sync applies them (run through the matcher that decides which files a repository indexes), a template's phrase routing what the rules do not recognise and never taking a message from a rule, the Ask prompt unchanged without a focus (pinned to V0.2.162's text) and a focus only added after it, the links a template can put first are the map's edge kinds, stale evidence (flagged at 91 days and not at 89 for a limit of 90, verified within the limit, repositories left out, the oldest 200 only), the checks a template can choose are the health detectors, a health plan (what the template names in its order, an unknown name skipped, the key that tells plans apart), a workspace ranking by its template's factor, adjustments checked, saved, laid over, kept, cleared and dropped with the choice, a template looked at before it is chosen, the jobs a template can order are the assistant's capabilities, the kinds of evidence a template can name are the artifact types, the starter taken from the catalogue, choosing a template (an unknown id refused, one write, adjustments kept, the reset) and a fallback's view, the effective template (General by default, a reason when the choice cannot be used, the answer kept until the choice changes), sync engine (`syncs_follow_commits_and_keep_artifact_identity`), repository overview, root policy and stack detection, assistant routing, health mention matching, knowledge-map links, summaries, memory export |
| `crates/storage` | 47 | when a file was last marked verified, the times files were last changed, for the files asked about only, a workspace made from a template (its folders, its choice, nothing left behind when a folder cannot be made), a workspace's template reference (saved, read, cleared, malformed ones ignored, kept by an import), FTS, re-indexing and locking, memory cards, encrypted keys and secrets, sessions, blob collection, job pruning, environments, setup, invitations, reset links and tokens |
| `crates/ingestion` | 21 | detection, Word and business document extraction, repository file rules, a pattern of many stars giving up instead of stalling a sync |
| `crates/indexer` | 28 | chunking and symbol extraction per language |
| `crates/ai` | 12 | settings validation, outbound URL checks |
| `apps/console` | 14 | parsing and rendering, `templates validate` (only its own line taken, a valid file added as a custom template, the server's messages for a misspelled section, another name, a built-in id, an unknown key and broken JSON, a file the server leaves alone, a file that cannot be read) |
| `crates/retrieval` | 21 | a folder pattern of many `**` that cannot stall a search (the work is the pattern's folders times the path's), the preference for recent evidence (the half-life, a month-old runbook against a year-old one, the rule off), boosts by kind, document kind and folder, the cap of 1.5 with sixteen rules, rules that stack, the kind of document, the folder patterns (`pattern.rs`), FTS query sanitising, rank fusion, General ranking exactly as V0.2.162 did, another verified factor changing order and scores, what a profile changes |
| `crates/git` | 15 | tree parsing, reading a real repository |
| `crates/mail` | 15 | header and address rules, SMTP conversation with a test server, TLS policy |
| `crates/templates` | 89 | a message that quotes a file carrying no control character and not long, the names of files left out cleaned, one file read the way the folder's files are (a folder, a missing file, a size and a text that are not allowed named), files added to the built-in templates (custom, sorted among them, an id never taken from a built-in or `general`, a file named after its id), a folder read in name order with limits (64 files, 64 KiB, a link not followed, a bad folder or encoding a problem and never an error), the example a template author copies (valid, every block, not registered, and not compiling when a block is added without it), the dashboard headline (one of the four cards one count can answer, none by default, the four templates'), the link form's offered rules (none without a block, folder patterns listed once and at most sixteen in each list, never a regular expression, the four templates'), the assistant's phrases and focus (none without them, a phrase is a few words for a job the assistant has, a focus is one short line, the four templates'), the map's emphasis (nothing without a block, known file types and links once each, the four templates'), the review queue's groups (mixed without a block, named kinds first and the rest after, unknown, repeated or none refused, the four templates'), the stale-evidence check (its days required, bounded and meaningless without it, which templates run it), the health checks (every one in the usual order without a block, a chosen list, unknown, repeated or none refused, the four templates' checks), the preference for recent evidence (off without the block, half-life and factor in bounds, only Operations), the boosts (one selector each, known kinds, factors in bounds, sixteen at most, patterns that are never regular expressions, the four templates' boosts), the ranking factor (the usual 1.1 without a block, 0.8 to 1.3 allowed, the four templates' factors), the adjustments (laid over a template, replacing only their own key, refused when invalid, dropped one by one when stale), the assistant (usual buttons and no suggestion without a block, an unknown or repeated job and bad suggestions refused, the four templates' choices), the Retrieval chips, the ledger's defaults (the grid and no preference without a block, a chosen view and file types, unknown ones and repeats refused, the list equal to the web client's, the four templates' choices), the Overview's cards (the usual nine, a chosen list, unknown, repeated, none or over eight refused, the list equal to the web client's, the four templates' cards), the names (a section or kind renamed, unknown ids and bad names refused, the four templates' names), the landing section (Overview by default, a named one, an unknown or administrators-only one refused, where each of the four lands), the section arrangement (the usual twelve without a block, the order leading, a section named nowhere following, unknown and repeated sections refused, the list equal to the web client's, the four templates' tabs), the four first templates (their names, ids and folders, all valid), the starter folders (their bounds, names and repeats), resolving a workspace's choice (no choice, a choice, a missing template, a choice from a newer server), the catalogue (every file of the folder registered, a file added appears, order by name, unusable files named, `general` never replaced) and every limit and refusal of the identity block, unknown keys with their line, the format number, file size and depth, `general` valid and round-tripping, the icon list equal to the web client's |
| `crates/domain` | 4 | archive checks and sizes, and the sizes an import takes from the stored files |
| `apps/desktop/src-tauri` | 8 | server addresses, which pages the window may show, the exports folder |
| Web client | 386 | Settings › Template downloading the setup as a template file (the id and name typed, where it goes, why when refused, nothing without an id and a name), System › Overview › Templates (every template with its source and the Custom tag, each file left out with the place and the reason, no folder set), the *Custom* tag in the picker, the map's coverage rows and links in the template's order (rows kept as they were, unknown kinds ignored, preferred links first in the table and on top in the graph), Settings › Template (the preview, choosing with a confirmation, adjusting, resetting, the error as a toast, a fallback explained), the assistant (buttons in the template's order, suggestions that fill the box and send nothing, none without a template), the palette's assistant order, the Retrieval chips, the ledger's default view and the order of its file types (the grid without a template, a list when asked, preferred types first, unknown ones ignored), the pulse cards (the usual nine, the template's list and order, unknown and repeated ids, every card drawn from loaded figures, a dash before they arrive), the names a template gives (kinds of evidence, page title, palette, tabs), the landing section, a workspace opening by its address alone (the redirect, waiting for the template, falling back to Overview), the command palette's section order, the tab arrangement (the usual order, the template's order, the administrators' sections, the open section under More shown, unknown and repeated sections) and the tabs themselves, the template picker (nothing while only General is offered, one card each, the choice reported, busy) and the template hooks (one catalogue request for every reader, a workspace's template under its own key), Vitest and Testing Library in `apps/desktop/src/test`: link pages, the router, the query cache, live events, sections, the palette, the review queue, versions, export and import, accessibility, narrow screens, and the desktop app's server connection and session. `npm run typecheck`, `a11y:check`, `styles:check`, `types:check`, `docs:check` and `templates:check` are the other gates |
| `scripts/check-templates.mjs` | 9 | what a file makes a message quote written out so it cannot put a line or a terminal escape in the output, the template checker run on the repository and on files written for the test (a misspelled section, a factor of 1.6, an unknown key at the key, a pattern like a regular expression, a headline it cannot count, a repeated entry, broken JSON, a file not named after its id), with Node's runner: `npm run templates:test` |

The counts above are the test attributes (`#[test]`, `#[tokio::test]`) and `it(` calls in the source at V0.2.193, counted by reading it; tests are written in sessions that do not run them, and the maintainer runs them. Run the Rust tests with `cargo test`. See [DEVELOPMENT_COMMANDS.md](../docs/DEVELOPMENT_COMMANDS.md). **CI** ([ci.yml](../.github/workflows/ci.yml), since V0.1.66) runs them on Linux on every push to `main` and every pull request, and on Windows and PostgreSQL in the extended checks ([extended.yml](../.github/workflows/extended.yml): each night that `main` changed, a tag, or by hand; V0.15.44, [what runs when](../docs/DEVELOPMENT_COMMANDS.md#what-ci-checks-and-when)), with the version check, the web type check and dependency audits (`cargo deny`, policy in [deny.toml](../deny.toml); `npm audit`). rustfmt and clippy are reported but not blocking until V0.1.71.

---

## 11. Risks and technical debt (ranked)

Security findings are tracked in the [security review of 2026-10-10](security/2026-10-10-security-review.md) (first review, second pass and third pass; at V0.1.76 every finding is fixed, mitigated or accepted in writing) and are not repeated here, except where a risk below overlaps. IDs in the last column refer to the [roadmap](ROADMAP.md), including the proposed [Road to V0.3.0](ROADMAP.md#-road-to-v030).

| # | Area | Issue | Suggested direction |
|---|---|---|---|
| 1 | Security | ✅ *Closed at V0.1.76:* every finding of the three passes is fixed, mitigated or accepted. R2-4 (a reading cannot be killed) was closed by V0.2.44 and R2-5 (backups are not encrypted) by V0.2.42. New surfaces in the 0.2.x line (mail, webhooks, remote clones, connectors) get their rules with them (S6) and a fourth pass (R8) | P10 (V0.2.44), O6 (V0.2.42); S6 (V0.2.19, V0.2.22); R8 (V0.2.52) |
| 2 | Process | ✅ *Mostly done (V0.1.66, V0.1.70):* CI runs Rust and web tests, type check, generated-types check, version check and audits. Residual: rustfmt and clippy are advisory | C8 follow-up (V0.1.71) |
| 3 | Frontend maintainability | ✅ *Foundation done (V0.1.70):* modules under `src/web/`, a typed router, a query cache for the workspace page, generated types and 27 tests; the workspace page split into seven sections in V0.2.2 and every page on the query cache in V0.2.3 and rendering tests of the invitation and reset pages in V0.2.4 (51 tests). and the stylesheets split into 12 files under 1,000 lines in V0.2.5. Residual: none since V0.3.5, which deleted the 2,750-line `App.tsx` | —; track K (V0.2.57–V0.2.129, [plan](plans/2026-10-17-frontend-polish.md)) unifies fields, dropdowns, layers and building blocks |
| 4 | Backend maintainability | ✅ *Done (V0.1.71):* no server or storage module over 1,500 lines, rustfmt and clippy blocking in CI, DTO types generated (V0.1.70) | — |
| 5 | Correctness | ✅ *Fixed (V0.1.71):* typed errors; internal errors are generic 500s | — |
| 6 | Performance / scale | ✅ *Done (V0.1.74):* in-memory vector index, SQL figures and file query, one dashboard call, map and health cached; *measured in a release build in V0.1.76*; *V0.2.8:* map and health recompute only the files a change touched | — |
| 7 | Release hygiene | ✅ *Version fixed (V0.1.66):* one version source and a changelog. *V0.2.134:* Vite 8, `@vitejs/plugin-react` 6 and Vitest 4, with no advisory left in `npm audit`. *V0.2.131:* one `quick-xml` (0.42) in the lock, shared by ingestion, `calamine` and Tauri; the second `reqwest` comes from Tauri | C10 |
| 8 | Scalability | In-process queues (indexing and embedding concurrency are settings since V0.1.71; 2 and 1 by default), per-process rate-limit counters, a single writer connection (read pool since V0.1.71) | Scale-out (V0.4.0 and beyond) |
| 9 | Security | ✅ *Mitigated:* provider API keys are encrypted at rest and never follow a changed endpoint. Residual: without `REPOMEMO_SECRET_KEY` the key file sits next to the database (owner-only since V0.1.74) | Set `REPOMEMO_SECRET_KEY` from a secret store in production |
| 10 | Auth | ✅ *Mitigated:* rotating refresh tokens, session versions, sign-in throttling and lockout. Since V0.1.68 the refresh token is an `HttpOnly` cookie and the built SPA ships a CSP (review M2). Residual: the host must send the header and keep the app and API on one site | Operations guide (V0.1.75) |
| 11 | Cost / abuse | ✅ *Mitigated* for interactive AI (policy and hourly quota). Background image descriptions and embeddings have a per-workspace daily allowance since V0.1.74 (review M12) | — |
| 12 | Data integrity | `ON DELETE RESTRICT` on creator FKs blocks future user deletion | ✅ *Closed (V0.2.16–V0.2.17):* accounts are deactivated and anonymized, never deleted; the row stays as *Former member* |
| 13 | Product drift | The desktop app lagged far behind the web client and duplicated UI code | ✅ Desktop as a server client (F20, decision 13, V0.2.49–V0.2.51); the standalone app was deleted in V0.3.5 and its Tauri commands in V0.3.6 |
| 14 | Dependencies and hardening | The [fifth review](security/2026-10-21-security-review.md) found TLS advisories, open findings of the 2026-10-14 review and backend work the server could skip | 🔄 *Tracks L and M (V0.2.130–V0.2.162):* the TLS crates are updated (V0.2.130); the rest follow release by release, each named in the review's table |

---

### Containers (since V0.2.45)

- **`Dockerfile`** has five stages (*since V0.2.148* a `converter`: LibreOffice, `socat` and two small scripts, `docker/soffice-listener.sh` and `docker/soffice-run.sh`, which accept only LibreOffice's own flags and paths in the previews volume) and the server stage also carries `socat` and `docker/soffice-wrapper.sh`; the four first ones are: `web` (Node 22, `npm ci` and `npm run build` with `VITE_REPOMEMO_API_URL=""`, so the page calls the API on its own host), `build` (Rust, `cargo build --release --locked -p repomemo-server`, build caches kept), `server` (Debian 13 slim with `git` 2.47.3, `curl` and CA certificates; optional LibreOffice with `WITH_LIBREOFFICE=true`; user `repomemo` uid 10001; `WORKDIR /var/lib/repomemo` as a `VOLUME`; `ENTRYPOINT repomemo-server`; `HEALTHCHECK` on `/health/ready`) and `proxy` (`caddy:2-alpine` with the built web app in `/srv/web`, [docker/Caddyfile.web](../docker/Caddyfile.web) (the proxy became the web and edge images in V0.4.18, [docker/Caddyfile.edge](../docker/Caddyfile.edge)) and `/etc/caddy/csp.caddy`, generated from `content-security-policy.txt` that the Vite plugin writes). The server must stay at its path because document readings start it again (`--document-reader`). Every base image is pinned by digest and CI's actions by commit (*since V0.2.135*); [.github/dependabot.yml](../.github/dependabot.yml) proposes the updates.
- **`docker-compose.yml`**: *since V0.2.148* the server has `read_only: true`, a `tmpfs` for `/tmp`, `cap_drop: [ALL]` and `no-new-privileges`, and a `converter` service behind the profile `previews` has no network (`network_mode: none`), the same lock-down and only the volumes `repomemo-previews` and `soffice-socket`; the server reaches it with `REPOMEMO_SOFFICE=soffice`, `REPOMEMO_SOFFICE_WRAPPER=/usr/local/bin/repomemo-soffice-wrapper` and `REPOMEMO_PREVIEW_ROOT=/var/lib/repomemo-previews`. Services: `server` (fixed address 172.29.0.3, no published port, secrets required with `${VAR:?}`) and `proxy` (172.29.0.2, ports 80, 443 and 443/udp, starts when the server is healthy) on a private network; volumes `repomemo-data`, `caddy-data`, `caddy-config`. The server trusts only the proxy's address (`REPOMEMO_TRUSTED_PROXIES`).
- **Caddyfile**: `{$REPOMEMO_HOST:localhost}`, `/v1/*` and `/health*` to `server:3020` with `flush_interval -1`, everything else the web app with `try_files` to `index.html` and the policy header; HSTS, `nosniff`, `no-referrer`.
- **`scripts/check-templates.mjs`** (`npm run templates:check`, a CI step in *Versions agree*, *since V0.2.188*) reads the template files of `crates/templates/definitions/` (and `_example.json`) and refuses what the server's validator refuses, naming the file, the line and the column: an unknown key (at the key), a word outside its closed list, a number out of its bounds, a text that is empty, too long, padded or has a control character, an entry listed twice, a list that is too long, a pattern that is not a folder pattern. The lists and bounds are read from the Rust source of `crates/templates`, so the crate is the only place they are written. It also refuses a file not named after its id, an id used twice, a file that replaces `general`, a changed file whose `meta.version` is not higher than at the base (the last commit, or `--base <ref>`; CI passes the pull request's base or the push's previous commit, with the whole history checked out) and a raised version for a file that did not change, and a template id written as a string in code outside `definitions/`, the tests (files named `tests.rs` or `*.test.*`, folders `test` and `tests`, and what follows `#[cfg(test)]` in a Rust file) and the documents. `scripts/check-templates.test.mjs` (`npm run templates:test`) holds its tests. The guide for authors is [docs/TEMPLATES.md](../docs/TEMPLATES.md).
- **`scripts/check-container.mjs`** (`npm run container:check`, a CI step in *Versions agree*) reads the files and checks (*since V0.2.148* that the server and the converter are locked down as above, that the converter has no network, no data volume and no published port and shares the two volumes with the server, and that its scripts exist and are copied): the compose targets exist, the compose variables are ones `apps/server/src` reads, required ones are in `.env.example`, the proxy targets the port the server listens on and the server trusts the proxy's address, the data is in a named volume, the image runs unprivileged and holds no secret, the policy file is handed to the proxy, `.dockerignore` leaves out `.git`, `.env`, `target` and `workspace-data`. `vite.config.ts` treats an empty `VITE_REPOMEMO_API_URL` as "this host" (`??`, not `||`). Since V0.2.136 it asserts that the git of the server image's Debian release is one `is_patched_git` accepts. Since V0.2.135 it also refuses a `FROM` without a digest, a workflow action not pinned to a commit and a Dependabot file that leaves out `cargo`, `npm`, `github-actions` or `docker`.

---

## 12. Existing documentation status

The table records whether each existing document still matches the code. The mindmap is intended to become the entry point, with these documents as deep references.

| Document | Status vs code |
|---|---|
| [README.md](../README.md) | ✅ Rewritten as the GitHub landing page. It points to `mindmap/` |
| [PRODUCT.md](../PRODUCT.md) | Kept because the **impeccable** design skill reads it (`.agents/skills/impeccable`). Its product content now lives in the [functional mindmap](FUNCTIONAL_MINDMAP.md#who-its-for-and-what-it-stands-for). ⚠️ Its "Operating Context" and constraints still describe a desktop-only product |
| [mindmap/ROADMAP.md](ROADMAP.md) | ✅ Updated to V0.1.65 on 2026-10-13, with the release plan to V0.2.0 |
| [mindmap/security/2026-10-24-0.3-security-review.md](security/2026-10-24-0.3-security-review.md) | ✅ The seventh pass, on what 0.3.x added: 0 high, 1 medium, 6 low and 5 info findings, every medium and low finding fixed at V0.3.26 |
| [mindmap/security/2026-10-10-security-review.md](security/2026-10-10-security-review.md) | ✅ Status table current at V0.1.65 (S1 and the second pass fixed; the rest scheduled before V0.2.0) |
| [mindmap/analysis/2026-10-13-enhancement-analysis.md](analysis/2026-10-13-enhancement-analysis.md) | ✅ New: product, security, performance, code-health and operations backlog behind the roadmap |
| [docs/DEVELOPMENT_COMMANDS.md](../docs/DEVELOPMENT_COMMANDS.md) | ✅ Every `REPOMEMO_*` variable in the code is listed (checked 2026-10-13) |
| [docs/IMPLEMENTATION_TRACKER.md](../docs/IMPLEMENTATION_TRACKER.md) | Phases 1A–1H are accurate. Shared mode and everything after it are tracked in the roadmap instead; retire or redirect it |
| [docs/architecture/RepoMemo_ARCHITECTURE.md](../docs/architecture/RepoMemo_ARCHITECTURE.md) | Original target-architecture brief. Useful for intent, not current state |
| [docs/architecture/SHARED_MODE_IMPLEMENTATION_PLAN.md](../docs/architecture/SHARED_MODE_IMPLEMENTATION_PLAN.md), [TEAM_COLLABORATION_AND_BACKEND_PLAN.md](../docs/architecture/TEAM_COLLABORATION_AND_BACKEND_PLAN.md) | Plans. Partially realised: SQLite, not PostgreSQL, and a stub worker |
| [docs/decisions/](../docs/decisions) | ✅ The ADRs are still valid |
| [docs/phases/](../docs/phases) | Historical specs for the desktop phases |
| [DESIGN.md](../DESIGN.md), `docs/design/` (gitignored) | UI rules. Still the reference for styling |

---

## Branch documents (planned)

This file is the root of the technical mindmap. Each branch can grow into its own page under `mindmap/technical/`:

| Branch | Planned page |
|---|---|
| Clean-machine install: the run before the tag, with the smoke test, the pre-tag checklist and the result | ✅ [technical/clean-install.md](technical/clean-install.md) (V0.2.56; the result table waits for the maintainer's run) |
| Performance: targets, the four scale runs and their results | ✅ [technical/performance.md](technical/performance.md) (V0.2.54; the results table waits for the maintainer's run) |
| Workspace templates: the format, the closed vocabularies, resolution, the rules and how to add a template | ✅ [technical/workspace-templates.md](technical/workspace-templates.md) (V0.2.163; each block is built by the release its table names) |
| API reference, with request/response schemas | ✅ [technical/api-reference.md](technical/api-reference.md) (generated; schemas are the type names) |
| Auth and authorization model | ✅ [technical/auth-and-authorization.md](technical/auth-and-authorization.md) |
| Ingestion and indexing pipeline | `technical/indexing-pipeline.md` |
| Retrieval and Ask internals | `technical/retrieval-and-ask.md` |
| AI provider layer | `technical/ai-providers.md` |
| Data model and migrations | `technical/data-model.md` |
| Events, jobs and the worker | `technical/jobs-and-events.md` |
| Web client architecture | `technical/web-client.md` |
| Operations: config, deploy, backup | ✅ [technical/operations.md](technical/operations.md) |
| Risks and tech-debt register | `technical/tech-debt.md` (for now: §11 and the [enhancement analysis](analysis/2026-10-13-enhancement-analysis.md)) |
| Security review | ✅ [security/2026-10-10-security-review.md](security/2026-10-10-security-review.md) |
| Repository sources (git) | ✅ [technical/repository-sources.md](technical/repository-sources.md) |
| Connectors (issues, pull requests) | ✅ [technical/connectors.md](technical/connectors.md) |
| Admin console (System › Console) | 🔄 [technical/admin-console.md](technical/admin-console.md) |

### V0.4.70 release gate

`release.yml` calls `ci.yml` and `extended.yml` (V0.15.44) itself and drafts nothing until everything passes on the tag's commit (V0.15.34; the separate release tests are gone, and until V0.15.31 each of the five distribution workflows ran them again). `release-images.yml` pushes the images of a published release only when that Release run succeeded. Build jobs report the commit and artifact identity or absence. `scripts/check-container.mjs` checks this wiring locally. The local gate also corrected provider endpoint matching, invalid PDF preview handling, and upload quota accounting for refused files.

### V0.4.71 local container run

The [container validation record](technical/release-validation-0.4.71.md) identifies the local archive and image IDs and records C1–C9 individually. A pinned environment now prints its generated setup code so the documented first-run path can complete; the smoke script reads the current workspace response. Local startup, setup, search, backup and second-stack restore passed. Registry verification, released upgrade and the release page await published artifacts; optional profiles and direct install remain untested.

### V0.4.72 desktop validation

The [desktop validation record](technical/release-validation-0.4.72.md) distinguishes an unsigned Windows build and tested handout from an installed app. It identifies the local executable and NSIS installer by SHA-256 and records D1–D10. The Rust desktop suite and packaging checks passed; live desktop behavior, signed updates and the Linux/macOS paths remain open.

### V0.4.73 release evidence

The [evidence matrix](technical/release-evidence-0.4.73.md) links local test results, the configured image scan, C and D installation records, open operator controls and sign-off. Every distribution path has separate built, tested and released states. `container:check` now accepts completed six-column clean-install rows while continuing to require a row for every step.

### V0.4.74 evidence provenance

`StorageEngine::get_artifact` reads the artifact's stored `index_version` and the source metadata's `last_synced_at` alongside its existing summary. `ArtifactDetail` exposes both fields without a migration. The evidence detail page groups source identity, import or sync time, content update time, successful index time and version, and lifecycle state. A missing `indexed_at` is shown as no current index even when the stored version number is nonzero.

### V0.4.75 bulk review

The Evidence selection toolbar previews the chosen item names and paths before calling the existing `POST /v1/workspaces/{workspace_id}/artifacts/bulk` lifecycle action. The response is rendered per item, and failed IDs remain selected. The server checks workspace write access and each artifact's workspace before writing a lifecycle event; a refused item does not stop eligible items. A server regression covers history and cross-workspace refusal.

### V0.4.76 failed-index retry

`RetryIndexButton` calls the existing permission-checked `POST /v1/artifacts/{id}/index` queue endpoint for one artifact, then follows that job to a terminal status. Evidence detail reads the workspace's index-failure map and shows the recorded reason; Health offers retry beside each `index_failed` file. Both show the job ID, status and any refusal or terminal error, then refresh their source data.

### V0.4.77 search provenance and URL filters

`SearchResult.match_kind` is set by keyword or vector retrieval and changed to `keyword_and_semantic` when rank fusion sees the same passage in both lists. The workspace search endpoint keeps its array body and exposes `x-repomemo-semantic-search` so the web client can name a keyword-only fallback. Retrieval filters and the query are serialized into URL parameters; opening a query URL restores the fields and runs the search. Symbol results are labelled separately.

### V0.4.78 saved-search visibility

Migration 0044 adds `workspace_saved_searches.shared`, defaulting to true for existing rows. New searches are inserted private. The workspace list query returns shared rows plus the caller's own private rows; only a workspace owner may change sharing. Opening a search calls the current search endpoint, which rechecks access and filters instead of reading cached results. Archive export/import carries `shared`; older archives default to the former shared behavior.

### V0.4.79 portable citation exports

The memory evidence storage query joins source identity, chunk heading and artifact lifecycle status, then the core Markdown export includes these with the artifact ID and line range. Ask export resolves each current artifact and lifecycle through permission-checked shared endpoints before saving; a failed resolution prints MISSING SOURCE with the original citation IDs.

### V0.4.80 cursor paging

The artifact list, filtered artifact query, workspace jobs and System jobs accept an optional last-ID cursor and a bounded limit. SQL uses a deterministic timestamp/path/ID or timestamp/ID ordering; filtered queries retain their predicates and return X-Next-Cursor plus X-Total-Count where applicable. The Evidence and System jobs views request one server page at a time and keep cursor history for previous pages. Offset requests remain compatible.

### V0.4.81 search budget and cancellation

`search_workspace` wraps embedding and hybrid retrieval in a five-second Tokio timeout; `search_all_workspaces` uses ten seconds. Dropping a timed-out future cancels awaited async work; any already-running blocking vector calculation may finish before stopping. The API returns `X-RepoMemo-Query-State: timed_out` with an empty result and, for cross-workspace search, increments `not_searched` rather than claiming completeness. Ordinary results use `complete`. Search requests reject more than 512 characters; retrieval already caps FTS terms at 12 and result lists at 100. The web client forwards an `AbortSignal` and aborts superseded requests.

### V0.4.82 fair queue scheduling

`FairIndexQueue` stores one FIFO per workspace and pops in round-robin order under the existing worker concurrency limit. Automatic retries rejoin their workspace queue after the delay. The embedding worker limits a pass to two 32-chunk provider batches, marks that pass yielded, and queues the workspace behind other waiting workspaces. System background metrics read queue timestamps and retry counters; the counters describe the current process, not historical jobs.
### V0.4.83 isolated restore proof

`npm run backup:drill` runs the focused backup integration test. It generates two accounts and evidence blobs, copies a backup through `backup_copy::copy_backup`, verifies the SHA-256 list, then restores the verified copy as a separate environment. The test opens that database, runs `StorageEngine::check_integrity`, reads users and original blob content, checks the live fixture, and removes only its temporary folders. The restore implementation checks `SHA256SUMS` when present and always runs SQLite integrity checking before success. The operational scope is described in [operations §6](technical/operations.md#automated-restore-drill-v0483).
## V0.4.84 — Authorization regression coverage

- The workspace read guard records `workspace_read_denied` with actor and workspace when membership is missing.
- Request and SSE regressions cover role removal, `logout-all` session version change, and personal token revocation, including reconnect attempts.

## V0.4.85 — Desktop relay TLS regression

- A local TLS server with a test-only localhost certificate exercises `trust::start` through the loopback relay.
- The test streams a multi-chunk upload and SSE response, checks the relay secret, and verifies the upstream redirect remains a response rather than a second request.

## V0.4.86 — Navigation hierarchy

- `OrganizationRail` uses a labelled native select for switching workspace context.
- `arrangeSections` puts overview, retrieval, evidence and review in the default primary row, while preserving template-defined arrangements and promoting the current section.
- `WorkspaceTopbar` renders the workspace and section location ahead of tabs.

## V0.4.87 — Search result status

- Search responses include lifecycle status; missing lifecycle rows map to active, matching search filtering.
- `SearchHitCard` is shared by workspace retrieval and cross-workspace search and renders citation location and match provenance.
- Search loading retains controls and count while prior results remain visible.

## V0.4.88 — Dense view layout

- Shared dense-table styles set fixed column widths and wrap identifiers without requiring horizontal scroll at desktop widths.
- The evidence list lays out selection separately from the file row, wraps title and path, and keeps actions visible.
- Client-side user and task sorting operates before pagination; server-paged evidence and jobs retain newest-first order.

## V0.4.89 — Feedback states

- `FeedbackNotice` was removed in V0.11.374: a page loads with a skeleton, a failed load is an `EmptyState` with *Try again*, and a failed refresh over data already shown is an error toast.
- Workspace and section query errors stay inline while mutation errors continue through the shared toast viewport.
- Jobs can suppress duplicate data-error toasts when it presents an inline retry; empty states receive task-specific actions.

## V0.4.90 — Accessibility audit

- `AssistantDock` uses modal dialog semantics in narrow mode and traps Tab within the sheet while preserving Escape and focus return.
- `ReviewQueuePanel` loads with a skeleton; a failed load is an `EmptyState` with *Try again* and an error toast, a failed refresh a toast alone.
- Reduced motion uses one global rule for immediate animation and transition changes. Focused tests cover assistant keyboard behavior in both themes; `a11y:check` verifies contrast and named controls.
- Manual browser and screen reader validation is pending: the app browser timed out opening the local Vite preview.

## V0.4.91 — Responsive layout

- `13-narrow-screens.css` adds a 420px breakpoint for a wrapping header, flexible search result headings, feedback notices and dialog footers.
- The tablet rule explicitly restores visible overflow to `shared-home-content` so stacked content can scroll despite the wide-screen clipping rule.
- `narrowScreens.test.tsx` checks the 320 CSS px layout contract. Live zoom validation remains open because the local preview was unreachable.

## V0.4.92 — README

- `README.md` no longer lists features in a table or a worker app (`apps/` holds `server`, `console` and `desktop`). `scripts/check-docs.mjs` already checks its links; the version line is kept in step by the release bookkeeping until V0.4.104 adds a check.

## V0.4.93 — Documentation index

- `docs/README.md` joins the documents `scripts/check-docs.mjs` link-checks (files and heading anchors). Maintained guides under `docs/` and `mindmap/technical/` are reachable from it; V0.4.104 extends the check to every guide.

## V0.4.94 — First-run documentation

- `docs/QUICK_START.md` lists the compose images (`repomemo-server`, `-web`, `-edge`, `-converter`, pinned `prom/prometheus`) and their profiles from `docker-compose.yml`, and the setup flow of `apps/desktop/src/web/setup/`. Its test status mirrors `technical/release-validation-0.4.71.md`; it must change when a tag is validated.

## V0.4.95 — User guide workflows

- `docs/USER_GUIDE.md` §3a cites the web client's index labels (`ArtifactDetail`, map `SelectionPanel`) and the role tables of the functional mindmap. The user guide is not yet in the `docs:check` link set; V0.4.104 adds it.

## V0.4.96 — Retrieval documentation

- `docs/SEARCH_AND_ASK.md` documents the retrieve → stop-if-empty → generate order of Ask, the keyword/meaning merge with keyword fallback, `REPOMEMO_AI_REQUESTS_PER_HOUR` and `REPOMEMO_AI_ALLOWED_HOSTS`, and the V0.4.79 citation export. It is the canonical user-facing page; the functional mindmap keeps the rules.

## V0.4.97 — Collaboration documentation

- `docs/COLLABORATION.md` restates the user-visible rules of the lifecycle (artifact states, comments, tasks, notifications, snoozes, saved-search visibility) from the functional mindmap; the code stays the authority. It is linked from `docs/README.md`.

## V0.4.98 — Administrator documentation

- `docs/ADMIN_GUIDE.md` maps each setup step to a role of the permission tables in the functional mindmap and to one canonical guide, instead of repeating deployment, operations or desktop details.

## V0.4.99 — Operator runbook

- `docs/RUNBOOK.md` uses only commands in `technical/admin-console.md` (`status`, `logs`, `jobs`, `maintenance`, `backup`, `workspace reindex`, `users unlock`, `settings`) and the arguments of `deploy/upgrade.sh`, `backup-volumes.sh` and `restore-volumes.sh`. The production guide keeps the reasons and the limits.

## V0.4.100 — Security administration documentation

- `docs/SECURITY_ADMIN.md` derives its tables from `auth-and-authorization.md` (token lifetimes, session version, lockouts), `operations.md` § 2 (secrets and proxy settings) and the settings reference; `REPOMEMO_SECRET_KEY` has no previous-key rotation, which the guide states. The rotation sequences are written, not yet rehearsed.

## V0.4.101 — API documentation

- `docs/API.md` is the script-facing route through `technical/api-reference.md`; the reference gains an Audience convention row and a current status line. Bodies come from `CreateTextArtifactRequest`, `SearchWorkspaceRequest`, `SaveCollaborationTaskRequest` and `CreateMemoryCardBody`; scopes are `read`, `write`, `admin`, `system`. The workflows are written, not yet run.

## V0.4.102 — Functional reference reconciliation

- `PRODUCT.md` constraints now match the shipped repository, mail and connector support; `FUNCTIONAL_MINDMAP.md` §13 is the single list of known limits, and the two renamed headings' links in the roadmap and the mindmap were updated so `docs:check` keeps passing.

## V0.4.103 — Request and job trace

- `technical/request-and-job-trace.md` names the owning files: `apps/server/src` handlers and workers (`indexing.rs`, `embedding.rs`, `maintenance.rs`, `backup.rs`), `crates/api` core, `crates/storage` tables and migrations (44), the reader process of `crates/ingestion`, and the Tauri shell (`connection.rs`, `trust.rs`, `updates.rs`). Jobs are rows of `indexing_jobs` by kind.

## V0.4.104 — Documentation checks

- `scripts/check-docs.mjs` sections 5–8: links of every `docs/*.md` guide (the retired tracker and the design blueprint excluded), the README version, `npm run` scripts of the root and desktop packages, `deploy/*.sh|ps1` files, `repomemo-console` commands against `technical/admin-console.md`, and setup consistency (one quick start URL, no `docker-compose`, Node and Rust minimums). It reads files only.
