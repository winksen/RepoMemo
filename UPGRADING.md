# Upgrading RepoMemo

How to move an existing server from any V0.1.x release (V0.1.40 and later) to **0.2.0**, and from there through the 0.2.x releases to **0.3.0**, and what you will notice. [CHANGELOG.md](CHANGELOG.md) has the detail of each release; this page is the checklist.

## Before

1. **Back up.** Back up from System › Jobs & maintenance, or `repomemo-console backup create --yes` (V0.1.75 and later). From an older version, stop the server and copy the whole environment folder (`workspace-data/<name>`, including `secret.key`).
2. **Copy the backup to another machine.** A backup sits in the data folder. If you seal backups (`REPOMEMO_BACKUP_KEY`, V0.2.42 and later), keep that passphrase apart from them: restoring needs it.
3. Note your environment variables. The ones that changed meaning are below.

**Knowing that a release is out.** *System › Settings › Look for newer versions* (V0.12.186, off by default) makes the server ask GitHub once a day for the newest release and name it in System › Overview. The request says nothing about your server, and nothing is downloaded or installed.

## The upgrade

1. Stop the service (a graceful stop: SIGTERM, Ctrl-C or a normal service stop).
2. Replace the server binary and the web app (`dist/`).
3. Start it (an environment made by 0.2.0 is opened in place; this is tested in CI). Database migrations run on their own and the server refuses to start on a failed or newer one, so a failed upgrade leaves your data as it was: put the old binary back.
4. Open System › Overview and check the version, the free disk space and that a search returns results.

Environments from V0.1.40 and later upgrade in place. An older one: open it first with V0.1.40.

**Running in containers (V0.2.45 and later):** back up, set `REPOMEMO_VERSION` in `.env` to the new release (or run `deploy/upgrade.sh --version X.Y.Z`), then `docker compose pull && docker compose up -d`; from a checkout, build with `docker-compose.build.yml` instead (V0.4.40). The data volume is kept and migrations run at start; the [production guide](mindmap/technical/operations.md) has the rest.

## To 1.0, from any 0.x

A server of 0.2.0 or later upgrades to 1.0 in place, with the steps above. Nothing needs exporting and nothing is converted by hand.

1. **Back up first.** 1.0 migrates the database when it starts, and an older server then refuses to open it.
2. **Update the server, then the apps.** A 0.x desktop app asks to be updated when it reaches a 1.0 server. From 1.0 on, any app and
   server of the same major version work together.
3. **From 0.9 or earlier,** read *From before V0.9.157* below: CAIRN stays closed in each workspace with a text model until an
   administrator approves its brief.
4. **Containers:** set `REPOMEMO_VERSION` to the 1.0 release, or run `deploy/upgrade.sh --version 1.0.0`. A release candidate publishes
   no images, so `latest` never moves to one.
