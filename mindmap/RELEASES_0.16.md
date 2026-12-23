# RepoMemo releases: 0.16 (windows, macOS and Linux)

> **Current:** no 0.16 row is built yet · **Next:** V0.16.0, when the 0.15 line closes

> **Theme:** The desktop app, the personal edition, the server and the console install, update, integrate and uninstall properly on all three systems · **Related:** [Roadmap](ROADMAP.md#the-lines-from-012-to-10) · [Plan to 1.0](plans/2026-12-23-road-to-1.0.md) · [Commit standard](../COMMIT_AND_RELEASE_BLUEPRINT.md)

**Why:** The personal edition exists only for Windows x64; only Windows has an update feed; there is no Windows or Linux arm64 app, no `.rpm`, no package manager entry and no signed file; and no release has ever been published.

**Status:** proposed on 2026-12-23. One commit per row, named `v0.16.N Title`. Read the code before building a row: if its *done when* already holds, mark it dropped and say so. Split a row that is too large and renumber only unshipped rows. Each built row sets the product version to its own number and updates the changelog, this index, the roadmap and the guides in the same commit.

**Tracks:** FF. Addresses and identity (V0.16.1 to V0.16.6) · FG. Windows (V0.16.7 to V0.16.25) · FH. macOS (V0.16.26 to V0.16.40) · FI. Linux (V0.16.41 to V0.16.56) · FJ. Updates everywhere (V0.16.57 to V0.16.68) · FK. Part of the system (V0.16.69 to V0.16.85) · FL. Connected to a team (V0.16.86 to V0.16.97) · FM. The server and console as programs (V0.16.98 to V0.16.113) · FN. Tested on each (V0.16.114 to V0.16.129) · FO. Personal edition on all three (V0.16.130 to V0.16.138) · FP. Built by CI, every time (V0.16.139 to V0.16.148) · FQ. At home on each system (V0.16.149 to V0.16.166) · FR. Safe on a person's computer (V0.16.167 to V0.16.174) · FS. Many computers, one administrator (V0.16.175 to V0.16.184) · FT. The shell's own code (V0.16.185 to V0.16.196) · FU. Closing (V0.16.197 to V0.16.199).

**Entry:** The maintainer has confirmed which account and domain publish releases (V0.16.1), since an installed app keeps the feed address it was built with.

**Exit:** On a clean Windows 11, Windows on Arm, macOS (Intel and Apple silicon), Ubuntu, Fedora and Debian machine, the published files install, open, update and uninstall, and each result is recorded.

**Scope control:** One web client in one window; nothing is rewritten for a platform. Phones are 0.17's installable web app. Store listings need accounts only the maintainer can open.

**Type:** ✨ Feature · 🔧 Enhancement · 🐞 Fix · 🔒 Security · 📘 Update (docs, process, evidence, release).
**Status:** ✅ shipped (with date) · 🧪 built, not validated · 🔄 in progress · 🔜 planned.

## Every release

| Release | Status | Track | Type | Area | What changes | Done when |
|---|---|---|---|---|---|---|
| **V0.16.0** | 🔜 | FF. Addresses and identity | 📘 | The line opens | Read this index against the code, drop rows that already hold, take the decisions below and record what the 0.15 line left | Every row still describes a gap in the code, and each decision has its date |
| **V0.16.1** | 🔜 | FF. Addresses and identity | 🔒 | Published addresses (was V0.11.275) | Make update feeds, quick start, images and verification commands name the repository that makes the releases | Every address a person or an installed app follows belongs to the maintainer |
| **V0.16.2** | 🔜 | FF. Addresses and identity | 🔧 | One place for the addresses | Read owner, feed and documentation addresses from one file in scripts, app and guides | A check fails when an address is written elsewhere |
| **V0.16.3** | 🔜 | FF. Addresses and identity | ✨ | Feed address can move | Let the app follow one signed redirect of its feed to a new address | A test feed moves and the app keeps updating |
| **V0.16.4** | 🔜 | FF. Addresses and identity | 📘 | First published pre-release | Tag and publish a pre-release from the workflow and download it back | Every file of the page matches `SHA256SUMS` and its attestation |
| **V0.16.5** | 🔜 | FF. Addresses and identity | 📘 | Files of a release, listed | List every file with its system, size and who it is for in one table the workflow fills | A person finds their file in one look |
| **V0.16.6** | 🔜 | FF. Addresses and identity | ✨ | Download page picks the file | Suggest the file for the visitor's system with the others below | The suggestion is right on six systems |
| **V0.16.7** | 🔜 | FG. Windows | ✨ | Windows on Arm: the app | Build and test the app for arm64 | It installs and opens on an arm64 runner without emulation |
| **V0.16.8** | 🔜 | FG. Windows | ✨ | Windows on Arm: the personal edition | Build its server for arm64 and pack both | A first run on arm64 creates a workspace |
| **V0.16.9** | 🔜 | FG. Windows | 🔒 | Windows files signed | Sign programs, installers and scripts when the certificate is set, with a timestamp | Windows names the publisher and shows no warning after reputation builds |
| **V0.16.10** | 🔜 | FG. Windows | 🔧 | Installer languages | Add French to the installer and its own messages | Windows in French installs in French |
| **V0.16.11** | 🔜 | FG. Windows | 🔧 | Installer keeps running apps safe | Ask to close the app and its server, then start it again after | An installation over an open app loses nothing |
| **V0.16.12** | 🔜 | FG. Windows | 🔧 | Repair and reinstall | Let the installer repair files without touching data | Deleted program files come back and work stays |
| **V0.16.13** | 🔜 | FG. Windows | 🔧 | Uninstaller leaves nothing | Remove shortcuts, link handlers, start entries and tasks; ask before data | A before and after listing differs only by kept data |
| **V0.16.14** | 🔜 | FG. Windows | 🔧 | Install for one person or everyone | Offer both where the person may, with the difference in one line | Both kinds update and uninstall |
| **V0.16.15** | 🔜 | FG. Windows | 🔧 | MSI for IT with settings | Accept server, name, updates and start options as MSI properties | An Intune deployment needs no file beside it |
| **V0.16.16** | 🔜 | FG. Windows | ✨ | winget package | Publish the app and the personal edition to winget from the release | `winget install` and `winget upgrade` work |
| **V0.16.17** | 🔜 | FG. Windows | ✨ | Microsoft Store package | Make the MSIX the store needs | The package passes the store's local checks |
| **V0.16.18** | 🔜 | FG. Windows | 🔧 | Web view checked before start | Say what to do when WebView2 is missing or broken, offline too | The offline installer works on a machine without a network |
| **V0.16.19** | 🔜 | FG. Windows | 🔧 | Sharp on mixed screens | Check scaling when moving between screens and at 125 to 300 percent | Text and icons stay sharp |
| **V0.16.20** | 🔜 | FG. Windows | 🔧 | Jump list and taskbar | Offer recent workspaces and Capture from the taskbar icon | A right click opens a workspace |
| **V0.16.21** | 🔜 | FG. Windows | ✨ | Send to and context menu | Add *Add to RepoMemo* to the menu of files and folders, chosen at install | A selected file lands in the Inbox |
| **V0.16.22** | 🔜 | FG. Windows | ✨ | Windows notifications with actions | Open, mark read and reply from a notification | The app acts without being brought to the front |
| **V0.16.23** | 🔜 | FG. Windows | 🔧 | Portable copy updates itself | Offer the new version of a portable copy in place | Data beside the program stays |
| **V0.16.24** | 🔜 | FG. Windows | 🔧 | Paths of any length and script | Test long paths, network drives, and names in Arabic and Chinese | The personal edition works in each |
| **V0.16.25** | 🔜 | FG. Windows | 🔧 | Antivirus friendly | Avoid patterns scanners dislike and record the scan of each release | A release has no detection on the day it ships |
| **V0.16.26** | 🔜 | FH. macOS | ✨ | Personal edition for macOS | Pack the server as a sidecar in a universal app | *On this computer* works on Intel and Apple silicon |
| **V0.16.27** | 🔜 | FH. macOS | 🔧 | Server ends with the app on macOS | Stop the server when the app ends in any way, as the Windows job does | Killing the app leaves no server |
| **V0.16.28** | 🔜 | FH. macOS | 🔒 | macOS files signed and notarized | Sign with the hardened runtime and staple the ticket when the account is set | A downloaded app opens without a warning |
| **V0.16.29** | 🔜 | FH. macOS | 🔧 | Least entitlements | Ask only for the entitlements used, each with its reason | The signed app lists no unexplained one |
| **V0.16.30** | 🔜 | FH. macOS | ✨ | Menu bar and shortcuts | Give the app the usual menus with working shortcuts and About | Copy, close, minimise and full screen work as in other apps |
| **V0.16.31** | 🔜 | FH. macOS | ✨ | Menu bar item | Show Open, Capture and Quit from the menu bar in the personal edition | Closing the window keeps capture one click away |
| **V0.16.32** | 🔜 | FH. macOS | ✨ | Services and share menu | Accept text and files from other apps' share menu | A selection in another app becomes a note |
| **V0.16.33** | 🔜 | FH. macOS | 🔧 | Dock badge and bounce | Show the unread count and nothing else | The badge follows the bell |
| **V0.16.34** | 🔜 | FH. macOS | 🔧 | Keychain asked once | Keep one entry with the right access group | An update never asks for the keychain password again |
| **V0.16.35** | 🔜 | FH. macOS | ✨ | Homebrew cask | Publish casks for the app and the personal edition | `brew install` and `brew upgrade` work |
| **V0.16.36** | 🔜 | FH. macOS | 🔧 | Sandbox of files explained | Handle folders macOS protects with a clear request | Refusing access breaks nothing else |
| **V0.16.37** | 🔜 | FH. macOS | 🔧 | Moves itself to Applications | Offer to move when opened from the disk image | Updates work after it |
| **V0.16.38** | 🔜 | FH. macOS | 🔧 | Windows and spaces | Restore size, screen and full screen | The window opens where it was left, on a screen that exists |
| **V0.16.39** | 🔜 | FH. macOS | 🔧 | Old macOS named | State and check the oldest supported version | An older one shows a readable message |
| **V0.16.40** | 🔜 | FH. macOS | 🔧 | Uninstall on macOS | Offer *Remove my data* and document removing the app | Nothing is left after both |
| **V0.16.41** | 🔜 | FI. Linux | ✨ | Personal edition for Linux | Pack the server in the AppImage, `.deb` and `.rpm` | *On this computer* works on Ubuntu, Fedora and Debian |
| **V0.16.42** | 🔜 | FI. Linux | 🔧 | Server ends with the app on Linux | Stop the server when the app ends in any way | Killing the app leaves no server |
| **V0.16.43** | 🔜 | FI. Linux | ✨ | Linux on Arm: the app | Build and test the app for arm64 | It opens on an arm64 runner |
| **V0.16.44** | 🔜 | FI. Linux | ✨ | Linux on Arm: the server | Build the server archive for arm64 natively and test it | The archive starts on an arm64 runner |
| **V0.16.45** | 🔜 | FI. Linux | ✨ | `.rpm` package | Build and test an `.rpm` with its dependencies | It installs, opens and uninstalls on Fedora |
| **V0.16.46** | 🔜 | FI. Linux | ✨ | Package repositories | Publish signed `apt` and `dnf` repositories | `apt upgrade` brings the next release |
| **V0.16.47** | 🔜 | FI. Linux | ✨ | Flatpak | Build a Flatpak with least permissions | It opens from the software centre and saves files through the portal |
| **V0.16.48** | 🔜 | FI. Linux | 🔒 | Linux packages signed | Sign packages and the AppImage | Each verification command in the guide passes |
| **V0.16.49** | 🔜 | FI. Linux | 🔧 | Wayland and X11 | Test window, tray, clipboard, drag and scaling on both | Known differences are listed with their way round |
| **V0.16.50** | 🔜 | FI. Linux | 🔧 | Tray without a tray | Keep the app reachable on desktops without one | Closing the window there says so and quits instead |
| **V0.16.51** | 🔜 | FI. Linux | 🔧 | Credentials without a keyring | Offer a passphrase-protected file when no secret service runs | Sign-in lasts across restarts on a minimal desktop |
| **V0.16.52** | 🔜 | FI. Linux | 🔧 | File links through the portal | Open and save through the desktop portal | A sandboxed app saves where the person chose |
| **V0.16.53** | 🔜 | FI. Linux | 🔧 | Right look in GTK and KDE | Follow the system theme, font size and cursor | The app does not stand out |
| **V0.16.54** | 🔜 | FI. Linux | 🔧 | Web view problems named | Detect missing or old WebKitGTK and known driver faults | The app says what to install or which switch helps |
| **V0.16.55** | 🔜 | FI. Linux | 🔧 | Old Linux named | State and test the oldest supported distributions | The oldest runs in CI |
| **V0.16.56** | 🔜 | FI. Linux | 🔧 | Service for a personal server | Offer the personal server as a user service without the window | A headless machine keeps its data reachable on itself |
| **V0.16.57** | 🔜 | FJ. Updates everywhere | ✨ | Update feed for macOS | Sign and list the macOS files in the feed | An installed app updates itself on both kinds of Mac |
| **V0.16.58** | 🔜 | FJ. Updates everywhere | ✨ | Update feed for Linux | Sign and list the AppImage in the feed; packages point to their manager | An AppImage updates itself |
| **V0.16.59** | 🔜 | FJ. Updates everywhere | ✨ | Update feed for Arm | List arm64 files for each system | Each machine takes its own build |
| **V0.16.60** | 🔜 | FJ. Updates everywhere | ✨ | Channels | Offer stable and preview channels | Moving back to stable waits for the next stable instead of downgrading |
| **V0.16.61** | 🔜 | FJ. Updates everywhere | 🔧 | Updates downloaded quietly | Download in the background, resume, and install when the person closes the app | Work is never interrupted |
| **V0.16.62** | 🔜 | FJ. Updates everywhere | 🔧 | A failed update goes back | Keep the previous version and return to it when the new one does not start | A broken test release leaves a working app |
| **V0.16.63** | 🔜 | FJ. Updates everywhere | 🔧 | Backup before an update | Back up the personal edition before its server changes version | The backup is named after both versions |
| **V0.16.64** | 🔜 | FJ. Updates everywhere | 🔧 | What changed, in the app | Show the notes of every version skipped | A person two versions behind sees both |
| **V0.16.65** | 🔜 | FJ. Updates everywhere | 🔧 | Updates by policy | Let IT turn updates off, choose a channel or name an internal feed | The setting is shown and cannot be changed by the person |
| **V0.16.66** | 🔜 | FJ. Updates everywhere | 🔧 | Smaller updates | Send only the changed part where the system allows it | The usual update is a fraction of the installer |
| **V0.16.67** | 🔜 | FJ. Updates everywhere | 🔧 | Update signing key rotation | Accept a new key signed by the old one | A test rotation updates an old app |
| **V0.16.68** | 🔜 | FJ. Updates everywhere | 📘 | Upgrade drill per system | Update from the two versions before on each system and record it | Work and settings stay on all of them |
| **V0.16.69** | 🔜 | FK. Part of the system | ✨ | Capture from anywhere | Open the capture box with a global shortcut a person can change | It opens over any program within half a second |
| **V0.16.70** | 🔜 | FK. Part of the system | ✨ | Capture the clipboard | Take text, a picture, a file or a link from the clipboard | Each becomes the right kind of evidence |
| **V0.16.71** | 🔜 | FK. Part of the system | ✨ | Capture part of the screen | Choose an area of the screen and keep it as a picture | The picture lands in the Inbox with its time |
| **V0.16.72** | 🔜 | FK. Part of the system | ✨ | Start with the computer | Offer to start in the tray at sign-in | It is off by default and removed by uninstalling |
| **V0.16.73** | 🔜 | FK. Part of the system | ✨ | Open files with RepoMemo | Offer the app for its accepted kinds without taking them over | *Open with* adds the file |
| **V0.16.74** | 🔜 | FK. Part of the system | ✨ | Drag out of the app | Drag a file from the app into a folder or a mail | The original is copied |
| **V0.16.75** | 🔜 | FK. Part of the system | ✨ | Several windows | Open a file, card, task or chat in its own window | Windows come back after a restart |
| **V0.16.76** | 🔜 | FK. Part of the system | ✨ | Links open in the app | Offer to open web links of the person's server in the app | The choice is remembered and can be undone |
| **V0.16.77** | 🔜 | FK. Part of the system | ✨ | Edit in the usual program | Open a file in its own program and keep the saved changes as a new version | A Word edit appears as a version with a note |
| **V0.16.78** | 🔜 | FK. Part of the system | ✨ | Watched folders | Keep chosen folders of the computer in step with a workspace | A saved file is searchable within a minute, and a deleted one is marked |
| **V0.16.79** | 🔜 | FK. Part of the system | 🔧 | Watched folders ask before much | Preview the first run and pause on a mass deletion | Emptying a folder does not empty the workspace |
| **V0.16.80** | 🔜 | FK. Part of the system | ✨ | Print and save as PDF | Print a file, card, answer or project from the app | The page is clean in both themes |
| **V0.16.81** | 🔜 | FK. Part of the system | 🔧 | Spelling in the system's languages | Turn on spell checking in notes and messages | The languages follow the system |
| **V0.16.82** | 🔜 | FK. Part of the system | 🔧 | Zoom and text size | Keep a person's zoom for the app | It applies to every window |
| **V0.16.83** | 🔜 | FK. Part of the system | 🔧 | Media keys and gestures | Support back and forward buttons and swipes | They act as in a browser |
| **V0.16.84** | 🔜 | FK. Part of the system | 🔧 | Power and network changes | Pause on sleep and continue after waking or changing network | No error toast appears after opening a laptop |
| **V0.16.85** | 🔜 | FK. Part of the system | ✨ | Focus and do not disturb | Respect the system's quiet mode | No notice is shown during it, and the bell still counts |
| **V0.16.86** | 🔜 | FL. Connected to a team | ✨ | Several servers | Keep more than one server with its own session and switch | Work of two teams never mixes |
| **V0.16.87** | 🔜 | FL. Connected to a team | ✨ | Work offline: reading | Keep chosen workspaces readable without the network | Files, cards and tasks open offline with their date |
| **V0.16.88** | 🔜 | FL. Connected to a team | ✨ | Work offline: writing | Queue notes, comments and task changes and send them later | A conflict shows both sides instead of overwriting |
| **V0.16.89** | 🔜 | FL. Connected to a team | 🔧 | Offline shown honestly | Say what is from the copy and what waits to be sent | Nobody mistakes an old copy for the current one |
| **V0.16.90** | 🔜 | FL. Connected to a team | 🔒 | Offline copy protected | Encrypt the copy with a key of the credential store and remove it on sign-out or removal | A removed member's copy goes at the next contact |
| **V0.16.91** | 🔜 | FL. Connected to a team | ✨ | Company certificates | Use the system's certificate store beside the file given today | A server behind a company authority works without a setting |
| **V0.16.92** | 🔜 | FL. Connected to a team | ✨ | Proxies | Use the system proxy, with sign-in where asked | The app works behind an authenticated proxy |
| **V0.16.93** | 🔜 | FL. Connected to a team | ✨ | Client certificates | Offer a client certificate from the system store when the server asks | A server requiring one accepts the app |
| **V0.16.94** | 🔜 | FL. Connected to a team | 🔧 | Server too old or new | Say which side to update and what still works | One version apart works; more says so |
| **V0.16.95** | 🔜 | FL. Connected to a team | 🔧 | Settings by policy | Read managed settings from the registry, a profile or `/etc` | IT sets server and updates on each system |
| **V0.16.96** | 🔜 | FL. Connected to a team | 🔧 | Diagnostics page | Show versions, web view, server reachability and logs with Copy | Support needs one screenshot less |
| **V0.16.97** | 🔜 | FL. Connected to a team | ✨ | Crash reports kept here | Keep the last crash with a button to copy it, sending nothing | A crash names its version and place |
| **V0.16.98** | 🔜 | FM. The server and console as programs | ✨ | Server package for Debian and Ubuntu | Build a `.deb` of the server with its service and configuration | `apt install` gives a running service |
| **V0.16.99** | 🔜 | FM. The server and console as programs | ✨ | Server package for Fedora and RHEL | Build an `.rpm` of the server | The same on RHEL-like systems with SELinux enforcing |
| **V0.16.100** | 🔜 | FM. The server and console as programs | ✨ | Server for macOS | Build a server archive and a launchd service | A Mac mini serves a small team |
| **V0.16.101** | 🔜 | FM. The server and console as programs | ✨ | Server for Windows on Arm | Build the archive and MSI for arm64 | The service runs on an arm64 machine |
| **V0.16.102** | 🔜 | FM. The server and console as programs | 🔧 | Service hardening on Linux | Tighten the systemd unit and record its score | The score improves and previews still work |
| **V0.16.103** | 🔜 | FM. The server and console as programs | 🔧 | Service account on Windows | Run under a virtual account with rights to its data only | The service cannot read a person's files |
| **V0.16.104** | 🔜 | FM. The server and console as programs | ✨ | Console as its own download | Publish `repomemo-console` for each system | An administrator installs it without the server |
| **V0.16.105** | 🔜 | FM. The server and console as programs | ✨ | Console shell completion | Generate completion for PowerShell, bash, zsh and fish | Tab completes commands and flags |
| **V0.16.106** | 🔜 | FM. The server and console as programs | ✨ | `repomemo` for people | Add a small command to sign in, add files, search and capture from a terminal | `repomemo add` and `repomemo search` work with a personal token |
| **V0.16.107** | 🔜 | FM. The server and console as programs | ✨ | Pipe into RepoMemo | Accept text from another program as a note | The output of `git log` becomes a note with a title |
| **V0.16.108** | 🔜 | FM. The server and console as programs | 🔧 | Images for both processors tested | Run the container tests on arm64 as on x64 | Both pass the first hour |
| **V0.16.109** | 🔜 | FM. The server and console as programs | 🔧 | Smaller images | Remove what the server does not use from its image | The size falls and the scan reports fewer packages |
| **V0.16.110** | 🔜 | FM. The server and console as programs | 🔧 | Images rebuilt for fixes | Rebuild and scan released images monthly | A fixed package reaches the last release's image |
| **V0.16.111** | 🔜 | FM. The server and console as programs | 🔧 | Repeatable builds | Build twice and compare | The server and web files are the same twice, or the difference is listed |
| **V0.16.112** | 🔜 | FM. The server and console as programs | ✨ | One-line installs, checked | Give a verified install command for each system | The script checks the signature before running anything |
| **V0.16.113** | 🔜 | FM. The server and console as programs | 🔧 | Uninstall of a server | Document and script the removal of service, files and accounts, keeping data | A before and after listing differs only by kept data |
| **V0.16.114** | 🔜 | FN. Tested on each | 📘 | Clean machine: Windows 11 x64 | Install, open, work, update and uninstall the Windows installer and portable copy, and write down what was seen | Each step has a result, a date and the file's hash |
| **V0.16.115** | 🔜 | FN. Tested on each | 📘 | Clean machine: Windows 11 arm64 | Install, open, work, update and uninstall the arm64 installer, and write down what was seen | Each step has a result, a date and the file's hash |
| **V0.16.116** | 🔜 | FN. Tested on each | 📘 | Clean machine: Windows 10 | Install, open, work, update and uninstall the Windows installer, and write down what was seen | Each step has a result, a date and the file's hash |
| **V0.16.117** | 🔜 | FN. Tested on each | 📘 | Clean machine: macOS on Apple silicon | Install, open, work, update and uninstall the disk image, and write down what was seen | Each step has a result, a date and the file's hash |
| **V0.16.118** | 🔜 | FN. Tested on each | 📘 | Clean machine: macOS on Intel | Install, open, work, update and uninstall the disk image, and write down what was seen | Each step has a result, a date and the file's hash |
| **V0.16.119** | 🔜 | FN. Tested on each | 📘 | Clean machine: Ubuntu 22.04 | Install, open, work, update and uninstall the `.deb` and AppImage, and write down what was seen | Each step has a result, a date and the file's hash |
| **V0.16.120** | 🔜 | FN. Tested on each | 📘 | Clean machine: Ubuntu 24.04 | Install, open, work, update and uninstall the `.deb` and AppImage, and write down what was seen | Each step has a result, a date and the file's hash |
| **V0.16.121** | 🔜 | FN. Tested on each | 📘 | Clean machine: Debian 13 | Install, open, work, update and uninstall the `.deb`, and write down what was seen | Each step has a result, a date and the file's hash |
| **V0.16.122** | 🔜 | FN. Tested on each | 📘 | Clean machine: Fedora | Install, open, work, update and uninstall the `.rpm`, and write down what was seen | Each step has a result, a date and the file's hash |
| **V0.16.123** | 🔜 | FN. Tested on each | 📘 | Clean machine: Linux arm64 | Install, open, work, update and uninstall the AppImage, and write down what was seen | Each step has a result, a date and the file's hash |
| **V0.16.124** | 🔜 | FN. Tested on each | 🔧 | Journeys through the desktop app | Drive the app's own window with the browser journeys on Windows and Linux | Sign-in, upload, search and capture pass in CI |
| **V0.16.125** | 🔜 | FN. Tested on each | 🔧 | Install tests on every change | Install and remove each package on its system in CI | A broken package never reaches a release |
| **V0.16.126** | 🔜 | FN. Tested on each | 🔧 | Personal edition's first run in CI | Start *On this computer* on each system and make a workspace | The three systems give the same result |
| **V0.16.127** | 🔜 | FN. Tested on each | 🔧 | Links and notifications tested | Open a `repomemo://` link and show a notice on each system in CI | Both arrive in the running app |
| **V0.16.128** | 🔜 | FN. Tested on each | 🔧 | Languages of the shell | Take the words of menus, tray and dialogs from the message catalogue | A French system shows French menus |
| **V0.16.129** | 🔜 | FN. Tested on each | 🔧 | Accessibility of the shell | Check that screen readers name the window, menus and tray on each system | The results are recorded with their versions |
| **V0.16.130** | 🔜 | FO. Personal edition on all three | 🔧 | Data folders by each system's rule | Use the usual places for data, logs and cache on macOS and Linux | Backups and the guide name them |
| **V0.16.131** | 🔜 | FO. Personal edition on all three | 🔧 | Lock and key on each system | Test app lock, sealed backups and the saved key on macOS and Linux | A backup of one system restores on another |
| **V0.16.132** | 🔜 | FO. Personal edition on all three | 🔧 | Document previews without Office | Find LibreOffice on each system and offer previews when present | The page says how to add it |
| **V0.16.133** | 🔜 | FO. Personal edition on all three | 🔧 | Local models found on each system | Look for Ollama, LM Studio and llama.cpp on macOS and Linux | *Use these* works on all three |
| **V0.16.134** | 🔜 | FO. Personal edition on all three | ✨ | Move between computers | Move everything to another computer with one file and the key | A Windows workspace opens on a Mac with the same links |
| **V0.16.135** | 🔜 | FO. Personal edition on all three | 🔧 | Two people, one computer | Keep each system account's data apart | A second account sees nothing of the first |
| **V0.16.136** | 🔜 | FO. Personal edition on all three | 🔧 | Disk nearly full | Warn and stop writing before the disk is full | The database is intact after filling the disk in a test |
| **V0.16.137** | 🔜 | FO. Personal edition on all three | 🔧 | Recovery when the server will not start | Offer logs, a check, the last backup and a copy of the data | A damaged database is recovered from the page |
| **V0.16.138** | 🔜 | FO. Personal edition on all three | 🔧 | Uninstall keeps or removes data | Ask on each system, with where the data is | Both answers do what they say |
| **V0.16.139** | 🔜 | FP. Built by CI, every time | 🔧 | Release build: the Windows installer and MSI | Build, sign when a key is set, install and start in the release workflow, and keep the result with the release | A broken file stops the release, and a pull request touching it runs the same job |
| **V0.16.140** | 🔜 | FP. Built by CI, every time | 🔧 | Release build: the Windows arm64 files | Build, sign when a key is set, install and start in the release workflow, and keep the result with the release | A broken file stops the release, and a pull request touching it runs the same job |
| **V0.16.141** | 🔜 | FP. Built by CI, every time | 🔧 | Release build: the portable copy | Build, sign when a key is set, install and start in the release workflow, and keep the result with the release | A broken file stops the release, and a pull request touching it runs the same job |
| **V0.16.142** | 🔜 | FP. Built by CI, every time | 🔧 | Release build: the macOS disk image | Build, sign when a key is set, install and start in the release workflow, and keep the result with the release | A broken file stops the release, and a pull request touching it runs the same job |
| **V0.16.143** | 🔜 | FP. Built by CI, every time | 🔧 | Release build: the AppImage for both processors | Build, sign when a key is set, install and start in the release workflow, and keep the result with the release | A broken file stops the release, and a pull request touching it runs the same job |
| **V0.16.144** | 🔜 | FP. Built by CI, every time | 🔧 | Release build: the `.deb` and `.rpm` packages | Build, sign when a key is set, install and start in the release workflow, and keep the result with the release | A broken file stops the release, and a pull request touching it runs the same job |
| **V0.16.145** | 🔜 | FP. Built by CI, every time | 🔧 | Release build: the Flatpak | Build, sign when a key is set, install and start in the release workflow, and keep the result with the release | A broken file stops the release, and a pull request touching it runs the same job |
| **V0.16.146** | 🔜 | FP. Built by CI, every time | 🔧 | Release build: the personal edition on each system | Build, sign when a key is set, install and start in the release workflow, and keep the result with the release | A broken file stops the release, and a pull request touching it runs the same job |
| **V0.16.147** | 🔜 | FP. Built by CI, every time | 🔧 | Release build: the server archives and packages | Build, sign when a key is set, install and start in the release workflow, and keep the result with the release | A broken file stops the release, and a pull request touching it runs the same job |
| **V0.16.148** | 🔜 | FP. Built by CI, every time | 🔧 | Release build: the console on each system | Build, sign when a key is set, install and start in the release workflow, and keep the result with the release | A broken file stops the release, and a pull request touching it runs the same job |
| **V0.16.149** | 🔜 | FQ. At home on each system | 🔧 | Menus where the system has them | Give macOS its menu bar and Windows and Linux theirs behind a key | Every item has the shortcut its system uses |
| **V0.16.150** | 🔜 | FQ. At home on each system | 🔧 | Right click everywhere it helps | Offer open, copy link, rename and move on files, tasks and cards | The menu matches the buttons and works from the keyboard |
| **V0.16.151** | 🔜 | FQ. At home on each system | 🔧 | Windows remembered | Restore size, place, screen and open workspace | A removed screen never hides the window |
| **V0.16.152** | 🔜 | FQ. At home on each system | 🔧 | Full screen and side by side | Work in full screen, split view and snap layouts | No control is cut at half a screen |
| **V0.16.153** | 🔜 | FQ. At home on each system | 🔧 | System file pickers | Use the system's dialogs with the last folder remembered | Several files and folders can be chosen at once |
| **V0.16.154** | 🔜 | FQ. At home on each system | 🔧 | Follows the system's look | Follow light, dark, accent and contrast settings as they change | A change shows without a restart |
| **V0.16.155** | 🔜 | FQ. At home on each system | 🔧 | Less motion, if asked | Follow the system's motion setting in the shell and the loading screen | Nothing moves that need not |
| **V0.16.156** | 🔜 | FQ. At home on each system | 🔧 | Right to left in the shell | Mirror the title bar, menus and tray in Arabic | Screens in Arabic are recorded on the three systems |
| **V0.16.157** | 🔜 | FQ. At home on each system | 🔧 | Touch and pen | Make targets and scrolling work by touch and accept ink as a picture | A tablet can do the core journey |
| **V0.16.158** | 🔜 | FQ. At home on each system | 🔧 | Drop folders, mail and links | Accept folders, messages and links dropped on the window | Each asks where it goes and shows progress |
| **V0.16.159** | 🔜 | FQ. At home on each system | 🔧 | Paste pictures and formatted text | Turn a pasted picture into a file and formatted text into Markdown | Paste from Word, Excel and a browser keeps its structure |
| **V0.16.160** | 🔜 | FQ. At home on each system | 🔧 | Copy that pastes well | Copy tables, code and citations as formatted and plain text | A table pastes as a table in Word and Excel |
| **V0.16.161** | 🔜 | FQ. At home on each system | 🔧 | Notifications grouped | Group by workspace and clear them when read elsewhere | Ten events make one notice |
| **V0.16.162** | 🔜 | FQ. At home on each system | 🔧 | Count on the icon | Show unread mentions on the taskbar, dock or launcher | It clears when read |
| **V0.16.163** | 🔜 | FQ. At home on each system | 🔧 | Lock the app | Lock after a time or on request with the system's own sign-in | A locked window shows no content |
| **V0.16.164** | 🔜 | FQ. At home on each system | 🔧 | Preview without opening | Show a file with the space key | The keyboard moves through a list with the preview open |
| **V0.16.165** | 🔜 | FQ. At home on each system | 🔧 | Downloads in their place | Save to the system's folder and show where | An interrupted download resumes or says so |
| **V0.16.166** | 🔜 | FQ. At home on each system | 🔧 | Help and shortcuts in the shell | Open help, shortcuts and the version from the system's usual places | F1 or its equal opens the right page |
| **V0.16.167** | 🔜 | FR. Safe on a person's computer | 🔧 | One app at a time | Bring the open window forward instead of starting twice | Two quick starts make one window |
| **V0.16.168** | 🔜 | FR. Safe on a person's computer | 🔧 | Port taken | Choose another port when one is in use and keep the app working | A second program on the port changes nothing visible |
| **V0.16.169** | 🔜 | FR. Safe on a person's computer | 🔧 | Sleep while working | Pause and resume indexing, uploads and answers over sleep | Nothing repeats and nothing is lost |
| **V0.16.170** | 🔜 | FR. Safe on a person's computer | 🔧 | Data in a synced folder | Warn when the data folder is inside OneDrive, iCloud, Dropbox or a network drive, and offer to move it | The database is never placed there without a clear yes |
| **V0.16.171** | 🔜 | FR. Safe on a person's computer | 🔧 | Data on another drive | Allow it and say what to do when the drive is missing | Plugging it back in goes on |
| **V0.16.172** | 🔜 | FR. Safe on a person's computer | 🔧 | Files held by other programs | Wait and retry when a scanner or editor holds a file | No import fails for a short lock |
| **V0.16.173** | 🔜 | FR. Safe on a person's computer | 🔧 | Clock wrong or changed | Survive a wrong clock and a change of time zone | Sessions, reminders and backups behave, or say why not |
| **V0.16.174** | 🔜 | FR. Safe on a person's computer | 🔧 | Data folder permissions | Create and check folders readable by their owner only on the three systems | Another account on the computer reads nothing |
| **V0.16.175** | 🔜 | FS. Many computers, one administrator | 🔧 | Windows policy templates | Publish ADMX files for the settings IT controls | A group policy sets the server and updates |
| **V0.16.176** | 🔜 | FS. Many computers, one administrator | 🔧 | macOS configuration profile | Publish a profile with the same settings | A managed Mac needs no first run |
| **V0.16.177** | 🔜 | FS. Many computers, one administrator | 🔧 | Linux policy file | Read the same settings from a system file | A person cannot change what it fixes |
| **V0.16.178** | 🔜 | FS. Many computers, one administrator | 🔧 | Silent install and removal | Document and test every switch | A script installs, checks and removes with exit codes |
| **V0.16.179** | 🔜 | FS. Many computers, one administrator | 🔧 | Pinned version | Hold a version or a channel by policy | A pinned computer updates only when told |
| **V0.16.180** | 🔜 | FS. Many computers, one administrator | 🔧 | Internal update source | Serve updates from a company's own address with the same signature check | A closed network updates without the internet |
| **V0.16.181** | 🔜 | FS. Many computers, one administrator | 🔧 | Terminal servers and virtual desktops | Test several people on one Windows server and a reset profile | Each has their own data and limits |
| **V0.16.182** | 🔜 | FS. Many computers, one administrator | 🔧 | Which version runs where | Show app versions seen by the server to its administrators | A list finds outdated ones without tracking people |
| **V0.16.183** | 🔜 | FS. Many computers, one administrator | 🔧 | Logs collected on request | Let a person send the app's log to their administrator after reading it | No content or key is in it |
| **V0.16.184** | 🔜 | FS. Many computers, one administrator | 🔧 | Preset server and sign-in | Open the company's server and its sign-in at first run | A new employee signs in with one click |
| **V0.16.185** | 🔜 | FT. The shell's own code | 🔧 | Every command checked | Validate the arguments of each command the page can call | A hostile page cannot read a file or open a program |
| **V0.16.186** | 🔜 | FT. The shell's own code | 🔒 | Least permissions for the page | List what each window may call and refuse the rest | The list is generated and reviewed in changes |
| **V0.16.187** | 🔜 | FT. The shell's own code | 🔒 | Links from outside | Test the app's own links with damaged and hostile values | None acts without a person's click |
| **V0.16.188** | 🔜 | FT. The shell's own code | 🔧 | Recovers from a dead page | Reload when the web view crashes and keep what was typed | A forced crash returns to the same place |
| **V0.16.189** | 🔜 | FT. The shell's own code | 🔧 | Shell kept current | Update Tauri and its plugins on a schedule with the tests of each system | No release ships with a known finding |
| **V0.16.190** | 🔜 | FT. The shell's own code | 🔧 | Differences between systems in one place | Keep each system's code behind one small interface | A new system file is found by its name |
| **V0.16.191** | 🔜 | FT. The shell's own code | 🔧 | Startup that explains itself | Log each step of a start with its time | A slow start names its cause |
| **V0.16.192** | 🔜 | FT. The shell's own code | 🔧 | Errors a person can act on | Give each failure of the shell a sentence and a next step | The troubleshooting page has each |
| **V0.16.193** | 🔜 | FT. The shell's own code | 🔧 | Shell tests on three systems | Run the shell's own tests on the three systems for every change | A failure on one stops the merge |
| **V0.16.194** | 🔜 | FT. The shell's own code | 🔧 | Settings file that survives | Write settings safely and recover from a damaged file | A cut during writing loses nothing |
| **V0.16.195** | 🔜 | FT. The shell's own code | 🔧 | Old settings carried over | Test settings and data of each earlier version in the new one | Nothing is asked again |
| **V0.16.196** | 🔜 | FT. The shell's own code | 🔧 | Size of the shell watched | Record installer and memory size by release | A growth of a tenth is explained |
| **V0.16.197** | 🔜 | FU. Closing | 📘 | Install guides per system | Write one page per system with pictures, verification and removal | A person who never saw RepoMemo installs it from the page |
| **V0.16.198** | 🔜 | FU. Closing | 🔒 | Security review of 0.16 | Review updates, signing, link handling, watched folders, offline copies and the local server on each system | No open high or medium finding |
| **V0.16.199** | 🔜 | FU. Closing | 📘 | Walkthrough of 0.16 | Tick or narrow each row on the machines of the exit | Every row is ✅ or narrowed with its reason |

## Decisions to agree before V0.16.1

| # | Decision | Options | Proposed |
|---|---|---|---|
| D1 | Who publishes | (a) the `repomemo` organization; (b) the maintainer's account with a move later | (a), if it is the maintainer's; an address in an installed app cannot be changed |
| D2 | Signing certificates | (a) buy Windows and Apple ones; (b) ship unsigned with checks written down | (a) before 1.0 for Windows and macOS; the rows work unsigned until then |
| D3 | Linux packages | (a) AppImage, `.deb`, `.rpm`; (b) also Flatpak and Snap | (a) plus Flatpak; Snap when someone asks |
| D4 | Oldest systems | (a) Windows 10, macOS 12, Ubuntu 22.04; (b) newer only | (a) |

## Verification and handoff

The checks of [CONTRIBUTING.md](../CONTRIBUTING.md) run on every row; a row that adds logic adds its test. A check that was not run is written as not run in the changelog. The line closes when its last track is done and the maintainer has ticked or narrowed each row; the [0.17 line](RELEASES_0.17.md) follows. A new stored field, kind or entity includes its migration in both dialects and its place in workspace archives in the same row. The order is a plan, not a calendar.
