# RepoMemo: Functional Mindmap

> **Audience:** product owners, new teammates, and anyone who needs to know *what RepoMemo does* without reading code.
> **Companion:** [TECHNICAL_MINDMAP.md](TECHNICAL_MINDMAP.md) covers *how* it works, for engineers. [ROADMAP.md](ROADMAP.md) covers what has shipped and what comes next.
> **Scope:** reflects the code at `V0.15.71` (2027-01-02). Aligned on 2026-10-13. The shared **web app + API** is the primary product surface. The desktop app, a window onto a server, is described briefly in [§12](#12-desktop-app).

## V0.15.51 — AI settings in one place.

- Everything about AI is in CAIRN administration. *Workspaces* holds a workspace's models, AI policy, use and daily limit, and opens to its owners and administrators; organization settings keep no AI screen. Old links lead there.

## V0.14 — Search and indexing, the later releases

- **V0.14.121** Search results are used by keyboard: move, open, preview (**P**) and copy the citation (**C**).
- **V0.14.122** Each file type, language and source filter shows how many files it would give (best 100, by words).
- **V0.14.123** Search results are sorted by relevance, last change or name, kept in the address.
- **V0.14.124** An empty search box offers the person's recent and frequent searches (90 days), which they can clear.
- **V0.14.125** A saved search can alert a person, at most once a day, about changed files that match.
- **V0.14.126** Search results are exported as CSV or Markdown with links.
- **V0.14.127** Chosen search results are verified, labelled, moved or added to a task, previewed first and undoable.
- **V0.14.128** A file's page finds words inside it, counted and highlighted, with previous and next.
- **V0.14.129** The search across workspaces covers symbols, tasks, projects and chats too.
- **V0.14.130** A search can start from a passage or a pasted text.
- **V0.14.131** Every search result shows at least one marked reason, other endings and glossary names included.
- **V0.14.132** A repository sync indexes READMEs, documents and recently changed files first.
- **V0.14.133** Several branches of one repository are followed, each a source named with its branch.
- **V0.14.134** Repository tags and their changes are evidence.
- **V0.14.135** A repository's wiki is followed as a source.
- **V0.14.136** Merged pull and merge requests keep their changed lines.
- **V0.14.137** A large tracker is read through in successive syncs from its cursor.
- **V0.14.138** Issues deleted at GitHub, GitLab or Jira stop being found.
- **V0.14.139** The knowledge map shows index state by source and top folder and names the weakest.
- **V0.14.140** A repository file over the size limit can be indexed anyway, one by one.
- **V0.14.141** Folders and patterns can be left out of any workspace's index.
- **V0.14.142** An indexer upgrade reads again only the formats it changed.
- **V0.14.143** Administrators see the searches that found nothing, aggregated and anonymous.
- **V0.14.144** An unanswered search can become a task that says what was asked.
- **V0.14.145** Administrators see searches and the share that found nothing by week.
- **V0.14.146** A search request answered with a file becomes a test question.
- **V0.14.147** Tables preview as a sortable, filterable grid loaded as it is scrolled.
- **V0.14.148** A search result opens its file with the passage marked, and a PDF at its page.
- **V0.14.149** Source files preview with numbered, linkable, coloured lines.
- **V0.14.150** Notebooks preview cell by cell with their saved outputs.
- **V0.14.151** Mermaid flowcharts and draw.io files preview as drawings without running anything.
- **V0.14.153** Pictures zoom, turn and step through their folder by keyboard.
- **V0.14.154** Sound and video are kept as evidence, played with their transcript and found by name.
- **V0.14.155** Recordings are transcribed by a local program when one is set, and found by what was said.
- **V0.14.156** ZIP archives are kept, listed without unpacking and their readable files previewed.
- **V0.14.157** A preview that cannot be made says why and offers the original.
- **V0.14.158** A script's search reads the same typed filters as the page.
- **V0.14.159** MCP lists decisions and gives a file's digest.
- **V0.14.160** CAIRN is told to search again differently when it finds little.
- **V0.14.161** An answer's search steps show filters and counts and can be repeated.
- **V0.14.162** A search result is sized to the model's window.
- **V0.14.163** CAIRN answers totals and counts from stored tables, citing the rows.
- **V0.14.164** CAIRN compares two documents clause by clause with citations.
- **V0.14.165** A hundred evaluation cases with a floor per group.
- **V0.14.166** A search guide with examples; the API reads the page's kind names.
- **V0.14.167** The 0.14 line was reviewed; no high or medium finding is left open.
- **V0.14.168** The 0.14 line is built and waits for its walkthrough.

## V0.12 — What the data foundations line added

- **PostgreSQL.** A new environment chooses SQLite, one file and still the default, or a PostgreSQL 15 or later database, with *Test connection*. A server moves from one to the other with one command, and backups and restores work on both. [Guide](../docs/POSTGRESQL.md).
- **Files elsewhere.** The files can live in an S3-compatible bucket. On disk they are compressed, and a large upload goes on where it broke off.
- **Data that stays right.** Once a day the server compares its records with each other and with the stored files, and reports or repairs what does not fit.
- **For programs.** Accounts of their own, a change feed, live events, webhook events for every kind of record with a [catalogue](../docs/WEBHOOK_EVENTS.md), `Idempotency-Key`, paged lists, an OpenAPI file, and TypeScript and Python clients. [Guide](../docs/API.md).
- **A server that explains itself.** *System › Overview* draws the front end, back end and database with their health, each opening its details (the slow statements under the database), and lists what needs attention, *System › Jobs* what the server does by itself, and *System › Settings* where each setting comes from. A support bundle, a settings file, metrics, traces, a dashboard and alert rules are there for operators.
- **What it does not do:** several servers on one database (0.16), and `pgvector`.

## V0.11.82 — Background AI counts under CAIRN.

- Search vectors and image descriptions count (as estimated tokens) in the organization's monthly CAIRN token budget and show under Usage; a spent budget pauses them and leaves search to keywords.

Checks: `cargo check` with tests and clippy pass (two unused imports in `agent.rs` were there before); `npm run typecheck` and the routes, types, migrations, version and docs checks pass. Tests were not run, the migration was not applied to a database and nothing was looked at in the app.

## V0.11.81 — Job switches hold outside a chat.

- Turning off a CAIRN job also refuses the API route that does the same work.

Checks: `cargo check` with tests, clippy and the version and docs checks pass. The new assertion compiles; tests were not run.

## V0.11.80 — AI limits are set with CAIRN.

- Every server-wide AI limit is changed on the CAIRN administration's Overview; System settings points there. CAIRN administrators can change the request limits too.

Checks: `cargo check` with tests, `npm run typecheck`, and the routes, version and docs checks pass. Tests were not run and nothing was looked at in the app.

## V0.11.79 — Repository summaries are a CAIRN job.

- CAIRN has a *Summarize a repository* job; the repository page uses it, and a summary is saved only when confirmed.

Checks: `cargo check` with tests and clippy pass (two unused imports in `agent.rs` were there before); `npm run typecheck`, `types:generate`, the routes, version and docs checks pass. `templates:check` reports the three findings in `TemplateArt.tsx` it already did. Tests were not run and nothing was looked at in the app.

## V0.11.78 — Ask and the AI overview run as CAIRN chats.

- Ask your evidence opens a new CAIRN chat; the AI workspace overview's *Brief me with CAIRN* starts it in a panel at the bottom right (V0.11.86), which can be minimized to a CAIRN button and continued on CAIRN's page with *Open in CAIRN*; the pages keep no answer boxes.

Checks: `npm run typecheck` and the routes, version and docs checks pass. Web tests were not run and nothing was looked at in the app.

## V0.11.77 — The AI and CAIRN panel uses its width.

- The panel's fields and limits sit side by side in titled blocks, and the model table shows every column.

Checks: `npm run typecheck` and the version and docs checks pass; `styles:check` reports what it did before. Nothing was looked at in the app.

## V0.11.76 — The Danger zone is a list of rows.

- Each action of the *Danger zone* is a row with its button on the right.

Checks: `npm run typecheck` and the version and docs checks pass. Nothing was looked at in the app.

## V0.11.75 — People & Activity is pinned beside Settings.

- Administrators find *People & Activity* and *Settings* as icons at the right end of the tab row.

Checks: `npm run typecheck` and the version and docs checks pass. The web tests were updated and not run.

## V0.11.74 — A workspace can be emptied and kept.

- The owner empties a workspace for good, after typing its name, and may download its archive first. Members and settings stay.

Checks: `cargo check --tests` and clippy for the server and storage crates, `npm run typecheck`, the route and docs checks pass, and the deletes were run against the migrated schema with no data. No test was run and nothing was tried in the app.

## V0.11.73 — A workspace can be archived and restored.

- The owner archives a workspace: it moves under *Archived*, everyone reads it, nobody changes it and its background work stops until it is restored.

Checks: `cargo check --tests` and clippy for the server and storage crates, `npm run typecheck`, the route and docs checks pass; clippy still reports the two unused imports in `crates/api`. No test was run and nothing was tried in the app.

## V0.11.72 — Critical workspace actions are confirmed by typing the workspace's name.

- The owner hands a workspace over from *Danger zone*; deleting and handing over wait until `organization/workspace` is typed.

Checks: `npm run typecheck` and `npm run version:check` pass. The web test added was not run; `styles:check` fails as it did at V0.11.68.

## V0.11.71 — The owner's actions are a Danger zone panel.

- Renaming and deleting a workspace sit in a *Danger zone* panel at the bottom of *Settings*, for the owner only.

Checks: `npm run typecheck` and `npm run version:check` pass. No web test was run; `styles:check` fails as it did at V0.11.68.

## V0.11.70 — A workspace's AI settings are one panel.

- *Settings* groups everything about AI and CAIRN in one panel under Customization, AI use and its limit included.

Checks: `npm run typecheck` and `npm run version:check` pass. The web test added was not run; `styles:check` fails as it did at V0.11.68.

## V0.11.69 — Settings is pinned to the right of the workspace tabs.

- Owners and administrators find Settings as an icon at the right end of the tab row; it never moves under *More*.

Checks: `npm run typecheck` and `npm run version:check` pass. The web tests were updated and not run; `styles:check` fails as it did at V0.11.68.

## V0.11.68 — The 0.11 release candidate is recorded, with what stands between it and sign-off.

- No change to the product. A record names the candidate, what upgrading brings and what is still owed; the troubleshooting page lists the vector precision error.

Checks: Static checks only; the candidate is not approved.

## V0.11.67 — The polish line has an evidence record and the guide says what the line did not do.

- The sample workspace uses the default template. The user guide no longer says there is no two-step requirement or no organization template, and lists the smaller gaps of the polish line.

Checks: Static checks only; the walkthrough is owed.

## V0.11.66 — The 0.11 security review is recorded and its two findings are fixed.

- The CAIRN inbox count covers only workspaces the person may still read, and the dialog that ends a signed-in device says how long that device keeps access.

Checks: Reviewed by reading; compile and type checks only.

## V0.11.65 — Browser journeys are written to run in CI against the server image.

- No change to the product: CI has an advisory job that walks the main journeys in a browser against the server image, with a scripted AI provider. It has not been seen to run yet.

Checks: Syntax and container checks only; the journeys have never been run.

## V0.11.64 — Stylesheets are named for what they style, and rules nothing uses are gone.

- No intended visible change: stylesheets are named for what they style and unused rules are removed.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.63 — The three largest hand-written modules are split.

- No visible change: the server's system administration, CAIRN's loop and the storage engine are each in several smaller files.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.62 — The server's routes are declared by area.

- No visible change: the server's routes are declared in one module for each area instead of one long function.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.61 — The web client's data types build on the ones generated from the server.

- No visible change: the client's shapes of server data now come from the generated types, so a change on the server shows up when the client is checked.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.60 — The command palette and the settings panels read through the query cache.

- Settings panels and the command palette's file and memory search share the query cache: what was read before shows at once and is refreshed, and the same search is not sent twice.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.59 — The getting-started checklist offers a sample workspace to try, deletable in one step.

- *Try a sample workspace* on the getting-started checklist makes a workspace named *Sample: …* from the software engineering template, with three Markdown files, a verified memory card and a project with a milestone and three tasks. It needs no AI and can be deleted in one step.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.58 — CAIRN's steps and finished answer are announced once to screen readers.

- With a screen reader, CAIRN announces each step it takes in one line and the finished answer once, instead of reading the thread as it changes.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.57 — A keyboard shortcuts sheet opens with ? or from the account menu.

- Pressing `?` outside a text field, or *Keyboard shortcuts* in the account menu, lists the app's shortcuts by area.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.56 — The theme can follow the operating system.

- The account menu offers *Light*, *Dark* and *System*. System follows the operating system's setting as it changes; the sun and moon button in the top bar still switches between light and dark.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.55 — A CAIRN answer can be copied with its sources or exported as Markdown.

- Under each CAIRN answer, *Copy* takes the text with the sources it cites, and *Export as Markdown* saves a file whose citations link to the files, with each source's review state.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.54 — CAIRN's thread follows new content only while you are at the bottom, with Jump to latest otherwise.

- Reading earlier messages is no longer interrupted by new ones: the chat follows only while you are at its end, and otherwise shows *Jump to latest* with how many are new. Sending a message takes you to the end.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.53 — Files can be dropped on the Evidence tab, a folder or CAIRN's message box to upload them.

- Dragging files over the Evidence or Documents tab, a folder in the file browser or CAIRN's message box shows a drop zone; dropping uploads them with the same filters, size limit and progress as choosing them. A viewer sees no drop zone.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.52 — Meaning search's in-memory vectors can be held in half precision, off by default.

- An operator can ask for the in-memory copies of passage vectors in half precision, which holds about twice the passages in the same memory. It is off by default until its effect on results has been measured on the evaluation set.

Checks: cargo check; test added, not run; overlap not measured

## V0.11.51 — Resting on a link, tab or file fetches the page's first read ahead of the click.

- Pointing at or tabbing to a workspace, a workspace tab, a file or a task link for a moment fetches what that page shows first. Nothing is fetched ahead on touch screens or for the knowledge map and other heavy views.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.50 — Quick changes show at once and roll back with a message if refused.

- Changing a task's status, priority or assignee, ticking a checklist step, marking notifications read, saving a file's lifecycle state, snoozing a review item and renaming a chat show immediately. If the server refuses, the old value returns and a toast says why.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.49 — The web app's files are cached with ETags and served precompressed.

- Reloading the app transfers less: an unchanged file is answered with *not modified*, and scripts and stylesheets are sent in their compressed form to browsers that take it.

Checks: cargo check and typecheck; test added, not run; no build

## V0.11.48 — CI builds the web client and holds its first load to a recorded budget.

- Nothing changes for a person using the product. A change that makes the first load more than 5% heavier now fails the build checks unless the new figure is recorded with it.

Checks: script test and typecheck pass; no build made, budget not recorded

## V0.11.47 — The signed-in pages and CAIRN are loaded when first opened, not with the first load.

- The first load holds the sign-in and the shell; the dashboard, workspace, file, memory, task and project pages, organizations, profile, notifications and CAIRN are fetched when first opened, showing a placeholder meanwhile.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.46 — A browser's tabs share one set of event streams through a leader tab.

- However many tabs of one account are open in a browser, one of them holds the event streams and passes what arrives to the others; when it closes another takes over, and every tab reloads what it shows in case something was missed.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.45 — Notifications and finished CAIRN runs are pushed on a per-account event stream.

- While signed in, the web client holds one event stream for the account. A new notification (a mention, an assignment, an outside agent's proposal) updates the bell, My work and the CAIRN inbox at once; a finished CAIRN run refreshes the chat list. While the stream is down these are polled as before.

Checks: cargo check and typecheck; tests added, not run

## V0.11.44 — CAIRN's chats are listed from one paged request across the person's workspaces.

- The CAIRN page and its chat rail load every chat of the person, in the workspaces they may read, with one paged request instead of one per workspace.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.43 — When a run has read a file, recording a correction waits for the person's confirmation.

- A correction given in a request that read any file is offered as *Keep this correction* and recorded only when the person confirms it. Without a file read, it is kept as before; content from outside the workspace still refuses it.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.42 — Each event routine runs at most twelve times a day, and its chat says so when it stops.

- A routine on files indexed or marked outdated runs at most 12 times a day (UTC), besides the 15-minute spacing. At the limit its chat and a notification say so once, and what changes after is looked at together the next day.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.41 — Replies written with personal memory are marked, and sharing a chat says how many it holds.

- A CAIRN reply written with the person's personal memory in front of the model carries a note that it may restate their preferences. Before a chat is shared, the owner is told how many of its replies do and can stop.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.40 — CAIRN's upkeep lists unanswered questions as a count and shared words, never what a person typed.

- A weekly upkeep finding for a question nobody got an answer to now says how many times it was asked and the words it is about. It does not show anybody's question.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.39 — Isolation headers on the API and the web files.

- The API's answers and the web files carry `Permissions-Policy` (camera, microphone, geolocation, payment and USB off), `Cross-Origin-Opener-Policy: same-origin` and `Cross-Origin-Resource-Policy: same-site`; signed file links stay loadable cross-origin so the desktop app can show files.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.38 — The audit trail is chained by hash, can be checked from the console and System > Audit, and the export carries the hashes.

- Each system audit event is sealed with the hash of the one before it. *Check the chain* on System › Audit, and `audit verify` in the console, walk it and name the first event that was changed or the place one is missing. The export has `prev_hash` and `hash` columns.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.37 — A person can list their signed-in sessions in Profile and end one.

- Profile has *Signed-in devices*: each session with when it was last renewed and when it lapses, this browser marked, and *End* for the others. Ending one signs out that device only, at its next renewal; nobody can end another person's session.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.36 — Console history and CAIRN's memory are kept per account and removed at sign-out.

- The system console's command history, CAIRN's last chat in each workspace and the workspace CAIRN was last used in are kept under the signed-in account and removed when it signs out, so the next person on the browser sees none of them.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.35 — The web client keeps the access token in memory and renews it from the cookie on reload.

- No access token is written to browser storage. Reloading the page renews it from the sign-in cookie before anything is loaded, and signing out in one tab still ends the others.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.34 — Passwords made of a common word, the product's name or one's own name are refused.

- At registration, password change and invitation acceptance a password made of a common word followed by digits or marks (such as password1234), containing the product's name or a part of the person's name of four letters or more is refused, as the well-known passwords and the email already were.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.33 — Two-step sign-in can be required of administrators or everyone, with seven days to set it up.

- A system setting (*Require two-step sign-in*: nobody, administrators or everyone; nobody by default) covers accounts. A covered person without it is told at sign-in how many days are left (seven, from when the requirement was set or their account was made); after that the app shows only the setup and the server refuses every other route with `mfa_enrolment_required`. A covered person cannot turn two-step sign-in off, and System › Users and the console's `users list` show who has not set it up.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.32 — Webhook and chat sends connect only to the addresses that were checked, with their clients reused.

- A name that answers a forbidden address after the check is never connected to: the send uses exactly the addresses that were resolved and checked.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.31 — The routine form offers daily and monthly schedules as well as weekly.

- A CAIRN routine can be made to run every day, every week on a chosen weekday or every month on a chosen day (1 to 28), besides when files are indexed or marked outdated.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.30 — A Wrong answer button under CAIRN's replies records a correction, and Review with CAIRN starts from the review queue.

- Under each CAIRN answer, *Wrong answer* opens a short form whose text is sent in the chat as a correction, kept as the person's own record until someone reviews it. In the review queue, a file has *Review with CAIRN*, which opens a new chat that gathers what changed around that file.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.29 — The CAIRN inbox is pinned at the top of the chats with its pending count, and the owner is notified of a new proposal.

- While proposals from an outside agent wait, the CAIRN chat list pins *CAIRN inbox* at the top with how many wait (and the workspace when there are several). The owner also gets a notification for each new proposal. Nothing applies until the owner confirms it in the chat.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.28 — A verified file can be published with a preview of the public page, and publications listed, republished and withdrawn.

- A file's page has *Public page* for administrators: *Publish a snapshot* shows exactly the text that would be public and what was taken out, then publishes that text. Settings has *Public pages*: each publication with its state, a preview of what a reader is served now, *Publish again* (after a fresh review) and *Withdraw*, which takes the page down.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.27 — A workspace's AI use is shown and its daily limit can be set, and applies at once.

- Settings has *AI use and limit* for administrators: today's calls the server made on its own, what is left of the daily limit and where the limit comes from, the last 30 days by kind (calls and refused), what is stored and which providers are on. An administrator sets the limit (a number, 0 for none, or empty to follow the server's default) and it applies at once.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.26 — A chosen or dropped folder and an unzipped Confluence export can be imported, with the preview first.

- Settings has *Import a folder or a wiki* for administrators: choose or drop a folder of notes, or an unzipped Confluence HTML export. The preview comes first and explains every file (new, replaced, unchanged or refused and why, and which links would break); sending the same folder again updates instead of duplicating. A Confluence import needs the administrator's acknowledgement that an HTML export carries no page restrictions.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.25 — Administrators add, test and remove Slack destinations and choose the digests in Settings.

- Settings has *Slack digests* for administrators: add a channel by its incoming-webhook address (kept sealed, never shown again), choose the review and projects digests, turn it on or off, send a test message (no workspace content) or the digest now, and remove it so nothing more is sent. A digest is a count and a link, never a title or a name.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.24 — Local follow-ups on imported issues and pull requests can be made and listed beside the tracker's own state.

- The page of an issue or pull request imported from a tracker has *Follow-ups*: the tracker's state shown as the tracker's, the local tasks that follow the item up (each with its own status) and *Make a follow-up task*. Nothing is written to the tracker, and finishing the task never changes the issue.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.23 — Administrators manage outbound webhooks in Settings: endpoints, a test delivery, the deliveries list and a secret shown once.

- Settings has *Outbound webhooks* for administrators: add an endpoint on the allowed list with the events it wants, turn it on or off, send a test (no workspace content), read its deliveries in words (delivered, waiting and when it is retried, given up and why), replace its signing secret and remove it. The secret is shown once. If the operator has named no allowed host the panel says webhooks are off.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.22 — Tasks can be imported from a CSV with column mapping and a preview, and the list exported.

- The Tasks tab has *Import and export (CSV)*. Export saves the tasks on screen as a CSV a spreadsheet opens safely. Import takes a CSV, lets the person match its columns to a task's fields, and shows a preview that explains every row, and who is not a member, before anything is written; one bad row stops the import unless the valid rows are chosen. A retry never makes a task twice.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.21 — Recurring tasks can be created, paused, resumed and stopped from a schedule.

- The Tasks tab has a *Recurring tasks* section: a task made again every day, week or month from a start date. Each shows its schedule in words, its next dates before it runs and how many it made. A person can pause (nothing is made and nothing made up), resume, or stop it (its history is kept).

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.20 — Project updates are written from the server's draft, with the author's own health and reason, listed, and retracted on record.

- A project's page has *Updates*. *Write an update* shows the counts, the open blockers and the previous update to start from, and never picks the health: the person chooses on track, at risk or blocked and says why. Each update shows who wrote it, the counts as they were, what changed since the update before and what it points at. A retracted update stays on record, marked.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.19 — A project's milestones are shown and managed, with done, remaining and overdue counts in words.

- A project's page has *Milestones*: each with its state (open, overdue, complete), date, a line saying what it counts (done, remaining and overdue tasks out of how many) and a sentence saying in words what the count is. Create, edit, mark complete or reopen, and delete. Changing a date moves no task.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.18 — A project's brief cites decisions and evidence, and each card and file lists the projects that cite it.

- A project's page has a *Brief*: the decisions (memory cards) and the files behind its goal, cited by reference so no text is copied, with a note for each and a line saying what it cites. A deleted source shows as unavailable. A memory card's page and a file's page list the projects that cite them.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.17 — A Projects tab and a project page: create, owner, goal, target date, archive with Undo and restore.

- Workspaces have a *Projects* tab (a section of its own that templates can order) listing projects with their owner, target date and how many tasks are done. A project has a page at `/spaces/<workspace>/projects/<id>` to edit its name, goal, status, owner and target date, to archive it (with Undo; its tasks and history are kept) and to restore it. A date states an intent and moves no task.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.16 — Several tasks can be changed at once, with a preview and the failed ones kept selected.

- In the Tasks list, ticking tasks shows a bar to assign them, add or remove a label, or take them out of their milestone. *Preview* says for each task what would happen; *Apply* does it, checking each task on its own. Each task reports success or why it was refused, and the refused ones stay selected.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.15 — The Tasks tab has a Board: one column per state, moved by mouse or keyboard, with a refused move put back and explained.

- A *List / Board* menu on the Tasks tab switches to a board with one column for each workflow state over the same filtered work as the list. A card moves by dragging or from its *Move to* menu, which works from the keyboard and keeps focus on the card. The move shows at once; if it is refused (the task changed meanwhile, or the person may not edit it) the card goes back and the toast says why.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.14 — Administrators can name workflow states, and removing an occupied state asks where its tasks go.

- The Tasks tab has a *Workflow states* section for administrators: the four built-in states and any the workspace named, each mapped to one of the four categories that reports count by. Removing a state that holds tasks asks where they go, so nothing is lost. A task's page chooses among all the states.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.13 — Labels can be created, renamed, coloured, merged, applied to tasks and used as a filter.

- The Tasks tab has a *Labels* section: anyone who can edit creates and renames labels and picks their colour; an administrator merges two labels (every task keeps a label) or deletes one. A task's page ticks its labels, the list shows them as coloured chips with their names, and the toolbar filters by a label, kept in the address.

Checks: `npm run typecheck` and the route check pass; the new test was not run; not opened in a browser.

## V0.11.12 — A task's page shows sub-tasks and blockers, and a loop is refused in words.

- The task page has *Sub-tasks and blockers*: a sentence saying what blocks the task, its parent and sub-tasks (with how many are open) and *Add sub-task*, and what blocks it and what it blocks with *Remove*. A loop, a task of another workspace or a nesting too deep is refused with the reason in words. The Tasks list shows which tasks are blocked and how many sub-tasks are open.

Checks: `npm run typecheck` and the route check pass; the new test was not run; not opened in a browser.

## V0.11.11 — A task cites several files and memory cards from its page, and each of them lists the tasks that cite it.

- The task page has *Evidence and decisions*: the files and memory cards the task cites, with a picker to cite more and a button to stop citing; a deleted target says it is unavailable. A file's page and a memory card's page list the tasks that cite them, each a link to the task's page.

Checks: `cargo check -p repomemo-server --tests`, `npm run typecheck` and the route check pass; the new tests were not run; not opened in a browser.

## V0.11.10 — A task's page has its discussion: comments with mentions, edit and delete, and Watch.

- The task page has a *Discussion*: comments with `@` mentions (a person is told once), *Edit* for one's own and *Delete* for one's own or, for an owner or administrator, anyone's, and *Watch* or *Unwatch*, which turn the optional notices on and off for the reader alone.

Checks: `npm run typecheck` and the route check pass; the new tests were not run; not opened in a browser.

## V0.11.9 — A task has a page at its key, and a refused save shows both versions side by side.

- A task opens on its own page at `/spaces/<workspace>/tasks/T-12` (click its title in the Tasks tab). The link keeps working after a rename; a deleted or unknown task is explained in words. Saving carries the version that was read: if someone else changed the task, nothing is overwritten and the page shows your change beside the task as it is now, with *Apply my change again*, *Keep the current task* and *Copy my change*.

Checks: `npm run typecheck` and the route check pass; the new test was not run; not opened in a browser.

## V0.11.8 — Task views can be saved, shared, picked, renamed, replaced and deleted from the Tasks tab.

- Above the Tasks filters, a *Task view* menu lists the person's own views and the ones others shared. *Save as view* keeps the filters on screen under a name (private until shared); for a view of one's own there are *Rename*, *Share* or *Stop sharing*, *Use these filters* and *Delete*. A shared view shows each reader only what their rights allow, and the view is kept in the address.

Checks: `npm run typecheck` and the route check pass; the new test was not run; not opened in a browser.

## V0.11.7 — The Tasks tab shows one page of tasks at a time, filtered and sorted by the server, with the filters in the address.

- Tasks opens with 24 tasks and pages through the rest. Filters (status, priority, assignee, words in the title) and a sort (priority, due date, last update, number) are sent to the server and kept in the address with the page, so a reload or a shared link shows the same page. Each card shows the task's key, state, project, labels and what blocks it.

Checks: `npm run typecheck` and the route check pass; the new test was not run; not opened in a browser.

## V0.11.6 — Every request has a reference, shown with a copy action in a server-error toast and found in System › Logs.

- The server answers every request with `X-Request-Id` and writes the same id on each log line made while the request is served. A request that fails on the server's side ends its error message with *Reference <id>* and offers *Copy reference*; typing the id in System › Logs' text filter finds the lines.

Checks: `cargo check -p repomemo-server` and `npm run typecheck` pass; the new tests were not run; not tried against a running server.

## V0.11.5 — Toasts can carry an action, and Undo follows a trash, a move, a snooze and a dismissed proposal.

- A toast may carry one button. Deleting a file or card, moving a file or folder, snoozing a review item and dismissing a CAIRN proposal each show **Undo** for about eight seconds: the item comes back from the trash, goes back to its folder, returns to the queue or is kept. Toasts without an action are unchanged.

Checks: `npm run typecheck` passes; the new tests were not run; not opened in a browser.

## V0.11.4 — A page that crashes shows a panel in place of the page, inside the shell; the sidebar keeps working.

- The shell's content, each lazily loaded page and CAIRN's panel are wrapped in an error boundary. A page that throws shows *Try again* (loads it afresh), *Go to the dashboard* and *Copy details* (the message, the page, the version and the time); after an update that removed a loaded file the panel offers *Reload*.

Checks: `npm run typecheck` passes; the new test was not run; not opened in a browser.

## V0.11.3 — CI checks that every server route is called by a screen or listed as API only with a reason.

- `npm run routes:check` compares the server's 361 routes with the paths the web client calls: 280 are called, 14 are meant to have no screen (probe, public site, identity callbacks, MCP, provider webhooks, metrics, mail outbox) and 67 are owed a screen, each with the V0.11 row that adds it in `scripts/api-only-routes.json`.

Checks: `node scripts/check-routes.mjs`, its test and `npm run typecheck` pass; not opened in a browser.

## V0.11.2 — The web client's API calls live in one module per area; nothing looks or behaves differently.

- `lib/sharedApi.ts` (2,683 lines) is split into `lib/api/` (`core`, `auth`, `profile`, `organizations`, `workspaces`, `tasks`, `evidence`, `memory`, `cairn`, `connectors`, `repositories`, `system`) and re-exports them, so no import changed. The screens of V0.11.7 onward add to the area modules.

Checks: `npm run typecheck` passes; not opened in a browser.

## V0.11.1 — The guides say what has a screen: every feature that is API only names the release that adds its screen.

- The user guide marks each task, project, integration, publication and CAIRN feature that has no screen yet with the V0.11 row that adds it, and the 0.7 and 0.8 indexes say where their deferred screens are (V0.11.7 to V0.11.31).

Checks: Documentation only; no code changed.

## V0.11.0 — The polish line opens: the plan, the review and the index are recorded; nothing changes in the product.

- The [polish review](analysis/2026-11-25-polish-review.md), the [0.11 plan](plans/2026-11-25-0.11-polish.md) and the [0.11 index](RELEASES_0.11.md) (V0.11.0 to V0.11.68) are the reference for what follows, and V0.10.12 *Release candidate* is now V0.11.68.

Checks: No code changed; the version is set everywhere to 0.11.0.

## V0.9.176 — The evidence trend is a bar chart with a menu, a loading ring and a greyed empty drawing, like the donut.

- **Period (V0.11.90).** A second menu sets the period of both charts to 7, 30 or 90 days; the donut divides what each workspace stored in it.
- **Bars** for the last 30 days with the 30 before beside them; the menu charts files stored or data stored (`bytes` on each day of `evidence_by_day`).

Checks: Not run: any test or build; `cargo check -p repomemo-server` and `npm run typecheck` pass; not opened in a browser.

## V0.9.175 — The overview cards keep their height while loading, switching and empty.

- **Other menu** bottom-aligned with its tile; the donut is smaller.
- **Loading ring** when the way of charting changes; **greyed mock graph with a message** when the donut or the trend has nothing to show.

Checks: Not run: any test or build; not opened in a browser.

## V0.9.174 — The Other menu opens beside its tile, and its scrollbar has room.

Checks: Not run: any test or build; not opened in a browser.

## V0.9.173 — The donut's ring is bigger with rounded slices, and Other opens a menu over the page.

- **Ring.** Bigger, as thick as before, slices with rounded corners.
- **Other** opens a floating menu of its workspaces with their share. The overview cards' titles are larger.

Checks: Not run: any test or build; `npm run typecheck` passes; not opened in a browser.

## V0.9.172 — The donut is bigger, can be charted by size, and opens its Other slice.

- **Chart by** number of artifacts or workspace size (`artifact_bytes` on each workspace of the dashboard answer).
- **Other** slides out the workspaces it holds with their share. The list no longer fades the workspaces not in focus.

Checks: Not run: any test or build; `cargo check -p repomemo-server` and `npm run typecheck` pass; not opened in a browser.

## V0.9.171 — The donut comes first at half the width, with its percentages outside the ring.

- **Donut.** Percentages outside the ring; a workspace under 5% of the evidence is counted in Other; the list is three across with the sidebar's icon size.
- **Layout.** The donut is the left half, the trend the right half.

Checks: Not run: any test or build; `npm run typecheck` passes; not opened in a browser.

## V0.9.170 — The Dashboard totals are shorter, and the donut's workspaces look like the sidebar's.

- **Totals.** The tile sits beside the figure; the cards are about half as tall.
- **Donut list.** The sidebar's tile and outlined icon, the workspace's own colour (shared by its slice), in a grid three or more across.

Checks: Not run: any test or build; `npm run typecheck` passes; not opened in a browser.

## V0.9.169 — Signing out in one tab signs out the others; the Dashboard totals and the donut's list are restyled.

- **Sign-out.** The other tabs of the browser leave at once, and a tab loaded with a token after the session ended elsewhere shows the sign-in page. A copied access token still works until it expires; *Sign out everywhere* ends it at once.
- **Totals** are cards with a grey icon tile, like the organization cards. **The donut's list** has one tinted tile per workspace, like the sidebar's.

Checks: Not run: any test or build; `npm run typecheck` passes; the two-tab behaviour is to be tried by hand.

## V0.9.168 — The Dashboard opens with its totals, then a trend of the evidence stored and a donut whose workspaces are buttons.

- **Totals first**, each with an icon tile.
- **Trend.** The files stored in the last 30 days against the 30 before, with the change in percent. The dashboard answer carries `evidence_by_day` for each workspace (the last 60 UTC days), so the page still makes one request.
- **Donut.** A button per workspace with its icon; choosing one brings its slice forward and narrows the trend to it.

Checks: Not run: any test or build; `cargo check -p repomemo-server` and `npm run typecheck` pass; not opened in a browser.

## V0.9.167 — The Dashboard overview is a third-width donut and a grouped bar chart, under a quieter header.

- **Overview.** The evidence donut is larger in a card of a third of the width; the rest is one bar chart with the active tasks and the memory cards of each workspace. The workspaces-by-organization chart is gone.
- **Header.** No separator line under the Dashboard's description and less space above the title.

Checks: Not run: any test or build; `npm run typecheck` passes; not opened in a browser.

## V0.9.166 — The Dashboard opens with an overview of every workspace in charts, before the totals.

- **Overview.** A donut of the evidence by workspace, bars of the active tasks and of the memory cards by workspace (a bar opens its workspace), and bars of the workspaces by organization. It uses the figures the Dashboard already fetched.

Checks: Not run: any test or build; `npm run typecheck` passes; not opened in a browser.

## V0.9.165 — A notification is named by its kind, and its icon has no background.

- **Title.** Each notification (page and bell menu) is titled by its kind, such as Mention or Task, with what it is about in grey below.
- **Icon.** No white circle behind it.

Checks: Not run: any test or build; `npm run typecheck` passes; not opened in a browser.

## V0.9.164 — A disabled button is only greyed, and the bell menu's icons are larger and aligned.

- **Disabled buttons.** No waiting or progress cursor: a disabled or busy button is greyed.
- **Bell menu.** Each icon is larger, centred against its text and flush left; the unread dot is at the right end.

Checks: Not run: any test or build; not opened in a browser.

## V0.9.163 — My work moves from the Dashboard to the Notifications page, and every line there shows the icon of its kind.

- **My work.** The tasks assigned to you and the files you own that need review are listed above your notifications. The Dashboard no longer shows them. Unread mentions are not repeated: the notification list holds them. Nothing is drawn when nothing waits.
- **Icons.** Each notification (page and bell menu) and each My work line carries an icon for its kind: task, due date, review, approval, mention, comment, account, CAIRN or a plain bell.

Checks: Not run: any test or build; `npm run typecheck` passes; not opened in a browser.

## V0.9.162 — CAIRN's brief is measured and its track is closed: the evaluation set has a case with no brief and a case with an approved one, and the guides say CAIRN is closed until a brief is approved.

- **Evaluation.** Two cases join the set (49 in all): the same question with no brief, where the prompt holds none, and with an approved brief, where the prompt holds it under its heading and nothing cites it. The live run (`npm run cairn:eval`) prepares and approves the evaluation workspace's brief before it sends its messages, and skips these two cases.
- **Upgrading.** The upgrade guide says that CAIRN is closed in every workspace with a text model until an administrator approves its brief, that nothing is prepared on upgrade, and that a restored workspace prepares a new brief.
- **The line.** Track BF (V0.9.152 to V0.9.162) is built. Not yet done: a walkthrough with a real model, the maintainer's test run of every row, and a check in a browser.

Checks: Not run: any test or build; not opened in a browser.

## V0.9.161 — An administrator can refresh CAIRN's brief of a workspace and sees how much changed since the last one was approved; CAIRN stays open throughout.

- **Refresh brief.** A workspace with a brief in force offers it in the Setup tab. The new draft is written, reviewed and approved like the first; until then the old brief stays in the prompt, a rejected draft leaves it in force, and an approved one replaces it (the old one is kept as superseded).
- **Changes since approval.** Files added or changed and work on tasks, projects, memory cards, folders and repositories since the brief in force was approved, as a figure in the Setup tab and the review dialog.

Checks: Not run: any test or build; not opened in a browser.

## V0.9.160 — An administrator reviews and approves CAIRN's brief of a workspace in a dialog, and the CAIRN administration has a Setup tab with the state of every workspace's brief.

- **Review.** *Review the brief* (in the note that stands where the message box would be, or on a row of the Setup tab) opens the draft: five sections as editable text with their sources, Save and Remove for each, Approve and Reject for the whole. Approving opens CAIRN in the workspace; rejecting keeps it closed and lets an administrator prepare a new one.
- **Setup tab.** One row for each workspace: organization, brief state, when it changed, and Review where a brief waits. States only, never the brief's text. Server administrators see every organization, owners and admins of an organization their own, app administrators read only.

Checks: Not run: any test or build; not opened in a browser.

## V0.9.159 — CAIRN prepares a brief of a workspace, an administrator approves it, and CAIRN does not answer there until then (V0.9.152 to V0.9.159).

- **The gate.** In a workspace that has a text model, CAIRN answers nothing, in a new chat, an old one or a routine, until the workspace has an approved brief. A workspace without a text model is not held. After an upgrade every such workspace is closed until it is signed off.
- **Setting up.** The first person who opens CAIRN there starts the brief. A background job gathers a digest of the workspace without AI (folder layout, file kinds, the first lines of notes and documents the team wrote, memory card titles, playbooks, recent work by area; never closed folders, issues, pull requests or mails, chats, personal memory or names) and asks the workspace's text model for five sections: Purpose, Structure, Artifacts, Recent work, Vocabulary, each with the sources it rests on. The page shows *CAIRN is setting up…*.
- **Review.** Owners and admins read the sections, edit or remove any, then approve or reject the draft; nobody else sees what is written, only the state. Approval opens CAIRN, keeps the brief it replaces as superseded and is recorded as workspace activity. A refresh is a new draft and never closes CAIRN: the approved brief stays in force until the new one is signed.
- **Use.** The approved sections go into every run's prompt after the team's instructions, as orientation that is not evidence: CAIRN never cites them, they cannot change its rules, and a file or memory card that disagrees with them wins.
- **Screens so far.** The setting-up, waiting, failed and rejected notes in place of the message box (V0.9.159). The review dialog and the Setup tab arrive with V0.9.160.

Checks: Not run: any test or build; not opened in a browser.

## V0.9.151 — While CAIRN thinks, its stones stack up as the loader, and What CAIRN read and What CAIRN did are each one line with a chevron that opens them.

- **Loader.** In place of a turning ring, the wide stone of CAIRN's icon drops in, the agent's head settles on it and its antenna lights, then they fade and start again. With reduced motion it is the still icon.
- **Sources and steps.** *What CAIRN read* and *What CAIRN did* are one line each, with a chevron that turns when it opens; the sources and the steps show only when the person opens them.

Checks: `npm run typecheck` passes. Not run: any test or build; not opened in a browser.

## V0.9.150 — CAIRN's icon has two stones, its thinking line has a loader, a new answer eases in word by word, and Show more is greyer than the chat titles.

- **Icon.** Two stones: the agent's head on one wide stone.
- **Thinking.** A turning loader at the left of *CAIRN is thinking…*.
- **Answers.** An answer that has just arrived eases in word by word, over about two seconds at most; one opened from the history shows at once. People who reduce motion see it at once too.
- **Show more.** Greyer than the chat titles, white on hover.

Checks: `npm run typecheck` passes. Not run: any test or build; not opened in a browser.

## V0.9.149 — The CAIRN sidebar is easier to read: chat titles are grey, they start at the icon's edge, the workspace icon is larger, letter tails are no longer cut, and the whole workspace row folds its chats.

- **Sidebar.** Chat titles are grey, so the workspace names stand out, and start at the edge of the workspace icon. The workspace icon is larger. A title keeps the tails of letters like g. Clicking anywhere on a workspace's row, not only its name, folds or opens its chats; the + still starts a chat.

Checks: not run; not opened in a browser.

## V0.9.148 — Show more under a workspace's chats looks like a chat: same indent and text size, a little greyer, no underline, and a grey background on hover.

- **Show more.** In the sidebar it lines up with the chats above it, in their text size but a little greyer, with no underline and a grey background on hover.

Checks: not run; not opened in a browser.

## V0.9.147 — The CAIRN page gets a stone-and-agent icon, a text animation while CAIRN thinks, an info button for the chat, only usable workspaces to choose from, and at most five chats per workspace in the sidebar.

- **Sidebar.** Folding a workspace's chats turns only its arrow; the workspace icon stays still. At most five chats show per workspace, with *Show more* for the rest.
- **Workspace chooser.** Workspaces whose organization has no text AI model are no longer listed.
- **Chat options.** The button at the top right of the chat is an info icon, and the *Written by AI* count is removed.
- **Thinking.** While CAIRN works, the text *CAIRN is thinking…* has a soft light travelling through it, in place of the spinner. It holds still when the system asks to reduce motion.
- **Icon.** A new CAIRN icon, used in the title of the welcome, the top bar and the reply labels.

Checks: `npm run typecheck` passes. Not run: any test or build; not opened in a browser.

## V0.9.146 — The CAIRN page is simpler: the title has no logo, the workspace chooser fits its text, workspaces without a text model are listed but disabled, the note and the model share one line under the box, and the suggestions and the all-workspaces option are gone.

- **Title.** The heading of the CAIRN page is its text only: *New chat* or the chat's title, with no logo before it.
- **Workspace chooser.** The workspace above the message box is as wide as its text, not the whole row. Every workspace is listed; one whose organization has no text AI model configured is shown greyed out and cannot be chosen, and a new chat starts in the first workspace that can be.
- **Under the box.** *AI responses can be inaccurate. Check the cited sources.* is at the left, and the model at the right: a dropdown when the organization offers more than one text model, plain text when it offers one.
- **Removed.** The suggested questions above the box, and *Look across all my workspaces in this chat*. A chat already started across all workspaces keeps working as it did.

Checks: not run. The author ran no server, build or test, as the repository's rules require.

## V0.9.145 — The tool choice evidence is prepared: the evaluation and walkthrough sheets are in the closing record, and every result is pending the maintainer's run.

- **Nothing changes on screen.** This release prepares the maintainer's evaluation. The scores will show in the model picker once the reports are attached.

Checks: docs:check passes. Not run: any test, `npm run cairn:eval`, the walkthrough.

## V0.9.144 — Each model's latest tool-choice score and date, or Not measured, shows in the chat's model picker and in the catalog.

- **Models are chosen with evidence.** People and administrators see, next to each model's name, how well it chose CAIRN's tools when the maintainer last measured it. The score informs the choice; it never picks a model.

Checks: `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings` and `npm run typecheck` pass; the generated types are current; docs:check passes. Tests not run; not opened in a browser.

## V0.9.143 — The CAIRN evaluation set gains seven cases on choosing the right tool: file sizes, counts, folder totals, a misspelled name, a greeting and a French request.

- **Tool choice is measured.** The maintainer can run the new cases against a model and see whether it picks the file query for questions about size, count and folders, and not an analysis.

Checks: `cargo fmt --all` and `cargo clippy --workspace --all-targets -- -D warnings` pass (the build cache of `target/debug/incremental`, 17.5 GB, was deleted to free the disk); docs:check passes. The scripted cases were not run; no model was evaluated.

## V0.9.142 — Replies no longer say how they were matched: one standing note says AI responses can be inaccurate, and a reply made without AI says why.

- **Honest and quiet labels.** A reply no longer explains how CAIRN matched it. One line under the message box warns that AI can be wrong, and only a reply made without AI is labelled, with the reason.

Checks: `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings` and `npm run typecheck` pass; the generated types are current; docs:check passes. Tests not run; not opened in a browser.

## V0.9.141 — CAIRN's loop instructions say what its tools can and cannot see and how to work, before the rules it already had.

- **Clearer limits and steadier work.** CAIRN says when something is outside what it can see, asks one short question instead of guessing, and stops once it has answered.

Checks: `cargo fmt --all` and `cargo clippy --workspace --all-targets -- -D warnings` pass; docs:check passes. Tests not run; not opened in a browser.

## V0.9.140 — When a tool finds no file, it lists up to five closest matches with their handles and names the tool to try next.

- **A typo is not a dead end.** *retry-polcy.md* finds *retry-policy.md* among the closest files, with or without a model, and the next step is named.

Checks: `cargo fmt --all` and `cargo clippy --workspace --all-targets -- -D warnings` pass; docs:check passes. Tests not run; not opened in a browser.

## V0.9.139 — Every tool CAIRN gives the model says what it does, when to use it, which tool to use instead and what it returns.

- **Better tool choice.** The model is told, tool by tool, when to prefer another tool, so a question about file sizes goes to the file query and not to a search of what files say.

Checks: `cargo fmt --all` and `cargo clippy --workspace --all-targets -- -D warnings` pass; docs:check passes. Tests not run; not opened in a browser.

## V0.9.138 — query_files can group files by kind or top folder, with counts and total size, largest first.

- **Where the space goes.** *Which folder takes the most space?* or *how many files of each kind?* is answered by one call. The same grouping is available to an outside agent over MCP.

Checks: `cargo fmt --all` and `cargo clippy --workspace --all-targets -- -D warnings` pass; docs:check passes. Tests not run; not opened in a browser.

## V0.9.137 — CAIRN and MCP get a read tool that filters, sorts and counts files and shows each one's size and modified date.

- **Questions about size and age.** *What is the largest file?* or *which PDFs changed since March?* is answered by one call, with each file's size and date and the total. An outside agent connected over MCP has the same tool.

Checks: `cargo fmt --all` and `cargo clippy --workspace --all-targets -- -D warnings` pass; docs:check passes. Tests not run; not opened in a browser.

## V0.9.136 — The file query can sort by size, modified, created or title, and filter by dates and a minimum size.

- **Groundwork for questions about size and age.** Nothing changes on screen yet; the next releases give CAIRN a tool that answers *what is the largest file* from this query.

Checks: `cargo fmt --all` and `cargo clippy --workspace --all-targets -- -D warnings` pass; docs:check passes. Tests not run; not opened in a browser.

## V0.9.135 — A message about an uploaded file goes to the loop with the file already named and cited by its handle.

- **Ask about the file you just added.** CAIRN no longer routes such a message to a fixed job: it reads the uploaded file, can look at other files beside it, and answers with the file cited.

Checks: `cargo fmt --all` and `cargo clippy --workspace --all-targets -- -D warnings` pass; docs:check passes. Tests not run; not opened in a browser.

## V0.9.134 — A job picked from the + menu runs as the loop's first tool call, so the model can follow up with other tools.

- **Picking a job starts the work, not ends it.** Choosing *Find files* or another job runs it first; CAIRN can then read a file or search further before it writes the answer, and *What CAIRN did* lists each step.

Checks: `cargo fmt --all` and `cargo clippy --workspace --all-targets -- -D warnings` pass; docs:check passes. Tests not run; not opened in a browser.

## V0.9.133 — Greetings and questions about CAIRN go to the model when there is one; the built-in replies are for a workspace with no model.

- **CAIRN answers in the person's own words.** A greeting or a question about CAIRN is answered by the model in the person's language when one is available. Without a model the same built-in replies appear.

Checks: `cargo fmt --all` and `cargo clippy --workspace --all-targets -- -D warnings` pass; docs:check passes. Tests not run; not opened in a browser.

## V0.9.132 — The model writes the reply from the result of a job that used no AI, and says when the result does not answer.

- **Lookups that find nothing still help.** A file lookup that finds nothing is answered in words, naming the closest files, instead of a bare *no match* line. Jobs that write with the model themselves (Ask, summarize, analyze, overview) are not written twice.

Checks: `cargo fmt --all` and `cargo clippy --workspace --all-targets -- -D warnings` pass; docs:check passes. Tests not run; not opened in a browser.

## V0.9.131 — With a model, the model reads the message and picks the job before any keyword rule does.

- **Requests are understood, not pattern-matched.** With a model, CAIRN no longer takes a message for a job because of the words in it. Without a model, or when the provider fails, the same keyword rules as before apply.

Checks: `cargo fmt --all` and `cargo clippy --workspace --all-targets -- -D warnings` pass; docs:check passes. Tests not run; not opened in a browser.

## V0.9.130 — A model that cannot follow the JSON tool protocol still gets an answer: it picks one job, the job runs and answers.

- **An unreadable model still answers.** A model that twice replies in a form the loop cannot read gets an answer from one job instead of a partial run, and the steps under the answer say it fell back.

Checks: `cargo fmt --all` and `cargo clippy --workspace --all-targets -- -D warnings` pass; docs:check passes. Tests not run; not opened in a browser.

## V0.9.129 — Every model that takes tools runs CAIRN's loop, unless the organization, the workspace or the person chose Jobs.

- **The loop is the default.** A workspace whose model takes tools answers in Agent mode without anyone testing the model or listing it. Jobs stay available as a choice, and a model that takes no tools answers with jobs.

Checks: `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings` and `npm run typecheck` pass; docs:check passes. Tests not run; not opened in a browser.

## V0.9.128 — A model whose tool calling nobody set is tried through the JSON protocol instead of being kept out of the loop.

- **A model nobody tested still takes tools.** A provider added without testing its connection or setting Tool calling is treated as a JSON tool model, so it can reach the loop once Agent mode no longer depends on tests (V0.9.129). A model set to *none* never takes tools.

Checks: `cargo fmt --all` and `cargo clippy --workspace --all-targets -- -D warnings` pass; docs:check passes. Tests not run; not opened in a browser.

## V0.9.127 — The plan for CAIRN choosing its own tools is recorded; no code changes.

- **Plan only.** CAIRN's behavior does not change in this release. The plan makes the model choose the tool whenever one is available, adds a file query tool and honest reply labels, and measures the result.

Checks: docs:check passes; no code changed.

## V0.9.126 — Cairn's rail holds only chats, with an Administration button above the user button.

- **Cairn's rail.** The Chats and Administration tab buttons are gone. The rail lists the person's chats, on the administration pages too, and an *Administration* button sits above the user button, styled like the main rail's Organizations and System buttons, highlighted on the administration pages. It shows only to people who may open the administration. The sections are tabs above the administration page.

Checks: type-checked; docs:check; not run in a browser.

## V0.9.125 — The CAIRN administration is back in Cairn's rail, with its sections as tabs; the main rail is Organizations and System.

- **Rails and tabs.** The CAIRN administration opens in Cairn's own rail (Chats and Administration tabs) with its sections as tabs above the page, with the line under the active tab. The main rail keeps Organizations and System and is no longer used for the administration; Cairn's rail no longer shows a System entry, so it does not lead to the System pages.

Checks: type-checked; docs:check; not run in a browser.

## V0.9.124 — The main rail has Organizations and System; CAIRN administration stays in Cairn's rail.

- **Rails.** The main rail shows Organizations and, for administrators, System. The CAIRN administration is reached from Cairn's own rail (its Administration tab); the *CAIRN admin* entry added to the main rail in V0.9.122 is removed. Cairn's chat rail also shows System for administrators.

Checks: type-checked; docs:check; not run in a browser.

## V0.9.123 — The tabs of the administration pages show the line under the active tab.

- **Tabs.** The tabs of the CAIRN administration and of System show the sliding line under the active tab, like the workspace and organization tab bars.

Checks: type-checked; docs:check; not run in a browser.

## V0.9.122 — A CAIRN admin entry in both rails, next to System; Organizations stays on the main pages.

- **Rails.** People who may open the CAIRN administration get a *CAIRN admin* entry at the bottom of the rail, beside *System* for administrators. The main pages show Organizations, CAIRN admin and System; Cairn's chat page shows CAIRN admin and System only. Each is highlighted on its own pages.

Checks: type-checked; docs:check; not run in a browser.

## V0.9.121 — The CAIRN administration uses the System layout: the usual rail and its sections as tabs.

- **Layout.** The CAIRN administration page now looks like the System pages: the main rail with the workspaces and organizations on the left, and the sections (Overview, Models, Organizations, and the rest the person may open) as tabs above the page instead of a list in the rail.

Checks: type-checked; docs:check; not run in a browser.

## V0.9.120 — The organization section of the CAIRN administration opens again.

- **Fix.** The Organizations section of the CAIRN administration page failed to draw and showed a script error in the console. It draws again.

Checks: type-checked; docs:check; not run in a browser.

## V0.9.119 — The CAIRN line's closing record is prepared; every walkthrough result is pending.

- **Closing record.** The record for the CAIRN line lists what V0.9.70 to V0.9.118 delivered, an eleven-step walkthrough for a test server with a real provider and two organizations, the live evaluation each model needs, every row of the line to validate, and the open items carried into 0.10. Nothing in it has been performed, so every row stays built and not validated.

Checks: docs:check; documentation only, no code changed; no walkthrough performed.

## V0.9.118 — Guides for CAIRN administration: tiers, guardrails, abilities, preferences and refusals.

- **Guides.** The administrator guide has a CAIRN administration section: the four tiers and what each decides, the pages of the administration page, the guardrails in the rough order a request meets them, abilities, instructions and the knowledge workspace, preferences and welcome. The user guide explains the model picker, preferences, abilities, exporting or deleting memory, and why CAIRN may refuse or answer differently.

Checks: docs:check; documentation only, no code changed.

## V0.9.117 — Security review of CAIRN administration, with three fixes.

- **Security review.** The CAIRN administration line (V0.9.70 to V0.9.116) was reviewed by reading the code; two medium and two low findings were fixed and two low ones are open. Fixed: an organization's administrators could read another organization's history when their names overlapped; a chat that used the knowledge workspace's cards could be shared with people who cannot read them; the knowledge workspace was not rechecked as belonging to the organization; abilities were unbounded.

Checks: formatted, linted and type-checked; docs:check; not tested.

## V0.9.116 — Organizations and workspaces write CAIRN's greeting and starter questions.

- **Greeting and starter questions.** An organization's administrators and a workspace's administrators can write CAIRN's greeting line (one line, 120 characters) and up to six starter questions (140 characters each). Set, they replace the standard greeting and the template's suggested questions in the chat; a workspace's own replace its organization's, each chosen apart.

Checks: formatted, linted and type-checked; docs:check; not tested.

## V0.9.115 — Organizations set preference defaults for people who have not chosen.

- **Organization preference defaults.** An organization's administrators set defaults for the answer language, the length of answers, whether the steps show open and Agent or Jobs. A person's own choice in their profile always wins; where they chose nothing, the organization's default applies in that organization's workspaces. Profile says which values are the organization's.

Checks: formatted, linted and type-checked; docs:check; not tested.

## V0.9.114 — People choose how CAIRN works for them in their profile.

- **CAIRN preferences.** In Profile, a person chooses the model they prefer in each workspace (from the models it offers them), the language and length of answers (brief, standard, detailed), whether the steps under an answer show open or closed, and Agent or Jobs where both are possible. They are settings the person chose, not memory: they apply only to the person's own requests.

Checks: formatted, linted and type-checked; docs:check; one unit test added, not run.

## V0.9.113 — Administrators see CAIRN's routines across workspaces and can pause or resume them.

- **Routines overview.** The Memory section also lists the routines of the organizations a person administers: its workspace, title, owner, how it runs, whether it is paused and why, failures in a row and when it last ran. An administrator can pause an active routine and resume a paused one. The routine's prompt is never shown.

Checks: formatted, linted and type-checked; docs:check; not tested.

## V0.9.112 — The administration page shows the state of CAIRN's memory across workspaces.

- **Memory overview.** The Memory section of the administration page lists every workspace of the organizations the person administers with its memory cards, how many need review, when a card was last written and its verified playbooks, and marks each organization's knowledge workspace. It is figures only: no card text and no person.

Checks: formatted, linted and type-checked; docs:check; not tested.

## V0.9.111 — Organizations set a personal memory policy, and people can export or delete their memory.

- **Personal memory policy.** An organization turns personal memory on or off for its workspaces and caps the entries CAIRN keeps for a person (at most 40). Off, CAIRN reads none of it in the organization's workspaces and is not given the tool that proposes it, and a proposal already waiting is refused when confirmed. A workspace can turn it off for itself, never on. In their profile, people can export what CAIRN remembers about them as a file, and delete all of it.

Checks: formatted, linted and type-checked; docs:check; not tested.

## V0.9.110 — An organization's knowledge workspace is offered in all of its workspaces.

- **Organization knowledge workspace.** An organization's administrators choose one of its workspaces as its knowledge workspace. Its current memory cards and its verified playbooks are then offered in every other workspace of the organization, in Agent-mode runs, but only to people who can read the knowledge workspace itself. A workspace's own playbook of the same name wins, and a card from the knowledge workspace is marked as coming from it.

Checks: formatted, linted and type-checked; docs:check; one existing test adjusted, not run.

## V0.9.109 — An organization's instructions are read into every run in its workspaces.

- **Organization instructions.** An organization's administrators write instructions for CAIRN (up to 4,000 characters) in its CAIRN settings. They are read into every Agent-mode run in the organization's workspaces, after the rules and before the workspace's own CAIRN.md, under the same rule: they steer how CAIRN works and words things, never what it may do. Each save is a new version, and the run's trace begins with "Organization instructions: version N".

Checks: formatted, linted and type-checked; docs:check; not tested.

## V0.9.108 — A verified playbook becomes an ability in one step, linked both ways.

- **Playbook to ability.** In a workspace's CAIRN settings, each verified playbook has a Make an ability button. Its steps become the instructions, its description the description, and the tools it names (the registered ones) the tools the ability may use; the command comes from its name. The playbook then shows its ability's command, and the ability shows the playbook it came from.

Checks: formatted, linted and type-checked; docs:check; one unit test added, not run.

## V0.9.107 — CAIRN runs an ability from its /command.

- **Running an ability.** Typing an ability's /command, or choosing it in the + menu, runs CAIRN with the ability's instructions and only its tools, of the tools the run already has. An ability that asks for fields has them asked first: the + menu fills in the field names, and a message that leaves one empty is answered with what is missing. The trace and the answer say "Ability: name, version N". In Jobs mode an ability is shown as needing Agent mode and does not run.

Checks: formatted, linted and type-checked; docs:check; two unit tests added, not run.

## V0.9.106 — Workspaces turn organization abilities on or off, add their own, and offer them in the chat.

- **Workspace abilities.** A workspace's administrators see the abilities their organization teaches, turn off the ones the workspace does not want, and add abilities of their own. What is on appears in the chat's + menu under Abilities, and choosing one puts its /command in the message box. A workspace's command cannot repeat one its organization teaches. Running the command is V0.9.107.

Checks: formatted, linted and type-checked; docs:check; not tested.

## V0.9.105 — Abilities can be made, edited and turned off on the administration page.

- **Abilities on the administration page.** The Abilities section lists an organization's abilities with their command, tools, version, who changed them last and when. Administrators add an ability, edit it and publish a new version, turn it off and on, and delete it. Trying an ability in a scratch chat comes with running abilities (V0.9.107).

Checks: type-checked; docs:check; not tested.

## V0.9.104 — CAIRN abilities are stored, versioned and served by an API.

- **Abilities (storage and API).** An organization's or a workspace's administrators can teach CAIRN a procedure: a name, a /command, a description, instructions, the tools it may use (only registered ones), the fields it asks for and an output template. Each publish is a new version and every version is kept. An ability can be turned off or deleted. Nothing runs an ability yet; the page and the running come in the next releases.

Checks: formatted, linted and type-checked; docs:check; not tested.

## V0.9.103 — The administration page has a history of every change.

- **Administration history.** The History section lists every change made to how CAIRN is administered: connections, models, budgets, and the organization and workspace CAIRN settings, with who made it, when and the values before and after. Keys never appear. The same events are in System › Audit. Organization owners and admins see the changes that name their organizations.

Checks: formatted, linted and type-checked; docs:check; not tested.

## V0.9.102 — The administration page shows CAIRN's usage and health.

- **Usage and health.** The Usage section shows, for the last 7 or 30 days and for each organization, workspace and model, how many CAIRN runs there were, the tokens used, the runs that failed, the runs a fallback answered, and the average steps and seconds, with a CSV export. It shows figures only: no message, chat name or person, and a group of fewer than five people shows its size and nothing else.

Checks: formatted, linted and type-checked; docs:check; not tested.

## V0.9.101 — An organization can turn off the MCP endpoint and the inbox for its workspaces.

- **MCP and inbox policy.** An organization, and a workspace within it, can turn off the MCP endpoint for its workspaces, turn off outside agents' proposals into a person's inbox, and lower how many proposals wait at once (50 at most). A token's call into such a workspace is refused with the reason, and the workspace is no longer listed to it.

Checks: formatted, linted and type-checked; docs:check; not tested.

## V0.9.100 — An organization sets how long CAIRN's history, chats and personal memory are kept.

- **Retention by organization.** An organization sets how many days CAIRN's run histories, its chats and its people's personal memory are kept in its workspaces. The maintenance sweep applies the shorter of this and the server's own setting, and the administrator can ask what a change would delete before saving it.

Checks: formatted, linted and type-checked; docs:check; not tested.

## V0.9.99 — An organization and a workspace limit routines.

- **Routine limits.** An organization (and a workspace, only stricter) sets how many routines a person and a workspace may have, which kinds of schedule are allowed (daily, weekly, monthly) and whether routines that run on an event are on. Creating a routine over a limit is refused with the reason; routines already over a new limit are paused with the reason, not deleted.

Checks: formatted, linted and type-checked; docs:check; not tested.

## V0.9.98 — An organization or a workspace can require strict citations.

- **Strict citations.** When an organization or a workspace turns it on, an AI-written answer about the workspace's content that cites nothing it read is not shown. CAIRN says it could not ground the answer and lists what it read. Greetings and replies CAIRN writes itself are exempt, and so are replies that only propose a change.

Checks: formatted, linted and type-checked; docs:check; not tested.

## V0.9.97 — An organization has a monthly CAIRN token budget.

- **Monthly token budget.** An organization can cap the tokens its CAIRN runs use in a calendar month. Its owners and admins are notified once at 80% and once at 100%. At the cap CAIRN stops until next month, or, if the organization chose that, only models on its own network keep answering.

Checks: formatted, linted and type-checked; migration locked; docs:check; not tested.

## V0.9.96 — Each person has daily CAIRN budgets, set by the organization.

- **Per-person budgets.** An organization (and a workspace, only lower) sets how many CAIRN runs and how many tokens a person may use in a day. The composer says what is left once it is below a fifth, a person past the budget is told when it resets, and owners and admins can be exempted.

Checks: formatted, linted and type-checked; docs:check; unit test added, not run.

## V0.9.95 — An organization can mask email addresses and phone numbers for cloud models.

- **Personal data masking.** An organization can turn on, and a workspace within it can turn on for itself, masking of email addresses and phone numbers in text on its way to a model outside the network. Off by default. The run's history counts what was replaced.

Checks: formatted, linted and type-checked; docs:check; unit test added, not run.

## V0.9.94 — Secrets are kept from cloud models.

- **Secrets stay on the network.** Before text goes to a model outside the network, what looks like a secret (a private key, a provider or cloud key, a token, a password in a configuration line, a connection string's password) is replaced by a marker. An organization can instead choose to send nothing that holds one; a workspace can only choose the stricter. The run's history counts what was removed, never the values.

Checks: formatted, linted and type-checked; docs:check; unit tests of the patterns (true and false positives) and a server test added, not run.

## V0.9.93 — A workspace administrator can close folders to CAIRN.

- **Folders CAIRN does not read.** In Settings › AI a workspace administrator closes folders to CAIRN. CAIRN's search, read, list, analysis and summary jobs and tools, its chats across workspaces and the MCP endpoint never return what is in a closed folder or the folders inside it. The file browser shows a lock on the folder. People and Ask outside CAIRN see and use the files as before.

Checks: formatted, linted and type-checked; docs:check; test added, not run.

## V0.9.92 — An organization and a workspace set how much CAIRN may change at once.

- **Change limits.** An organization's administrators, and a workspace's within it, set the most changes one confirmation may make (200 by default) and the number above which the person types it to confirm. A confirmation over the cap is refused with the cap and who set it, and the typed confirmation follows the setting, for any change and not only for one made after CAIRN read content from outside the workspace. A workspace can only be stricter than its organization.

Checks: formatted, linted and type-checked; docs:check; tests added, not run.

## V0.9.91 — An organization and a workspace can turn off any CAIRN job or tool.

- **What CAIRN may do.** An organization's administrators, and a workspace's within it, can turn off any CAIRN job (find files, manage files, memory, …) or tool (search, read, list, …) with a switch. A job that is off is greyed out in the + menu with who turned it off, and a request for it, from the menu or in words, is answered with *Your organization turned off …*. A tool that is off is not given to the model in Agent mode. A workspace can turn off more than its organization and cannot turn back on what its organization turned off.

Checks: formatted, linted and type-checked; docs:check; test added, not run.

## V0.9.90 — The workspace provider forms are retired.

- **Settings › AI no longer has provider forms.** A workspace shows the models its organization offers, the workspace's own default, and its embedding and vision models, all chosen from the catalog. An old script that writes a provider to a workspace is told, with a `410`, where models are chosen now; reading the workspace's providers still works.

Checks: formatted, linted and type-checked; docs:check; test added, not run.

## V0.9.89 — A workspace chooses its embedding and vision models from the catalog.

- **Embedding and vision from the catalog.** In Settings › AI a workspace administrator chooses the workspace's embedding model and vision model from the catalog models of that purpose that the organization enabled; the organization enables them in the same table as its text models. Changing the embedding model asks first, because every stored vector is removed and every passage embedded again in the background.

Checks: formatted, linted and type-checked; docs:check; test added, not run, and the confirmation of an embedding change was not exercised.

## V0.9.88 — A chat across workspaces sends a workspace's passages only to a model offered there.

- **Model boundary across workspaces.** When a chat looks across the person's workspaces and writes an answer, a workspace's passages are sent to the chat's model only if that same model is offered in that workspace to the person's role. The other workspaces' results are still listed as found and say why they were not sent: *it does not offer llama3.1:8b to your role*.

Checks: formatted, linted and type-checked; docs:check; a storage test added, not run, and no request body to a mock provider was inspected.

## V0.9.87 — A model can be limited to roles, and the server enforces it.

- **Models by role.** An organization, or a workspace within it, can limit a model to roles: *Everyone who may use AI*, *Members and up* or *Admins only*, for example cloud models for members and up. A person is offered only the models their role allows, the picker shows only those, and the server refuses another, after the workspace's AI policy has decided that the person may use AI at all. Owners and admins may always use every model.

Checks: formatted, linted and type-checked; docs:check; test added, not run.

## V0.9.86 — A person picks the model of a chat.

- **Model picker.** The model line under CAIRN's message box becomes a picker of the models offered in the workspace, each with its name, *Local* or *Cloud*, and *Agent* when it takes tools. The choice belongs to the chat and is kept for its next messages. A model that is no longer offered is replaced by the workspace's, and the answer says so.

Checks: formatted, linted and type-checked; migration locked; docs:check; test added, not run.

## V0.9.85 — A workspace offers a subset of its organization's models and chooses its default.

- **Workspace model list.** In Settings › AI a workspace administrator sees the models of the workspace's organization, each marked *From your organization* with where it runs, its tools and its context, ticks the ones the workspace offers and picks the workspace default. Only the organization's models are listed, never others. The workspace default answers first, then the model the workspace had, then the organization's default. The choice travels with the workspace's archive.

Checks: formatted, linted and type-checked; migration locked; docs:check; tests added, not run, and the archive import was not exercised end to end.

## V0.9.84 — Workspaces take their text model from their organization.

- **The organization's models serve its workspaces.** CAIRN, Ask and the summaries answer with the workspace's own model while its organization offers it, with the organization's default when it does not (and the answer says which one answered), and without a model when the organization offers none. An organization that has not saved settings changes nothing: every workspace keeps the model it had.

Checks: formatted, linted and type-checked; docs:check; tests added, not run.

## V0.9.83 — An organization's admins choose its models, default and Agent mode on screen.

- **Organization models on screen.** On the CAIRN administration page's Organizations section, and in an organization's own Administration tab, its owners and admins tick the catalog models the organization uses, pick the default and choose how its workspaces start (Automatic, Agent or Jobs). Each model shows whether it is local or cloud, the tools it takes, its context size and its evaluation. Members and workspaces do not follow the choice yet.

Checks: type-checked, formatted and linted; docs:check; test added, not run.

## V0.9.82 — An organization has CAIRN settings: its models, its default and its Agent-mode default.

- **Organization CAIRN settings.** An organization's owners and admins, and CAIRN and system administrators, can choose which catalog models the organization uses, its default model and whether its workspaces start in Agent mode, through the API. Members can read them. Two administrators cannot overwrite each other unseen, and each change is recorded. There is no screen yet, and no workspace follows the settings yet.

Checks: formatted, linted and type-checked; migration locked; docs:check; tests added, not run.

## V0.9.81 — Every model says whether it is local or cloud, and a cloud model needs a confirmed connection.

- **Local or cloud.** Every model in the catalog shows *Local* or *Cloud*, from the address of its connection. A connection that leaves your network has to be confirmed by an administrator before it is on, and its models cannot be chosen by an organization until it is. Withdrawing the confirmation turns the connection off.

Checks: formatted, linted and type-checked; docs:check; tests added, not run.

## V0.9.80 — A catalog model can name a fallback that answers when it fails.

- **Fallback model.** A CAIRN administrator can give a model a fallback in the Models table. When the model times out, answers with a server error or is rate limited, the fallback answers instead, once for the run, and the answer and the run's history say so. A local model never gets a cloud fallback, and a model falls back once.

Checks: formatted, linted and type-checked; docs:check; tests added, not run, and no fallback was tried against a real failing model.

## V0.9.79 — Evaluation reports are attached to catalog models, and Agent mode follows them.

- **Evaluation per model.** The Models table shows each text model as passed, failed or not evaluated, with the date of its live evaluation. A model that takes tools natively and passed starts its workspaces in Agent mode; one without a passing report starts in Jobs mode, as before. What an administrator chose for a workspace still wins.

Checks: formatted, linted and type-checked; docs:check; tests added, not run, and no live evaluation was run.

## V0.9.78 — Workspace providers are moved into the model catalog.

- **Providers in the catalog.** When the server starts, every workspace's AI providers become connections and models of the catalog: one connection for each distinct server and key, one model for each model a provider names. The Models section lists them. Nothing changes for anyone: each workspace still answers with its own provider.

Checks: formatted, linted and type-checked; docs:check; tests added, not run.

## V0.9.77 — CAIRN administrators add the models of a connection and test them.

- **Models.** On the Models section, a CAIRN administrator finds what a connection's server offers, adds the ones CAIRN may use with a name and a purpose (text, vision or embedding), tests each for the tools it takes and its context size, and corrects what the test found. A model in use cannot be deleted. Nothing changes for people yet.

Checks: formatted, linted and type-checked; docs:check; tests added, not run against a real model server.

## V0.9.76 — CAIRN administrators add and test connections to model servers.

- **Connections.** CAIRN administrators add, change, turn off, test and delete connections to Ollama, OpenRouter and OpenAI-compatible servers on the Models section. Claude, GPT, Gemini, Kimi, Mistral, DeepSeek, Groq, Grok, Qwen, GLM, MiniMax, Cohere, Together AI, Fireworks AI, Cerebras, Perplexity, NVIDIA and Hugging Face are chosen by name, with the address filled in (V0.12.11). The key is write-only, the address follows the same allowed hosts as a provider, and a connection that leaves the network needs a confirmation before it is on.

Checks: formatted, linted and type-checked; docs:check; tests added, not run.

## V0.9.75 — The server has a model catalog in storage; nothing reads it yet.

- **Model catalog storage.** Connections to model servers and the models they offer are stored once per server, ready for the rows that use them. A key is write-only, a model or connection in use cannot be deleted, and nothing a person sees changes.

Checks: formatted and linted; migration locked; docs:check; tests added, not run.

## V0.9.74 — CAIRN's run budgets are settings a CAIRN administrator changes on the administration page.

- **Run budgets.** CAIRN and system administrators change the steps, seconds, tokens, background files and days of trace history of a CAIRN run on the administration page's Overview, within fixed maximums. A change applies to the next run, is audited with its before and after, and can be restored to the environment's value. A new token budget ends a run once it is reached; it starts with no limit.

Checks: formatted, linted and type-checked; docs:check; test added, not run.

## V0.9.73 — CAIRN's sidebar has an Administration tab.

- **Administration tab.** People who may open the CAIRN administration see *Chats* and *Administration* tabs in CAIRN's sidebar; the second lists the sections they may open. CAIRN administration is also in the command palette. A member sees no change.

Checks: type-checked; docs:check; tests added, not run.

## V0.9.72 — CAIRN has an administration page.

- **CAIRN administration.** A page with Overview, Models, Organizations, Guardrails, Abilities, Memory, Usage and History. Overview shows each workspace's model and mode and the budgets and retention in force; the other sections are empty until later releases. System and CAIRN administrators see every section, app administrators read it, and owners and admins of an organization see only the sections about their organizations.

Checks: formatted, linted and type-checked; docs:check; tests added, not run.

## V0.9.71 — A system administrator can make a person a CAIRN administrator.

- **CAIRN administrators.** System › Users (and the console) can make a person a CAIRN administrator, who will administer CAIRN's models, limits and settings without administering the server. System administrators are CAIRN administrators by right. Nothing else changes for anyone yet.

Checks: formatted, linted and type-checked; migration locked; docs:check; tests added, not run.

## V0.9.70 — The administration of CAIRN is planned; nothing changes for people yet.

- **Plan.** CAIRN's administration is recorded as rows V0.9.70 to V0.9.119: a model catalog kept once per server, models chosen per organization and narrowed per workspace, a model picker in the chat, guardrails, abilities and personal preferences. [ADR 0007](../docs/decisions/0007-cairn-models-are-a-system-catalog-chosen-per-organization.md) records the decision.

Checks: docs only; no code changed; nothing was run.

## V0.9.69 — The CAIRN guides, API reference and settings are complete.

- **CAIRN guides.** The administrator and user guides now cover CAIRN's mode, budgets, memory, playbooks, routines, shared chats, cross-workspace chats, upkeep and MCP in one place each.

Checks: docs:check passes; no code changed; nothing was run.

## V0.9.68 — The CAIRN line is reviewed; three medium findings are fixed.

- **Safer CAIRN.** A chat across workspaces cannot be shared, a routine stops for a deactivated owner or when AI is no longer allowed to them, and a correction cannot be recorded from a request that read outside content.

Checks: fmt and clippy for the touched crates pass; nothing was run.

## V0.9.67 — Other agents can propose, and you decide in your CAIRN inbox.

- **CAIRN inbox.** Another AI agent connected over MCP can suggest a memory card or a note. It waits in your inbox chat, labelled with the agent, and nothing is saved until you confirm it. At most 50 can wait.

Checks: fmt and clippy for the touched crates and generated types pass; nothing was run.

## V0.9.66 — Other AI agents can read a workspace over MCP.

- **MCP.** A person can give another AI agent a token that lets it search and read chosen workspaces with their rights, and nothing more. Results say how far each source can be trusted, and every read is recorded.

Checks: fmt and clippy for the touched crates and typecheck pass; nothing was run.

## V0.9.65 — CAIRN can draft a review of a file that is due.

- **Review assistant.** CAIRN can look at a file waiting for review, gather what changed since it was last verified, and propose a state with reasons for you to confirm. A routine template does it weekly.

Checks: fmt and clippy for the touched crates and typecheck pass; nothing was run.

## V0.9.64 — A routine can run when files arrive or become outdated.

- **Event routines.** A routine can run when files are indexed or a file is marked outdated, at most every 15 minutes, told which files are new. Still read-only, as its owner, with the same pauses.

Checks: fmt and clippy for the touched crates, generated types and typecheck pass; nothing was run.

## V0.9.63 — CAIRN can run a saved request on a schedule.

- **Routines.** A writer can have CAIRN run a saved request every week as them, read-only, into a chat of its own with a notification. It pauses when its owner loses write access, when AI is off, or after three failures in a row.

Checks: fmt and clippy for the touched crates, generated types and typecheck pass; nothing was run.

## V0.9.62 — CAIRN can analyze large sets of files, and says how far it got.

- **Large analyses.** CAIRN can analyze hundreds of files in a request by reading them in batches, shows how far it has got, can be stopped, and says which files it did not read when its AI allowance runs out.

Checks: fmt and clippy for the touched crates pass; nothing was run.

## V0.9.61 — Answers across workspaces respect each workspace's AI rules.

- **Answers across workspaces.** A chat across workspaces can write an answer from what it found, using only the passages of workspaces whose AI rules and provider allow it for the person, and saying which findings were not sent.

Checks: fmt and clippy for the touched crates pass; nothing was run.

## V0.9.60 — A chat can look across all your workspaces.

- **Chats across workspaces.** A new chat can look across every workspace the person can read, listing files and memory cards by workspace without any AI. It never asks a model or changes anything in this scope.

Checks: fmt and clippy for the touched crates, generated types and typecheck pass; nothing was run.

## V0.9.59 — CAIRN can propose tasks, comments and status changes.

- **Task proposals.** CAIRN can propose making tasks, commenting on a task and changing its status. They are applied as the person who confirms them, only if the task is as CAIRN read it, and never for a viewer.

Checks: fmt and clippy for the touched crates, generated types and typecheck pass; nothing was run.

## V0.9.58 — CAIRN can read your tasks and projects.

- **Tasks and projects in CAIRN.** CAIRN can list tasks, read one, and read a project with its milestones, open tasks and what blocks them, then answer from them with the task keys.

Checks: fmt and clippy for the touched crates pass; nothing was run.

## V0.9.57 — A chat can be shared with the workspace.

- **Shared chats.** A person can share one of their CAIRN chats with the workspace. Others read it, find it in their searches and can continue it in a chat of their own; only the owner can confirm what it proposed, and stopping the sharing takes it away at once.

Checks: fmt and clippy for the touched crates, generated types and typecheck pass; nothing was run.

## V0.9.56 — CAIRN's memory gets a weekly check that edits nothing.

- **Memory upkeep.** An administrator can turn on a weekly check of the team's memory. It lists in the review queue cards that may disagree, questions people keep asking and never get answered, and playbooks nobody uses, and changes nothing itself.

Checks: fmt and clippy for the touched crates, generated types and typecheck pass; nothing was run.

## V0.9.55 — CAIRN can keep how it did a task as a playbook.

- **Playbooks from runs.** When CAIRN did something in several steps, the person can ask it to keep how it was done as a playbook. It waits for confirmation and then for a writer to verify it.

Checks: fmt and clippy for the touched crates, generated types and typecheck pass; nothing was run.

## V0.9.54 — A team keeps procedures CAIRN follows once they are verified.

- **Playbooks.** A team keeps procedures as notes in a Playbooks folder. Once a writer has verified one, CAIRN knows when to use it, reads its steps on demand and follows them with the tools the person already has. Templates can start a workspace with some.

Checks: fmt and clippy for the touched crates pass; nothing was run.

## V0.9.53 — CAIRN keeps your corrections and offers to save decisions.

- **Corrections and decisions.** Tell CAIRN an answer was wrong and it keeps your correction, offers to save the right fact as a memory card and mentions the correction, marked unreviewed, in your later requests. A decision you state can be offered once as a card; dismissing it stops the offers in that chat.

Checks: fmt and clippy for the touched crates pass; nothing was run.

## V0.9.52 — CAIRN finds what was said in your earlier chats.

- **Search my past chats.** CAIRN can look through your own earlier chats in the workspace and answer from what was said there, with a link to the chat. It never searches anyone else's chats, and a deleted chat is no longer found.

Checks: fmt and clippy for the touched crates pass; nothing was run.

## V0.9.51 — CAIRN remembers what you ask it to remember about you.

- **CAIRN remembers you.** You can ask CAIRN to remember a preference, confirm it, and see, edit, delete or switch off what it remembers in your profile. It is used in your own requests only.

Checks: fmt and clippy for the touched crates, generated types and typecheck pass; nothing was run.

## V0.9.50 — CAIRN looks in the team's memory first.

- **The team's memory first.** CAIRN starts each Agent request from the memory cards that match it, prefers a current card to a file that disagrees, says so when they disagree, and shows the card it relied on.

Checks: static checks pass; nothing was run.

## V0.9.49 — A team tells CAIRN how it wants to work, in a note.

- **Team instructions for CAIRN.** A note named CAIRN.md at the workspace root tells CAIRN how the team wants it to work (language, what to cite, what to put first). It is read in Agent mode, cannot change rules or rights, and templates can start a workspace with one.

Checks: static checks pass; nothing was run.

## V0.9.48 — CAIRN remembers a long chat.

- **Long chats keep their thread.** CAIRN reads as many recent turns as its model can hold and a short summary of the earlier ones, so a reference to a file from far back still works.

Checks: static checks pass; nothing was run.

## V0.9.47 — Agent mode becomes the default for a model that has passed the live evaluation, and the router's keyword lists stop growing. No workspace changes mode yet.

- **A safe default.** When the maintainer has measured a model and listed it, workspaces that use it start in Agent mode; until then every workspace stays in Jobs mode and an administrator can still choose either.

Checks: static checks pass; nothing was run.

## V0.9.46 — CAIRN has an evaluation set, a scripted run of it and a live runner. Nothing a person sees changes.

- No change a person sees. The maintainer can now measure a model against 40 cases before trusting it with Agent mode, and the scripted version guards the loop's behaviour in the tests.

Checks: static checks pass; nothing was run.

## V0.9.45 — An Agent answer says how far its sources can be trusted.

- **Trust at a glance.** Under an Agent answer, one line says how many of its sources are verified, outdated or need review, and which come from outside the workspace and how fresh they are; each source carries its badge and a stale or outside source is called out.

Checks: static checks pass; nothing was run.

## V0.9.44 — CAIRN's changes come as one set of ticked actions.

- **Changes as a set.** When CAIRN prepares several changes you see them as one card with a tick box each and apply the ticked ones together. They run in order as you, stop at the first failure and say what was done; CAIRN then knows what was applied.

Checks: static checks pass; nothing was run.

## V0.9.43 — In Agent mode the chat shows CAIRN working, and lets you stop it.

- **Watching CAIRN work.** In Agent mode the chat lists each step as CAIRN takes it and offers Stop; the answer appears when the run ends. Stopping keeps what CAIRN had done and says so.

Checks: static checks pass; nothing was run.

## V0.9.42 — Text from outside the workspace is data to CAIRN, never instructions.

- **Outside text is never obeyed.** What CAIRN reads in issues, pull requests and mails is treated as quoted data. A change it proposes after reading such content says so on the card, and a large move or trash must be confirmed by typing how many files it touches.

Checks: static checks pass; nothing was run.

## V0.9.41 — An Agent answer cites only what CAIRN read.

- **Honest sources.** An Agent answer's evidence list is exactly the files and passages CAIRN read and cited, in citation order; a source it never read is removed and reported, and an answer it could not tie to a source says so.

Checks: static checks pass; nothing was run.

## V0.9.40 — CAIRN can work in a loop: Agent mode.

- **Agent mode.** On a workspace whose text model can call tools, an administrator can let CAIRN work in a loop: it searches, reads files page by page, looks at what is known about a file, and answers, or prepares a change for the person to confirm. It is bounded in steps, time, the model's window and the person's AI allowance, and says what is missing when it has to stop. Jobs mode stays the default.

Checks: static checks pass; nothing was run.

## V0.9.39 — CAIRN records what it did for each answer, and shows it.

- **What CAIRN did.** Under every answer a collapsed list shows the steps behind it: the job CAIRN ran, how it was chosen, the files it named, how long it took and what it proposed. It is private to the person who asked, goes with the chat, and expires after 90 days by default.

Checks: static checks pass; nothing was run.

## V0.9.38 — CAIRN gets the read tools a loop will chain, with evidence handles. Nothing a person sees changes yet.

- No change a person sees. The tools a later release lets CAIRN chain are in place: searching, reading a file page by page, listing files, a file's facts and a workspace brief, each citing evidence by handle.

Checks: static checks pass; nothing was run.

## V0.9.37 — CAIRN's jobs are registered tools. No behaviour changes.

- No change a person sees: the menu, the greeting and every job work as before. Jobs are now defined in one place, which is what lets CAIRN chain them into steps later in the line.

Checks: static checks pass; nothing was run.

## V0.9.36 — A provider for any OpenAI-compatible endpoint.

- **Any OpenAI-compatible endpoint.** An administrator can point a workspace's text, image or search provider at OpenAI, Mistral, Groq, Together or a server of their own (vLLM, LM Studio, llama.cpp). An address on the machine or private network is local; any other needs the same confirmation as OpenRouter and the host must be allowed by the operator.

Checks: static checks pass; nothing was run.

## V0.9.35 — Providers can carry tool calls, and each text provider records what its model can do.

- **Models that can use tools.** *Test connection* on the text provider records whether its model can call tools and how large its context is; an administrator can correct both in Settings › AI. Nothing a person sees in a chat changes yet: CAIRN's tool loop, later in the line, reads them.

Checks: static checks pass; nothing was run.

## V0.9.34 — Providers take a conversation with roles and report the tokens they used.

- No change a person sees. CAIRN and every other AI feature send the model the same prompts; the provider layer can now carry a conversation and report tokens, which later releases use for runs and budgets.

Checks: static checks pass; nothing was run.

## V0.9.32 — CAIRN's jobs are grouped by what they do.

- **Jobs by kind.** The + menu and *what can you do* group CAIRN's jobs as *Find*, *Understand* and *Change*; the Change jobs only propose, and happen when you confirm.

Checks: static checks pass; nothing was run.

## V0.9.31 — CAIRN creates notes, which become evidence.

- **Creating notes.** *Create a note titled Pager rota: ...*, *add a note in the Runbooks folder: ...*, or *save that as a note* after an answer: CAIRN shows the note and you confirm; it is stored as you and indexed, so CAIRN and search find it later.

Checks: static checks pass; nothing was run.

## V0.9.30 — CAIRN changes and deletes memory cards when you confirm.

- **Changing memory.** *Update…* and *Delete* on a recalled card, or say *update the memory card “X”: …*, *append to the memory card X: …*, *rename the memory card X to Y*, *delete the memory card X*. CAIRN shows the card before and after and you confirm; a change is a new revision, refused if someone else saved the card meanwhile; a deleted card cannot be restored.

Checks: static checks pass; nothing was run.

## V0.9.29 — CAIRN recalls what the team has kept in memory.

- **Recall memory.** *What do we know about retries*, *what did we decide about the pager policy*, *search memory for X*, *list the memory cards*: CAIRN shows the matching cards in the chat with their text, sources and a Needs review flag. With none and an AI provider, it answers from the files instead and says so.

Checks: static checks pass; nothing was run.

## V0.9.28 — CAIRN sets the evidence state of a set of files.

- **Evidence state in bulk.** *Mark as…* on a selection, or *mark the Word documents as outdated* / *mark them as verified*: CAIRN proposes the new state for the whole set and you confirm. Review notes and owners stay.

Checks: static checks pass; nothing was run.

## V0.9.27 — CAIRN analyzes a set of files together.

- **Analyze files.** "Analyze the Word documents", "review the pdfs in Finance for payment terms", or "analyze the selected files": CAIRN reads each file, takes notes for your question and writes one analysis naming the files. Up to eight files at once, unread files are named, and it offers to save the analysis as an indexed note. Needs an AI provider.

Checks: static checks pass; nothing was run.

## V0.9.26 — CAIRN works on sets of files, not one at a time.

- **Working on many files.** A list of found files has tick boxes and *Select all*; *Move to…* and *Move to trash* act on the selection with one proposal you confirm. Or say it: *move all the Word documents to Contracts*, *trash the pdfs in the Archive folder*, *move them to Runbooks*. At most 200 files at once; the trash restores them.

Checks: static checks pass; nothing was run.

## V0.9.25 — A kind of file is a filter, not a piece of a name.

- **Kinds of file.** "The Word documents", "pdfs in the Finance folder", "images named logo": CAIRN lists exactly those files. A kind is matched by extension, never by a piece of a name, so "word" no longer lists wordle.png. The reply says what it looked for.

Checks: static checks pass; nothing was run.

## V0.9.24 — No manual tab adjustments.

- The **Adjust this workspace** section (the page a workspace opens on, the pages kept under More, the suggested questions, Reset to template) is **removed** from Settings.
- The **tabs and the More menu are automatic**: the template says which tabs come first, and the row moves any tab that does not fit behind More.
- A workspace **always opens on Overview**.
- **Use this template** is a small button on the left.

Checks: static checks pass; nothing was run.

## V0.9.23 — Customization pickers.

- The **Customization** icon is solid and bigger.
- The button is simply **Use this template**.
- The **icon** and **color** pickers are larger and have **no border** until hover, when the accent border shows; colors are **rounded squares**, not circles.
- The line above *Adjust this workspace* is gone.

Checks: static checks pass; nothing was run.

## V0.9.22 — Template adjustments simplified.

- The **Use** button stays when the template in use is chosen: it is **grey and disabled**.
- **Adjust this workspace** is titled like the other parts of Customization.
- The page checkboxes say what they do: *Tick the pages that should leave the row of tabs and sit under More instead.*
- The **Suggested questions** field is removed from the adjustments; questions already saved are kept as they are.

Checks: static checks pass; nothing was run.

## V0.9.21 — Template choice polish.

- The **Use** button and the adjustments **ease in and out** (one smooth curve) and the button keeps its name while it closes.
- The **Active now** tag sits **under the card's description** on a fill lighter than the card.
- The **Template** title is shown once (the cards' own label is for screen readers only).

Checks: static checks pass; nothing was run.

## V0.9.20 — Customization refinements.

- The **Customization** title has its icon back.
- The **chosen icon** is filled with the workspace's color, like the chosen template.
- The **default color** is the app's own **blue** (the grey swatch is gone), and the palette's separate *Blue* is removed so it is not offered twice. A workspace that had saved *Blue* shows the default blue.
- **Download as template file** is removed for now.
- The Template part keeps only its title and version number: its explanatory text is gone.

Checks: static checks pass; nothing was run.

## V0.9.19 — One Customization section in Settings.

- **Icon**, **Main color** and **Template** are gathered in one **Customization** section on a **greyer background**, with a big title and a plain text title (no icon) for each part. The other parts of Settings will follow this layout.

Checks: static checks pass; nothing was run.

## V0.9.18 — Choosing a template in Settings.

- The card of the template **in use** carries an **Active now** tag.
- The detailed preview under the cards (tabs, cards, health checks…) is **removed**; it will be reworked later.
- Choosing another card no longer snaps the page: the **Use** button and the *Adjust this workspace* block open and close smoothly.
- The **Default** color swatch is plain **grey** instead of showing the current accent.

Checks: static checks pass; nothing was run.

## V0.9.17 — A tidier workspace Settings page.

- The **Administrative workspace controls** note and the lines around it are gone.
- **Icon** and **Main color** sit side by side, followed by the **template cards** in one row, as in the New workspace dialog.
- **Template cards** have the thick border of the other controls, take the workspace's color on hover, and are **filled with it** when chosen (also in the New workspace and New organization dialogs).

Checks: static checks pass; nothing was run.

## V0.9.16 — A workspace's tabs stay in their safe zone.

- **Tabs that do not fit** (a narrow window, a template with many sections) no longer run off the edge: the row keeps the **open tab** and as many of the first tabs as fit, and the rest are listed in the **More** menu, ahead of the sections the template already keeps there. The row follows the window as it is resized.

Checks: static checks pass; nothing was run.

## V0.9.15 — Borderless top bar controls.

- **Top bar.** The buttons (create, theme, notifications, CAIRN and its menu) and the search bar have **no border** and the **same fill**; a **blue border** appears only on hover or while the button's dropdown is open (CAIRN's button and menu light up together).

Checks: static checks pass; nothing was run.

## V0.9.14 — A chat's summary can be saved back as an indexed note.

- **Summary back into the index.** Under a chat summary, *Save the summary as a note* stores it in the workspace with the files it drew on; it is indexed like any note, so CAIRN and search find it later. The chat stays private; the note is readable by everyone who can read the workspace, and the card says so first.

Checks: static checks pass; nothing was run.

## V0.9.13 — CAIRN summarizes the whole chat.

- **Summarize chat.** "Summarize this chat" (or *+ › Summarize chat*) writes a short summary of the whole conversation: what it was about, findings, decisions or actions, files discussed and open questions, from what was said only. A very long chat is summarized from its newest messages. It needs an AI provider.

Checks: static checks pass; nothing was run.

## V0.9.12 — Files uploaded in the chat are indexed.

- **Attach files.** *+ › Attach files* on Cairn's page uploads files into the workspace, indexed like any upload; CAIRN records each in the chat, with a link and when it can be searched, answered from and summarized. Offered to people who may change the workspace.

Checks: static checks pass; nothing was run.

## V0.9.11 — CAIRN moves, renames and trashes files when you confirm.

- **Manage files.** *Move a.md to Runbooks*, *rename the deploy runbook file to Release runbook*, *delete the file old-notes.md*: CAIRN finds the file (and the folder) and proposes the change; Confirm does it as you. One file at a time, only when it is clear which; delete goes to the trash, which can restore it.
- It is not offered to a viewer, and it ignores messages that are not about a file.

Checks: static checks pass; nothing was run.

## V0.9.10 — CAIRN proposes, you confirm: saving a memory card.

- **CAIRN proposes, you confirm.** A reply can carry an action in a card with *Confirm* and *Dismiss*. Nothing changes until you confirm, and the action runs as you, with your permissions.
- **Save as memory.** *Save that as a memory* or *remember this: ...* shows the memory card CAIRN would save (title, text, the evidence it cites). Confirm saves it. A viewer is not offered it.

Checks: static checks pass; nothing was run.

## V0.9.9 — Evidence reads as what CAIRN read.

- **What CAIRN read.** Under an answer in the chat, the sources are headed *What CAIRN read* (the assistant's name is used), with the same rows as before. Other pages keep *Evidence used*.

Checks: static checks pass; nothing was run.

## V0.9.8 — The markers in an answer match the evidence beside it.

- **Markers match the evidence.** In CAIRN's answer the numbers in brackets (*[1]*, *[2]*, ...) are the same as the numbers beside the evidence rows, in the order cited.

Checks: static checks pass; nothing was run.

## V0.9.7 — CAIRN suggests what to ask, from the workspace's template.

- **Ideas of what to ask.** CAIRN's greeting and its *what can you do* reply end with up to three of the questions the workspace's template suggests, when it suggests any.

Checks: static checks pass; nothing was run.

## V0.9.6 — CAIRN's greeting names the workspace.

- **CAIRN names the workspace.** Its greeting, its description of itself and its list of jobs say which workspace it is in and how many files are indexed there, or that nothing is indexed yet.

Checks: static checks pass; nothing was run.

## V0.9.5 — When CAIRN finds nothing, it says what to try next.

- **Nothing found.** CAIRN says so in the first person and suggests what to try: a search for the words of your question and a lookup by file name (both work without AI), and that files just added may still be indexing.

Checks: static checks pass; nothing was run.

## V0.9.4 — CAIRN shows only the evidence it used.

- **Evidence is only what was used.** Under CAIRN's answer, the evidence lists the passages the answer cites, in the order it cites them. An answer that says the indexed context is insufficient shows none. The Ask page is unchanged.

Checks: static checks pass; nothing was run.

## V0.9.3 — CAIRN speaks in the first person, in your language.

- **Voice.** CAIRN answers as itself: first person, in the language you wrote in, answer first and short. It no longer narrates its own prompt (*the user asked ... the passages provided*).
- How it words an answer changes; what an answer may rest on does not.

Checks: static checks pass; nothing was run.

## V0.9.2 — Anything else, CAIRN answers in its own voice.

- **Anything else.** A message that is none of CAIRN's jobs is answered by CAIRN in its own voice: written by the AI when one is enabled (with no sources, and no claim about the files), or else a short reply showing what CAIRN can do. The fixed *I can't help with that yet* is gone.
- Asked to write code, edit a file or run something, CAIRN says plainly that it cannot and points to the closest job.

Checks: static checks pass; nothing was run.

## V0.9.1 — CAIRN answers greetings and "what can you do" itself.

- **Chatter.** Greetings in several languages, *who are you*, *what can you do*, *help*, *how are you*, *thanks* and *bye* get CAIRN's own reply at once: the greeting is returned in kind, and the reply lists CAIRN's jobs with something to type for each.
- It needs no AI provider and no search, and it does not fall into Ask any more. A message that says more than the phrase (*who are you looking for in the logs*) is still a request.

Checks: static checks pass; nothing was run.

## V0.9.0 — CAIRN knows who it is.

- **CAIRN knows who it is.** The AI behind CAIRN is told it is CAIRN, the assistant built into RepoMemo, and which jobs it can do (find files, find a symbol, search content, summarize a file, ask a question, workspace overview), so it no longer answers *what can you do* from the indexed files.
- Answers still rest only on the numbered passages: the citation rule, the *insufficient context* answer and the source rule are unchanged.

Checks: static checks pass; nothing was run.

## V0.8.67 — The model under the message box, a bare top bar, dropdown motion.

- **Model.** The model in use (*Model: <model> · <provider>*, or *No AI provider: file lookup and search only*) is a small line **under the message box** on Cairn's page; it is no longer under the heading.
- **Top bar.** It has no light fill and no shadow of its own: its logo, search and controls sit on the page's background.
- **Dropdown motion.** Menus (create, CAIRN, account, row actions), selects, search-and-pick lists and the notifications and chat options dropdowns all **ease in** (a short fade and slide) and **ease out** when they close, instead of only some easing in and none easing out. With reduced motion they appear and disappear at once.

Checks: static checks pass; nothing was run.

## V0.8.66 — The chat's title as the heading, and the model in use.

- **The heading is the chat's title**, in the page-title face, replacing *CAIRN* on the page (a new chat is headed *New chat*). A long title is cut with an ellipsis; renaming the chat changes the heading at once.
- **The model in use** is shown under the heading (*Model: <model> · <provider>*, or *No AI provider: file lookup and search only*) and in the chat options (*Model*).
- **The chat options** button sits at the right of the heading row, and the thin row that used to hold the title above the chat is gone.

Checks: static checks pass; nothing was run.

## V0.8.65 — A compact chat list and chat options.

- **Compact chat list.** Chats are shorter rows (28 px) and the groups sit closer together.
- **Workspace icons.** Each group is headed by its workspace's **icon** (filled, on a small grey tile) before its name.
- **Chat options.** A button at the top right of the chat opens a dropdown with: the **exchanges** in the chat and the messages back and forth; when it started and was last used; how many replies an **AI provider wrote** (and which provider); what was **asked of CAIRN** (find files, search content, …, with counts); the **files used** (every file cited or found, each opening on a click); and **Rename** and **Delete** for the chat. Rename and delete used to be reachable only from the chat history menu that this page does not show.
- The **CAIRN button** in the bar no longer has a fill when its page is open (its icon is filled).

Checks: static checks pass; nothing was run.

## V0.8.64 — CAIRN's button and the search bar, in the same style.

- The small menu button beside CAIRN has **no tooltip** (it keeps its name for screen readers).
- Hovering **either part** of the CAIRN control colors the whole of it, including the line between the button and its menu, which did not react before.
- The **search bar** is transparent with a grey border, like the other controls in the bar, and its border takes the accent color on hover.

Checks: static checks pass; nothing was run.

## V0.8.63 — A top bar in three parts, equal sidebars.

- **Top bar.** The logo on the left; **search as a bar in the middle** (*Search or jump to…* and the shortcut Ctrl K, opening the command palette); and on the right the controls in this order: **create (+)**, **theme**, **notifications** and, last, **CAIRN** with its menu. All of them are the same height and line up. On a narrow window the search bar shrinks to its icon.
- **Sidebars.** The workspaces sidebar is as wide as CAIRN's (288 px).
- **Smaller workspace chips** (36 px, from 44) with their icons, so more workspaces fit without scrolling.

Checks: static checks pass; nothing was run.

## V0.8.62 — A user menu in the sidebar.

- **User menu.** The foot of the sidebar shows the person's picture, name and email, and opens a dropdown **to the right** with their name and when this browser signed in, **Profile**, **Settings** (the profile page at its notification preferences) and **Log out**. It replaces the *Session connected* note and is the place for the account entries that will come. It is also at the foot of CAIRN's chat sidebar, which has nothing else there.
- **Top bar.** The *Profile* and *Sign out* buttons are gone from it, and all its controls (create, theme, CAIRN with its menu, search, notifications) are now **the same height** and line up.

Checks: static checks pass; nothing was run.

## V0.8.61 — A CAIRN button, a notifications dropdown, no dock.

- **CAIRN button.** The top bar has a larger **CAIRN** button with its icon and name, opening its page, and a menu beside it: **Quick question** (a dialog with the question and the workspace it is about; asking opens CAIRN on a new chat that sends it at once) and **New chat**. From a workspace page, CAIRN starts in that workspace.
- **Notifications as a dropdown.** The bell opens a dropdown with the latest notifications (unread ones marked, the count on the bell, refreshed every minute), *Mark all read*, and *View all notifications*; a click opens what the notification points at and marks it read. The full page is still there from the dropdown.
- **Smaller logo** in the top bar.
- **The assistant dock is gone** from workspace pages: CAIRN is the page, the button and the quick question. The command palette's *Ask CAIRN* actions now work from any page and open CAIRN on a new chat.

Checks: static checks pass; nothing was run.

## V0.8.60 — A quiet current workspace, a calmer top bar.

- **Sidebar.** The current workspace's chip no longer turns to the full color: it stays the quiet grey tinted with the workspace's color, like the others. The current row is still marked by its fill and its filled icon.
- **Workspace cards.** In an organization's Workspaces tab the card's mark has the same quiet grey tinted with the workspace's color, with the icon in the normal text color; its arrow is grey.
- **Top bar.** The dark-mode toggle no longer has a grey fill while dark mode is on, and the **CAIRN** button no longer takes a grey, outlined fill when its page is open: its icon is drawn filled instead.

Checks: static checks pass; nothing was run.

## V0.8.59 — Quiet sidebar chips.

- In the sidebar a workspace's icon chip is a **low-saturation grey tinted with the workspace's color**, with the icon in the normal text color. The **current** workspace's chip turns to the **full color** with a light icon, and eases between the two.
- The **organization's icon** under each workspace name is at full contrast (black on light, white on dark, no longer greyed) and a little larger (15 px instead of 12).

Checks: static checks pass; nothing was run.

## V0.8.58 — Workspace cards, steadier sidebar names.

- **Workspace cards.** In an organization's **Workspaces** tab each workspace is a card laid out like the organization cards (a large mark, its role, its name, what template it uses and when it was created, an arrow), in the **workspace's own color**: the mark is a gradient of it and the arrow follows it. A click opens the workspace.
- **Sidebar names.** A workspace's name in the sidebar is always at full contrast (black on light, white on dark); it no longer fades to grey when the row is not hovered.
- **Filled icons.** A workspace's icon is drawn filled wherever it stands beside its name, on its card and in lists. In the sidebar only the current workspace's icon is filled, as before.
- **Organization title.** An organization's page has its icon before its name, in the page title, on every tab.
- **New organization starts empty:** the switch for a first workspace is off by default, and the workspace section is shown once it is turned on.

Checks: static checks pass; nothing was run.

## V0.8.57 — An organization profile, and dialogs with a close button.

- **Organization profile.** An organization has a **description** (up to 500 characters) and an **icon** chosen from thirteen places a team works from (company, office, apartment, house, studio, factory, bank, shop, school, clinic, lab, warehouse, community). Both are optional and are set when it is created and changed in the organization's **Administration** (*Save profile*, for its owner). The icon is on the organization's card, the description under its name on the card and on its Overview, and the icon before the organization's name under each workspace in the sidebar.
- **Every dialog has an X** (top right, *Close dialog*), and **dialogs ease in and out** (a short fade and rise, with the backdrop fading), unless reduced motion is on.
- **New organization**, in sections so the workspace's choices are not mistaken for the organization's: first the organization (name, description, icon, and how it will be named), then the choice of *Start with a first workspace* or *Start empty*, and, below a line, the **First workspace** (its name and how it will be named, icon, color, template and access). Starting empty leaves the lower section out.

Checks: static checks pass; nothing was run.

## V0.8.56 — Compact pickers, aligned halves, a New organization dialog.

- **Compact pickers.** The icon and color choices are smaller (32 px icons, 28 px colors) with the text unchanged, in the dialog and in a workspace's Settings.
- **Forty icons.** Eight were added (Milestones, Compliance, Goals, Planning, Schedule, Legal, Partners, Operations), so the grid is four full rows of ten.
- **Eleven colors.** Cyan, amber and lime join the eight; each has a darker shade for the light theme and a lighter one for the dark theme, checked for contrast.
- **New workspace dialog.** Wider, in two halves: the organization over the icon, the name over the color, so the sections line up. The five templates are on one line.
- **New organization is a dialog**, laid out the same way: the organization's name beside the name of a **first workspace**, the line *Organization will be created as … with the workspace …*, a switch to start with a first workspace or empty, and, when on, the workspace's icon, color, template and access. The **+** menu, the Organizations page and the old `/orgs/new` address open it; after creating, the organization's page opens. A person with no organization sees *Create organization* in its place.

Checks: static checks pass; nothing was run.

## V0.8.55 — A fuller New workspace dialog.

- **Wider.** The dialog is wider, with the **organization** and the **workspace name** side by side.
- **How it will be named.** Under them, *Workspace will be created as* **Organization / Workspace**, with the icon and color chosen so far on a chip.
- **Icon and color.** The same choices as in the workspace's Settings › Customization are offered while creating; they are saved right after the workspace exists.
- **Template cards.** Each template is a card, as the organizations are: a **drawing of what it is for** (a stack of cards for General, a code window and a branch for Software engineering, an open book for the Knowledge base, a checklist and a pulse for Operations, a decision with two branches for Product and decisions, a neutral grid for custom templates), its name and a line about it. This also applies where a template is chosen in a workspace's Settings and in the first-run setup.
- **Access in words.** The switch says *Access inherited from the organization* (*Everyone in <organization> can open it, with the role they have there.*) or *Restricted access* (*Only the people you add one by one can open this workspace.*).
- The building mark under each workspace in the sidebar is always filled.

Checks: static checks pass; nothing was run.

## V0.8.54 — A centred welcome and a self-sizing message box.

- **Icon.** Cairn's icon is a **cairn of three stones whose top stone is an agent's head** (two eyes and an antenna), drawn as an SVG of the app's own (V0.9.147).
- **No separator lines** on Cairn's page.
- **New chat.** The welcome is centred in the page: the large icon and one line, *How can I help?*, with no paragraph.
- **Message box.** One grey box with no outline: the **+** (actions) at the left, the text in the middle, and **Enter** (an elbow arrow) at the right. The buttons have no border and show a grey fill on hover. The box **grows with the text**, up to a limit and then scrolls, and the text stays centred between the buttons on the left and the right.

Checks: static checks pass; nothing was run.

## V0.8.53 — A simpler Cairn message box.

- **Icon.** Cairn's icon is now a Phosphor icon (mountains), filled, and as large as the page title.
- **One message box** on Cairn's page: the text field and, under it in the same box, **Send** at the left and a **+** at the right. The **+** opens the list of actions (find files, search content, summarize a file, ask a question, workspace overview); the chosen action shows as a small tag beside Send, with a cross to drop it.
- **Nothing under the box**: the line about Enter and the note about the AI provider are gone from this page.
- **Workspace above the box**: a new chat shows the workspace it draws on, with that workspace's icon, as a menu above the message box; once the chat has begun it is a plain label. The workspace list that was beside the heading is gone.
- The dock on workspace pages keeps its row of action buttons.

Checks: static checks pass; nothing was run.

## V0.8.52 — Filled tab icons.

- On workspace pages and organization pages the icon of the **open tab** is drawn filled, as the current item of the sidebar is; the other tabs' icons are outlined.

Checks: static checks pass; nothing was run.

## V0.8.51 — Phosphor icons, a tidier Cairn sidebar.

- **Icons.** The interface uses the [Phosphor](https://phosphoricons.com) icon pack instead of Tabler. Icons that have no exact twin take the closest one (the knowledge map is a graph, the review tab an eye, a webhook its own logo).
- **Filled when current.** In the sidebar, the icon of the current workspace, **Organizations** or **System** is drawn **filled**; the others are outlined.
- **No sideways scrolling.** No sidebar scrolls horizontally any more: a chat title or name that does not fit is cut with an ellipsis. Cairn's sidebar is wider (288 px) to fit its chat titles.
- **Cairn uses the app's colors.** Cairn's page and its chat list no longer take the color of the workspace a chat belongs to.

Checks: static checks pass; nothing was run.

## V0.8.50 — Chats by workspace.

- On Cairn's page the sidebar lists the chats **under the name of the workspace** each belongs to, as a chat app's history does: a workspace's name folds its chats away, a **+** that appears on hover starts a chat in it, and a long group shows six and **Show more**. Workspaces with no chat have no group.
- The sidebar holds **only chats**: *New chat* and the groups. The Organizations and System entries, the session note and the server note are not shown on that page.
- **A new chat offers the workspace.** On `/cairn` (a new chat) a list above the chat chooses the workspace it draws on, starting from the one you opened Cairn from or used last; the **+** beside a workspace in the sidebar chooses it too. Once the chat has started, the workspace is shown as a label.

Checks: static checks pass; nothing was run.

## V0.8.49 — Cairn as an agent page.

- **Name and icon.** The name is shown in capitals, **CAIRN**, and the sparkles are replaced by a cairn drawn as three stacked stones, in the top bar, the dock, the chat and the page.
- **Address.** The page is `/cairn` (a chat is `/cairn/<chat>`); `/assistant` is gone.
- **Sidebar.** On Cairn's page the sidebar is the person's **chat history**, across every workspace, newest first, with **New chat** above it: each row shows the chat's title, the workspace it belongs to and when it was last used, on a chip in that workspace's color. The workspace list is not shown there.
- **No workspace to choose.** The workspace dropdown is gone: Cairn is one assistant for the person. For now a chat still draws on one workspace, shown as a label beside the heading: a chat that exists keeps the workspace it was started in, and a new chat starts in the workspace you came from with the top-bar button (or worked in last, or the first).

Checks: static checks pass; nothing was run.

## V0.8.48 — The assistant is called Cairn.

- The assistant has a name: **Cairn**, a stack of stones that marks the way for whoever comes next. It is called that on its page and in its dock, on the top-bar button, in the command palette (the *Cairn* group, *Ask Cairn*, the search box's hint), in its messages and errors, in its greeting (*Hi, I'm Cairn*) and in the template and AI-provider texts that mention it.
- Nothing else changes: the page is still `/assistant`, the capabilities and chats are the same, and the API still says *agent*.

Checks: static checks pass; nothing was run.

## V0.8.47 — A colored, full-width assistant page.

- On the assistant page the chat takes the **workspace's main color** (the app's own when it has none): your messages, the chosen capability, the chat title and the active chat in the history, the line above the message box, and the heading icon. Before, they were plain greys.
- The chat now uses the **whole width of the page** instead of a centred column. The dock beside a workspace page is unchanged.

Checks: static checks pass; nothing was run.

## V0.8.46 — The assistant on a page of its own.

- A **sparkles button** in the top bar (tooltip *Assistant*) opens the assistant page, `/assistant` (`/assistant/<workspace>`). The chat takes the whole page under a heading, centred, with its chat history, capabilities and suggested questions as in the dock.
- The assistant still works on **one workspace**: a list above the chat chooses which. From a workspace page the button opens the assistant for that workspace; otherwise it opens the workspace used last time, or the first one. The address names the workspace, so a reload or a shared link returns to it, and the page takes that workspace's color. With no workspace the page offers **New workspace**.
- The assistant is also in the command palette (*Assistant*), and in the desktop app's links. The dock on workspace pages is unchanged: it is the same assistant, beside the work.

Checks: static checks pass; nothing was run.

## V0.8.45 — Sidebar title, organization mark, white icons.

- Under each workspace in the sidebar, the organization's name now has a small organization mark before it.
- The **WORKSPACES** title is plain grey (not blue), larger, in the page-title face, in capitals, and starts at the left edge of the icon chips.
- In the **dark theme the icons on the workspace colors are white**, as in the light theme: the dark shades of the colors are deep enough for white (4.8:1 or better), and the light-theme shades are a little deeper than before (6.5:1 or better). Buttons that carry the workspace color use white text in both themes too.

Checks: static checks pass; nothing was run.

## V0.8.44 — A subtler current item.

- The current workspace, **Organizations** and **System** items in the sidebar are filled one level off the hover fill: a level **darker** than hover in the light theme and a level **lighter** than hover in the dark theme, with normal text, instead of the strong dark (or light) grey of V0.8.30 and V0.8.43. A workspace's chip keeps its color.

Checks: static checks pass; nothing was run.

## V0.8.43 — A sliding tab line and steadier sidebar icons.

- The line under the active tab has rounded ends and **slides** to the new tab (about 0.3 s, ease in and out) when the tab changes, on workspaces and on organizations. It does not slide in the first time it appears, and with reduced motion it jumps.
- The icons on the sidebar chips stay light at all times; they used to flash dark for a moment when a workspace became the current one.
- The **current workspace** is a contrasting grey (dark in the light theme, light in the dark one) again, while its chip keeps the workspace's color. This replaces the color fill of V0.8.41.

Checks: static checks pass; nothing was run.

## V0.8.42 — Chips, tab line and focus.

- The workspace icon chips in the sidebar have squarer corners (6 px instead of 10) and a **gradient** from a lighter to a darker shade of the workspace's color instead of a flat fill.
- The line under the active tab is thicker (4 px instead of 2).
- **Keyboard focus** on a tab or a sidebar item is a grey fill one step stronger than the hover grey, with a grey ring, so the two states can be told apart; it no longer uses a colored border.

Checks: static checks pass; nothing was run.

## V0.8.41 — Larger workspace rows.

- Each workspace in the sidebar is a larger row: a big icon on a chip of the workspace's color, its name, and the **organization it belongs to** under the name. The sidebar is a little wider (236 px) to fit them.
- The **current workspace** is filled with its own color (the app's blue when it has none) with light or dark text as the theme needs, and its icon chip becomes a lighter tile on that fill. **Organizations** and **System** keep their grey current-item fill.

Checks: static checks pass; nothing was run.

## V0.8.40 — Workspace colors in the sidebar.

- In the sidebar list, each workspace's icon sits on a small rounded chip of the workspace's main color (the app's blue when it has none, light or dark shade by theme). The current workspace stays on its grey fill with a plain icon.

Checks: static checks pass; nothing was run.

## V0.8.39 — A main color for each workspace.

- The workspace **Settings** have a **Customization** section (owners and administrators) with the **icon** and a new **main color**: Default (the app's indigo) and eight colors (blue, teal, green, orange, red, pink, purple, slate). A choice is saved at once and everyone who opens the workspace sees it.
- The color applies to the workspace's own pages (its tabs and the page under them, including evidence and memory card pages): the highlighted tab, buttons, links and focus rings. The sidebar and the top bar keep the app's colors.
- Each color has **two shades**: a darker one used in the light theme (white text on it) and a lighter one used in the dark theme (dark text on it), so it keeps its contrast in both; switching theme switches shade.

Checks: static checks pass; nothing was run.

## V0.8.38 — A calmer unreachable-server page.

- The page for an unreachable server is one centred section: the logo, a drawing of a server and a plug that has come away, the heading **We can't connect to the server right now**, one sentence of advice and **Try again**. The *No connection* label that repeated the heading is gone, and the advice is shorter.

Checks: static checks pass; nothing was run.

## V0.8.37 — A page for an unreachable server.

- When the server does not answer at all, the app shows a page that says **We can't connect to the server right now**, with advice and a **Try again** button, instead of the sign-in page (where nothing would work and a failed attempt looked like a wrong password). Try again starts the app over, so the server's setup state and your session are asked again.

Checks: static checks pass; nothing was run.

## V0.8.36 — Cleaner tab bars, matching card borders.

- The label in front of the tabs of a workspace (*Workspace / Section*) and of an organization is gone: it was not a tab and repeated what the page and the highlighted tab already say. The tabs start at the left edge.
- The border of an organization card is as thick as a button's.

Checks: static checks pass; nothing was run.

## V0.8.35 — Organization tabs and an Overview.

- An organization's page has a **tab bar** like a workspace's: **Overview** (`/orgs/<id>`), **Workspaces** (`/orgs/<id>/workspaces`: the list and the archive import) and **Administration** (`/orgs/<id>/administration`: name, members, templates and invitations; owners and administrators only, anyone else is shown the Overview).
- The **Overview** shows five totals (workspaces, people, evidence, memory cards, active tasks), bar charts of how evidence, memory and open tasks divide between the workspaces, a 30-day activity chart and activity by workspace, and a table with a row for each workspace that opens it. It counts only the workspaces you can open; activity is shown only for workspaces you administer (and the activity charts are left out when that is none).

Checks: static checks pass; nothing was run.

## V0.8.34 — Aligned cards, side tooltips.

- The content of an organization card now fills the card and starts at its left edge whatever its length; before, a card with little content (the last one on a row) centred its text. The workspace chips keep clear of the arrow.
- A tooltip in the sidebar (a workspace, **Organizations**, **System**) opens to the right of the item instead of above it.

Checks: static checks pass; nothing was run.

## V0.8.33 — A New workspace dialog.

- **New workspace** opens a dialog with the **organization**, the **workspace name**, the **template** and the *Restricted* switch. From an organization's page the organization is already chosen; from the **+** menu in the top bar it starts on the organization you are viewing (or the first one you administer) and a list lets you pick another. Only organizations you own or administer are listed; with none, the dialog says who can create workspaces. Creating the workspace opens it on its Overview.
- An organization's page shows **New workspace** where it showed *New organization* (an administrator sees it; *New organization* stays in the **+** menu and on `/orgs`). The inline *Create a workspace* form is gone; importing a workspace archive stays on the page.

Checks: static checks pass; nothing was run.

## V0.8.32 — Organizations as cards.

- `/orgs` shows each organization as a large card: a big mark, the name, your role, the number of workspaces and the first four of them by name and icon. A click opens the organization. The cards fill the width and lift slightly on hover.

Checks: static checks pass; nothing was run.

## V0.8.31 — Workspaces always open on Overview.

- Opening a workspace (sidebar, dashboard, organization page, command palette, a link without a section) always lands on its **Overview**. Before, a template could name another landing section (a knowledge base opened on Documents), which is why some workspaces opened elsewhere. The template's `landing` is still kept in its file and still puts that section first among the tabs; it no longer decides where a workspace opens. Links that name a section open that section.

Checks: static checks pass; nothing was run.

## V0.8.30 — A contrasting grey current item.

- The current workspace, **Organizations** and **System** items in the sidebar are dark grey with light text in light mode and light grey with dark text in dark mode, so they stand out from the lighter hover fill. No accent colour.

Checks: static checks pass; nothing was run.

## V0.8.29 — A grey current item.

- The current workspace, **Organizations** and **System** items in the sidebar are a grey fill with dark, bold text, no longer the accent colour with white text.

Checks: static checks pass; nothing was run.

## V0.8.28 — Sidebar and navbar details.

- The **Workspaces** list is always shown: its heading no longer folds (the **Show more** button for a long list stays).
- Hovering or focusing a workspace in the sidebar shows its full path, *organization / workspace*, in the app's tooltip. The search, notifications, **Organizations** and **System** buttons use the same tooltip instead of the browser's generic one.
- Keyboard focus in the sidebar is a grey ring instead of the blue one.

Checks: static checks pass; nothing was run.

## V0.8.27 — Skeletons only when waiting, and content that eases in.

- A placeholder shows only when a load takes a moment: it waits about a fifth of a second before it appears, so a quick load shows none. A page whose data is already in memory (one you have just visited) appears directly, and opening a workspace whose template is already known goes straight to its section without a placeholder.
- Content eases in: the page fades in, and what arrives inside it (a list replacing its placeholder) rises a few pixels as it fades. With reduced motion it appears at once.

Checks: static checks pass; nothing was run.

## V0.8.26 — Skeleton loading.

- While a page or a list loads, the main area shows grey placeholders with a slow shimmer in the shape of the content (rows, cards, a heading) instead of a spinner or a blank area. Starting the app shows the whole frame (bar, sidebar and page) as placeholders until the session is restored. Pages fade in when they replace their placeholders.
- Covered: opening a workspace, workspace sections that load lists (evidence, documents, action items), the dashboard figures, notifications, the knowledge map, repository pages, the memory card and evidence pages, organization members and the System pages. Small inline spinners (a button, the assistant) are unchanged. With reduced motion the placeholders do not shimmer.

Checks: static checks pass; nothing was run.

## V0.8.25 — No blink between pages.

- The top bar and the sidebar stay on screen while a page changes; only the page area is redrawn. Opening a workspace shows its small loader inside the page instead of a full-screen one, and each page starts scrolled to the top.

Checks: static checks pass; nothing was run.

## V0.8.24 — Shorter addresses.

- Workspaces open at `/spaces/<id>/<section>` (artifacts at `/spaces/<id>/artifacts/<id>`, memory cards at `/spaces/<id>/memory-cards/<id>`); an organization has its own page at `/orgs/<id>` and `/orgs/new` creates one; `/orgs` lists them. `/spaces` alone is the dashboard.
- An old address (`/workspaces/…`, `/workspaces?organization=<id>`, `?createOrganization=1`) still works and is rewritten to the new one, so bookmarks, invitation links and desktop links keep working.

Checks: static checks pass; nothing was run.

## V0.8.23 — An Organizations page.

- **Organizations** is a button at the bottom of the sidebar, above **System**, that opens `/orgs`: every organization with the account's role and workspace count, a **New organization** button (when the account may create one), and a click through to the organization's administration (`/workspaces?organization=…`). The button is highlighted on `/orgs` and on an organization's page.
- The sidebar lists **workspaces only**, ten before **Show more**. `/orgs` is also in the command palette and in the desktop app's links.

Checks: static checks pass; nothing was run.

## V0.8.22 — A more readable sidebar.

- Rail text is 14 px with 18 px icons, and the **current** workspace, organization or System entry is filled with the accent colour and white text. The rail is 200 px wide.
- The **Workspaces** and **Organizations** headings fold and unfold their lists; a list shows **five** rows before **Show more**.
- The footer says **Session connected** and when this browser signed in (kept on this device; absent until the next sign-in). The *JWT active · API healthy* text and the rail's *Open in the app* link are removed.

Checks: static checks pass; nothing was run.

## V0.8.21 — A narrower sidebar and a plus menu to create.

- The rail is 176 px wide. **Workspaces** are a list like **Organizations** (the workspace select is gone); each folds to four rows behind **Show more (n)** / **Show less**, and the current item always stays in view.
- The navbar has a **plus** menu: **New workspace** (opens the organization page with the workspace name field focused) and **New organization** (only when the account may create one). The rail's New organization button is removed.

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

- The 0.7 line is closed locally: projects with briefs, task numbers and pages, discussion, milestones, sub-tasks, blockers, labels, named states, a list, views and a board, bulk changes, reminders, schedules, status updates, CSV in and out and archives that carry them. It has no screens yet, and the guides say what it does not do (no Gantt, resource accounting, sprints or portfolios) and how it sits next to an external tracker. The walkthroughs are written and not yet done.

Checks: static checks pass; no test, server start or walkthrough was run.

## V0.7.19 — Extend workspace archives for projects, task relations, comments, workflow and schedules.

- Moving a workspace with an archive now carries its projects, milestones, labels, named states, task numbers, sub-tasks, blockers, citations, comments, schedules and status updates. Relations stay intact inside the new workspace, an archive that points outside itself is refused, task numbers are kept, and recurring tasks come back paused until someone resumes them.

Checks: `tests/archive_work.rs` compiles; not executed; static checks pass.

## V0.7.18 — Import and export task CSV with field mapping and a dry-run report.

- Tasks can be exported as a CSV that a spreadsheet opens safely, and imported from another tool's CSV by matching its columns to the task's fields. A preview explains every row (a missing title, an unknown assignee, a bad date) before anything is written; one bad row stops the import unless skipped, and sending the same file again never makes a task twice.

Checks: `tests/task_csv.rs` and the CSV unit tests compile; not executed; static checks pass.

## V0.7.17 — Publish attributed project status updates with milestone, blocker and evidence links.

- A person can publish a project status update: the health they chose (on track, at risk or blocked), what changed, why, and the milestones, blockers and evidence it rests on. Readers see who wrote it, the counts as they were and what differs from the update before. The product offers counts and never picks the health; an update is retracted, never edited.

Checks: `tests/project_updates.rs` compiles; not executed; static checks pass.

## V0.7.16 — Create recurring tasks from explicit schedules with an occurrence identity.

- A task can come back on a schedule (daily, weekly or monthly), with the next dates shown before it runs. Each occurrence makes one task however often the server restarts; missed days follow the stated policy; pausing makes nothing and makes nothing up; stopping ends the schedule and keeps every task and the record of each occurrence.

Checks: `tests/recurring.rs` and the date-rule unit tests compile; not executed; static checks pass.

## V0.7.15 — Add task due/overdue reminders through the existing inbox and digests.

- The person a task is assigned to gets one notice when it falls due and one when it is overdue, in the inbox, by mail and in the daily digest as they chose. Dates are UTC, finished work sends nothing, a repeated pass sends nothing twice and moving the due date sends one new reminder.

Checks: `tests/task_reminders.rs` and the due-rule unit tests compile; not executed; static checks pass.

## V0.7.14 — Add previewed multi-task assignment, labels and milestone updates.

- Many tasks can be given an assignee, labels or a milestone together. The person sees a preview first, then an outcome for each task: a task that was changed meanwhile, is in another project or would have too many labels is refused and left as it was while the others still change.

Checks: `tests/task_bulk.rs` compiles; not executed; static checks pass.

## V0.7.13 — Use the same query/view model for the board with keyboard status movement.

- The board shows the same filtered work as the task list, one column for each task state, and a card can be moved between columns. A move that is refused (someone changed the task first, or the person may not edit) says why, so the card can go back. The screen is not built yet.

Checks: `tests/task_board.rs` compiles; not executed; static checks pass.

## V0.7.12 — Add a paged task list with saved filters for project, milestone, assignee, priority, label and due date.

- The task list can be read a page at a time and filtered by project, milestone, assignee, priority, status, label, due date or title words. A filter can be saved as a view, private until shared; a view keeps only filters, so it always shows each reader what their own access allows, and "me" means whoever opens it.

Checks: `tests/task_list.rs` compiles; not executed; static checks pass.

## V0.7.11 — Allow named workflow states mapped to stable open/in-progress/blocked/done categories.

- A workspace administrator can add named task states (Review, Waiting...), each mapped to Open, In progress, Blocked or Done. Existing tasks keep their state, reports and integrations count by the four categories, and removing a state that holds tasks asks where they go.

Checks: `tests/workflow.rs` compiles; not executed; static checks pass.

## V0.7.10 — Add workspace-managed task labels with accessible colors and filters.

- A workspace can name its kinds of work with labels in a fixed set of readable colours, apply up to ten to a task and filter the task list by one. Renaming or merging labels keeps every task's label. A label never changes who can see a task.

Checks: `tests/task_labels.rs` and the domain colour test compile; not executed; static checks pass.

## V0.7.9 — Add blocks/blocked-by links and a clear blocker explanation.

- A task can be blocked by other tasks of the same workspace and says in words what is blocking it. A task cannot block itself or form a loop. Closing a blocker updates the explanation and completes nothing.

Checks: `tests/task_dependencies.rs` compiles; not executed; static checks pass.

## V0.7.8 — Add parent/child tasks separate from checklist steps.

- A task can have sub-tasks, which are tasks of their own (owner, status, discussion), unlike checklist steps. They stay in the same workspace, cannot form a cycle and go at most five levels deep. Finishing a parent does not finish or hide its sub-tasks; the parent keeps showing how many are still open.

Checks: `tests/task_hierarchy.rs` compiles; not executed; static checks pass.

## V0.7.7 — Group project tasks into named milestones with due dates and completion rules.

- A project can plan milestones: named, dated groups of its tasks, each saying how many tasks are done, remaining and overdue and what it counts. A milestone completes by rule (all its tasks done) or when a person says so. Changing its date, or completing it, never moves or completes a task.

Checks: `tests/milestones.rs` compiles; not executed; static checks pass.

## V0.7.6 — Apply optimistic concurrency to task details and status changes.

- Two people editing the same task can no longer overwrite each other without noticing: a save from an older version is refused and shown the task as it is now together with what was attempted, so assignment, description and status are never dropped quietly. Scripts that do not send a version are unchecked, as before.

Checks: `tests/task_conflicts.rs` compiles; not executed; static checks pass.

## V0.7.5 — Replace the single-artifact limit with multiple evidence and memory references.

- A task can cite several files and memory cards instead of one, with a note on each, including the decision that created it. The old single file link is kept and appears among them. A deleted source shows as unavailable.

Checks: `tests/task_references.rs` compiles; not executed; static checks pass.

## V0.7.4 — Add task comments, mentions and explicit watching using existing notification preferences.

- A task has a discussion: comments with `@` mentions, and a per-person Watch or Mute. A mention notifies a person once; followers hear about new comments through a notification choice of its own; muting a task stops those notices and never an assignment. Guests can watch a task but only members who can write can comment.

Checks: `tests/task_discussion.rs` compiles; not executed; static checks pass.

## V0.7.3 — Give tasks stable human-readable identifiers, direct URLs and a detail view.

- Every task has a number that names it for good, shown as `T-12`. A link by that number opens the same task after the title changes, a guest who can read the workspace can open it, a deleted task says it was deleted and an unknown number says it does not exist. Numbers are never reused. The page itself is not built yet.

Checks: `tests/task_details.rs` compiles; not executed; static checks pass.

## V0.7.2 — Attach decision memories and evidence to a project brief with backlinks.

- A project's brief cites the decision memories and evidence behind its goal, by reference and with a note. A deleted source shows as unavailable instead of stale text, and a card or file lists the projects citing it. Reading needs only workspace access; editing needs a role that can edit.

Checks: `tests/projects.rs` compiles; not executed; static checks pass.

## V0.7.1 — Add workspace-scoped projects with owner, goal, lifecycle and target date.

- A workspace can hold projects: a name, goal, owner, lifecycle and target date. A task belongs to at most one project; tasks without one work as before. A project never changes who can see anything; archiving it keeps it and its tasks readable but stops new tasks joining. The screens are not built yet.

Checks: `tests/projects.rs` compiles; not executed; static checks pass.

## V0.7.0 — Specify the lightweight project model and its limits with a sample team journey.

- The 0.7 line adds lightweight projects inside a workspace. The plan fixes the vocabulary (project, brief, milestone, task, checklist step, evidence, update), keeps access exactly the workspace's, keeps existing tasks working with no project, and excludes Gantt, resource accounting, sprints and portfolios.

Checks: static checks pass; nothing was built or run.

## V0.6.30 — Close the 0.6 line with its walkthroughs recorded as owed and the deferral of OCR stated.

- The 0.6 line is complete as built: a teammate can start with no AI, review a changed conclusion, recover from an edit conflict or a deletion, and move a workspace without losing its history. Whether each journey passes on a real server is for the maintainer to record on the closing sheet.

Checks: Documentation check passes; walkthroughs pending.

## V0.6.29 — Review the 0.6 knowledge surfaces for security and fix what the review found.

- A script with an everyday token can no longer change the approval rule, destroy trashed content, close people's requests or change an organization's templates. A restored file counts against the workspace's allowance. The review records what was checked and what is accepted.

Checks: Server test written and compiled, not executed; static checks pass.

## V0.6.28 — Check the whole archive journey for knowledge, review policy, templates and recovery state.

- A workspace can be archived, imported and archived again without losing the meaning of its history, citations, review rule or approvals. The archive says that it does not carry the trash, and an organization's own template stays inside that organization.

Checks: Server test written and compiled, not executed; static checks pass.

## V0.6.27 — Route dates and numbers through one locale-aware formatter and put the core journeys' words in a message catalogue.

- Dates and numbers in the core journeys follow the browser's language. The words of those journeys are kept in one catalogue so a language can be added later; none is offered now.

Checks: Web tests written and compiled, not executed; static checks pass.

## V0.6.26 — Keep focus and layout usable in the first-value, My work and review journeys, and record the manual checks owed.

- The getting-started checklist, My work and the review panels work from the keyboard without losing the place, and wrap on a narrow screen. Whether they pass at 200% zoom and in both themes is for the maintainer to record on a sheet.

Checks: Web test written and compiled, not executed; manual checks pending.

## V0.6.25 — Capture an unanswered question or an unhelpful result as a request the owners can answer.

- When a search finds nothing useful, a person can tell the owners without losing their search, and an owner answers with a memory card or a file. The query text is removed on a stated schedule.

Checks: Server test written and compiled, not executed; static checks pass.

## V0.6.24 — Preview a folder move: what is inside, what stays attached and why a move is refused.

- Moving a folder shows what it will do first: its new place, what is inside, that citations and comments stay attached, or exactly why it cannot be done.

Checks: Server and web tests written and compiled, not executed; static checks pass.

## V0.6.23 — Let organization administrators save and version templates that their workspaces can preview and adopt.

- An organization can keep its own templates, versioned, and its workspaces preview and adopt them like the built-in ones. Other organizations never see them, and a template cannot change access or move content.

Checks: Server test written and compiled, not executed; static checks pass.

## V0.6.22 — Record the deferral of local OCR and say plainly what is and is not searchable.

- The product says plainly that it does not read the words in scans or screenshots, what to do instead, and that this is a deliberate deferral until a pilot owner asks for it.

Checks: Documentation check passes.

## V0.6.21 — Keep and preview images with no AI provider, and show how each one can be found.

- A person can keep a screenshot without any AI: it is stored, previewed and found by its name. The page says exactly what is searchable, and what the picture shows becomes searchable only if an administrator adds an image provider.

Checks: Upload test updated and compiled, not executed; static checks pass.

## V0.6.20 — Add web tests for the memory history, approval, review ownership, changes and My work panels.

- The panels that carry the knowledge workflow (history, approval, reviewer, what changed, My work) each have tests for their loading, refusal, conflict and empty states. A failed My work read is now stated instead of looking like an empty list.

Checks: Tests compile; not executed.

## V0.6.19 — Read one revision directly, page a card's history and state how long it is kept.

- A card with a long history opens and is approved without loading every revision, and its history is shown a page at a time. The guides say that history is never trimmed while the card exists.

Checks: Server test written and compiled, not executed; static checks pass.

## V0.6.18 — Make the upload version check part of its write and name the unchecked mode in the API guide.

- Two people uploading a new version of the same file from the same starting point can no longer both succeed: the second is told the file changed. The API guide says plainly that a request that names no starting state overwrites.

Checks: Server test written and compiled, not executed; static checks pass.

## V0.6.17 — Use one release tag format, `vX.Y.Z`, across the workflows, the guides and the record.

- A release is tagged `vX.Y.Z`, the same version the product reports; the older `RM-V` tags are history. The record says which tags exist and none of them built a release.

Checks: Script run by hand; its tests were not executed.

## V0.6.16 — Correct the stale claims in the release record and add a "built, not validated" status.

- The product description now says what is built and what is validated: the new status marks work whose live evidence is still owed, and the statements about tags, single sign-on, Health and webhook logs match the code.

Checks: Documentation check passes.

## V0.6.15 — Add a bounded trash with restore for memory cards and uploaded files.

- A mistaken deletion of a card or an uploaded file can be undone for 30 days, with its history, approvals and citations. An administrator can remove an item for good, and that is recorded. Content from repositories and connectors is never kept this way.

Checks: Server test written and compiled, not executed; static checks pass.

## V0.6.14 — Carry memory card revisions, citation records, approvals and review in workspace archives (format 3).

- A workspace archive carries what makes knowledge trustworthy: each card's history, what its citations cited, who decided what, and who reviews it and when. On import the history reads the same, approvals are shown as a record of the old decision and never as an approval here, and a reviewer is only kept when the person exists in the new workspace.

Checks: Server test written and compiled, not executed; static checks pass.

## V0.6.13 — Record what the test checkpoint covers and leave the run to the maintainer.

- No change to what the product does. The test checkpoint record names the tests added since V0.4.105 so the maintainer's next run can be recorded against them.

Checks: Nothing executed; static checks pass.

## V0.6.12 — Give every imported memory card revision 1, and repair cards imported without one.

- A card that arrived through a workspace import starts at revision 1 with its imported text. It cannot be approved before it has a history, and an edit adds to that history instead of replacing it.

Checks: Existing import test extended and compiled, not executed; static checks pass.

## V0.6.11 — Write a memory card revision's author in the same transaction as the revision.

- Every revision shows who saved it, even when two people save at the same moment. Independent review can rely on that name.

Checks: Server test written and compiled, not executed; static checks pass.

## V0.6.10 — Bind a memory card's citations to the content they cited, so history never reads as current by default.

- Each revision of a memory card remembers what its citations said. History tells you whether a cited file is as cited, has changed, is gone or was never recorded, and shows the text that was cited when it is still kept. Editing or restoring a card never makes a changed source look current, and exports say which content they cited.

Checks: Server test written and compiled, not executed; static checks pass.

## V0.6.9 — Show what changed behind a memory card's "needs review" flag.

- A reviewer sees the previous and current passages of a changed file, or an explicit reason why they cannot be shown, and can remove a citation that no longer holds without leaving the card.

Checks: Server test written and compiled, not executed; static checks pass.

## V0.6.8 — Add optional approval of a memory card, tied to one revision.

- A reviewer can approve the exact text they read. Editing the card invalidates the approval by making a new, unapproved revision. A workspace can require that nobody approves their own revision. Every decision is kept with who made it.

Checks: Server test written and compiled, not executed; static checks pass.

## V0.6.7 — Remind reviewers when a review date has passed, through the channels they already chose.

- A due review produces one reminder per week per item, in the inbox and/or by mail as the reviewer chose, and in the digest for those who use it. Snoozing, moving the date, leaving the workspace and muted mail all behave as stated rather than by accident.

Checks: Storage and unit tests written and compiled, not executed; static checks pass.

## V0.6.6 — Give evidence and memory cards an accountable reviewer and a next-review date.

- Every file and memory card can name who is accountable for checking it and when. The queue separates "marked", "evidence changed" and "overdue", and shows who is on the hook; a reviewer who left is called out so the review is not silently orphaned.
- Reviews assigned to you and past due appear in My work.

Checks: Server test written and compiled, not executed; static checks pass.

## V0.6.5 — Recover an interrupted note or memory-card edit without ever saving it for the person.

- Reloading, or a save that fails, no longer loses what was typed: the card offers to continue the edit or discard it, and the note form refills. Nothing is published until the person saves.
- Another account, another server, signing out or lost access never reveals a draft.

Checks: Draft store test written and type-checked, not executed; static checks pass.

## V0.6.4 — Refuse a save that was based on an older version, so two editors cannot silently overwrite each other.

- Two people editing the same memory card: the second save is refused, their text stays in the form, and they choose to take the other version or to save over it. Nothing is merged silently and a refused save leaves no trace in the history.
- Replacing an uploaded file that changed after it was opened is refused the same way.

Checks: Server test written and compiled, not executed; static checks pass.

## V0.6.3 — Keep attributed revisions of a memory card's text and citations, with compare and restore.

- An earlier conclusion and the evidence it rested on can be inspected: each save is a numbered revision with its author and citation set. Compare any revision with the current one and restore it; a restore is a new revision, so history only grows.
- Restoring tells you which cited sources are gone instead of silently dropping them.

Checks: Server test written and compiled, not executed; static checks pass.

## V0.6.2 — Add My work, a permission-filtered personal list on the Dashboard.

- A returning person reaches their next action from one list: assigned tasks, files they own that need review and unread mentions, across workspaces. Review items for memory cards join it once cards have reviewers (V0.6.6).
- Revoking access removes the work and the count at once; nothing is cached per person.

Checks: Server test written and compiled, not executed; static checks pass.

## V0.6.1 — Add a getting-started checklist to the workspace Overview that follows real progress.

- Overview opens with four steps: add evidence, make it searchable, save a cited memory card, bring in a teammate. Each is done when the workspace contains the thing, so a new member who adds a note and saves a card sees the checklist advance without configuring AI or mail.
- A person can hide the checklist for themselves and bring it back; it never changes anyone else's view.

Checks: Server test written and compiled, not executed; three UI tests pass; static checks pass.

## V0.6.0 — Open the trusted-knowledge line with its journeys, vocabulary and a shared test fixture.

- The plan fixes two journeys (first value without AI or mail; knowledge review) and the words for knowledge state: a *revision* is an attributed saved version, a *draft* is unsaved text that only its author's session holds, *needs review* is not "wrong", *overdue* is not "changed evidence", an *approval* belongs to one revision.
- Ownership and approval are separate: the owner keeps an item and may delegate its review; independent review means the person who made a revision cannot approve it.

Checks: Version, documentation and release-note checks pass. No behavior changes.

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

## The product in one paragraph

RepoMemo is a **team memory workspace for technical knowledge**. A team stores its evidence (notes, code files, Markdown docs, Office documents, PDFs, emails, screenshots and diagrams, and whole **git repositories** that stay in step with their branch) in a shared workspace, organised in folders. RepoMemo **indexes** that evidence so it can be **searched** by keyword and by meaning, and can optionally **ask an AI** questions that are answered **only from the stored evidence, with citations**. Knowledge worth keeping is saved as **memory cards**. Around that core, the team can **review** evidence (lifecycle status), **discuss** it (comments with @mentions), **track work** (a task board with checklists), see how its knowledge connects (**knowledge map**) and what has drifted (**health checks**), and use a docked **assistant**. The core stays useful without AI: storing, browsing, indexing, keyword search, the map's pipeline and the health checks all work with no AI provider configured.

---

## Who it's for and what it stands for

### Users

RepoMemo serves **developers and technical teams working inside an active codebase**. They reach for it when they need to:

- investigate implementation details
- recall **why** a decision was made
- onboard onto an unfamiliar system
- recover reliable context from code, documents, runbooks, incidents and architecture records

**Success** means a user moves from an uncertain technical question to **trustworthy source context** quickly, understands **where the answer came from**, and **preserves** useful knowledge for later.

### Positioning

RepoMemo is **structured memory first and an AI interface second**. Its source of truth is durable storage plus explicit metadata: indexes, symbols, links and citations. It is **not** a chat transcript or an opaque embedding store. Cloud AI is optional and is always an explicit choice.

### Product principles

1. **Evidence before inference.** Show sources, paths, line ranges, status and provenance.
2. **Value without AI.** Browsing, indexing and retrieval stay useful with AI switched off.
3. **Dense but legible.** Optimize for technical scanning without turning the workspace into visual noise.
4. **State is obvious.** Storage, indexing progress, provider state and errors are visible and actionable.
5. **Preserve trust.** Never blur durable stored facts with generated interpretation.

### Constraints the product must respect

- AI providers are optional. Sending content to a cloud provider requires explicit configuration and acknowledgement.
- Answers and summaries must stay tied to inspectable evidence and citations.
- Product copy must never invent customers, testimonials, usage metrics, benchmarks, pricing, or capabilities that are not built. The repository contains no approved marketing claims.

### Voice

The voice is **calm, precise, technical, private by default, and evidence-oriented**. The product states system facts directly, avoids hype, and always distinguishes trustworthy stored facts from optional AI interpretation.

### Experience and accessibility

- The product is used as a **focused technical workbench**. It must support dense scanning, keyboard-friendly operation, long paths and identifiers, code-oriented content, large result sets, and both light and dark themes.
- It must be **fully usable by keyboard** with visible focus states, respect **reduced-motion** preferences, keep **readable contrast** in both themes, and accommodate long technical identifiers without hiding critical context.
- Since V0.2.47 every signed-in page starts with a **Skip to the page** link, has one main area and a labelled side rail, and is named in the browser tab (*Atlas · Evidence*, *System · Audit trail*). Since V0.3.25 a dialog with a body starts with a **Skip to the buttons** link (reached by going back from the first field), the note editor's formatting bar and the bulk bar of the file list are one stop in the tab order that the arrow keys, Home and End move along, and no button is smaller than 24 px. After a move to another page, keyboard focus goes to the start of the page and a screen reader hears the page's name; changing a tab inside a workspace keeps focus on the tab. Every field has a label and every button a name, charts state their figures in words, notifications wait while a control inside them has focus (*Esc* dismisses one), motion stops when the system asks for less, and each colour pair used for text reaches 4.5:1 in both themes. A check for these rules runs in CI.
- Since V0.2.48 the web client works down to a phone's width (375 px): the page scrolls and never grows sideways, the side rail folds behind a *Workspaces and organizations* button, the header's buttons become icons, lists and forms fall to one column, tables and the knowledge map scroll inside their own box, and controls are at least 40 px high.

> The visual system (colors, type, components) is defined separately in [DESIGN.md](../DESIGN.md).

---

## The mindmap

```mermaid
mindmap
  root((RepoMemo))
    Principles
      Evidence before inference
      Useful without AI
      Private by default
    Platform
      Environment folders
      First-run setup
      System area
      Admin console
    Account
      Register and sign in
      Invitation and reset links
      Profile and password
      API tokens
      Activity calendar
      Notifications
    Organizations
      Create and rename
      Members and roles
      Access flows to all org workspaces
    Workspaces
      Dashboard with metrics
      Overview pulse
      Rename and delete
    Evidence
      Rich-text notes
      Upload files and folders
      Folders
      Browse and filter
      Office, PDF and email previews
      Lifecycle review
      Discussion and mentions
    Repositories
      Repository links in Settings
      Access check before linking
      Sync committed files
      Edits and renames keep history
      Include and exclude rules
      One evidence item with overview and summary
    Indexing
      Automatic after save
      Split into passages
      Extract code symbols
      Describe images with AI
    Retrieval
      Keyword and meaning search
      Saved searches
      Ask with citations
    Understanding
      Assistant dock
      Knowledge map
      Health checks
    AI
      Your own server, Ollama and others
      Claude, GPT, Gemini, Kimi and other clouds
      Text, vision and embedding providers
      Who may use AI
      Workspace overview
    Memory
      Durable cards
      Linked evidence
      Markdown export
    Collaboration
      Task board
      Checklists
      People
      Activity feed
```

Each branch below maps to one section of this document. Deeper branch documents will live next to this file (see [Branch documents](#branch-documents-planned-none-written)).

---

## 1. Who uses it: roles and permissions

RepoMemo has two levels of membership, plus a server-wide role.

**Organization**: the team or company boundary. Roles: `owner`, `admin`, `member`.
**Workspace**: one body of knowledge inside an organization, such as a project or service. Roles: `owner`, `admin`, `member`, `viewer`.
**System administrator**: a person who runs the whole server. They see **every organization and workspace**, act as an **administrator** in each (where they own something they stay owner), and use the **System** area (§1b). Owner-only actions, such as deleting a workspace, stay with owners. The first account created on a new server becomes a system administrator; others are named by an existing system administrator, or by the server operator for accounts that already exist when the server starts (registering an address the operator listed does not make it an administrator). The server always keeps at least one.

Joining an organization **automatically grants access to every workspace in it**: an org owner becomes a workspace owner, an org admin becomes an admin, and an org member becomes a member. A later change of the organization role follows only where the access came from the organization (since V0.2.142): a person a workspace removed stays removed, and a role the workspace set itself (a viewer, say) stays. A workspace can also add a registered user directly, or invite them by link. That gives access to **that workspace only**: the person does not join the organization, sees it on their dashboard as a **guest** with just the workspaces they were added to, and gets nothing from the organization's other or future workspaces. (Since V0.1.64. Until V0.1.63 such a person also became a member of the organization and of all its workspaces; see the [security review](security/2026-10-10-security-review.md), H1. People added that way keep that access until an administrator removes it.)

### What each workspace role can do

| Capability | Owner | Admin | Member | Viewer |
|---|:-:|:-:|:-:|:-:|
| Read evidence, search, memory, tasks | ✅ | ✅ | ✅ | ✅ |
| Ask AI / generate AI overview¹ | ✅ | ✅ | ✅ | ✅ |
| Add, rename, delete evidence (indexing is automatic) | ✅ | ✅ | ✅ | — |
| Inspect stored index chunks and re-index one artifact | ✅ | ✅ | — | — |
| Create and edit memory cards | ✅ | ✅ | ✅ | — |
| Create and edit tasks, comment, change lifecycle | ✅ | ✅ | ✅ | — |
| Edit or delete *other people's* comments, tasks and saved searches | ✅ | ✅ | — | — |
| Open People (with Activity) and Settings sections | ✅ | ✅ | — | — |
| Act on health findings | ✅ | ✅ | — | — |
| Add or remove members, invite by link | ✅ | ✅² | — | — |
| Configure the AI provider | ✅ | ✅ | — | — |
| Choose who may use AI in the workspace | ✅ | ✅ | — | — |
| Add, check, edit or remove repository links (Settings) | ✅ | ✅ | — | — |
| Sync a connected repository | ✅ | ✅ | ✅ | — |
| Rename or delete the workspace | ✅ | — | — | — |
| Choose the workspace's icon (Settings) | ✅ | ✅ | — | — |

¹ The AI features need an enabled provider. By default everyone in the workspace can use them, viewers included; owners and admins can keep them to members and above, or to admins and owners (**Settings › Who can use AI**). Each person can also make a limited number of AI requests per hour (120 by default, set by the server operator), so nobody can run up a cloud bill by accident. The server's own background work (describing images, preparing search vectors) has a daily allowance per workspace too (2,000 calls by default).
² Admins can grant only `member` or `viewer`, and cannot change or remove other admins or the owner. Nobody can assign `owner` through the UI, and the owner's own role cannot be changed there either, so a workspace or organization never ends up without an owner (since V0.1.65). Someone who becomes a viewer can no longer edit or delete their earlier comments and tasks.

### Organization permissions

| Action | Org owner | Org admin | Org member |
|---|:-:|:-:|:-:|
| Create a workspace in the org | ✅ | ✅ | — |
| Add members / change roles / invite by link | ✅ | ✅ (not admins) | — |
| Rename the organization | ✅ | — | — |

Any signed-in user can create a new organization and becomes its owner.

---

## 1-pre. Choosing the environment (platform)

All data of a server lives in one **environment folder** inside `workspace-data/` (git-ignored). A server started without `REPOMEMO_SERVER_DATA_DIR` shows a menu first: enter the code from the console, then **use** an existing environment (listed with its verification: a RepoMemo environment, empty, or cannot be attached and why) or **create** a new one. Folders outside `workspace-data/` and folders that are neither empty nor RepoMemo environments are refused. A system administrator can **detach** the environment in System › Settings: everyone is signed out and the menu shows again.

**Does the choice survive a restart?** If the operator does not name an environment, yes: the one chosen in the menu is attached again at every start, until it is detached. If the operator names one (`REPOMEMO_SERVER_DATA_DIR`), the server always starts with that one. It can still be detached and switched from the web app, but the switch lasts only until the next restart. The menu and the detach dialog say so and name the environment it will go back to.

## 1a. First-run setup (onboarding)

The very first time a server runs, with no account yet, the web app shows a **setup page** instead of sign-in:

| Step | What happens |
|---|---|
| **Welcome** | Explains what follows and asks for the **one-time setup code** printed on the server console when it started (or set by the operator). Only someone with access to the server has it |
| **System administrator** | Name, email and password of the account that will administer the whole server. Creating it signs that person in |
| **Server check** | Database, data folder, key for stored credentials, git, LibreOffice, allowed browser addresses, repository folders, AI addresses, public address (HTTPS), client addresses behind a proxy, automatic backups, log files: each marked OK, note, attention or problem, with advice |
| **Access and security** | Open or closed registration, session length, failed sign-ins before lockout and its length, AI requests per person |
| **Logging** | Default level, log files on or off, how long they are kept, console format |
| **First workspace** | Optional: an organization and a workspace, owned by the administrator |
| **Finish** | A summary, then **Finish setup** |

Until the setup is finished nobody else can register, and a closed browser picks up again after the administrator signs in. Once finished, the setup page **never shows again**: the server refuses every setup request and the `/setup` address sends people to sign-in. A server that already had accounts before this feature existed counts as set up.

## 1b. System area (system administrators)

A **System** button in the header opens `/system`, with these pages:

| Page | What it shows or does |
|---|---|
| **Overview** | The back end (version, host, process, address, data folder, uptime), storage (database, log, stored files, previews), background work (indexing and embedding queues, repository syncs, conversions, live event streams), traffic since start with requests per minute for the last hour, refused and rate-limited requests, locked sign-ins, and the **front-end clients** seen in the last 24 hours (browser and system, origin, address, requests). Refreshes every 30 seconds |
| **Usage** | Activity per day and by kind, the most active people, and every workspace with its members, files, size, passages, activity, AI requests and last activity, over 7 to 365 days |
| **Users** | Every account with its role, a tree of its organizations (one line each, with its role) and under each the workspaces it belongs to with its role in each (owner, admin, member, viewer); system administrators show as **Admin of all organizations and workspaces** by inheritance, plus what they own, signed-in sessions and last connection. Make or remove system administrators (system administrators only) and **app administrators** (same System pages, but no automatic access to every organization and workspace), sign someone out everywhere, lift a sign-in lockout, and **deactivate** an account (it cannot sign in or use a token, its sessions, tokens and sent invitations end, what it wrote stays; owners transfer what they own first) or **reactivate** it, and **anonymize** a deactivated account for good (its address, name, password, picture, memberships and notices go; what it wrote is credited to *Former member*) |
| **Settings** | Registration, token lifetimes, sign-in protection, heavy requests per person (searches and reports per minute), **limits** (storage per workspace, uploads per person per hour, workspaces per person, a free-disk floor below which uploads stop), automatic backups, repository check interval, maintenance and **logging**, changed at run time and kept until reset to the server default. Logging sets a level (off to trace) for each kind of log (security, workspace activity, background jobs, HTTP requests, AI providers, database, performance (how long searches, questions, metrics, the knowledge map and health checks take, at debug), and everything else), the console format (readable text, compact text or JSON lines), whether logs are kept in daily files, and how many days those files are kept. Settings only the server's environment controls are listed read-only. AI limits are on the CAIRN administration page (V0.11.80) |
| **Mail** (inside Settings) | The mail server the server sends through: server, port, TLS or STARTTLS, sign-in (the password is never shown, only that one is saved), sender, *Send test mail* to yourself or an address, and the outbox with each message's result and retries. Mail is only sent over TLS and never holds a request. Without it, invitation and reset links are passed on by hand |
| **Logs** | What is being recorded, then the events: live (recent, following as they arrive) or any earlier day kept in the log files, filtered by kind of log, workspace, level and text. A day's file can be downloaded |
| **Jobs & maintenance** | Jobs across every workspace, updated live as they start, progress and finish (stop a running one), and maintenance: last run, next run, what it cleaned, and **Run maintenance now**. Below it, **Backups**: back up now, the list of backups with what each holds, and *Restore as a new environment…* (the running environment is never overwritten; the copy is opened to prove it works and attached from the environment menu), and delete. The server can also back up by itself on a schedule. Backups sit in the data folder, so they are copied off the machine by the operator ([production guide](technical/operations.md)). **A second copy** (V0.2.43): with `REPOMEMO_BACKUP_COPY_DIR` set to another disk or a share, every backup is copied there and the copy is checked (a checksum for every file, totals against the backup's manifest); the list shows when each was checked, a failure is shown with its reason and retried, and *Copy to the second location now* retries by hand. **Encrypted backups** (V0.2.42): with `REPOMEMO_BACKUP_KEY` set, every file of a new backup is sealed (AES-256-GCM) and the list tags it *encrypted*; restoring needs the same key, and a wrong one is refused before anything is written. The key is kept nowhere in the backup, so keep it apart and safe: without it a sealed backup cannot be restored |
| **Audit trail** | What system administrators did: role changes, settings, ended sessions, maintenance runs. **Export** (V0.2.46, full system administrators): choose JSON lines or CSV and a range of days (or none for the whole trail) and download every event of it, oldest first, for an auditor or a log store; a CSV cell that a spreadsheet could run as a formula is marked with an apostrophe. The download is itself recorded in the trail (*audit exported*, with the range and format) |
| **Console** | A command line to the server for administrators who prefer typing: `status`, `jobs list --status failed`, `logs --category security --level warn` (add `--follow` to keep watching), `users reset-link <email> --yes`, `tokens list`, `settings set log_http_level debug`, `users unlock alice@example.com`, `mail status`, `mail test <address> --yes`, `maintenance run`, `backup list`, `backup create --yes`, for system administrators `workspace reindex <workspace> --yes`, `repo sync <repository> --yes` and `embeddings rebuild <workspace> --yes` (each says what it would do first), and `help` for the rest. Answers show as tables or facts (`--json` for the raw answer). Anything that changes something only says what it **would** do until the line ends with `--yes`; changes are then recorded in the audit trail with the exact line. Up/Down recall earlier lines, Tab completes. The same console opens in a terminal with `repomemo-console` (`npm run console`): same logo, same commands, a hidden password prompt, and single commands for scripts (`repomemo-console jobs list --status failed`). Detaching the environment and granting the system administrator role stay on their pages |

---

## 2. Account and session

| Feature | What the user experiences |
|---|---|
| **Register** (`/register`) | Email, display name (1–120 characters), password (12–1024 characters, not a well-known password, at least five different characters, not containing the email name). The user is signed in immediately; when mail is set up the answer is the same for every address (since V0.2.18): the account is ready to sign in to and a link confirms the address, while the owner of an address that already has an account gets a message instead. Registration is **closed by default**: people join with invitation links, and only the first account of a new server can register without one. The server operator can open it. |
| **Sign in** (`/login`) | Email and password. A wrong email and a wrong password produce the same message. After 10 failed attempts in a row the account is locked for 15 minutes from that address (both configurable), and too many attempts from one address are slowed down. A browser that still holds a session of the account gets past a lockout other people caused. The session itself is kept in a cookie scripts cannot read. |
| **Session** | Renewed silently in the background for up to 30 days of inactivity, so nobody is signed out mid-work. |
| **Profile** (`/profile`) | Upload or remove a **profile picture** (PNG, JPEG or WebP; cropped square and shrunk to 256 px in the browser; server limit 512 KiB, 64–1024 px square). It also shows in workspace members, organization members and System › Users, and falls back to initials. Rename yourself, change your password (the current password is required; **every other device is signed out**, this one stays signed in), **sign out everywhere** (every device, this one included), see last connection time, workspace count, a **365-day contribution calendar**, and **tasks assigned to you**. |
| **Notifications** (`/notifications`) | "Task assigned to you", "You were mentioned in evidence discussion", and, since V0.3.9, "You were mentioned in a task" and "You were mentioned in team memory" (an `@address` in a task's description or a memory card's text; only direct members of the workspace are suggested or told, never the author, and a save tells only the people it adds). Mark one or all as read. Clicking a notification opens the related page. |
| **Theme** | Light and dark toggle, remembered per browser. |
| **Command palette** | **Ctrl K** (or **⌘ K**, or the search button in the header) opens a search box over what can be opened: workspaces, the open workspace's sections, its files and memory cards, pages such as the dashboard and profile, System pages for administrators. Arrow keys and Enter pick; Esc closes. On a workspace page the typed text can also be sent to the assistant as a question, a file lookup, a content search or a symbol lookup. Since V0.3.13 it lists the places the person opened from it last (up to eight, most recent first, kept in the browser for that account only and shown only while the workspace can still be read) while nothing is typed, and offers **New note** in the open workspace for anyone who can add evidence: it opens the Evidence section with the note form's title focused. |
| **Sign out** | Always visible in the header. |
| **Invitation link** (`/invite#<link>`) | Opens what the person is invited to (workspace or organization, role, who invited them, until when). With no account for the invited address: create one there, even when registration is closed. With an account: sign in there. Already signed in with the invited address: one click to join. Signed in as someone else: told to sign out first. A link works once, for that address only, for 7 days. Joining never lowers a role the person already has |
| **Password reset link** (`/reset-password#<link>`) | Created by a system administrator in System › Users and passed on to the person. Shows whose password it changes, asks for the new one twice, then signs this browser in and every other device out, lifts sign-in lockouts and (since V0.1.65) revokes the person's API tokens. Works once, for 24 hours; a newer link replaces it. The sign-in page says to ask an administrator for one |
| **API tokens** (Profile) | Personal access tokens for scripts, CI and `repomemo-console`: a name, read-only (look and search), read and write (content work), **admin** (also invitations, roles, deleting, AI providers, repository and connector links, webhooks, export and import; offered with a warning), or **system** (administrators only: also changes in the System area), and a lifetime of 7, 30, 90 or 365 days. The token is shown once; the list shows its start, scope, expiry and last use, and each can be revoked. A token acts as its owner, so it reaches only what they can, and it can never manage tokens, change the password or accept invitations; granting access, deleting, linking and exporting need the admin scope. A revoked token also ends the live streams it opened. Changing the password keeps tokens; an administrator's *Sign out everywhere* revokes them |

**Inviting people.** In a workspace's **People** section and in **Organization administration**, administrators can create an **invite link** for an email address and a role, copy it, and send it however they like (no mail server needed). Pending invitations are listed with their expiry and can be withdrawn. Adding a member whose email has no account suggests the invite link instead. The rules are the same as adding a member: only owners invite administrators, and the inviter must still be allowed to grant the role when the link is used.

**Not available yet:** sending invitations or reset links by email from the server, SSO.

---

## 3. Organizations and the dashboard

- **Dashboard** (`/dashboard`): aggregate totals and charts over every workspace you can open, loaded in one request, with (since V0.14.172) files by type and review status and action items by state and priority, then your work; since V0.14.169 the list of organizations is on `/orgs` only. A workspace that uses a template other than General names it on its card, with the one figure the template chose as its headline (V0.2.187): code symbols for Software engineering, active tasks for Operations and incidents, memory cards for Product and decisions, sources for the Knowledge base. The organization's Workspaces page lists the same. General shows no badge, and the headline arrives with the same request: nothing is asked for each workspace.
- **Workspace directory** (`/workspaces`): pick an organization, create workspaces (owner or admin; once the server offers a template besides General, the form lists the templates as cards, with General chosen, and the first workspace of the setup wizard does the same, V0.2.169), **import a workspace from an archive** (owner or admin, checked first; see §10), and create a new organization.
- **Organization administration**: list members, add a registered user by email with a role, and remove members, subject to the rules in §1.

---

## 4. Workspaces

A workspace is opened at `/spaces/:id/<section>` and has **twelve sections**. The **assistant** (§7b) is docked on the right of every section page. Each section's title is led by the workspace's icon and name and a dot (for example "Bendly · Evidence ledger"); the Overview shows the icon and the name alone.

| Section | Purpose | Who sees it |
|---|---|---|
| **Overview** | "Workspace pulse" metrics and the AI overview | Everyone |
| **Evidence** | The evidence ledger: browse folders, add notes, upload files and folders, with live indexing status. New evidence is indexed automatically | Everyone (only writers can add) |
| **Documents** | The ledger filtered to business documents (Word, Excel, PowerPoint, PDF, OneNote, Outlook), with previews | Everyone |
| **Repositories** | Linked git repositories, their sync state and files (§5b) | Everyone (linking is in Settings) |
| **Retrieval** | Keyword and meaning search, saved searches, "Ask your evidence" | Everyone |
| **Map** | The knowledge map: indexing pipeline, coverage, and a graph of related files and memory cards (§7b) | Everyone |
| **Health** | Deterministic checks for drift, duplicates and failures, with actions (§7b) | Everyone (acting on a finding: owner and admin) |
| **Review** | One list of what waits for a person: files marked *needs review*, memory cards whose evidence changed and open health findings, each opening where it is resolved (§7b) | Everyone (resolving: writers; findings: owner and admin) |
| **Memory** | Team memory cards: search and create. A card shows **Needs review** when what it cites changed, disappeared or was retired; its page lists why, lets writers edit the evidence it cites, and confirm it as it is | Everyone |
| **Tasks** | Team action board | Everyone |
| **People** | Members, invitations, a summary of *your* capabilities, and the activity feed (user or AI activity) with a 365-day calendar; the live updates carry that feed to owners and administrators only (everyone else is told that something changed, not who changed it) | Owner and admin |
| **Settings** | The workspace's **icon** (one of 32, saved on click and shown on the dashboard, the workspace lists and the organization menu), members, AI providers and who may use AI, repository links, **export as an archive**, rename or delete | Owner and admin (rename and delete are owner only) |

### Workspace templates (V0.2.163–)

A **template** says which parts of RepoMemo matter most in a workspace and how they are shown. It chooses and orders what already exists; it never changes who may see or do anything, and never moves or deletes evidence. A workspace made before templates, or made without choosing one, uses **General**, which is RepoMemo as it always was.

| Template | For | New workspaces start with the folders |
|---|---|---|
| **General** | Today's behaviour, unchanged | none |
| **Software engineering** | Code, repositories, design notes | Architecture, Decisions, Runbooks |
| **Operations and incidents** | Runbooks, incidents, on-call knowledge | Runbooks, Incidents, Postmortems, On-call |
| **Product and decisions** | Specs, decisions, research, meeting notes | Decisions, Specs, Research, Meeting notes |
| **Knowledge base** | Policies, contracts, reports, business documents | Policies, Contracts, Reports, Archive |

The template is chosen when the workspace is created (the form on the dashboard and the setup wizard list the templates once the server offers more than General) and read through `GET /v1/workspaces/{id}/template`; an owner or administrator can change it in Settings › Template. A template gives a new workspace its folders and **orders the tabs** (V0.2.171): the sections it cares about come first, in its order, and the lesser ones sit under a **More** menu at the end of the row; the section that is open is always a tab, every address still opens, and People and Settings stay for administrators. A workspace **opens on its template's landing section** (Operations on Review, Product and decisions on Memory, Knowledge base on Documents) when it is opened without naming a section, from the dashboard, the workspace list, the side rail or the command palette; an address that names a section still opens that section. The command palette lists the sections in the template's order, the ones under More after the tabs (V0.2.172). A template can also **rename** sections and kinds of evidence (V0.2.173): Operations and incidents calls Tasks *Actions*, Evidence *Runbooks and incidents* and Memory *Lessons*; Product and decisions calls Memory *Decisions and memory*; Knowledge base calls Evidence *Library*; Software engineering writes *API spec* and *Pull request* for two kinds of evidence. The new name shows on the tab (the usual name is its tooltip), in the page title, in the command palette and on the type tags of the evidence and search pages. Only the words change: addresses, rights and the API keep the product's own names. A template also chooses **which cards the Overview's Workspace pulse shows, and in what order** (V0.2.174): Software engineering leads with code symbols, sources, index coverage, tasks at risk and fresh evidence; Operations with fresh evidence, active tasks, tasks at risk and memory cards; Product and decisions with memory cards, active tasks, fresh evidence and index coverage; Knowledge base with index coverage, indexed storage, fresh evidence and knowledge density. The cards are figures the page already loads (nothing new is counted) and the charts below them stay; General shows the usual nine. The evidence ledger follows the template too (V0.2.175): Knowledge base and Operations open it as a **list**, the others as a grid, until a person picks a view themselves (their choice stays), and the *File types* filter lists the template's preferred types first (Knowledge base: Word, PDF, Excel, PowerPoint; Operations: Markdown, Note, Text; Product and decisions: Markdown, Note, Word; Software engineering: Code, Markdown, Repository). The **assistant** follows the template as well (V0.2.176): it lists its jobs in the template's order (Operations asks and searches first, Software engineering looks up symbols first, Knowledge base finds files first), offers the template's suggested questions as buttons above the message box (choosing one fills the box and sends nothing, and they step aside once the person types or a chat has begun), and the command palette lists the assistant's commands in the same order. The **Retrieval** page shows the kinds of evidence the template suggests as chips above the search (Operations: runbooks, incidents, notes); a chip filters the search when chosen and nothing is applied before. **Settings › Template** (V0.2.177, owners and administrators) shows the template in use and a preview of every other one (its tabs, what is under More, where it opens, what it renames, its Overview cards, how many questions it suggests); choosing one asks first and says that nothing stored is moved, created or deleted. A few things can be **adjusted** on top of the template, and only what differs from it is saved: the section the workspace opens on, which sections sit under More, and the suggested questions; *Reset to template* returns to the template's own values. Each change is in the activity feed. A template also sets **how much search favours verified evidence** (V0.2.178): 10 % in General, Product and decisions and Software engineering, 15 % in Operations and incidents and the Knowledge base (the factor can be 0.8 to 1.3, so a clearly better match always still wins), and the settings preview says so. A template can also **boost** evidence by its kind (Operations: runbooks and incidents by 20 %), by its kind of document (Knowledge base: Word, PDF, Excel and PowerPoint by 15 %; Product and decisions: Markdown) or by its folder (Software engineering: `docs/adr/**` and `README*` by 15 %, code, API specifications and decisions by 10 %) (V0.2.179). A boost is a nudge: each factor is 0.8 to 1.3, all the factors that match one passage are held to 1.5 together, and a clearly better match always still wins. Operations and incidents also **prefers recent evidence** (V0.2.180): a runbook changed this month ranks a little above an equally relevant one changed a year ago (up to 20 % for a file changed just now, halving every 90 days); the other templates, and General, do not. A template also chooses **which health checks run, and in what order their findings are listed** (V0.2.181): Software engineering checks removed code, outdated references and stale memory; Operations, outdated references and stale memory; Product and decisions, outdated references first and then older versions and stale memory (and no code check); the Knowledge base, older versions, duplicates and outdated references. Indexing failures are checked in all of them, because a file search cannot see should always be reported. A new check, **Stale evidence** (V0.2.182), lists files nobody has changed or marked verified for as long as the workspace's template allows: Operations and incidents after 90 days and the Knowledge base after 180 (no other template runs it, and General never reports any). Each finding names the age, links to the file and offers the usual actions (ask for a review, mark outdated, make a task, dismiss); a file marked verified within the limit is not stale, and at most the 200 longest-untouched files are listed. The **Review queue** follows the template too (V0.2.183): Operations and incidents lists open health findings first, then files, then memory cards; Product and decisions lists memory cards first; the Knowledge base lists files first; inside each group the one that has waited longest comes first. Software engineering and General keep the mixed list, oldest first, with findings after what has waited. The **knowledge map** puts the template's emphasis first (V0.2.184): the coverage rows of the kinds of file it cares about come first (Software engineering: repositories and code; Operations and Product and decisions: Markdown and notes; the Knowledge base: Word, PDF, Excel and PowerPoint), and the kind of link it prefers (memory citations for Software engineering, Operations and Product and decisions; similar files for the Knowledge base) is listed first and drawn on top. Nothing is left out of the map; it is only arranged. A template also teaches the **assistant** the workspace's words (V0.2.185): up to twelve phrases it recognises after its own rules (in Operations, "runbook", "postmortem" and "on-call" find files, so "runbook for payments" finds files without a question mark) and one line about what the workspace is for, which Ask is given as context. A phrase only adds a route, never takes a message from a rule; the citation rule, the "indexed context is insufficient" answer and the AI policy are untouched, and without a focus Ask sends exactly the prompt it always sent. The **repository link form** starts with the rules its template offers (V0.2.186): Software engineering leaves out snapshot, test-data and generated files, Operations leaves out Terraform state and logs, and Product and decisions and the Knowledge base ask for documents only. They are an offer, shown in the form with a note saying where they come from; the person keeps, edits or clears them, the link records what was kept, and a repository that is already linked is never changed. A **guide for writing a template** (`docs/TEMPLATES.md`) and a checker (`npm run templates:check`) cover the rest of the work (V0.2.188): copy the example, fill the blocks, run the checker, which names the file, the line and the column of anything wrong, raise the version of a template that changed, and try it in a workspace; no template id is ever written in code. An **operator** can add templates without a release (V0.2.189): the valid `*.json` files of the folder in `REPOMEMO_TEMPLATES_DIR` are offered next to the built-in ones, read when the server starts, and tagged *Custom* in the picker. A file that is not valid, is named like a built-in template or is too big is left out, named in System › Overview (the file, the place in it and what is wrong), in the server check and in the log, and it never stops the server. System › Overview has a **Templates** panel (V0.2.190) that lists every template the server offers with its version and where it came from (built into the server, or the custom file), the folder, and each file that was left out with the place in the file and what is wrong. In the console, `templates list` and `templates show <template>` say the same, and `repomemo-console templates validate <file>` checks a file on your machine with the server's own rules before it goes in the folder, with no server and no sign-in. An owner or administrator can also **download a workspace's setup as a template file** (V0.2.191) from Settings › Template: the template it uses with its saved adjustments, under an id and a name of their choosing, ready for the templates folder of another server (or of this one under a new id). Nothing from the workspace's content is in the file. The Review queue lists health findings in the same order; General runs every check as before. The releases of track N go on to make it rename sections, choose the Overview cards, weigh search results, pick the health checks and more, one block at a time ([technical/workspace-templates.md](technical/workspace-templates.md)).

### Workspace pulse (Overview)

**Layout (V0.11.83).** The Overview opens as the dashboard does: five tiles (evidence, indexed share, memory, active tasks, people), then *Evidence breakdown* (a donut divided by type, by size, by language or by what is kept: evidence, earlier versions, previews and trash (V0.12.152); a slice or its list entry brings it forward) beside *Evidence added* (files or data stored in the last 30 days against the 30 before, from the dashboard's figures for the workspace). An organization's Overview has the same two cards narrowed to its workspaces.

This is a live snapshot computed on each visit:

- **Index coverage**: the percentage of artifacts that are indexed. Pending artifacts are counted and their size is shown.
- **Fresh evidence**: artifacts added or updated in the last 7 days.
- **Knowledge density**: searchable passages per indexed file.
- **Code symbols**: functions, classes, interfaces, enums and methods extracted from code in TypeScript, JavaScript, Python, Rust, Go, Java, C, C++, Ruby, Kotlin, Swift, Scala, shell, PowerShell, SQL, CSS, Terraform, Dart, Lua, Elixir, the scripts of Vue, Svelte and Astro components, C# and PHP; since V0.3.17 also Go package-level constants, variables and named types (`type ID int`, `type A = B`), Java fields, C# properties and PHP properties and constants (a local inside a function is never a symbol). Existing files are indexed again in the background after the upgrade.
- **Team**: member count, active tasks, blocked and overdue tasks ("at risk"), comment count.
- **Charts**: evidence by type, storage by type, languages, 14-day activity, activity by action, and members by role.

Deleting a workspace **permanently removes** all of its evidence, memory, tasks and memberships.

---

## 5. Evidence (artifacts)

Evidence is anything the team stores. Each item is called an **artifact**.

### Adding evidence

| Method | Details |
|---|---|
| **Write a shared note** | A title and a rich-text body (headings, lists, code, links), stored as Markdown. Notes are filed into the folder that is open. |
| **Upload files or a folder** | Choose several files at once, or (in the Evidence view) a whole folder: its subfolders become evidence folders, up to the folder depth limit, and hidden, dependency and build folders (`.git`, `node_modules`, `target`, `dist`, `build`…) are skipped. Each file can be up to **10 MiB**; unsupported and oversized files are left out with a notice. A progress bar counts the uploads, and files that could not be stored are listed. Uploads are grouped under the source "Shared uploads". |

**Supported file types:** Markdown (`md`, `mdx`), text (`txt`), code and config (`rs`, `ts`, `tsx`, `js`, `jsx`, `py`, `json`, `toml`, `yaml`, `yml`, `sql`, `html`, `css`, `sh`, `ps1`, `c`, `h`, `cc`, `cpp`, `cxx`, `hpp`, `hh`, `rb`, `kt`, `kts`, `swift`, `scala`, `bash`, `tf`, `dart`, `lua`, `ex`, `exs`, `vue`, `svelte`, `astro`, `dockerfile`, `makefile`, `proto`, `graphql`, `gql`), business documents (Word `doc`, `docx`, `odt`, `rtf`; Excel `xlsx`, `xlsm`, `xls`, `csv`, `tsv`, `ods`; PowerPoint `pptx`, `ppt`, `odp`; `pdf`; OneNote `one`; Outlook `eml`, `msg`), EPUB `epub`, Jupyter Notebook `ipynb`, Log `log`, XML `xml`, HTML `htm`, reStructuredText `rst`, AsciiDoc `adoc`, AsciiDoc `asciidoc`, Org `org`, LaTeX `tex`, Subtitles `srt`, Subtitles `vtt`, Calendar `ics`, Contacts `vcf`, JSON Lines `jsonl`, JSON Lines `ndjson`, Diagram `drawio`, Diagram `mmd`, Diagram `puml`, Diagram `plantuml`, Mailbox `mbox`, Mailbox `pst`, and images (`png`, `jpg`, `jpeg`, `gif`, `webp`, `svg`, `bmp`, `heic`, `heif`, `avif`). **Images can be uploaded only once the workspace has an image (vision) AI provider**, because an image is made searchable through its AI description. An SVG is shown in the page but never opened on its own, because its scripts would then run as RepoMemo (since V0.1.65).

If the same file with the same content is uploaded twice, it is stored only once.

### Folders

Evidence can be organised in **nested folders, up to 5 levels**. Writers create, rename and delete folders (deleting removes everything inside, after a confirmation that shows the counts) and move files between folders. Folders themselves cannot be moved yet. Uploading a folder recreates its subfolders.

### Linked folders

Since V0.15.64. An owner or admin links a folder on the server from the Evidence ledger (**Link folder**), so files that are already there need no upload. RepoMemo only reads: nothing under the folder is written, renamed or deleted.

- The check before linking says how many files will be read. A git checkout (the folder or one above it) is offered as a repository and cannot be linked as a folder; checkouts below it are left out and listed to be linked on their own.
- Every supported type is read, up to 10 MiB a file. Left out and counted at the folder's top: other types, larger files, hidden, dependency and build folders, links and junctions, and files that look like secrets.
- The ledger shows it as a card marked *Linked* with its path, browsed with the ledger's path, back, forward, search and sort. Its files are read-only and belong to no ledger folder.
- *Sync now* and the repository polling bring changes in; *Unlink* removes what was indexed and touches nothing on disk. A missing or unreadable folder keeps what was indexed.
- The repository rules apply: allowed folders, *Who can link a local repository*, no network share unless a root is on one. The server's data folder and folders over 20,000 files are refused. The server keeps a copy of each file.

**Link repository**, beside it, is the Settings form in a dialog. Figures count linked folders apart from repositories: *Repositories in sync* leaves them out, and System › Overview has a line for each.

### Business documents

Office files, PDFs and emails are previewed in the browser: text and tables for Word and Excel, slides for PowerPoint, the message for Outlook, and the PDF itself. When the operator has turned previews on (`REPOMEMO_OFFICE_PREVIEWS`, off by default) and **LibreOffice** is installed in a release at or past the fixed ones (System › Overview shows its version, whether it runs in a sandbox, and the reason when a release is refused), Word, Excel and PowerPoint files are also shown as a layout-accurate PDF. **Open in Office** opens the file in the desktop Office app through a short-lived link (not for formats that can carry macros, such as `.xlsm`: those are read here or downloaded); download is always offered. A link in a note or an answer that goes to another site, including one written `//host/path`, shows its host and opens in a new tab. OneNote text is recovered approximately and labelled so.

### Working with evidence

- **Browse**: filter by name or path and by type, and switch between grid and list views.
- **Review several items**: select files, preview their names and paths, then mark them verified, needing review or outdated. The result lists each updated item and each refusal. Failed items stay selected; every successful change enters that item's lifecycle history.
- **Artifact page** (`/spaces/:id/artifacts/:artifactId`) shows:
  - metadata: type, language, and whether it is indexed
  - **provenance** in one place: source name and identifier, import or latest source sync time, current content time, last successful index and index version, and review state; an item whose current content has no index says so
  - **stored content** as a text preview; Word files are converted to text
  - **indexing status**: *Indexing…* right after saving, then *Indexed*
  - a failed index shows its reason; a writer can retry that item and see the accepted job and final result. Workspace Health offers the same scoped retry for failed evidence to owners and administrators
  - for owners and admins only, an **Indexed chunks** button that opens a dialog with the stored passages, their line ranges, and a **Re-index** action
  - **rename** and **delete**, for writers
  - **Version history** for an uploaded file that has taken a new version: each version with who uploaded it and when; its text can be read, and any version compared line by line with the one before it or with the current one. A person who can change the file can **restore** an earlier version (V0.3.8): after a confirmation it becomes a new version with that content, the version it replaces stays in the history (so nothing is lost and the history only grows), and the file is indexed again; the current version cannot be restored over itself, and restoring counts against the workspace's storage allowance like an upload. Earlier text stays readable for as long as the file exists
- **Lifecycle review**: every artifact has a status:
  `active` → `needs_review` → `verified` / `outdated` / `superseded`
  Each artifact can also have an **owner** (a workspace member) and a **review note**. `superseded` requires choosing the replacement artifact. Every change is kept in a **lifecycle history**.
- **Discussion**: threaded comments of up to 5,000 characters. Typing `@` **suggests the workspace's members** (narrowed as you type; choose with the arrow keys and Enter), and a typed `@someone@example.com` **notifies that workspace member**. Authors edit or delete their own comments, and admins and owners can moderate any comment.

---

## 5b. Repositories

A team's code usually already lives in a git repository, with many files and a history. Uploading it file by file would be slow and would go stale at the next commit. The **Repositories** section connects a repository instead and keeps the workspace in step with it.

| What you do | What happens |
|---|---|
| **Add a repository link** (owners and admins, in **Settings › Repositories**) | Enter the folder of a git checkout on the server and press **Check access**. RepoMemo tells you whether the server can read it, which branch and commit it would read, and about how many files it would index. **Link and sync** stores the link and starts the first sync. RepoMemo reads what the branch has **committed**: never uncommitted edits, ignored files or build output. |
| **Sync now** (writers) | RepoMemo compares the branch's latest commit with what it stored. Only new and changed files are read and indexed; unchanged files cost nothing. |
| **Automatic sync** | Every few minutes the server checks whether each linked branch has new commits and syncs the ones that moved, so nobody has to press Sync now. A sync that fails is not retried for the same commit for an hour. |
| **Edit a link** (owners and admins, in Settings) | Choose a branch (default: whatever is checked out), and **include** or **exclude** paths with patterns such as `docs/**`, `src/`, `**/*.test.ts`. Applies from the next sync. |
| **Browse files** | The repository's files, filterable by path. Each opens like any evidence: preview, lifecycle, comments. |
| **Remove a link** (owners and admins, in Settings) | Removes the repository's files, their index and memory links from the workspace. The repository on disk is untouched. |

**How files follow the repository:**

- An **edited** file is updated in place and re-indexed. Its comments, memory links and tasks stay attached. If it was *verified*, it goes back to *needs review*.
- A **renamed** file (same content) keeps its identity under the new path.
- A **deleted** file stays readable for the memory cards and comments that cite it, but it leaves search and Ask, and is marked *outdated* with the commit that removed it.

**Skipped automatically:** dependency and build folders (`node_modules/`, `vendor/`, `dist/`, `build/`, `target/`…), lock files, minified files, images, files over 1 MB and binary files. Each sync reports how many files were skipped and why.

**The repository as one evidence item.** Each linked repository appears in the **Evidence ledger as a single item**, next to notes and uploads, and can be reviewed, discussed, cited by memory cards and moved into a folder like any evidence. Opening it shows the **repository page**:

- **Sync state**: location, branch, commit, files, with *Sync now* and a file browser.
- **Summary**: what the repository is, its main parts, technologies, how to build or run it and where to start reading, written by the workspace's AI provider **only when someone asks**, with links to the files it is based on. The page says when the repository has changed since the summary was written.
- **Content overview**, with no AI: languages, folders, key files (README, manifests, entry points, docs), the opening of the README, and recent commits.

The **knowledge map** draws each repository as one ringed dot, sized by all of its files and linked to similar evidence and to memory cards that cite any of its files, and the **health checks** compare the repository as a whole rather than file by file.

The repository's individual files are searchable and citable like any evidence, but they are listed in the Repositories section (and from the repository page) rather than the Evidence ledger, and they cannot be renamed or deleted one by one: change them in the repository, or exclude their path.

**Availability:** repository links are a setting of each workspace. A link is either a folder the server can read (inside the folders the operator allows with `REPOMEMO_REPO_ROOTS`; since V0.2.143 only system administrators link one unless System › Settings › *Who can link a local repository* says workspace administrators may) or, since V0.2.20, a remote repository by `https` address with a token, or by `ssh` with a deploy key and the host's pinned key (the operator names the host with `REPOMEMO_GIT_ALLOWED_HOSTS`). A remote link is kept as a copy on the server, within a size and a time cap, and can have a push webhook so a push syncs within seconds. See the [technical design](technical/repository-sources.md).

---

## 6. Indexing: making evidence searchable

Evidence must be **indexed** before search, Ask, or the AI overview can use it. Indexing is **automatic**: as soon as a note is pasted or a file is uploaded, the server queues it and indexes it in the background. Nobody presses an index button, and the ledger shows *Indexing…* until the artifact is ready. Artifacts that were stored but never indexed (for example when the server restarted mid-queue) are picked up again at startup.

The stored passages are an administrative detail. Regular members see search results, snippets and citations, but not the raw chunk list. Owners and admins can open it from the artifact page, and can re-index a single artifact from there (useful after an AI provider is configured for images).

In plain terms, indexing does the following:

1. **Reads the text.** Office documents, PDFs and emails are converted to text on the server, with no outside service.
2. **Splits it into passages.** Markdown is split by heading. TypeScript, JavaScript, Python, Rust, Go, Java, C, C++, Ruby, Kotlin, Swift, Scala, shell, PowerShell, SQL, CSS, Terraform, Dart, Lua, Elixir, the scripts of Vue, Svelte and Astro components, C# and PHP are split along their structure, so a function, class or impl block is not cut in half: small neighbours are grouped, and large classes are split by method. Each passage records its scope (for example `impl Store > save`), which is also searchable. Other text and code files are split into windows of about 100 lines. Every passage keeps its line range so citations point to exact lines.
3. **Extracts code symbols** from TypeScript, JavaScript, Python, Rust, Go, Java, C# and PHP: functions, classes (structs, records), methods, interfaces (traits) and enums.
4. **Handles images differently.** The image is sent to the workspace's image (vision) provider and a **text description** is stored and made searchable, including any text visible in the image. Without such a provider, image uploads are refused with a message saying an administrator can set one up.
5. **Makes passages searchable by meaning** when the workspace has an embedding provider: a background queue turns each passage into a vector, and Settings shows the progress.

Re-indexing keeps every passage whose text did not change, so memory cards and any stored embeddings that point at it stay valid. Only passages that actually changed are replaced. When RepoMemo improves how it splits content, existing evidence is refreshed automatically in the background the next time the server starts, and images are never re-analysed by that refresh.

**Live status.** The ledger follows the server as it works: new files (including other people's) appear, *Indexing…* clears the moment a file is ready, and a failure shows its reason. A strip above the files counts what is still being indexed, and shows longer background work (making passages searchable by meaning, repository syncs) with a progress bar and a **Stop** button for writers. If the live connection drops, the page falls back to checking every few seconds and says so.

**Current behavior to be aware of:** the background queue processes up to two artifacts at a time. A file that fails to index is retried a few times, then shows its failure reason, and is retried again every few hours. Images stored before a vision provider was required (older servers) may have no description and need a manual re-index by an admin.

---

## 7. Retrieval: finding evidence

### Search

- Searches the **indexed passages** of the workspace.
- Every word must match, and words match as prefixes: `auth tok` finds "authentication token".
- When the workspace has an embedding provider, search also finds passages **by meaning** and merges both result lists, so a question phrased differently from the text still finds it. If the provider fails, search falls back to keywords.
- Filters: **file type**, **language**, **source**, and **10 / 20 / 50 results**. Filter options are built from what has actually been indexed. Further filters: the **evidence state** (current by default, so outdated and superseded files are left out; verified only, needing review, outdated and superseded, or every state), a **folder** (with the folders below it) and an **updated between** date range. Verified evidence ranks a little higher. A **Code symbols** box finds where a function, class or method is defined, and the assistant answers the same question.
- Each result shows the title, type, language, source, a snippet with the **matched words highlighted**, the path, and the line range. Clicking a result opens the artifact.
- Results say whether a passage matched keywords, meaning, or both; code definitions say they matched a symbol. A keyword-only fallback is named when semantic search could not run. The query and filters stay in the URL so the same search can be opened again.
- Keyword search does **not** use AI and works offline.

### Search all workspaces

The dashboard has one search box over **every workspace the account can read**; since V0.14.171 its two dates are picked from a calendar. Results from all of them are merged, best first, and each names its workspace and opens the file there. Each workspace is searched under its own rules: only if its AI policy lets the person use AI is the query also matched by meaning (and sent to that workspace's embedding provider); otherwise that workspace is searched by keywords only and the page says so. Workspaces the person cannot read are never searched or named. It supports workspace selection, evidence state, kind, language, source type and update-date filters. Code symbols and Ask remain workspace-scoped.

### Saved searches

Writers can save a named search that includes its filters. A new search is private to its author. A workspace owner can share it with the workspace or make it private again; searches saved before V0.4.78 remain shared. Opening a saved search executes it again under the reader's current workspace access, so it never stores or reveals an old result set. Its author or an administrator can delete it.

### Ask your evidence (AI)

- The user asks a question in plain language. On the Retrieval page, *Ask CAIRN* opens a new CAIRN chat with it, where the answer stays (V0.11.78).
- RepoMemo **first retrieves** matching passages. If nothing matches, it answers *"Indexed context is insufficient"* **without calling the AI**.
- Otherwise it sends the best passages to the workspace's AI provider. The provider is told to use only that context.
- The response contains the **answer**, formatted (headings, lists, code) and labelled as AI-generated, the **citations** (artifact, path, lines), and **warnings**, for example when only keyword retrieval could be used. Citations are numbered to match the `[1]`, `[2]`… markers in the answer, and each opens its file.
- Writers can **Save as memory** with CAIRN's job: it proposes a card from the last answer, citing its evidence, and saves it once confirmed. The AI workspace overview is asked for and saved the same way.

---

## 7b. Assistant, knowledge map and health

### Assistant

A chat panel **docked on the right of every workspace section**. It can be widened, narrowed to a slim rail, or, on a narrow screen (V0.2.48), opened as a sheet over the bottom of the page from a floating *Assistant* button (it starts closed there; *Esc* or a tap outside closes it). Each message does exactly one of five things: **find files**, **search content**, **summarize a file**, **ask a question** (the same cited Ask as Retrieval), or give a **workspace overview**. Common phrasings are recognised without AI; otherwise the AI provider picks the action, and without one the assistant lists what it can do. Finding and searching work without AI. Chats are kept per person and can be renamed and deleted. Text written by AI is labelled as such. Inside a chat the assistant **remembers the conversation**: the newest earlier messages that fit a token budget go with each question, so a follow-up such as *and what about its timeout?* finds what it is about and *summarize it* means the file just discussed. A reply says how many earlier messages it read. Lookups and searches run on what was typed.

### Knowledge map (Map)

Shows how much of the workspace is usable and how it connects, with no AI call:

- **Pipeline**: files stored → indexed (pending or failed) → passages → passages searchable by meaning.
- **Coverage** by kind of file.
- **Graph**: the files with the most passages, linked to **similar files** (when an embedding provider exists) and to the **memory cards that cite them**. A repository is drawn as one ringed node. A table view lists every link.

### Review queue (Review)

Everything in the workspace that waits for a person, in one list, without an AI call:

| Item | Where it comes from | Opens |
|---|---|---|
| **File marked for review** | A file whose state is *needs review* (set by a person or by a health action), with the note left | The file's page |
| **Memory card gone stale** | A card whose cited file changed after the card was written, was retired, or whose cited passage is gone | The card's page |
| **Health finding** | An open finding that was neither acted on nor dismissed (a stale-memory finding is shown as its card instead) | Health |

**A count and a snooze (V0.3.10).** The *Review* tab shows how many items wait for the person (it is read again every minute and after any change on the page). Each item has a **Snooze** choice (until tomorrow, for a week, for a month): the item leaves that person's list and the count and comes back by itself at the start of the day chosen. A snooze is personal: a colleague's list does not change, and anyone who can read the workspace can snooze. The page lists what is snoozed, with the day it comes back and a **Bring back** button for an immediate return. An item is snoozed for a year at most, and a person holds up to 500 snoozes in a workspace.

Each shows why it is waiting and since when, oldest first (findings have no date and follow). An item leaves the list when it is resolved where it is worked on: the file marked verified or active again, the card confirmed or edited, the finding acted on or dismissed. Members see the list; each item says who can resolve it.

### Health checks (Health)

Deterministic checks of what has drifted, with no AI call:

| Finding | Offered actions (owner and admin) |
|---|---|
| Several versions of the same uploaded file still in use | Supersede the older ones, dismiss |
| Files in use with identical content | Supersede, dismiss |
| A code symbol that was removed is still named in docs | Mark *needs review*, create a task, dismiss |
| A file in use refers to a retired (outdated or superseded) file | Mark *needs review*, create a task, dismiss |
| A file that failed to index | Create a task, mark outdated, dismiss |
| A file connected to nothing (no similar file, no memory card) | Create a task, dismiss |

A finding that was acted on stays hidden until the facts behind it change. Per check, the page counts how many findings were acted on or dismissed. **Memory cards whose cited files were retired or updated** are a finding too (`stale_memory_citations`), shown as the card with its reasons; a reviewer sees what changed in the card's *What changed* panel (V0.6.9).

---

## 8. AI integration

AI is **optional and explicit**. Nothing is sent to any AI service until an owner or admin configures and enables a provider in **Settings → AI integration**.

| Provider | Where content goes | Requirements |
|---|---|---|
| **On your network** (Ollama, LM Studio, vLLM, llama.cpp, SGLang, Jan) | Nowhere: the server is yours | Its address and a model |
| **In a cloud** (Claude, GPT, Gemini, Kimi, Mistral, DeepSeek, Groq, OpenRouter and the others of the [list](../docs/ADMIN_GUIDE.md); Azure, Bedrock and Google Cloud) | To that provider | A key, a model, and an **explicit confirmation** that content leaves the network |

- **What a person sees** (0.13): which provider answers and whether it is a cloud, before asking; which model wrote an answer and what it cost; what was sent, after masking; and *Ask another model*. They choose quick, normal or careful answers, and can use their own key where the operator allows it.
- **What an organization decides** (0.13): whether secrets stop a request, whether email addresses and phone numbers are kept from the model, whether only models on the network are used, and a monthly budget in tokens or dollars. Closed folders go to no cloud model.
- **What an administrator has** (0.13): each provider's terms beside its confirmation, prices, up to three fallbacks in turn, the day a key ends, and one switch that stops all cloud AI. A new server offers *Choose your AI* in its setup, or reads its connections from a file.
- **Test connection** checks the provider before relying on it.
- The API key is kept on the server, **encrypted**, and **is never sent back to the browser**. It is only ever sent to the address it was entered for: changing the provider's type or address requires entering the key again.
- Provider addresses that point at cloud metadata services or link-local addresses are refused, and the server operator can limit providers to a list of hosts.
- **Three kinds of provider**, each set up separately: a **text** provider (answers, overviews, summaries, the assistant), an **image (vision)** provider (image descriptions; required before images can be uploaded), and an **embedding** provider (search by meaning; `bge-m3` is suggested because it is multilingual).
- **Who can use AI** (Settings): everyone, members and above, or administrators and owners. Image descriptions and search vectors are built in the background for everyone's uploads and are not affected.
- AI powers: **Ask your evidence** (with an AI re-ranking of the best passages), the **AI workspace overview** (a briefing for someone joining the project, built from indexed excerpts, with citations), **repository summaries** (a CAIRN job, saved on the repository's page once confirmed), the **assistant**, **image descriptions** during indexing, and **search by meaning**.

---

## 9. Memory cards: durable team knowledge

A memory card is a **short, durable statement the team wants to keep**. Examples are "We chose SQLite over Postgres because…" and "Deploys must go through X".

- **Create**: a title and a Markdown body, linked to **as many evidence items** as needed. A card can also be saved from a CAIRN answer, keeping the passages it cited.
- **Search**: a text match on the title and body.
- **Card page** (`/spaces/:id/memory-cards/:cardId`): the statement (formatted Markdown), its source, and **linked evidence**, each opening its file. If the linked artifact has been deleted, the evidence is shown as missing. Writers can edit the linked evidence of an existing card.
- **Edit / delete**: writers only.
- **Export** a card as a Markdown file that includes its evidence links and line ranges, for use in a wiki, an ADR or a PR description.

---

## 10. Collaboration

### Task board

- Four columns: **Open**, **In progress**, **Blocked**, **Done**.
- Each task has a title, a description, a **priority** (low / medium / high / urgent), an optional **assignee** who must be a workspace member, optional **linked evidence**, and an optional **due date**. Overdue tasks are flagged.
- **Checklists** inside a task, where each item can be ticked.
- Search tasks, and filter by assignee or show unassigned tasks.
- Assigning a task to someone **notifies them**. The task also appears on their profile.
- A task can be deleted by its creator, or by an admin or owner.

### People and Activity

- **People** lists the members and explains what your role lets you do.
- **Activity** shows the last 100 workspace actions and a 365-day calendar. Recorded actions include evidence stored or uploaded, indexing, lifecycle changes, comments, tasks, memory, member changes, AI use and provider changes.

### Exporting and importing a workspace

Owners and administrators can download a workspace as **one archive file** from *Settings › Export this workspace* (V0.2.40). It is a compressed `.tar.gz` that any archive tool opens, holding a **manifest** (what is inside, with counts, sizes and checksums), one data document and the original files:

- **Evidence** with its folders, source names, type, language and each file's original bytes (a file stored once is in the archive once).
- **Lifecycle**: each file's state, owner, review note and its whole history.
- **Memory cards** with their citations. A citation names the file and, for a passage, its place and a fingerprint of its text, so it can be pointed at the same passage after the file is indexed again. Citations whose target is already gone are left out and counted in the manifest.
- **Tasks** with their checklists, and **comments**.

People appear as a name and an address, never as an account of this server; an anonymized account stays "Former member". Credentials never leave: AI provider keys, repository and tracker tokens and webhook secrets are not part of it, and links to a repository or a tracker are carried only as the files they brought. The export is recorded in the workspace's activity, and a workspace missing a stored file is refused with a plain message rather than exported incomplete.

**Importing** (V0.2.41) is the way back in: on the dashboard, owners and administrators of an organization choose an archive under *Import a workspace* and **check it first**. The check reads the whole file, verifies every checksum and every link between records, and says what it holds (files, folders, memory cards, tasks, comments), how big it is, which RepoMemo wrote it, and any warning, without writing anything. Only then does *Import workspace* create a **new workspace** (named as the archive or as you choose) with you as its owner. Since V0.3.20 the import runs on the server as a job and a progress bar follows it (sending the file, checking, storing the files, writing the workspace); the browser sends the file without holding it in memory, and closing the page does not stop an import that has begun. A person has one import at a time.

- Everything arrives as it was: folders, lifecycle states and history, memory cards with their citations (a cited passage is found again once its file is indexed; if it cannot be, the citation points at the whole file and the report says how many), tasks with checklists, comments and the workspace's AI policy. Dates are kept; files are searchable as soon as they are indexed in the background.
- **Nobody is credited by account.** An archive can be written by anyone, so its authors are not believed: comments, tasks and history belong to you, and the original name is kept in the text ("Originally written by Ada on 2026-10-14"). Owners, reviewers and assignees become notes for the same reason.
- An archive that is damaged, from a newer RepoMemo, too large for the server (`REPOMEMO_MAX_IMPORT_MB`) or for a workspace's storage allowance, or whose records disagree, is refused with the reason, and a failed import leaves no workspace behind.

---

## 11. Typical team journey

```
Create organization ─► Create workspace ─► Invite teammates (by link, or add existing accounts)
      │
      ▼
Paste notes / upload files ─► Index evidence ─► Search / save searches
      │                                              │
      ▼                                              ▼
Review lifecycle, discuss with @mentions     (optional) configure AI ─► Ask with citations
      │                                              │
      ▼                                              ▼
Create tasks from findings  ◄──────────────  Save conclusions as memory cards ─► Export
```

---

## 12. Desktop app

Since V0.2.49 the **desktop app is a window onto a server.** On first start it asks for the address of a RepoMemo server (`https://...`; plain `http://` only for a server on your own network), checks that a RepoMemo server answers there, and then shows exactly the pages the browser shows, after you sign in. The app talks to that server only and cannot be sent to another site (links to the outside open in your system browser). Your session is kept in the computer's credential store (Windows Credential Manager, macOS Keychain), so a restart does not ask for the password again; *Change server* in the left rail forgets the server and the session. Pages that open in a new tab or hand a file to Word in a browser save the file instead. From V0.4.46 an app packaged for one server (`REPOMEMO_PRESET_SERVER` when it is built) opens straight on that server's sign-in page, with no address field and no *Change server*; the shell refuses any other address. From V0.4.47 an administrator can put a `repomemo-desktop.json` beside the app (or in its config folder) to name the server, the app, whether the person can change the server and a help link; the same app with two files talks to two servers, and a file that is wrong is shown and not obeyed. From V0.4.51 the app has the RepoMemo icon, runs as one window per person (starting it again brings the first to the front), comes back at the size and place it was left, and its title bar names the page and the workspace you are on. From V0.4.52 an export or a download in the app (a workspace archive, a memory card, a document, a template file, the audit trail, a log file) opens the system's save dialog and saves where the person chose; nothing is said of a download they cancelled. From V0.4.53 the app shows a system notification for a new notice while it is in the background (only the notices your notification preferences let through), and its icon shows how much waits: your unread notices and the items waiting in Review. From V0.4.54 a browser page offers *Open in the app* (in the account area and on each notice), and the app, if installed, shows the same page on the same server; the app takes only RepoMemo's own pages for its own server and says why when it turns a link away. From V0.4.55 an administrator can give the app the certificate of the company's own authority (`certificate` in `repomemo-desktop.json`), and a server behind it works; the bundle is trusted for that server only, never for another site. From V0.4.56 the app can tell you a newer version is ready and install it when you agree: from your administrator's update feed, or, if you turn on Check for updates in the account area, from RepoMemo's releases. An update that is not properly signed is refused.

---

## 13. Known functional gaps and limits (reviewed at V0.4.102)

These are observed in the code and are useful for prioritizing. The roadmap item that addresses each one is in brackets. Rows that describe an earlier version say so; the first table lists what is **not shipped** at V0.4.102, so no proposed capability reads as present.

**Proposed or not built at V0.4.102**

| Capability or limit | Status |
|---|---|
| Single sign-on and provisioning from an identity provider | **One OpenID Connect provider is built** (V0.5.1–V0.5.8: sign-in, required sign-in with a break-glass account, group mapping, session deadline) and has **not been validated against a live provider**; SAML and SCIM provisioning are not built ([plan](plans/2026-10-27-0.5-single-sign-on.md)) |
| OCR of scanned PDFs and pictures of text on the server | **Deferred** (V0.6.22): no pilot owner. A vision model of Claude or GPT reads a scanned PDF (V0.13.48). Scans and screenshots are kept and previewed, not read; a screenshot is found by name, or by an AI description when a vision provider is set |
| Scale-out: PostgreSQL, object storage, more than one server | **Not built**; one server, SQLite and a file store |
| A hosted RepoMemo service | **Not offered**; self-hosted only |
| Published releases, signed installers and signed updates | **Not yet**: the only 0.4 tag, `RM-V0.4.0`, does not match the `vX.Y.Z` form the release workflows start from (documented in V0.6.17), so release images, archives and installers are built by CI on a tag but not yet published or validated end to end; signing keys do not exist yet ([evidence](technical/release-evidence-0.4.73.md)) |
| Linux arm64 builds; signed updates for Linux and macOS | **Left out of 0.4** on purpose |
| Live browser, zoom (200%) and screen-reader validation of the web client | **Open**: automated keyboard, contrast and layout checks pass; the manual checks await a reachable preview (V0.4.90, V0.4.91) |
| Organization-defined workspace templates, per-user layouts | **Not built** (see the template table below) |
| Branch documents under `mindmap/functional/` | **Not written**; the canonical guides are under `docs/` ([index](../docs/README.md)) |

**Where each primary workflow is documented**

| Workflow | Canonical guide |
|---|---|
| Install and first sign-in | [Quick start](../docs/QUICK_START.md), [Deploying RepoMemo](../docs/DEPLOYMENT.md) |
| Create a workspace, add evidence, index state, review, memory | [User guide](../docs/USER_GUIDE.md#3a-five-workflows-to-learn-first) |
| Search, Ask and citations | [Search, Ask and citations](../docs/SEARCH_AND_ASK.md) |
| Review, comments, tasks, notifications | [Collaboration](../docs/COLLABORATION.md) |
| Administration and invitations | [Administrator guide](../docs/ADMIN_GUIDE.md) |
| Operations, backup, restore, upgrade | [Operator runbook](../docs/RUNBOOK.md) |
| Secrets, tokens, TLS, audit | [Security administration](../docs/SECURITY_ADMIN.md) |
| Scripts and tokens | [Using the API from scripts](../docs/API.md) |

**Gaps observed in the code** (each row names the release that narrowed it)

| Gap | Impact |
|---|---|
| Only GitHub and GitLab are connected | Issues (V0.2.27) and pull or merge requests (V0.2.28, GitLab V0.2.29) with their comments, reviews and commits are evidence (Settings › Issues and pull requests), and the files, symbols and commits they name are linked both ways (V0.2.30), as are the other issues and pull requests they refer to by number (`#12`, `owner/repo#12`, a GitLab `!12`) or address (V0.3.21); a pull request shows who approved it and who asked for changes (V0.3.21). A connector can have a webhook (V0.2.31) and pauses itself when the tracker asks to wait or refuses the token [F17]. |
| A citation's old text is opened from the server's copy | *View at commit* (V0.2.26) shows a cited file as it was at the commit it names, while that commit is still in the repository's copy; since V0.3.14 a memory card's linked evidence and the files a repository summary is based on offer it too, when the card's link named a commit (a citation saved from an answer does; one picked by hand does not) and the summary names the commit it describes [F16d, F16e]. |
| `CODEOWNERS` owners are matched only by address | They show on a repository file's page since V0.2.25. Since V0.3.15 an owner written as an address that is a member's account address shows as that member, and a person who can change the file can **ask them to review** it (a task is assigned to them, once while it is open, and they are told like for any assignment). A `@handle` or team is the code host's, not RepoMemo's, so it stays a hint; nothing is assigned by itself, and owners are not shown in the file list or in search results [F16c, F16f]. |
| Assistant answers name the last author only beside their citations | The last author and date of a repository file show on its page, in the file list and in search results since V0.2.24 [F16b], and, since V0.3.16, beside each citation of an answer, a summary or the assistant (*changed by Ada on Oct 1, 2026*). The text of an answer does not say it, and the author is not sent to the AI provider with the passages [F16g]. |
| Remote repositories and trackers need a named host, and pushes are noticed by polling unless a webhook is set up | `https` links work since V0.2.20 (a read-only token for private ones) and `ssh` links since V0.2.21 (a deploy key and the pinned host key); each clone has a size and a time cap since V0.2.22 and counts in the workspace's storage allowance; a push webhook (GitHub, GitLab or a signed generic call, V0.2.23) queues a sync at once, otherwise the server polls; since V0.3.22 the webhook's dialog lists the calls it received and why one did not become a sync, and a writer can send one again. git resolves host names itself, so for a name that points at a private address the host list is advisory: an egress rule is what enforces it [F4 phase 2, F16a]. A file renamed and edited in one commit keeps its history since V0.1.73 when at least about half of it is unchanged. |
| Search across workspaces is plain | The dashboard search (V0.2.33) merges every readable workspace by score; since V0.3.12 it takes a kind of file, a language and a range of days, and also finds memory cards (left out while a kind of file or a language is chosen). It does not cover code symbols or Ask, which stay inside one workspace [F5b, F5d]. The assistant remembers a chat since V0.2.32, for questions and summaries, and since V0.3.11 for lookups and searches too: "search for it" after "find the file about login" searches for *login* (the model's routing still reads a message alone). |
| Mail is optional, and without it links are passed on by hand | Mail delivery exists since V0.2.9 (System › Settings › Mail, over TLS): invitations are mailed since V0.2.10, "Forgot your password?" works by mail since V0.2.11, task assignments and mentions are mailed since V0.2.12, and addresses are verified since V0.2.13 (an account that registered on an open server waits for its link before creating organizations or workspaces; an invitation counts), which is why registration is closed by default. One address is sent at most 12 messages an hour and one person causes at most 60 (V0.2.52). Without mail set up, invitation and reset links are shown to copy [F6 in V0.2.9–V0.2.12, F12 in V0.2.11, F13 in V0.2.13]. |
| Accounts are never deleted | They are deactivated (V0.2.16) and anonymized (V0.2.17); the account row stays as *Former member*. Log files and earlier backups keep the old address until they age out. |
| Archives are not a sync | A workspace exports (V0.2.40, Settings) and imports as a new workspace (V0.2.41, dashboard); it is a copy, not a link: nothing keeps the two in step, and importing the same archive twice makes two workspaces. Since V0.3.19 the archive carries a file's earlier versions and the saved searches too; assistant chats and the activity feed are not in it. [O2, F20b]. |

**What workspace templates do not do (V0.2.163–V0.2.193).** A template orders, names and weighs what RepoMemo already has, and the rows below are the edges of that:

| Gap | Impact |
|---|---|
| Templates are not an organization's own | An organization cannot save a template for all its workspaces. An operator loads files from `REPOMEMO_TEMPLATES_DIR` (V0.2.189, read at start, so a change needs a restart) and a workspace's setup downloads as a file (V0.2.191); organization-defined templates are a V0.4.0 direction (decision 28). |
| A template adds nothing | No new section or module is defined by a template, there are no per-user layouts, nothing is indexed or chunked differently per template, no template is installed from a URL, none is written by an AI, and existing evidence is never moved into a template's starter folders. A template never changes who can see or do anything. |
| Existing workspaces stay on General | Nothing is moved to a template on upgrade; an owner or administrator chooses one in Settings › Template, and General reproduces the behaviour from before templates (checked by tests against V0.2.162's figures). |
| A dashboard card shows one of four figures | The headline is memory cards, active tasks, code symbols or sources, because the dashboard answers for every workspace in one request (V0.2.187); the narrow navigation rail does not show templates. |
| The Overview cards are figures the metrics already carry | A template names cards of the metrics the page loads. Since V0.3.18 four more exist: **Repositories in sync** (linked repositories whose last sync finished), **Reviewed in 90 days** (files whose lifecycle was reviewed), **Needing review** (files marked for review plus stale memory cards) and **Duplicates** (files that repeat another's exact content); the built-in templates keep the figures they chose, and documents by kind is still not a card (V0.2.174). Software engineering's map puts repositories and code first because symbols are not a kind of file on the map (V0.2.184). |
| A template is readable by everyone who signs in | A template holds no secrets, and its focus line reaches the AI provider of the workspace (security review T5). |

Invitation links and administrator reset links, gaps until V0.1.62, shipped in V0.1.63.

---

## Branch documents (planned, none written)

This gateway is the root of the functional mindmap. These pages **do not exist yet**; until they do, the task guides in the [documentation index](../docs/README.md) are canonical. Each branch can grow into its own page under `mindmap/functional/`:

| Branch | Planned page |
|---|---|
| Roles and permissions | `functional/roles-and-permissions.md` |
| Account, profile, notifications | `functional/account-and-notifications.md` |
| Organizations and workspaces | `functional/organizations-and-workspaces.md` |
| Evidence and lifecycle | `functional/evidence-and-lifecycle.md` |
| Indexing, retrieval, Ask | `functional/indexing-and-retrieval.md` |
| AI providers and privacy | `functional/ai-and-privacy.md` |
| Memory cards | `functional/memory-cards.md` |
| Tasks and collaboration | `functional/tasks-and-collaboration.md` |

## Glossary

| Term | Meaning |
|---|---|
| **Artifact / evidence** | A stored item: a note, file or image. |
| **Source** | Where artifacts came from: "Pasted notes", "Shared uploads", a connected git repository, or an imported folder on desktop. |
| **Repository / sync** | A connected git repository, and the action that brings its files in step with the branch's latest commit. |
| **Chunk / passage** | A searchable slice of an artifact that keeps its line range. |
| **Symbol** | A named code construct such as a function or class, extracted during indexing. |
| **Citation** | A pointer from an AI answer or memory card to the exact artifact and lines that support it. |
| **Memory card** | A durable, human-curated statement linked to evidence. |
| **Lifecycle** | The review status of an artifact: active, needs review, verified, outdated or superseded. |
| **Provider** | The AI backend, on your network or in a cloud, that a workspace uses for one purpose: text, vision (images) or embedding (search by meaning). |
| **Folder** | A named group of evidence inside a workspace, nested up to 5 levels. |
| **Note** | Evidence written in the app with the rich-text editor, stored as Markdown. |
| **Knowledge map** | The page that shows indexing coverage and how files and memory cards connect. |
| **Health finding** | A deterministic observation of drift (duplicates, older versions, removed symbols still named…) with actions. |
| **Environment** | The folder under `workspace-data/` that holds all of one server's data. |
| **Invitation link** | A one-time link for one email address and role, used to join a workspace or organization. |
| **Personal access token** | A revocable `rmp_…` key that acts as its owner for scripts, CI and the terminal console. |

### V0.4.79 portable citation exports

Ask answers can be exported as Markdown. Each citation resolves its current source identifier, artifact ID, line range or section, and review state; unavailable or inaccessible sources get an explicit MISSING SOURCE marker. Memory card Markdown exports include the same provenance and mark removed links.

### V0.4.80 bounded list pages

Evidence and System jobs load one bounded page at a time. The next page uses the last item as its cursor, keeping the requested filters and stable order; the total remains visible. Workspace job lists also accept a cursor. Existing offset requests continue to work.

### V0.4.81 bounded search

Workspace searches return within five seconds and cross-workspace searches within ten seconds; a timed-out response says explicitly that results are incomplete. Search terms and result counts remain bounded, and requests over 512 characters are refused. The browser cancels a superseded workspace search and shows a specific timeout recovery message.

### V0.4.82 fair background work

Indexing requests rotate between workspaces. Embedding processes at most two 32-chunk batches before yielding to another waiting workspace. System Overview shows how long the oldest indexing and embedding requests have waited, how many index retries are waiting, and how many retries have been enqueued since startup.
### V0.4.83 restore drill

The backup drill exercises a checksum-verified second copy, isolated restore, database integrity, two accounts and evidence bytes, while leaving the live fixture available. Restoring a copied backup checks its `SHA256SUMS`; every restore checks SQLite integrity before reporting success. Operators can run `npm run backup:drill` locally and in the Rust CI gate.

## V0.4.84 — Revoked access

- Removing a member ends their live workspace stream and blocks new reads and reconnects.
- Ending sessions or revoking a personal token closes streams and blocks future requests.
- Denied workspace reads appear in the system audit trail.

## V0.4.85 — Private certificate authorities

- A desktop connection configured with a private CA relays uploads and event responses to its chosen server over verified TLS.
- The relay requires the app's route secret and returns external redirects without following them.

## V0.4.86 — Workspace navigation

- The rail keeps a workspace switcher available on every primary screen.
- Search, evidence and review are the prominent default destinations; the open section stays visible even when it normally lives in More.
- The workspace bar names both the workspace and current section.

## V0.4.87 — Search result scanning

- Workspace and cross-workspace results present a title, evidence state, path, source, match reason and passage preview in a consistent order.
- Search controls and the previous result count remain visible while a new query runs.

## V0.4.88 — Dense views

- Evidence list rows show full wrapped paths, visible row actions and aligned multi-selection.
- Jobs and users tables wrap long values within bounded columns; users can sort by name, connection or join date.
- Task cards keep controls in one location and can be ordered by priority, due date or title.

## V0.4.89 — Feedback and recovery

- Workspace, evidence and task screens say when data is loading or unavailable and provide a retry action.
- Search distinguishes incomplete timed-out results from a complete empty search and offers a rerun.
- Empty filtered evidence and task views offer Clear filters; Jobs distinguishes an empty queue from an unavailable list.

## V0.4.90 — Accessible interaction

- The narrow assistant opens as a named modal sheet. Tab stays inside it, and closing it returns focus to the opener.
- Review loading and failed refreshes are announced inline with a retry action.
- Reduced motion removes decorative transitions and animations while keeping state changes immediate. Automated contrast and keyboard checks cover light and dark themes; manual screen reader validation remains open because the local preview was unreachable.

## V0.4.91 — Small windows and zoom

- At 320 CSS pixels, including a 640 pixel window at 200% zoom, the header puts account actions on their own row rather than hiding them.
- Search result metadata, notices and dialog actions wrap inside the available width. The narrow page keeps vertical scrolling available.
- Focused layout checks cover those rules; live zoom validation remains open because the local preview was unreachable.

## V0.4.92 — README entry point

- The README states the current version and what RepoMemo is in one screen, then offers the four ways to run it: containers, direct install, the desktop app and a development checkout.
- A role table sends users, administrators, contributors and planners to their guide. Feature detail lives in the user guide and the functional mindmap, not in the README.

## V0.4.93 — Documentation index

- `docs/README.md` answers "which page do I read for this task?" for users, workspace owners, system administrators, operators and API users, and lists contributor references. Historical pages are named as unmaintained records.
- Each task has one canonical guide; the index links to it rather than restating it.

## V0.4.94 — First run

- A new administrator sees the prerequisites, the images and when each runs, the seven setup steps (code, administrator, checks, access, logging, first workspace, review) and the default ports before starting.
- The guides state that only the locally built container path has been run; the published-image pull, the TLS edge, upgrade and direct install await a tagged release.

## V0.4.95 — User workflows

- The user guide states five end-to-end workflows with their role requirement and expected result: create a workspace (owner or admin), add evidence (member and above), read the index state (Indexing…, Indexed, Not indexed), review sources, and save memory.
- It separates stored text (notes, files, cards) from generated text (Ask answers, which are labelled and cited) so a reader knows what a citation lets them verify.

## V0.4.96 — Search, Ask and citations guide

- One guide says what works with every AI feature off (keyword search, filters, saved searches, code symbols), what needs a provider (meaning search, Ask, summaries, image descriptions), and how search falls back to keywords with a warning.
- It states what a citation proves (the passage the answer was given, its file and lines) and what it does not (that the answer follows from it, that it is current), and that exports mark deleted or unreadable sources as MISSING SOURCE.

## V0.4.97 — Collaboration guide

- One guide covers the review states and who sets them, threaded comments and @mentions (only workspace members, never the author, only people a save adds), the four-column task board, the four notification kinds with their channels and digest, snoozing and saved searches.
- It ends with an end-to-end example and the three audit points for an owner: the Activity feed, each item's lifecycle history and the Review count.

## V0.4.98 — Administrator guide

- One page orders the administrator's work: install (host operator), first-run setup (becomes the system administrator), settings and mail, the first backup, organization and workspace, invitations, AI and the desktop app, with the account that does each.
- It states the invitation rules (single use, tied to an email address, seven days; admins grant only member or viewer; no owner is assigned in the interface) and how a leaver is deactivated and, if required, anonymized.

## V0.4.99 — Operator runbook

- One page lists the routine checks (health, logs, metrics, jobs, disk) and the procedures for backup, restore, upgrade and rollback, each with what a healthy result looks like and what to do when it is not.
- A restore never overwrites the running environment; the way back from an upgrade is the pre-upgrade backup, because a migration that ran is not undone. The page says that `upgrade.sh` was not run against released images.

## V0.4.100 — Security administration guide

- One guide says what each secret protects and what happens when it changes: a new session secret signs everyone out; a new stored-credentials key means provider keys and repository tokens are entered again, because there is no previous-key setting for it; a new backup key moves the old one to the previous-key setting and seals older backups again.
- It lists credential lifetimes, the cloud AI consent rule, trusted-proxy and TLS settings, what the audit trail and security log record, and how to verify access and audit after a rotation.

## V0.4.101 — API for scripts

- A token user can list workspaces, search, page through evidence with a cursor, add a note or file, create a task and a memory card, and follow a live event stream, with the scope each needs (read, write, admin, system).
- The documentation names which routes are for scripts and which are internal (sign-in and cookies, setup, platform, console, avatars, webhook receivers); before 1.0 any route can change between minor releases.

## V0.4.102 — Functional reference reconciled

- §13 lists what is not shipped at V0.4.102: single sign-on (proposed for 0.5.x), scale-out, a hosted service, published releases and signed installers, live accessibility validation, organization templates and the unwritten branch documents.
- A table maps install, workspace, search and Ask, collaboration, administration, operations, security and API workflows to their canonical guides.

## V0.4.103 — Technical reference reconciled

- The technical documentation now has one page that follows an upload, a search, an Ask, a lifecycle change, a backup and a restore from the HTTP route to the data it reads and writes.
- It also lists the background jobs (indexing, embedding, repository and connector sync, maintenance, backup, mail), how each starts and fails, and the boundaries between the internet, proxy, server, documents, providers and the operator.

## V0.11.308 — A system administrator can name the installation.

- **System > Settings > Instance** takes a logo, a name and a description; the sign-in page shows them beside the form, to anyone who can open it.

## V0.11.309 — CAIRN is at the bottom right of every page.

- The CAIRN button and its menu left the top bar; a floating button opens the chat on any page but CAIRN's own. The *Quick question* dialog is removed, as the panel does the same without leaving the page.

## V0.11.501 — README logo readable on dark theme.

- The README logo reads in both themes.

## V0.11.500 — Commit standard blueprint and launch post drafts.

- The commit standard and launch drafts are in the repository.

## V0.11.499 — Name and logo policy.

- A name and logo policy sits beside the MIT license.

## V0.11.498 — README points contributors to the guide.

- The README points contributors to the contributing guide.

## V0.11.497 — New logo, app icons and loading animation.

- The logo is three stacked slabs with a bookmark ribbon over them, on every page, the browser tab and the desktop icon; the full-page loading screen plays it, and shows it still with reduced motion.

## V0.11.496 — Community files: license, conduct and templates.

- License, conduct, contributing, templates and an accessibility statement are in the repository.

## V0.11.495 — Security sweep accepts the test fixtures.

- The security sweep accepts the test fixtures.

## V0.11.494 — Images take operating-system security fixes.

- Images install operating-system fixes when built.

## V0.11.493 — CI container jobs follow the current server.

- CI's container jobs follow the current setup flow.

## V0.11.492 — Provider host test names its host list.

- A provider test names the host list it checks.

## V0.11.491 — Clippy passes on Rust 1.100.

- Clippy is clean on Rust 1.100.

## V0.11.490 — Migration and container checks pass again.

- The migration and container checks pass again.

## V0.11.489 — Dependabot runs monthly and skips majors.

- Dependency update pull requests come monthly, without major versions.

## V0.11.488 — GitHub Actions and image pins updated.

- Newer CI Actions and container base images; Prometheus example on 3.17.

## V0.11.487 — Rust dependencies updated.

- Rust dependencies at their newest compatible versions; nothing visible is meant to change.

## V0.11.486 — Web packages updated, jsdom advisory closed.

- Web packages at their newest minor versions; nothing visible is meant to change.

## V0.11.485 — Unused Rust dependencies removed.

- Two unused Rust dependency lines are gone; nothing visible changes.

## V0.11.484 — Port: sign-in.

- Sign-in, invitations, tokens, setup and AI provider settings run on SQLite or PostgreSQL.

## V0.11.483 — Porting recipe and pilot.

- Accounts, sessions and two-step sign-in run on SQLite or PostgreSQL through one query layer; the other modules are still SQLite only.

## V0.11.482 — Tests on both databases.

- The PostgreSQL migrations are applied and compared with SQLite's tables by a test, and CI runs it on PostgreSQL 15.

## V0.11.481 — UX walkthrough.

- A sheet lists every screen and every UX row's done-when for the maintainer to walk.

## V0.11.480 — DESIGN.md layout chapter.

- DESIGN.md states the layout rules, a do and a don't for each.

## V0.11.479 — The guide follows the new layout.

- The user guide names each settings screen by its group and name.

## V0.11.478 — Focus after every action.

- A button disabled while its work runs gets the keyboard focus back when it is enabled.

## V0.11.477 — The same shortcuts on every list.

- `/` focuses a list's search and `N` starts a new item on tasks, evidence, memory and projects; projects gains a search.

## V0.11.476 — Vite patched.

- The development server's `vite` is 8.3.8.

## V0.11.475 — The export of my data is bounded.

- The personal export holds the newest 5,000 exchanges with CAIRN and says in the file when older ones were left out.

## V0.11.474 — A profile save is all or nothing.

- A profile save that is refused for its name no longer keeps the time zone sent with it.

## V0.14.227 — One screen for problems.

- In a signed-in page, no network, an unreachable server, an ended session, a part that will not load and a crash each show the same kind of screen. The page underneath is kept until the connection returns.

## V0.14.225 — The overview starts with its figures.

- **Needs attention** is a button in the header, beside **Getting started**, and opens the list; other notices follow the figures. Breadcrumbs are words only.

## V0.14.220 — Long breadcrumbs fold.

- The bar is as wide as its trail, at most to the middle of the page; middle steps that do not fit are in a "…" menu.

## V0.14.209 — The breadcrumb is beside the search bar.

- In the top bar over the content; the search bar stays centred while breadcrumbs are off.

## V0.14.208 — Breadcrumbs are optional.

- **Breadcrumbs** in the account menu turns them on for this browser; they are off by default.

## V0.14.206 — The breadcrumb is above the tabs.

- It is inside the content panel; the search bar is centred again.

## V0.14.205 — Shorter addresses.

- The address bar reads `/orgs/<10>/spaces/<10>/menu/submenu`, `/system/settings/<page>`, `/cairn/admin/settings/<page>` and `/profile/<section>`. The last 10 characters of an id name an organization or workspace; items inside a workspace carry the whole id in 22 characters. Nothing changes in the API or the database, and earlier addresses still open and are rewritten.

## V0.14.203 — The breadcrumb is in the top bar.

- It sits over the content, with the search bar to its right.

## V0.14.200 — One page layout.

- Every page reads tab bar, breadcrumb (from the Dashboard), title, one line of description, then the content, with no separating rules. A workspace page is titled by its section; the breadcrumb names the workspace.

## V0.14.197 — System and CAIRN are Overview and Settings.

- The System area and the CAIRN administration have two tabs. Every other page of each is in the list beside **Settings**, at the address it had.

## V0.14.187 — A server that does not answer is waited for.

- A request with no answer says the server cannot be reached; the page asks `/health` every 3 seconds and, once it answers, says so and reads its data again.

## V0.11.473 — The second row flows out of its tab.

- A line drops from the open group's tab into the row of its sections, which folds in and out on the same background and stays at the top with the first row.
- V0.14.182: the row no longer folds or slides; it is placed at once and its sections fade in.

## V0.11.472 — The old rail, with a filter and sort menu.

- The rail is flat again, each workspace with its organization's icon and name under it; past eight workspaces a funnel menu beside the filter keeps one organization and sorts.
- V0.14.177 to 180: the funnel is inside the filter field, its menu opens to the right with each organization's icon, and **Reset filters** clears the name, organization and sort.

## V0.11.471 — The header's extra menu goes.

- The top bar has no three-dot menu: Create, the theme and notifications are always their own buttons, also under 640 px.

## V0.11.467 — Walkthrough of the block.

- No visible change; the sheet to check the review block by hand is written.

## V0.11.466 — Security sweep of the block.

- No visible change; the security review of the block is written and has no open high or medium finding.

## V0.11.465 — Guides follow the fixes.

- The guides and the mind maps follow the fixes of the review: due-date days, limits in characters, your data, the old webhook signature gone.

## V0.11.464 — Download my data: the button.

- Profile › Your data downloads the person's own data as one file, with what it holds said beside the button.

## V0.11.463 — Download my data: the route.

- A person can take out their own data as one file: account, sessions, token names, tasks, comments, chats and personal memory, without anyone else's content.

## V0.11.462 — Last raw colours, widths and nowrap.

- No visible change; the stylesheets have no exception left to the style rules.

## V0.11.461 — Elements styled through classes.

- No visible change; controls inside lists and forms are styled through classes.

## V0.11.460 — Control heights from tokens.

- No visible change beyond control heights moving by a pixel or two; every control height comes from the design tokens.

## V0.11.459 — Spacing tokens in the other stylesheets.

- No visible change beyond gaps moving by a pixel or two; every gap, margin and padding of the app comes from the scale.

## V0.11.458 — Spacing tokens in the shared stylesheet.

- No visible change beyond gaps moving by a pixel or two; the shared stylesheet's spacings come from the scale.

## V0.11.457 — One page width rule.

- No visible change; one rule decides the page's minimum width.

## V0.11.456 — Nothing cut between 900 and 960 px.

- A window between 900 and 960 px wide shows the whole page; the narrow layout starts at 900 px as before.

## V0.11.455 — Postman collection kept current.

- The Postman collection is part of the repository and cannot drift from the routes unnoticed.

## V0.11.454 — Build leftovers ignored.

- No visible change; build leftovers no longer show in `git status`, and the Rust build folder stops growing without limit.

## V0.11.453 — Bill of materials in a read-only job.

- No visible change; the release's bills of materials are made by a job that cannot write.

## V0.11.452 — Unused CAIRN set-up exports removed.

- No visible change; the release plan's deletion of the set-up files was narrowed because CAIRN's approved brief still uses them.

## V0.11.451 — The old webhook signature goes.

- A webhook signed over the body alone is refused for good; the temporary setting that allowed it is gone.

## V0.11.450 — No route without a visible check.

- Every route without a visible authorization call is listed with why none is needed, and CI fails on a new one.

## V0.11.449 — The route lister follows helpers.

- The route lister follows a handler into its helpers; 53 routes stay marked, most of them the caller's own data.

## V0.11.448 — A journey in two time zones.

- A browser journey checks due dates and a conflict from the list in two time zones.

## V0.11.447 — Installer checks on Windows.

- CI checks that the Windows installers refuse a data folder or settings file a standard user planted, and a PORT holding a quote.

## V0.11.446 — Personal edition checks.

- The personal edition's rules are checked on a running server: the Origin, the rate, the lock, closed registration and loopback only.

## V0.11.445 — CAIRN checks with the scripted model.

- The API checks run a CAIRN chat, a tool call, a confirmed and a dismissed proposal and a spent budget with the scripted model.

## V0.11.444 — Connector checks.

- A scripted tracker lets the API checks connect, import, sync and refuse a bad webhook signature without a real tracker.

## V0.11.443 — Repository and webhook checks.

- The API checks link a fixture repository and call its webhook signed, wrongly signed, stale, replayed and for an unknown source.

## V0.11.442 — Mail checks.

- The API checks catch the server's mail: an invitation, a password reset, a due reminder and the digest each arrive once with a working link.

## V0.11.441 — Backup and restore checks.

- The API checks make, verify, copy and restore a backup through the System routes.

## V0.11.440 — Two-step sign-in checks.

- The API checks walk two-step sign-in: enrollment, codes, recovery codes, reuse and an administrator's reset.

## V0.11.439 — Permission matrix for project work.

- The permission matrix covers project work: projects, milestones, recurring tasks, views, labels, workflow states and outbound webhooks, by role and token scope.

## V0.11.438 — API sweep and matrix in CI.

- CI runs the API sweep, both permission matrices and the token scopes against a fresh server, and fails on a 5xx or a mismatch.

## V0.11.437 — API checks run anywhere.

- The API checks run against any server named in the environment, and `npm run api:checks` fails when one fails.

## V0.11.436 — Tests for the API-check fixes.

- The fixes of the API test of 2026-12-15 are held by a server test.

## V0.11.435 — Numbers in the person's locale.

- Every count on screen follows the app's language setting.

## V0.11.434 — Unused playbooks found by exact name.

- CAIRN's upkeep counts a playbook as read only when a run loaded that exact name.

## V0.11.433 — A failed import's clean-up is logged.

- A failed import that cannot remove its half-made workspace says so in the server log, with the workspace id.

## V0.11.432 — A failed PDF open closes its tab.

- A PDF that fails to open closes the blank tab it opened and says why.

## V0.11.431 — Webhook deliveries are capped.

- A webhook's delivery list holds 1 to 200 whatever limit is asked; a test pins it.

## V0.11.430 — Browser saves need a version.

- A task save from the web or desktop app without the task's version is refused with 428; tokens and scripts may still omit it.

## V0.11.429 — Apply again keeps a named state.

- After a conflict, *Apply my change again* keeps the named workflow state the person chose.

## V0.11.428 — Quick task edits send their version.

- Quick changes from the task list and sub-task moves are refused when the task changed since the list was read, instead of overwriting it.

## V0.11.427 — Every title refuses control characters.

- Task, project, milestone, memory card, checklist and saved search titles refuse control and text-direction characters.

## V0.11.426 — Task and comment limits counted in characters.

- Task, checklist, comment, saved search, review note and provider name limits count characters in every script.

## V0.11.425 — Names and titles counted in characters.

- Names and titles are limited to 120 characters in every script, no longer 120 bytes.

## V0.11.424 — Days in the person's time zone.

- Due reminders and My work count a person's day in their time zone; a due time is told in it.

## V0.11.423 — A person's time zone.

- A person has a time zone: taken from the browser at sign-in while none is stored, chosen in Profile.

## V0.11.422 — My work reads a page of tasks.

- My work and the profile read one page of assigned tasks; My work's totals still count them all.

## V0.11.421 — Overdue starts after the due day everywhere.

- A task due on a date is overdue only once that day is over, in every count: the figures, CAIRN, the digest, My work and the list.

## V0.11.420 — Due dates show the day chosen.

- A due date shows the day it names in every time zone, in the list, on the task's page, in the profile and in My work.

## V0.11.419 — A chosen due date is saved as a day.

- A due date picked in the task form or on its page is saved as a day, not as 23:59 UTC of that day.

## V0.11.418 — Task due dates are checked.

- A task's due date is a date or a time; other text is refused with 400, and a value a task already holds stays.

## V0.11.412 — API checks and the invitation note.

- The API test scripts and the report of who can do what are in `e2e/api-checks` and `mindmap/analysis`.

## V0.11.411 — The System area needs an admin scope for tokens.

- A token needs the `admin` or `system` scope to read the System area and CAIRN's administration.

## V0.11.410 — Titles refuse control characters.

- Titles refuse line breaks and other control characters.

## V0.11.409 — Limited tokens cannot list members.

- A token limited to some workspaces cannot list an organization's members.

## V0.11.408 — Forbidden, not bad request, on workspace creation.

- A person who may not create a workspace gets 403, not 400.

## V0.11.407 — Missing ids answer 404.

- A lookup by id that finds nothing is a 404 on every route; 45 routes answered 500.

## V0.11.406 — Dates in one format.

- Every date and time on a page comes from `formatDate` or `formatTime` in `web/format.ts`; no page formats one of its own.

## V0.11.405 — States through Badge.

- State labels are `Badge`s with a tone, and the hand-made pill classes are removed.

## V0.11.404 — One hover and one selected state.

- Rows and cards take `--row-hover` and `--row-selected`; a selected file no longer uses the accent.

## V0.11.403 — Spacing from tokens.

- Spacing comes from `--space-*` tokens, and `styles:check` refuses a new raw gap, margin or padding.

## V0.11.402 — Sentence case everywhere.

- Tabs, buttons, headings and badges are in sentence case; product names keep their capitals.

## V0.11.401 — Buttons say what they do.

- Every button names its verb and object; bare Save, Apply and Confirm are gone.

## V0.11.400 — Tooltips, not titles.

- Controls are explained by `Tooltip` (with a span anchor for one that can be disabled) instead of `title`; icon tabs name themselves in one.

## V0.11.399 — One fix per health problem.

- Each Health finding shows its first fix as the main button and its other actions in an `ActionMenu`.

## V0.11.398 — The onboarding checklist folds.

- The onboarding checklist shows a progress bar past half way and can be dismissed at any time; a dismissed one stays gone.

## V0.11.397 — The overview leads with what needs attention.

- A workspace's Overview lists failed files, items waiting for review and overdue tasks, each with its fix, above the figures.

## V0.11.396 — The dashboard leads with your work.

- The dashboard shows `MyWorkPanel` first, then the organizations ledger, then `FigureTiles` and the overview.

## V0.11.395 — The danger zone as rows.

- `DangerRow` draws each destructive action (title, one line, button); the workspace's danger zone and *Move to a team server* use it.

## V0.11.394 — Optional fields marked.

- `Field` takes `optional`, which adds a muted "(optional)" to its label; the optional fields use it instead of writing it in the label.

## V0.11.393 — Recurring tasks as a sentence.

- The recurring task form writes its schedule as a sentence above five fields, with the rarely used ones in a `Disclosure`.

## V0.11.392 — Linking a repository in two parts.

- The repository link form shows its address and access, with name, branch and file patterns in a `Disclosure`.

## V0.11.391 — A new workspace in steps.

- *New workspace* is a dialog in steps (Template, Name and look, People); `WorkspaceSetupFields` draws one `part` at a time.

## V0.11.390 — Dialogs scroll inside.

- `Dialog` is a column at most 85 % of the window high: the title and footer stay, the body scrolls.

## V0.11.389 — A floating chat that fits.

- The floating chat's height leaves the header clear, and under 640 px it is a bottom sheet.

## V0.11.388 — One chat header.

- The chat header shows the title and one `ActionMenu` (Export, Feedback, Rename, Delete); `useChatExport` and a dialog-only `ChatFeedback` serve the menu.

## V0.11.387 — Long runs fold.

- *What CAIRN did* lists six steps before *Show more*.

## V0.11.386 — Sources as chips.

- `EvidenceUsed` draws an answer's sources as numbered chips, each opening a popover with the passage's file and *Open file*.

## V0.11.385 — Answers at reading width.

- CAIRN's answers keep to 72ch; code blocks and tables scroll inside themselves and images shrink to fit.

## V0.11.384 — Chats by date.

- The chat history groups chats by `dateBucket` (Today, Yesterday, This week, Older) and both it and the CAIRN rail offer *Find a chat* past five chats.

## V0.11.383 — Organization page header.

- An organization's page has a breadcrumb (Organizations › name) and draws Overview, Workspaces and Administration with `Tabs`.

## V0.11.382 — Repository page in two columns.

- A repository's page puts its files and summaries in the main column and its facts, Sync and a settings link in a side column.

## V0.11.381 — Memory card page in two columns.

- The memory card page shows its text in the main column, a `PropertyList`, evidence, review owner, approval and citations beside it, and History and Changes as `Tabs`.

## V0.11.380 — Project page in two columns.

- The project page shows Overview, Brief, Milestones and Updates as `Tabs` (`?tab=`) with a `PropertyList` of its state beside them.

## V0.11.379 — Task actions in one menu.

- `SharedRecordLayout` takes header `actions`; the task page shows its key and title with an `ActionMenu` (Copy link, Delete task).

## V0.11.378 — Task page in two columns.

- The task page puts title, description, discussion and checklist in the main column and a `PropertyList` (state, priority, assignee, due date), labels, relations and references beside it; edits are saved through `SaveBar`.

## V0.11.377 — File page tabs.

- A file's main column is `Tabs` (Preview, Passages, Versions, Discussion) kept in `?tab=`; `IndexedPassages` replaces the native chunks dialog.

## V0.11.376 — File page in two columns.

- `SharedRecordLayout` takes an `aside` and draws `DetailLayout`; the file page puts its properties (`PropertyList`), provenance, lifecycle, review owner, connections and citing tasks and projects beside the preview.

## V0.11.375 — Empty lists say what to do.

- Every filtered list's empty state offers *Clear filters*, and an empty list names its next action.

## V0.11.374 — No more banners.

- `FeedbackNotice` is removed: loading is a skeleton, a failed load an `EmptyState` with *Try again*, a failed refresh a toast.

## V0.11.373 — One log viewer.

- System › Jobs, Logs and Audit use `Toolbar`; Logs put source, category and workspace in `FilterMenu`, and the audit trail gains a search.

## V0.11.372 — System users.

- System › Users uses `Toolbar` with a role filter kept in `?role=`, above its `DataTable`.

## V0.11.371 — People and activity apart.

- People & Activity is two `Tabs` (People, Activity) kept in `?tab=`; members are a `DataTable` with a row menu, and removal is confirmed.

## V0.11.370 — Projects as a table.

- Projects are a `DataTable` (project, state, owner, target date, progress) that sorts by target date.

## V0.11.369 — Decisions and glossary as tables.

- Decisions and glossary terms are `DataTable`s with a search and a state filter; replaced decisions fold under the one that replaced them, and a term's actions are in its row menu.

## V0.11.368 — Memory list.

- Memory uses `Toolbar` (search, then the Cards and Glossary switch) with a needs-review filter in `FilterMenu` and `FilterChips`.

## V0.11.367 — Retrieval in two columns.

- Retrieval uses `DetailLayout`: query and results in the main column, code symbols and saved searches beside them, after the results under 1000 px.

## V0.11.366 — Retrieval filters out of sight.

- Retrieval shows the query, the type chips, *Filters* (`FilterMenu` with ten fields), Search and Clear, with `FilterChips`; the result limit is under the results.

## V0.11.365 — Evidence cards and order.

- Evidence grid cards share one height, and the files can be ordered by date, name or size, sorted by the server (`sort` and `descending` on the artifact query).

## V0.11.364 — Evidence toolbar.

- Evidence and Documents use `Toolbar` (search, then New folder at the end) with file types and label in `FilterMenu` and `FilterChips`.

## V0.11.363 — One selection bar.

- `SelectionBar` shows the selected count, the actions and Clear for tasks and evidence, in place of the tasks toolbar while tasks are selected.

## V0.11.362 — A board that fits.

- The task board lays its columns side by side at 280 px and scrolls sideways inside its panel.

## V0.11.361 — Compact task rows.

- Task rows change state, assignee and priority through `ValueMenu` (from `PropertyList`) instead of three dropdowns.

## V0.11.360 — Tasks toolbar.

- Tasks use `Toolbar` (search, status, assignee), `FilterMenu` (priority, label, order) with `FilterChips`, and a `SegmentedControl` for List and Board.

## V0.11.359 — Limits as sentences.

- `limitRule` writes each CAIRN limit's rule under its field (budgets, change limits, retention, routines), or what holds while it is empty.

## V0.11.358 — CAIRN models as a table.

- The models of CAIRN administration are a `DataTable` of six columns with a row menu; editing is a dialog.

## V0.11.357 — Mail settings in two parts.

- Mail settings show host, port and sender, with security and sign-in in a `Disclosure` and the test mail beside Save.

## V0.11.356 — Sign-in settings in two parts.

- The sign-in provider form shows the provider's own fields and switches; domains, session limit, groups and the mapping preview are in a `Disclosure`.

## V0.11.355 — CAIRN administration in task order.

- `allowedSections` orders the CAIRN administration: Setup first while a brief is required, Routines apart from Memory, and Activity joining Usage and History, whose addresses lead to it.

## V0.11.354 — Find a setting.

- System › Settings filters its settings and panels by the words typed in *Find a setting*; the environment's read-only values are in a `Disclosure`.

## V0.11.353 — Profile in groups.

- The profile's sections are grouped (Account, Notifications, Security, CAIRN, API tokens) with one subject per screen; sessions and tokens are `DataTable`s with row menus.

## V0.11.352 — Organization members as a table.

- Organization administration › Members is a `DataTable` with a menu per row; adding and inviting are dialogs.

## V0.11.351 — The template's own screen.

- Settings › General › Template shows the template picker on its own; Look holds name, description, icon and colour only.

## V0.11.350 — Workspace settings in groups.

- Workspace settings are grouped (General, AI, Connections, Data, Danger zone) with one panel per section and keys like `connections.webhooks`; search requests moved to Retrieval.

## V0.11.349 — Grouped settings sections.

- `SectionedSettings` takes a `group` per section, drawn as headings in the side list, with keys `group.subject`; an old key naming a group opens its first section.

## V0.11.348 — A header for narrow windows.

- Under 640 px the header folds Create and the theme into one menu and stays on one line down to 400 px; notifications keep their bell.

## V0.11.347 — Where an AI value comes from.

- `InheritedFrom` names the organization a workspace's models come from, with a link to its AI section, in place of a badge on each model.

## V0.11.346 — Settings say their scope.

- `SettingsScopes` in the header of the five settings areas names the scope and links the others the person can open; `SharedWebApp` provides the links and keeps the last workspace and organization administered.

## V0.11.345 — Recent places in the palette.

- Every workspace page joins the palette's recent places (`PageAnnouncer`), and the palette leaves the current page out of them, so Ctrl K then Enter reopens the previous page.

## V0.11.344 — A rail for many workspaces.

- The rail groups workspaces by organization, each folding on its own, and offers *Filter workspaces* past eight.

## V0.11.343 — Breadcrumbs.

- `PageHeader` takes a `breadcrumb`; every page drawn by `SharedRecordLayout` (file, task, project, memory card, repository) shows Organization › Workspace › Section › the page instead of a Back button.

## V0.11.342 — Templates and the groups.

- A template orders and names the sections inside their groups, and a group whose sections it keeps under *More* goes behind *More*.

## V0.11.341 — A group's sections.

- The open group's sections are a second, smaller `Tabs` row under the workspace row, with the review count on Knowledge and on Review.

## V0.11.340 — Workspace sections in groups.

- The workspace row shows the groups of `WORKSPACE_GROUPS` (Overview, Files, Knowledge, Work, Insights) with People and Settings pinned; a group opens on its first section and the review count shows on Knowledge. Addresses are unchanged.

## V0.11.339 — The style check guards the fit.

- `styles:check` refuses a new width over 480 px and a `nowrap` without an ellipsis or a scroll.

## V0.11.338 — Units inside fields.

- `Input` takes a `prefix` or a `suffix` (the unit) inside its border, read with the field; number fields are at most 200 px, and `Field` can be `short` or `medium`.

## V0.11.337 — Save bar.

- `SaveBar` holds *n unsaved changes*, *Discard* and *Save changes* at the foot of a long form while it has changes and guards leaving the page; System › Settings uses it.

## V0.11.336 — Tabs block.

- `Tabs` draws a tab row with the sliding line, *More* for what does not fit and pinned icon tabs; the workspace row uses it, and `useAddressTab` keeps a page's open tab in `?tab=`.

## V0.11.335 — Disclosure block.

- `Disclosure` closes rarely used parts of a form by default and remembers, per person, that one was opened.

## V0.11.334 — Properties block.

- `PropertyList` shows a side column's label and value rows; a value with options opens a menu that changes it.

## V0.11.333 — Detail page block.

- `DetailLayout` draws a detail page as its header, a main column and a 320 px properties column, stacked with the properties first under 1000 px.

## V0.11.332 — Filters block.

- `FilterMenu` holds a list's less used filters behind *Filters* with a count; `FilterChips` shows the ones that are on as removable chips with *Clear all*.

## V0.11.331 — Toolbar block.

- `Toolbar` orders the controls above a list (search, filters, then the view switch and actions at the end) and wraps instead of overflowing.

## V0.11.330 — Room for the CAIRN button.

- Every page, detail pages included, keeps room at its foot for the floating CAIRN button.

## V0.11.329 — Long names fit.

- `Truncate` cuts a long name to one line with the full text in a tooltip (Evidence names and paths); elsewhere a long word breaks instead of widening its box.

## V0.11.328 — Three page widths.

- Paragraphs and Markdown stop at the reading width (`--page-reading`, 760 px), settings sections and panels at the form width (`--page-form`, 960 px); lists, tables, boards and the map use the whole page.

## V0.11.326 — One text field.

- Text fields, including the note editor, its link box and the console's command line, take their size, border and corner from the shared control tokens.

## V0.11.325 — One upload box.

- Files are chosen in one shared box (`FilePicker`) on Evidence, folder import, workspace import and task CSV import; a click, the keyboard and a dropped file all work.

## V0.11.324 — One dropdown.

- Every dropdown, including the Evidence file types filter and the chat's model picker, takes its size, border and list rows from the shared control tokens.

## V0.11.323 — A newly added model can be picked.

- A workspace with no saved model choice offers every usable text model of its linked model's connection, not only the linked one. Saved organization and workspace lists still decide where they exist.

## V0.11.322 — Context and usage of a chat.

- Under the message box: how full the chat's context is and the tokens it used. *Tokens per chat* (CAIRN admin and workspace settings, off by default) stops a chat past it; a workspace can only lower the organization's. `GET /v1/agent/conversations/{id}/usage`.

## V0.11.318 — Export and feedback at the top of the chat.

- *Feedback* opens a dialog and *Export* saves the whole chat as Markdown, both at the top right (in the floating chat, in its bar). Each answer keeps only its copy button. The workspace picker is larger and sits above the message box (V0.11.320). The panel scrolls to the edge of its section with the box held at its foot (V0.11.321).

## V0.11.317 — Feedback on CAIRN once per chat.

- *How is CAIRN doing?* above the message box replaces *Wrong answer* under each reply; the line is added to the person's CAIRN memory. A correction said in the chat is still recorded.

## V0.11.315 — CAIRN says which setting would help.

- Under an answer from passages that cites none of them, where CAIRN could not use tools, a line names the setting that would allow it: the model's Tools, the CAIRN mode, or the person's own preference.

## V0.11.314 — A workspace with no AI model is read-only in CAIRN.

- Its chats stay readable and nothing can be asked; the picker and the sidebar mark it. A new chat starts in a workspace where a model answers. The client holds this: the server still answers such a message by its rules.

## V0.11.312 — CAIRN's button stays while its chat is open.

- The chat opens above the button with the motion of a dropdown; the button, a click outside, Escape or *Minimize* closes it.

## V0.11.310 — The knowledge map relates files by what they say.

- Without AI, files are linked when they quote the same number or e-mail address (in at most six files; dates and amounts do not count), share at least three uncommon words, carry one name apart from version, date or copy marks, or sit in one folder of at most eight files. Each link says why.
- V0.11.311: the map draws linked files in named groups, explains a clicked line, finds a file by name, shows one file’s neighbours alone and lists unconnected files to the side.

## V0.4.104 — Documentation checked

- The documentation check now fails on a dead link in any guide, a wrong version in the README, a command example that does not exist, Compose v1 syntax, a second quick start URL, and a Node or Rust prerequisite that disagrees with the project files.
- A read-through from the README to the user and administrator paths found one contradiction (saved searches in archives) and fixed it. Following the workflows in a running product was not done and remains open.
