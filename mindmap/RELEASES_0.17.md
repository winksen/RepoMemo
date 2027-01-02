# RepoMemo releases: 0.17 (for one person)

> **Current:** no 0.17 row is built yet · **Standing:** out of 1.0 since 2027-01-02

> **Theme:** One person can move their notes, files, reading and plans into RepoMemo, use it all day on any device, and leave with everything whenever they like · **Related:** [Roadmap](ROADMAP.md#the-lines-from-012-to-10) · [Plan to 1.0](plans/2026-12-23-road-to-1.0.md) · [Commit standard](../COMMIT_AND_RELEASE_BLUEPRINT.md)

**Changed on 2027-01-02**, after the [needs report](analysis/2027-01-01-market-needs-and-product-fit.md): This line is not part of 1.0: of the needs found, one person's private document chat had some of the weakest odds. The personal edition stays, as the quickest way to try RepoMemo. The rows are kept for a line after 1.0, or dropped at V0.15.86.

**Why:** There is no import from the tools people use today, no browser extension, nothing to install on a phone, no daily note, and the notes editor is a Markdown box.

**Status:** proposed on 2026-12-23. One commit per row, named `v0.17.N Title`. Read the code before building a row: if its *done when* already holds, mark it dropped and say so. Split a row that is too large and renumber only unshipped rows. Each built row sets the product version to its own number and updates the changelog, this index, the roadmap and the guides in the same commit.

**Tracks:** FV. Capture without thinking (V0.17.1 to V0.17.14) · FW. Notes worth writing in (V0.17.15 to V0.17.39) · FX. Each day (V0.17.40 to V0.17.47) · FY. Links between things (V0.17.48 to V0.17.55) · FZ. Coming from another tool (V0.17.56 to V0.17.79) · GA. Leaving whenever you like (V0.17.80 to V0.17.85) · GB. In the browser (V0.17.86 to V0.17.98) · GC. On a phone (V0.17.99 to V0.17.113) · GD. Reading (V0.17.114 to V0.17.124) · GE. Plans and time (V0.17.125 to V0.17.137) · GF. Papers and files of a life (V0.17.138 to V0.17.146) · GG. Study and research (V0.17.147 to V0.17.161) · GH. Looking back (V0.17.162 to V0.17.167) · GI. CAIRN for one person (V0.17.168 to V0.17.177) · GJ. Comfort (V0.17.178 to V0.17.185) · GK. Private by default (V0.17.186 to V0.17.190) · GL. The first week (V0.17.191 to V0.17.196) · GM. Closing (V0.17.197 to V0.17.199).

**Entry:** The personal edition installs on Windows and Linux (0.15).

**Exit:** A person imports an existing collection, works in it for two weeks from a computer and a phone, and exports it whole, with each problem recorded.

**Scope control:** One account and the same product as a team's, with nothing sold separately. The phone gets the installable web app, not a store app. Files stay ordinary files that other programs can read.

**Type:** ✨ Feature · 🔧 Enhancement · 🐞 Fix · 🔒 Security · 📘 Update (docs, process, evidence, release).
**Status:** ✅ shipped (with date) · 🧪 built, not validated · 🔄 in progress · 🔜 planned.

## Every release

| Release | Status | Track | Type | Area | What changes | Done when |
|---|---|---|---|---|---|---|
| **V0.17.0** | 🔜 | FV. Capture without thinking | 📘 | The line opens | Read this index against the code, drop rows that already hold, take the decisions below and record what the 0.16 line left | Every row still describes a gap in the code, and each decision has its date |
| **V0.17.1** | 🔜 | FV. Capture without thinking | ✨ | Quick note from any page | Open a small note box with one key and file it later | The note is saved before anything is asked |
| **V0.17.2** | 🔜 | FV. Capture without thinking | ✨ | Capture inbox emptied fast | Walk through captured things with keep, file, task and delete by key | Thirty items take under five minutes |
| **V0.17.3** | 🔜 | FV. Capture without thinking | ✨ | Save a link with its page | Keep the title, text and picture of an address with where it came from | The page reads offline after its site is gone |
| **V0.17.4** | 🔜 | FV. Capture without thinking | ✨ | Photos as notes | Take or drop a photo, read its text and suggest a title | A whiteboard is found by its words |
| **V0.17.5** | 🔜 | FV. Capture without thinking | ✨ | Voice notes | Record, transcribe locally or by the chosen provider and keep the sound | A two-minute memo becomes a titled note |
| **V0.17.6** | 🔜 | FV. Capture without thinking | ✨ | Capture by mail | Give a person a private address that files messages and attachments, on servers with mail set up | A forwarded mail arrives with its sender and date |
| **V0.17.7** | 🔜 | FV. Capture without thinking | ✨ | Scan paper with a phone | Straighten and join pages into one PDF | Three photos make one readable file |
| **V0.17.8** | 🔜 | FV. Capture without thinking | 🔧 | Capture keeps its place | Record the page, app or person a capture came from | Every note can say its source |
| **V0.17.9** | 🔜 | FV. Capture without thinking | 🔧 | Suggested place | Suggest a folder and labels from similar notes, without a model when there is none | A suggestion is right more often than not on the test set |
| **V0.17.10** | 🔜 | FV. Capture without thinking | 🔧 | Rules for captures | File captures from an address, site or label by a rule | A rule shows what it would do before it is on |
| **V0.17.11** | 🔜 | FV. Capture without thinking | 🔧 | Same thing captured twice | Notice a page or file already here and offer to update it | No silent copy is made |
| **V0.17.12** | 🔜 | FV. Capture without thinking | 🔧 | Undo a capture | Take back the last capture for ten seconds | Nothing of it remains |
| **V0.17.13** | 🔜 | FV. Capture without thinking | ✨ | Templates for notes | Offer note templates with fields such as date and person | A meeting note opens filled in |
| **V0.17.14** | 🔜 | FV. Capture without thinking | 🔧 | Capture API | Let a personal token add notes, links and files | A phone shortcut can capture with two actions |
| **V0.17.15** | 🔜 | FW. Notes worth writing in | ✨ | Live formatting | Show headings, lists, links and code formatted while the text stays Markdown | The saved file is the same Markdown a plain editor would write |
| **V0.17.16** | 🔜 | FW. Notes worth writing in | 🔧 | Slash menu | Insert headings, tables, tasks, dates and files from one key | All of it works from the keyboard |
| **V0.17.17** | 🔜 | FW. Notes worth writing in | 🔧 | Tables edited as tables | Add, move and sort rows and columns | The Markdown stays aligned and valid |
| **V0.17.18** | 🔜 | FW. Notes worth writing in | 🔧 | Tasks inside notes | Tick a line in a note and see it with other tasks | Both places agree |
| **V0.17.19** | 🔜 | FW. Notes worth writing in | 🔧 | Pictures in place | Paste, resize and caption a picture | The file keeps an ordinary picture link |
| **V0.17.20** | 🔜 | FW. Notes worth writing in | 🔧 | Link while typing | Suggest notes, files, people and tasks after two brackets | A renamed target keeps its links |
| **V0.17.21** | 🔜 | FW. Notes worth writing in | 🔧 | Preview on a link | Show the target on hover or focus | It never covers what is being read |
| **V0.17.22** | 🔜 | FW. Notes worth writing in | 🔧 | Embed a note or part | Show another note inside this one | A change shows in both and a loop is refused |
| **V0.17.23** | 🔜 | FW. Notes worth writing in | 🔧 | Headings fold and outline | Fold sections and jump by an outline | The outline follows the cursor |
| **V0.17.24** | 🔜 | FW. Notes worth writing in | 🔧 | Code blocks with language | Highlight and copy code, with the language kept | Twenty languages are checked |
| **V0.17.25** | 🔜 | FW. Notes worth writing in | 🔧 | Maths and diagrams | Draw LaTeX and Mermaid as typed | An error shows its line and keeps the text |
| **V0.17.26** | 🔜 | FW. Notes worth writing in | 🔧 | Callouts and footnotes | Support the common Markdown forms | Notes from Obsidian look right |
| **V0.17.27** | 🔜 | FW. Notes worth writing in | 🔧 | Properties at the top | Edit front matter as fields | Unknown fields are kept untouched |
| **V0.17.28** | 🔜 | FW. Notes worth writing in | 🔧 | Find and replace in a note | Search with case, words and patterns | Replace all can be undone once |
| **V0.17.29** | 🔜 | FW. Notes worth writing in | 🔧 | Undo that remembers | Keep undo after leaving a note and coming back | The last hundred steps return |
| **V0.17.30** | 🔜 | FW. Notes worth writing in | 🔧 | Saved all the time | Save while typing and show the state quietly | A closed tab loses nothing |
| **V0.17.31** | 🔜 | FW. Notes worth writing in | 🔧 | Two devices, one note | Merge edits that do not touch and show both where they do | No text is lost in the test cases |
| **V0.17.32** | 🔜 | FW. Notes worth writing in | 🔧 | History of a note | Browse versions by day and take back a part | The version taken back is itself undoable |
| **V0.17.33** | 🔜 | FW. Notes worth writing in | 🔧 | Long notes stay quick | Edit a note of a hundred thousand words | Typing keeps up on the reference machine |
| **V0.17.34** | 🔜 | FW. Notes worth writing in | 🔧 | Writing without distraction | Hide everything but the text and keep the line in the middle | One key enters and leaves |
| **V0.17.35** | 🔜 | FW. Notes worth writing in | 🔧 | Spelling and languages | Set the language by note and keep a personal dictionary | English, French and Arabic are checked |
| **V0.17.36** | 🔜 | FW. Notes worth writing in | 🔧 | Word count and reading time | Show them on request | They ignore code and front matter |
| **V0.17.37** | 🔜 | FW. Notes worth writing in | 🔧 | Export a note | Save as PDF, Word, HTML or Markdown with pictures | Links to other notes become titles |
| **V0.17.38** | 🔜 | FW. Notes worth writing in | 🔧 | Editor by keyboard and reader | Test the editor with a screen reader and without a mouse | Each control has a name and a shortcut |
| **V0.17.39** | 🔜 | FW. Notes worth writing in | 🔧 | Plain text for those who prefer it | Keep the raw Markdown view with one switch | The choice is remembered |
| **V0.17.40** | 🔜 | FX. Each day | ✨ | Daily note | Open today's note with one key, from a template | A day without writing leaves no file |
| **V0.17.41** | 🔜 | FX. Each day | 🔧 | Calendar of notes | Move between days, weeks and months | Days with notes are marked |
| **V0.17.42** | 🔜 | FX. Each day | 🔧 | Weekly and monthly notes | Offer the same for longer spans | Each links to the days in it |
| **V0.17.43** | 🔜 | FX. Each day | 🔧 | Today, gathered | Show today's tasks, meetings, captures and changes beside the note | Each opens in place |
| **V0.17.44** | 🔜 | FX. Each day | 🔧 | On this day | Show what was written a year ago, if wanted | It is off until chosen |
| **V0.17.45** | 🔜 | FX. Each day | 🔧 | Journal kept private | Keep a folder out of sharing, CAIRN and exports to others | Tests prove each |
| **V0.17.46** | 🔜 | FX. Each day | 🔧 | Log a line from anywhere | Add a line with the time to today's note | It works from the palette, the phone and the API |
| **V0.17.47** | 🔜 | FX. Each day | 🔧 | Carry on tomorrow | Offer unfinished lines the next day | Nothing moves without a yes |
| **V0.17.48** | 🔜 | FY. Links between things | ✨ | Backlinks panel | Show what links to a note with the words around it | It updates as links change |
| **V0.17.49** | 🔜 | FY. Links between things | 🔧 | Mentions without a link | Point out notes naming this title and link them in one click | Common words are left out |
| **V0.17.50** | 🔜 | FY. Links between things | 🔧 | Broken links listed | List links to nothing with a likely target | A bulk repair shows each change first |
| **V0.17.51** | 🔜 | FY. Links between things | 🔧 | Map around one note | Draw its neighbours by distance | A hundred neighbours stay readable |
| **V0.17.52** | 🔜 | FY. Links between things | 🔧 | Tags in text | Read `#tags` as labels, nested ones included | Both forms filter the same |
| **V0.17.53** | 🔜 | FY. Links between things | 🔧 | Rename keeps links | Update links when a note or folder is renamed or moved | A rename across five hundred links is one undoable step |
| **V0.17.54** | 🔜 | FY. Links between things | 🔧 | Aliases | Let a note answer to other names | Search and link suggestions use them |
| **V0.17.55** | 🔜 | FY. Links between things | 🔧 | Collections by rule | Keep a list defined by a search | It can be sorted, pinned and shared |
| **V0.17.56** | 🔜 | FZ. Coming from another tool | ✨ | Import: Obsidian | Read Obsidian vaults with links, embeds, properties, tags and attachments, keep dates and show a report of what could not be kept | A real export of the tool, with its private words replaced, imports twice without a copy |
| **V0.17.57** | 🔜 | FZ. Coming from another tool | ✨ | Import: Notion | Read Notion exports with pages, databases as tables and pictures, keep dates and show a report of what could not be kept | A real export of the tool, with its private words replaced, imports twice without a copy |
| **V0.17.58** | 🔜 | FZ. Coming from another tool | ✨ | Import: Evernote | Read Evernote `.enex` files with notebooks, tags and attachments, keep dates and show a report of what could not be kept | A real export of the tool, with its private words replaced, imports twice without a copy |
| **V0.17.59** | 🔜 | FZ. Coming from another tool | ✨ | Import: OneNote | Read OneNote exports with sections and pictures, keep dates and show a report of what could not be kept | A real export of the tool, with its private words replaced, imports twice without a copy |
| **V0.17.60** | 🔜 | FZ. Coming from another tool | ✨ | Import: Apple Notes | Read Apple Notes exports with folders and pictures, keep dates and show a report of what could not be kept | A real export of the tool, with its private words replaced, imports twice without a copy |
| **V0.17.61** | 🔜 | FZ. Coming from another tool | ✨ | Import: Google Keep | Read Google Keep archives with lists, labels and pictures, keep dates and show a report of what could not be kept | A real export of the tool, with its private words replaced, imports twice without a copy |
| **V0.17.62** | 🔜 | FZ. Coming from another tool | ✨ | Import: Joplin | Read Joplin exports with notebooks and resources, keep dates and show a report of what could not be kept | A real export of the tool, with its private words replaced, imports twice without a copy |
| **V0.17.63** | 🔜 | FZ. Coming from another tool | ✨ | Import: Logseq | Read Logseq graphs with journals and block links, keep dates and show a report of what could not be kept | A real export of the tool, with its private words replaced, imports twice without a copy |
| **V0.17.64** | 🔜 | FZ. Coming from another tool | ✨ | Import: Roam | Read Roam exports with daily notes and block links, keep dates and show a report of what could not be kept | A real export of the tool, with its private words replaced, imports twice without a copy |
| **V0.17.65** | 🔜 | FZ. Coming from another tool | ✨ | Import: Bear | Read Bear exports with tags and pictures, keep dates and show a report of what could not be kept | A real export of the tool, with its private words replaced, imports twice without a copy |
| **V0.17.66** | 🔜 | FZ. Coming from another tool | ✨ | Import: Simplenote | Read Simplenote exports with tags and dates, keep dates and show a report of what could not be kept | A real export of the tool, with its private words replaced, imports twice without a copy |
| **V0.17.67** | 🔜 | FZ. Coming from another tool | ✨ | Import: Google Docs | Read Google Takeout documents with folders, keep dates and show a report of what could not be kept | A real export of the tool, with its private words replaced, imports twice without a copy |
| **V0.17.68** | 🔜 | FZ. Coming from another tool | ✨ | Import: Readwise | Read Readwise highlights with book, author and place, keep dates and show a report of what could not be kept | A real export of the tool, with its private words replaced, imports twice without a copy |
| **V0.17.69** | 🔜 | FZ. Coming from another tool | ✨ | Import: Pocket | Read reading lists saved from Pocket and similar tools, keep dates and show a report of what could not be kept | A real export of the tool, with its private words replaced, imports twice without a copy |
| **V0.17.70** | 🔜 | FZ. Coming from another tool | ✨ | Import: Bookmarks | Read browser bookmark files with folders, keep dates and show a report of what could not be kept | A real export of the tool, with its private words replaced, imports twice without a copy |
| **V0.17.71** | 🔜 | FZ. Coming from another tool | ✨ | Import: Zotero | Read Zotero libraries with items, notes and PDFs, keep dates and show a report of what could not be kept | A real export of the tool, with its private words replaced, imports twice without a copy |
| **V0.17.72** | 🔜 | FZ. Coming from another tool | ✨ | Import: Kindle | Read Kindle clippings by book, keep dates and show a report of what could not be kept | A real export of the tool, with its private words replaced, imports twice without a copy |
| **V0.17.73** | 🔜 | FZ. Coming from another tool | ✨ | Import: Todoist | Read Todoist exports with projects, dates and labels, keep dates and show a report of what could not be kept | A real export of the tool, with its private words replaced, imports twice without a copy |
| **V0.17.74** | 🔜 | FZ. Coming from another tool | ✨ | Import: Trello | Read Trello boards with lists, checklists and dates, keep dates and show a report of what could not be kept | A real export of the tool, with its private words replaced, imports twice without a copy |
| **V0.17.75** | 🔜 | FZ. Coming from another tool | ✨ | Import: Day One | Read Day One journals with dates, places and photos, keep dates and show a report of what could not be kept | A real export of the tool, with its private words replaced, imports twice without a copy |
| **V0.17.76** | 🔜 | FZ. Coming from another tool | 🔧 | Import preview | Show counts, folders and problems before anything is written | Cancelling leaves nothing |
| **V0.17.77** | 🔜 | FZ. Coming from another tool | 🔧 | Large imports | Import a hundred thousand notes in the background and resume after a stop | The page shows what is done and left |
| **V0.17.78** | 🔜 | FZ. Coming from another tool | 🔧 | Undo an import | Remove what one import added and nothing changed since | Edited notes are kept and listed |
| **V0.17.79** | 🔜 | FZ. Coming from another tool | 🔧 | Look like home | Offer the folder layout and shortcuts of the tool a person came from | A person from Obsidian finds five usual keys |
| **V0.17.80** | 🔜 | GA. Leaving whenever you like | ✨ | Everything as files | Export all notes, files, tasks and cards as folders with Markdown and originals | Obsidian opens the result with links working |
| **V0.17.81** | 🔜 | GA. Leaving whenever you like | 🔧 | Export on a schedule | Write that folder daily to a place the person chooses | Only what changed is written |
| **V0.17.82** | 🔜 | GA. Leaving whenever you like | 🔧 | A folder kept in step | Mirror a workspace to a folder both ways, chosen by the person | An edit on either side arrives and a conflict keeps both |
| **V0.17.83** | 🔜 | GA. Leaving whenever you like | 🔧 | Tasks and dates out | Export tasks as CSV and calendar files | A calendar program opens them |
| **V0.17.84** | 🔜 | GA. Leaving whenever you like | 🔧 | Export you can check | Add a count and a check file to every export | A command says whether a copy is complete |
| **V0.17.85** | 🔜 | GA. Leaving whenever you like | 🔧 | Close the account | Delete everything after a last export, with what stays named | A test finds nothing of the person after it |
| **V0.17.86** | 🔜 | GB. In the browser | ✨ | Extension: save the page | Save an article, a selection or a screenshot to a chosen workspace | It works on Chrome, Edge and Firefox |
| **V0.17.87** | 🔜 | GB. In the browser | 🔧 | Extension: pair with a code | Connect to a server or the personal edition with a code and its own token | The token can be withdrawn from Settings |
| **V0.17.88** | 🔜 | GB. In the browser | 🔧 | Extension: clean articles | Keep the text and pictures without menus and advertising | Fifty saved pages are readable |
| **V0.17.89** | 🔜 | GB. In the browser | 🔧 | Extension: pages behind a sign-in | Save what is on screen, only when asked | No cookie or password leaves the browser |
| **V0.17.90** | 🔜 | GB. In the browser | 🔧 | Extension: highlight and note | Highlight on a page and keep it with a link to the place | The highlight shows again on the next visit |
| **V0.17.91** | 🔜 | GB. In the browser | 🔧 | Extension: already saved | Mark a page already kept | The check sends no address elsewhere than the person's own server |
| **V0.17.92** | 🔜 | GB. In the browser | 🔧 | Extension: search | Search RepoMemo from the address bar | Two letters and a space start it |
| **V0.17.93** | 🔜 | GB. In the browser | 🔧 | Extension: tasks from a page | Make a task with the page attached | Mail and tracker pages keep their title |
| **V0.17.94** | 🔜 | GB. In the browser | 🔧 | Extension: PDFs | Save a PDF open in the browser as the file itself | Its source address is kept |
| **V0.17.95** | 🔜 | GB. In the browser | 🔧 | Extension: tabs together | Save all tabs of a window as a reading list | One click opens them again |
| **V0.17.96** | 🔜 | GB. In the browser | 🔧 | Extension: offline | Keep captures until the server is back | None is lost over a restart |
| **V0.17.97** | 🔜 | GB. In the browser | 🔧 | Extension: few permissions | Ask only for the page in front and explain it | The store's review page lists nothing broad |
| **V0.17.98** | 🔜 | GB. In the browser | 🔧 | Extension in the stores | Build, sign and submit from the release workflow | The stores' versions match the release |
| **V0.17.99** | 🔜 | GC. On a phone | ✨ | Install the web app | Add the manifest, icons and start page | It installs on Android and iPhone and opens full screen |
| **V0.17.100** | 🔜 | GC. On a phone | 🔧 | Opens without a network | Keep the app itself and recent pages for offline use | A flight shows the last week's notes |
| **V0.17.101** | 🔜 | GC. On a phone | 🔧 | Write without a network | Keep new notes, ticks and photos until there is one | They arrive once and in order |
| **V0.17.102** | 🔜 | GC. On a phone | 🔧 | Share to RepoMemo | Accept text, links, pictures and files from the phone's share menu | Two taps save a photo |
| **V0.17.103** | 🔜 | GC. On a phone | 🔧 | Pages for one hand | Move the main actions to the bottom and keep lists simple | The core journeys work with a thumb at 360 pixels |
| **V0.17.104** | 🔜 | GC. On a phone | 🔧 | Notes on a phone | Give the editor a toolbar above the keyboard | Lists, tasks and links need no symbols |
| **V0.17.105** | 🔜 | GC. On a phone | 🔧 | Notices on a phone | Send push notices for what the person chose, carrying no content | A tap opens the right place |
| **V0.17.106** | 🔜 | GC. On a phone | 🔧 | Camera and microphone | Use both inside the app with permission asked at first use | Refusing leaves everything else working |
| **V0.17.107** | 🔜 | GC. On a phone | 🔧 | Pull to refresh, swipe to act | Add the gestures people expect with a visible button for each | No action exists only as a gesture |
| **V0.17.108** | 🔜 | GC. On a phone | 🔧 | Data on a phone protected | Limit what is kept, encrypt it and clear it on sign-out | A signed-out phone holds nothing readable |
| **V0.17.109** | 🔜 | GC. On a phone | 🔧 | Lock on a phone | Ask for the phone's own unlock after a time, if wanted | Content is hidden in the app switcher |
| **V0.17.110** | 🔜 | GC. On a phone | ✨ | Phone with the personal edition | Pair a phone on the same network with a code, off by default | Only the paired phone connects and it can be removed |
| **V0.17.111** | 🔜 | GC. On a phone | 🔧 | Tablets | Use the wide layout with touch targets | Reading and notes sit side by side |
| **V0.17.112** | 🔜 | GC. On a phone | 🔧 | Slow and costly networks | Load text first and ask before large files | A page opens on a slow connection in the target time |
| **V0.17.113** | 🔜 | GC. On a phone | 🔧 | Phone browsers tested | Run the phone journeys on both engines in CI | A break on one stops the merge |
| **V0.17.114** | 🔜 | GD. Reading | ✨ | Reading list | Keep things to read with progress and time | The next one is a key away |
| **V0.17.115** | 🔜 | GD. Reading | 🔧 | Reader view | Read any page, PDF or document with chosen width, size and theme | The place is kept between devices |
| **V0.17.116** | 🔜 | GD. Reading | 🔧 | Highlights and margin notes | Mark passages in several colours with a note | They become evidence with their place |
| **V0.17.117** | 🔜 | GD. Reading | 🔧 | Highlights gathered | Show all highlights of a book, author or topic | They export as a note |
| **V0.17.118** | 🔜 | GD. Reading | 🔧 | PDF annotations read | Import marks made in other PDF readers | Each keeps its page |
| **V0.17.119** | 🔜 | GD. Reading | 🔧 | Books | Read EPUB with chapters and progress | A long book opens at its last place |
| **V0.17.120** | 🔜 | GD. Reading | 🔧 | Listen | Read a page aloud with the system's voice | It continues in the background and shows the place |
| **V0.17.121** | 🔜 | GD. Reading | 🔧 | Feeds | Follow a site's feed into the reading list, within limits | A dead feed says so once |
| **V0.17.122** | 🔜 | GD. Reading | 🔧 | Summaries when asked | Offer a short summary with its places | Each sentence opens its passage |
| **V0.17.123** | 🔜 | GD. Reading | 🔧 | Definitions | Show the glossary's meaning or a note on a selected word | It works offline |
| **V0.17.124** | 🔜 | GD. Reading | 🔧 | Citation of a source | Copy a citation in the common styles from a saved work | Missing fields are asked once |
| **V0.17.125** | 🔜 | GE. Plans and time | ✨ | My tasks in one place | Show tasks from every workspace, note and tracker | One change updates its source or says it cannot |
| **V0.17.126** | 🔜 | GE. Plans and time | 🔧 | Dates in words | Read *next Friday at 3* in English and French | The result is shown before saving |
| **V0.17.127** | 🔜 | GE. Plans and time | 🔧 | Repeating tasks that fit | Repeat by day, weekday, month end or after completion | Twenty cases are tested over a year |
| **V0.17.128** | 🔜 | GE. Plans and time | 🔧 | Reminders at a time | Remind by notice, mail or push at a chosen time | It arrives once, also after sleep |
| **V0.17.129** | 🔜 | GE. Plans and time | 🔧 | Someday and waiting | Keep tasks without a date apart from today | They return in the weekly review |
| **V0.17.130** | 🔜 | GE. Plans and time | 🔧 | Plan a day | Order today's tasks and see their time | What does not fit is said |
| **V0.17.131** | 🔜 | GE. Plans and time | 🔧 | Focus on one task | Show one task with its notes and a timer | Time spent is kept if wanted |
| **V0.17.132** | 🔜 | GE. Plans and time | 🔧 | Calendar beside tasks | Show a read-only calendar from an address or file | Its events never leave the server |
| **V0.17.133** | 🔜 | GE. Plans and time | 🔧 | Tasks into a calendar | Offer a private calendar address of dated tasks | It can be withdrawn |
| **V0.17.134** | 🔜 | GE. Plans and time | 🔧 | Habits | Track a repeating thing by day without pressure | A missed day is a blank, not a scolding |
| **V0.17.135** | 🔜 | GE. Plans and time | 🔧 | Goals with evidence | Tie notes and tasks to a goal | Its page shows what moved it |
| **V0.17.136** | 🔜 | GE. Plans and time | 🔧 | Projects for one | Hide what only teams need when a workspace has one member | Inviting someone brings it back |
| **V0.17.137** | 🔜 | GE. Plans and time | 🔧 | Quick entry of many tasks | Paste a list and get tasks | Indented lines become subtasks |
| **V0.17.138** | 🔜 | GF. Papers and files of a life | 🔧 | Documents with an end date | Find dates in contracts, warranties and identity papers and offer a reminder | The date links to its line and nothing is set without a yes |
| **V0.17.139** | 🔜 | GF. Papers and files of a life | 🔧 | Receipts and invoices | Read shop, date and total into fields | A year exports as a table |
| **V0.17.140** | 🔜 | GF. Papers and files of a life | 🔧 | A name that says something | Suggest file names from their content | A rename is a list to accept, with undo |
| **V0.17.141** | 🔜 | GF. Papers and files of a life | 🔧 | Tidy a big folder | Group copies, old versions and unsorted files with a plan to accept | Nothing moves before the plan is accepted |
| **V0.17.142** | 🔜 | GF. Papers and files of a life | 🔧 | Paper and digital together | Note where the paper original is | Search answers with the shelf |
| **V0.17.143** | 🔜 | GF. Papers and files of a life | 🔧 | Folder watched for one | Take new files from Downloads or a scanner folder by rule | Each arrives once with its source |
| **V0.17.144** | 🔜 | GF. Papers and files of a life | 🔧 | Papers for someone else | Share a folder with one person with an end date | It closes by itself |
| **V0.17.145** | 🔜 | GF. Papers and files of a life | 🔧 | If something happens | Prepare a sealed export for a trusted person | It opens only with both parts of its key |
| **V0.17.146** | 🔜 | GF. Papers and files of a life | 🔧 | Photos kept light | Keep date and place of photos and make small previews | A thousand photos open quickly and place can be removed |
| **V0.17.147** | 🔜 | GG. Study and research | 🔧 | Papers by their number | Fetch title, authors and year from a DOI or arXiv number, when allowed | A paper is cited without typing |
| **V0.17.148** | 🔜 | GG. Study and research | 🔧 | Paper read with its parts | Recognise abstract, methods, figures and references | A question can be limited to methods |
| **V0.17.149** | 🔜 | GG. Study and research | 🔧 | References followed | List a paper's references and mark those already here | One click adds the rest to the reading list |
| **V0.17.150** | 🔜 | GG. Study and research | 🔧 | Bibliography out | Export BibTeX, RIS and common styles | A document processor accepts them |
| **V0.17.151** | 🔜 | GG. Study and research | 🔧 | Compare papers | Fill a table across chosen papers with a cited cell for each | Empty cells say *not found* |
| **V0.17.152** | 🔜 | GG. Study and research | 🔧 | Quotes gathered | Keep quotes by theme with their page | A draft can insert one with its citation |
| **V0.17.153** | 🔜 | GG. Study and research | 🔧 | Course workspace | Offer lectures, readings, tasks and cards by course | The template passes its check |
| **V0.17.154** | 🔜 | GG. Study and research | 🔧 | Cards from a lecture | Suggest cards from notes, each with its passage | Accepting ten takes under two minutes |
| **V0.17.155** | 🔜 | GG. Study and research | 🔧 | Lab notebook | Keep dated entries that can be added to and not silently changed | Each correction shows what it corrects |
| **V0.17.156** | 🔜 | GG. Study and research | 🔧 | Outline to chapters | Arrange notes under an outline and export one document | Order, pictures and citations hold |
| **V0.17.157** | 🔜 | GG. Study and research | 🔧 | Sources judged | Note how far a source is trusted and why | CAIRN says when an answer rests on a weak one |
| **V0.17.158** | 🔜 | GG. Study and research | 🔧 | Literature search log | Keep what was searched, where and when | It exports as the table a review needs |
| **V0.17.159** | 🔜 | GG. Study and research | 🔧 | Questions I am working on | Keep open questions with the evidence for and against | New files that bear on one are pointed out |
| **V0.17.160** | 🔜 | GG. Study and research | 🔧 | Same note, two languages | Keep a translation beside a note and mark it when the original changes | Both are found by either language |
| **V0.17.161** | 🔜 | GG. Study and research | 🔧 | Teach it back | Ask questions about chosen notes and show where the answer is | Wrong answers become cards if wanted |
| **V0.17.162** | 🔜 | GH. Looking back | ✨ | Weekly review | Walk through captures, open tasks, stale notes and next week | It takes ten minutes and keeps its place |
| **V0.17.163** | 🔜 | GH. Looking back | 🔧 | What I worked on | List a week's notes, files and tasks as a draft report | Each line links to its source |
| **V0.17.164** | 🔜 | GH. Looking back | 🔧 | Notes that fade | Suggest old notes worth rereading or removing | A no is remembered |
| **V0.17.165** | 🔜 | GH. Looking back | 🔧 | Recall cards from notes | Turn a passage into a question in one step | Reviews are spaced as the cards are today |
| **V0.17.166** | 🔜 | GH. Looking back | 🔧 | Year in review | Show counts and topics for the person alone | It is computed here and never shared by itself |
| **V0.17.167** | 🔜 | GH. Looking back | 🔧 | Loose ends | List notes without a link, label or folder | Each has three actions |
| **V0.17.168** | 🔜 | GI. CAIRN for one person | 🔧 | Ask my notes | Answer from everything a person has, across their workspaces | Each sentence cites a note |
| **V0.17.169** | 🔜 | GI. CAIRN for one person | 🔧 | Write with me | Rewrite, shorten, translate or continue a selection as a suggestion | Nothing changes without accepting it |
| **V0.17.170** | 🔜 | GI. CAIRN for one person | 🔧 | Titles, labels and links suggested | Suggest them after saving, quietly | All can be refused at once |
| **V0.17.171** | 🔜 | GI. CAIRN for one person | 🔧 | From notes to a draft | Build an outline and a draft from chosen notes | The draft lists its sources |
| **V0.17.172** | 🔜 | GI. CAIRN for one person | 🔧 | Talk to CAIRN | Ask by voice and hear the answer | It works with local speech where installed |
| **V0.17.173** | 🔜 | GI. CAIRN for one person | 🔧 | Personal routines | Offer routines such as a morning brief or a weekly summary | Each shows what it read and cost |
| **V0.17.174** | 🔜 | GI. CAIRN for one person | 🔧 | Memory I can see | Show what CAIRN remembers about a person in plain sentences | One click corrects or forgets it |
| **V0.17.175** | 🔜 | GI. CAIRN for one person | 🔧 | Which AI, in one page | Show the model for each kind of work, local or cloud, for one person | A change takes two clicks |
| **V0.17.176** | 🔜 | GI. CAIRN for one person | 🔧 | Useful without AI | Give suggestions, links and reviews by rules where no model is set | Each feature says which it used |
| **V0.17.177** | 🔜 | GI. CAIRN for one person | 🔧 | Small local models | Test the personal features on models that run in 8 GB | The page lists which work |
| **V0.17.178** | 🔜 | GJ. Comfort | 🔧 | Text size and width | Set reading size, line width and font for the whole app | The choice follows the account |
| **V0.17.179** | 🔜 | GJ. Comfort | 🔧 | Start where I left | Open the last page and scroll place | It can be set to Today instead |
| **V0.17.180** | 🔜 | GJ. Comfort | 🔧 | Pinned things | Pin notes, searches and projects to the side | They reorder by drag and by key |
| **V0.17.181** | 🔜 | GJ. Comfort | 🔧 | Tabs and split view | Open two notes side by side | The pair is remembered |
| **V0.17.182** | 🔜 | GJ. Comfort | 🔧 | Shortcuts of my own | Change shortcuts and see conflicts | A reset returns the defaults |
| **V0.17.183** | 🔜 | GJ. Comfort | 🔧 | Themes | Offer a few neutral themes that pass contrast | Every one is checked by the contrast test |
| **V0.17.184** | 🔜 | GJ. Comfort | 🔧 | Tidy sidebar | Hide sections a person does not use | Search and the palette still reach them |
| **V0.17.185** | 🔜 | GJ. Comfort | 🔧 | Sample removed in one click | Remove the example content without a trace | Nothing the person made is touched |
| **V0.17.186** | 🔜 | GK. Private by default | 🔧 | Nothing sent anywhere | List every address the personal edition can contact and when | A capture of an hour's use shows no other |
| **V0.17.187** | 🔜 | GK. Private by default | 🔧 | Encrypted at rest for one | Encrypt the personal data folder with a key in the system's store | A copied folder does not open |
| **V0.17.188** | 🔜 | GK. Private by default | 🔧 | Share one thing | Share a note by a link with an end date from a personal server that is reachable | The page shows only that note |
| **V0.17.189** | 🔜 | GK. Private by default | 🔧 | Backups a person understands | Show the last backup, where it is and how to go back | A restore is tried from the page |
| **V0.17.190** | 🔜 | GK. Private by default | 🔧 | Move to a team server | Send a chosen workspace to a team and keep the rest | Links and dates arrive and private folders do not |
| **V0.17.191** | 🔜 | GL. The first week | ✨ | First run in three choices | Ask what a person wants to bring, which AI, and a look | A useful page appears within five minutes |
| **V0.17.192** | 🔜 | GL. The first week | 🔧 | Tips when useful | Show a tip once, at the moment it helps | All can be turned off at once |
| **V0.17.193** | 🔜 | GL. The first week | 🔧 | Try with my own folder | Index a chosen folder without copying or changing it | The person searches their own files in minutes |
| **V0.17.194** | 🔜 | GL. The first week | 🔧 | Templates for a life | Offer study, research, home, job search and writing workspaces | Each passes the template check |
| **V0.17.195** | 🔜 | GL. The first week | 🔧 | Checklist of first steps | Show five steps that tick themselves | It leaves when done or dismissed |
| **V0.17.196** | 🔜 | GL. The first week | 📘 | Guide for one person | Write the guide from install to a month's use | A person outside the project follows it |
| **V0.17.197** | 🔜 | GM. Closing | 🔧 | Two weeks with it | Have three people move in, note each problem and fix what stops them | The list and its fixes are recorded |
| **V0.17.198** | 🔜 | GM. Closing | 📘 | Security review of 0.17 | Review the extension, the phone, pairing, imports and shares | Every finding is fixed or has a row |
| **V0.17.199** | 🔜 | GM. Closing | 📘 | Walkthrough of 0.17 | Import, write, plan, read, capture on a phone and export | Each step has a pass or a note |

## Decisions to agree before V0.17.1

| # | Decision | Options | Proposed |
|---|---|---|---|
| D1 | Notes editor | (a) Markdown with live formatting; (b) a block editor with its own format | (a): the file stays Markdown |
| D2 | Phone | (a) installable web app; (b) store apps | (a) for 1.0 |
| D3 | A phone to a personal computer | (a) same network, off by default, paired by a code; (b) a relay we run | (a); a relay would be a service to operate |
| D4 | Browser extension stores | (a) Chrome, Edge and Firefox; (b) also Safari | (a), then Safari with the macOS app |

## Verification and handoff

The checks of [CONTRIBUTING.md](../CONTRIBUTING.md) run on every row; a row that adds logic adds its test. A check that was not run is written as not run in the changelog. The line closes when its last track is done and the maintainer has ticked or narrowed each row; the [0.18 line](RELEASES_0.18.md) follows. A new stored field, kind or entity includes its migration in both dialects and its place in workspace archives in the same row. The order is a plan, not a calendar.
