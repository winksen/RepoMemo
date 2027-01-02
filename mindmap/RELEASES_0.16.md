# RepoMemo releases: 0.16 (speed and scale)

> **Current:** no 0.16 row is built yet · **Standing:** waits for the pilots ([V0.15.86](RELEASES_0.15.md))

> **Theme:** Every common action answers at once on a large workspace and an ordinary computer, more servers carry more people, and CI keeps it so · **Related:** [Roadmap](ROADMAP.md#the-lines-from-012-to-10) · [Plan to 1.0](plans/2026-12-23-road-to-1.0.md) · [Commit standard](../COMMIT_AND_RELEASE_BLUEPRINT.md)

**Why:** The performance page has empty result columns, lists are drawn whole with no windowing, no component is memoized, several storage reads run one query per row, and no timing is checked in CI.

**Status:** proposed on 2026-12-23 as 0.15, moved after the installs on 2026-12-31. One commit per row, named `v0.16.N Title`. Read the code before building a row: if its *done when* already holds, mark it dropped and say so. Split a row that is too large and renumber only unshipped rows. Each built row sets the product version to its own number and updates the changelog, this index, the roadmap and the guides in the same commit.

**Tracks:** EP. Measure first (V0.16.1 to V0.16.10) · EQ. The database (V0.16.11 to V0.16.37) · ER. The server (V0.16.38 to V0.16.57) · ES. Indexing throughput (V0.16.58 to V0.16.68) · ET. The first load of the web app (V0.16.69 to V0.16.77) · EU. Pages that stay quick (V0.16.78 to V0.16.107) · EV. CAIRN's time (V0.16.108 to V0.16.115) · EW. The desktop app (V0.16.116 to V0.16.121) · EX. Keeping it quick (V0.16.122 to V0.16.125) · EY. Several servers (V0.16.126 to V0.16.142) · EZ. Budgets by area (V0.16.143 to V0.16.164) · FA. Query plans at full size (V0.16.165 to V0.16.176) · FB. Under load (V0.16.177 to V0.16.184) · FC. Fewer redraws (V0.16.185 to V0.16.194) · FD. Kept small (V0.16.195 to V0.16.199) · FE. Closing (V0.16.200 to V0.16.201).

**Entry:** The 0.14 line has closed; its benchmark workspace is the data every figure here is measured on.

**Exit:** Every target in the performance page has a recorded figure on named hardware, CI refuses a regression beyond its margin, and each target is met or its miss is explained.

**Scope control:** Measure first; a row without a measured gain is dropped. One server stays the default; several need PostgreSQL.

**Type:** ✨ Feature · 🔧 Enhancement · 🐞 Fix · 🔒 Security · 📘 Update (docs, process, evidence, release).
**Status:** ✅ shipped (with date) · 🧪 built, not validated · 🔄 in progress · 🔜 planned.

## Every release

| Release | Status | Track | Type | Area | What changes | Done when |
|---|---|---|---|---|---|---|
| **V0.16.0** | 🔜 | EP. Measure first | 📘 | The line opens | Read this index against the code, drop rows that already hold, take the decisions below and record what the 0.15 line left | Every row still describes a gap in the code, and each decision has its date |
| **V0.16.1** | 🔜 | EP. Measure first | 📘 | A workspace to measure on | Make one command that fills a server with 100,000 files, 1,000,000 passages, 10,000 tasks and 50 people | The same seed gives the same data |
| **V0.16.2** | 🔜 | EP. Measure first | 📘 | Figures for search, map and health | Run and record the runs of the performance page on a release build | No *to record* cell is left for them |
| **V0.16.3** | 🔜 | EP. Measure first | 📘 | Figures for repositories and issues | Record the 100,000-file and 10,000-issue runs | The first sync, no change and one change are written down |
| **V0.16.4** | 🔜 | EP. Measure first | 📘 | Figures for many people | Record the load test at 50 and 200 people on both databases | The capacity table of the deployment guide has numbers |
| **V0.16.5** | 🔜 | EP. Measure first | ✨ | Timing of every route | Measure p50 and p95 for each route on the seeded workspace in one run | A table ranks routes by time and by size of answer |
| **V0.16.6** | 🔜 | EP. Measure first | ✨ | Timing in CI | Run the short set on every change and compare with `main` | A route made twice as slow is reported on the change |
| **V0.16.7** | 🔜 | EP. Measure first | ✨ | Queries per request counted | Count database statements per route in tests | A route that runs one query per row fails its budget |
| **V0.16.8** | 🔜 | EP. Measure first | ✨ | Page timing in the browser journeys | Record first paint, time to interactive and longest task per journey | The journey report names the slowest page |
| **V0.16.9** | 🔜 | EP. Measure first | ✨ | Memory over a day | Run a mixed load for hours and record memory and open files | The curve is flat after warm-up |
| **V0.16.10** | 🔜 | EP. Measure first | ✨ | Start time measured | Record time from start to ready for the server and the desktop app | Both figures are in the performance page |
| **V0.16.11** | 🔜 | EQ. The database | 🔧 | One query for token workspaces | Today access.rs reads workspaces once per token; read or write them together | The statement count of the route stays the same at ten times the rows |
| **V0.16.12** | 🔜 | EQ. The database | 🔧 | One query for token inventory | Today the system token list reads workspaces per token; read or write them together | The statement count of the route stays the same at ten times the rows |
| **V0.16.13** | 🔜 | EQ. The database | 🔧 | One query for project update links | Today project_updates.rs reads links per update; read or write them together | The statement count of the route stays the same at ten times the rows |
| **V0.16.14** | 🔜 | EQ. The database | 🔧 | One query for model uses | Today cairn_catalog.rs counts uses per model; read or write them together | The statement count of the route stays the same at ten times the rows |
| **V0.16.15** | 🔜 | EQ. The database | 🔧 | One query for routines in CAIRN memory | Today cairn_memory.rs reads routines per workspace; read or write them together | The statement count of the route stays the same at ten times the rows |
| **V0.16.16** | 🔜 | EQ. The database | 🔧 | One query for reviews in CAIRN memory | Today cairn_memory.rs reads cards to review per workspace; read or write them together | The statement count of the route stays the same at ten times the rows |
| **V0.16.17** | 🔜 | EQ. The database | 🔧 | One query for shared chat copies | Today agent_shares.rs copies one turn at a time; read or write them together | The statement count of the route stays the same at ten times the rows |
| **V0.16.18** | 🔜 | EQ. The database | 🔧 | One query for imported groups | Today identity.rs reads each membership in turn; read or write them together | The statement count of the route stays the same at ten times the rows |
| **V0.16.19** | 🔜 | EQ. The database | 🔧 | One query for card citations | Today memory.rs checks and writes one citation at a time; read or write them together | The statement count of the route stays the same at ten times the rows |
| **V0.16.20** | 🔜 | EQ. The database | 🔧 | One query for webhook endpoints | Today outbound.rs reads deliveries per endpoint; read or write them together | The statement count of the route stays the same at ten times the rows |
| **V0.16.21** | 🔜 | EQ. The database | 🔧 | One query for citing projects | Today project_references.rs reads one project at a time; read or write them together | The statement count of the route stays the same at ten times the rows |
| **V0.16.22** | 🔜 | EQ. The database | 🔧 | One query for archive tasks | Today archive_work.rs reads details per task; read or write them together | The statement count of the route stays the same at ten times the rows |
| **V0.16.23** | 🔜 | EQ. The database | 🔧 | One query for archive projects | Today archive_work.rs reads milestones and references per project; read or write them together | The statement count of the route stays the same at ten times the rows |
| **V0.16.24** | 🔜 | EQ. The database | 🔧 | One query for archive files | Today archive.rs reads comments and history per file; read or write them together | The statement count of the route stays the same at ten times the rows |
| **V0.16.25** | 🔜 | EQ. The database | 🔧 | Indexes for every list | Check the plan of each list and filter on the seeded data and add the missing indexes | No listed query scans a whole table |
| **V0.16.26** | 🔜 | EQ. The database | 🔧 | Unused indexes dropped | Find indexes no query uses with the plans of all routes | Writes get cheaper and no plan changes |
| **V0.16.27** | 🔜 | EQ. The database | 🔧 | Prepared statements kept | Raise and measure the statement cache on both databases | Repeated reads skip parsing |
| **V0.16.28** | 🔜 | EQ. The database | 🔧 | Counts without counting | Keep workspace figures as counters updated with the data | The dashboard reads no table whole |
| **V0.16.29** | 🔜 | EQ. The database | 🔧 | Pages by position, not offset | Continue long lists from the last key | Page 500 costs the same as page 1 |
| **V0.16.30** | 🔜 | EQ. The database | 🔧 | Smaller rows in lists | Leave long text out of list queries | A list of cards carries no body |
| **V0.16.31** | 🔜 | EQ. The database | 🔧 | Search joins trimmed | Read titles, states and authors only for the results kept | Search p95 falls on the seeded workspace |
| **V0.16.32** | 🔜 | EQ. The database | 🔧 | Search tables merged in quiet time | Merge the full-text segments in maintenance, in small steps | Search time does not grow with edits |
| **V0.16.33** | 🔜 | EQ. The database | 🔧 | Writes gathered | Group activity, usage and notification writes of one action into one transaction | An upload commits once, not five times |
| **V0.16.34** | 🔜 | EQ. The database | 🔧 | Checkpoints without a pause | Run SQLite checkpoints in the background at a measured size | No request waits for one |
| **V0.16.35** | 🔜 | EQ. The database | 🔧 | Read pool sized by the machine | Choose the read connections from the processors and measure | Fifty readers do not queue behind one |
| **V0.16.36** | 🔜 | EQ. The database | 🔧 | Long reads do not hold the log | Read exports and archives in short snapshots | The write-ahead log stays small during an export |
| **V0.16.37** | 🔜 | EQ. The database | 🔧 | Old rows moved out of the way | Archive finished jobs, deliveries and traces by age in batches | Tables that grow daily stay at a steady size |
| **V0.16.38** | 🔜 | ER. The server | 🔧 | Answers compressed once | Keep compressed forms of large repeated answers | The second reader of a map costs no processor |
| **V0.16.39** | 🔜 | ER. The server | 🔧 | Permissions looked up once per request | Keep the membership check of a request for its other calls | A page's requests make one access query each |
| **V0.16.40** | 🔜 | ER. The server | 🔧 | Access cached for seconds | Cache a person's access with invalidation on every change | Removing a member takes effect at once in a test |
| **V0.16.41** | 🔜 | ER. The server | 🔧 | Workspace page in one request | Give the first view of a workspace in one answer | Opening a workspace makes a third of today's requests |
| **V0.16.42** | 🔜 | ER. The server | 🔧 | Dashboard in one read | Gather totals, recent work and charts in one query set | The dashboard meets 200 ms on the seeded server |
| **V0.16.43** | 🔜 | ER. The server | 🔧 | Map drawn from stored edges | Read the map from the stored edges and recompute only changed files | The map opens under a second at 100,000 files |
| **V0.16.44** | 🔜 | ER. The server | 🔧 | Health checks by change | Run each check on changed files and keep the rest | A one-file change recomputes one file |
| **V0.16.45** | 🔜 | ER. The server | 🔧 | Large downloads streamed | Stream files and exports from disk without reading them whole | Ten 1 GB downloads leave memory flat |
| **V0.16.46** | 🔜 | ER. The server | 🔧 | Uploads hashed while written | Hash, store and scan an upload in one pass | A 1 GB upload is written once |
| **V0.16.47** | 🔜 | ER. The server | 🔧 | Previews made ahead | Make the first preview of a new document in the background | Opening a fresh file shows its preview |
| **V0.16.48** | 🔜 | ER. The server | 🔧 | Preview images sized for the page | Serve images at the size shown, in a modern format | A page of ten photos loads under 1 MB |
| **V0.16.49** | 🔜 | ER. The server | 🔧 | Fewer wake-ups of event streams | Send one event for a burst of changes | A sync of 1,000 files sends tens of events, not thousands |
| **V0.16.50** | 🔜 | ER. The server | 🔧 | Event streams share their work | Compute an event once for all its listeners | A hundred open tabs cost one query |
| **V0.16.51** | 🔜 | ER. The server | 🔧 | Blocking work off the request threads | Find file, hash and parse work on async threads and move it | The longest poll in the load test is under 10 ms |
| **V0.16.52** | 🔜 | ER. The server | 🔧 | Memory of a request bounded | Limit what one request may build in memory and stream beyond it | The largest answer in the tests stays under the limit |
| **V0.16.53** | 🔜 | ER. The server | 🔧 | Smaller server binary | Strip, link and tune the release build and measure | The archive is smaller and start is not slower |
| **V0.16.54** | 🔜 | ER. The server | 🔧 | Faster allocator measured | Compare allocators under the load test and keep the better | The choice and its figures are written down |
| **V0.16.55** | 🔜 | ER. The server | 🔧 | Shared strings in large lists | Avoid copying repeated names in lists of 100,000 | Peak memory of the map and health falls by half |
| **V0.16.56** | 🔜 | ER. The server | 🔧 | Start without waiting | Open for requests while caches fill | Ready in under two seconds on the seeded server |
| **V0.16.57** | 🔜 | ER. The server | 🔧 | Limits that adapt | Take fewer heavy requests when the queue grows and say to retry | Overload keeps light pages quick |
| **V0.16.58** | 🔜 | ES. Indexing throughput | 🔧 | Files read in parallel | Read and cut files on as many cores as allowed | A repository indexes twice as fast on four cores |
| **V0.16.59** | 🔜 | ES. Indexing throughput | 🔧 | Reader processes kept warm | Reuse document reader processes with a memory check between files | A hundred small documents start one process each no more |
| **V0.16.60** | 🔜 | ES. Indexing throughput | 🔧 | Passages written in batches | Insert passages and search rows in larger groups | Write time per file falls on both databases |
| **V0.16.61** | 🔜 | ES. Indexing throughput | 🔧 | Unchanged files skipped by hash | Skip reading a file whose content was indexed before in the workspace | Uploading a copy costs no reading |
| **V0.16.62** | 🔜 | ES. Indexing throughput | 🔧 | Git read in one pass | Read tree, blobs and last changes with one long-lived git process | The first sync of 100,000 files halves |
| **V0.16.63** | 🔜 | ES. Indexing throughput | 🔧 | Last changes remembered | Keep the last change per file between syncs | A one-commit push reads one commit |
| **V0.16.64** | 🔜 | ES. Indexing throughput | 🔧 | Parsers reused | Keep tree-sitter parsers and queries per thread | Parsing a file no longer builds its query |
| **V0.16.65** | 🔜 | ES. Indexing throughput | 🔧 | Embedding while indexing | Queue passages for embedding as files finish | Meaning search is ready soon after words |
| **V0.16.66** | 🔜 | ES. Indexing throughput | 🔧 | Back-pressure between steps | Slow reading when writing or embedding falls behind | Memory stays flat during a million-passage import |
| **V0.16.67** | 🔜 | ES. Indexing throughput | 🔧 | Indexing gives way to people | Lower indexing when requests wait | Search p95 during an import stays within its target |
| **V0.16.68** | 🔜 | ES. Indexing throughput | ✨ | Indexing pace and time left | Show files per minute and an estimate | The estimate is right within a third |
| **V0.16.69** | 🔜 | ET. The first load of the web app | 🔧 | First load halved | Move editor, charts and Markdown out of the first files | The budget in `bundle-budget.json` is lowered to the new size |
| **V0.16.70** | 🔜 | ET. The first load of the web app | 🔧 | Icons one by one | Import only the icons used and measure the difference | No icon set is in the bundle whole |
| **V0.16.71** | 🔜 | ET. The first load of the web app | 🔧 | Styles by page | Load the styles of System, map and CAIRN with their pages | The first stylesheet holds only what sign-in and the shell use |
| **V0.16.72** | 🔜 | ET. The first load of the web app | 🔧 | Fonts without a jump | Preload one font file, subset the rest and match fallback sizes | Text does not move when fonts arrive |
| **V0.16.73** | 🔜 | ET. The first load of the web app | 🔧 | Loader without a wait | Show the shell with its last known list while the session renews | Opening the app never shows an empty page for a second |
| **V0.16.74** | 🔜 | ET. The first load of the web app | 🔧 | Session renewed once | Renew the session in one request shared by the first page's reads | No read is sent twice at start |
| **V0.16.75** | 🔜 | ET. The first load of the web app | 🔧 | Modules preloaded for the page asked | Tell the browser the files of the asked page in the HTML | A deep link makes no chain of requests |
| **V0.16.76** | 🔜 | ET. The first load of the web app | 🔧 | Unused code removed | List exports nobody imports and remove them, with a check | The check runs in CI |
| **V0.16.77** | 🔜 | ET. The first load of the web app | ✨ | Works from the browser's cache | Keep the app's own files in a service worker with a safe update | A second visit starts without the network, and an update is taken at the next start |
| **V0.16.78** | 🔜 | EU. Pages that stay quick | ✨ | Windowed lists: the building block | Draw only the rows in view, with find, keyboard and screen readers working | A list of 50,000 rows scrolls without a dropped frame |
| **V0.16.79** | 🔜 | EU. Pages that stay quick | 🔧 | Windowed: the evidence list | Use the windowed list in `EvidenceSection` and keep selection, links and focus | Ten thousand entries open at the speed of fifty |
| **V0.16.80** | 🔜 | EU. Pages that stay quick | 🔧 | Windowed: search results | Use the windowed list in `RetrievalSection` and keep selection, links and focus | Ten thousand entries open at the speed of fifty |
| **V0.16.81** | 🔜 | EU. Pages that stay quick | 🔧 | Windowed: the task list | Use the windowed list in `TasksSection` and keep selection, links and focus | Ten thousand entries open at the speed of fifty |
| **V0.16.82** | 🔜 | EU. Pages that stay quick | 🔧 | Windowed: the task board | Use the windowed list in `TaskBoard` and keep selection, links and focus | Ten thousand entries open at the speed of fifty |
| **V0.16.83** | 🔜 | EU. Pages that stay quick | 🔧 | Windowed: memory cards | Use the windowed list in `MemorySection` and keep selection, links and focus | Ten thousand entries open at the speed of fifty |
| **V0.16.84** | 🔜 | EU. Pages that stay quick | 🔧 | Windowed: the activity feed | Use the windowed list in `AccountEvents` and keep selection, links and focus | Ten thousand entries open at the speed of fifty |
| **V0.16.85** | 🔜 | EU. Pages that stay quick | 🔧 | Windowed: notifications | Use the windowed list in `Notifications` and keep selection, links and focus | Ten thousand entries open at the speed of fifty |
| **V0.16.86** | 🔜 | EU. Pages that stay quick | 🔧 | Windowed: a CAIRN chat | Use the windowed list in `AssistantPanel` and keep selection, links and focus | Ten thousand entries open at the speed of fifty |
| **V0.16.87** | 🔜 | EU. Pages that stay quick | 🔧 | Windowed: the chat list | Use the windowed list in `CairnPage` and keep selection, links and focus | Ten thousand entries open at the speed of fifty |
| **V0.16.88** | 🔜 | EU. Pages that stay quick | 🔧 | Windowed: system logs | Use the windowed list in `Logs` and keep selection, links and focus | Ten thousand entries open at the speed of fifty |
| **V0.16.89** | 🔜 | EU. Pages that stay quick | 🔧 | Windowed: the audit trail | Use the windowed list in `Audit` and keep selection, links and focus | Ten thousand entries open at the speed of fifty |
| **V0.16.90** | 🔜 | EU. Pages that stay quick | 🔧 | Windowed: users in System | Use the windowed list in `Users` and keep selection, links and focus | Ten thousand entries open at the speed of fifty |
| **V0.16.91** | 🔜 | EU. Pages that stay quick | 🔧 | Windowed: repository files | Use the windowed list in `FileBrowser` and keep selection, links and focus | Ten thousand entries open at the speed of fifty |
| **V0.16.92** | 🔜 | EU. Pages that stay quick | 🔧 | Windowed: the glossary | Use the windowed list in `GlossaryView` and keep selection, links and focus | Ten thousand entries open at the speed of fifty |
| **V0.16.93** | 🔜 | EU. Pages that stay quick | 🔧 | Windowed: the review queue | Use the windowed list in `ReviewQueuePanel` and keep selection, links and focus | Ten thousand entries open at the speed of fifty |
| **V0.16.94** | 🔜 | EU. Pages that stay quick | 🔧 | Windowed: people pickers | Use the windowed list in `combobox` and keep selection, links and focus | Ten thousand entries open at the speed of fifty |
| **V0.16.95** | 🔜 | EU. Pages that stay quick | 🔧 | Typing never redraws the page | Keep the text of inputs local and memoize the rows beside them | Typing in a chat or filter draws only the input |
| **V0.16.96** | 🔜 | EU. Pages that stay quick | 🔧 | Events change one row | Update the changed entry in the cache instead of reading the list again | A finished job redraws one row |
| **V0.16.97** | 🔜 | EU. Pages that stay quick | 🔧 | Query keys and times reviewed | Give each kind of data a time it stays fresh | Moving between two tabs makes no request within it |
| **V0.16.98** | 🔜 | EU. Pages that stay quick | 🔧 | Requests stopped when leaving | Cancel a page's requests when it is left | A quick click through five pages leaves one page loading |
| **V0.16.99** | 🔜 | EU. Pages that stay quick | 🔧 | Large files shown in parts | Draw the text of a file by the part in view | A 5 MB log opens at once |
| **V0.16.100** | 🔜 | EU. Pages that stay quick | 🔧 | Markdown drawn off the main thread | Prepare long Markdown in a worker | A long answer never blocks typing |
| **V0.16.101** | 🔜 | EU. Pages that stay quick | 🔧 | Map of thousands of files | Draw the map on a canvas with labels by zoom and layout in a worker | Five thousand files pan smoothly |
| **V0.16.102** | 🔜 | EU. Pages that stay quick | 🔧 | Charts without a library's weight | Keep charts to the shared drawing code and memoize them | The dashboard draws its charts in one frame |
| **V0.16.103** | 🔜 | EU. Pages that stay quick | 🔧 | Images outside the view wait | Load avatars, thumbnails and previews when near the view | A long list asks for ten pictures, not a thousand |
| **V0.16.104** | 🔜 | EU. Pages that stay quick | 🔧 | Dialogs load on intent | Fetch a dialog's code when its button is pointed at | The first opening shows no loader |
| **V0.16.105** | 🔜 | EU. Pages that stay quick | 🔧 | Memory of a long session | Drop pages, streams and object addresses left behind | A day of use stays within a recorded size |
| **V0.16.106** | 🔜 | EU. Pages that stay quick | 🔧 | Slow connections | Show what is there, retry quietly and avoid repeats on a slow link | The journeys pass at 3G speed |
| **V0.16.107** | 🔜 | EU. Pages that stay quick | 🔧 | Slow computers | Record the journeys with the processor slowed four times and fix the worst | No action takes over a second there |
| **V0.16.108** | 🔜 | EV. CAIRN's time | 🔧 | First words sooner | Start the model while the last source is still being read where that is safe | Time to the first word falls by a recorded amount |
| **V0.16.109** | 🔜 | EV. CAIRN's time | 🔧 | Tools run together | Run independent read tools at once | A run with four reads takes the time of the longest |
| **V0.16.110** | 🔜 | EV. CAIRN's time | 🔧 | Prompt parts reused | Order the prompt so providers can reuse its start | Reused tokens show in the chat's usage |
| **V0.16.111** | 🔜 | EV. CAIRN's time | 🔧 | Shorter evidence, same answer | Leave out repeated passages and headers before sending | The evaluation holds with a fifth fewer tokens |
| **V0.16.112** | 🔜 | EV. CAIRN's time | 🔧 | Repeated questions answered from the last run | Reuse an answer when question, evidence and access are the same, saying so | A changed file makes a new answer |
| **V0.16.113** | 🔜 | EV. CAIRN's time | 🔧 | Local models kept ready | Ask a local server to keep the model loaded while a chat is open | The second question does not wait for loading |
| **V0.16.114** | 🔜 | EV. CAIRN's time | 🔧 | Long chats stay light | Read a chat's older turns on demand | A chat of 500 turns opens like one of five |
| **V0.16.115** | 🔜 | EV. CAIRN's time | 🔧 | Streaming without redrawing | Append streamed words without parsing the whole answer each time | A long answer streams smoothly |
| **V0.16.116** | 🔜 | EW. The desktop app | 🔧 | App window in under a second | Show the window before the server answers | The recorded time is under one second on the reference machine |
| **V0.16.117** | 🔜 | EW. The desktop app | 🔧 | Personal server starts in two seconds | Start only what a first page needs and the rest after | Measured on an ordinary laptop with a hard disk |
| **V0.16.118** | 🔜 | EW. The desktop app | 🔧 | Quiet in the tray | Stop polling and event streams while hidden | No processor use is measurable at rest |
| **V0.16.119** | 🔜 | EW. The desktop app | 🔧 | Personal memory budget | Choose cache and vector sizes for a personal computer | The app and its server stay under a recorded size |
| **V0.16.120** | 🔜 | EW. The desktop app | 🔧 | On battery, wait | Hold back indexing and embedding on battery unless asked | The status says why it waits |
| **V0.16.121** | 🔜 | EW. The desktop app | 🔧 | Smaller installers | Leave out what the platform has and compress better | Each installer's size is in the budget file |
| **V0.16.122** | 🔜 | EX. Keeping it quick | ✨ | Budgets in one file | Keep route, page, bundle, installer and memory budgets together | One command checks them all |
| **V0.16.123** | 🔜 | EX. Keeping it quick | 📘 | Performance page rewritten | Replace targets without figures with the recorded ones and how to repeat them | A reader repeats a figure within its margin |
| **V0.16.124** | 🔜 | EX. Keeping it quick | 📘 | Sizing guide | Say what machine 10, 50, 200 and 1,000 people need, from the figures | Each line names its measurement |
| **V0.16.125** | 🔜 | EX. Keeping it quick | 🔧 | Slowness told to administrators | Notice when p95 passes its target for an hour | System says which route and since when |
| **V0.16.126** | 🔜 | EY. Several servers | ✨ | Roles for a process | Start a server as web, worker or both | Indexing runs on one machine and requests on another |
| **V0.16.127** | 🔜 | EY. Several servers | ✨ | Work claimed by one worker | Claim jobs with a lease in PostgreSQL | Two workers never run the same job, and a dead worker's job returns |
| **V0.16.128** | 🔜 | EY. Several servers | ✨ | Events between servers | Share live events through PostgreSQL notifications | A change on one server reaches a tab on the other within a second |
| **V0.16.129** | 🔜 | EY. Several servers | ✨ | Limits shared between servers | Count sign-in, request and AI limits in the database | Two servers together allow what one allowed |
| **V0.16.130** | 🔜 | EY. Several servers | ✨ | Caches cleared everywhere | Tell every server when access, settings or a map changes | A removed member is out on all servers at once |
| **V0.16.131** | 🔜 | EY. Several servers | ✨ | Sessions on any server | Check that sign-in, refresh and streams need no particular server | The journeys pass behind a proxy that alternates servers |
| **V0.16.132** | 🔜 | EY. Several servers | ✨ | One scheduler among many | Elect the process that starts scheduled work | Stopping it hands over within a minute |
| **V0.16.133** | 🔜 | EY. Several servers | ✨ | Vectors shared by workers | Load vector files from the shared store instead of building them on each server | A second server is ready without embedding again |
| **V0.16.134** | 🔜 | EY. Several servers | ✨ | Clones of repositories shared | Keep remote clones where any worker can use them, one at a time | A sync continues on another worker |
| **V0.16.135** | 🔜 | EY. Several servers | ✨ | Previews shared | Keep converted previews in the file store | A preview made by one server is used by the other |
| **V0.16.136** | 🔜 | EY. Several servers | ✨ | Upgrade one server at a time | Keep one version's servers able to run beside the next during an upgrade | People work through an upgrade of two servers |
| **V0.16.137** | 🔜 | EY. Several servers | ✨ | Servers listed in System | Show each process with its version, role, load and last sign of life | A stopped worker is noticed |
| **V0.16.138** | 🔜 | EY. Several servers | ✨ | Read replicas | Send heavy reads to a replica when one is set, with a bound on its lag | Search runs on the replica and a save is read back at once |
| **V0.16.139** | 🔜 | EY. Several servers | ✨ | Kubernetes files | Ship a tested chart with web, worker, PostgreSQL address and object store | The documented command gives a running system on a test cluster |
| **V0.16.140** | 🔜 | EY. Several servers | ✨ | Load balancer guide | Document health, streams, uploads and timeouts for common proxies | The two-server example of the guide passes the journeys |
| **V0.16.141** | 🔜 | EY. Several servers | 📘 | Failure drill | Stop each part in turn under load and record what people see | Every loss is a retry or a clear message, and no data is lost |
| **V0.16.142** | 🔜 | EY. Several servers | 📘 | Figures with several servers | Record the load test with one, two and four processes | The sizing guide says when a second one helps |
| **V0.16.143** | 🔜 | EZ. Budgets by area | 🔧 | Budget: sign-in and profile | Set and meet a time, query and size budget for the routes of `routes/auth.rs` and its handlers | Each route in the area passes its budget on the seeded server, or has a written reason |
| **V0.16.144** | 🔜 | EZ. Budgets by area | 🔧 | Budget: evidence | Set and meet a time, query and size budget for the routes of `routes/evidence.rs` and its handlers | Each route in the area passes its budget on the seeded server, or has a written reason |
| **V0.16.145** | 🔜 | EZ. Budgets by area | 🔧 | Budget: search and CAIRN | Set and meet a time, query and size budget for the routes of `routes/cairn.rs` and its handlers | Each route in the area passes its budget on the seeded server, or has a written reason |
| **V0.16.146** | 🔜 | EZ. Budgets by area | 🔧 | Budget: memory and review | Set and meet a time, query and size budget for the routes of `routes/workspaces.rs` and its handlers | Each route in the area passes its budget on the seeded server, or has a written reason |
| **V0.16.147** | 🔜 | EZ. Budgets by area | 🔧 | Budget: tasks | Set and meet a time, query and size budget for the routes of `routes/tasks.rs` and its handlers | Each route in the area passes its budget on the seeded server, or has a written reason |
| **V0.16.148** | 🔜 | EZ. Budgets by area | 🔧 | Budget: projects | Set and meet a time, query and size budget for the routes of `routes/projects.rs` and its handlers | Each route in the area passes its budget on the seeded server, or has a written reason |
| **V0.16.149** | 🔜 | EZ. Budgets by area | 🔧 | Budget: connectors and webhooks | Set and meet a time, query and size budget for the routes of `routes/integrations.rs` and its handlers | Each route in the area passes its budget on the seeded server, or has a written reason |
| **V0.16.150** | 🔜 | EZ. Budgets by area | 🔧 | Budget: administration | Set and meet a time, query and size budget for the routes of `routes/system.rs` and its handlers | Each route in the area passes its budget on the seeded server, or has a written reason |
| **V0.16.151** | 🔜 | EZ. Budgets by area | 🔧 | Budget: a repository sync | Set and meet a time and memory budget for the job (`repo_sync_at_scale`) on the seeded data | The run stays within it in the weekly measurement |
| **V0.16.152** | 🔜 | EZ. Budgets by area | 🔧 | Budget: a tracker sync | Set and meet a time and memory budget for the job (`ten_thousand_issues`) on the seeded data | The run stays within it in the weekly measurement |
| **V0.16.153** | 🔜 | EZ. Budgets by area | 🔧 | Budget: a workspace export | Set and meet a time and memory budget for the job (`archive.rs`) on the seeded data | The run stays within it in the weekly measurement |
| **V0.16.154** | 🔜 | EZ. Budgets by area | 🔧 | Budget: a workspace import | Set and meet a time and memory budget for the job (`archive_import.rs`) on the seeded data | The run stays within it in the weekly measurement |
| **V0.16.155** | 🔜 | EZ. Budgets by area | 🔧 | Budget: a backup | Set and meet a time and memory budget for the job (`backup.rs`) on the seeded data | The run stays within it in the weekly measurement |
| **V0.16.156** | 🔜 | EZ. Budgets by area | 🔧 | Budget: a restore | Set and meet a time and memory budget for the job (`backup.rs`) on the seeded data | The run stays within it in the weekly measurement |
| **V0.16.157** | 🔜 | EZ. Budgets by area | 🔧 | Budget: an upgrade | Set and meet a time and memory budget for the job (`migrations`) on the seeded data | The run stays within it in the weekly measurement |
| **V0.16.158** | 🔜 | EZ. Budgets by area | 🔧 | Budget: maintenance | Set and meet a time and memory budget for the job (`maintenance.rs`) on the seeded data | The run stays within it in the weekly measurement |
| **V0.16.159** | 🔜 | EZ. Budgets by area | 🔧 | Budget: evidence page | Set and meet a time to usable page and a redraw count | The journey stays within both on the slow-computer setting |
| **V0.16.160** | 🔜 | EZ. Budgets by area | 🔧 | Budget: search page | Set and meet a time to first result | The journey stays within it on the slow-computer setting |
| **V0.16.161** | 🔜 | EZ. Budgets by area | 🔧 | Budget: task board | Set and meet the time of moving a card | A card moves within one frame and is saved within its time |
| **V0.16.162** | 🔜 | EZ. Budgets by area | 🔧 | Budget: CAIRN page | Set and meet the time to a ready message box | The box takes text before the chat list has loaded |
| **V0.16.163** | 🔜 | EZ. Budgets by area | 🔧 | Budget: knowledge map | Set and meet the time to a first drawing | The map draws in its time at 5,000 files |
| **V0.16.164** | 🔜 | EZ. Budgets by area | 🔧 | Budget: System pages | Set and meet the time to a usable page | Users, logs and audit open in their time with 100,000 entries |
| **V0.16.165** | 🔜 | FA. Query plans at full size | 🔧 | Query plans: files and versions | Read the plan of every query of this area on both databases with the measured workspace, then add an index or rewrite what scans | No query of the area reads a whole table without a written reason |
| **V0.16.166** | 🔜 | FA. Query plans at full size | 🔧 | Query plans: passages and vectors | Read the plan of every query of this area on both databases with the measured workspace, then add an index or rewrite what scans | No query of the area reads a whole table without a written reason |
| **V0.16.167** | 🔜 | FA. Query plans at full size | 🔧 | Query plans: tasks and their links | Read the plan of every query of this area on both databases with the measured workspace, then add an index or rewrite what scans | No query of the area reads a whole table without a written reason |
| **V0.16.168** | 🔜 | FA. Query plans at full size | 🔧 | Query plans: projects and milestones | Read the plan of every query of this area on both databases with the measured workspace, then add an index or rewrite what scans | No query of the area reads a whole table without a written reason |
| **V0.16.169** | 🔜 | FA. Query plans at full size | 🔧 | Query plans: memory cards and proposals | Read the plan of every query of this area on both databases with the measured workspace, then add an index or rewrite what scans | No query of the area reads a whole table without a written reason |
| **V0.16.170** | 🔜 | FA. Query plans at full size | 🔧 | Query plans: CAIRN chats and runs | Read the plan of every query of this area on both databases with the measured workspace, then add an index or rewrite what scans | No query of the area reads a whole table without a written reason |
| **V0.16.171** | 🔜 | FA. Query plans at full size | 🔧 | Query plans: notifications and mentions | Read the plan of every query of this area on both databases with the measured workspace, then add an index or rewrite what scans | No query of the area reads a whole table without a written reason |
| **V0.16.172** | 🔜 | FA. Query plans at full size | 🔧 | Query plans: audit and activity | Read the plan of every query of this area on both databases with the measured workspace, then add an index or rewrite what scans | No query of the area reads a whole table without a written reason |
| **V0.16.173** | 🔜 | FA. Query plans at full size | 🔧 | Query plans: jobs and schedules | Read the plan of every query of this area on both databases with the measured workspace, then add an index or rewrite what scans | No query of the area reads a whole table without a written reason |
| **V0.16.174** | 🔜 | FA. Query plans at full size | 🔧 | Query plans: connectors and synced items | Read the plan of every query of this area on both databases with the measured workspace, then add an index or rewrite what scans | No query of the area reads a whole table without a written reason |
| **V0.16.175** | 🔜 | FA. Query plans at full size | 🔧 | Query plans: map edges | Read the plan of every query of this area on both databases with the measured workspace, then add an index or rewrite what scans | No query of the area reads a whole table without a written reason |
| **V0.16.176** | 🔜 | FA. Query plans at full size | 🔧 | Query plans: people, roles and access | Read the plan of every query of this area on both databases with the measured workspace, then add an index or rewrite what scans | No query of the area reads a whole table without a written reason |
| **V0.16.177** | 🔜 | FB. Under load | 🔧 | Load: a Monday sign-in rush | Script it in the load test, find the first thing that saturates and fix or bound it | The run is recorded and the server recovers by itself |
| **V0.16.178** | 🔜 | FB. Under load | 🔧 | Load: indexing a large repository while people search | Script it in the load test, find the first thing that saturates and fix or bound it | The run is recorded and the server recovers by itself |
| **V0.16.179** | 🔜 | FB. Under load | 🔧 | Load: a storm of webhooks | Script it in the load test, find the first thing that saturates and fix or bound it | The run is recorded and the server recovers by itself |
| **V0.16.180** | 🔜 | FB. Under load | 🔧 | Load: twenty agents over MCP | Script it in the load test, find the first thing that saturates and fix or bound it | The run is recorded and the server recovers by itself |
| **V0.16.181** | 🔜 | FB. Under load | 🔧 | Load: two hundred uploads at once | Script it in the load test, find the first thing that saturates and fix or bound it | The run is recorded and the server recovers by itself |
| **V0.16.182** | 🔜 | FB. Under load | 🔧 | Load: every browser reconnecting after a restart | Script it in the load test, find the first thing that saturates and fix or bound it | The run is recorded and the server recovers by itself |
| **V0.16.183** | 🔜 | FB. Under load | 🔧 | Load: a night of briefs and embeddings | Script it in the load test, find the first thing that saturates and fix or bound it | The run is recorded and the server recovers by itself |
| **V0.16.184** | 🔜 | FB. Under load | 🔧 | Load: exports while people work | Script it in the load test, find the first thing that saturates and fix or bound it | The run is recorded and the server recovers by itself |
| **V0.16.185** | 🔜 | FC. Fewer redraws | 🔧 | Redraws: evidence page | Record what redraws on typing, selecting and an incoming event, and stop what did not change | A profile before and after is in the change, with no change to what is shown |
| **V0.16.186** | 🔜 | FC. Fewer redraws | 🔧 | Redraws: search page | Record what redraws on typing, selecting and an incoming event, and stop what did not change | A profile before and after is in the change, with no change to what is shown |
| **V0.16.187** | 🔜 | FC. Fewer redraws | 🔧 | Redraws: task board | Record what redraws on typing, selecting and an incoming event, and stop what did not change | A profile before and after is in the change, with no change to what is shown |
| **V0.16.188** | 🔜 | FC. Fewer redraws | 🔧 | Redraws: CAIRN chat | Record what redraws on typing, selecting and an incoming event, and stop what did not change | A profile before and after is in the change, with no change to what is shown |
| **V0.16.189** | 🔜 | FC. Fewer redraws | 🔧 | Redraws: knowledge map | Record what redraws on typing, selecting and an incoming event, and stop what did not change | A profile before and after is in the change, with no change to what is shown |
| **V0.16.190** | 🔜 | FC. Fewer redraws | 🔧 | Redraws: file page | Record what redraws on typing, selecting and an incoming event, and stop what did not change | A profile before and after is in the change, with no change to what is shown |
| **V0.16.191** | 🔜 | FC. Fewer redraws | 🔧 | Redraws: memory page | Record what redraws on typing, selecting and an incoming event, and stop what did not change | A profile before and after is in the change, with no change to what is shown |
| **V0.16.192** | 🔜 | FC. Fewer redraws | 🔧 | Redraws: health and review pages | Record what redraws on typing, selecting and an incoming event, and stop what did not change | A profile before and after is in the change, with no change to what is shown |
| **V0.16.193** | 🔜 | FC. Fewer redraws | 🔧 | Redraws: dashboard | Record what redraws on typing, selecting and an incoming event, and stop what did not change | A profile before and after is in the change, with no change to what is shown |
| **V0.16.194** | 🔜 | FC. Fewer redraws | 🔧 | Redraws: System pages | Record what redraws on typing, selecting and an incoming event, and stop what did not change | A profile before and after is in the change, with no change to what is shown |
| **V0.16.195** | 🔜 | FD. Kept small | 🔧 | Database size explained | Show size by kind of data and what would free it | The parts add up to the file |
| **V0.16.196** | 🔜 | FD. Kept small | 🔧 | Database compacted safely | Compact in quiet time with free space checked first | A stop in the middle loses nothing |
| **V0.16.197** | 🔜 | FD. Kept small | 🔧 | Old versions stored as differences | Store older versions of text files as differences | A long history takes a fraction, and every version reads back identical |
| **V0.16.198** | 🔜 | FD. Kept small | 🔧 | Same file stored once | Share one stored file between workspaces without telling either | Access tests show no hint of the other copy |
| **V0.16.199** | 🔜 | FD. Kept small | 🔧 | Logs and events bounded | Bound every growing table by age or count, with the limits documented | A year of use leaves none growing without a limit |
| **V0.16.200** | 🔜 | FE. Closing | 🔒 | Security review of 0.16 | Review caches of access and answers, the service worker and shared streams for leaks between people | No open high or medium finding |
| **V0.16.201** | 🔜 | FE. Closing | 📘 | Walkthrough of 0.16 | Use the seeded server for a day and tick or narrow each row | Every row is ✅ or narrowed with its reason |

## Decisions to agree before V0.16.1

| # | Decision | Options | Proposed |
|---|---|---|---|
| D1 | Reference machine | (a) the maintainer's computer; (b) the CI runner; (c) both | (c): CI for change against change, the maintainer's for the published figures |
| D2 | Budgets | (a) block a merge; (b) warn | (b) for a month, then (a) |
| D3 | Large lists | (a) a windowing library; (b) our own hook over fixed row heights | (b) where rows have one height; a library only if a list cannot |

## Verification and handoff

The checks of [CONTRIBUTING.md](../CONTRIBUTING.md) run on every row; a row that adds logic adds its test. A check that was not run is written as not run in the changelog. The line closes when its last track is done and the maintainer has ticked or narrowed each row; the [0.17 line](RELEASES_0.17.md) follows. A new stored field, kind or entity includes its migration in both dialects and its place in workspace archives in the same row. The order is a plan, not a calendar.
