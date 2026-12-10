# 0010: The Personal Edition

Status: proposed

Date: 2026-12-10

## Context

One person who wants RepoMemo on their own computer has to run a server first: containers, or a Windows service with its data folder, secrets and address. The desktop app is only a window onto a server somebody else keeps.

The ship plan answers with a personal edition: one installer, no administrator rights, no server to think about (D2). The server is the same program a team runs. What changes is who starts it, where it listens and how its one user signs in.

## Decision

### The sidecar's lifecycle

The desktop app carries `repomemo-server` as a Tauri sidecar (`bundle.externalBin`, in a configuration used only by the Windows personal build).

1. **Start.** The app picks a port, then starts the sidecar with `--profile personal --bind 127.0.0.1:<port> --data <folder>`.
2. **Health.** It asks `/health` until it answers, for up to 30 seconds, behind the loading screen.
3. **One restart.** If the sidecar exits while the app runs, it is started once more and the person is told. A second exit shows the error with *Open logs*. There is no restart loop.
4. **Stop.** The sidecar is stopped when the app quits. On Windows it also belongs to a job object, so it ends with the app even when the app crashes.

What it prints goes to `logs\server.log` beside the data folder, put aside when it grows large. It is not inside the data folder because the server only takes one that holds nothing but its own files.

### The port

A free port, asked of the system (bind `127.0.0.1:0`, read the port, close it) and passed by argument. It is never fixed and never configurable: a fixed port is one another program can take first and wait behind.

### The data folder

`%LOCALAPPDATA%\RepoMemo\data`. The portable zip uses `data\` beside the program, told apart by a `portable` marker file.

### The profile

`REPOMEMO_PROFILE=personal` fixes:

| Setting | Value |
| --- | --- |
| Address | `127.0.0.1` only; any other address is refused at start |
| Database | SQLite in the data folder (D14) |
| Registration | closed |
| Mail | off |
| System administrator addresses | none: the owner account is the administrator |
| Document readers and indexing | sized for one person |
| Setup mode | never entered |

The owner account is made on the first start from a bootstrap file that the app writes, the server reads once and deletes.

### Signing in (D3)

The account exists, so a workspace moved to a team server keeps its authorship. The person does not type a password: the app makes a long random device secret on the first run, keeps it in Windows Credential Manager, and exchanges it for a session at `POST /v1/local/session`. The server keeps only a hash of it. The route exists in the personal profile only. An optional lock asks for a password before the app uses the secret.

### Updates

The app and the sidecar are one installer and update together, from the release's signed `latest.json`. A managed feed still overrides it.

### What is not included

- **Office previews.** They need LibreOffice, which the edition does not carry. Text extraction and search work.
- **Mail.** Nothing is sent; there is nobody else to write to.
- **Signing in through a provider.** There is one account, on this computer.

### Moving to a team server

On a workspace, *Move to a team server* signs in to the team server, exports the workspace's archive, shows the server's import dry run, and imports on confirmation. The local workspace is archived with a note saying where it went. Nothing is deleted.

## Threats and their answers

The server listens on loopback, which other programs on the same computer, and pages in its browser, can also reach.

| Threat | Answer |
| --- | --- |
| **Another local user's process calls the loopback server.** On a shared computer anyone can connect to `127.0.0.1`. | Every request needs a session. A session comes only from the device secret, which sits in the owner's Credential Manager. Registration is closed, so no second account can be made. The route is limited to 10 tries a minute. |
| **A web page calls `127.0.0.1`.** A page the person visits can send requests to any local port. | CORS allows no foreign origin, so the page can read nothing. No cookie is set for a foreign origin. The device route refuses any request whose `Origin` is not the app's, so a browser cannot reach it even to guess. |
| **Another program takes the port first** and answers as the server, to be sent the secret. | The app starts the server itself on a port it has just chosen, and treats a sidecar that exits as a failure. It never sends the secret to a server it did not start. |
| **The bootstrap file is read by someone else.** | It is written into the owner's own data folder, read on the first start and deleted before the server answers. |

A process running as the owner can read the owner's files and credentials. The edition does not claim to stop that.

## Consequences

- One server codebase: the profile is a handful of settings and one route, not a fork.
- The installer grows by the server's size.
- Unsigned for 1.0 (D4): SmartScreen warns, and the guide says what to check before running it.
- The desktop app now has two modes, *On this computer* and *Connect to a team server*, and features must say which they belong to.
- A crash of the server is the app's problem to report, since there is no operator reading a log.