5. **Scripts** keep working: 1.0 starts the promise that `/v1` only gains ([Stability](docs/API.md#stability)).

The database stays SQLite. Upgrading is tested from databases made by 0.2.0, 0.9.176 and 0.11.113, and a workspace archive written by
0.9.176 is still read.

## What you must do, by the version you come from

### From before V0.1.64

- People who were added to a single workspace kept an organization membership and so every workspace of it. Review organization members once and remove anyone who should only see one workspace.

### From before V0.1.67

- **Registration is closed by default.** A server that relied on open registration sets `REPOMEMO_ALLOW_REGISTRATION=true`, or people join with invitation links (preferred).
- A server bound beyond loopback over plain HTTP stops at startup until it has `REPOMEMO_PUBLIC_URL=https://…`, `REPOMEMO_TRUST_PROXY=true` or `REPOMEMO_ALLOW_INSECURE_HTTP=true`.
- **New addresses and names are stricter (V0.2.146).** An address given for a new account, invitation or address change must have one `@` and no white space, control or text-direction characters, and display, workspace and organization names must not contain control or text-direction characters. Existing accounts and names are untouched and still sign in. Local git commands no longer see the server's environment variables (only `PATH`, the home and temporary folders and the language settings): anything git needs for a local repository belongs in the repository's own configuration or `REPOMEMO_GIT_SAFE_DIRECTORIES`.
- **A request past the cap is refused at once (V0.2.161).** The server counts the requests it is serving. Past `REPOMEMO_MAX_IN_FLIGHT` (64 with the default four read connections) a new one is answered `503 overloaded` with `Retry-After`, and past `REPOMEMO_MAX_IN_FLIGHT_PER_ACCOUNT` (32) one account's new request is answered `429` with `Retry-After`, instead of both waiting for their timeout. Health checks, sign-in and the event streams are not counted. A script that makes more than that many calls at once retries after the `Retry-After`; `0` turns a cap off. The count and the refusals are in the metrics.
- **The server compresses its JSON answers (V0.2.160).** A client that sends `Accept-Encoding: gzip` or `br` gets JSON and text of 1 KiB or more compressed, with `Content-Encoding` and `Vary: Accept-Encoding`. Event streams, downloads and range answers are untouched. Behind the container's Caddy nothing changes (it compresses already and leaves an encoded answer alone); behind nginx or another proxy that compresses, leave it off for `/v1/` or let it pass encoded answers through. Nothing else to do.
- **Search reads use more memory for caching (V0.2.159).** Each read connection (four by default) now has a 32 MiB page cache and may map up to 256 MiB of the database, and temporary tables stay in memory. Both are set by `REPOMEMO_SQLITE_CACHE_MB` and `REPOMEMO_SQLITE_MMAP_MB` (0 keeps SQLite's defaults, or turns mapping off) and shown in System › Overview. On a host with little memory, lower them. Nothing else changes.
- **A search across workspaces runs four workspaces at a time and embeds the query once for each provider (V0.2.158).** The results and their order are the same; an embedding provider shared by several workspaces now gets one call for a search instead of one for each workspace. Nothing to do.
- **The last author of each file reads only the commits since the last sync (V0.2.157).** A force-push or rewritten history is read in full, as before. Nothing to do.
- **A repository sync with nothing new stops early (V0.2.156).** When the commit, the include and exclude rules and the indexer are those of the last complete sync and nothing is waiting to be indexed, a sync resolves the commit and ends with *Nothing changed*. The first sync after the upgrade of each repository is a full one (it records the rules it used). Nothing to do.
- **The file list is paged in SQL, and a call without `limit` returns at most 2,000 files (V0.2.154, migration 0041).** `GET /v1/workspaces/{id}/artifacts` used to read every file of the workspace and cut the page in memory. It now reads a page, with `X-Total-Count` on every answer, and a call that gives no `limit` gets the first 2,000 files (newest change first) with `X-RepoMemo-Truncated: true` when there were more. A script that needs every file asks in pages (`limit` up to 500, `offset`) or uses `POST …/artifacts/query`. The migration adds one index and runs on first start (a moment on a very large database).
- **Uploads are received into a temporary file, and the bytes arriving at once are capped (V0.2.153).** An upload or a new version is written to `<data dir>/tmp/` while it is hashed and moved into the blob store, so the server holds a chunk of it in memory and not the file; the folder is emptied at start. A new setting, `REPOMEMO_UPLOAD_INFLIGHT_MB` (512), caps the uploads arriving at once, all senders together: past it an upload answers `503` with `Retry-After`, which a client retries. A file above `REPOMEMO_MAX_UPLOAD_MB` is refused with a JSON `413` (`payload_too_large`) as soon as its announced size or the bytes that arrived show it. Nothing to do unless a proxy or script gives up on a `503`.
- **Request bodies other than files stop at 1 MiB (V0.2.152).** `REPOMEMO_MAX_UPLOAD_MB` now limits only an upload and a new file version (a workspace import has `REPOMEMO_MAX_IMPORT_MB`); every other call (a comment, a note, a search, a setting) answers `413` above 1 MiB, whatever that setting is. A script that posts a note of more than 1 MiB as JSON uploads it as a file instead.
- **A job is cancelled by whoever started it, or an administrator (V0.2.151, migration 0040).** Before, any workspace writer could cancel any job of the workspace, an administrator's whole-workspace re-index included. A job now remembers its starter (new column, empty for earlier jobs); jobs that nobody started (a webhook or scheduled sync, a restart) and jobs of earlier versions are stopped by an owner or administrator only. A re-index of one file now goes through the indexing queue and asking again while it waits returns the same job.
- **The server container is locked down, and LibreOffice has a container of its own (V0.2.148).** The compose file now runs the server with a read-only root, no capabilities and no way to gain any, and the `REPOMEMO_WITH_LIBREOFFICE` build option is gone from it. Layout-accurate previews use the `converter` container (no network, no view of the data volume): set `COMPOSE_PROFILES=previews` and `REPOMEMO_OFFICE_PREVIEWS=true` in `.env`, then `docker compose up -d --build`. A server that put LibreOffice in its image keeps no previews until then. If you changed the compose file (extra mounts, a different user), keep the server writing only to its volumes and `/tmp`. Debian 13's LibreOffice may be older than the releases the server accepts; System › Overview says so.
- **Sign-in limits count an IPv6 client by its /64 (V0.2.145).** Everyone behind one IPv6 prefix now shares one budget for sign-ins, registrations and lockouts, as a whole prefix belongs to one site; IPv4 is unchanged. Password checks are capped at twice the cores at a time and answer `429` with `Retry-After` when the server is saturated.
- **Two tabs renewing together no longer sign a person out everywhere (V0.2.144, migration 0039), and the refresh cookie is renamed over HTTPS.** A token rotated less than 30 seconds ago and presented again is refused with `409` instead of ending every session of the account; reuse of an older one still does. The web app renews one tab at a time and asks again after a `409`. Over HTTPS (a `REPOMEMO_PUBLIC_URL` that starts with `https://`) the cookie is now `__Secure-repomemo_refresh`: a browser that holds the old one is read once, signed in and given the new name, so nobody is signed out. A script or proxy rule that names the cookie, or reads `409` from `POST /v1/auth/refresh` as an error, needs the new name or a retry.
- **Only system administrators create organizations and link local repositories, until you say otherwise (V0.2.143).** Before, any verified account could create an organization and become its owner, and any workspace administrator could link any folder under `REPOMEMO_REPO_ROOTS`, other teams' repositories included. Two System settings now decide (System › Settings › Accounts): *Who can create organizations* (system administrators by default, or every verified account) and *Who can link a local repository* (system administrators by default, or workspace administrators). Existing organizations, workspaces and links are untouched. A server where people are meant to start their own teams, or where workspace administrators link folders, sets the matching one after upgrading. Remote repositories are not affected, and the setup wizard asks both questions on a new server.
- **An organization role change no longer undoes a workspace's own choices (V0.2.142, migration 0038).** Before, changing someone's organization role wrote that role into every workspace of the organization, bringing back a person a workspace owner had removed and raising a viewer. Now it reaches only the workspaces whose access came from the organization. Roles that exist today stay: a role that matches the organization's is treated as coming from it, any other as the workspace's own. To make a workspace follow the organization again, remove the person from the workspace and change their organization role once more, or leave and rejoin the organization.
- **The live stream shows the activity feed to owners and administrators only (V0.2.141).** Other readers still get a `changed` event for every change, so their pages refresh as before, but it names only the kind of change: no actor, no summary, no time. A script that read the `activity` events of a workspace as a member now needs an owner or administrator account.
- **A read-and-write token no longer grants access or removes things (V0.2.140).** Inviting people, changing roles, adding or removing members, deleting or renaming a workspace or organization, changing AI providers or policy, linking repositories and connectors (with their tokens, deploy keys and webhooks), and exporting or importing a workspace need a browser session or a token with the new `admin` scope (Profile › API tokens; a short-lived one, for a script that needs it). Existing tokens keep their scope and lose these routes: a script that calls them gets `403` and the message names the scope. Content work (files, notes, tasks, comments, memory, searches) is unchanged, and so are `system` tokens for the System area. Revoking a token now ends the live streams it opened.
- Scripts that added existing accounts directly to a workspace create an invitation instead; scripts that made System changes with a read-and-write token need a token with the `system` scope.

### From before V0.1.68

- Serve the web app and the API from **one host** behind a reverse proxy (`/v1` and `/health` to the server). Send the header from `dist/content-security-policy.txt` and rebuild the web app with `VITE_REPOMEMO_API_URL` set to your host.

### From before V0.1.69

- Providers outside this machine and OpenRouter need `REPOMEMO_AI_ALLOWED_HOSTS`. From V0.2.139 the built-in list names Ollama's port (11434) and OpenRouter's (443) and allows no path beyond the provider's own: a provider saved with another port on this machine, or with a path such as `/api`, is refused when it is next saved or used. List the host (without a port to allow any, or with `:port`) in `REPOMEMO_AI_ALLOWED_HOSTS` to keep it. Repository links need `REPOMEMO_REPO_ROOTS` (they are off without it). `git config --global` of the service account is no longer read: use `REPOMEMO_GIT_SAFE_DIRECTORIES`.

### From before V0.1.71

- Requests are cut off after two minutes (`REPOMEMO_REQUEST_TIMEOUT_SECONDS`); raise it for very large uploads over slow links. Scripts that matched error *texts* use the status code and `error.code`.

### From before V0.1.72

- Search hides outdated and superseded evidence by default. Ask for it with the evidence state filter.

### From before V0.1.74

- "Open in Office" links last one minute and belong to one client; links issued before the upgrade stop working.
- On Windows, `secret.key` is readable only by the account that runs the server. Give a backup account access explicitly, or keep the key in `REPOMEMO_SECRET_KEY`.
- Searches and reports are limited to 240 a minute per person, and background AI to 2,000 calls per workspace per day (`REPOMEMO_HEAVY_REQUESTS_PER_MINUTE`, `REPOMEMO_BACKGROUND_AI_PER_DAY`).

### From before V0.1.75

- Uploads are refused beyond 20 GiB per workspace and while less than 1 GiB of disk is free (`REPOMEMO_WORKSPACE_STORAGE_MB`, `REPOMEMO_DISK_FLOOR_MB`); there are also 600 uploads an hour and 25 owned workspaces per person. All are settings, `0` turns one off.
- Turn on automatic backups (`REPOMEMO_BACKUP_INTERVAL_HOURS`, for example `24`), and read the [production guide](mindmap/technical/operations.md).

### From 0.2.0 to 0.3.0 (the 0.2.x releases)

Every 0.2.x release upgrades in place from the one before it, and an environment made by 0.2.0 is opened by the current code (a test in CI does exactly that, and a lock keeps every released database migration from being edited). Nothing below is needed to start the server; it is what to set, change or know to use what the line added.

**New things that stay off until you turn them on**
- **Mail** (V0.2.9): System › Settings › Mail, over TLS, and `REPOMEMO_PUBLIC_URL` so links can be put in messages. A mail server on a private address needs `REPOMEMO_SMTP_ALLOWED_HOSTS`. It switches on invitations by mail, "Forgot your password?", mentions, assignments, verification and the daily digest. Since V0.2.52 one address is sent at most 12 messages an hour.
- **Remote repositories** (V0.2.19–V0.2.23) and **trackers** (GitHub and GitLab issues and pull requests, V0.2.27–V0.2.31): name their hosts in `REPOMEMO_GIT_ALLOWED_HOSTS` (both are off without it). git must be 2.50.1 or later (or a patched older release); `ssh` links need an `ssh` client on the `PATH`. Clones have a size and a time cap (`REPOMEMO_REPO_CLONE_MAX_MB`, `REPOMEMO_REPO_CLONE_TIMEOUT_MINUTES`) and count in a workspace's storage, so a workspace with large repositories may reach its allowance. Webhooks need the server to be reachable from the host; send a unique delivery header from your own sender (V0.2.52).
- **Encrypted backups** (V0.2.42): set `REPOMEMO_BACKUP_KEY` and keep the passphrase apart from the backups; without it a sealed backup cannot be restored. A **second copy** of each backup (V0.2.43): `REPOMEMO_BACKUP_COPY_DIR`.
- **Your own workspace templates** (V0.2.189): put template files in a folder and set `REPOMEMO_TEMPLATES_DIR` to it; they are offered next to the built-in ones, tagged *Custom*, once the server restarts. [docs/TEMPLATES.md](docs/TEMPLATES.md) says how to write one; a file that is not valid is named in System › Overview and left out, and never stops the server.
- **Containers** (V0.2.45): `docker compose up`, with the data in a volume and Caddy in front; see the production guide.

**Behaviour that changed**
- **Layout-accurate Office previews are off until you turn them on** (V0.2.137). A server that has LibreOffice installed showed Word, Excel and PowerPoint files as PDF; after this release it shows extracted text and tables until `REPOMEMO_OFFICE_PREVIEWS=true` is set and the server restarted. It also needs LibreOffice 26.2.5 or later (26.8.0 or later on the next line): an older release is refused, and System › Overview and the server check say which and why. In the containers, see V0.2.148 below: LibreOffice runs in a container of its own.
- The two re-index endpoints answer `202` with a running job (V0.2.6): scripts that read the job in the answer poll `GET /v1/jobs/{id}` until it ends.
- Registering on an open server with mail set up answers `202` with no session and mails the owner of a known address (V0.2.18): a script signs in afterwards.
- Document files (Word, Excel, PowerPoint, PDF, OneNote, email) are read in a short-lived process of their own with a time and a memory limit (V0.2.44, `REPOMEMO_DOCUMENT_TIMEOUT_SECONDS`, `REPOMEMO_DOCUMENT_MEMORY_MB`). If readings fail with "could not be started", the server cannot start its own program file: check where it runs from, or set `REPOMEMO_DOCUMENT_READER=thread`.
- The anonymous endpoints (sign-in, registration, refresh, reset, invitations, setup) take bodies of 64 KiB, and the webhook receivers 1 MiB (V0.2.52). An import needs a proxy that lets `POST /v1/workspaces/import` carry a body as large as your biggest archive, unbuffered.
- **Workspaces can use a template** (V0.2.163–V0.2.193). Nothing changes for a workspace that exists: it stays on **General**, which is the behaviour of V0.2.162 (search ranking, health checks, sections, suggestions). An owner or administrator chooses another template in Settings › Template, or when creating a workspace; a template only orders, names and weighs what is there and never changes who can see or do anything. Choosing one moves no evidence. Your own template files go in a folder named by `REPOMEMO_TEMPLATES_DIR` (see above). The repository link form can start with include and exclude rules from the template; links already made are not touched.
- Deactivating (V0.2.16) and anonymizing (V0.2.17) accounts exist. Log files and earlier backups keep a person's address until they age out.
- The desktop app is a window onto a server (V0.2.49); its local workspace was retired (V0.2.51) and is deleted from the app in V0.3.5 (the move, *Move a workspace to a server* of V0.2.50, works up to V0.3.4). The server needs nothing.

**If you build the server yourself:** build from a checkout with LF line endings, as CI does: a build with other line endings computes other migration checksums and refuses an environment another build made. The desktop crate pulls `tauri-plugin-http` and `keyring`.

**A short path:** back up, replace the binary and the web app, start it, open System › Overview. Then, if you want any of the above, set it and restart. Rolling back is below; an environment already migrated by a newer release is refused by an older binary, so roll back with a backup.

### From 0.3.x to the 0.4.x releases (preparation for deployment)

- **The compose file's front door is two services from V0.4.18.** The `proxy` service is gone: `web` (the web app, plain HTTP, forwarding the API) always runs, and `edge` (TLS) runs with the `edge` profile. **Add `COMPOSE_PROFILES=edge` to your `.env`** (the new `.env.example` has it) to keep serving HTTPS on 80 and 443, as before; without it the stack answers on `127.0.0.1:8080` only. Certificates Caddy already got stay in the `caddy-data` volume. The server's trusted proxies are now the edge and the web container (`172.29.0.2,172.29.0.4`).
- **The server container starts as root and drops to user 10001 (V0.4.10)** to give a volume that belongs to someone else to that user; if you run the image with `--cap-drop ALL`, add back CHOWN, DAC_OVERRIDE, FOWNER, SETUID and SETGID, or run it with `--user 10001`.
- **`curl` is no longer in the server image (V0.4.8);** the health check is `repomemo-server --health`.

### From 0.3.0 onward (the 0.3.x releases)

- **The desktop app has no local workspace from V0.3.5.** It opens on the saved server, or asks for a server address. **V0.3.4 is the last release that can move a local workspace to a server**, so move any you need *before* upgrading the app: the data of a local workspace stays in its folder on the computer, but nothing in the app opens it any more. An archive made by the move earlier still imports on the dashboard (*Import a workspace*). The server needs nothing.

### From before V0.9.157 (CAIRN's brief)

- **CAIRN is closed in every workspace that has a text model until an administrator signs off its brief.** The first person who opens CAIRN in a workspace starts the brief (one AI request and one call of the workspace's daily allowance); a background job reads the workspace and writes five sections; an owner or admin of the workspace reads it in the dialog or in CAIRN administration > Setup, corrects it and approves it. Until then chats, old and new, and routines are refused with the reason. Nothing is prepared on upgrade, so no AI allowance is spent before someone uses CAIRN. Workspaces without a text model are not held. Tell your workspace administrators before you upgrade; for many workspaces, open each one's CAIRN once and approve from the Setup tab.
- **Restored workspaces.** The brief is not part of a workspace archive, so a workspace restored or imported from one prepares a new brief.
- **Evaluation.** `npm run cairn:eval` now prepares and approves the brief of its evaluation workspace first; the token's owner must be an owner or admin of that workspace.

### From before V0.12.10 (cloud AI addresses)

- **More cloud AI hosts are allowed by default.** A server that does not set `REPOMEMO_AI_ALLOWED_HOSTS` used to reach only OpenRouter
  and its own Ollama. It may now also reach Claude, OpenAI, Gemini, Kimi, Mistral, DeepSeek and Groq. Nothing is sent to them until an
  administrator adds a connection with a key and confirms that text leaves the network. To keep the old limit, set
  `REPOMEMO_AI_ALLOWED_HOSTS=127.0.0.1:11434,localhost:11434,[::1]:11434,openrouter.ai:443`.

## Rolling back

Stop, restore the backup into a new environment (`backup restore <backup> <new-name> --yes` on the new version, or copy the folder you saved by hand), point `REPOMEMO_SERVER_DATA_DIR` at it and start the old binary. Data written after the backup is not in it.
