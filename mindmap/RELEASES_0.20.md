# RepoMemo releases: 0.20 (finished screens)

> **Current:** no 0.20 row is built yet · **Standing:** waits for the pilots ([V0.15.86](RELEASES_0.15.md))

> **Theme:** Every screen says little, says it in the reader's language, works by keyboard, by touch and by ear, and has an answer for empty, slow, refused and broken · **Related:** [Roadmap](ROADMAP.md#the-lines-from-012-to-10) · [Plan to 1.0](plans/2026-12-23-road-to-1.0.md) · [Commit standard](../COMMIT_AND_RELEASE_BLUEPRINT.md)

**Why:** The message catalogue is used by five components and holds English only; interface text is written in place everywhere else; no right-to-left layout exists; and states, keyboard use and narrow layouts were read in the code but recorded on few screens.

**Status:** proposed on 2026-12-23. One commit per row, named `v0.20.N Title`. Read the code before building a row: if its *done when* already holds, mark it dropped and say so. Split a row that is too large and renumber only unshipped rows. Each built row sets the product version to its own number and updates the changelog, this index, the roadmap and the guides in the same commit.

**Tracks:** HX. Blocks every screen uses (V0.20.1 to V0.20.28) · HY. Home and organizations (V0.20.29 to V0.20.48) · HZ. CAIRN (V0.20.49 to V0.20.76) · IA. A workspace (V0.20.77 to V0.20.136) · IB. One thing at a time (V0.20.137 to V0.20.152) · IC. A person (V0.20.153 to V0.20.176) · ID. The server's pages (V0.20.177 to V0.20.200) · IE. Closing (V0.20.201 to V0.20.202).

**Entry:** No later line of 1.0 adds a page, and V0.15.86 has said which screens stay.

**Exit:** English, French and Arabic cover every screen, the screens pass the recorded checks at 360 pixels, 200 percent zoom, by keyboard and with a screen reader, and a new screen without them fails a check.

**Scope control:** No new feature and no new look. A screen that needs a new design says so and gets its own row. DESIGN.md decides.

**Type:** ✨ Feature · 🔧 Enhancement · 🐞 Fix · 🔒 Security · 📘 Update (docs, process, evidence, release).
**Status:** ✅ shipped (with date) · 🧪 built, not validated · 🔄 in progress · 🔜 planned.

## Every release

