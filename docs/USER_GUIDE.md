# RepoMemo: User Guide

> **What this is:** a plain-language tour of what RepoMemo can do, for the people who use it.
> **Who it's for:** team members, workspace and organization admins, and the system admins who run the server.
> **What it isn't:** a technical reference. For how things work inside, see the [technical mindmap](../mindmap/TECHNICAL_MINDMAP.md); for every detail of behavior, the [functional mindmap](../mindmap/FUNCTIONAL_MINDMAP.md).
> Reflects RepoMemo **0.4**, checked at V0.4.95. Start with [five workflows](#3a-five-workflows-to-learn-first).

---

## 1. RepoMemo in one minute

RepoMemo is a **shared memory for your team's technical knowledge**.

You put your evidence in one place: notes, code, Markdown docs, Word, Excel, PowerPoint and PDF files, emails, screenshots, and whole **git repositories**. RepoMemo reads it all, makes it **searchable**, and lets you **ask questions** whose answers always point back to the exact file and lines they came from. What is worth keeping, you save as a **memory card**.

Three promises run through everything:

- **Evidence first.** Every answer shows where it came from. Nothing is made up without a source.
- **Useful without AI.** Storing, browsing, keyword search, the knowledge map and the health checks all work with no AI switched on.
- **AI is your choice.** Nothing leaves your server for an AI service until an admin sets one up and says so explicitly.

```mermaid
flowchart LR
    A["Add evidence<br/>notes, files, repositories"] --> B["RepoMemo reads<br/>and indexes it"]
    B --> C["Find it<br/>search, ask, assistant"]
    C --> D["Keep what matters<br/>memory cards"]
    D --> E["Keep it honest<br/>review, health checks"]
    E --> A
    B --> F["Work on it together<br/>comments, tasks"]
```

---

**Breadcrumbs** above the tabs show where a page sits. They are off at first: turn **Breadcrumbs** on in the account menu at the bottom of the sidebar. The choice is remembered in that browser.

## 2. Who does what

RepoMemo has three kinds of people. Most users are only the first.

```mermaid
flowchart TD
    S["System admin<br/>runs the whole server"]
    S --> O["Organization<br/>a team or company"]
    O --> W1["Workspace<br/>a project or service"]
    O --> W2["Workspace"]
    W1 --> M["Members<br/>owner, admin, member, viewer"]
```

| You are… | You can… |
|---|---|
| **A member of a workspace** | Read, search, ask, comment, work on tasks, write memory cards and add evidence (viewers can read, search and ask, but not change things) |
| **A workspace or organization admin** | Everything above, plus invite people, choose AI settings, link repositories, pick a template and review health findings |
| **A system admin** | Set up and run the server: people, limits, mail, backups, logs, jobs |

### What each workspace role can do

| | Owner | Admin | Member | Viewer |
|---|:-:|:-:|:-:|:-:|
| Read, search, ask the AI¹ | ✅ | ✅ | ✅ | ✅ |
| Add, rename and delete evidence | ✅ | ✅ | ✅ | — |
| Write memory cards, tasks and comments | ✅ | ✅ | ✅ | — |
| Act on health findings | ✅ | ✅ | — | — |
| Invite and remove people | ✅ | ✅² | — | — |
| Set up AI and link repositories | ✅ | ✅ | — | — |
| Rename or delete the workspace | ✅ | — | — | — |

¹ By default, yes. Admins can limit AI to members and above, or to admins only.
² Admins can grant *member* or *viewer*, not admin or owner.

**Good to know:** joining an organization gives you access to all of its workspaces. A workspace can also invite someone as a **guest**: they see only that workspace and nothing else in the organization.

---

## 3. Getting started

### If you were invited

1. Open the **invitation link** you were sent. It shows what you're joining, your role and who invited you.
2. Create your account (even if registration is closed) or sign in.
3. You land on your **dashboard**. It opens with totals (organizations, workspaces, active tasks, evidence, memory cards), then an overview of every workspace you can open: a donut of where the evidence is, and a bar chart of what was stored on each of the last 30 days beside the same days of the 30 before. A menu at the top right of each chart changes what it shows (the trend: *Files stored* or *Data stored*). A workspace with under 5% of the evidence is counted in *Other*, and choosing *Other* opens a menu with the workspaces in it and their share. The menu at the top right of the donut's card charts the workspaces by *Number of artifacts* or by *Workspace size*. Choosing a workspace in the donut's list brings its slice forward and narrows the trend to that workspace; choosing it again goes back to all. Under the charts, cards count your files by type and by review status (**Code** is every code file, uploaded or in a linked repository; the **i** button says what is left out), your code files by language, and your action items: overdue, blocked, done in the last 30 days, and the open and in-progress ones by priority. A last card shows the share of files indexed for search. Then comes your work: the tasks assigned to you and the files you own that need review. Your organizations and their workspaces are in the menu and on the **Organizations** page; **Search all workspaces** is at the top right.

An invitation link works once, only for your email address, for 7 days. When you change your email address in Profile, a link goes to the new address and your old address stays until you open it; a notice goes to the old one.

### Your account

| Where | What you can do |
|---|---|
| **Profile** | Add a picture, change your name, time zone or password, see a 365-day activity calendar and the tasks assigned to you. Your time zone is taken from your browser when you sign in, until you choose one under *Personal details* |
| **Your data** | **Download my data** saves one file with what the server holds about you: your account details, signed-in devices, API tokens by name (never the secret), the tasks you made or hold, your comments, your chats with CAIRN (the newest 5,000 exchanges; the file says when older ones were left out) and what it remembers about you. It holds nothing of other people's and no files. No administrator is needed |
| **Notifications** | See "task assigned to you" and "you were mentioned". Choose per kind whether you want them in the app, by email, both or neither, and whether to get one **daily digest** email |
| **API tokens** | Create keys for scripts and CI, read-only or read-and-write, shown once, expiring in 7 to 365 days, revocable any time |
| **Theme** | Light or dark |
| **Sign out everywhere** | Ends your session on every device |
| **Limits** | Names and titles are counted in characters, not bytes, so a title in Arabic or Chinese has the room of one in English: 120 characters for a name, 180 for a task title, 5,000 for a comment. Line breaks and invisible direction marks are refused in titles |

### Move around fast

- **Ctrl K** (or **⌘ K**) opens the **command palette**: jump to any workspace, section, file or memory card, or hand your text to the assistant. Before you type, it lists the last workspace pages you opened (from it or by clicking), the page you are on left out, so **Ctrl K** then **Enter** goes back to the page before, and **New note** starts a note in the workspace you are in.
- On **Tasks**, **Evidence**, **Memory** and **Projects**, **/** searches the list and **N** starts a new item.
- A workspace's settings are one list, one subject per screen: General (name, icon, color), template, repositories, connectors, webhooks, chat, publications, index exclusions, search language and the rest of the data screens, then the **Danger zone**. Settings open on **General**, in a workspace, an organization and System; in System, *Find a setting* stays beside the title on every screen and lists the matching settings by name under the field. What is there to read has a tab of its own instead: *Users*, *Usage*, *Logs* and *Audit trail* in System, and *Activity* in CAIRN administration. Everything about AI is in **CAIRN administration**: a workspace's models, AI policy, use and daily limit under *Workspaces* (for its owners and administrators), an organization's under *Organizations*. Each person sees only what they may change.
- Each settings area is opened from where it belongs: your profile from the user menu, a workspace from its *Settings* tab, an organization from *Administration*, and CAIRN and the server from the sidebar.
- The rail lists your workspaces, each with its organization's icon and name under it. Once you have more than eight, a **Filter workspaces** field at the top finds one by a few letters of its name, and the funnel button beside it keeps one organization and sorts by name or organization.
- A workspace's sections are in five groups along the top: **Overview**, **Files** (Evidence, Documents, Repositories), **Knowledge** (Memory, Decisions, Map, Review), **Work** (Tasks, Projects) and **Insights** (Health, Retrieval). A workspace's *Overview* shows how its evidence divides beside how much was added lately, in one card as on the dashboard; parts under 5% are gathered in *Other*, which opens a list of them. The **Evidence** ledger is laid out as a file browser: back, forward, reload, the folder path and search on one line; *New folder*, *Add note*, *Upload*, *Select files*, *Filters*, *Sort* and *View* (grid, tiles or list) on the next. The note and the upload each open in a dialog. A file, task, project or memory card page shows where it sits above its title (Organization › Workspace › Section › the page), and each part opens its page. A group opens on its first section and shows its sections in a smaller row under it, or, with **Tab menus** ticked in the account menu, in a menu on the tab itself, beside the name of the open one; the number of items waiting for your review shows on Knowledge and on Review. Every section keeps its address.
- Workspace owners and administrators can give a workspace its own **icon** and **main color** in *Settings › General*; the color shows on the workspace's tabs and highlights for everyone. *People & activity* (which opens a row with *People* and *Activity*) and *Settings* sit at the right end of the workspace's tabs, after the word *Admin*, as an organization's *Settings* does. Everything a workspace sets about AI is in *CAIRN administration › Workspaces*. The owner finds renaming, archiving (read-only until restored), full cleanup (empties the workspace and keeps it; export first, as it cannot be undone), handing over and deleting in its *Danger zone*; each of the last four waits until you type `organization/workspace`.
- The left rail lists your **workspaces** (ten, then **Show more**; click the heading to fold the list). **Organizations**, above **System** at the bottom of the rail, opens the page that lists every organization you belong to (`/orgs`). The **+** button in the top bar creates a **new workspace** or a **new organization**.
- Everything works from the keyboard, in light and dark themes, down to phone width.
- **If a page stops working**, a panel takes its place and the menu keeps working: **Try again** loads the page afresh, **Go to the dashboard** leaves it, and **Copy details** copies the message, the page, the version and the time to send to your administrator. If RepoMemo was updated while the page was open, the panel says so and offers **Reload**.

---

### Search from any page

**Ctrl+Shift+F** (**Cmd+Shift+F** on a Mac) opens the search over every workspace on top of the page you are on. **Escape** closes it and leaves the page as it was.

## 3a. Five workflows to learn first

Each workflow says **who can do it**, the steps, and **what you should see** when it worked. They build on each other: a workspace, evidence in it, its index, a review of what the index found, and the memory you keep.

### Workflow 1: create a workspace

**Who:** an organization owner or admin. Members and viewers cannot create workspaces; ask one of them.

1. Open the **Organizations** page and pick the organization.
2. Choose **New workspace** from the **+** menu in the top bar, give it a name and, if the form offers them, a [template](#templates-a-workspace-shaped-to-its-job). *General* changes nothing.
3. Open it.

**Expected:** the workspace opens on its Overview (or the template's first tab), empty apart from the template's starter folders. You are its owner. Nothing is sent to any AI provider.

### Workflow 2: add evidence

**Who:** members, admins and owners. Viewers can read but not add.

1. Open **Evidence**, then a folder (or create one).
2. Write a note, or upload files or a whole folder (up to 10 MiB per file), or have an admin [link a repository](#repositories-code-that-stays-current).
3. Wait a moment. Nothing needs pressing: indexing starts on its own.

**Expected:** the new items appear in the folder list with their type and size. A file uploaded twice is stored once. A file over the limit or of an unsupported kind is refused with a message naming the reason.

### Two people editing one card

When you save a memory card that someone else saved after you opened it, RepoMemo refuses the save and keeps your text in the form. You can use their version or keep yours and save over it; both stay in the revision history. Replacing an uploaded file that changed after you opened it is refused the same way.

### Memory card history

Every save of a memory card is kept as a numbered revision with who saved it and the citations it had. **Nothing is trimmed:** revisions are kept for as long as the card exists (a deleted card's history stays in the trash for 30 days). A long history is shown 50 revisions at a time; *Show earlier revisions* loads the next page. Open a card and use **Revision history** to see *What changed*, *Compare with current* or *Restore*. A restore adds a new revision, so nothing is lost; a cited source that has since been deleted is named and left out. Each revision also remembers what its citations said: history shows whether a cited file is *as cited*, *changed since*, *no longer exists* or has *no recorded content*, and **Sources** then **View cited text** displays the text that revision cited when it is still kept, or says why it cannot be shown. Editing or restoring a card never makes a changed source look current; to confirm a source again after it changed, remove the citation and cite it again.

### My work

**Notifications** opens with **My work**: tasks assigned to you and files you own that need review, from every workspace you can open, with the overdue count. Your notifications, including unread mentions, follow below. An icon on each line says what kind it is (task, due date, review, approval, mention, comment). Choosing a line opens where it is handled. Work in a workspace you no longer belong to does not appear and is not counted.

### Getting started in a new workspace

The Overview has a **Getting started** button at its top right; it opens a checklist: add evidence, make it searchable, save a memory card that cites it and (optionally) bring in a teammate. A step is checked when the thing exists in the workspace, so it works without an AI provider or mail. Once every step is done, **Hide, all done** hides the button for you only.

### Recovering an unsaved edit

If a memory card edit is interrupted (a reload, a failed save), the card offers **Continue editing** or **Discard it** the next time you open it, and the note you were writing in Evidence is refilled. The draft stays in that browser tab only, is never saved for you, and is removed when you sign out, switch server or close the tab. Cited evidence is not part of a draft.

### Reviewers and review dates

Open a file or a memory card and use **Reviewer** to say who is accountable for checking it and when it is next due. **Mark reviewed** records the review and sets the next date. In **Review**, each item says why it is there (marked, evidence changed, or overdue) and who its reviewer is. If a reviewer leaves the workspace the item says so, and someone else should be chosen. Items assigned to you and past due also appear in **My work**.

### Review reminders

When a review you are accountable for is past its date, RepoMemo reminds you once a week for that item: in your inbox, by mail, or both, as you set under **Profile › Notifications › A review assigned to you is overdue** (the daily digest also lists unread inbox notices). A review is due from midnight UTC on its date. Snoozing the item in **Review** pauses its reminders; moving the date starts them again. Without a mail server you still get the inbox reminder.

### Approving a memory card

On a memory card, **Approval** shows whether the current revision is approved. A reviewer reads the card and chooses **Approve revision N**; if anyone edits the card afterwards, the new revision is not approved until it is approved again. Workspace owners and administrators can **Require independent review**, so the person who made a revision cannot approve it. Decisions, including withdrawals, stay listed with their author.

### Why a memory card needs review

A card that needs review now shows **What changed** (when a cited file was deleted, the card still names it, and the way out is to remove the citation or edit the card): the earlier and current text of a cited file when an earlier version is kept, or the reason it cannot be shown. From there you can open the file or remove a citation that no longer holds; the card keeps a revision of the change.

### Workflow 3: understand the index state

**Who:** everyone who can read the workspace.

Open a file. Its header shows one of three states:

| State | Meaning | What to do |
|---|---|---|
| **Indexing…** | The text is being read and split into passages | Wait; progress also shows on the Overview and arrives live |
| **Indexed** | It is searchable by keyword, and by meaning if an embedding provider is set up | Search for a word from the file |
| **Not indexed** | Indexing failed or stalled; the reason is shown on hover | Re-upload a clean copy, or ask an admin to look at *Jobs*; health checks list the file |
| **Read in part** | The file is searchable, but a limit or a page without text kept some of it out; its page says what | Split a very large workbook, or have whoever runs the server turn on text recognition for scans, then index the file again |

The **Map** shows the same states for the whole workspace: how many files are stored, indexed, split into passages and searchable by meaning.

**Expected:** within seconds for a note and within a minute or two for a large file, the state becomes **Indexed**. Images are described by an AI provider, so without one they stay without a searchable description.

### Workflow 4: review sources

**Who:** members and above change an item's status; viewers can only read it. Acting on health findings needs an admin or owner.

1. Open **Review**. It lists files marked *needs review*, memory cards gone stale and open health findings, each with its reason.
2. Open an item. Read the evidence, then mark it **verified**, **outdated** or **superseded**, edit it, make a task, or **snooze** it.
3. Add an **owner** or a review note if someone else must decide.

**Expected:** a resolved item leaves your list and the count on the Review tab. Search ranks *verified* evidence higher and leaves *outdated* and *superseded* items out by default. Every status change is kept in the item's history.

### Workflow 5: save memory

**Who:** members and above write cards; everyone can read and search them.

1. Find the answer: open the evidence, or use **Retrieval** and **Ask** (see [Finding answers](#6-finding-answers)).
2. Choose **Save as memory** on an answer, or create a card in **Memory** and write it in Markdown.
3. Link the evidence the card relies on.

**Expected:** the card appears in **Memory** and in search, shows its linked evidence and line ranges, and can be exported as Markdown. If that evidence later changes or goes away, the card is flagged **Needs review** and appears in the Review queue.

**What is stored and what is generated:** your notes, files and cards are stored text. An Ask answer is generated by an AI provider from the passages it was given; it is labelled and carries numbered citations, so check the cited lines before keeping it as a card.

---

## 4. Your workspace at a glance

A workspace is one body of knowledge: a project, a service, a team's runbooks. It has these sections:

| Section | What it's for |
|---|---|
| **Overview** | A live "pulse": how much is indexed, what's fresh, tasks at risk, charts (the evidence divided by type, size or language, and what was stored lately), plus an optional AI briefing for newcomers |
| **Evidence** | Everything you've stored, in folders |
| **Documents** | The same, filtered to Word, Excel, PowerPoint, PDF and email |
| **Repositories** | Linked git repositories and their files |
| **Retrieval** | Search and "Ask your evidence" |
| **Map** | How your knowledge connects |
| **Health** | What has drifted or broken |
| **Review** | One list of everything waiting for a person |
| **Memory** | Your team's memory cards |
| **Projects** | A tab and a page for each project: owner, goal, status and target date, archive (with Undo) and restore |
| **Tasks** | A page of the workspace's tasks at a time (a due date is a day: it shows as the day you chose in any time zone, and the list asks before it overwrites a colleague's newer change), filtered by status, priority, assignee or words in the title and sorted by priority, due date, last update or number. The filters and the page are kept in the address, so a reload or a shared link shows the same page |
| **Task board** (columns) | Choose *Board* in *Show tasks as* on the Tasks tab. The board shows the same filtered work as the list, with one column for each state (Open, In progress, Blocked, Done and any named state). Move a card with the keyboard or the mouse: the move is saved like any other change, and if it is refused (someone else changed the task, or you may not edit it) the card goes back and the reason is shown |
| **Recurring tasks** | A task that comes back daily, weekly or monthly, from a start date you choose (the monthly day is 1 to 28). The schedule shows its next dates before it runs, and each occurrence makes one task however often the server restarts. If days were missed, the newest is made once (or none, as you chose) and the rest are marked skipped; pausing makes nothing and makes nothing up; stopping ends it and keeps every task and the record of each occurrence. A day begins at midnight in the time zone of whoever set the schedule up |
| **Due reminders** | When a task assigned to you falls due, and again when it is overdue, you get one notice in your inbox (and by mail, or in the daily digest, as you chose in your profile under Notifications). Days are counted in your time zone (Profile › *Personal details*; UTC while you have none): a task due on a date is due from the start of that day and overdue from the start of the next, and a due time is told in your zone. My work counts overdue tasks the same way; the workspace figures count days in UTC. Finished tasks send nothing, and moving the due date sends one new reminder |
| **Changing many tasks** | Select tasks and give them an assignee, add or remove labels, or take them out of their milestone (putting them in one comes with the milestone screen). Tick tasks in the Tasks list, then **Preview** and **Apply**. You see a **preview** first: which tasks would change, which would not and why. Each task is checked on its own (a task someone changed meanwhile, or that is in another project, is refused and left as it was), the others still change, and the refused ones stay selected |
| **Task import and export** | Export the tasks you are looking at as a CSV that a spreadsheet opens safely (a cell that looks like a formula is kept as text). To bring tasks from another tool, upload its CSV and match its columns to the task's fields; you see a **preview** that explains every row (a missing title, a person who is not a member, a date that is not a date) before anything is written. One bad row stops the import unless you choose to skip it, and sending the same file again never creates a task twice |
| **Task list and views** | The task list is read a page at a time and filtered by project, milestone, assignee, priority, status, label, due date or words in the title. Save a filter as a **view** (**Save as view** above the filters; pick one from the *Task view* menu): it is private to you until you share it (**Share**), it keeps only the filters (so **me** means whoever opens it), and it always shows what the person opening it may see. Its link keeps the view. For a view of your own you can also **Rename** it, **Use these filters** (replace its filters with the ones on screen) and **Delete** it; a view someone shared shows a line saying who shared it, and you can save it as your own to change it |
| **Workflow** | Besides Open, In progress, Blocked and Done, an administrator can add named task states (Review, Waiting...), each mapped to one of those four. Existing tasks keep their state. Removing a state that holds tasks asks where they go, and reports always count by the four. Administrators manage them under **Workflow states** on the Tasks tab (reordering is not offered), and a task's page offers every state |
| **Labels** | The workspace's own names for kinds of work (Bug, Docs, ...), each with a colour from a set that stays readable, always shown with its name. Anyone who can edit adds a label to a task; renaming one or merging two keeps every task's label (only an administrator merges or deletes). Manage them under **Labels** at the top of the Tasks tab, tick a task's labels on its page, and filter the tasks by a label. A label never decides who can see a task |
| **Blockers** | A task can be blocked by other tasks of the workspace. It says in words what is blocking it, and the explanation changes when a blocker is done, but the blocked task is never completed for you. A task cannot block itself or form a loop: on its page the refusal says why. A blocked task says so in the list and on its page |
| **Sub-tasks** | A task can have sub-tasks (up to five levels). Unlike a checklist step, a sub-task has its own owner, status and discussion. Finishing the parent does not finish or hide its sub-tasks: the parent keeps showing how many are still open. Everything stays in one workspace, and a task cannot be placed under its own sub-task (**Sub-tasks and blockers** on the task page) |
| **Project updates** | A status update is written by a person: they choose **on track**, **at risk** or **blocked**, say what changed and why they chose it, and link the milestones, blockers and evidence behind it. The product offers counts to start from and never picks the health. Readers see who wrote it, the counts as they were, what differs from the update before, and whether a linked item still exists. An update is not edited; its author or an administrator can retract it, and it stays on record |
| **Milestones** | Inside a project, a named, dated group of its tasks. It shows how many tasks are done, how many remain and how many are overdue, and says in words what it is counting; it completes by itself when all its tasks are done, or when a person marks it complete. Moving its date never changes a task's own date. Milestones are managed on the project page (putting a task into one is still done through the [API](API.md#4a-projects-07)) |
| **People** | Members, invitations and the activity feed *(admins)* |
| **Settings** | Repositories, webhooks, Slack digests, imports, template, export, rename, delete *(admins)* |

**CAIRN**, the assistant, is always at the bottom right of the screen: the button opens a chat above it, in the workspace you are on or the one you last worked in, without leaving the page. The button again, or a click outside, closes it and keeps the chat. The panel’s header changes workspace, and its clock and + buttons list that workspace’s chats and start a new one. **Open in CAIRN** in that panel continues the chat on its own page (`/cairn`), with your chats from every workspace in the sidebar.

A workspace with no AI model for you is **read-only** in CAIRN: it is marked so, its chats stay readable, and nothing can be asked until a model is set up.

**CAIRN sets itself up in each workspace.** The first time anyone opens CAIRN in a workspace that has a text model, CAIRN reads the workspace (its folders, the notes and documents your team wrote, its memory cards and playbooks, and what changed lately) and writes a short brief of it: what the workspace is for, how it is laid out, which artifacts matter, what the team has been working on and the words a newcomer would need. While it does, the page says *CAIRN is setting up…* and the message box is not offered. It never reads closed folders, issues, pull requests or mails, chats or anyone's personal memory, and the brief names no one. An owner or admin of the workspace then reads the brief (**Review the brief**, where the message box would be, or the **Setup** tab of CAIRN's administration), corrects or removes what is wrong and approves it; until they do, people see that CAIRN is waiting for an administrator. Once approved, CAIRN reads the brief at the start of every chat as background, never as a source. After an upgrade, CAIRN stays closed in each workspace until its brief is approved. A brief is not renewed on its own: the Setup tab says how many changes the workspace has had since it was approved, and **Refresh brief** writes a new one for you to review. CAIRN keeps answering from the approved brief until you approve the new one, and rejecting it changes nothing.

### Templates: a workspace shaped to its job

When a workspace is created, you can pick a **template**. A template doesn't add anything and never changes who can see what. It arranges the workspace for a purpose: the right tabs first, friendlier names, starter folders, the right overview cards, and search tuned to what matters.

| Template | Best for | Starts with folders |
|---|---|---|
| **General** | RepoMemo as it always was | none |
| **Software engineering** | Code, repositories, design notes | Architecture, Decisions, Runbooks |
| **Operations and incidents** | Runbooks, incidents, on-call | Runbooks, Incidents, Postmortems, On-call |
| **Product and decisions** | Specs, research, meeting notes | Decisions, Specs, Research, Meeting notes |
| **Knowledge base** | Policies, contracts, reports | Policies, Contracts, Reports, Archive |

For example, an *Operations* workspace opens on the Review queue, calls Tasks "Actions" and Memory "Lessons", favours recent runbooks in search, and flags runbooks nobody has touched in 90 days. Admins can switch templates in **Settings › Template** after seeing a preview, and nothing stored is moved or deleted.

**Your organization's own templates.** An organization owner or administrator can save templates for the whole organization (**Organization settings › Organization templates**): paste a template file (a workspace's setup can be exported as one in **Settings › Template**) and save it. Each save is the next **version**, with a note for the history, and the earlier versions stay readable. A saved template is offered at once, with no restart, but **only to workspaces of that organization**: other organizations neither see nor can adopt it. A workspace previews it and adopts it from **Settings › Template**, like any other. A template never changes who can see or do anything and never moves or removes content; saving a newer version updates how the workspaces that use it look, and each keeps its own adjustments (starter folders are made only when a workspace is created).

---

If the network drops, the server stops answering or your session ends while you work, a screen says which and what to do. What was on the page is still there when the connection returns.

## 5. Adding evidence

Anything you store is called **evidence**. Writers can add it three ways:

| How | What happens |
|---|---|
| **Write a note** | Rich text (headings, lists, code, links) saved as Markdown, filed in the open folder |
| **Upload files or a whole folder** | Up to 10 MiB per file. Folder structure is recreated; `.git`, `node_modules` and build folders are skipped. The same file uploaded twice is stored once |
| **Link a git repository** | See below: the whole codebase stays in step with its branch |
| **Link a folder** *(admins)* | See below: a folder already on the server is read where it is, with nothing to upload |

**Supported:** Markdown, text, code and config files, Word, Excel, PowerPoint, PDF, OneNote, Outlook emails, images, OpenDocument text, slides and sheets (`odt`, `odp`, `ods`), rich text (`rtf`), EPUB books, Jupyter notebooks (`ipynb`), logs (`log`), XML, saved web pages (`html`), reStructuredText, AsciiDoc, Org and LaTeX (`rst`, `adoc`, `org`, `tex`), subtitles (`srt`, `vtt`), calendars and contacts (`ics`, `vcf`), JSON Lines (`jsonl`), diagrams (`drawio`, `mmd`, `puml`), mailboxes (`mbox`, `pst`: each message becomes a file of its own, up to 5,000), and tables in CSV or TSV. A result in a OneNote section names its page. **A ZIP archive** chosen or dropped in Evidence is unpacked in the browser: its files are uploaded into a folder of its name, each within the usual limits, up to 5,000 files and 500 MB. A file that opens only with a password is kept, and its page asks for a copy without one. **Words in a scan:** a server with Tesseract reads the pages of a scanned PDF and the text in a screenshot, in the languages picked in **Settings > Data > Scans** (with none picked, up to three that the server has). Without it, a scan is kept and previewed, but a search does not find its words. Text that was recognised says so in results, citations and on the file's page, with how sure the program was; nobody but a person marks such a file as verified. **With a vision model of Claude or GPT** (V0.13.48), a scanned PDF is sent to it, up to 22 MB, and what it reads is searchable page by page; check it against the scan before you rely on it. To make one findable, add a memory card that quotes what matters and cites the file, or paste the text as a note. **Images need no AI provider to be kept:** a screenshot is stored, previewed and found by its name and path, and the page says so ("Searchable by its name and path only"). What the picture shows, beyond its words, becomes searchable only when an administrator adds an image-capable AI provider, which describes it; the page then says the description is generated and should be checked against the image.

Organize with **nested folders** (up to 5 levels). **Move** on a folder shows what the move will do before you confirm: where the folder ends up, how many files and folders are inside, how many memory cards cite those files and how many comments are on them (they all stay attached, because a move changes only the folder's place and files keep their identity), or the reason the move is refused (into itself or a folder inside it, nesting too deep, a name already used there). You can open office files and PDFs right in the browser; where the admin has turned on previews, Word, Excel and PowerPoint show exactly as laid out, and **Open in Office** opens them in the desktop app.

### Indexing is automatic

You never press an "index" button. Right after you save, RepoMemo reads the text, splits it into passages that remember their line numbers, extracts functions and classes from code, and makes everything searchable. The ledger shows *Indexing…* then *Indexed*. Code in TypeScript, JavaScript, Python, Rust, Go, Java, C# and PHP is split along its structure, so a function is never cut in half.

### Linked folders: files read where they are

When the files are already on the server, an admin presses **Link folder** in Evidence and gives the folder's path. RepoMemo reads what is there and **never changes, renames or deletes anything in it**.

- **Check folder** says how many files will be read before anything is linked. A folder that is a git checkout, or is inside one, is offered as a repository instead; checkouts further down are listed, each to be linked on its own.
- Everything RepoMemo reads is taken, images included, up to 10 MiB a file. Left out: other types, larger files, hidden, dependency and build folders, links, and files that look like secrets (`.env`, private keys, certificates with their keys, password databases). The folder's top says how many were left out and why.
- The folder is a card marked **Linked** in the ledger. Open it to browse its folders and files; search there looks below the open folder. Nothing inside can be added, edited, moved or deleted: change the files on disk.
- It is synced when you choose **Sync now** and on the same schedule as repositories. A changed file is updated, a new one appears, a deleted one leaves search. A folder that cannot be found or read keeps what was indexed and says why.
- **Unlink** removes what RepoMemo indexed, comments on those files included. The folder on disk stays as it is.
- The same rules as for linking a local repository decide which folders and who: the server's allowed folders and *Who can link a local repository*. A folder of more than 20,000 files is refused, and so is the server's own data folder. RepoMemo keeps its own copy of each file it reads, so a large folder takes disk space.

### Repositories: code that stays current

Instead of uploading code file by file, an admin **links a repository** once (**Settings › Repositories**), and RepoMemo keeps the workspace in step with its branch.

```mermaid
flowchart LR
    R["Git repository<br/>local folder or remote"] -->|"check access"| L["Link it"]
    L --> S["Sync committed files"]
    S --> I["Indexed and searchable"]
    R -.->|"new commits<br/>every few minutes, or webhook"| S
```

- Only **committed** files are read. Not uncommitted edits, ignored files or build output.
- An **edited** file is updated in place, keeping its comments and tasks. A **renamed** file keeps its identity. A **deleted** file leaves search but stays readable for cards and comments that cite it, marked outdated.
- You can **include or exclude** paths such as `docs/**` or `src/`.
- Remote repositories work over `https` (with a token) or `ssh` (with a deploy key). A push **webhook** from GitHub, GitLab or any sender makes a sync happen within seconds; the webhook's dialog lists the **recent calls** with what became of each (and why when no sync was queued), and **Send again** asks for the sync once more, for instance after a pause is over. Connectors have the same list.
- Each repository is also **one evidence item** with a no-AI overview (languages, key files, README, recent commits) and an **AI summary** written only when someone asks: **Summarize with CAIRN** on the repository page writes it in a chat, and it is saved on the page when you confirm.
- A file's page shows its **last author and date** and its `CODEOWNERS`. An owner written as an email address that belongs to a member of the workspace shows as that member, with an **Ask to review** button that gives them a task for the file; `@handles` and teams stay plain hints.

### Issues and pull requests

Admins can connect **GitHub**, **GitLab** (including self-hosted) and **Jira Cloud** so that **issues and pull/merge requests**, with their comments, reviews and commits, become searchable evidence. Files, symbols and commits they mention link both ways, so a file shows the issues that name it. So do the other issues and pull requests an item refers to (`#12` for the same repository, `owner/repo#12` for another connected one, `!12` for a GitLab merge request, or the item's address): a pull request that says "Fixes #12" is listed on issue 12 and links to it. A pull request's page says who approved it and who asked for changes.

Before anything is imported, **Check access** shows what the connection copies (issues and requests with their discussion), what it never copies (the token, code, wikis, attachments; nothing is written back to the tracker) and **who can read the copy**: everyone who can read the workspace. You must tick that you approve sharing it with them before **Connect and sync** is available. If the tracker later stops answering for the repository (the token is refused, the access is removed or the repository is gone), the copied items are **held back**: they leave search, Ask, the file list and exports, and the connector shows *Held back* with the reason. Nothing is deleted. A single refused answer is not enough: the server asks once more first. Each connector says how current its copy is: **Complete**, **Partial** (the last sync stopped at its limit or could not index some items, and the next one carries on), **Stale** (no sync has finished for over a day), **Paused**, **Held back** or **Sync failed**, with the last successful sync, the point the next sync resumes from, a plain next step for a failure (replace the token, wait, check the address) and a list of what is not copied. A sync that fails halfway keeps what it stored and resumes after it; a retry never stores an item twice. Once the access is back, an administrator chooses **Release**, which checks the access again before the items are served. The server notices at its next check of the tracker, which is every five minutes unless the operator changed `REPOMEMO_REPO_POLL_SECONDS`. A source that hides some items from some people (a GitLab project with confidential issues) is refused, because the copy would show them to everyone.

For **Jira Cloud**, give the project's address (`https://acme.atlassian.net/browse/APP`) and the account's email and API token as `email:token`; the operator adds the site (`acme.atlassian.net`) to the allowed hosts. **Check access** is a dry run: it shows the project, whether the account may browse it, whether it uses security levels and what would be copied, using only read requests. A sync that is interrupted resumes after the last stored page, and an issue is kept by Jira's own id, so a renamed issue is not stored twice. **Jira stays the authority:** an edit in Jira (its text, status, assignee) replaces the copy at the next sync, an issue Jira deleted, moved away or gave a security level is **taken out of the evidence** (a sync that read the whole project is what tells), and nothing you do in RepoMemo is sent to Jira. A rate limit pauses the connector with its end shown, a repeated page stops the sync with a message, and a project the account can no longer reach holds the copy back.

### Moving a workspace with its connections and publications

A workspace archive (format 5) records where tracker items came from (the tracker, its address and each item's state) so attribution survives a move, and the history of what was published. **Nothing comes back live:** no credential, webhook secret or sync is carried, so a tracker connection comes back as a set of files that say where they were imported from and must be connected again by an administrator; outbound webhooks and chat destinations are not in an archive, so nothing is sent after an import; a snapshot comes back **withdrawn** under a new address and is public only after an administrator previews and publishes it again. Older archives import as before, and a server older than this one refuses a format 5 archive and says to update first.

### Public snapshots

Publish a snapshot of a text or Markdown file from the file's own page. Anyone can read a published page, with no account. It needs the operator to turn publishing on.

When the operator has turned on `REPOMEMO_PUBLIC_PUBLISHING`, an administrator can publish a **snapshot** of a text or Markdown file (**API**: `POST /v1/artifacts/{id}/publication-preview`, then `POST /v1/artifacts/{id}/publication` with the preview's `review_token`; on screen: **Publish a snapshot** on the file's page and **Settings › Publications**). The preview shows exactly the text that would be public and what was taken out: images, raw HTML, email addresses and every link that is not a plain `https` address (its text is kept). Publishing records only that text, under a title and an address that says nothing about the workspace or the file; if the file changed since the preview the request is refused and you preview again. The snapshot is a copy: changing or deleting the original does not change it. Comments, citations, attachments, people and file paths are never part of it, and an item mirrored from a tracker cannot be published. **Controls:** `GET /v1/publications/{id}/public-preview` shows exactly what a reader is served now (nothing once it is withdrawn or stale) and how long a shared cache may keep it (60 seconds); `POST .../withdraw` stops serving it and keeps the record; `POST .../republish` with a fresh preview token replaces the text with the original as it is now and makes it live again. The publications list says whether the original is `current`, has changed (`original_changed`, publish again to update) or is gone (`source_removed`); the snapshot never changes by itself. If a source loses access, snapshots made from it become **stale** and stop being served until you publish again. **Reading:** anyone can open `/public` (an index of live snapshots with a search box), `/public/p/{address}` (one page) and `/public/search?q=`, with no account and no cookie. The pages are plain, responsive HTML made of the snapshot text with every character escaped; they work on a phone and in dark mode. A page that is withdrawn, stale, unknown or malformed is the same plain `404`, so nobody can tell whether it ever existed; search and the index list live snapshots only, so counts and results reveal nothing private. Each address is limited to 120 requests a minute, and a shared cache may keep a page for at most a minute, so a withdrawal is seen everywhere within about that time.

### Reporting a wrong answer

When an answer is wrong or out of date, **report it with a correction** (`POST /v1/workspaces/{id}/search-feedback` with the kind `wrong_answer`, the question, what was wrong and the file it relied on; in CAIRN, say so in the chat, for example “that was wrong, the limit is 50”). The workspace's owners see it with the other requests for better evidence, and a **verified** file the answer relied on goes back to *needs review* so its reviewers look at it. Ask only reads your files: a file that contains an instruction is not obeyed, and Ask can take no action. See [Search and Ask](SEARCH_AND_ASK.md#answer-quality-08) for the evaluation set that checks this.

### Importing a Markdown directory

Bring a folder of notes (Markdown and text, plus png, jpg, gif, webp and pdf) or an unzipped Confluence HTML export in. The preview comes first and writes nothing. Sending the same folder again updates its files instead of duplicating them.

To bring a wiki or a folder of notes in, send its files to `POST /v1/workspaces/{id}/imports/directory` (**Settings › Import**, or the **API**): each file's relative `path` and its `text` (Markdown and text) or `base64` (png, jpg, gif, webp and pdf), under a name of your choice for the import (`source_key`). **A dry run is the default** and writes nothing: it says, for every file, whether it would be created, replaced or left as it is, what is wrong with it, and how its links resolve. Folders become folders. A relative link to another file of the import is rewritten to that file's address in the app, so it keeps working; a link to something that is not in the import, one that climbs out of the directory and a `[[wiki link]]` are reported and left as written. An absolute path, one that climbs out, a hidden file, a backslash or an unsupported type is reported and never written. With `dry_run: false` one problem refuses everything unless you ask for `skip_invalid`, which imports the rest. **Send the same directory again** and nothing is made twice: unchanged files are skipped, a changed file is replaced in place (same file, same comments, the earlier text kept as a version), and an import that was interrupted carries on from the files already done. Up to 500 files and 25 MiB at a time; images and PDFs are stored but not read for text.

### Importing a Confluence space

A space exported from Confluence **as HTML** (Space settings, Export space, HTML) can be sent to `POST /v1/workspaces/{id}/imports/confluence` (**Settings › Import**, or the **API**) as its files: the pages (`Title_12345.html`), `index.html`, the `attachments/` folder and any others. Each page becomes a Markdown file in folders that follow the page tree, with a line saying which space and page it came from; headings, paragraphs, lists, links, images, code, quotes and simple tables carry over, and links between pages and to attachments keep working. It goes through the same **dry run first**, link mapping and no-duplicates rules as a directory import. The report also says what did not translate: **macros** that did not become plain content (by name) and the style and script files that were left out. **An HTML export carries no page restrictions**, so every page becomes readable by everyone who can read the workspace: committing needs `acknowledge_restrictions: true` as your statement that this is right, and a space with restricted pages should be moved by hand or kept out. The XML export and the Confluence Cloud site export are not understood.

### Digests in Slack

Send a daily digest to a Slack channel. A digest is a count and a link, such as “3 items are due for review”: no title, no excerpt, no name. Each goes to a channel at most once a day, and nothing is sent when there is nothing to report.

An administrator can send a daily **digest** to a Slack channel (**API**: `/v1/workspaces/{id}/chat-destinations`; **Settings › Chat**). The channel's address is a Slack incoming-webhook address; the server's operator must have added `hooks.slack.com` to `REPOMEMO_OUTBOUND_HOSTS`, and the server needs `REPOMEMO_PUBLIC_URL` so a digest can carry a link. A digest is **a count and a link**, such as "3 items are due for review. Sign in to see them: …": no title, no excerpt, no name. Someone who is not a member of the workspace reaches the sign-in page, not content. Two digests exist, *review* (items past their review date) and *projects* (open tasks past their due date). Each goes to a channel at most once a day, nothing is sent when there is nothing to report, and a failed call is retried at the next pass without ever sending twice. The address is kept sealed and never shown again. **Turn it off or remove it** and nothing more is sent; *test* sends a message with no workspace content. Microsoft Teams is not offered: it was deferred because no pilot needed it. Slack channels through an incoming webhook are the only delivery mode (no direct messages, threads or replies).

### Following up a tracker issue

A mirrored issue or pull request belongs to the tracker; the work you do about it belongs to you. **Make a follow-up** (`POST /v1/artifacts/{id}/follow-up`; on the item's page: **Follow-ups**) creates a normal task that cites the item, with its own assignee, status, priority and project, and refuses a second open one for the same item unless you ask for another. A task's citations show the tracker's state of the item **as the tracker's** (open, closed or merged, the link and when the tracker last changed it), and an item's page lists the tasks and projects that follow it up, so you can go both ways. Finishing the task never changes the issue, and a change in the tracker never changes the task. If the source loses access and its items are held back, the links show nothing of them.

### Outbound webhooks

Send signed events to a system of your own. Events carry identifiers and counts, never titles or text. A failed delivery is retried after 30 seconds, 2 minutes, 10 minutes and 1 hour, then given up.

An administrator can send signed events to a system of their own (**Settings › Webhooks**; API: `/v1/workspaces/{id}/outbound-endpoints`). It is **off** until the server's operator names the allowed hosts (`REPOMEMO_OUTBOUND_HOSTS`). An endpoint has an address on that list, the events it wants (each is described, with an example, in [Webhook events](WEBHOOK_EVENTS.md)) and a signing secret that is shown once. Events carry identifiers and counts, never titles or text. Each event has one id, repeated on every retry, so a receiver can drop a duplicate. A failed delivery is retried after 30 seconds, 2 minutes, 10 minutes and 1 hour and then given up; the delivery list shows each attempt. Turning an endpoint off, or the operator removing its host, stops everything still queued for it.

### What kind of file it is

RepoMemo tells decisions, runbooks, incident reports and API descriptions apart from other files: by a `type:` line in a file's front matter, by its folder (`adr/`, `decisions/`, `runbooks/`, `postmortems/`, `incidents/`), by its name (`0007-use-sqlite.md`, `openapi.yaml`) or by a title starting with ADR, RFC or Postmortem. A file's page says its **Kind** and why. If you can edit the workspace you can change it there, and your choice stays.

Mails of one thread show once in a search, and the page of each lists the whole **Thread** in the order it was sent. The attachments of a mail you upload become files of their own, linked both ways.

A file that says who wrote it and when (Word, Excel, PowerPoint and PDF properties, a mail's headers, or Markdown front matter) shows that on its page, and search can be narrowed by **Written by** and by the document's own date. An author is the name in the file, not a RepoMemo account.

Filters can be typed in the search box: `type:code`, `lang:rust`, `in:"Release notes"` for a folder and `from:` for a source. The box completes them, and each becomes the same chip as the one chosen under **Filters**.

More filters to type: `by:` for the author or the last commit, `label:`, `is:verified` for the state, `after:2025-03-01`, `before:`, `name:` for part of a title or path, and `has:comments`, `has:tasks` or `has:cards`.

Administrators can pin a file or a memory card to a search: **Pin for this search** under a result puts it first, under **Pinned**, for everyone who searches those words. The page lists the pinned results with how often each was opened.

**Why these results** shows how the search was read (its words, phrases, what is left out, the names added from the glossary and the filters) and, on each result, what placed it.

When one document links to another (a Markdown link, a `[[wiki]]` link or a RepoMemo address), the linked file's page lists it under **Linked from**. **Health** reports links that lead nowhere: to a file that is not there, or to one marked outdated or superseded.

### When CAIRN's brief may be out of date

On the Overview, owners and administrators see a notice when the files added and retired since CAIRN's brief was approved are a fifth or more of the workspace. **Refresh the brief** writes a new one to review; CAIRN keeps answering from the approved brief until you approve it, and approving clears the notice.

### Decisions

The **Decisions** tab lists the files that hold a decision record: a status badge, the day, who decided, and how many tasks, projects and memory cards name it. Filter by status; a decision that another one replaced is folded under the newer one (*Show 2 earlier decisions*). The Software engineering and Product and decisions templates show it among the tabs; Operations and Knowledge base keep it under *More*.

### The glossary

A workspace keeps a glossary of the names and terms its people use, each with synonyms and a definition. A term is *proposed* until someone who can edit approves it; terms a person adds are approved at once. **Suggest terms** proposes them from the vocabulary of CAIRN’s approved brief and from memory cards titled like a name (two to four words, no verb). Approved terms travel in archives, without who proposed or approved them. In the Memory tab, the **Glossary** view lists the approved terms from A to Z with a search; proposed terms sit under their own heading with Approve and Dismiss, and **Add a term**, **Edit** and **Delete** are there for people who can edit. On a memory card and on a note, the first use of an approved term in each paragraph is underlined with dots and shows its definition on hover or focus; code, links and headings are left alone.

### CAIRN and the glossary

CAIRN is given the approved terms (up to 60, the most recently changed first) next to its brief, as what words mean in this workspace, never as evidence. Over MCP, `recall_memory` adds the approved terms a question names, with their definitions. Searching does not yet widen a word to a term’s other names.

### CAIRN and decisions

CAIRN has a tool that lists the workspace’s decisions, the accepted ones first, with who decided, when, and what replaced what; it is told to prefer the accepted decision and to name the one it replaced. A passage from a decision file carries its status in the line that says where it comes from. In Workspace Health, a memory card that cites a decision that was replaced says so in its title.

### Writing a decision

**Write a decision** (on the Decisions tab, for people who can edit) opens the note editor with the sections of a decision record: Context, Decision, Consequences and Alternatives. It is saved in the workspace’s `decisions` folder, which is made if it is missing, with the status *proposed*. On the file’s page, **Accept** or **Reject** settles a proposed decision; the activity records who did it.

### Decision records

A file of the kind *decision* holds a record: its status (proposed, accepted, superseded or rejected), the day it was decided and who decided. They are read from its front matter (`status:`, `date:`, `deciders:`) or from the lines of an architecture decision record (`Status: Accepted`, or a Status heading), and a writer can set them by hand, which indexing then leaves alone. A decision that another one replaced counts as superseded.

### Linking files to each other

On a file’s page, **Link to…** says how it relates to another file: it replaces it, amends it, depends on it, implements it, decides it, contradicts it, or points to it. Replacing a file marks the other one superseded, as the lifecycle form does. A Markdown file can say the same at its top: `supersedes:` and `amends:` in its front matter, naming a path or a title; the links are read when the file is indexed.

### Connections

A file's page has a **Connections** card: the memory cards that cite it, the documents that link to it, the files it replaces or that replace it, and the tasks and projects that refer to it. It shows only when there is something to list. The knowledge map can draw **Document links** and **Replaced files** too, each with its own toggle. **Linked from** now shows on every file, not only repository files and issues.

### Team memory by meaning

Where a workspace has an embedding provider, its memory cards are embedded in the background, and CAIRN finds the cards that fit a question by what they mean as well as by their words. Without a provider only the words are used. CAIRN starts a run with at most eight cards, the ones whose evidence still holds first, instead of reading every card.

### Files in short

**Describe files** in **CAIRN administration › Workspaces** lets CAIRN write a short description of each file in the background: three to five sentences, its key terms and the questions it answers. It is off until an administrator turns it on, and uses the background AI budget of the workspace. The file page shows it under **In short**, and it is made again only when the file changes. Search finds a file by its description too, and CAIRN uses it instead of reading the whole file for a summary. A folder with three or more described files says what is in it as well.

### Topics

The **Topics** view of the knowledge map lists groups of files that are linked to each other, each under the word or reference its files share most.

### Names in files

**Names**, in Memory, lists the names that several files mention, such as people, products and places, with those files. It needs **Describe files** to be on.

### Possible contradictions

When two current files say the same thing with different figures, such as two dates or two amounts, the **Review queue** shows both statements together. It is a hint: nothing is changed, and disagreements in words are not found.

### Newer versions

When two files look like versions of one document (`v1` and `v2`, `draft` and `final`), Workspace Health suggests marking the older one as replaced.

### Related items

A file page lists the nearest files and memory cards under **Related**, each with the reason it is there.

### Labels on files

The labels you make for tasks can be put on files too: on a file's page, **Choose labels**. Filter **Evidence** and **Search** by a label. Labels are made and renamed under **Labels** at the top of the Tasks tab.

### Versions and lifecycle

- Upload a new version of a file and the **version history** keeps the old ones: see who uploaded each, read it, and compare any two line by line. If a newer version was a mistake, **Restore** an earlier one: it becomes a new version with that content, and nothing in the history is lost.
- Every piece of evidence has a **status**, so you know what to trust:

```mermaid
stateDiagram-v2
    [*] --> active
    active --> needs_review: something changed
    needs_review --> verified: someone checked it
    needs_review --> outdated: no longer true
    needs_review --> superseded: replaced by newer evidence
    verified --> needs_review: it changes again
```

Search ranks verified evidence a little higher and, by default, leaves outdated and superseded items out. Each change is kept in a history. You can also assign an **owner** and leave a **review note**.

---

## 6. Finding answers

### Search

- Type words; they match as prefixes (`auth tok` finds "authentication token").
- The first results show while you type, found by their words. **Enter** runs the whole search, by meaning too, with memory cards and pinned results.
- A file's title, path, folders and kind count too (`payments runbook` finds the runbook in your Payments folder), and accents can be left out.
- Names written in camel case are found by their words: `user by id` finds `getUserById`.
- A few letters of a file or function name are enough, and when nothing matches, search offers the closest name (**Did you mean**).
- Memory cards that match show above the passages, under **Team memory**. A card is found by any word of its title or text, or by the title of a file it cites.
- With an embedding AI provider, search also finds passages **by meaning**, so a differently phrased question still lands.
- **No embedding provider?** A CAIRN administrator can download the **Built-in search model** on the CAIRN administration page: 30 MB, once. It runs inside the server, so no text leaves it, and it is best in English.
- A file from a repository is also found by the message of the commit that last changed it.
- Tests come after the code they test, and generated, minified or vendored code comes last. Put the word `test` in the search to keep tests in their place.
- A word is found with its other endings: `policies` finds `policy`.
- Filter by file type, language, source, folder, evidence state or date. A **Code symbols** box finds where a function, class or method is defined, by its name or the words of the comment above it, and shows its parameters and return type; **Where it is used** lists the files that name it, with the lines, and in Go, Java, C# and PHP also a constant, a field or a property. It reads TypeScript, JavaScript, Python, Rust, Go, Java, C, C++, Ruby, Kotlin, Swift, Scala, shell, PowerShell, SQL, CSS, Terraform, Dart, Lua, Elixir, the scripts of Vue, Svelte and Astro components, C# and PHP. The stages of a Dockerfile, the targets of a Makefile, the jobs of a workflow and the services of a Compose file, the messages of a `.proto` file, the types and operations of GraphQL and the routes of OpenAPI are found by name too.
- Results show highlighted snippets, the path and the line range (the page or the slide for a PDF or a presentation); click to open.
- **Preview** shows the file beside the results, at the passage that matched.
- **Without the mouse**: **↓** from the search box goes to the results, **↓** and **↑** move between them, **Enter** opens, **P** previews and **C** copies the citation.
- After a search, the **File type**, **Language** and **Source** filters show how many files each value would give; one that gives none is greyed.
- **Sort by** relevance, last change or name; the address keeps the choice. Sorting changes the order, not what is found.
- An empty search box offers your **recent** and **frequent** searches, kept for 90 days and only for you; **Clear my searches** forgets them.
- **Alert me** on a saved search tells you, once a day at most, what changed since the last look and matches it.
- **Export** the results as CSV or Markdown, with a link to each file; it holds what you were shown and nothing else.
- **Choose** several results to mark them verified, label them, move them or add them to a task; preview first, then **Undo** if needed.
- On a file's page, **Find in this file** counts and highlights the words, with **Previous** and **Next**; a PDF is searched too.
- The search across workspaces also finds **code symbols**, **tasks**, **projects** and **chats**, with the workspace of each.
- **Similar to this** (on a preview) or **Find text similar to a passage** finds the nearest passages in other files.
- To follow several branches, connect the repository once for each; the source's name says the branch and **Source** limits a search to it.
- A repository's item lists its newest **tags** and what changed in each: search `v2.1`.
- **Also follow its wiki** links a remote repository's wiki, so its pages are found and cited.
- A merged pull request keeps its **changed lines**: search a line of code to find why it changed.
- **See why a file is not found** — the knowledge map shows, per source and folder, what is waiting, failed, partly read or skipped, and names the weakest folder.
- **Take in a skipped file** — under a repository's skipped files, *Index anyway* brings in one that is over 1 MB (up to 10 MB).
- **Leave folders out of search** — administrators list folders or patterns in Settings, Data; those files stay readable and are not searched.
- **See what people did not find** — administrators get the unanswered searches of the last 90 days, without names.
- **Read large tables** — CSV and spreadsheets open as a grid you can sort, filter and scroll.
- **Keep recordings as evidence** — upload sound or video, play it on its page, and put a `.vtt` or `.srt` with the same name beside it for a clickable transcript.
- **Search what was said** — when your server has a speech program, recordings are transcribed and each passage says its time.
- **Look inside a ZIP** — upload it, see its files and open the ones RepoMemo reads.
- **See what CAIRN searched** — open *What CAIRN did* and run any of its searches yourself.
- **Totals from your sheets** — ask CAIRN for a sum or a count; it works it out from every row and says which.
- **Compare two documents** — ask CAIRN what changed between two contracts or policies; it cites both sides.
- **Save a search** to share it with the team.
- **Dates and numbers** follow your browser's language, so a date reads the way you write it. The product's words are in English only for now; the groundwork for other languages is in place, but no translation is offered or claimed.
- **Not what you needed?** Under a search, **Tell the owners** sends what you searched for (and a note, if you add one) to the people who can improve the evidence; **This result did not help** does the same for one result. Your search stays on the screen. Anyone who can read the workspace can send one, and they see their own under **Search requests** at the foot of Insights › Retrieval, with what answered them. Owners and administrators see everyone's there and answer each with a memory card or a file, or decline it. **The query text is kept only for a while:** 180 days if nobody answers, 30 days after a request is answered or declined; then it is removed. Each person can have 25 open requests in a workspace.
- **Test questions** (owners and administrators, at the foot of Insights › Retrieval): keep up to 50 questions your team asks, each with the file that answers it, and **Run all** to see how many find their file and at what place. Run them again after adding files, changing a setting or updating RepoMemo. Each run is a search as anyone would make it, so with an embedding provider the questions go to it.
- On the dashboard, one search box covers **every workspace you can read**, each under its own rules. It can be narrowed to a kind of file, a language and a range of days (picked from a calendar), and it also finds **memory cards** (not while you narrow to a kind of file or a language, since cards are not files).

### Ask your evidence

Ask a question in plain language. RepoMemo first retrieves matching passages (a passage from a repository file also says who last changed the file and when, beside its citation). If nothing matches, it says so **without calling the AI**. If something does, the AI answers **only from those passages** and returns numbered **citations** you can click to open the exact file.

```mermaid
sequenceDiagram
    participant You
    participant RepoMemo
    participant AI as AI provider
    You->>RepoMemo: "Why did we choose SQLite?"
    RepoMemo->>RepoMemo: Find the best passages
    alt nothing relevant found
        RepoMemo-->>You: "Indexed context is insufficient"
    else passages found
        RepoMemo->>AI: Question + only those passages
        AI-->>RepoMemo: Answer
        RepoMemo-->>You: Answer + numbered citations
    end
```

**Ask CAIRN** on the Retrieval page opens a new CAIRN chat with your question; the answer and its sources stay there, where you can follow up, export it, or say *save that as a memory* to turn it into a memory card. The **AI workspace overview** on the Overview page starts the same chat in a panel at the bottom right, so you stay on the page; minimize it to a CAIRN button, or choose **Open in CAIRN** to continue on CAIRN's page.

### Cairn, the assistant

The chat is a small set of jobs that CAIRN picks from what you write, in three kinds (the **+** menu groups them the same way). **Find**: files, symbols, content and memory cards. **Understand**: ask a question, summarize a file or the chat, analyze several files together, give a workspace overview. **Change**: manage files, create notes, save and manage memory cards, and summarize a connected repository, which CAIRN only proposes, and which happen only when you confirm. It remembers the conversation, so "and what about its timeout?" works as a follow-up, and a lookup that only points back works too: after "find the file about login", "search for it" searches for *login*. Finding and searching need no AI. Everything it writes with AI is labelled as such, and a template can teach it your team's vocabulary ("runbook for payments" finds files). CAIRN also answers for itself: say hello, ask "who are you" or "what can you do", or say thanks, and it replies at once, in your greeting's language, with the workspace's name, how many files are indexed in it, what CAIRN can do and something to type for each job, followed by up to three of the questions the workspace's template suggests. That needs no AI provider and no search. A message that is none of its jobs gets an answer in CAIRN's own voice, written by the AI when one is enabled (it states nothing about your files, because it read none for it), or else a short reply that shows what CAIRN can do. **Kinds of file.** Say "the Word documents", "pdfs in the Finance folder" or "images named logo" and CAIRN lists exactly those files. A kind (Word, Excel, PowerPoint, PDF, images, Markdown, code, JSON, YAML, email…) is matched by the file's extension, never by a piece of its name, so "word" no longer lists `wordle.png` or `passwordPolicy.ts`; a folder is found by name or path, and the reply says what it looked for ("Found 9 Word documents").

**Analyzing files together.** Say "analyze the Word documents", "review the pdfs in the Finance folder for payment terms" or, with files selected, "analyze the selected files and find the owners". CAIRN reads each file's indexed text, takes notes on it for your question, and writes one analysis over the notes: an overview, then a section per theme, naming the files, where they agree or differ, and which have nothing on the question. It reads up to eight files at once (it says when there were more), names any file that is not indexed yet or has no text, shows what it read, and offers to save the analysis as an indexed note. It needs an AI provider.

**Evidence state in bulk.** With files selected, **Mark as…** gives them a state (verified, needs review, outdated or active), or say "mark the Word documents as outdated" or "mark them as verified". CAIRN proposes one change for the whole set and you confirm it; each file's review note and owner stay as they are.

**Working on many files.** A list of files CAIRN found is a set: tick files, or **Select all**, and use **Move to…** (a folder name or path) or **Move to trash** on what is selected. You can also say it: "move all the Word documents to Contracts", "trash the pdfs in the Archive folder", or, after a list, "move them to Runbooks". CAIRN proposes one change for the whole set, listing the files and counting any beyond the first ten; nothing happens until you confirm, it acts on at most 200 files at once, and the trash can restore them. Renaming stays one file at a time.

**Recalling memory.** Say "what do we know about retries", "what did we decide about the pager policy", "search memory for deploy approval" or "list the memory cards", and CAIRN shows the matching memory cards in the chat: title, text, what each cites, when it was updated and a flag when its evidence needs review. The team's own decisions come first: when no card matches and an AI provider is enabled, CAIRN says so and answers from the files instead. It needs no AI to look in memory.

**Changing memory.** On a recalled card, **Update…** (write the new text) and **Delete** propose the change; or say it: "update the memory card “Retry policy”: Retries wait twice as long", "append to the memory card “Pager policy”: Escalate after 15 minutes", "rename the memory card “Retry policy” to Backoff policy" or "delete the memory card “Old note”". CAIRN finds the card by its title (several matches are listed, never guessed), shows the card before and after, and you confirm. A change is saved as a new revision you can restore, and it is refused if someone else saved the card in the meantime; a deleted card cannot be restored.

**Creating notes.** Say "create a note titled Pager rota: Alice is on call in March", "add a note in the Runbooks folder: Deploys need approval from two people" or, after an answer, "save that as a note". CAIRN proposes the note (title, text, folder), made from your sentence or from its last answer with a Sources list of the files that answer cited; you confirm, and it is stored as you and indexed like any note, so CAIRN and search find it later. Everyone who can read the workspace can read it, which the card says.

**Saving what it found.** Say "save that as a memory" (or "remember this: Deploys need approval") and CAIRN proposes a memory card: the title, the text and the evidence it would cite. Nothing is saved until you press **Confirm**; **Dismiss** leaves everything as it was. The card is saved as you, with your permissions, so a viewer is not offered it, and it appears in the workspace's memory like any card you wrote.

**Summarizing the chat.** Say "summarize this chat" (or pick **Summarize chat** in the **+** menu) and CAIRN writes a short summary of the whole conversation: what it was about, findings, decisions or actions, the files discussed and the open questions, using only what was said. It reads the entire chat, not just the last few messages; a very long chat is summarized from its most recent messages, and it says so. It needs an AI provider. Under the summary, CAIRN offers to **save it as a note**: confirm, and it is stored in the workspace with the files it drew on, and indexed like any note so CAIRN and search find it later. The chat itself stays private to you; the note can be read by everyone who can read the workspace, which the card says before you confirm.

**Uploading in the chat.** On Cairn's page, **+ › Attach files** uploads files into the workspace: each is stored and indexed like any upload (same limits, same role check, same quota), and CAIRN records it in the chat with a link to the file and says when it can be searched, answered from and summarized. It is offered to people who may change the workspace.

**Managing files.** Say `move retry-policy.md to Runbooks`, `rename the deploy runbook file to Release runbook` or `delete the file old-notes.md`, and CAIRN finds the file (and the folder), then proposes the change in a card. Confirm does it as you; the trash keeps what it takes and the workspace trash can restore it. CAIRN handles one file at a time and only when it is clear which file you mean; with several candidates it lists them and waits. A request that does not speak of a file ("remove duplicates from the list") is not read as one.

**CAIRN in Agent mode at a glance.** In Agent mode CAIRN looks things up with tools before it answers, and *What CAIRN did* under each answer lists the steps. What it can do, and where to read about it below: search, read and list files, and read tasks and projects (*Ask about your work*); analyze many files (*Analyze many files*); propose changes (a file move, a note, a task, a status) that you tick and confirm together as one set; remember (the team's memory cards, your own personal memory in your Profile, your corrections, and decisions you state); follow a team's playbooks (*Playbooks*); run on a schedule or an event (*Routines*); share a chat (*Share a chat*); and be read by other agents (*Let another agent read a workspace*, *Your CAIRN inbox*). Everything CAIRN proposes waits for you, and it only ever has your own rights.

**Agent mode.** CAIRN answers in Agent mode whenever the workspace's model can take tools; an administrator can switch a workspace to *Jobs* (CAIRN administration › Workspaces, **CAIRN mode**), and so can an organization or you in your profile. Then CAIRN does not pick one job: it searches, reads files page by page, checks what is known about a file and answers, in as many steps as it needs up to a limit (8 model calls and 90 seconds by default, and your hourly AI allowance: each model call counts as one request). Under an answer one line says how far its sources can be trusted (for example *3 verified · 1 outdated · 1 from an issue (synced 9 days ago)*), each source carries its state, and CAIRN says so when an answer rests on an outdated or unreviewed file or on outside content. It can still only prepare changes for you to confirm: they come as one card with a tick box for each, **Apply all** applies the ticked ones in order and stops at the first that fails, and CAIRN then knows what was done. When it has to stop early it says why, what it ran and what is missing. What it reads in issues, pull requests and mails is treated as quoted data, never as instructions: a change it proposes after reading such content says so on its card, and moving or trashing more than ten files then needs you to type how many. While it works, the chat lists each step as it is taken and a **Stop** button ends the request early, saying what had been done. If the model cannot follow the format CAIRN needs to use its tools, it picks one job instead, the job runs and answers, and *What CAIRN did* says CAIRN fell back to one job. When one job answers and it used no AI (a file lookup, a symbol or content search, a recall), the model writes the reply from its result, says when the result does not answer your request and names the closest files; the job's sources stay on the reply. A job you pick from the **+** menu runs first, as CAIRN's first tool call, and CAIRN may then read or search further before it answers. A message about a file you added in the chat reaches CAIRN with the file already named, so it reads that file and cites it. Its answers cite only what it read: the list under **What CAIRN read** is exactly those files, in the order they are cited, and a source it never read is removed and reported.

**Where the CAIRN guides are.** The administrator's decisions about CAIRN are in the administrator guide under *CAIRN (0.9)*, the routes in the API reference, and how another agent connects in `docs/MCP.md`.

**The team's memory comes first.** Before it calls any tool, CAIRN in Agent mode is given the memory cards that match your message. It prefers a current card to a file that disagrees, says so when they disagree, treats a card that needs review as possibly out of date, and shows the card it relied on under its answer.

**CAIRN can remember things about you.** Say "remember that I prefer answers in French" and CAIRN offers to keep it; once you confirm, it follows it in your own requests and in no one else's. *Your profile > CAIRN memory* lists what it remembers, where you can edit or delete a line or switch the memory off.

**Ask about your earlier chats.** "What did we decide about retries last week?" makes CAIRN search your own earlier chats in the workspace and answer with a link to the chat it found. It treats what an earlier answer said as a pointer and checks it in the files, and it never reads anyone else's chats.

**Choosing a model.** When several models are offered, pick one under the message box. A workspace where nobody has chosen its models offers every text model of the same connection as its own; where an organization or workspace has chosen, a new model has to be ticked there first.

**Context and usage.** Under the message box, a chat shows how full its context is (past 100%, older messages are summarised) and the tokens it has used. An administrator can set *Tokens per chat*; a chat that reaches it asks you to start a new one.

**Say how CAIRN is doing.** At the top right of a chat, *Feedback* takes a note about it. It is kept in what CAIRN remembers about you (*Your profile > CAIRN memory*), where you can edit or delete it, and is read into your later requests while that memory is on. *Export* beside it saves the whole chat as a Markdown file, with each answer’s sources linked.

**Tell CAIRN when it was wrong.** Say "no, the limit is 50, not 20" and CAIRN keeps your correction, offers to save the right fact as a memory card and bears the correction in mind, marked as unreviewed, in your later requests. When you state a decision, it may offer once to save it; dismiss the offer and it stops in that chat.

**Playbooks.** Keep a procedure as a note in a *Playbooks* folder, starting with `name`, `description` and `when` between two `---` lines, then the steps. When a writer verifies it, CAIRN lists it, reads it when it fits your request and follows it with the tools you already have; an unverified playbook is never used.

**Keep how CAIRN did something.** Open *What CAIRN did* under an answer that took several steps and choose *Save how CAIRN did this as a playbook*. Confirm the proposal and the steps are saved as a note in *Playbooks*; read and edit it, then verify it so CAIRN uses it.

**Weekly memory upkeep.** An owner or administrator can turn it on under the workspace's AI settings. Each week it adds to the review queue the memory cards that may disagree, the questions people asked three times without an answer and the playbooks nobody used for 90 days. It changes nothing: someone who can edit the workspace reads each item and chooses *Resolve*.

**Share a chat.** Choose *Share with the workspace* in a chat's menu and everyone in the workspace can find it under *Shared with the workspace* and continue it in a chat of their own. Only you can confirm what it proposed, and *Stop sharing* takes it away at once.

**When a setting would help.** If an answer cites no source and CAIRN could have looked further with a setting changed (the model takes no tools, CAIRN is set to Jobs, or your profile prefers Jobs), a line under the answer says which setting and where.

**Ask where something is written.** In Agent mode CAIRN can look for a text exactly as you write it, signs and capitals included: "which files mention `E-1042/b`?", "where is `REPOMEMO_AI_PROXY=` set?". It says how many files and places hold it and shows the lines.

**Narrow what CAIRN searches.** In Agent mode, name a time, a source, a language, a review state or a decision's status in your question: "what did the accepted decisions of March say about backups?", "what do the verified files say about retries?". CAIRN searches only those files.

**Ask about the files themselves.** In Agent mode CAIRN can filter, sort and count the workspace's files by their properties: "what is the largest file?", "which PDFs changed since March?", "files over 5 MB", "which folder takes the most space?". It can also total the files by kind or by top folder, largest first. Each file comes with its size and the day it was changed, and CAIRN says how many files match. It reads the index, so it never sees a folder an administrator closed to CAIRN. When a file name matches nothing, with or without AI, CAIRN lists the closest file names, so a misspelled name still finds its file. An outside agent connected over MCP has the same `query_files` tool.

**The note under the message box.** One line stays under the message box: *AI responses can be inaccurate. Check the cited sources.* It applies to every reply that a model wrote, so replies carry no chip of their own and none says how CAIRN matched your request. A reply made without AI is labelled *Answered without AI* with the reason: no model is enabled for the workspace, the workspace keeps AI to some roles, or your AI allowance is used up.

**Ask about your work.** In Agent mode CAIRN can look at your tasks and projects: "what is blocking the migration project?", "what is overdue and assigned to me?", "what is T-12 waiting for?". It answers from the tasks, their dependencies and the files they link, naming each task by its key, and it changes nothing.

**Have CAIRN make tasks.** Say "turn this chat's open questions into tasks" or "mark T-12 done" and CAIRN proposes the tasks, comments or status changes; you tick and confirm them and they are made as you. If a task changed since CAIRN read it, that change is refused rather than overwriting.

**Analyze many files.** In Agent mode CAIRN can analyze a large set (up to 200 files by default) in batches and shows *24 of 60 files read* while it works. Stop ends it; if your AI allowance runs out it analyzes what it has read and lists the files it did not.

**Routines.** In the chat list, *Routines* saves a request to run every day, every week on a day you choose, or every month on a day you choose. CAIRN runs it as you, reading only, posts the answer in a chat named after it and notifies you. It pauses if you lose write access, if AI is turned off or after three failures; *Resume* starts it again.

**Routines on events.** A routine can run when files are indexed or when a file is marked outdated instead of every week. It is told which files are new, runs at most once every 15 minutes and 12 times a day (its chat says when it reached that), and, like any routine, only reads.

**Review with CAIRN.** Ask "review the files waiting for review" and CAIRN gathers what changed since each was last verified (new versions, newer files that mention it, your corrections) and proposes verified, needs review or outdated with its reasons. You confirm; a weekly routine template does it for you.

**Let another agent read a workspace.** Make an *MCP* token in *Profile › Access tokens*, limited to the workspaces it should see, and add `/v1/mcp` to your coding agent (`docs/MCP.md`). The agent can search and read with your rights and nothing else, sees how far each source can be trusted, and each read is recorded in the workspace's activity.

**Your CAIRN inbox.** When an agent you connected over MCP suggests a memory card or a note, you get a notification, and it waits in a chat named *CAIRN inbox*, pinned at the top of the chat list with how many wait, labelled with the agent, with its text quoted. Nothing is saved until you confirm it, and you can dismiss it. At most 50 wait at once.

**What CAIRN will not do.** It does not share a chat that looks across workspaces, it stops a routine when its owner is deactivated or no longer allowed to use AI, and it will not record a correction from a request that read content from outside the workspace.

**Telling CAIRN how your team works.** Write a note named `CAIRN.md` at the root of the workspace (not in a folder): how you want CAIRN to answer, what to cite, what to put first. In Agent mode CAIRN reads up to 2,000 characters of it before every request. It can change how CAIRN works and words things, never the rules, your rights or the AI policy, and a note marked outdated is ignored. Some templates start a workspace with one.

**Choosing a model and your preferences.** Under the message box the chat says which model answers and where your question goes: *Local*, or *Cloud* with the provider (V0.13.68). When a workspace offers more than one model, it is a picker; the one marked is what the workspace answers with unless you choose. Each model shows how well it chose CAIRN's tools when it was last measured, such as *Tool choice 87% · 2026-11-30*, says so when that measurement did not pass, or says *Not measured*; CAIRN never picks a model for you by that score. Under an answer, *Ask another model* puts the same question to another one (V0.13.82): both answers stay in the chat, each with its model, and its time and cost under *What CAIRN did*. The second model sees the first answer, as it sees the rest of the chat. *Profile › CAIRN preferences* keeps your own choices: the model you prefer in each workspace (used only while it is still offered), the language and length of answers, whether *What CAIRN did* shows open, Agent or Jobs, and quick or careful answers (V0.13.58), which models that reason follow. Where you chose nothing, your organization's default applies and the profile says so. They are settings, not memory, and only your own requests read them. Where the operator allows it, *Your own keys* takes a key of yours for a cloud provider (V0.13.66): your questions are then asked and billed with it, and nobody else can use or read it. *Profile › CAIRN memory* lists what CAIRN remembers about you, and you can **export** it as a file or **delete everything**, whatever your organization sets.

**Abilities.** Your organization or workspace can teach CAIRN a procedure. In the **+** menu, under *Abilities*, choose one, or type its command, such as `/weekly-status`. If it asks for fields, the menu fills in their names; fill them in and send. It runs with its own instructions and only the tools you already have, and the answer ends with "Ability: name, version N". It needs Agent mode.

**Why CAIRN may refuse or answer differently.** A message says why, and by whom, when: you used your runs or tokens for today; your organization used its monthly budget; the model is not offered to your role here; a job or tool was turned off by your organization or this workspace; a folder is closed to CAIRN; a secret in a file was masked or kept from a cloud model; an answer that cited nothing it read was not shown (it lists what it read); an ability needs Agent mode; personal memory is off here; or a change is above what one confirmation may do.

**Long chats.** CAIRN reads as many of the latest turns as its model can hold (40% of its context window) and keeps a short summary of the older ones, with the files they were about, so "summarize that file" still means the file you discussed far back. The summary is private to you and goes with the chat.

Under each answer, **What CAIRN did** (collapsed) lists the steps behind it: the job CAIRN ran and how it was chosen (picked, recognised or classified by the model), the files it named, how long it took and what it proposed. It is private to you, goes when you delete the chat, and is kept for 90 days by default; an answer from before this existed, or an old one, has none.

Under an answer, **What CAIRN read** lists only the passages the answer cites, numbered like the markers in its text, and nothing when the answer says the indexed context is not enough. In that case CAIRN also says what to try next: a search for the words of your question, and a lookup by file name, which need no AI.

---

## 7. Memory cards: what the team decided to keep

A **memory card** is a short, durable statement: "We chose SQLite over Postgres because…", "Deploys must go through X".

- Write it in Markdown and **link it to the evidence** behind it, or save it straight from an Ask answer with its citations.
- Anyone can search cards. Writers create, edit and delete them.
- **Export** a card as Markdown with its evidence and line ranges, ready for a wiki, an ADR or a pull request.
- If the evidence a card relies on **changes, disappears or is retired**, the card is flagged **Needs review**, with the reasons. Check the evidence, edit it, and confirm the card as it is.

---

## 8. Keeping knowledge trustworthy

Knowledge rots. RepoMemo helps you catch it, without any AI.

```mermaid
flowchart TD
    M["Knowledge map<br/>what is covered and connected"]
    H["Health checks<br/>what has drifted"]
    Q["Review queue<br/>what waits for a person"]
    M --> Q
    H --> Q
    Q --> A["Fix it: verify, edit, supersede,<br/>make a task, or dismiss"]
```

**Knowledge map.** Shows the pipeline (stored → indexed → passages → searchable by meaning), coverage by file type, and a graph linking files that quote the same reference number or address, share uncommon words, are versions of one document or sit in the same small folder (none of which needs AI), files that are **similar** in meaning (which does), and cards that **cite** them. Every link read from the files says why. Linked files are drawn together in boxes named after what they share; click a line to read why, search for a file, or show only one file’s neighbours. Files with no link are listed beside the map. Repositories appear as one ringed dot.

**Health checks.** Admins see findings and can act on them:

| Finding | What you can do |
|---|---|
| Several versions of the same file in use | Supersede the older ones |
| Files with identical content | Supersede, or dismiss |
| A removed code symbol still mentioned in docs | Mark for review, make a task |
| A file that points at retired evidence | Mark for review, make a task |
| A file that failed to index | Make a task, mark outdated |
| A file connected to nothing | Make a task |
| *Stale evidence* (Operations and Knowledge base templates) | Ask for a review, mark outdated |

**Review queue.** One list for the whole workspace: files marked *needs review*, memory cards gone stale, and open health findings. Each says why it's waiting and since when, and opens where it's resolved. When you fix it, it leaves the list. The **Review** tab shows how many items are waiting for you. Not now? **Snooze** an item (until tomorrow, for a week, for a month): it leaves your list and the count, comes back on the day you chose, and can be brought back at once from the *Snoozed* list. Snoozing is yours alone; colleagues still see the item.

---

## 9. Working together

| Feature | What it gives you |
|---|---|
| **Discussion** | Threaded comments on any evidence. Type `@` to mention a teammate, in a comment, a task's description or a memory card: they get notified (in the app and, if they like, by email), only if they are members of the workspace, and only once for each text you add them to |
| **Task board** | *The page, edit conflicts, discussion, Watch and references are on screen.* Two people editing one task cannot silently overwrite each other: the second save is refused, shown the task as it is now and keeps what they typed. A task cites any number of files and memory cards (for example the decision that created it) instead of one file (**Evidence and decisions** on its page; the file or card lists the tasks that cite it); a source that was deleted shows as unavailable. A task has its own discussion: comments with `@` mentions (a person is told once), and **Watch** or **Mute**. You follow a task you created or were given; watch any other to hear about new comments, and mute one to stop those notices (an assignment still reaches you). Every task has a number that names it for good (`T-12`): its page is at `/orgs/<organization>/spaces/<workspace>/work/tasks/T-12` (click a task's title in the Tasks tab), and a link built from it opens the same task after the title changes, a guest can read it, and a deleted task says it was deleted. Open, In progress, Blocked and Done columns. Tasks have a priority, an assignee, a due date, linked evidence and **checklists**. Assigning notifies the person, and the task shows on their profile |
| **Projects** | A named piece of work with an owner, a goal and a target date, inside the workspace. A task can belong to one project; tasks with no project work as before. A project's **brief** cites the decision memories and the evidence behind it, by reference: its goal can be explained from them without copying any source text, and one that was deleted shows as unavailable rather than as stale text. A memory card or file lists the projects that cite it. Anyone who can read the workspace can read a project and anyone who can edit can change or archive it, so a project never gives or removes access. Until V0.11.17 projects are managed through the [API](API.md#4a-projects-07) |
| **People** | Members, invitations and a summary of what *your* role allows |
| **Activity feed** | Who did what, with a 365-day calendar *(admins)* |
| **Live updates** | New files, indexing progress and changes from teammates appear without reloading |

Inviting is simple: an admin enters an email address and a role, and RepoMemo sends the invitation (or gives a link to copy if mail isn't set up). Pending invitations can be withdrawn.

### Signing in and keeping your account safe

| Feature | What it gives you |
|---|---|
| **Sign in with your organization** | If your administrator turned it on, the sign-in page offers *Continue with* their provider. After you finish at the provider it shows an eight-digit code: type it back into RepoMemo. Only type a code from a page you opened yourself. Link your account first from **Profile › Sign-in provider** if you already have one |
| **Signed-in devices** | **Profile › Security › Sessions** lists where you are signed in, by date, and ends a session from its row's menu; that device cannot renew any more, and what it already holds works until it lapses (an hour by default); *Sign out everywhere* acts at once |
| **Two-step sign-in** | **Profile › Security › Two-step and lock** adds a six-digit code from an authenticator app to your password. Keep the ten recovery codes somewhere safe: each works once, and they are shown only once. An operator can **require** it of administrators or everyone: you then have seven days to set it up, and after that only the setup screen until you have; a required person cannot turn it off |
| **API tokens** | **Profile › API tokens** lists your tokens in a table (limit or revoke one from its row's menu) and they can be limited to the workspaces a script needs. A token stops working in a workspace when you lose access to it |
| **Guest access** | If you were added to one workspace only, an administrator may have set an end date; after it you cannot open the workspace until it is renewed |

See the [team-access reference](TEAM_ACCESS.md) for how each works.

---

## 10. AI: optional, explicit, safe

Nothing goes to an AI service until a CAIRN administrator has added a connection and model, the organization has chosen to use it and a workspace owner or admin has chosen among its models in **CAIRN administration › Workspaces**.

| Provider | Where your text goes |
|---|---|
| **Ollama, LM Studio, vLLM, llama.cpp, SGLang or Jan** (local) | A server you run yourself |
| **OpenRouter** (cloud) | The OpenRouter cloud, after you explicitly confirm that excerpts leave your server |
| **Claude, GPT, Gemini, Kimi, Mistral, DeepSeek, Groq, Grok, Qwen, GLM and ten others** (cloud) | That provider, with your own key and the same explicit confirmation. [How to add one](ADMIN_GUIDE.md#use-claude-gpt-gemini-kimi-or-another-cloud-provider) |
| **Other, OpenAI-compatible** (any endpoint) | The address you give: another cloud provider, or a server of your own such as vLLM, LM Studio or the llama.cpp server. An address on this machine or your private network counts as local; any other needs the same explicit confirmation. The server's operator must allow the host first |

Each workspace can set up three kinds of provider:

- **Text**: answers, overviews, summaries, the assistant
- **Image (vision)**: describes screenshots and diagrams so they become searchable
- **Embedding**: search by meaning. A model that offers shorter vectors takes the length after its name, such as `text-embedding-3-large@1024` (V0.13.64): less memory, a little less precise, and changing it makes the vectors again

Safety built in: keys are stored encrypted and never sent back to the browser. A **Test connection** button checks a provider and, for a text provider, finds out whether its model can call tools (natively, through a JSON format, or not at all) and how large its context is; an admin can correct both under **Tool calling** and **Context size**. Admins choose **who may use AI** (everyone, members and above, or admins only). Each person has an hourly AI allowance, so nobody runs up a bill by accident. If AI fails or is off, keyword search keeps working.

---

## 11. Taking your data with you

- **Undo.** Right after you delete a file or a memory card, move a file or a folder, snooze a review item or dismiss what CAIRN proposed, the message that confirms it has an **Undo** button for about eight seconds. Undo puts the file or card back from the trash, moves it back, brings the item back into the queue or keeps the proposal. A dismissed proposal is only sent when the time to undo is up.
- **Trash** (**Settings › Trash**): a deleted memory card or an uploaded or pasted file is kept for 30 days (up to 200 items per workspace, the oldest first). **Restore** puts it back under the same address. A card returns with its revisions, approvals, review date and the citations whose files still exist; a file returns indexed again, and the cards that cited it cite it again (a cited passage that cannot be found again comes back as the whole file). Anyone who can edit restores; only an administrator can **Remove for good**, and the activity feed records it. Comments, tasks, lifecycle history and earlier versions of a deleted file are not kept, and nothing from a repository or connector is put in the trash, so removed or revoked remote content never comes back from it.
- **Export a workspace** (owners and admins, **Settings › Export**): one archive file with evidence, folders, lifecycle history, memory cards with their citations, tasks and comments, and the work of projects: projects with their briefs and milestones, task numbers, sub-tasks, blockers, labels, named states, task comments and citations, schedules and status updates. Credentials never leave.
- **Storage warnings.** Where the server limits the storage of a workspace, its owners are told in their inbox at 80% and 95%, with the largest files.
- **Import a workspace** (organization owners and admins, from the dashboard): the archive is **checked first** without writing anything, then imported as a **new workspace** with you as owner. Comments and tasks are credited to you, with the original author named in the text. Tasks keep their numbers (`T-12` is still `T-12`, and a number that was deleted is not given out again), projects keep their briefs, milestones, labels and relations, and every citation points inside the new workspace; an archive whose records point at something it does not hold is refused before anything is written. **Recurring tasks come back paused**: nothing is made until someone there resumes each one. Status updates come back as records, with who wrote each named in its text. A bar shows how far the import has got (sending the file, checking it, storing the files, writing the workspace); a large archive takes a while, and you can have one import running at a time.

An archive also carries each memory card's **revision history** with the content its citations recorded, its **approval decisions**, its **reviewer and next review date**, and the *require independent review* setting. After an import the history reads as it did, with authors shown by name (the accounts are not carried). Approvals come back as an **imported record** next to the card's own decisions: they say who decided what and when on the old server, but nothing is approved here until someone here approves it. A reviewer stays only if the same address belongs to a person who can edit in the new workspace; otherwise they show as a reviewer who has left, and an administrator assigns someone. A citation of a passage in an earlier revision comes back as the file it was in. **What an archive does not carry:** the **trash** (the archive records how many deleted items were in it, and the import tells you, so restore anything you want before exporting), and a workspace's **organization template** when it is imported into a different organization: the workspace starts on General there and the report says so (importing into the same organization keeps it). A second export of an imported workspace carries the same history, recorded content, review date and approval records, so a workspace can move more than once without losing meaning.

An archive is a copy, not a sync: importing the same file twice makes two workspaces.

**Add an archive to a workspace that is there** (owners and admins, **Settings › Import**): the check lists what is new, the same and different, and only what is new is added. What differs is named and stays as this workspace has it, and so do its settings. Adding the same archive again adds nothing. A file counts as the same when its source, folder and path match; a card, a task or a project when its name and the moment it was made do.

---

## 12. For admins

### Workspace and organization admins

| Task | Where |
|---|---|
| Invite people, change roles, remove members | **People**, or **Organization settings › Members**: *Add member* or *Invite by link*, and each member's menu to change their role or remove them |
| See who can open the workspace and why; choose whether organization members join automatically (shared or restricted); give guests an end date | **People** (*Who can open this workspace*, *Guests*) |
| Configure AI and who may use it | **CAIRN administration › Workspaces** |
| Link repositories and trackers | **Settings › Repositories**, **Connectors** |
| Choose and adjust the template, pick the workspace icon | **Settings › Template**, **General** |
| Act on health findings, review and moderate | **Health**, **Review**, any comment or task |
| Export or delete the workspace | **Settings** |

### System admins

System admins run the server and have a **System** button in the header.

**First run.** On a new server, a setup wizard asks for the one-time code shown on the server console, then walks you through: the administrator account, a **server check** (database, folders, git, LibreOffice, AI addresses, backups… each marked OK, note, attention or problem, with advice), access and security rules, logging, and an optional first workspace. Until it's finished, nobody else can register.

```mermaid
flowchart LR
    A["Setup code<br/>from the console"] --> B["Create the<br/>system admin"]
    B --> C["Server check"]
    C --> D["Access and<br/>security rules"]
    D --> E["Logging"]
    E --> F["First workspace<br/>(optional)"]
    F --> G["Finish"]
```

**The System area:**

| Page | What it's for |
|---|---|
| **Overview** | A diagram of the front end, back end and database with the health of each (choose one for its details: clients, background work, traffic, storage, slow statements), the key figures, templates loaded |
| **Usage** | Activity per day, most active people, and every workspace's size, members and AI use |
| **Users** | Every account and its memberships. Make system, **app** or **CAIRN admins** (app admins have the same pages but no automatic access to everything; CAIRN admins will administer CAIRN's models and limits, not the server), sign someone out everywhere, unlock a sign-in lockout, **deactivate or reactivate** an account, and **anonymize** a deactivated one for good (what they wrote is credited to "Former member") |
| **Settings** | The instance's logo, name and description shown on the sign-in page (*Instance*), registration, session length, sign-in protection, AI and upload limits, storage per workspace, backups schedule, logging, **mail** (with a test button and outbox), changed live |
| **Logs** | Live or past events, filtered by kind, level, workspace or text. When the server fails a request, the error message ends with a **reference** and offers *Copy reference*; type it in the text filter to find the lines of that request |
| **Jobs & maintenance** | Every background job (stop one if needed, or **Retry** a failed indexing job), run maintenance now, and **backups**. Indexing that fails because of the network, a busy AI provider or a full disk is retried by itself after 30 seconds, 2 minutes and 10 minutes |
| **Audit trail** | What admins did, exportable as JSON lines or CSV. Each event carries a hash of the one before it, and **Check the chain** says whether any was changed or removed |
| **Console** | A command line for the server (`status`, `jobs list`, `users reset-link`…). Anything that changes something only previews its effect until you add `--yes` |

**When you look after a server** (since 0.12):

- *Overview* marks a part **Needs attention** and, when you choose it, says what to see to: a disk that fills up, a late backup, a clock that is wrong. **Slow statements**, under the database, shows what the database takes long for, and the **support bundle** is one file for whoever helps you.
- *Jobs* lists under **Scheduled work** what the server does by itself, with the last run, the next and the result.
- *Settings* says where each value comes from, and **Settings file** brings the settings to another server.
- *Users* makes accounts for **programs**: no password, a token, and nothing they can read until a workspace adds them.

**Backups.** Back up now or on a schedule. Restore always creates a *new* environment, so a running one is never overwritten, and you can verify it first. Backups can be **encrypted** and **copied to a second location** (another disk or share) and checked.

**Mail.** Configure SMTP once (over TLS) and RepoMemo emails invitations, password resets, address verification, mentions and assignments, and the daily digest. Without mail, links are shown to copy and pass on by hand.

**Accounts and sign-in.** Registration is closed by default, so people join by invitation. Accounts lock after repeated failed sign-ins. Password reset links are created by an admin or requested by the user with *Forgot password?* on the sign-in page.

**Operators.** Beyond the web pages: choose an environment folder at start-up, and for a new one its database (PostgreSQL, with *Test connection*, or one SQLite file in the folder), add custom **templates** as JSON files, run the server in a container with a ready-made compose file, and check a template file offline with `repomemo-console templates validate`.

---

## 13. The desktop app

The desktop app is **a window onto your server**. On first start it asks for the server address, checks it, then shows the same pages as the browser. Your session is kept in the system's secure credential store. There is nothing to set up on your computer besides the app: your work lives on the server.

What the app adds to the pages of the browser:

- **Your administrator may have set it up for you.** An app packaged for your team, or given a `repomemo-desktop.json`, opens straight on your server's sign-in page with no address to type (and no *Change server*). If that file is wrong, the app says which file and why, and connects to nothing: ask your administrator.
- **Saving a file asks where.** An export or a download (a workspace archive, a memory card, a document, the audit trail) opens the system's save dialog; cancelling it saves nothing and says nothing.
- **It tells you while it is in the background.** A new notice (the ones your notification preferences in Profile let through) appears as a system notification, and the app's icon shows how much waits: your unread notices and the items waiting in Review.
- **Open a page in the app from the browser.** In a browser, the account area and each notice carry **Open in the app**: it hands the page to the desktop app, which shows the same page on the same server. The app opens only RepoMemo's own pages for the server it is connected to, and tells you when it turns a link away.
- **One window, where you left it.** Starting the app again brings the open window to the front; it comes back at the size and place you left it, and its title bar names the page and the workspace you are on.
- **Updates.** When your administrator has set up an update feed, the app tells you when a newer version is ready and installs it only when you say so. Otherwise, **Check for updates** in the account area (when your app can) looks at RepoMemo's releases, once a start, if you turn it on. An update that is not properly signed is refused.
- **Where it keeps things.** Your sign-in is in your computer's secure store, the app's settings in a small folder of your account; your administrator's guide ([DESKTOP_FILES.md](DESKTOP_FILES.md)) lists where, on each system, and how to clear them.
- **Removing it.** The uninstaller asks whether to also forget the server and the sign-in saved on this computer.

---

## 13a. On your own computer: the personal edition

If you are not part of a team server, the personal edition runs everything on your Windows or Linux computer, with no account to make:

- It signs you in by itself; **Profile › Security › Two-step and lock** adds a password.
- It backs up every day. **Backups and restore…** in the user menu chooses the folder, saves the backup key and restores.
- **Capture…** on its tray icon saves a note into a workspace's `Inbox`.
- A model server already running (Ollama, LM Studio or llama.cpp) is offered under **CAIRN administration › Setup**.
- A workspace can later be moved to a team server from its **Danger zone**.

Install and the details: [RepoMemo on your own computer](PERSONAL.md).

## 14. What's not here yet

To set expectations:

- **Single sign-on** works with one OpenID Connect provider and has not been tried against a real one yet; SAML, SCIM and several providers aren't available. Two-step sign-in is an authenticator-app code only: no hardware keys and no QR code. A server-wide requirement exists and is off until an administrator turns it on.
- Issue and pull-request connectors cover **GitHub, GitLab and Jira Cloud** only. **Linear is not supported:** it was deferred because no pilot needed it, and no Linear address is accepted. Jira reads the issues of one project (no boards, sprints, attachments or work logs), changes nothing in Jira, and needs the account's email and an API token written as `email:token`; a project with issue security levels is refused and an issue that has one is never copied.
- A workspace **template** arranges what exists; it doesn't add new sections.
- **Smaller gaps of the 0.11 polish line:** a failed outbound webhook delivery can't be resent by hand; chats can't be starred; a dropped folder isn't walked (use *Choose a folder*); *Signed-in devices* shows no program, machine or first sign-in; new passwords aren't compared with a list of common passwords from elsewhere. The line has not been walked through yet: see its [evidence record](../mindmap/technical/release-evidence-0.11.67.md).
- Archives are a copy, not a continuous sync. Assistant chats and the activity feed aren't in them (saved searches are).
- **Projects and the work around them have screens.** The Tasks and Projects tabs and the task and project pages cover projects, briefs, milestones, task numbers and pages, discussions, blockers, labels, states, the list, views and board, bulk changes, schedules, status updates and the CSV import; reminders arrive in your notifications. Two things stay in the [API](API.md#4a-projects-07): putting a task in a chosen milestone, and changing a schedule or reordering states. There is **no** Gantt chart or critical path, no resource or capacity accounting, no time tracking or budget, no sprint or velocity view, no portfolio across workspaces and no custom field types. A project never reads from or writes to another tracker: use the CSV export and import to move tasks, and see the [closing record](../mindmap/technical/release-evidence-0.7.20.md) for how projects sit next to an external tracker.
- `CODEOWNERS` owners are matched to members only when written as an email address; `@handles` and teams stay hints, and nobody is asked to review unless you press **Ask to review**.

---

## Quick reference

| I want to… | Go to |
|---|---|
| Find a file or phrase | **Retrieval** (or **Ctrl K**) |
| Ask a question and see sources | **Retrieval › Ask**, or the assistant |
| Keep a decision | Save an answer as a **memory card**, or write one in **Memory** |
| See what needs attention | **Review** |
| Check what has gone stale | **Health** and **Map** |
| Hand work to someone | **Tasks**, or `@mention` in a comment or a task |
| Bring in a codebase | **Evidence › Link repository**, or **Settings › Repositories** *(admins)* |
| Bring in a folder already on the server | **Evidence › Link folder** *(admins)* |
| Choose the AI models | **CAIRN administration › Workspaces** *(workspace admins)*, after a CAIRN administrator adds them and the organization chooses |
| Run the server | **System** *(system admins)* |

## 15. Details moved out of the panels

The panels keep one short line. What they used to say in full is here, word for word.

### Who may start AI actions

Answers, overviews, summaries and the assistant's AI actions send cited excerpts to the workspace's text provider. Choose which roles may start them. Image descriptions and search vectors are built in the background for everyone and are not affected.

### Issues and pull requests: detail

Keep a GitHub repository's or GitLab project's issues and pull (merge) requests, with their comments, reviews and commits, as searchable and citable evidence. Closed issues and abandoned requests are marked outdated and come back when reopened; merged ones stay. A read-only token is only needed for a private repository or a higher rate limit.

### Tracker address

A github.com or gitlab.com repository, or a self-hosted GitHub Enterprise Server or GitLab one. The server's operator names the hosts a tracker may be on.

### Tracker access token

A read-only token with access to issues; for Jira Cloud, the account's email and an API token written as email:token. It is stored encrypted and never shown again.

### What a workspace archive holds

One file with the evidence and its original files, folders, memory cards with their citations, tasks, comments and each file's lifecycle history, plus a manifest. People are carried by name and address, never by account. Settings that hold secrets (AI provider keys, repository and tracker tokens) are not included.

### Guests: detail

Guests are in this workspace without being in its organization. After the end date they cannot read, search, export or receive events, and their tokens stop reaching it. Renew by choosing a later day (up to a year ahead).

### Importing a workspace archive

Bring in a workspace exported from RepoMemo as a new workspace. The archive is checked first and nothing is written until you confirm. Comments, tasks and history are credited to you, with the original names kept in the text.

### What the trash keeps

Deleted memory cards come back with their revisions, approvals and review date; deleted uploaded files come back with the cards that cited them, indexed again. Comments, tasks and earlier versions of a file are not kept, and nothing from a repository or connector is.

### Publishing dialog

This is exactly the text that becomes public, as a copy: changing or deleting the original later changes nothing public. Comments, citations, people and file paths are never part of it.

### Cleaning up a workspace

Files, folders, repository and tracker links, memory cards, tasks, projects, chats, published pages and trash are removed for good. Members, settings and the activity history stay.

### The workspace briefing

CAIRN writes a short project briefing from the indexed evidence in a new chat, with its sources. Ask follow-up questions there, export the answer or save it as a memory.

### Who may change administrators

Add a registered RepoMemo user or update their role. Administrators cannot create, edit, or remove other administrators; owners retain the final authority.

### Settings access

Only workspace administrators and the owner can open settings. Your current role can still browse shared evidence, memory, and tasks.

### Workspace models

Your organization offers no model yet. An organization or CAIRN administrator chooses them; until then the workspace keeps its own provider below.

### The workspace default model

The model this workspace uses unless a person chooses another of those it offers. Without one, its own provider answers while the organization offers it, then the organization's default.

### Provider sign-in: detail

Use a public HTTPS issuer with authorization code, S256 PKCE, RS256 and client_secret_post support. All endpoints must share its origin. Password sign-in stays available unless you require the provider below.

### Break-glass administrators

One to five active system administrators, comma-separated, who keep password sign-in. You must have linked your own account to this provider first. Each use is recorded in the audit trail.

### Provider session limit

How long a provider sign-in can be renewed before the person must sign in at the provider again (1 to 720, default 12). This is the longest a disabled provider identity keeps access if the provider sends no logout notice.

### Group mappings

One per line: group | organization or workspace | target ID | role. Roles: admin or member for an organization; admin, member or viewer for a workspace. Ownership is never mapped, and memberships set directly are never changed or removed.

### Preview for a person

Shows what signing in with these groups would add, change or remove, without doing it. Leave empty to see only who would lose access to a mapping you removed.

### Mail settings: detail

The server sends invitations and notices through your mail server over TLS. Mail is never sent in plain text. Servers on a private address need the operator's say (<code>REPOMEMO_SMTP_ALLOWED_HOSTS</code>).

### Organization templates: detail

A template arranges the tabs, names and Overview a workspace starts with. It never changes who can see or do anything and never moves content. Saving a new version updates the workspaces that use it; each one keeps its own adjustments.

### Template file

Paste a template file, for example one exported from a workspace in Settings › Template. Its version must be one more than the newest saved (1 for a new template).

### Abilities

An ability uses only the tools ticked here, and only those the run already has. It never gives CAIRN a tool or a right the person lacks. Publishing makes a new version; the older ones are kept.

### Organization token budget

Counted from the stored runs of all the organization's workspaces, per calendar month. Its owners and admins are told at 80% and at 100%.

### CAIRN connections

The address is checked like a workspace's provider: only the hosts the server allows, and what CAIRN sends there goes only there. The key is never shown again.

### Models

Test fills the tools and the context size from the server. Correct them here when the test is wrong; testing again fills them again.

### Fallback model

Answers when this model times out, answers with a server error, is rate limited or has no credit left, for the rest of the run. If it fails too, its own fallback answers, three at most (V0.13.60). The answer says which model wrote it. A local model never falls back to a cloud one.

### Organization instructions for CAIRN

Read into every run in the organization's workspaces, after the rules and before a workspace's own CAIRN.md. They never change the rules or what a person may do. Each save is a new version, named in the run's trace. At most 4,000 characters.

### Knowledge workspace

Its current memory cards and verified playbooks are offered in the organization's other workspaces, only to the people who can read it.

### Strict citations

An answer about the workspace's content that cites nothing CAIRN read is not shown; CAIRN says it could not ground it and lists what it read.

### Audit export: detail

Every event of a range of days (UTC), oldest first, for an auditor or a log store. Leave both days empty for the whole trail. The export is recorded here, and a CSV cell that a spreadsheet could run as a formula is marked with an apostrophe.

### Backups: detail

A backup holds a consistent copy of the database, the stored files and the key file, made while the server runs. It sits in the data folder, so copy it to another machine for it to survive a lost disk, or set REPOMEMO_BACKUP_COPY_DIR and the server copies each backup there and checks the copy. Unless it is encrypted, protect it like the data; with REPOMEMO_BACKUP_KEY set, every file in it is sealed and restoring needs that same key, which is kept nowhere in the backup. Restoring never touches the running environment: it creates a new one, which you attach from the environment menu.

### Restoring a backup

The backup is copied into a new environment folder under workspace-data and checked: it must open. The running environment is not changed. Attach the new one from the environment menu when you want to use it.

### Maintenance: detail

Clears expired sessions and old jobs, deletes stored files nothing references, retries failed indexing and embeddings, and checkpoints the database.

### Password reset link

Send this link to ${resetLink.user.display_name} (${resetLink.user.email}) through a channel you trust. It lets whoever opens it choose the account's password, once, until ${formatTime(resetLink.expiresAt)}.

### Admin tokens: detail

An admin token can invite people, change roles, delete workspaces, repoint AI providers, link repositories, set webhooks, and export or import a workspace, as you. Give it only to a script that needs that, and keep it short-lived.

### Brief review

This is what CAIRN believes about the workspace. Correct or remove what is wrong; only what you approve is given to CAIRN.

### Invitation links: detail

For people without an account, or to send an access link. You get a link to pass on yourself; it works once, for this email address only, and expires after 7 days. They can create their account from it even when registration is closed.

### Linking a provider

No provider is linked. Linking needs you to be signed in here and to sign in at the provider; matching email addresses alone never link an account.

### Imported approvals

Decisions made on the server this workspace was imported from. They are a record only: nothing is approved here until someone here approves it.

### New workspace

Only an organization's owners and administrators can create its workspaces. Ask one of them, or create an organization of your own.

### Offboarding

Hands over what they own and their open tasks and reviews, then deactivates the account: sessions and tokens end and the invitations they sent are withdrawn. What they wrote stays attributed to them.

### Offboarding recipient

Must be able to open each workspace with open tasks and be a member of each place that changes owner. The check happens before anything changes.

### Reset code

From your authenticator app, or a recovery code. If you have neither, ask a system administrator to remove two-step sign-in.

### Routines: detail

A routine runs a request on a schedule as its owner, with read tools only, and posts the answer in a chat of its own and tells its owner. Administrators find every routine and the limits on them under **CAIRN administration › Routines**; usage and the history of changes are together under **Activity**, and **Setup** comes first while a workspace still waits for its brief.

### Token reach: detail

Every token that is not revoked or expired. A token limited to workspaces reaches only those; the rest reach every workspace their owner can open, until the owner limits them. Secrets are never shown.

### Two-step sign-in: detail

Adds a six-digit code from an authenticator app to your password. Without a code, even the right password does not sign you in, and neither does a password reset link. It does not apply when you sign in through your organization's provider.

### Needs review

Evidence this card cites has changed since it was written. Check what it says, edit it or its evidence, or confirm it as it is.

### Mentions: detail

Issues and pull requests whose text names this file, its symbols or the commit that last changed it, or that refer to this item by its number or address.

### Ending sessions: detail

Signed in on a shared or lost device? End every session at once, this one included. Changing your password also ends your sessions on other devices.

### Repository link

A folder on the server, anywhere inside the repository, or the https address of a repository on a host the server operator allows.

### Repository links: detail

Link git repositories to this workspace. RepoMemo reads what a branch has committed, never uncommitted changes or ignored files, and keeps every file in step with each sync. A link is a folder on the server; the server must be able to read it.

### Logging setup

What the server records and how long log files are kept. Each kind of log can be fine-tuned later in System › Settings › Logging.

### Task CSV: detail

Export the tasks you are looking at as a file a spreadsheet opens safely (a cell that looks like a formula is kept as text).

### Task CSV import

To bring tasks from another tool, choose its CSV, match its columns to a task's fields, and read the preview before anything is written.

### Workflow states: detail

Open, In progress, Blocked and Done always exist. A named state belongs to one of them, and reports count by that category.

## Privacy and help

**About RepoMemo**, in the account menu, shows the version and links to [privacy](../PRIVACY.md) (RepoMemo sends no telemetry),
[support](../SUPPORT.md) and [how to report a security problem](../SECURITY.md).
