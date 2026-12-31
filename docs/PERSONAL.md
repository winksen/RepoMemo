# RepoMemo on your own computer

The **personal edition** is RepoMemo for one person on Windows or Linux. The app and its server install together; your work stays on your computer, and there is no account to make.

## Install

Take one file for your system from the release:

| System | File | What it does |
|---|---|---|
| Windows | `RepoMemo-Personal_<version>_x64-setup.exe` | Installs for you only. No administrator rights. |
| Windows | `RepoMemo-Personal_<version>_x64-portable.zip` | Unzip and run `repomemo-desktop.exe`. Everything stays in that folder. |
| Debian, Ubuntu | `RepoMemo-Personal_<version>_amd64.deb` | `sudo apt install ./RepoMemo-Personal_<version>_amd64.deb` |
| Fedora | `RepoMemo-Personal_<version>_x86_64.rpm` | `sudo dnf install ./RepoMemo-Personal_<version>_x86_64.rpm` |
| Other Linux | `RepoMemo-Personal_<version>_amd64.AppImage` | Make it executable and run it. It needs FUSE 2 (`libfuse2`). |

On Linux you need an x64 processor and a system as recent as Ubuntu 22.04 or Debian 12. RepoMemo keeps the key to your data in your desktop's keyring (GNOME Keyring or KWallet), so one must be running.

### On Windows

The downloads are not signed, so Windows SmartScreen warns the first time. Check the file against `SHA256SUMS`:

```powershell
Get-FileHash .\RepoMemo-Personal_<version>_x64-setup.exe -Algorithm SHA256
```

If the line matches, choose **More info**, then **Run anyway**.

### On Linux

Check the file before you install it:

```bash
sha256sum --check --ignore-missing SHA256SUMS
```

The package takes the place of the RepoMemo app without a server, if you had that one: the personal edition can also open a team's server.

## First run

Open RepoMemo and choose **On this computer**. It makes your database and signs you in. After that it opens signed in every time.

To have it ask for a password when it opens, turn on **Profile › App lock**. There is no way to recover a forgotten lock password, so keep it somewhere safe.

## Using a local model

RepoMemo works without a model: storing, search, memory and tasks need none. To ask questions and use CAIRN, run a model server on your computer:

| Server | Where RepoMemo looks |
|---|---|
| [Ollama](https://ollama.com) | `127.0.0.1:11434` |
| LM Studio, with its local server on | `127.0.0.1:1234` |
| llama.cpp's `llama-server` | `127.0.0.1:8080` |

Then open **CAIRN administration › Setup**. Under **Models on this computer**, press **Use these**: it adds one model to write with and, if the server has one, one to search by. Test them under **Models**.

## Backups and the key

A backup is made every day and the last 14 are kept. They are **sealed**: without the backup key they cannot be read, and only your computer has the key.

Open the user menu and choose **Backups and restore…** to:

- **Save the key…** — do this once, and keep the file somewhere other than your backups.
- **Choose folder…** — send backups to another drive or a synced folder.
- **Restore…** — go back to a backup. What you had before is kept in a folder named `data.before-<time>`.

On a new computer, install RepoMemo, choose the folder that holds your backups, press **Restore…** and paste the saved key.

## Capture

RepoMemo stays in the tray when you close its window. Right-click its icon and choose **Capture…**: type a note, or let it take what you just copied, pick a workspace and save. It lands in that workspace's `Inbox` folder.

**Quit** in the same menu closes RepoMemo and its server. A Linux desktop that shows no tray icons (GNOME without its AppIndicator extension) has no such menu.

## Moving to a team server

When your team has a RepoMemo server and you have an account on it, open the workspace's **Danger zone** and choose **Move to a team server…**. You sign in, see what would be imported, and confirm. The copy on your computer is archived with a note saying where it went.

## Updates

Turn on **Check for updates** in the account menu. When a newer release exists, RepoMemo shows what is new; **Install and restart**
downloads it, checks its signature, and replaces the app and its server together. Your work is not touched. A portable copy is not
updated this way: unzip the newer one over it.

On Linux the AppImage replaces itself; for the `.deb` and the `.rpm` your system asks for your password. **Check for updates** is there only in a release made with the update key; without it, install the newer file over the old one.

## What is not included

The personal edition leaves out what needs more than one person or a reachable server: invitations and other users, email, public links, and access from your phone or another computer. It listens on your computer only.

## Where your work is

`%LOCALAPPDATA%\RepoMemo` on Windows (or the folder of a portable copy), `~/.local/share/RepoMemo` on Linux:

| Folder | What is in it |
|---|---|
| `data` | Your database and files |
| `backups` | The daily backups, unless you chose another folder |
| `logs` | The server's log, also reachable from the app if it fails to start |
| `secrets` | The key sessions are signed with |

## Uninstalling

Remove **RepoMemo** in Windows' installed apps. It asks **Also remove my data?** — answer No to keep your work for a later install. For a portable copy, quit it and delete the folder.

On Linux: `sudo apt remove repo-memo`, `sudo dnf remove repo-memo`, or delete the AppImage. Your work stays; delete `~/.local/share/RepoMemo` too if you do not want to keep it.

## Verify and run an unsigned download

RepoMemo's Windows files are not signed with a code-signing certificate yet, so Windows cannot say who made them. You can check it
yourself before you run one.

1. **The file is whole.** Compare its SHA-256 with the line for it in the release's `SHA256SUMS`:

   ```powershell
   Get-FileHash .\RepoMemo-Personal_<version>_x64-setup.exe -Algorithm SHA256
   ```

2. **It was built by this project.** With the [GitHub CLI](https://cli.github.com):

   ```powershell
   gh attestation verify .\RepoMemo-Personal_<version>_x64-setup.exe --repo winksen/RepoMemo
   ```

   It names the workflow, the commit and the tag that built that exact file, and fails for any other file.

3. **Run it.** Windows shows *Windows protected your PC*: choose **More info**, check the file's name, then **Run anyway**.

**For IT:** instead of each person choosing *Run anyway*, allow the file by its hash: in Microsoft Defender for Endpoint add the SHA-256
as a file indicator with the action *Allow*, or add a file-hash rule in AppLocker or App Control for Business. Each release has new
hashes.