| Release | Status | Track | Type | Area | What changes | Done when |
|---|---|---|---|---|---|---|
| **V0.20.0** | 🔜 | HX. Blocks every screen uses | 📘 | The line opens | Read this index against the code, drop rows that already hold, take the decisions below and record what the 0.19 line left | Every row still describes a gap in the code, and each decision has its date |
| **V0.20.1** | 🔜 | HX. Blocks every screen uses | 🔧 | Catalogue ready for every screen | Give messages names, plurals and values, and load only the chosen language | English adds nothing to the first load |
| **V0.20.2** | 🔜 | HX. Blocks every screen uses | 🔧 | Text outside the catalogue refused | Add a check that finds interface text written in place, with a list of files still owed | The list only shrinks and a new sentence in place fails CI |
| **V0.20.3** | 🔜 | HX. Blocks every screen uses | 🔧 | French, the language | Set dates, numbers, plurals and spacing for French | The catalogue test shows no English left behind |
| **V0.20.4** | 🔜 | HX. Blocks every screen uses | 🔧 | Arabic, the language | Set direction, plurals and digits for Arabic | The catalogue test covers its six plural forms |
| **V0.20.5** | 🔜 | HX. Blocks every screen uses | 🔧 | Mirrored layout | Use start and end instead of left and right in all styles | A check refuses a left or right that is not explained |
| **V0.20.6** | 🔜 | HX. Blocks every screen uses | 🔧 | Mixed directions in text | Isolate names, paths, code and numbers inside sentences | A French file name in an Arabic sentence reads in order |
| **V0.20.7** | 🔜 | HX. Blocks every screen uses | 🔧 | Language of a person | Choose it at sign-in and in Settings, starting from the browser's | Mail, exports and notices follow it |
| **V0.20.8** | 🔜 | HX. Blocks every screen uses | 🔧 | Server messages by name | Send a stable name with each error so that the client words it | An error reads in the person's language |
| **V0.20.9** | 🔜 | HX. Blocks every screen uses | 🔧 | Mail in the person's language | Take mail text from the same kind of catalogue | Each mail is recorded in the three languages |
| **V0.20.10** | 🔜 | HX. Blocks every screen uses | 🔧 | Long words fit | Lengthen every message by half in a test language | No button, tab or heading is cut |
| **V0.20.11** | 🔜 | HX. Blocks every screen uses | 🔧 | Buttons and menus | Finish focus, busy, disabled with a reason, and size in one place | Every use passes the block's tests |
| **V0.20.12** | 🔜 | HX. Blocks every screen uses | 🔧 | Fields and forms | Tie label, hint and error together and keep what was typed after a failure | Every form reports errors in place and moves to the first |
| **V0.20.13** | 🔜 | HX. Blocks every screen uses | 🔧 | Dialogs and side panels | Finish focus, escape, size and unsaved changes in one place | No dialog closes on typed text without asking |
| **V0.20.14** | 🔜 | HX. Blocks every screen uses | 🔧 | Tables | Give sort, choose, columns, narrow layout and header names in one block | Every table uses it or says why not |
| **V0.20.15** | 🔜 | HX. Blocks every screen uses | 🔧 | Lists by keyboard | Use one model for arrows, choose, open and act | Every list follows it |
| **V0.20.16** | 🔜 | HX. Blocks every screen uses | 🔧 | Empty, loading, failed | Offer one block with one sentence and one action for each | No screen shows blank or an endless loader |
| **V0.20.17** | 🔜 | HX. Blocks every screen uses | 🔧 | Toasts that can be read | Set time by length, pause on focus and keep a list | A screen reader hears each once |
| **V0.20.18** | 🔜 | HX. Blocks every screen uses | 🔧 | Undo in place of asking | Offer undo where an action can be taken back | A question is kept only for what cannot |
| **V0.20.19** | 🔜 | HX. Blocks every screen uses | 🔧 | Icons with one meaning | List each icon with its meaning and use | No two meanings share one |
| **V0.20.20** | 🔜 | HX. Blocks every screen uses | 🔧 | Contrast everywhere | Test text, borders, focus and charts in both themes | Each pair passes AA and greys stay pure |
| **V0.20.21** | 🔜 | HX. Blocks every screen uses | 🔧 | Charts by ear and key | Give each chart a table and a sentence | The table is reachable from the chart |
| **V0.20.22** | 🔜 | HX. Blocks every screen uses | 🔧 | Dates and times | Show relative and exact time with the zone in one block | Hover, focus and touch reach the exact time |
| **V0.20.23** | 🔜 | HX. Blocks every screen uses | 🔧 | Less motion | Respect the system's setting in every block | Nothing essential is only motion |
| **V0.20.24** | 🔜 | HX. Blocks every screen uses | 🔧 | High contrast mode | Test every block in forced colours | Focus and state stay visible |
| **V0.20.25** | 🔜 | HX. Blocks every screen uses | 🔧 | Print | Give pages that people print a print layout | Files, notes, tasks and reports print whole |
| **V0.20.26** | 🔜 | HX. Blocks every screen uses | 🔧 | Pictures of every block | Compare pictures of blocks in both themes, three languages and two widths in CI | A change shows its pictures in the pull request |
| **V0.20.27** | 🔜 | HX. Blocks every screen uses | 🔧 | Screens recorded | Take the same pictures of every screen | The set is made by one command |
| **V0.20.28** | 🔜 | HX. Blocks every screen uses | 🔧 | Glossary of the interface | Fix the words used for things in the three languages | A check finds a second word for one thing |
| **V0.20.29** | 🔜 | HY. Home and organizations | 🔧 | Dashboard: words | Move its text to the catalogue, cut what the screen already shows, and translate it | The owed list no longer names its files and a reader of each language agreed |
| **V0.20.30** | 🔜 | HY. Home and organizations | 🔧 | Dashboard: states | Give it an answer for empty, loading, failed, refused, offline and very many | Each state is recorded and offers one next step |
| **V0.20.31** | 🔜 | HY. Home and organizations | 🔧 | Dashboard: keyboard and screen reader | Fix order, names, headings, shortcuts and announcements | Its journey is done without a mouse and by ear, with the notes kept |
| **V0.20.32** | 🔜 | HY. Home and organizations | 🔧 | Dashboard: narrow, zoomed, mirrored | Fix it at 360 pixels, 200 percent zoom, by touch and in Arabic | Nothing scrolls sideways, overlaps or is cut |
| **V0.20.33** | 🔜 | HY. Home and organizations | 🔧 | Workspace list: words | Move its text to the catalogue, cut what the screen already shows, and translate it | The owed list no longer names its files and a reader of each language agreed |
| **V0.20.34** | 🔜 | HY. Home and organizations | 🔧 | Workspace list: states | Give it an answer for empty, loading, failed, refused, offline and very many | Each state is recorded and offers one next step |
| **V0.20.35** | 🔜 | HY. Home and organizations | 🔧 | Workspace list: keyboard and screen reader | Fix order, names, headings, shortcuts and announcements | Its journey is done without a mouse and by ear, with the notes kept |
| **V0.20.36** | 🔜 | HY. Home and organizations | 🔧 | Workspace list: narrow, zoomed, mirrored | Fix it at 360 pixels, 200 percent zoom, by touch and in Arabic | Nothing scrolls sideways, overlaps or is cut |
| **V0.20.37** | 🔜 | HY. Home and organizations | 🔧 | Organizations list: words | Move its text to the catalogue, cut what the screen already shows, and translate it | The owed list no longer names its files and a reader of each language agreed |
| **V0.20.38** | 🔜 | HY. Home and organizations | 🔧 | Organizations list: states | Give it an answer for empty, loading, failed, refused, offline and very many | Each state is recorded and offers one next step |
| **V0.20.39** | 🔜 | HY. Home and organizations | 🔧 | Organizations list: keyboard and screen reader | Fix order, names, headings, shortcuts and announcements | Its journey is done without a mouse and by ear, with the notes kept |
| **V0.20.40** | 🔜 | HY. Home and organizations | 🔧 | Organizations list: narrow, zoomed, mirrored | Fix it at 360 pixels, 200 percent zoom, by touch and in Arabic | Nothing scrolls sideways, overlaps or is cut |
| **V0.20.41** | 🔜 | HY. Home and organizations | 🔧 | Organization page: words | Move its text to the catalogue, cut what the screen already shows, and translate it | The owed list no longer names its files and a reader of each language agreed |
| **V0.20.42** | 🔜 | HY. Home and organizations | 🔧 | Organization page: states | Give it an answer for empty, loading, failed, refused, offline and very many | Each state is recorded and offers one next step |
| **V0.20.43** | 🔜 | HY. Home and organizations | 🔧 | Organization page: keyboard and screen reader | Fix order, names, headings, shortcuts and announcements | Its journey is done without a mouse and by ear, with the notes kept |
| **V0.20.44** | 🔜 | HY. Home and organizations | 🔧 | Organization page: narrow, zoomed, mirrored | Fix it at 360 pixels, 200 percent zoom, by touch and in Arabic | Nothing scrolls sideways, overlaps or is cut |
| **V0.20.45** | 🔜 | HY. Home and organizations | 🔧 | Organization administration: words | Move its text to the catalogue, cut what the screen already shows, and translate it | The owed list no longer names its files and a reader of each language agreed |
| **V0.20.46** | 🔜 | HY. Home and organizations | 🔧 | Organization administration: states | Give it an answer for empty, loading, failed, refused, offline and very many | Each state is recorded and offers one next step |
| **V0.20.47** | 🔜 | HY. Home and organizations | 🔧 | Organization administration: keyboard and screen reader | Fix order, names, headings, shortcuts and announcements | Its journey is done without a mouse and by ear, with the notes kept |
| **V0.20.48** | 🔜 | HY. Home and organizations | 🔧 | Organization administration: narrow, zoomed, mirrored | Fix it at 360 pixels, 200 percent zoom, by touch and in Arabic | Nothing scrolls sideways, overlaps or is cut |
| **V0.20.49** | 🔜 | HZ. CAIRN | 🔧 | CAIRN chat: words | Move its text to the catalogue, cut what the screen already shows, and translate it | The owed list no longer names its files and a reader of each language agreed |
| **V0.20.50** | 🔜 | HZ. CAIRN | 🔧 | CAIRN chat: states | Give it an answer for empty, loading, failed, refused, offline and very many | Each state is recorded and offers one next step |
| **V0.20.51** | 🔜 | HZ. CAIRN | 🔧 | CAIRN chat: keyboard and screen reader | Fix order, names, headings, shortcuts and announcements | Its journey is done without a mouse and by ear, with the notes kept |
| **V0.20.52** | 🔜 | HZ. CAIRN | 🔧 | CAIRN chat: narrow, zoomed, mirrored | Fix it at 360 pixels, 200 percent zoom, by touch and in Arabic | Nothing scrolls sideways, overlaps or is cut |
| **V0.20.53** | 🔜 | HZ. CAIRN | 🔧 | CAIRN models and connections: words | Move its text to the catalogue, cut what the screen already shows, and translate it | The owed list no longer names its files and a reader of each language agreed |
| **V0.20.54** | 🔜 | HZ. CAIRN | 🔧 | CAIRN models and connections: states | Give it an answer for empty, loading, failed, refused, offline and very many | Each state is recorded and offers one next step |
| **V0.20.55** | 🔜 | HZ. CAIRN | 🔧 | CAIRN models and connections: keyboard and screen reader | Fix order, names, headings, shortcuts and announcements | Its journey is done without a mouse and by ear, with the notes kept |
| **V0.20.56** | 🔜 | HZ. CAIRN | 🔧 | CAIRN models and connections: narrow, zoomed, mirrored | Fix it at 360 pixels, 200 percent zoom, by touch and in Arabic | Nothing scrolls sideways, overlaps or is cut |
| **V0.20.57** | 🔜 | HZ. CAIRN | 🔧 | CAIRN guardrails: words | Move its text to the catalogue, cut what the screen already shows, and translate it | The owed list no longer names its files and a reader of each language agreed |
| **V0.20.58** | 🔜 | HZ. CAIRN | 🔧 | CAIRN guardrails: states | Give it an answer for empty, loading, failed, refused, offline and very many | Each state is recorded and offers one next step |
| **V0.20.59** | 🔜 | HZ. CAIRN | 🔧 | CAIRN guardrails: keyboard and screen reader | Fix order, names, headings, shortcuts and announcements | Its journey is done without a mouse and by ear, with the notes kept |
| **V0.20.60** | 🔜 | HZ. CAIRN | 🔧 | CAIRN guardrails: narrow, zoomed, mirrored | Fix it at 360 pixels, 200 percent zoom, by touch and in Arabic | Nothing scrolls sideways, overlaps or is cut |
| **V0.20.61** | 🔜 | HZ. CAIRN | 🔧 | CAIRN abilities: words | Move its text to the catalogue, cut what the screen already shows, and translate it | The owed list no longer names its files and a reader of each language agreed |
| **V0.20.62** | 🔜 | HZ. CAIRN | 🔧 | CAIRN abilities: states | Give it an answer for empty, loading, failed, refused, offline and very many | Each state is recorded and offers one next step |
| **V0.20.63** | 🔜 | HZ. CAIRN | 🔧 | CAIRN abilities: keyboard and screen reader | Fix order, names, headings, shortcuts and announcements | Its journey is done without a mouse and by ear, with the notes kept |
| **V0.20.64** | 🔜 | HZ. CAIRN | 🔧 | CAIRN abilities: narrow, zoomed, mirrored | Fix it at 360 pixels, 200 percent zoom, by touch and in Arabic | Nothing scrolls sideways, overlaps or is cut |
| **V0.20.65** | 🔜 | HZ. CAIRN | 🔧 | CAIRN memory pages: words | Move its text to the catalogue, cut what the screen already shows, and translate it | The owed list no longer names its files and a reader of each language agreed |
| **V0.20.66** | 🔜 | HZ. CAIRN | 🔧 | CAIRN memory pages: states | Give it an answer for empty, loading, failed, refused, offline and very many | Each state is recorded and offers one next step |
| **V0.20.67** | 🔜 | HZ. CAIRN | 🔧 | CAIRN memory pages: keyboard and screen reader | Fix order, names, headings, shortcuts and announcements | Its journey is done without a mouse and by ear, with the notes kept |
| **V0.20.68** | 🔜 | HZ. CAIRN | 🔧 | CAIRN memory pages: narrow, zoomed, mirrored | Fix it at 360 pixels, 200 percent zoom, by touch and in Arabic | Nothing scrolls sideways, overlaps or is cut |
| **V0.20.69** | 🔜 | HZ. CAIRN | 🔧 | CAIRN usage and history: words | Move its text to the catalogue, cut what the screen already shows, and translate it | The owed list no longer names its files and a reader of each language agreed |
| **V0.20.70** | 🔜 | HZ. CAIRN | 🔧 | CAIRN usage and history: states | Give it an answer for empty, loading, failed, refused, offline and very many | Each state is recorded and offers one next step |
| **V0.20.71** | 🔜 | HZ. CAIRN | 🔧 | CAIRN usage and history: keyboard and screen reader | Fix order, names, headings, shortcuts and announcements | Its journey is done without a mouse and by ear, with the notes kept |
| **V0.20.72** | 🔜 | HZ. CAIRN | 🔧 | CAIRN usage and history: narrow, zoomed, mirrored | Fix it at 360 pixels, 200 percent zoom, by touch and in Arabic | Nothing scrolls sideways, overlaps or is cut |
| **V0.20.73** | 🔜 | HZ. CAIRN | 🔧 | CAIRN setup: words | Move its text to the catalogue, cut what the screen already shows, and translate it | The owed list no longer names its files and a reader of each language agreed |
| **V0.20.74** | 🔜 | HZ. CAIRN | 🔧 | CAIRN setup: states | Give it an answer for empty, loading, failed, refused, offline and very many | Each state is recorded and offers one next step |
| **V0.20.75** | 🔜 | HZ. CAIRN | 🔧 | CAIRN setup: keyboard and screen reader | Fix order, names, headings, shortcuts and announcements | Its journey is done without a mouse and by ear, with the notes kept |
| **V0.20.76** | 🔜 | HZ. CAIRN | 🔧 | CAIRN setup: narrow, zoomed, mirrored | Fix it at 360 pixels, 200 percent zoom, by touch and in Arabic | Nothing scrolls sideways, overlaps or is cut |
| **V0.20.77** | 🔜 | IA. A workspace | 🔧 | Overview: words | Move its text to the catalogue, cut what the screen already shows, and translate it | The owed list no longer names its files and a reader of each language agreed |
| **V0.20.78** | 🔜 | IA. A workspace | 🔧 | Overview: states | Give it an answer for empty, loading, failed, refused, offline and very many | Each state is recorded and offers one next step |
| **V0.20.79** | 🔜 | IA. A workspace | 🔧 | Overview: keyboard and screen reader | Fix order, names, headings, shortcuts and announcements | Its journey is done without a mouse and by ear, with the notes kept |
| **V0.20.80** | 🔜 | IA. A workspace | 🔧 | Overview: narrow, zoomed, mirrored | Fix it at 360 pixels, 200 percent zoom, by touch and in Arabic | Nothing scrolls sideways, overlaps or is cut |
| **V0.20.81** | 🔜 | IA. A workspace | 🔧 | Evidence: words | Move its text to the catalogue, cut what the screen already shows, and translate it | The owed list no longer names its files and a reader of each language agreed |
| **V0.20.82** | 🔜 | IA. A workspace | 🔧 | Evidence: states | Give it an answer for empty, loading, failed, refused, offline and very many | Each state is recorded and offers one next step |
| **V0.20.83** | 🔜 | IA. A workspace | 🔧 | Evidence: keyboard and screen reader | Fix order, names, headings, shortcuts and announcements | Its journey is done without a mouse and by ear, with the notes kept |
| **V0.20.84** | 🔜 | IA. A workspace | 🔧 | Evidence: narrow, zoomed, mirrored | Fix it at 360 pixels, 200 percent zoom, by touch and in Arabic | Nothing scrolls sideways, overlaps or is cut |
| **V0.20.85** | 🔜 | IA. A workspace | 🔧 | Documents: words | Move its text to the catalogue, cut what the screen already shows, and translate it | The owed list no longer names its files and a reader of each language agreed |
| **V0.20.86** | 🔜 | IA. A workspace | 🔧 | Documents: states | Give it an answer for empty, loading, failed, refused, offline and very many | Each state is recorded and offers one next step |
| **V0.20.87** | 🔜 | IA. A workspace | 🔧 | Documents: keyboard and screen reader | Fix order, names, headings, shortcuts and announcements | Its journey is done without a mouse and by ear, with the notes kept |
| **V0.20.88** | 🔜 | IA. A workspace | 🔧 | Documents: narrow, zoomed, mirrored | Fix it at 360 pixels, 200 percent zoom, by touch and in Arabic | Nothing scrolls sideways, overlaps or is cut |
| **V0.20.89** | 🔜 | IA. A workspace | 🔧 | Repositories: words | Move its text to the catalogue, cut what the screen already shows, and translate it | The owed list no longer names its files and a reader of each language agreed |
| **V0.20.90** | 🔜 | IA. A workspace | 🔧 | Repositories: states | Give it an answer for empty, loading, failed, refused, offline and very many | Each state is recorded and offers one next step |
| **V0.20.91** | 🔜 | IA. A workspace | 🔧 | Repositories: keyboard and screen reader | Fix order, names, headings, shortcuts and announcements | Its journey is done without a mouse and by ear, with the notes kept |
| **V0.20.92** | 🔜 | IA. A workspace | 🔧 | Repositories: narrow, zoomed, mirrored | Fix it at 360 pixels, 200 percent zoom, by touch and in Arabic | Nothing scrolls sideways, overlaps or is cut |
| **V0.20.93** | 🔜 | IA. A workspace | 🔧 | Repository page: words | Move its text to the catalogue, cut what the screen already shows, and translate it | The owed list no longer names its files and a reader of each language agreed |
| **V0.20.94** | 🔜 | IA. A workspace | 🔧 | Repository page: states | Give it an answer for empty, loading, failed, refused, offline and very many | Each state is recorded and offers one next step |
| **V0.20.95** | 🔜 | IA. A workspace | 🔧 | Repository page: keyboard and screen reader | Fix order, names, headings, shortcuts and announcements | Its journey is done without a mouse and by ear, with the notes kept |
| **V0.20.96** | 🔜 | IA. A workspace | 🔧 | Repository page: narrow, zoomed, mirrored | Fix it at 360 pixels, 200 percent zoom, by touch and in Arabic | Nothing scrolls sideways, overlaps or is cut |
| **V0.20.97** | 🔜 | IA. A workspace | 🔧 | Search page: words | Move its text to the catalogue, cut what the screen already shows, and translate it | The owed list no longer names its files and a reader of each language agreed |
| **V0.20.98** | 🔜 | IA. A workspace | 🔧 | Search page: states | Give it an answer for empty, loading, failed, refused, offline and very many | Each state is recorded and offers one next step |
| **V0.20.99** | 🔜 | IA. A workspace | 🔧 | Search page: keyboard and screen reader | Fix order, names, headings, shortcuts and announcements | Its journey is done without a mouse and by ear, with the notes kept |
| **V0.20.100** | 🔜 | IA. A workspace | 🔧 | Search page: narrow, zoomed, mirrored | Fix it at 360 pixels, 200 percent zoom, by touch and in Arabic | Nothing scrolls sideways, overlaps or is cut |
| **V0.20.101** | 🔜 | IA. A workspace | 🔧 | Knowledge map: words | Move its text to the catalogue, cut what the screen already shows, and translate it | The owed list no longer names its files and a reader of each language agreed |
| **V0.20.102** | 🔜 | IA. A workspace | 🔧 | Knowledge map: states | Give it an answer for empty, loading, failed, refused, offline and very many | Each state is recorded and offers one next step |
| **V0.20.103** | 🔜 | IA. A workspace | 🔧 | Knowledge map: keyboard and screen reader | Fix order, names, headings, shortcuts and announcements | Its journey is done without a mouse and by ear, with the notes kept |
| **V0.20.104** | 🔜 | IA. A workspace | 🔧 | Knowledge map: narrow, zoomed, mirrored | Fix it at 360 pixels, 200 percent zoom, by touch and in Arabic | Nothing scrolls sideways, overlaps or is cut |
| **V0.20.105** | 🔜 | IA. A workspace | 🔧 | Health: words | Move its text to the catalogue, cut what the screen already shows, and translate it | The owed list no longer names its files and a reader of each language agreed |
| **V0.20.106** | 🔜 | IA. A workspace | 🔧 | Health: states | Give it an answer for empty, loading, failed, refused, offline and very many | Each state is recorded and offers one next step |
| **V0.20.107** | 🔜 | IA. A workspace | 🔧 | Health: keyboard and screen reader | Fix order, names, headings, shortcuts and announcements | Its journey is done without a mouse and by ear, with the notes kept |
| **V0.20.108** | 🔜 | IA. A workspace | 🔧 | Health: narrow, zoomed, mirrored | Fix it at 360 pixels, 200 percent zoom, by touch and in Arabic | Nothing scrolls sideways, overlaps or is cut |
| **V0.20.109** | 🔜 | IA. A workspace | 🔧 | Review: words | Move its text to the catalogue, cut what the screen already shows, and translate it | The owed list no longer names its files and a reader of each language agreed |
| **V0.20.110** | 🔜 | IA. A workspace | 🔧 | Review: states | Give it an answer for empty, loading, failed, refused, offline and very many | Each state is recorded and offers one next step |
| **V0.20.111** | 🔜 | IA. A workspace | 🔧 | Review: keyboard and screen reader | Fix order, names, headings, shortcuts and announcements | Its journey is done without a mouse and by ear, with the notes kept |
| **V0.20.112** | 🔜 | IA. A workspace | 🔧 | Review: narrow, zoomed, mirrored | Fix it at 360 pixels, 200 percent zoom, by touch and in Arabic | Nothing scrolls sideways, overlaps or is cut |
| **V0.20.113** | 🔜 | IA. A workspace | 🔧 | Memory: words | Move its text to the catalogue, cut what the screen already shows, and translate it | The owed list no longer names its files and a reader of each language agreed |
| **V0.20.114** | 🔜 | IA. A workspace | 🔧 | Memory: states | Give it an answer for empty, loading, failed, refused, offline and very many | Each state is recorded and offers one next step |
| **V0.20.115** | 🔜 | IA. A workspace | 🔧 | Memory: keyboard and screen reader | Fix order, names, headings, shortcuts and announcements | Its journey is done without a mouse and by ear, with the notes kept |
| **V0.20.116** | 🔜 | IA. A workspace | 🔧 | Memory: narrow, zoomed, mirrored | Fix it at 360 pixels, 200 percent zoom, by touch and in Arabic | Nothing scrolls sideways, overlaps or is cut |
| **V0.20.117** | 🔜 | IA. A workspace | 🔧 | Decisions and glossary: words | Move its text to the catalogue, cut what the screen already shows, and translate it | The owed list no longer names its files and a reader of each language agreed |
| **V0.20.118** | 🔜 | IA. A workspace | 🔧 | Decisions and glossary: states | Give it an answer for empty, loading, failed, refused, offline and very many | Each state is recorded and offers one next step |
| **V0.20.119** | 🔜 | IA. A workspace | 🔧 | Decisions and glossary: keyboard and screen reader | Fix order, names, headings, shortcuts and announcements | Its journey is done without a mouse and by ear, with the notes kept |
| **V0.20.120** | 🔜 | IA. A workspace | 🔧 | Decisions and glossary: narrow, zoomed, mirrored | Fix it at 360 pixels, 200 percent zoom, by touch and in Arabic | Nothing scrolls sideways, overlaps or is cut |
| **V0.20.121** | 🔜 | IA. A workspace | 🔧 | Tasks: words | Move its text to the catalogue, cut what the screen already shows, and translate it | The owed list no longer names its files and a reader of each language agreed |
| **V0.20.122** | 🔜 | IA. A workspace | 🔧 | Tasks: states | Give it an answer for empty, loading, failed, refused, offline and very many | Each state is recorded and offers one next step |
| **V0.20.123** | 🔜 | IA. A workspace | 🔧 | Tasks: keyboard and screen reader | Fix order, names, headings, shortcuts and announcements | Its journey is done without a mouse and by ear, with the notes kept |
| **V0.20.124** | 🔜 | IA. A workspace | 🔧 | Tasks: narrow, zoomed, mirrored | Fix it at 360 pixels, 200 percent zoom, by touch and in Arabic | Nothing scrolls sideways, overlaps or is cut |
| **V0.20.125** | 🔜 | IA. A workspace | 🔧 | Projects: words | Move its text to the catalogue, cut what the screen already shows, and translate it | The owed list no longer names its files and a reader of each language agreed |
| **V0.20.126** | 🔜 | IA. A workspace | 🔧 | Projects: states | Give it an answer for empty, loading, failed, refused, offline and very many | Each state is recorded and offers one next step |
| **V0.20.127** | 🔜 | IA. A workspace | 🔧 | Projects: keyboard and screen reader | Fix order, names, headings, shortcuts and announcements | Its journey is done without a mouse and by ear, with the notes kept |
| **V0.20.128** | 🔜 | IA. A workspace | 🔧 | Projects: narrow, zoomed, mirrored | Fix it at 360 pixels, 200 percent zoom, by touch and in Arabic | Nothing scrolls sideways, overlaps or is cut |
| **V0.20.129** | 🔜 | IA. A workspace | 🔧 | People: words | Move its text to the catalogue, cut what the screen already shows, and translate it | The owed list no longer names its files and a reader of each language agreed |
| **V0.20.130** | 🔜 | IA. A workspace | 🔧 | People: states | Give it an answer for empty, loading, failed, refused, offline and very many | Each state is recorded and offers one next step |
| **V0.20.131** | 🔜 | IA. A workspace | 🔧 | People: keyboard and screen reader | Fix order, names, headings, shortcuts and announcements | Its journey is done without a mouse and by ear, with the notes kept |
| **V0.20.132** | 🔜 | IA. A workspace | 🔧 | People: narrow, zoomed, mirrored | Fix it at 360 pixels, 200 percent zoom, by touch and in Arabic | Nothing scrolls sideways, overlaps or is cut |
| **V0.20.133** | 🔜 | IA. A workspace | 🔧 | Workspace settings: words | Move its text to the catalogue, cut what the screen already shows, and translate it | The owed list no longer names its files and a reader of each language agreed |
| **V0.20.134** | 🔜 | IA. A workspace | 🔧 | Workspace settings: states | Give it an answer for empty, loading, failed, refused, offline and very many | Each state is recorded and offers one next step |
| **V0.20.135** | 🔜 | IA. A workspace | 🔧 | Workspace settings: keyboard and screen reader | Fix order, names, headings, shortcuts and announcements | Its journey is done without a mouse and by ear, with the notes kept |
| **V0.20.136** | 🔜 | IA. A workspace | 🔧 | Workspace settings: narrow, zoomed, mirrored | Fix it at 360 pixels, 200 percent zoom, by touch and in Arabic | Nothing scrolls sideways, overlaps or is cut |
| **V0.20.137** | 🔜 | IB. One thing at a time | 🔧 | File page: words | Move its text to the catalogue, cut what the screen already shows, and translate it | The owed list no longer names its files and a reader of each language agreed |
| **V0.20.138** | 🔜 | IB. One thing at a time | 🔧 | File page: states | Give it an answer for empty, loading, failed, refused, offline and very many | Each state is recorded and offers one next step |
| **V0.20.139** | 🔜 | IB. One thing at a time | 🔧 | File page: keyboard and screen reader | Fix order, names, headings, shortcuts and announcements | Its journey is done without a mouse and by ear, with the notes kept |
| **V0.20.140** | 🔜 | IB. One thing at a time | 🔧 | File page: narrow, zoomed, mirrored | Fix it at 360 pixels, 200 percent zoom, by touch and in Arabic | Nothing scrolls sideways, overlaps or is cut |
| **V0.20.141** | 🔜 | IB. One thing at a time | 🔧 | Memory card page: words | Move its text to the catalogue, cut what the screen already shows, and translate it | The owed list no longer names its files and a reader of each language agreed |
| **V0.20.142** | 🔜 | IB. One thing at a time | 🔧 | Memory card page: states | Give it an answer for empty, loading, failed, refused, offline and very many | Each state is recorded and offers one next step |
| **V0.20.143** | 🔜 | IB. One thing at a time | 🔧 | Memory card page: keyboard and screen reader | Fix order, names, headings, shortcuts and announcements | Its journey is done without a mouse and by ear, with the notes kept |
| **V0.20.144** | 🔜 | IB. One thing at a time | 🔧 | Memory card page: narrow, zoomed, mirrored | Fix it at 360 pixels, 200 percent zoom, by touch and in Arabic | Nothing scrolls sideways, overlaps or is cut |
| **V0.20.145** | 🔜 | IB. One thing at a time | 🔧 | Task page: words | Move its text to the catalogue, cut what the screen already shows, and translate it | The owed list no longer names its files and a reader of each language agreed |
| **V0.20.146** | 🔜 | IB. One thing at a time | 🔧 | Task page: states | Give it an answer for empty, loading, failed, refused, offline and very many | Each state is recorded and offers one next step |
| **V0.20.147** | 🔜 | IB. One thing at a time | 🔧 | Task page: keyboard and screen reader | Fix order, names, headings, shortcuts and announcements | Its journey is done without a mouse and by ear, with the notes kept |
| **V0.20.148** | 🔜 | IB. One thing at a time | 🔧 | Task page: narrow, zoomed, mirrored | Fix it at 360 pixels, 200 percent zoom, by touch and in Arabic | Nothing scrolls sideways, overlaps or is cut |
| **V0.20.149** | 🔜 | IB. One thing at a time | 🔧 | Project page: words | Move its text to the catalogue, cut what the screen already shows, and translate it | The owed list no longer names its files and a reader of each language agreed |
| **V0.20.150** | 🔜 | IB. One thing at a time | 🔧 | Project page: states | Give it an answer for empty, loading, failed, refused, offline and very many | Each state is recorded and offers one next step |
| **V0.20.151** | 🔜 | IB. One thing at a time | 🔧 | Project page: keyboard and screen reader | Fix order, names, headings, shortcuts and announcements | Its journey is done without a mouse and by ear, with the notes kept |
| **V0.20.152** | 🔜 | IB. One thing at a time | 🔧 | Project page: narrow, zoomed, mirrored | Fix it at 360 pixels, 200 percent zoom, by touch and in Arabic | Nothing scrolls sideways, overlaps or is cut |
| **V0.20.153** | 🔜 | IC. A person | 🔧 | Profile: words | Move its text to the catalogue, cut what the screen already shows, and translate it | The owed list no longer names its files and a reader of each language agreed |
| **V0.20.154** | 🔜 | IC. A person | 🔧 | Profile: states | Give it an answer for empty, loading, failed, refused, offline and very many | Each state is recorded and offers one next step |
| **V0.20.155** | 🔜 | IC. A person | 🔧 | Profile: keyboard and screen reader | Fix order, names, headings, shortcuts and announcements | Its journey is done without a mouse and by ear, with the notes kept |
| **V0.20.156** | 🔜 | IC. A person | 🔧 | Profile: narrow, zoomed, mirrored | Fix it at 360 pixels, 200 percent zoom, by touch and in Arabic | Nothing scrolls sideways, overlaps or is cut |
| **V0.20.157** | 🔜 | IC. A person | 🔧 | Connectors and tokens: words | Move its text to the catalogue, cut what the screen already shows, and translate it | The owed list no longer names its files and a reader of each language agreed |
| **V0.20.158** | 🔜 | IC. A person | 🔧 | Connectors and tokens: states | Give it an answer for empty, loading, failed, refused, offline and very many | Each state is recorded and offers one next step |
| **V0.20.159** | 🔜 | IC. A person | 🔧 | Connectors and tokens: keyboard and screen reader | Fix order, names, headings, shortcuts and announcements | Its journey is done without a mouse and by ear, with the notes kept |
| **V0.20.160** | 🔜 | IC. A person | 🔧 | Connectors and tokens: narrow, zoomed, mirrored | Fix it at 360 pixels, 200 percent zoom, by touch and in Arabic | Nothing scrolls sideways, overlaps or is cut |
| **V0.20.161** | 🔜 | IC. A person | 🔧 | Notifications and mentions: words | Move its text to the catalogue, cut what the screen already shows, and translate it | The owed list no longer names its files and a reader of each language agreed |
| **V0.20.162** | 🔜 | IC. A person | 🔧 | Notifications and mentions: states | Give it an answer for empty, loading, failed, refused, offline and very many | Each state is recorded and offers one next step |
| **V0.20.163** | 🔜 | IC. A person | 🔧 | Notifications and mentions: keyboard and screen reader | Fix order, names, headings, shortcuts and announcements | Its journey is done without a mouse and by ear, with the notes kept |
| **V0.20.164** | 🔜 | IC. A person | 🔧 | Notifications and mentions: narrow, zoomed, mirrored | Fix it at 360 pixels, 200 percent zoom, by touch and in Arabic | Nothing scrolls sideways, overlaps or is cut |
| **V0.20.165** | 🔜 | IC. A person | 🔧 | Sign-in and recovery: words | Move its text to the catalogue, cut what the screen already shows, and translate it | The owed list no longer names its files and a reader of each language agreed |
| **V0.20.166** | 🔜 | IC. A person | 🔧 | Sign-in and recovery: states | Give it an answer for empty, loading, failed, refused, offline and very many | Each state is recorded and offers one next step |
| **V0.20.167** | 🔜 | IC. A person | 🔧 | Sign-in and recovery: keyboard and screen reader | Fix order, names, headings, shortcuts and announcements | Its journey is done without a mouse and by ear, with the notes kept |
| **V0.20.168** | 🔜 | IC. A person | 🔧 | Sign-in and recovery: narrow, zoomed, mirrored | Fix it at 360 pixels, 200 percent zoom, by touch and in Arabic | Nothing scrolls sideways, overlaps or is cut |
| **V0.20.169** | 🔜 | IC. A person | 🔧 | Command palette: words | Move its text to the catalogue, cut what the screen already shows, and translate it | The owed list no longer names its files and a reader of each language agreed |
| **V0.20.170** | 🔜 | IC. A person | 🔧 | Command palette: states | Give it an answer for empty, loading, failed, refused, offline and very many | Each state is recorded and offers one next step |
| **V0.20.171** | 🔜 | IC. A person | 🔧 | Command palette: keyboard and screen reader | Fix order, names, headings, shortcuts and announcements | Its journey is done without a mouse and by ear, with the notes kept |
| **V0.20.172** | 🔜 | IC. A person | 🔧 | Command palette: narrow, zoomed, mirrored | Fix it at 360 pixels, 200 percent zoom, by touch and in Arabic | Nothing scrolls sideways, overlaps or is cut |
| **V0.20.173** | 🔜 | IC. A person | 🔧 | Desktop's own screens: words | Move its text to the catalogue, cut what the screen already shows, and translate it | The owed list no longer names its files and a reader of each language agreed |
| **V0.20.174** | 🔜 | IC. A person | 🔧 | Desktop's own screens: states | Give it an answer for empty, loading, failed, refused, offline and very many | Each state is recorded and offers one next step |
| **V0.20.175** | 🔜 | IC. A person | 🔧 | Desktop's own screens: keyboard and screen reader | Fix order, names, headings, shortcuts and announcements | Its journey is done without a mouse and by ear, with the notes kept |
| **V0.20.176** | 🔜 | IC. A person | 🔧 | Desktop's own screens: narrow, zoomed, mirrored | Fix it at 360 pixels, 200 percent zoom, by touch and in Arabic | Nothing scrolls sideways, overlaps or is cut |
| **V0.20.177** | 🔜 | ID. The server's pages | 🔧 | System overview and usage: words | Move its text to the catalogue, cut what the screen already shows, and translate it | The owed list no longer names its files and a reader of each language agreed |
| **V0.20.178** | 🔜 | ID. The server's pages | 🔧 | System overview and usage: states | Give it an answer for empty, loading, failed, refused, offline and very many | Each state is recorded and offers one next step |
| **V0.20.179** | 🔜 | ID. The server's pages | 🔧 | System overview and usage: keyboard and screen reader | Fix order, names, headings, shortcuts and announcements | Its journey is done without a mouse and by ear, with the notes kept |
| **V0.20.180** | 🔜 | ID. The server's pages | 🔧 | System overview and usage: narrow, zoomed, mirrored | Fix it at 360 pixels, 200 percent zoom, by touch and in Arabic | Nothing scrolls sideways, overlaps or is cut |
| **V0.20.181** | 🔜 | ID. The server's pages | 🔧 | System users: words | Move its text to the catalogue, cut what the screen already shows, and translate it | The owed list no longer names its files and a reader of each language agreed |
| **V0.20.182** | 🔜 | ID. The server's pages | 🔧 | System users: states | Give it an answer for empty, loading, failed, refused, offline and very many | Each state is recorded and offers one next step |
| **V0.20.183** | 🔜 | ID. The server's pages | 🔧 | System users: keyboard and screen reader | Fix order, names, headings, shortcuts and announcements | Its journey is done without a mouse and by ear, with the notes kept |
| **V0.20.184** | 🔜 | ID. The server's pages | 🔧 | System users: narrow, zoomed, mirrored | Fix it at 360 pixels, 200 percent zoom, by touch and in Arabic | Nothing scrolls sideways, overlaps or is cut |
| **V0.20.185** | 🔜 | ID. The server's pages | 🔧 | System settings: words | Move its text to the catalogue, cut what the screen already shows, and translate it | The owed list no longer names its files and a reader of each language agreed |
| **V0.20.186** | 🔜 | ID. The server's pages | 🔧 | System settings: states | Give it an answer for empty, loading, failed, refused, offline and very many | Each state is recorded and offers one next step |
| **V0.20.187** | 🔜 | ID. The server's pages | 🔧 | System settings: keyboard and screen reader | Fix order, names, headings, shortcuts and announcements | Its journey is done without a mouse and by ear, with the notes kept |
| **V0.20.188** | 🔜 | ID. The server's pages | 🔧 | System settings: narrow, zoomed, mirrored | Fix it at 360 pixels, 200 percent zoom, by touch and in Arabic | Nothing scrolls sideways, overlaps or is cut |
| **V0.20.189** | 🔜 | ID. The server's pages | 🔧 | Jobs and backups: words | Move its text to the catalogue, cut what the screen already shows, and translate it | The owed list no longer names its files and a reader of each language agreed |
| **V0.20.190** | 🔜 | ID. The server's pages | 🔧 | Jobs and backups: states | Give it an answer for empty, loading, failed, refused, offline and very many | Each state is recorded and offers one next step |
| **V0.20.191** | 🔜 | ID. The server's pages | 🔧 | Jobs and backups: keyboard and screen reader | Fix order, names, headings, shortcuts and announcements | Its journey is done without a mouse and by ear, with the notes kept |
| **V0.20.192** | 🔜 | ID. The server's pages | 🔧 | Jobs and backups: narrow, zoomed, mirrored | Fix it at 360 pixels, 200 percent zoom, by touch and in Arabic | Nothing scrolls sideways, overlaps or is cut |
| **V0.20.193** | 🔜 | ID. The server's pages | 🔧 | Logs and audit: words | Move its text to the catalogue, cut what the screen already shows, and translate it | The owed list no longer names its files and a reader of each language agreed |
| **V0.20.194** | 🔜 | ID. The server's pages | 🔧 | Logs and audit: states | Give it an answer for empty, loading, failed, refused, offline and very many | Each state is recorded and offers one next step |
| **V0.20.195** | 🔜 | ID. The server's pages | 🔧 | Logs and audit: keyboard and screen reader | Fix order, names, headings, shortcuts and announcements | Its journey is done without a mouse and by ear, with the notes kept |
| **V0.20.196** | 🔜 | ID. The server's pages | 🔧 | Logs and audit: narrow, zoomed, mirrored | Fix it at 360 pixels, 200 percent zoom, by touch and in Arabic | Nothing scrolls sideways, overlaps or is cut |
| **V0.20.197** | 🔜 | ID. The server's pages | 🔧 | Server setup: words | Move its text to the catalogue, cut what the screen already shows, and translate it | The owed list no longer names its files and a reader of each language agreed |
| **V0.20.198** | 🔜 | ID. The server's pages | 🔧 | Server setup: states | Give it an answer for empty, loading, failed, refused, offline and very many | Each state is recorded and offers one next step |
| **V0.20.199** | 🔜 | ID. The server's pages | 🔧 | Server setup: keyboard and screen reader | Fix order, names, headings, shortcuts and announcements | Its journey is done without a mouse and by ear, with the notes kept |
| **V0.20.200** | 🔜 | ID. The server's pages | 🔧 | Server setup: narrow, zoomed, mirrored | Fix it at 360 pixels, 200 percent zoom, by touch and in Arabic | Nothing scrolls sideways, overlaps or is cut |
| **V0.20.201** | 🔜 | IE. Closing | 📘 | Security review of 0.20 | Review text from people and translators, links in messages and mirrored lookalike names | Every finding is fixed or has a row |
| **V0.20.202** | 🔜 | IE. Closing | 📘 | Walkthrough of 0.20 | Do the core journeys in each language, by keyboard, by ear and on a phone | Each step has a pass or a note |

## Decisions to agree before V0.20.1

| # | Decision | Options | Proposed |
|---|---|---|---|
| D1 | Languages for 1.0 | (a) English, French, Arabic; (b) more | (a); others by contributors on the same files |
| D2 | Who checks a translation | (a) the maintainer for French and Arabic; (b) a contributor per language | Either, but a person who reads it well, with their yes recorded |
| D3 | Catalogue format | (a) today's `lib/messages.ts`, one file a language; (b) a translation library | (a), with the platform's own plural and date rules |

## Verification and handoff

The checks of [CONTRIBUTING.md](../CONTRIBUTING.md) run on every row; a row that adds logic adds its test. A check that was not run is written as not run in the changelog. The line closes when its last track is done and the maintainer has ticked or narrowed each row; the [0.21 line](RELEASES_0.21.md) follows. A new stored field, kind or entity includes its migration in both dialects and its place in workspace archives in the same row. The order is a plan, not a calendar.
