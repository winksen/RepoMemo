# RepoMemo releases: 0.18 (for teams)

> **Current:** no 0.18 row is built yet · **Standing:** parked since 2027-01-02

> **Theme:** A team discusses, plans, writes and decides in one place, stays in step with the tools it already has, and nobody has to be told where things are · **Related:** [Roadmap](ROADMAP.md#the-lines-from-012-to-10) · [Plan to 1.0](plans/2026-12-23-road-to-1.0.md) · [Commit standard](../COMMIT_AND_RELEASE_BLUEPRINT.md)

**Changed on 2027-01-02**, after the [needs report](analysis/2027-01-01-market-needs-and-product-fit.md): Chat, presence and planning copy tools that teams already have. A row moves forward only when a pilot asks for it: reading chosen Slack channels (V0.18.85) and live Confluence (V0.18.109 to V0.18.111) are the likeliest.

**Why:** Comments belong to a file or a task but not to a passage of it, nobody sees who else is there, two people cannot edit one note, plans have no iterations or workload, and only GitHub, GitLab and Jira are connected.

**Status:** proposed on 2026-12-23. One commit per row, named `v0.18.N Title`. Read the code before building a row: if its *done when* already holds, mark it dropped and say so. Split a row that is too large and renumber only unshipped rows. Each built row sets the product version to its own number and updates the changelog, this index, the roadmap and the guides in the same commit.

**Tracks:** GN. Talk where the work is (V0.18.1 to V0.18.16) · GO. Who is here (V0.18.17 to V0.18.23) · GP. Write together (V0.18.24 to V0.18.33) · GQ. Plan the work (V0.18.34 to V0.18.53) · GR. Projects people can follow (V0.18.54 to V0.18.63) · GS. Told once, at the right time (V0.18.64 to V0.18.74) · GT. Slack, Teams, Discord and mail (V0.18.75 to V0.18.87) · GU. Connected to the tools a team has (V0.18.88 to V0.18.145) · GV. Know what we know (V0.18.146 to V0.18.159) · GW. Sharing with care (V0.18.160 to V0.18.167) · GX. CAIRN for the team (V0.18.168 to V0.18.178) · GY. Rules that do the repeating (V0.18.179 to V0.18.185) · GZ. Ready for each kind of team (V0.18.186 to V0.18.195) · HA. Closing (V0.18.196 to V0.18.199).

**Entry:** The 0.16 line has closed, since live updates between people need its event work.

**Exit:** A team of five runs a two-week iteration in RepoMemo with its own repository, tracker and chat connected, and records what it had to do elsewhere.

**Scope control:** Reading from other tools comes first; writing back is added one tool at a time and off by default. No chat product, no video, no timesheets and no ranking of people.

**Type:** ✨ Feature · 🔧 Enhancement · 🐞 Fix · 🔒 Security · 📘 Update (docs, process, evidence, release).
**Status:** ✅ shipped (with date) · 🧪 built, not validated · 🔄 in progress · 🔜 planned.

## Every release

| Release | Status | Track | Type | Area | What changes | Done when |
|---|---|---|---|---|---|---|
| **V0.18.0** | 🔜 | GN. Talk where the work is | 📘 | The line opens | Read this index against the code, drop rows that already hold, take the decisions below and record what the 0.17 line left | Every row still describes a gap in the code, and each decision has its date |
| **V0.18.1** | 🔜 | GN. Talk where the work is | ✨ | Comment on a line | Comment on a passage of a file, note or page of a PDF | The comment stays with its passage as the file changes |
| **V0.18.2** | 🔜 | GN. Talk where the work is | 🔧 | Comments that lose their place | Show a comment whose passage was removed with the text it was about | Nothing disappears silently |
| **V0.18.3** | 🔜 | GN. Talk where the work is | 🔧 | Threads that end | Resolve, reopen and link a thread to a task or decision | Open threads show on the file and in review |
| **V0.18.4** | 🔜 | GN. Talk where the work is | 🔧 | Comments on cards, projects and decisions | Use the same threads everywhere | One component and one rule for rights |
| **V0.18.5** | 🔜 | GN. Talk where the work is | 🔧 | React with one click | Add a few reactions to comments | They notify nobody by default |
| **V0.18.6** | 🔜 | GN. Talk where the work is | 🔧 | Suggest a change | Propose new text for a passage and let its owner accept it | Accepting makes a version with both names |
| **V0.18.7** | 🔜 | GN. Talk where the work is | 🔧 | Mention a group | Mention a team, role or the people of a project | Each person gets one notice and may leave |
| **V0.18.8** | 🔜 | GN. Talk where the work is | 🔧 | Assign from a comment | Turn a comment into a task with its passage | Both link to each other |
| **V0.18.9** | 🔜 | GN. Talk where the work is | 🔧 | Quote in a comment | Quote a passage or comment with its link | The link opens the exact place |
| **V0.18.10** | 🔜 | GN. Talk where the work is | 🔧 | Edit and remove | Edit a comment with a mark and remove it with a trace for administrators | History follows the workspace's rule |
| **V0.18.11** | 🔜 | GN. Talk where the work is | 🔧 | Pictures and files in comments | Paste a picture or attach a file | They follow the rights of the thread |
| **V0.18.12** | 🔜 | GN. Talk where the work is | 🔧 | Follow and mute | Follow a file, folder, task or thread | What is followed is one list with one switch each |
| **V0.18.13** | 🔜 | GN. Talk where the work is | 🔧 | Unread comments | Mark what is new since the last visit | It clears by reading, on every device |
| **V0.18.14** | 🔜 | GN. Talk where the work is | 🔧 | Comments found | Search comments with their context and rights | A guest finds none they cannot open |
| **V0.18.15** | 🔜 | GN. Talk where the work is | 🔧 | Comments travel | Keep comments in archives and exports | An import restores threads with their places |
| **V0.18.16** | 🔜 | GN. Talk where the work is | 🔧 | Comments over API and MCP | Read and write with the caller's rights | An agent's comment says it is one |
| **V0.18.17** | 🔜 | GO. Who is here | ✨ | People on this page | Show who is viewing a file, note, task or board | It clears within seconds of leaving and can be turned off |
| **V0.18.18** | 🔜 | GO. Who is here | 🔧 | Someone is editing | Show who edits before a person starts | Two people do not begin the same change unknowing |
| **V0.18.19** | 🔜 | GO. Who is here | 🔧 | Boards move by themselves | Show others' changes on boards, lists and pages without a reload | A drag in progress is never disturbed |
| **V0.18.20** | 🔜 | GO. Who is here | 🔧 | Changed while you read | Offer the new version of an open file without jumping | The reader chooses when |
| **V0.18.21** | 🔜 | GO. Who is here | 🔧 | Reconnected and caught up | Fetch what was missed after a lost connection | No event is lost or shown twice in the drill |
| **V0.18.22** | 🔜 | GO. Who is here | 🔧 | Status and time zone | Let a person show away dates and their time zone | Assigning warns when someone is away |
| **V0.18.23** | 🔜 | GO. Who is here | 🔧 | Private viewing | Let a workspace turn presence off | The server then sends none |
| **V0.18.24** | 🔜 | GP. Write together | ✨ | Merge on save | Join two edits of a note that touch different places | The rest shows both and asks |
| **V0.18.25** | 🔜 | GP. Write together | ✨ | Live editing of notes | Let several people type in one note | Ten people for an hour end with the same text |
| **V0.18.26** | 🔜 | GP. Write together | 🔧 | Cursors and names | Show each person's place with a colour that passes contrast | Names can be hidden |
| **V0.18.27** | 🔜 | GP. Write together | 🔧 | Live editing survives | Keep typing through a lost connection and join again | Nothing is lost in the cut-off drill |
| **V0.18.28** | 🔜 | GP. Write together | 🔧 | Versions of live notes | Make a version at pauses with everyone's names | History stays readable |
| **V0.18.29** | 🔜 | GP. Write together | 🔧 | Undo only mine | Undo a person's own typing | Others' text stays |
| **V0.18.30** | 🔜 | GP. Write together | 🔧 | Rights while live | Stop a person's edits the moment their right ends | The test revokes in the middle of a word |
| **V0.18.31** | 🔜 | GP. Write together | 🔧 | Live tasks in notes | Tick and assign lines together | The board agrees within a second |
| **V0.18.32** | 🔜 | GP. Write together | 🔧 | Meeting mode | Share a note with agenda, timer and a person who writes | It ends with tasks and decisions |
| **V0.18.33** | 🔜 | GP. Write together | 🔧 | Live editing at the server's limit | Bound memory and updates per note and say when full | The hundredth person reads instead of writing |
| **V0.18.34** | 🔜 | GQ. Plan the work | ✨ | Iterations | Plan work in dated iterations with a goal | Unfinished work moves with a choice, not by itself |
| **V0.18.35** | 🔜 | GQ. Plan the work | 🔧 | Backlog | Order what is not planned by drag and by key | Five thousand tasks stay quick |
| **V0.18.36** | 🔜 | GQ. Plan the work | 🔧 | Sizes | Give tasks a size in points or shirts, by project | A project without sizes shows none |
| **V0.18.37** | 🔜 | GQ. Plan the work | 🔧 | Progress of an iteration | Show done, left and added since the start | The figures match the tasks at any past day |
| **V0.18.38** | 🔜 | GQ. Plan the work | 🔧 | What we usually finish | Show the last iterations as a range | It names no person |
| **V0.18.39** | 🔜 | GQ. Plan the work | 🔧 | Workload | Show what each person has by week from sizes and dates | It warns and never blocks |
| **V0.18.40** | 🔜 | GQ. Plan the work | 🔧 | Timeline | Show tasks and milestones on dates with dependencies | Moving one shows what it moves before saving |
| **V0.18.41** | 🔜 | GQ. Plan the work | 🔧 | Fields of our own | Add text, number, date, choice and person fields by project | They filter, sort, export and import |
| **V0.18.42** | 🔜 | GQ. Plan the work | 🔧 | States of our own | Change states and their order by project | Every state belongs to open, doing or done |
| **V0.18.43** | 🔜 | GQ. Plan the work | 🔧 | Rules between states | Require a field or an approval before a state | The reason is shown where the move is refused |
| **V0.18.44** | 🔜 | GQ. Plan the work | 🔧 | Task types and forms | Offer types such as bug and request with their own form | A form can be filled by a guest |
| **V0.18.45** | 🔜 | GQ. Plan the work | 🔧 | Bulk changes | Change state, person, dates and labels of many tasks | One undo takes it all back |
| **V0.18.46** | 🔜 | GQ. Plan the work | 🔧 | Saved views for a team | Share a view with its filters, grouping and columns | Everyone sees their own rights applied |
| **V0.18.47** | 🔜 | GQ. Plan the work | 🔧 | Dependencies that warn | Tell when something that blocks is late | The people waiting are told once |
| **V0.18.48** | 🔜 | GQ. Plan the work | 🔧 | Subtasks and progress | Roll progress up two levels | The parent never disagrees |
| **V0.18.49** | 🔜 | GQ. Plan the work | 🔧 | Recurring team work | Rotate a repeating task between people | Someone away is skipped and told |
| **V0.18.50** | 🔜 | GQ. Plan the work | 🔧 | Tasks across projects | Put one task in two projects | It has one state and one page |
| **V0.18.51** | 🔜 | GQ. Plan the work | 🔧 | Plan from evidence | Suggest tasks from a document with a passage for each | Nothing is made before a person accepts |
| **V0.18.52** | 🔜 | GQ. Plan the work | 🔧 | Archive finished work | Hide old finished tasks by rule | Search and reports still count them |
| **V0.18.53** | 🔜 | GQ. Plan the work | 🔧 | Print and share a board | Export a board or timeline as PDF and picture | It is readable on one page or says it needs more |
| **V0.18.54** | 🔜 | GR. Projects people can follow | 🔧 | Project brief kept true | Point out where a brief no longer matches tasks and evidence | The owner gets one suggestion a week at most |
| **V0.18.55** | 🔜 | GR. Projects people can follow | 🔧 | Status update from facts | Draft an update from what changed, with links | A person sends it and the draft is marked |
| **V0.18.56** | 🔜 | GR. Projects people can follow | 🔧 | Risks and blocks | Keep risks with an owner and a date | Late ones show on the dashboard |
| **V0.18.57** | 🔜 | GR. Projects people can follow | 🔧 | Goals of a quarter | Tie projects to goals and show their state | A goal without movement is named |
| **V0.18.58** | 🔜 | GR. Projects people can follow | 🔧 | Portfolio | Show projects of an organization by state and date | Each viewer sees only what they may open |
| **V0.18.59** | 🔜 | GR. Projects people can follow | 🔧 | Project templates from a real one | Turn a project into a template without its private content | The template passes its check |
| **V0.18.60** | 🔜 | GR. Projects people can follow | 🔧 | End of a project | Close with results, decisions, lessons and what is handed over | Its evidence stays findable |
| **V0.18.61** | 🔜 | GR. Projects people can follow | 🔧 | Project page for outsiders | Publish chosen parts with an end date | A test proves nothing else is reachable |
| **V0.18.62** | 🔜 | GR. Projects people can follow | 🔧 | Requests to a team | Take requests by form and sort them | The person who asked sees the state |
| **V0.18.63** | 🔜 | GR. Projects people can follow | 🔧 | Service times | Show how long requests wait and take | Percentiles by type and never by person |
| **V0.18.64** | 🔜 | GS. Told once, at the right time | 🔧 | Notification choices by event | Choose page, mail, push or none for each kind and workspace | The matrix is one page and has a sensible start |
| **V0.18.65** | 🔜 | GS. Told once, at the right time | 🔧 | Quiet hours and days | Hold notices by the person's time zone | They arrive together after |
| **V0.18.66** | 🔜 | GS. Told once, at the right time | 🔧 | One message for many events | Gather events of one thing into one notice | Fifty edits make one line |
| **V0.18.67** | 🔜 | GS. Told once, at the right time | 🔧 | Why did I get this | Say the reason on every notice with one click to stop it | It works from mail without a sign-in |
| **V0.18.68** | 🔜 | GS. Told once, at the right time | 🔧 | Digest that helps | Send a daily or weekly summary with what needs the person first | An empty digest is not sent |
| **V0.18.69** | 🔜 | GS. Told once, at the right time | 🔧 | Inbox by keyboard | Read, act, snooze and clear by key | Forty notices take five minutes |
| **V0.18.70** | 🔜 | GS. Told once, at the right time | 🔧 | Snooze | Bring a notice back at a time | It returns once |
| **V0.18.71** | 🔜 | GS. Told once, at the right time | 🔧 | Reply by mail | Answer a comment by replying to its mail | A forged sender is refused |
| **V0.18.72** | 🔜 | GS. Told once, at the right time | 🔧 | Remind without nagging | Remind of reviews and late tasks at growing gaps | It stops after three and tells the owner |
| **V0.18.73** | 🔜 | GS. Told once, at the right time | 🔧 | Notices by rule | Send a workspace's events to people or channels by a rule | Each rule shows its last ten sends |
| **V0.18.74** | 🔜 | GS. Told once, at the right time | 🔧 | Leaving cleans up | Move or end a person's notices, follows and tasks | An offboarding list shows each choice |
| **V0.18.75** | 🔜 | GT. Slack, Teams, Discord and mail | ✨ | Slack: app | Install with least permissions and choose channels | The page lists every permission and why |
| **V0.18.76** | 🔜 | GT. Slack, Teams, Discord and mail | 🔧 | Slack: links unfold | Show title and state of a RepoMemo link to those who may see it | Others see a plain link |
| **V0.18.77** | 🔜 | GT. Slack, Teams, Discord and mail | 🔧 | Slack: capture and tasks | Save a message with its thread or make a task from it | The message keeps its link |
| **V0.18.78** | 🔜 | GT. Slack, Teams, Discord and mail | 🔧 | Slack: ask CAIRN | Answer in a thread with sources the asker may open | Two people get answers by their own rights |
| **V0.18.79** | 🔜 | GT. Slack, Teams, Discord and mail | 🔧 | Slack: act from a notice | Approve, assign or snooze from the message | The action is recorded as that person's |
| **V0.18.80** | 🔜 | GT. Slack, Teams, Discord and mail | ✨ | Teams: digests (was V0.8.10) | Send digests and notices to a Microsoft Teams channel as links | One digest a window arrives and removal stops it |
| **V0.18.81** | 🔜 | GT. Slack, Teams, Discord and mail | 🔧 | Teams: capture, tasks and links | Offer the same as for Slack through its app | The app passes the store's checks |
| **V0.18.82** | 🔜 | GT. Slack, Teams, Discord and mail | 🔧 | Teams: ask CAIRN | Answer in a chat or channel with the asker's rights | The permission tests pass |
| **V0.18.83** | 🔜 | GT. Slack, Teams, Discord and mail | ✨ | Discord: notices and capture | Send notices and save messages for communities | A public server's members see only public pages |
| **V0.18.84** | 🔜 | GT. Slack, Teams, Discord and mail | ✨ | Mattermost and Rocket.Chat | Offer the same notices and commands on self-run chat | Both pass the delivery contract |
| **V0.18.85** | 🔜 | GT. Slack, Teams, Discord and mail | 🔧 | Chat history as evidence | Read chosen channels into a workspace with consent shown in the channel | Deleting a message removes it here |
| **V0.18.86** | 🔜 | GT. Slack, Teams, Discord and mail | 🔧 | Shared mailbox as a source | Read a mailbox folder over IMAP or Microsoft 365 into a workspace | Threads stay together and removal follows |
| **V0.18.87** | 🔜 | GT. Slack, Teams, Discord and mail | 🔧 | Calendar connected | Read meetings from Google and Microsoft calendars for prep notes | Private events are never read |
| **V0.18.88** | 🔜 | GU. Connected to the tools a team has | ✨ | Linear: connect and read (was V0.8.7) | Read issues, projects and cycles of chosen places with the least permission the tool offers | A first sync resumes after a stop and matches the tool's own counts |
| **V0.18.89** | 🔜 | GU. Connected to the tools a team has | 🔧 | Linear: stay in step (was V0.8.7) | Follow changes, moves and deletions by its events or by asking again | An edit arrives within minutes and a removed item leaves search |
| **V0.18.90** | 🔜 | GU. Connected to the tools a team has | 🔒 | Linear: rights and removal (was V0.8.7) | Respect who may see what, survive a revoked grant and erase on disconnect | The connector contract passes, fixtures hold no private data |
| **V0.18.91** | 🔜 | GU. Connected to the tools a team has | ✨ | Bitbucket: connect and read | Read repositories, pull requests and issues of chosen places with the least permission the tool offers | A first sync resumes after a stop and matches the tool's own counts |
| **V0.18.92** | 🔜 | GU. Connected to the tools a team has | 🔧 | Bitbucket: stay in step | Follow changes, moves and deletions by its events or by asking again | An edit arrives within minutes and a removed item leaves search |
| **V0.18.93** | 🔜 | GU. Connected to the tools a team has | 🔒 | Bitbucket: rights and removal | Respect who may see what, survive a revoked grant and erase on disconnect | The connector contract passes, fixtures hold no private data |
| **V0.18.94** | 🔜 | GU. Connected to the tools a team has | ✨ | Azure DevOps: connect and read | Read repositories, work items and wikis of chosen places with the least permission the tool offers | A first sync resumes after a stop and matches the tool's own counts |
| **V0.18.95** | 🔜 | GU. Connected to the tools a team has | 🔧 | Azure DevOps: stay in step | Follow changes, moves and deletions by its events or by asking again | An edit arrives within minutes and a removed item leaves search |
| **V0.18.96** | 🔜 | GU. Connected to the tools a team has | 🔒 | Azure DevOps: rights and removal | Respect who may see what, survive a revoked grant and erase on disconnect | The connector contract passes, fixtures hold no private data |
| **V0.18.97** | 🔜 | GU. Connected to the tools a team has | ✨ | Gitea and Forgejo: connect and read | Read repositories, issues and pull requests of chosen places with the least permission the tool offers | A first sync resumes after a stop and matches the tool's own counts |
| **V0.18.98** | 🔜 | GU. Connected to the tools a team has | 🔧 | Gitea and Forgejo: stay in step | Follow changes, moves and deletions by its events or by asking again | An edit arrives within minutes and a removed item leaves search |
| **V0.18.99** | 🔜 | GU. Connected to the tools a team has | 🔒 | Gitea and Forgejo: rights and removal | Respect who may see what, survive a revoked grant and erase on disconnect | The connector contract passes, fixtures hold no private data |
| **V0.18.100** | 🔜 | GU. Connected to the tools a team has | ✨ | Google Drive: connect and read | Read documents, sheets, slides and files of chosen places with the least permission the tool offers | A first sync resumes after a stop and matches the tool's own counts |
| **V0.18.101** | 🔜 | GU. Connected to the tools a team has | 🔧 | Google Drive: stay in step | Follow changes, moves and deletions by its events or by asking again | An edit arrives within minutes and a removed item leaves search |
| **V0.18.102** | 🔜 | GU. Connected to the tools a team has | 🔒 | Google Drive: rights and removal | Respect who may see what, survive a revoked grant and erase on disconnect | The connector contract passes, fixtures hold no private data |
| **V0.18.103** | 🔜 | GU. Connected to the tools a team has | ✨ | SharePoint and OneDrive: connect and read | Read sites, libraries and files of chosen places with the least permission the tool offers | A first sync resumes after a stop and matches the tool's own counts |
| **V0.18.104** | 🔜 | GU. Connected to the tools a team has | 🔧 | SharePoint and OneDrive: stay in step | Follow changes, moves and deletions by its events or by asking again | An edit arrives within minutes and a removed item leaves search |
| **V0.18.105** | 🔜 | GU. Connected to the tools a team has | 🔒 | SharePoint and OneDrive: rights and removal | Respect who may see what, survive a revoked grant and erase on disconnect | The connector contract passes, fixtures hold no private data |
| **V0.18.106** | 🔜 | GU. Connected to the tools a team has | ✨ | Dropbox: connect and read | Read folders and files of chosen places with the least permission the tool offers | A first sync resumes after a stop and matches the tool's own counts |
| **V0.18.107** | 🔜 | GU. Connected to the tools a team has | 🔧 | Dropbox: stay in step | Follow changes, moves and deletions by its events or by asking again | An edit arrives within minutes and a removed item leaves search |
| **V0.18.108** | 🔜 | GU. Connected to the tools a team has | 🔒 | Dropbox: rights and removal | Respect who may see what, survive a revoked grant and erase on disconnect | The connector contract passes, fixtures hold no private data |
| **V0.18.109** | 🔜 | GU. Connected to the tools a team has | ✨ | Confluence: connect and read | Read spaces and pages, live of chosen places with the least permission the tool offers | A first sync resumes after a stop and matches the tool's own counts |
| **V0.18.110** | 🔜 | GU. Connected to the tools a team has | 🔧 | Confluence: stay in step | Follow changes, moves and deletions by its events or by asking again | An edit arrives within minutes and a removed item leaves search |
| **V0.18.111** | 🔜 | GU. Connected to the tools a team has | 🔒 | Confluence: rights and removal | Respect who may see what, survive a revoked grant and erase on disconnect | The connector contract passes, fixtures hold no private data |
| **V0.18.112** | 🔜 | GU. Connected to the tools a team has | ✨ | Notion: connect and read | Read pages and databases, live of chosen places with the least permission the tool offers | A first sync resumes after a stop and matches the tool's own counts |
| **V0.18.113** | 🔜 | GU. Connected to the tools a team has | 🔧 | Notion: stay in step | Follow changes, moves and deletions by its events or by asking again | An edit arrives within minutes and a removed item leaves search |
| **V0.18.114** | 🔜 | GU. Connected to the tools a team has | 🔒 | Notion: rights and removal | Respect who may see what, survive a revoked grant and erase on disconnect | The connector contract passes, fixtures hold no private data |
| **V0.18.115** | 🔜 | GU. Connected to the tools a team has | ✨ | Trello: connect and read | Read boards and cards of chosen places with the least permission the tool offers | A first sync resumes after a stop and matches the tool's own counts |
| **V0.18.116** | 🔜 | GU. Connected to the tools a team has | 🔧 | Trello: stay in step | Follow changes, moves and deletions by its events or by asking again | An edit arrives within minutes and a removed item leaves search |
| **V0.18.117** | 🔜 | GU. Connected to the tools a team has | 🔒 | Trello: rights and removal | Respect who may see what, survive a revoked grant and erase on disconnect | The connector contract passes, fixtures hold no private data |
| **V0.18.118** | 🔜 | GU. Connected to the tools a team has | ✨ | Asana: connect and read | Read projects and tasks of chosen places with the least permission the tool offers | A first sync resumes after a stop and matches the tool's own counts |
| **V0.18.119** | 🔜 | GU. Connected to the tools a team has | 🔧 | Asana: stay in step | Follow changes, moves and deletions by its events or by asking again | An edit arrives within minutes and a removed item leaves search |
| **V0.18.120** | 🔜 | GU. Connected to the tools a team has | 🔒 | Asana: rights and removal | Respect who may see what, survive a revoked grant and erase on disconnect | The connector contract passes, fixtures hold no private data |
| **V0.18.121** | 🔜 | GU. Connected to the tools a team has | ✨ | ClickUp: connect and read | Read lists and tasks of chosen places with the least permission the tool offers | A first sync resumes after a stop and matches the tool's own counts |
| **V0.18.122** | 🔜 | GU. Connected to the tools a team has | 🔧 | ClickUp: stay in step | Follow changes, moves and deletions by its events or by asking again | An edit arrives within minutes and a removed item leaves search |
| **V0.18.123** | 🔜 | GU. Connected to the tools a team has | 🔒 | ClickUp: rights and removal | Respect who may see what, survive a revoked grant and erase on disconnect | The connector contract passes, fixtures hold no private data |
| **V0.18.124** | 🔜 | GU. Connected to the tools a team has | ✨ | Sentry: connect and read | Read issues with their releases of chosen places with the least permission the tool offers | A first sync resumes after a stop and matches the tool's own counts |
| **V0.18.125** | 🔜 | GU. Connected to the tools a team has | 🔧 | Sentry: stay in step | Follow changes, moves and deletions by its events or by asking again | An edit arrives within minutes and a removed item leaves search |
| **V0.18.126** | 🔜 | GU. Connected to the tools a team has | 🔒 | Sentry: rights and removal | Respect who may see what, survive a revoked grant and erase on disconnect | The connector contract passes, fixtures hold no private data |
| **V0.18.127** | 🔜 | GU. Connected to the tools a team has | ✨ | Figma: connect and read | Read files, frames and comments of chosen places with the least permission the tool offers | A first sync resumes after a stop and matches the tool's own counts |
| **V0.18.128** | 🔜 | GU. Connected to the tools a team has | 🔧 | Figma: stay in step | Follow changes, moves and deletions by its events or by asking again | An edit arrives within minutes and a removed item leaves search |
| **V0.18.129** | 🔜 | GU. Connected to the tools a team has | 🔒 | Figma: rights and removal | Respect who may see what, survive a revoked grant and erase on disconnect | The connector contract passes, fixtures hold no private data |
| **V0.18.130** | 🔜 | GU. Connected to the tools a team has | ✨ | YouTrack: connect and read | Read issues and articles of chosen places with the least permission the tool offers | A first sync resumes after a stop and matches the tool's own counts |
| **V0.18.131** | 🔜 | GU. Connected to the tools a team has | 🔧 | YouTrack: stay in step | Follow changes, moves and deletions by its events or by asking again | An edit arrives within minutes and a removed item leaves search |
| **V0.18.132** | 🔜 | GU. Connected to the tools a team has | 🔒 | YouTrack: rights and removal | Respect who may see what, survive a revoked grant and erase on disconnect | The connector contract passes, fixtures hold no private data |
| **V0.18.133** | 🔜 | GU. Connected to the tools a team has | ✨ | monday.com: connect and read | Read boards and items of chosen places with the least permission the tool offers | A first sync resumes after a stop and matches the tool's own counts |
| **V0.18.134** | 🔜 | GU. Connected to the tools a team has | 🔧 | monday.com: stay in step | Follow changes, moves and deletions by its events or by asking again | An edit arrives within minutes and a removed item leaves search |
| **V0.18.135** | 🔜 | GU. Connected to the tools a team has | 🔒 | monday.com: rights and removal | Respect who may see what, survive a revoked grant and erase on disconnect | The connector contract passes, fixtures hold no private data |
| **V0.18.136** | 🔜 | GU. Connected to the tools a team has | ✨ | Airtable: connect and read | Read bases and records of chosen places with the least permission the tool offers | A first sync resumes after a stop and matches the tool's own counts |
| **V0.18.137** | 🔜 | GU. Connected to the tools a team has | 🔧 | Airtable: stay in step | Follow changes, moves and deletions by its events or by asking again | An edit arrives within minutes and a removed item leaves search |
| **V0.18.138** | 🔜 | GU. Connected to the tools a team has | 🔒 | Airtable: rights and removal | Respect who may see what, survive a revoked grant and erase on disconnect | The connector contract passes, fixtures hold no private data |
| **V0.18.139** | 🔜 | GU. Connected to the tools a team has | ✨ | Zendesk: connect and read | Read tickets and help articles of chosen places with the least permission the tool offers | A first sync resumes after a stop and matches the tool's own counts |
| **V0.18.140** | 🔜 | GU. Connected to the tools a team has | 🔧 | Zendesk: stay in step | Follow changes, moves and deletions by its events or by asking again | An edit arrives within minutes and a removed item leaves search |
| **V0.18.141** | 🔜 | GU. Connected to the tools a team has | 🔒 | Zendesk: rights and removal | Respect who may see what, survive a revoked grant and erase on disconnect | The connector contract passes, fixtures hold no private data |
| **V0.18.142** | 🔜 | GU. Connected to the tools a team has | 🔧 | GitHub and Jira: write back | Send a comment, state or link when a person chooses | Each write is shown first, made once and recorded |
| **V0.18.143** | 🔜 | GU. Connected to the tools a team has | 🔧 | Release notes from a repository | Draft notes from merged work with its tasks and decisions | Each line links to its change |
| **V0.18.144** | 🔜 | GU. Connected to the tools a team has | 🔧 | Pull request beside its reasons | Show linked tasks, decisions and files for a pull request, there and here | The status posted holds links only |
| **V0.18.145** | 🔜 | GU. Connected to the tools a team has | 🔧 | Files linked, not copied | Offer to index a remote file without keeping a copy | Disconnecting leaves no text behind |
| **V0.18.146** | 🔜 | GV. Know what we know | 🔧 | Owners of areas | Give folders and topics an owner and a review time | Late reviews go to the owner, then the workspace |
| **V0.18.147** | 🔜 | GV. Know what we know | 🔧 | Decisions with options and outcome | Record options, who decided and when to look again | A review reminder opens the decision |
| **V0.18.148** | 🔜 | GV. Know what we know | 🔧 | Decisions affected by a change | Point out decisions whose evidence changed | The owner confirms, changes or replaces |
| **V0.18.149** | 🔜 | GV. Know what we know | 🔧 | Questions and answers | Keep questions with an accepted answer and its evidence | Asking again finds it first |
| **V0.18.150** | 🔜 | GV. Know what we know | 🔧 | Who knows about this | Suggest people from ownership and work on files, never from reading | A person can leave the list |
| **V0.18.151** | 🔜 | GV. Know what we know | 🔧 | Onboarding path | Give a new member a reading path by role with progress | It is made from existing files in minutes |
| **V0.18.152** | 🔜 | GV. Know what we know | 🔧 | What changed while I was away | Summarise by project since a date | Each line has its source |
| **V0.18.153** | 🔜 | GV. Know what we know | 🔧 | Handover | Prepare what someone leaves: open work, owned files and unwritten knowledge asked as questions | The next owner accepts each part |
| **V0.18.154** | 🔜 | GV. Know what we know | 🔧 | Runbooks | Mark a file as steps and run it with ticks and notes | Each run is kept with who and when |
| **V0.18.155** | 🔜 | GV. Know what we know | 🔧 | Meeting series | Carry agenda, open points and decisions from one meeting to the next | Nothing open is lost over ten meetings |
| **V0.18.156** | 🔜 | GV. Know what we know | 🔧 | Policies people must read | Ask for a confirmation of reading by version | A list shows who has not |
| **V0.18.157** | 🔜 | GV. Know what we know | 🔧 | Official and draft | Mark a file as the official one on a subject | Search shows it first and says so |
| **V0.18.158** | 🔜 | GV. Know what we know | 🔧 | Health by area | Show stale, orphaned and contradicting files by owner | Each row has an action |
| **V0.18.159** | 🔜 | GV. Know what we know | 🔧 | Lessons from incidents | Offer a template with a timeline built from linked events | Actions become tasks with owners |
| **V0.18.160** | 🔜 | GW. Sharing with care | 🔧 | Guests by project or folder | Limit a guest to parts of a workspace | Tests try every route with a guest's token |
| **V0.18.161** | 🔜 | GW. Sharing with care | 🔧 | Invitations in bulk | Paste addresses or a file with roles | Wrong lines are listed and the rest are sent |
| **V0.18.162** | 🔜 | GW. Sharing with care | 🔧 | Links with limits | Share by link with an end, a password and a count | A used-up link says nothing about what it was |
| **V0.18.163** | 🔜 | GW. Sharing with care | 🔧 | Rooms for a client | Prepare a view with chosen files, tasks and updates | The preview shows exactly what the client sees |
| **V0.18.164** | 🔜 | GW. Sharing with care | 🔧 | Who can see this | Show everyone with access to a file and why | It matches the server's own decision in every test |
| **V0.18.165** | 🔜 | GW. Sharing with care | 🔧 | Ask for access | Let a person ask and an owner answer in place | A refusal does not say what exists |
| **V0.18.166** | 🔜 | GW. Sharing with care | 🔧 | Access reviewed | Ask owners to confirm guests every quarter | Unanswered guests are paused after a warning |
| **V0.18.167** | 🔜 | GW. Sharing with care | 🔧 | Watermark and no download | Offer both for shared files, with their limits said | The setting is enforced by the server |
| **V0.18.168** | 🔜 | GX. CAIRN for the team | ✨ | Shared chats | Continue a chat with others, each with their own rights | A source one person may not open is withheld from them |
| **V0.18.169** | 🔜 | GX. CAIRN for the team | 🔧 | Answers kept | Keep a checked answer as a page with an owner | It is shown first when asked again and marked when stale |
| **V0.18.170** | 🔜 | GX. CAIRN for the team | 🔧 | Team routines | Run weekly summaries, triage and release notes for a workspace | Each has an owner, a budget and a history |
| **V0.18.171** | 🔜 | GX. CAIRN for the team | 🔧 | Triage help | Suggest type, labels, owner and likely copies for new tasks | Acceptance is measured before it is on by default |
| **V0.18.172** | 🔜 | GX. CAIRN for the team | 🔧 | Meeting notes to work | Turn a transcript into decisions and tasks to accept | Each points to its minute |
| **V0.18.173** | 🔜 | GX. CAIRN for the team | 🔧 | Review with evidence | Check a document against others and list differences | Each has both passages |
| **V0.18.174** | 🔜 | GX. CAIRN for the team | 🔧 | Skills of a team | Write and share instructions for repeated jobs | A skill has a version, an owner and a test question |
| **V0.18.175** | 🔜 | GX. CAIRN for the team | 🔧 | Agents as members | Give an outside agent its own name, rights, limits and log | Its owner can stop it in one click |
| **V0.18.176** | 🔜 | GX. CAIRN for the team | 🔧 | Agents ask first | Hold an agent's writes for a person's yes, by kind | The queue shows what, why and the evidence |
| **V0.18.177** | 🔜 | GX. CAIRN for the team | 🔧 | Tools from other servers | Let CAIRN use chosen MCP servers with approval by tool | Content from them is marked as outside |
| **V0.18.178** | 🔜 | GX. CAIRN for the team | 🔧 | What the team asks | Show topics asked and unanswered, without names | Fewer than five people show nothing |
| **V0.18.179** | 🔜 | GY. Rules that do the repeating | ✨ | Automations | When something happens and it matches, do something | Ten recipes cover state changes, dates, labels and files |
| **V0.18.180** | 🔜 | GY. Rules that do the repeating | 🔧 | Automations tried first | Show what a rule would have done last week | It is on only after a person looked |
| **V0.18.181** | 🔜 | GY. Rules that do the repeating | 🔧 | Automations contained | Stop loops, cap runs and show each run | A rule that calls itself stops at once with a reason |
| **V0.18.182** | 🔜 | GY. Rules that do the repeating | 🔧 | Schedules | Run a rule at a time in the workspace's zone | Clock changes are tested |
| **V0.18.183** | 🔜 | GY. Rules that do the repeating | 🔧 | Buttons | Put a rule on a button on a task or file | It needs the right of the person pressing |
| **V0.18.184** | 🔜 | GY. Rules that do the repeating | 🔧 | Webhooks in and out by rule | Start a rule from outside and call outside from one | Signatures and allowed hosts apply |
| **V0.18.185** | 🔜 | GY. Rules that do the repeating | 🔧 | Automations in templates | Carry rules in workspace templates, off at first | The person turns each on |
| **V0.18.186** | 🔜 | GZ. Ready for each kind of team | ✨ | Template: product | Give this team folders, labels, task states, views, forms, checks and two CAIRN skills in one template | It passes the template check and a person of that trade tried it for a week |
| **V0.18.187** | 🔜 | GZ. Ready for each kind of team | ✨ | Template: engineering | Give this team folders, labels, task states, views, forms, checks and two CAIRN skills in one template | It passes the template check and a person of that trade tried it for a week |
| **V0.18.188** | 🔜 | GZ. Ready for each kind of team | ✨ | Template: customer support | Give this team folders, labels, task states, views, forms, checks and two CAIRN skills in one template | It passes the template check and a person of that trade tried it for a week |
| **V0.18.189** | 🔜 | GZ. Ready for each kind of team | ✨ | Template: sales and accounts | Give this team folders, labels, task states, views, forms, checks and two CAIRN skills in one template | It passes the template check and a person of that trade tried it for a week |
| **V0.18.190** | 🔜 | GZ. Ready for each kind of team | ✨ | Template: legal and contracts | Give this team folders, labels, task states, views, forms, checks and two CAIRN skills in one template | It passes the template check and a person of that trade tried it for a week |
| **V0.18.191** | 🔜 | GZ. Ready for each kind of team | ✨ | Template: people and hiring | Give this team folders, labels, task states, views, forms, checks and two CAIRN skills in one template | It passes the template check and a person of that trade tried it for a week |
| **V0.18.192** | 🔜 | GZ. Ready for each kind of team | ✨ | Template: marketing and content | Give this team folders, labels, task states, views, forms, checks and two CAIRN skills in one template | It passes the template check and a person of that trade tried it for a week |
| **V0.18.193** | 🔜 | GZ. Ready for each kind of team | ✨ | Template: research and design | Give this team folders, labels, task states, views, forms, checks and two CAIRN skills in one template | It passes the template check and a person of that trade tried it for a week |
| **V0.18.194** | 🔜 | GZ. Ready for each kind of team | ✨ | Template: an agency with clients | Give this team folders, labels, task states, views, forms, checks and two CAIRN skills in one template | It passes the template check and a person of that trade tried it for a week |
| **V0.18.195** | 🔜 | GZ. Ready for each kind of team | ✨ | Template: an open source project | Give this team folders, labels, task states, views, forms, checks and two CAIRN skills in one template | It passes the template check and a person of that trade tried it for a week |
| **V0.18.196** | 🔜 | HA. Closing | 🔧 | A team's two weeks | Have a team run an iteration with its tools connected and record each problem | What stopped them is fixed |
| **V0.18.197** | 🔜 | HA. Closing | 📘 | Guide for teams | Write the guide from the first invitation to a working rhythm | A team outside the project follows it |
| **V0.18.198** | 🔜 | HA. Closing | 📘 | Security review of 0.18 | Review live editing, connectors, chat apps, guests, automations and agents | Every finding is fixed or has a row |
| **V0.18.199** | 🔜 | HA. Closing | 📘 | Walkthrough of 0.18 | Plan, discuss, write, connect, share and hand over with three people | Each step has a pass or a note |

## Decisions to agree before V0.18.1

| # | Decision | Options | Proposed |
|---|---|---|---|
| D1 | Co-editing | (a) merge on save with presence; (b) live character by character with a CRDT | (b) for notes only, with (a) shipped first |
| D2 | Connector order | (a) by requests; (b) as listed | (b) unless a pilot team asks for another first |
| D3 | Writing back | (a) never; (b) per connector, off by default, each write shown first | (b) |
| D4 | Workload | (a) counts and sizes; (b) hours | (a) |

## Verification and handoff

The checks of [CONTRIBUTING.md](../CONTRIBUTING.md) run on every row; a row that adds logic adds its test. A check that was not run is written as not run in the changelog. The line closes when its last track is done and the maintainer has ticked or narrowed each row; the [0.19 line](RELEASES_0.19.md) follows. A new stored field, kind or entity includes its migration in both dialects and its place in workspace archives in the same row. The order is a plan, not a calendar.
