# Install RepoMemo

Find your line, download that file, follow that guide. The files are on the release page; **no release is published yet**, so until one is, they come from the build workflows of the repository.

| You are | Download | Guide |
|---|---|---|
| One person, keeping your own notes and files on Windows | `RepoMemo-Personal_<version>_x64-setup.exe` | [On your own computer](PERSONAL.md) |
| The same on Linux | `RepoMemo-Personal_<version>_amd64.deb`, `_x86_64.rpm` or `_amd64.AppImage` | [On your own computer](PERSONAL.md) |
| Setting up a server for a team, with Docker | `quickstart.sh` | [Quick start](QUICK_START.md) |
| Setting up a server on Windows, without Docker | `repomemo-server-<version>-windows-x64.msi` | [Windows installer](DEPLOYMENT.md#with-the-windows-installer) |
| Setting up a server on Debian, Ubuntu or Fedora, without Docker | `repomemo-server-<version>-linux-x64.deb` or `.rpm` (or `arm64`) | [Linux package](DEPLOYMENT.md#with-a-linux-package) |
| Setting up a server on another Linux, without Docker | `repomemo-server-<version>-linux-x64.tar.gz` (or `arm64`) | [Direct install](DEPLOYMENT.md#as-a-direct-install) |
| Joining a server your team already runs | Nothing: use your browser. A desktop app is optional | [User guide](USER_GUIDE.md#3-getting-started) |
| Handing the desktop app to a team | `RepoMemo_<version>_x64-setup.exe` | [Desktop administrator guide](DESKTOP_ADMIN.md) |

## Check what you downloaded

Take `SHA256SUMS` from the same release. On Linux: `sha256sum --check --ignore-missing SHA256SUMS`. On Windows, compare its line with
`Get-FileHash .\<file> -Algorithm SHA256`. The website also shows each personal file's sum, and checks a file you drop on the page.

## Windows

For Windows 10 or 11, 64-bit.

| | On your own computer | A server for a team |
|---|---|---|
| **Install** | Run `RepoMemo-Personal_<version>_x64-setup.exe`. It is not signed yet, so Windows warns: **More info**, then **Run anyway** | Run `repomemo-server-<version>-windows-x64.msi` as an administrator |
| **First start** | Open RepoMemo, choose **On this computer** | Its last page opens the setup and shows the setup code |
| **Update** | Run the newer installer | Back up, then run the newer installer |
| **Remove** | *Settings › Apps*. It asks before it deletes your work, and *No* is the default | *Settings › Apps*. The data in `C:\ProgramData\RepoMemo` stays |
| **More** | [Personal edition](PERSONAL.md) | [Windows installer](DEPLOYMENT.md#with-the-windows-installer) |

## Debian and Ubuntu

For Debian 12, Ubuntu 22.04 or later.

| | On your own computer (x64) | A server for a team (x64 or arm64) |
|---|---|---|
| **Install** | `sudo apt install ./RepoMemo-Personal_<version>_amd64.deb` | `sudo apt install ./repomemo-server-<version>-linux-x64.deb` |
| **First start** | Open RepoMemo, choose **On this computer** | The setup code: `sudo journalctl -u repomemo`. Then a [front door](FRONT_DOORS.md) |
| **Update** | Install the newer file the same way | Back up, then install the newer file the same way |
| **Remove** | `sudo apt remove repo-memo`. Your work stays in `~/.local/share/RepoMemo` | `sudo apt remove repomemo-server`. The data in `/var/lib/repomemo` stays |
| **More** | [Personal edition](PERSONAL.md) | [Linux package](DEPLOYMENT.md#with-a-linux-package) |

## Fedora

| | On your own computer (x64) | A server for a team (x64 or arm64) |
|---|---|---|
| **Install** | `sudo dnf install ./RepoMemo-Personal_<version>_x86_64.rpm` | `sudo dnf install ./repomemo-server-<version>-linux-x64.rpm` |
| **Update** | Install the newer file the same way | Back up, then install the newer file the same way |
| **Remove** | `sudo dnf remove repo-memo` | `sudo dnf remove repomemo-server` |

The rest is as on Debian. The server's package has not been tried with SELinux enforcing yet.

## Another Linux

On your own computer: the AppImage (`chmod +x`, then run it; it needs FUSE 2). A server: [the archive and its script](DEPLOYMENT.md#as-a-direct-install),
for any system with systemd.

## A server for your team, with Docker

1. On a machine with Docker and Compose v2 (Linux, x64 or arm64; or Docker Desktop on Windows, from Git Bash or WSL):

   ```bash
   curl -fsSL https://github.com/winksen/RepoMemo/releases/latest/download/quickstart.sh | sh -s -- --dir repomemo
   cd repomemo
   sh deploy/init.sh --host memo.example.com
   docker compose pull && docker compose up -d --wait
   docker compose logs server
   ```

2. Open `https://memo.example.com`, enter the setup code from the log and create the administrator.
3. Make a backup, then invite your team. [Sizing, backups and upgrades](DEPLOYMENT.md).

Later: `deploy/upgrade.sh --version X.Y.Z` updates it, and `docker compose down` stops it and keeps the data.

## Join your team's server

1. Open the invitation link you were sent and choose a password.
2. That is all: RepoMemo runs in the browser. If your team gives you the desktop app, it opens on the same server.
