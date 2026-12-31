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

## On your own computer

1. Download the personal edition for your system and install it. Windows warns because it is not signed: **More info**, then **Run anyway**. On Linux: `sudo apt install ./<file>.deb` or `sudo dnf install ./<file>.rpm`.
2. Open RepoMemo and choose **On this computer**.
3. Add a file or a note. [What else it does](PERSONAL.md).

## A server for your team

1. On a machine with Docker:

   ```bash
   curl -fsSL https://github.com/winksen/RepoMemo/releases/latest/download/quickstart.sh | sh -s -- --dir repomemo
   cd repomemo
   sh deploy/init.sh --host memo.example.com
   docker compose pull && docker compose up -d --wait
   docker compose logs server
   ```

2. Open `https://memo.example.com`, enter the setup code from the log and create the administrator.
3. Make a backup, then invite your team. [Sizing, backups and upgrades](DEPLOYMENT.md).

## Join your team's server

1. Open the invitation link you were sent and choose a password.
2. That is all: RepoMemo runs in the browser. If your team gives you the desktop app, it opens on the same server.
