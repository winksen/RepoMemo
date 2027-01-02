# RepoMemo releases: 0.15 (installed on Windows and Linux)

> **Current:** `V0.15.71` (2027-01-02) · **Next:** the first 🔜 row below

> **Theme:** One person or a team installs RepoMemo on Windows or Linux from published files, or from containers, and it updates and uninstalls properly · **Related:** [Roadmap](ROADMAP.md#the-lines-from-012-to-10) · [Plan to 1.0](plans/2026-12-23-road-to-1.0.md) · [Commit standard](../COMMIT_AND_RELEASE_BLUEPRINT.md)

**Why:** The personal edition exists only for Windows x64; only Windows has an update feed; a server has no `.deb` or `.rpm`; nothing is signed; and no release has ever been published with files for one person or a team.

**Status:** proposed on 2026-12-23 as 0.16, moved before speed and scale on 2026-12-31, and put real use before more features on 2027-01-02, after the [needs report](analysis/2027-01-01-market-needs-and-product-fit.md). One commit per row, named `v0.15.N Title`, in the order of the numbers. Read the code before building a row: if its *done when* already holds, mark it dropped and say so. Split a row that is too large and renumber only unshipped rows. Each built row sets the product version to its own number and updates the changelog, this index, the roadmap and the guides in the same commit.

**The first release (V0.15.0 to V0.15.70):** what is built already, the repair of CI, the personal edition for Windows and Linux, then the server for teams on Windows, on Linux and in containers.

**Next, in this order (V0.15.71 to V0.15.89):** JD. The first files out (V0.15.71) · JE. Coding agents, tried for real (V0.15.72 to V0.15.76) · JF. The first minutes (V0.15.77) · JG. Less on the screen (V0.15.78 to V0.15.81) · JH. The promise (V0.15.82) · JI. Five teams (V0.15.83 to V0.15.86) · JJ. What the pilots confirm (V0.15.87 to V0.15.89).

**Waiting for V0.15.86:** every row from V0.15.90 on, except one that fixes what blocks a pilot; such a row moves up. FF. Addresses and identity (V0.15.90 to V0.15.91) · FG. Windows (V0.15.92 to V0.15.109) · FI. Linux (V0.15.110 to V0.15.122) · FJ. Updates everywhere (V0.15.123 to V0.15.133) · FK. Part of the system (V0.15.134 to V0.15.150) · FL. Connected to a team (V0.15.151 to V0.15.161) · FM. The server and console as programs (V0.15.162 to V0.15.173) · FN. Tested on each (V0.15.174 to V0.15.189) · FO. Personal edition on all three (V0.15.190 to V0.15.198) · FP. Built by CI, every time (V0.15.199 to V0.15.207) · FQ. At home on each system (V0.15.208 to V0.15.225) · FR. Safe on a person's computer (V0.15.226 to V0.15.232) · FS. Many computers, one administrator (V0.15.233 to V0.15.241) · FT. The shell's own code (V0.15.242 to V0.15.250) · FH. macOS (V0.15.251 to V0.15.263) · FU. Closing (V0.15.264 to V0.15.265).

**Entry:** The maintainer has confirmed which account and domain publish releases (V0.15.1), since an installed app keeps the feed address it was built with.

**Exit:** On a clean Windows 11, Ubuntu, Fedora and Debian machine, the published files for one person and for a team install, open, update and uninstall, and each result is recorded. Five software teams have used it for two weeks, and what they showed has set the order of the lines that wait. macOS and Windows on Arm follow with their own rows.

**Scope control:** JJ is built only as far as the pilots confirm it. Reading Slack (V0.18.85) or live Confluence (V0.18.109 to V0.18.111) moves here only when a pilot asks for it. Windows and Linux on x64 first, the server also on arm64; macOS is out of the builds, the checks and the releases since V0.15.41, and its rows wait until the maintainer brings it back. One web client in one window; nothing is rewritten for a platform. Phones are 0.17's installable web app. Store listings need accounts only the maintainer can open.

**Type:** ✨ Feature · 🔧 Enhancement · 🐞 Fix · 🔒 Security · 📘 Update (docs, process, evidence, release).
**Status:** ✅ shipped (with date) · 🧪 built, not validated · 🔄 in progress · 🔜 planned.

## Every release

| Release | Status | Track | Type | Area | What changes | Done when |
|---|---|---|---|---|---|---|
| **V0.15.0** | 🧪 2026-12-31 | FF. Addresses and identity | 📘 | The line opens | Read this index against the code, drop rows that already hold, take the decisions below and record what the 0.14 line left | Every row still describes a gap in the code, and each decision has its date |
| **V0.15.1** | 🧪 2026-12-31 | FF. Addresses and identity | 🔒 | Published addresses (was V0.11.275) | Make update feeds, quick start, images and verification commands name the repository that makes the releases | Every address a person or an installed app follows belongs to the maintainer |
| **V0.15.2** | 🧪 2026-12-31 | FF. Addresses and identity | 🔧 | One place for the addresses | Read owner, feed and documentation addresses from one file in scripts, app and guides | A check fails when an address is written elsewhere |
| **V0.15.3** | 🧪 2026-12-31 | FH. macOS | 🔧 | Server ends with the app on macOS | Stop the server when the app ends in any way, as the Windows job does | Killing the app leaves no server |
| **V0.15.4** | 🧪 2026-12-31 | FT. The shell's own code | 🔧 | Settings file that survives | Write settings safely and recover from a damaged file | A cut during writing loses nothing |
| **V0.15.5** | 🧪 2026-12-31 | FR. Safe on a person's computer | 🔧 | Data folder permissions | Create and check folders readable by their owner only on the three systems | Another account on the computer reads nothing |
| **V0.15.6** | 🧪 2026-12-31 | FH. macOS | 🔧 | Old macOS named | State and check the oldest supported version | An older one shows a readable message |
| **V0.15.7** | 🧪 2026-12-31 | FG. Windows | 🔧 | Installer languages | Add French to the installer and its own messages | Windows in French installs in French |
| **V0.15.8** | 🧪 2026-12-31 | FF. Addresses and identity | 📘 | Files of a release, listed | List every file with its system, size and who it is for in one table the workflow fills | A person finds their file in one look |
| **V0.15.9** | 🧪 2026-12-31 | FL. Connected to a team | ✨ | Company certificates | Use the system's certificate store beside the file given today | A server behind a company authority works without a setting |
| **V0.15.10** | 🧪 2026-12-31 | FM. The server and console as programs | 🔧 | Uninstall of a server | Document and script the removal of service, files and accounts, keeping data | A before and after listing differs only by kept data |
| **V0.15.11** | 🧪 2026-12-31 | FT. The shell's own code | 🔧 | Shell tests on three systems | Run the shell's own tests on the three systems for every change | A failure on one stops the merge |
| **V0.15.12** | 🧪 2026-12-31 | FI. Linux | ✨ | `.rpm` package | Build and test an `.rpm` with its dependencies | It installs, opens and uninstalls on Fedora |
| **V0.15.13** | 🧪 2026-12-31 | FS. Many computers, one administrator | 🔧 | Linux policy file | Read the same settings from a system file | A person cannot change what it fixes |
| **V0.15.14** | 🧪 2026-12-31 | FI. Linux | ✨ | Linux on Arm: the server | Build the server archive for arm64 natively and test it | The archive starts on an arm64 runner |
| **V0.15.15** | 🧪 2026-12-31 | FM. The server and console as programs | ✨ | Console as its own download | Publish `repomemo-console` for each system | An administrator installs it without the server |
| **V0.15.16** | 🧪 2026-12-31 | FT. The shell's own code | 🔧 | Startup that explains itself | Log each step of a start with its time | A slow start names its cause |
| **V0.15.17** | 🧪 2026-12-31 | FI. Linux | 🐞 | Repository renamed while it syncs | Keep a name and rules changed during a sync instead of writing back those read when it began | A rename in the middle of a sync is still there after it |
| **V0.15.18** | 🧪 2026-12-31 | FG. Windows | 🐞 | Health check in one piece | Send the health question in one write, so that an answer that comes early is still read | The probe's test holds on Windows every time |
| **V0.15.19** | 🧪 2026-12-31 | FM. The server and console as programs | 🔒 | Web server without known faults | Build Caddy for the images with the fixed Go and libraries until its own release has them | The image scan finds nothing high or critical with a fix |
| **V0.15.20** | 🧪 2026-12-31 | FN. Tested on each | 🐞 | Checks that follow the product | Bring the API checks and the browser journeys to today's CAIRN connections, token scopes and mail | Both run through on a new server |
| **V0.15.21** | 🧪 2026-12-31 | FI. Linux | ✨ | Personal edition for Linux | Pack the server in the AppImage, `.deb` and `.rpm` | *On this computer* works on Ubuntu, Fedora and Debian |
| **V0.15.22** | 🧪 2026-12-31 | FP. Built by CI, every time | 🔧 | Release build: the personal edition on each system | Build, sign when a key is set, install and start in the release workflow, and keep the result with the release | A broken file stops the release, and a pull request touching it runs the same job |
| **V0.15.23** | 🧪 2026-12-31 | FJ. Updates everywhere | ✨ | Update feed for Linux | Sign and list the AppImage in the feed; packages point to their manager | An AppImage updates itself |
| **V0.15.24** | 🧪 2026-12-31 | FM. The server and console as programs | ✨ | Server package for Debian and Ubuntu | Build a `.deb` of the server with its service and configuration | `apt install` gives a running service |
| **V0.15.25** | 🧪 2026-12-31 | FM. The server and console as programs | 🔧 | Images for both processors tested | Run the container tests on arm64 as on x64 | Both pass the first hour |
| **V0.15.26** | 🧪 2026-12-31 | FP. Built by CI, every time | ✨ | Website told of a release | Have repomemo.com rebuild itself when a release is published, and offer every Windows and Linux file of the personal edition | A published release is on the download page without a hand |
| **V0.15.27** | 🧪 2026-12-31 | FU. Closing | 📘 | Install guides per system | Write one page per system with pictures, verification and removal | A person who never saw RepoMemo installs it from the page |
| **V0.15.28** | 🧪 2026-12-31 | FU. Closing | 📘 | Where the line stands | Record what the first release still needs and what was not checked | The list is short enough to act on |
| **V0.15.29** | 🧪 2026-12-31 | FP. Built by CI, every time | 🐞 | Checks reach their scripted model | Name the scripted model among the AI hosts the server may call, in both stacks of CI | The browser journeys and the CAIRN checks set up their model |
| **V0.15.30** | 🧪 2026-12-31 | FP. Built by CI, every time | 🐞 | Linux package is read | Unpack the .deb in the check of the Linux app instead of reading one file by a path it does not have | The Linux x64 job gets past the package check |
| **V0.15.31** | 🧪 2026-12-31 | FP. Built by CI, every time | 🔧 | Nothing is tested twice | Run the tests of a release once, end the run of an older push, save caches from main alone and measure the image cache weekly | A push runs each Rust and web test once per system |
| **V0.15.32** | 🧪 2026-12-31 | FP. Built by CI, every time | 🔧 | Images are built once | Build the server, web and proxy images in one job of CI and hand them to every job that runs them | The server image is built once for the stacks of a run |
| **V0.15.33** | 🧪 2026-12-31 | FP. Built by CI, every time | 🐞 | Journeys follow today's screens | Name the controls of the browser journeys as the web app names them now, and read the workspace's id from the API | The browser journeys walk from sign-in to the public page |
| **V0.15.34** | 🧪 2026-12-31 | FP. Built by CI, every time | 🔧 | Checks in three levels | Keep about ten checks on every push, and run everything for the label full-check, at night when main changed and on a tag | A push without the label runs the short set, and a tag drafts nothing until everything passes |
| **V0.15.35** | 🧪 2026-12-31 | FP. Built by CI, every time | 🔧 | One result, and updates are tried | Give CI one result that waits for every blocking job, and update an older installation in the full check | One required result covers every level, and an update that loses work or settings stops a release |
| **V0.15.36** | 🧪 2026-12-31 | FP. Built by CI, every time | 🐞 | CAIRN is set up before it is tried | Give the scripted model a brief to write, approve it in the API checks and the journeys, and keep CI's edge on the loopback | The API checks and the browser journeys get answers from CAIRN, and the stack starts on every runner |
| **V0.15.37** | 🧪 2026-12-31 | FP. Built by CI, every time | 🐞 | The refusals are reached | Make the standard user of the installers' refusal checks without a question | The refusal checks of the Windows installers run to their end |
| **V0.15.38** | 🧪 2026-12-31 | FP. Built by CI, every time | 🐞 | Ask keeps its sources | Give what a job cites to the answer of the loop, and bring CAIRN's checks to today's answers | An answer of Ask CAIRN shows the file it rests on |
| **V0.15.39** | 🧪 2026-12-31 | FP. Built by CI, every time | 🐞 | Milestones have their tab | Open the Milestones tab of a project in its browser journey | The journey of a milestone passes |
| **V0.15.40** | 🧪 2026-12-31 | FP. Built by CI, every time | 🐞 | The journeys publish | Turn public publishing on in the stack of the browser journeys | The last journey previews a public page |
| **V0.15.41** | 🧪 2026-12-31 | FP. Built by CI, every time | 🔧 | Windows and Linux only | Take macOS out of the builds, the checks and the releases | No job runs on macOS, and a rule refuses one |
| **V0.15.42** | 🧪 2026-12-31 | FP. Built by CI, every time | 🐞 | A finished sync is over | Let a connector sync again as soon as its last sync has ended | A sync asked for right after one that ended is not refused |
| **V0.15.43** | 🧪 2026-12-31 | FP. Built by CI, every time | 🐞 | The first test release | Repair what the first release build found: the update signature on Windows and the start of the server image | A release candidate leaves a draft |
| **V0.15.44** | 🧪 2026-12-31 | FP. Built by CI, every time | 🔧 | Four checks | Group CI into backend and frontend on every push, and Windows and Linux with Docker for the label full-check; run the rest at night and on a tag | A push starts two checks, the label adds the two of the systems, and a release still waits for everything |
| **V0.15.45** | 🧪 2026-12-31 | FP. Built by CI, every time | ✨ | The server drawn | Draw the front end, back end and database with their health on System › Overview, each opening its details, and set page titles higher | Each part opens its details and nothing sits between the title and the diagram |
| **V0.15.46** | 🧪 2026-12-31 | FP. Built by CI, every time | 🐞 | Quiet dialogs | Open a dialog without showing a tooltip and close every dialog with one animation | No tooltip shows on opening and no dialog blinks or empties on closing |
| **V0.15.47** | 🧪 2026-12-31 | FP. Built by CI, every time | 🔧 | Settings start at General | Open every settings area on General, list its screens flat, and keep the System search in view | /settings leads to /settings/general and no address has a level under its screen |
| **V0.15.48** | 🧪 2026-12-31 | FP. Built by CI, every time | 🔧 | Settings side by side | Outline settings blocks, widen the menu on its grey ground, fill the width and scroll menu and content apart | No block is filled, and the page does not scroll beside its content |
| **V0.15.49** | 🧪 2026-12-31 | FP. Built by CI, every time | 🔧 | What is read has a tab | Give Usage, Logs, Audit trail, AI usage and CAIRN Activity tabs of their own, out of Settings | No settings menu lists a page that only shows figures or events |
| **V0.15.50** | 🧪 2026-12-31 | FP. Built by CI, every time | 🔧 | Menus parted, settings found by name | Part the groups of a settings menu with a line, list what *Find a setting* matches under the field, and give Users its own tab in System | A setting is reached by typing its name |
| **V0.15.51** | 🧪 2026-12-31 | FP. Built by CI, every time | 🔧 | AI settings in one place | Move every AI setting of a workspace, an organization and the server into CAIRN administration, each person changing what their role allows | No AI setting is outside CAIRN administration and the profile |
| **V0.15.52** | 🧪 2026-12-31 | FP. Built by CI, every time | 🔧 | Administrators' tabs apart | Put the tabs only administrators reach at the end of the row behind an *Admin* tag, and open People and Activity as the other menus do | The administrators' tabs are told apart at a glance |
| **V0.15.53** | 🧪 2027-01-01 | FP. Built by CI, every time | 🔧 | Sections in a menu, to compare | Add *Tab menus* to the account menu: a workspace's tabs then carry their sections in a menu in place of the second row | Both styles can be tried on the same server |
| **V0.15.54** | 🧪 2027-01-01 | FP. Built by CI, every time | 🔧 | Overview charts joined | Join the two charts of a workspace's Overview as on the dashboard, and gather every part under 5% in *Other* | The ring's percentages never overlap |
| **V0.15.55** | 🧪 2027-01-01 | FP. Built by CI, every time | 🔧 | The ledger as a file browser | Lay the Evidence ledger out as a file browser, with compact cards | The ledger is moved through as a folder is |
| **V0.15.56** | 🧪 2027-01-01 | FP. Built by CI, every time | 🔧 | The ledger's buttons | Open the ledger's note and upload forms from its bar, and draw view and sort as buttons with a list | The ledger's page is its files |
| **V0.15.57** | 🧪 2027-01-01 | FP. Built by CI, every time | 🔧 | The ledger's count | Count everything under the open folder, repositories apart, and select from a menu | The count matches what the folder holds and picking moves no card |
| **V0.15.58** | 🧪 2027-01-01 | FP. Built by CI, every time | 🔧 | Linked folders planned | Write down the design and the build plan of linked folders | The design is approved before anything is built |
| **V0.15.59** | 🧪 2027-01-01 | FP. Built by CI, every time | 🔧 | Which files a linked folder gives | Let the indexing rules read a plain folder | A plain folder gives its files by its own rules |
| **V0.15.60** | 🧪 2027-01-01 | FP. Built by CI, every time | 🔧 | Reading a linked folder | List a folder on the server without changing it | A folder's files are listed, links not followed |
| **V0.15.61** | 🧪 2027-01-01 | FP. Built by CI, every time | 🔧 | Linking and syncing a folder | Link a folder to a workspace and keep it in step, without writing to it | A linked folder is indexed and follows the disk |
| **V0.15.62** | 🧪 2027-01-01 | FP. Built by CI, every time | 🔧 | Linking a folder over the API | Take a folder on the repository check and link routes | A folder is linked by those who may link a local repository |
| **V0.15.63** | 🧪 2027-01-01 | FP. Built by CI, every time | 🔧 | Link buttons in the ledger | Link a folder or a repository from the Evidence ledger | Both are linked from the ledger |
| **V0.15.64** | 🧪 2027-01-01 | FP. Built by CI, every time | 🔧 | Browsing a linked folder | Show linked folders in the Evidence ledger and browse them | A linked folder is a folder of the ledger |
| **V0.15.65** | 🧪 2027-01-01 | FP. Built by CI, every time | 🔧 | A linked folder's files are read-only | Offer no edit, delete or new version on a linked folder's file | The file's page matches what the server allows |
| **V0.15.66** | 🧪 2027-01-01 | FP. Built by CI, every time | 🔧 | A linked folder has no commits | Show no commit for a linked folder's files | Nothing passes a folder's fingerprint off as a commit |
| **V0.15.67** | 🧪 2027-01-01 | FP. Built by CI, every time | 🔧 | What a linked folder left out | Say which files a linked folder left out, and why | The left-out files are reported in the ledger |
| **V0.15.68** | 🧪 2027-01-01 | FP. Built by CI, every time | 🔧 | Linked folders in the guides | Describe linked folders in the user guide and the mindmaps | The guide and the mindmaps tell how a folder is linked and read |
| **V0.15.69** | 🧪 2027-01-01 | FP. Built by CI, every time | 🔧 | Linked folders counted apart | Count linked folders apart from repositories in the figures | No figure counts a folder as a repository |
| **V0.15.70** | 🧪 2027-01-01 | FP. Built by CI, every time | 🔧 | Plain words when something is off | Say in plain words why a link, a webhook or a mail is refused | No refusal in the app names a server setting |
| **V0.15.71** | 🧪 2027-01-02 | JD. The first files out | 📘 | First published pre-release | Tag and publish a pre-release from the workflow and download it back | Every file of the page matches `SHA256SUMS` and its attestation |
| **V0.15.72** | 🔜 | JE. Coding agents, tried for real | 🔧 | Agents: Claude Code | Connect Claude Code to the published server over MCP, let it search, read, recall and propose, and fix what differs | `docs/MCP.md` shows the configuration that worked, with the version of the client |
| **V0.15.73** | 🔜 | JE. Coding agents, tried for real | 🔧 | Agents: Cursor | Connect Cursor to the published server over MCP, let it search, read, recall and propose, and fix what differs | `docs/MCP.md` shows the configuration that worked, with the version of the client |
| **V0.15.74** | 🔜 | JE. Coding agents, tried for real | 🔧 | Agents: Codex | Connect Codex to the published server over MCP, let it search, read, recall and propose, and fix what differs | `docs/MCP.md` shows the configuration that worked, with the version of the client |
| **V0.15.75** | 🔜 | JE. Coding agents, tried for real | 🔧 | Agents told what is no longer true | Say on every card, decision and file an agent receives whether it is current, changed since or replaced, and by what | Asked about a replaced decision, each of the three clients answers with the newer one |
| **V0.15.76** | 🔜 | JE. Coding agents, tried for real | ✨ | Agents propose a decision | Add `propose_decision` beside `propose_memory` and `propose_note`, with the reason and the sources | It waits in the CAIRN inbox, and only a confirmed one appears under Decisions |
| **V0.15.77** | 🔜 | JF. The first minutes | 🔧 | Ask before the brief is approved | Let CAIRN answer while its brief waits for approval, and replace the second point of [ADR 0009](../docs/decisions/0009-cairn-learns-a-workspace-through-a-reviewed-brief.md) with a new record | A new workspace gives a cited answer with nothing approved, and an unapproved brief never reaches a prompt |
| **V0.15.78** | 🔜 | JG. Less on the screen | 🔧 | One switch for what is set aside | Add one server setting, off by default, that shows the parts set aside by the next two rows; their data, routes and archives stay | With the setting on, every part is back with its data |
| **V0.15.79** | 🔜 | JG. Less on the screen | 🔧 | Project management set aside | Hide milestones, updates, recurring tasks, workflow states, bulk changes, task views, CSV import and sub-tasks below the first level; keep a simple task linked to a file or a card | A task can be made, assigned and closed, and nothing else of it shows |
| **V0.15.80** | 🔜 | JG. Less on the screen | 🔧 | Template versions and public snapshots set aside | Hide the versions of organization templates and the publishing of snapshots | A page that is already public can still be found and taken back |
| **V0.15.81** | 🔜 | JG. Less on the screen | 🔧 | Five sections | Put a workspace under Sources, Search, Decisions and memory, Review, and Settings, after writing where each of today's fourteen sections goes | Every old address still opens, and nothing kept is without a place |
| **V0.15.82** | 🔜 | JH. The promise | 📘 | The README says what sets it apart | Open the README, PRODUCT.md and the launch text with decisions tied to their source and flagged when they stop being true | Each sentence is true of the published files, and the first screen says who it is for |
| **V0.15.83** | 🔜 | JI. Five teams | 📘 | Pilot plan (was V0.22.21) | Find five software teams of 5 to 50 people that use coding agents, and agree on tasks, consent, length and what is watched | The good and stop signs of the [needs report](analysis/2027-01-01-market-needs-and-product-fit.md#prove-it-before-building-more) are in it, and a team not found is said |
| **V0.15.84** | 🔜 | JI. Five teams | 🔧 | One company sign-in proven | Sign people in with the OpenID Connect provider a pilot uses, and write its guide while doing it | A person joins, signs in and is removed; if no pilot uses one, this row moves behind the pilots |
| **V0.15.85** | 🔜 | JI. Five teams | 🔧 | Pilot: five software teams (was V0.22.24) | Watch each team for two weeks on published files, with its own repository and agents, and ask whether *evidence* or *sources* is the clearer word | Each team has a result for every sign of the plan, and what blocked one is fixed |
| **V0.15.86** | 🔜 | JI. Five teams | 📘 | What the pilots changed | Decide what is deleted, brought back or built, and give the waiting lines their new order and numbers | Every waiting line has a decision with its date, and no number is skipped |
| **V0.15.87** | 🔜 | JJ. What the pilots confirm | ✨ | Decisions drafted from merged pull requests | Draft the decision, its reason, scope, people and day from a merged pull request, each tied to its source, for a person to edit or dismiss | A draft without a source for its reason is not offered, and nothing is saved before a person agrees |
| **V0.15.88** | 🔜 | JJ. What the pilots confirm | 🔧 | Drafts read, not waved through | Count on the server how many drafts are edited, kept as they are and dismissed | The three counts show in the workspace, with no name beside them |
| **V0.15.89** | 🔜 | JJ. What the pilots confirm | 🔧 | Decision files in the repository come first | Treat a decision file in a connected repository as the original, and add links, review and the *needs review* flag without a copy | A change in the repository shows here, and RepoMemo asks nobody to write it twice |
| **V0.15.90** | 🔜 | FF. Addresses and identity | ✨ | Feed address can move | Let the app follow one signed redirect of its feed to a new address | A test feed moves and the app keeps updating |
| **V0.15.91** | 🔜 | FF. Addresses and identity | ✨ | Download page picks the file | Suggest the file for the visitor's system with the others below | The suggestion is right on six systems |
| **V0.15.92** | 🔜 | FG. Windows | ✨ | Windows on Arm: the app | Build and test the app for arm64 | It installs and opens on an arm64 runner without emulation |
| **V0.15.93** | 🔜 | FG. Windows | ✨ | Windows on Arm: the personal edition | Build its server for arm64 and pack both | A first run on arm64 creates a workspace |
| **V0.15.94** | 🔜 | FG. Windows | 🔒 | Windows files signed | Sign programs, installers and scripts when the certificate is set, with a timestamp | Windows names the publisher and shows no warning after reputation builds |
| **V0.15.95** | 🔜 | FG. Windows | 🔧 | Installer keeps running apps safe | Ask to close the app and its server, then start it again after | An installation over an open app loses nothing |
| **V0.15.96** | 🔜 | FG. Windows | 🔧 | Repair and reinstall | Let the installer repair files without touching data | Deleted program files come back and work stays |
| **V0.15.97** | 🔜 | FG. Windows | 🔧 | Uninstaller leaves nothing | Remove shortcuts, link handlers, start entries and tasks; ask before data | A before and after listing differs only by kept data |
| **V0.15.98** | 🔜 | FG. Windows | 🔧 | Install for one person or everyone | Offer both where the person may, with the difference in one line | Both kinds update and uninstall |
| **V0.15.99** | 🔜 | FG. Windows | 🔧 | MSI for IT with settings | Accept server, name, updates and start options as MSI properties | An Intune deployment needs no file beside it |
| **V0.15.100** | 🔜 | FG. Windows | ✨ | winget package | Publish the app and the personal edition to winget from the release | `winget install` and `winget upgrade` work |
| **V0.15.101** | 🔜 | FG. Windows | ✨ | Microsoft Store package | Make the MSIX the store needs | The package passes the store's local checks |
| **V0.15.102** | 🔜 | FG. Windows | 🔧 | Web view checked before start | Say what to do when WebView2 is missing or broken, offline too | The offline installer works on a machine without a network |
| **V0.15.103** | 🔜 | FG. Windows | 🔧 | Sharp on mixed screens | Check scaling when moving between screens and at 125 to 300 percent | Text and icons stay sharp |
| **V0.15.104** | 🔜 | FG. Windows | 🔧 | Jump list and taskbar | Offer recent workspaces and Capture from the taskbar icon | A right click opens a workspace |
| **V0.15.105** | 🔜 | FG. Windows | ✨ | Send to and context menu | Add *Add to RepoMemo* to the menu of files and folders, chosen at install | A selected file lands in the Inbox |
| **V0.15.106** | 🔜 | FG. Windows | ✨ | Windows notifications with actions | Open, mark read and reply from a notification | The app acts without being brought to the front |
| **V0.15.107** | 🔜 | FG. Windows | 🔧 | Portable copy updates itself | Offer the new version of a portable copy in place | Data beside the program stays |
| **V0.15.108** | 🔜 | FG. Windows | 🔧 | Paths of any length and script | Test long paths, network drives, and names in Arabic and Chinese | The personal edition works in each |
| **V0.15.109** | 🔜 | FG. Windows | 🔧 | Antivirus friendly | Avoid patterns scanners dislike and record the scan of each release | A release has no detection on the day it ships |
| **V0.15.110** | dropped (built within V0.15.3, one change for both systems) | FI. Linux | 🔧 | Server ends with the app on Linux | Stop the server when the app ends in any way | Killing the app leaves no server |
| **V0.15.111** | 🔜 | FI. Linux | ✨ | Linux on Arm: the app | Build and test the app for arm64 | It opens on an arm64 runner |
| **V0.15.112** | 🔜 | FI. Linux | ✨ | Package repositories | Publish signed `apt` and `dnf` repositories | `apt upgrade` brings the next release |
| **V0.15.113** | 🔜 | FI. Linux | ✨ | Flatpak | Build a Flatpak with least permissions | It opens from the software centre and saves files through the portal |
| **V0.15.114** | 🔜 | FI. Linux | 🔒 | Linux packages signed | Sign packages and the AppImage | Each verification command in the guide passes |
| **V0.15.115** | 🔜 | FI. Linux | 🔧 | Wayland and X11 | Test window, tray, clipboard, drag and scaling on both | Known differences are listed with their way round |
| **V0.15.116** | 🔜 | FI. Linux | 🔧 | Tray without a tray | Keep the app reachable on desktops without one | Closing the window there says so and quits instead |
| **V0.15.117** | 🔜 | FI. Linux | 🔧 | Credentials without a keyring | Offer a passphrase-protected file when no secret service runs | Sign-in lasts across restarts on a minimal desktop |
| **V0.15.118** | 🔜 | FI. Linux | 🔧 | File links through the portal | Open and save through the desktop portal | A sandboxed app saves where the person chose |
| **V0.15.119** | 🔜 | FI. Linux | 🔧 | Right look in GTK and KDE | Follow the system theme, font size and cursor | The app does not stand out |
| **V0.15.120** | 🔜 | FI. Linux | 🔧 | Web view problems named | Detect missing or old WebKitGTK and known driver faults | The app says what to install or which switch helps |
| **V0.15.121** | 🔜 | FI. Linux | 🔧 | Old Linux named | State and test the oldest supported distributions | The oldest runs in CI |
| **V0.15.122** | 🔜 | FI. Linux | 🔧 | Service for a personal server | Offer the personal server as a user service without the window | A headless machine keeps its data reachable on itself |
| **V0.15.123** | 🔜 | FJ. Updates everywhere | ✨ | Update feed for macOS | Sign and list the macOS files in the feed | An installed app updates itself on both kinds of Mac |
| **V0.15.124** | 🔜 | FJ. Updates everywhere | ✨ | Update feed for Arm | List arm64 files for each system | Each machine takes its own build |
| **V0.15.125** | 🔜 | FJ. Updates everywhere | ✨ | Channels | Offer stable and preview channels | Moving back to stable waits for the next stable instead of downgrading |
| **V0.15.126** | 🔜 | FJ. Updates everywhere | 🔧 | Updates downloaded quietly | Download in the background, resume, and install when the person closes the app | Work is never interrupted |
| **V0.15.127** | 🔜 | FJ. Updates everywhere | 🔧 | A failed update goes back | Keep the previous version and return to it when the new one does not start | A broken test release leaves a working app |
| **V0.15.128** | 🔜 | FJ. Updates everywhere | 🔧 | Backup before an update | Back up the personal edition before its server changes version | The backup is named after both versions |
| **V0.15.129** | 🔜 | FJ. Updates everywhere | 🔧 | What changed, in the app | Show the notes of every version skipped | A person two versions behind sees both |
| **V0.15.130** | 🔜 | FJ. Updates everywhere | 🔧 | Updates by policy | Let IT turn updates off, choose a channel or name an internal feed | The setting is shown and cannot be changed by the person |
| **V0.15.131** | 🔜 | FJ. Updates everywhere | 🔧 | Smaller updates | Send only the changed part where the system allows it | The usual update is a fraction of the installer |
| **V0.15.132** | 🔜 | FJ. Updates everywhere | 🔧 | Update signing key rotation | Accept a new key signed by the old one | A test rotation updates an old app |
| **V0.15.133** | 🔜 | FJ. Updates everywhere | 📘 | Upgrade drill per system | Update from the two versions before on each system and record it | Work and settings stay on all of them |
| **V0.15.134** | 🔜 | FK. Part of the system | ✨ | Capture from anywhere | Open the capture box with a global shortcut a person can change | It opens over any program within half a second |
| **V0.15.135** | 🔜 | FK. Part of the system | ✨ | Capture the clipboard | Take text, a picture, a file or a link from the clipboard | Each becomes the right kind of evidence |
| **V0.15.136** | 🔜 | FK. Part of the system | ✨ | Capture part of the screen | Choose an area of the screen and keep it as a picture | The picture lands in the Inbox with its time |
| **V0.15.137** | 🔜 | FK. Part of the system | ✨ | Start with the computer | Offer to start in the tray at sign-in | It is off by default and removed by uninstalling |
| **V0.15.138** | 🔜 | FK. Part of the system | ✨ | Open files with RepoMemo | Offer the app for its accepted kinds without taking them over | *Open with* adds the file |
| **V0.15.139** | 🔜 | FK. Part of the system | ✨ | Drag out of the app | Drag a file from the app into a folder or a mail | The original is copied |
| **V0.15.140** | 🔜 | FK. Part of the system | ✨ | Several windows | Open a file, card, task or chat in its own window | Windows come back after a restart |
| **V0.15.141** | 🔜 | FK. Part of the system | ✨ | Links open in the app | Offer to open web links of the person's server in the app | The choice is remembered and can be undone |
| **V0.15.142** | 🔜 | FK. Part of the system | ✨ | Edit in the usual program | Open a file in its own program and keep the saved changes as a new version | A Word edit appears as a version with a note |
| **V0.15.143** | 🔜 | FK. Part of the system | ✨ | Watched folders | Keep chosen folders of the computer in step with a workspace | A saved file is searchable within a minute, and a deleted one is marked |
| **V0.15.144** | 🔜 | FK. Part of the system | 🔧 | Watched folders ask before much | Preview the first run and pause on a mass deletion | Emptying a folder does not empty the workspace |
| **V0.15.145** | 🔜 | FK. Part of the system | ✨ | Print and save as PDF | Print a file, card, answer or project from the app | The page is clean in both themes |
| **V0.15.146** | 🔜 | FK. Part of the system | 🔧 | Spelling in the system's languages | Turn on spell checking in notes and messages | The languages follow the system |
| **V0.15.147** | 🔜 | FK. Part of the system | 🔧 | Zoom and text size | Keep a person's zoom for the app | It applies to every window |
| **V0.15.148** | 🔜 | FK. Part of the system | 🔧 | Media keys and gestures | Support back and forward buttons and swipes | They act as in a browser |
| **V0.15.149** | 🔜 | FK. Part of the system | 🔧 | Power and network changes | Pause on sleep and continue after waking or changing network | No error toast appears after opening a laptop |
| **V0.15.150** | 🔜 | FK. Part of the system | ✨ | Focus and do not disturb | Respect the system's quiet mode | No notice is shown during it, and the bell still counts |
| **V0.15.151** | 🔜 | FL. Connected to a team | ✨ | Several servers | Keep more than one server with its own session and switch | Work of two teams never mixes |
| **V0.15.152** | 🔜 | FL. Connected to a team | ✨ | Work offline: reading | Keep chosen workspaces readable without the network | Files, cards and tasks open offline with their date |
| **V0.15.153** | 🔜 | FL. Connected to a team | ✨ | Work offline: writing | Queue notes, comments and task changes and send them later | A conflict shows both sides instead of overwriting |
| **V0.15.154** | 🔜 | FL. Connected to a team | 🔧 | Offline shown honestly | Say what is from the copy and what waits to be sent | Nobody mistakes an old copy for the current one |
| **V0.15.155** | 🔜 | FL. Connected to a team | 🔒 | Offline copy protected | Encrypt the copy with a key of the credential store and remove it on sign-out or removal | A removed member's copy goes at the next contact |
| **V0.15.156** | 🔜 | FL. Connected to a team | ✨ | Proxies | Use the system proxy, with sign-in where asked | The app works behind an authenticated proxy |
| **V0.15.157** | 🔜 | FL. Connected to a team | ✨ | Client certificates | Offer a client certificate from the system store when the server asks | A server requiring one accepts the app |
| **V0.15.158** | 🔜 | FL. Connected to a team | 🔧 | Server too old or new | Say which side to update and what still works | One version apart works; more says so |
| **V0.15.159** | 🔜 | FL. Connected to a team | 🔧 | Settings by policy | Read managed settings from the registry, a profile or `/etc` | IT sets server and updates on each system |
| **V0.15.160** | 🔜 | FL. Connected to a team | 🔧 | Diagnostics page | Show versions, web view, server reachability and logs with Copy | Support needs one screenshot less |
| **V0.15.161** | 🔜 | FL. Connected to a team | ✨ | Crash reports kept here | Keep the last crash with a button to copy it, sending nothing | A crash names its version and place |
| **V0.15.162** | 🔜 | FM. The server and console as programs | ✨ | Server package for Fedora and RHEL | Try the `.rpm` built since V0.15.24 as a service on RHEL-like systems | The same on RHEL-like systems with SELinux enforcing |
| **V0.15.163** | 🔜 | FM. The server and console as programs | ✨ | Server for macOS | Build a server archive and a launchd service | A Mac mini serves a small team |
| **V0.15.164** | 🔜 | FM. The server and console as programs | ✨ | Server for Windows on Arm | Build the archive and MSI for arm64 | The service runs on an arm64 machine |
| **V0.15.165** | 🔜 | FM. The server and console as programs | 🔧 | Service hardening on Linux | Tighten the systemd unit and record its score | The score improves and previews still work |
| **V0.15.166** | 🔜 | FM. The server and console as programs | 🔧 | Service account on Windows | Run under a virtual account with rights to its data only | The service cannot read a person's files |
| **V0.15.167** | 🔜 | FM. The server and console as programs | ✨ | Console shell completion | Generate completion for PowerShell, bash, zsh and fish | Tab completes commands and flags |
| **V0.15.168** | 🔜 | FM. The server and console as programs | ✨ | `repomemo` for people | Add a small command to sign in, add files, search and capture from a terminal | `repomemo add` and `repomemo search` work with a personal token |
| **V0.15.169** | 🔜 | FM. The server and console as programs | ✨ | Pipe into RepoMemo | Accept text from another program as a note | The output of `git log` becomes a note with a title |
| **V0.15.170** | 🔜 | FM. The server and console as programs | 🔧 | Smaller images | Remove what the server does not use from its image | The size falls and the scan reports fewer packages |
| **V0.15.171** | 🔜 | FM. The server and console as programs | 🔧 | Images rebuilt for fixes | Rebuild and scan released images monthly | A fixed package reaches the last release's image |
| **V0.15.172** | 🔜 | FM. The server and console as programs | 🔧 | Repeatable builds | Build twice and compare | The server and web files are the same twice, or the difference is listed |
| **V0.15.173** | 🔜 | FM. The server and console as programs | ✨ | One-line installs, checked | Give a verified install command for each system | The script checks the signature before running anything |
| **V0.15.174** | 🔜 | FN. Tested on each | 📘 | Clean machine: Windows 11 x64 | Install, open, work, update and uninstall the Windows installer and portable copy, and write down what was seen | Each step has a result, a date and the file's hash |
| **V0.15.175** | 🔜 | FN. Tested on each | 📘 | Clean machine: Windows 11 arm64 | Install, open, work, update and uninstall the arm64 installer, and write down what was seen | Each step has a result, a date and the file's hash |
| **V0.15.176** | 🔜 | FN. Tested on each | 📘 | Clean machine: Windows 10 | Install, open, work, update and uninstall the Windows installer, and write down what was seen | Each step has a result, a date and the file's hash |
| **V0.15.177** | 🔜 | FN. Tested on each | 📘 | Clean machine: macOS on Apple silicon | Install, open, work, update and uninstall the disk image, and write down what was seen | Each step has a result, a date and the file's hash |
| **V0.15.178** | 🔜 | FN. Tested on each | 📘 | Clean machine: macOS on Intel | Install, open, work, update and uninstall the disk image, and write down what was seen | Each step has a result, a date and the file's hash |
| **V0.15.179** | 🔜 | FN. Tested on each | 📘 | Clean machine: Ubuntu 22.04 | Install, open, work, update and uninstall the `.deb` and AppImage, and write down what was seen | Each step has a result, a date and the file's hash |
| **V0.15.180** | 🔜 | FN. Tested on each | 📘 | Clean machine: Ubuntu 24.04 | Install, open, work, update and uninstall the `.deb` and AppImage, and write down what was seen | Each step has a result, a date and the file's hash |
| **V0.15.181** | 🔜 | FN. Tested on each | 📘 | Clean machine: Debian 13 | Install, open, work, update and uninstall the `.deb`, and write down what was seen | Each step has a result, a date and the file's hash |
| **V0.15.182** | 🔜 | FN. Tested on each | 📘 | Clean machine: Fedora | Install, open, work, update and uninstall the `.rpm`, and write down what was seen | Each step has a result, a date and the file's hash |
| **V0.15.183** | 🔜 | FN. Tested on each | 📘 | Clean machine: Linux arm64 | Install, open, work, update and uninstall the AppImage, and write down what was seen | Each step has a result, a date and the file's hash |
| **V0.15.184** | 🔜 | FN. Tested on each | 🔧 | Journeys through the desktop app | Drive the app's own window with the browser journeys on Windows and Linux | Sign-in, upload, search and capture pass in CI |
| **V0.15.185** | 🔜 | FN. Tested on each | 🔧 | Install tests on every change | Install and remove each package on its system in CI | A broken package never reaches a release |
| **V0.15.186** | 🔜 | FN. Tested on each | 🔧 | Personal edition's first run in CI | Start *On this computer* on each system and make a workspace | The three systems give the same result |
| **V0.15.187** | 🔜 | FN. Tested on each | 🔧 | Links and notifications tested | Open a `repomemo://` link and show a notice on each system in CI | Both arrive in the running app |
| **V0.15.188** | 🔜 | FN. Tested on each | 🔧 | Languages of the shell | Take the words of menus, tray and dialogs from the message catalogue | A French system shows French menus |
| **V0.15.189** | 🔜 | FN. Tested on each | 🔧 | Accessibility of the shell | Check that screen readers name the window, menus and tray on each system | The results are recorded with their versions |
| **V0.15.190** | 🔜 | FO. Personal edition on all three | 🔧 | Data folders by each system's rule | Use the usual places for data, logs and cache on macOS and Linux | Backups and the guide name them |
| **V0.15.191** | 🔜 | FO. Personal edition on all three | 🔧 | Lock and key on each system | Test app lock, sealed backups and the saved key on macOS and Linux | A backup of one system restores on another |
| **V0.15.192** | 🔜 | FO. Personal edition on all three | 🔧 | Document previews without Office | Find LibreOffice on each system and offer previews when present | The page says how to add it |
| **V0.15.193** | 🔜 | FO. Personal edition on all three | 🔧 | Local models found on each system | Look for Ollama, LM Studio and llama.cpp on macOS and Linux | *Use these* works on all three |
| **V0.15.194** | 🔜 | FO. Personal edition on all three | ✨ | Move between computers | Move everything to another computer with one file and the key | A Windows workspace opens on a Mac with the same links |
| **V0.15.195** | 🔜 | FO. Personal edition on all three | 🔧 | Two people, one computer | Keep each system account's data apart | A second account sees nothing of the first |
| **V0.15.196** | 🔜 | FO. Personal edition on all three | 🔧 | Disk nearly full | Warn and stop writing before the disk is full | The database is intact after filling the disk in a test |
| **V0.15.197** | 🔜 | FO. Personal edition on all three | 🔧 | Recovery when the server will not start | Offer logs, a check, the last backup and a copy of the data | A damaged database is recovered from the page |
| **V0.15.198** | 🔜 | FO. Personal edition on all three | 🔧 | Uninstall keeps or removes data | Ask on each system, with where the data is | Both answers do what they say |
| **V0.15.199** | 🔜 | FP. Built by CI, every time | 🔧 | Release build: the Windows installer and MSI | Build, sign when a key is set, install and start in the release workflow, and keep the result with the release | A broken file stops the release, and a pull request touching it runs the same job |
| **V0.15.200** | 🔜 | FP. Built by CI, every time | 🔧 | Release build: the Windows arm64 files | Build, sign when a key is set, install and start in the release workflow, and keep the result with the release | A broken file stops the release, and a pull request touching it runs the same job |
| **V0.15.201** | 🔜 | FP. Built by CI, every time | 🔧 | Release build: the portable copy | Build, sign when a key is set, install and start in the release workflow, and keep the result with the release | A broken file stops the release, and a pull request touching it runs the same job |
| **V0.15.202** | dropped (already holds: the macOS workflow builds, signs when it can, opens the app and keeps the `.dmg`, on pull requests too) | FP. Built by CI, every time | 🔧 | Release build: the macOS disk image | Build, sign when a key is set, install and start in the release workflow, and keep the result with the release | A broken file stops the release, and a pull request touching it runs the same job |
| **V0.15.203** | 🔜 | FP. Built by CI, every time | 🔧 | Release build: the AppImage for both processors | Build, sign when a key is set, install and start in the release workflow, and keep the result with the release | A broken file stops the release, and a pull request touching it runs the same job |
| **V0.15.204** | 🔜 | FP. Built by CI, every time | 🔧 | Release build: the `.deb` and `.rpm` packages | Build, sign when a key is set, install and start in the release workflow, and keep the result with the release | A broken file stops the release, and a pull request touching it runs the same job |
| **V0.15.205** | 🔜 | FP. Built by CI, every time | 🔧 | Release build: the Flatpak | Build, sign when a key is set, install and start in the release workflow, and keep the result with the release | A broken file stops the release, and a pull request touching it runs the same job |
| **V0.15.206** | 🔜 | FP. Built by CI, every time | 🔧 | Release build: the server archives and packages | Build, sign when a key is set, install and start in the release workflow, and keep the result with the release | A broken file stops the release, and a pull request touching it runs the same job |
| **V0.15.207** | 🔜 | FP. Built by CI, every time | 🔧 | Release build: the console on each system | Build, sign when a key is set, install and start in the release workflow, and keep the result with the release | A broken file stops the release, and a pull request touching it runs the same job |
| **V0.15.208** | 🔜 | FQ. At home on each system | 🔧 | Menus where the system has them | Give macOS its menu bar and Windows and Linux theirs behind a key | Every item has the shortcut its system uses |
| **V0.15.209** | 🔜 | FQ. At home on each system | 🔧 | Right click everywhere it helps | Offer open, copy link, rename and move on files, tasks and cards | The menu matches the buttons and works from the keyboard |
| **V0.15.210** | 🔜 | FQ. At home on each system | 🔧 | Windows remembered | Restore size, place, screen and open workspace | A removed screen never hides the window |
| **V0.15.211** | 🔜 | FQ. At home on each system | 🔧 | Full screen and side by side | Work in full screen, split view and snap layouts | No control is cut at half a screen |
| **V0.15.212** | 🔜 | FQ. At home on each system | 🔧 | System file pickers | Use the system's dialogs with the last folder remembered | Several files and folders can be chosen at once |
| **V0.15.213** | 🔜 | FQ. At home on each system | 🔧 | Follows the system's look | Follow light, dark, accent and contrast settings as they change | A change shows without a restart |
| **V0.15.214** | 🔜 | FQ. At home on each system | 🔧 | Less motion, if asked | Follow the system's motion setting in the shell and the loading screen | Nothing moves that need not |
| **V0.15.215** | 🔜 | FQ. At home on each system | 🔧 | Right to left in the shell | Mirror the title bar, menus and tray in Arabic | Screens in Arabic are recorded on the three systems |
| **V0.15.216** | 🔜 | FQ. At home on each system | 🔧 | Touch and pen | Make targets and scrolling work by touch and accept ink as a picture | A tablet can do the core journey |
| **V0.15.217** | 🔜 | FQ. At home on each system | 🔧 | Drop folders, mail and links | Accept folders, messages and links dropped on the window | Each asks where it goes and shows progress |
| **V0.15.218** | 🔜 | FQ. At home on each system | 🔧 | Paste pictures and formatted text | Turn a pasted picture into a file and formatted text into Markdown | Paste from Word, Excel and a browser keeps its structure |
| **V0.15.219** | 🔜 | FQ. At home on each system | 🔧 | Copy that pastes well | Copy tables, code and citations as formatted and plain text | A table pastes as a table in Word and Excel |
| **V0.15.220** | 🔜 | FQ. At home on each system | 🔧 | Notifications grouped | Group by workspace and clear them when read elsewhere | Ten events make one notice |
| **V0.15.221** | 🔜 | FQ. At home on each system | 🔧 | Count on the icon | Show unread mentions on the taskbar, dock or launcher | It clears when read |
| **V0.15.222** | 🔜 | FQ. At home on each system | 🔧 | Lock the app | Lock after a time or on request with the system's own sign-in | A locked window shows no content |
| **V0.15.223** | 🔜 | FQ. At home on each system | 🔧 | Preview without opening | Show a file with the space key | The keyboard moves through a list with the preview open |
| **V0.15.224** | 🔜 | FQ. At home on each system | 🔧 | Downloads in their place | Save to the system's folder and show where | An interrupted download resumes or says so |
| **V0.15.225** | 🔜 | FQ. At home on each system | 🔧 | Help and shortcuts in the shell | Open help, shortcuts and the version from the system's usual places | F1 or its equal opens the right page |
| **V0.15.226** | dropped (already holds: the single-instance plugin brings the first window forward, V0.4.51) | FR. Safe on a person's computer | 🔧 | One app at a time | Bring the open window forward instead of starting twice | Two quick starts make one window |
| **V0.15.227** | dropped (already holds: the server takes a free port of the system at every start, V0.11.251) | FR. Safe on a person's computer | 🔧 | Port taken | Choose another port when one is in use and keep the app working | A second program on the port changes nothing visible |
| **V0.15.228** | 🔜 | FR. Safe on a person's computer | 🔧 | Sleep while working | Pause and resume indexing, uploads and answers over sleep | Nothing repeats and nothing is lost |
| **V0.15.229** | 🔜 | FR. Safe on a person's computer | 🔧 | Data in a synced folder | Warn when the data folder is inside OneDrive, iCloud, Dropbox or a network drive, and offer to move it | The database is never placed there without a clear yes |
| **V0.15.230** | 🔜 | FR. Safe on a person's computer | 🔧 | Data on another drive | Allow it and say what to do when the drive is missing | Plugging it back in goes on |
| **V0.15.231** | 🔜 | FR. Safe on a person's computer | 🔧 | Files held by other programs | Wait and retry when a scanner or editor holds a file | No import fails for a short lock |
| **V0.15.232** | 🔜 | FR. Safe on a person's computer | 🔧 | Clock wrong or changed | Survive a wrong clock and a change of time zone | Sessions, reminders and backups behave, or say why not |
| **V0.15.233** | 🔜 | FS. Many computers, one administrator | 🔧 | Windows policy templates | Publish ADMX files for the settings IT controls | A group policy sets the server and updates |
| **V0.15.234** | 🔜 | FS. Many computers, one administrator | 🔧 | macOS configuration profile | Publish a profile with the same settings | A managed Mac needs no first run |
| **V0.15.235** | 🔜 | FS. Many computers, one administrator | 🔧 | Silent install and removal | Document and test every switch | A script installs, checks and removes with exit codes |
| **V0.15.236** | 🔜 | FS. Many computers, one administrator | 🔧 | Pinned version | Hold a version or a channel by policy | A pinned computer updates only when told |
| **V0.15.237** | dropped (already holds: `updates` in `repomemo-desktop.json` names a company feed and its key, V0.4.56) | FS. Many computers, one administrator | 🔧 | Internal update source | Serve updates from a company's own address with the same signature check | A closed network updates without the internet |
| **V0.15.238** | 🔜 | FS. Many computers, one administrator | 🔧 | Terminal servers and virtual desktops | Test several people on one Windows server and a reset profile | Each has their own data and limits |
| **V0.15.239** | 🔜 | FS. Many computers, one administrator | 🔧 | Which version runs where | Show app versions seen by the server to its administrators | A list finds outdated ones without tracking people |
| **V0.15.240** | 🔜 | FS. Many computers, one administrator | 🔧 | Logs collected on request | Let a person send the app's log to their administrator after reading it | No content or key is in it |
| **V0.15.241** | 🔜 | FS. Many computers, one administrator | 🔧 | Preset server and sign-in | Open the company's server and its sign-in at first run | A new employee signs in with one click |
| **V0.15.242** | 🔜 | FT. The shell's own code | 🔧 | Every command checked | Validate the arguments of each command the page can call | A hostile page cannot read a file or open a program |
| **V0.15.243** | 🔜 | FT. The shell's own code | 🔒 | Least permissions for the page | List what each window may call and refuse the rest | The list is generated and reviewed in changes |
| **V0.15.244** | dropped (already holds: `deeplink.rs` refuses hostile links and tests them; a link is opened by a person's click) | FT. The shell's own code | 🔒 | Links from outside | Test the app's own links with damaged and hostile values | None acts without a person's click |
| **V0.15.245** | 🔜 | FT. The shell's own code | 🔧 | Recovers from a dead page | Reload when the web view crashes and keep what was typed | A forced crash returns to the same place |
| **V0.15.246** | 🔜 | FT. The shell's own code | 🔧 | Shell kept current | Update Tauri and its plugins on a schedule with the tests of each system | No release ships with a known finding |
| **V0.15.247** | 🔜 | FT. The shell's own code | 🔧 | Differences between systems in one place | Keep each system's code behind one small interface | A new system file is found by its name |
| **V0.15.248** | 🔜 | FT. The shell's own code | 🔧 | Errors a person can act on | Give each failure of the shell a sentence and a next step | The troubleshooting page has each |
| **V0.15.249** | 🔜 | FT. The shell's own code | 🔧 | Old settings carried over | Test settings and data of each earlier version in the new one | Nothing is asked again |
| **V0.15.250** | 🔜 | FT. The shell's own code | 🔧 | Size of the shell watched | Record installer and memory size by release | A growth of a tenth is explained |
| **V0.15.251** | 🔜 | FH. macOS | ✨ | Personal edition for macOS | Pack the server as a sidecar in a universal app | *On this computer* works on Intel and Apple silicon |
| **V0.15.252** | 🔜 | FH. macOS | 🔒 | macOS files signed and notarized | Sign with the hardened runtime and staple the ticket when the account is set | A downloaded app opens without a warning |
| **V0.15.253** | 🔜 | FH. macOS | 🔧 | Least entitlements | Ask only for the entitlements used, each with its reason | The signed app lists no unexplained one |
| **V0.15.254** | 🔜 | FH. macOS | ✨ | Menu bar and shortcuts | Give the app the usual menus with working shortcuts and About | Copy, close, minimise and full screen work as in other apps |
| **V0.15.255** | 🔜 | FH. macOS | ✨ | Menu bar item | Show Open, Capture and Quit from the menu bar in the personal edition | Closing the window keeps capture one click away |
| **V0.15.256** | 🔜 | FH. macOS | ✨ | Services and share menu | Accept text and files from other apps' share menu | A selection in another app becomes a note |
| **V0.15.257** | 🔜 | FH. macOS | 🔧 | Dock badge and bounce | Show the unread count and nothing else | The badge follows the bell |
| **V0.15.258** | 🔜 | FH. macOS | 🔧 | Keychain asked once | Keep one entry with the right access group | An update never asks for the keychain password again |
| **V0.15.259** | 🔜 | FH. macOS | ✨ | Homebrew cask | Publish casks for the app and the personal edition | `brew install` and `brew upgrade` work |
| **V0.15.260** | 🔜 | FH. macOS | 🔧 | Sandbox of files explained | Handle folders macOS protects with a clear request | Refusing access breaks nothing else |
| **V0.15.261** | 🔜 | FH. macOS | 🔧 | Moves itself to Applications | Offer to move when opened from the disk image | Updates work after it |
| **V0.15.262** | 🔜 | FH. macOS | 🔧 | Windows and spaces | Restore size, screen and full screen | The window opens where it was left, on a screen that exists |
| **V0.15.263** | 🔜 | FH. macOS | 🔧 | Uninstall on macOS | Offer *Remove my data* and document removing the app | Nothing is left after both |
| **V0.15.264** | 🔜 | FU. Closing | 🔒 | Security review of 0.15 | Review updates, signing, link handling, watched folders, offline copies and the local server on each system | No open high or medium finding |
| **V0.15.265** | 🔜 | FU. Closing | 📘 | Walkthrough of 0.15 | Tick or narrow each row on the machines of the exit | Every row is ✅ or narrowed with its reason |

## Taken on 2026-12-31 without the maintainer, to review

The first rows were built overnight, with no questions. Each choice can be undone while the work is unpushed.

| # | Taken | Why | To undo |
|---|---|---|---|
| T1 | This line became 0.15, and speed and scale became 0.16, on the local branch `line/0.15` | The maintainer asked for it on 2026-12-31; `main` was red, and GATE-1 lets only its repair land there | — |
| T2 | D1: the releases belong to `winksen/RepoMemo` | It is where this repository lives and where repomemo.com reads its downloads; the `RepoMemo` organization holds only the website | Change `release-addresses.json` (V0.15.2) before the first published build |
| T3 | D2: unsigned until certificates exist; signing stays wired | Certificates are bought by a person | Set the secrets |
| T4 | D3: AppImage, `.deb`, `.rpm`, then Flatpak | As proposed | Edit D3 |
| T5 | D4: Windows 10, macOS 12, Ubuntu 22.04 | As proposed | Edit D4 |
| T6 | Rows that need an account, a certificate or a clean machine stay 🔜 | They cannot be done or checked from here | — |

| T7 | The server's `.rpm` is built with its `.deb` (V0.15.24), ahead of its own row (V0.15.162) | Both come from one script | Drop the `.rpm` from `deploy/direct/package-linux.sh` |
| T8 | The Linux files are built on Ubuntu 22.04, the server's archives too | A program built on 24.04 does not start on Debian 12 or Ubuntu 22.04 | Name another runner in the workflows |
| T9 | The personal edition and the app without a server are one Linux package, `repo-memo`: installing one replaces the other | Both put the same program in the same place, as on Windows | Give the personal edition a product name of its own |
| T10 | repomemo.com looks for a release every hour, and a published release can start it at once | The second needs a token only the maintainer can make | Edit `pages.yml` in RepoMemo-Site |

**What 0.14 left:** its open rows stay in the [0.14 index](RELEASES_0.14.md).

## Agreed on 2027-01-02

The maintainer agreed to these from the [needs report](analysis/2027-01-01-market-needs-and-product-fit.md), element by element.

| # | Agreed | Where |
|---|---|---|
| A1 | A published pre-release comes before any other row | V0.15.71 |
| A2 | First for software teams of 5 to 50 people who use coding agents and keep their knowledge on their own server | V0.15.82, V0.15.83 |
| A3 | Most of project management, template versions and public snapshots are hidden, then deleted if no pilot misses them | V0.15.78 to V0.15.80, V0.15.86 |
| A4 | The 0.17 line leaves 1.0; the 0.18 and 0.19 lines are parked | Each index |
| A5 | The rest of 0.14 and 0.15, and the lines 0.16 and 0.20 to 0.22, wait for the pilots | V0.15.86 |

**Still open:** whether CAIRN's routines, playbooks, shared chats, personal memory and moving of files by chat are hidden too. The report proposes it; they stay visible until the maintainer decides.

## Before the first published release

Written on 2026-12-31 at V0.15.28. In this order:

1. **A green CI run** (GATE-1). V0.15.17 to V0.15.20 repair what CI found on `main`. Open: *Edge with supplied certificates* once found port
   443 taken on its runner, with no cause found.
2. **A draft first.** The tag `v<version>`, with no suffix, builds everything and leaves a draft, and pushes no image. A build that fails is
   repaired in the next version, which gets its own tag. The server packages, the personal edition
   for Linux and the tries of V0.15.22 to V0.15.25 have never run: expect a repair or two. Nothing of them was built on the maintainer's
   machine either.
3. **The update key, before the first file anyone installs:** the secret `TAURI_SIGNING_PRIVATE_KEY` (and its password) and the variable
   `REPOMEMO_UPDATE_PUBKEY`. An app built without the key never looks for updates, so its owner has to install the next one by hand. Both were set on 2026-12-31.
4. **The website's token** (`SITE_WORKFLOW_TOKEN`), and the commit v0.1.18 of RepoMemo-Site pushed.
5. **By hand, on a real desktop:** *On this computer* on Windows, Ubuntu and Fedora (a keyring and a tray are needed, which a container has
   not), and a server `.rpm` with SELinux enforcing.
6. **Publish.** The images are built and pushed only then, so `docker compose pull` finds them some time after the page is up. Then make the
   four packages public on GitHub: they start private, and the quick start cannot pull them until they are.

Not needed for it: certificates (D2). Without them Windows warns, and the guides say what to do.

## Decisions to agree before V0.15.1

| # | Decision | Options | Proposed |
|---|---|---|---|
| D1 | Who publishes | (a) the `repomemo` organization; (b) the maintainer's account with a move later | (a), if it is the maintainer's; an address in an installed app cannot be changed |
| D2 | Signing certificates | (a) buy Windows and Apple ones; (b) ship unsigned with checks written down | (a) before 1.0 for Windows and macOS; the rows work unsigned until then |
| D3 | Linux packages | (a) AppImage, `.deb`, `.rpm`; (b) also Flatpak and Snap | (a) plus Flatpak; Snap when someone asks |
| D4 | Oldest systems | (a) Windows 10, macOS 12, Ubuntu 22.04; (b) newer only | (a) |

## Verification and handoff

The checks of [CONTRIBUTING.md](../CONTRIBUTING.md) run on every row; a row that adds logic adds its test. A check that was not run is written as not run in the changelog. The line closes when its last track is done and the maintainer has ticked or narrowed each row; V0.15.86 says which line follows. A new stored field, kind or entity includes its migration in both dialects and its place in workspace archives in the same row. The order is a plan, not a calendar.
