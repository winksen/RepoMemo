# RepoMemo releases: 0.14 (search and indexing)

> **Current:** no 0.14 row is built yet · **Next:** V0.14.0, when the 0.13 line closes

> **Theme:** Everything people put in is read, found by the words, meaning and names they use, and judged by a benchmark · **Related:** [Roadmap](ROADMAP.md#the-lines-from-012-to-10) · [Plan to 1.0](plans/2026-12-23-road-to-1.0.md) · [Commit standard](../COMMIT_AND_RELEASE_BLUEPRINT.md)

**Why:** CSV, OpenDocument, notebooks, archives and C are refused at upload, code symbols cover 8 languages, scans are not read, a query has no phrase or exclusion, and no relevance figure is measured.

**Status:** proposed on 2026-12-23. One commit per row, named `v0.14.N Title`. Read the code before building a row: if its *done when* already holds, mark it dropped and say so. Split a row that is too large and renumber only unshipped rows. Each built row sets the product version to its own number and updates the changelog, this index, the roadmap and the guides in the same commit.

**Tracks:** EA. The benchmark first (V0.14.1 to V0.14.9) · EB. More files read (V0.14.10 to V0.14.33) · EC. Documents read better (V0.14.34 to V0.14.54) · ED. Code understood (V0.14.55 to V0.14.78) · EE. Passages and languages (V0.14.79 to V0.14.94) · EF. A query language people can guess (V0.14.95 to V0.14.115) · EG. Ranking (V0.14.116 to V0.14.127) · EH. Vectors at size (V0.14.128 to V0.14.136) · EI. Understanding beyond passages (V0.14.137 to V0.14.146) · EJ. The search page (V0.14.147 to V0.14.161) · EK. Sources kept in step (V0.14.162 to V0.14.172) · EL. What is not found (V0.14.173 to V0.14.177) · EM. Every format seen (V0.14.178 to V0.14.189) · EN. Search for scripts and agents (V0.14.190 to V0.14.198) · EO. Closing (V0.14.199 to V0.14.201).

**Entry:** The 0.12 line has closed, so each new column and table is written once for both databases.

**Exit:** The retrieval benchmark runs in CI on both databases with every group above its recorded floor, every accepted format has a fixture, and an administrator can see what is not found.

**Scope control:** Works without AI first; AI-made text stays labelled, opt-in and budgeted. No outside search service.

**Type:** ✨ Feature · 🔧 Enhancement · 🐞 Fix · 🔒 Security · 📘 Update (docs, process, evidence, release).
**Status:** ✅ shipped (with date) · 🧪 built, not validated · 🔄 in progress · 🔜 planned.

## Every release

| Release | Status | Track | Type | Area | What changes | Done when |
|---|---|---|---|---|---|---|
| **V0.14.0** | 🔜 | EA. The benchmark first | 📘 | The line opens | Read this index against the code, drop rows that already hold, take the decisions below and record what the 0.13 line left | Every row still describes a gap in the code, and each decision has its date |
| **V0.14.1** | 🔜 | EA. The benchmark first | 📘 | Retrieval benchmark: the files (was V0.11.199) | Add `retrieval-eval-v1` with about 150 made-up files: notes, PDF, Word, Excel, slides, code, issues | The fixture loads in one command and holds no real person or company |
| **V0.14.2** | 🔜 | EA. The benchmark first | 📘 | Retrieval benchmark: the questions | Label about 120 queries in groups: exact, paraphrase, identifier, file name, French, question, multi-hop, stale trap | Each query names the passages that answer it |
| **V0.14.3** | 🔜 | EA. The benchmark first | 📘 | Retrieval benchmark: the run | Print recall at 5 and 10, MRR, nDCG at 10 and the zero-result rate per group | The run takes under a minute without a model |
| **V0.14.4** | 🔜 | EA. The benchmark first | 📘 | Retrieval benchmark in CI | Fail when a group drops below its recorded floor, on both databases | A deliberately worse ranking is refused |
| **V0.14.5** | 🔜 | EA. The benchmark first | 📘 | Recorded vectors for the benchmark | Keep vectors of the fixture so meaning search is measured without a model | The hybrid groups give the same figures on every machine |
| **V0.14.6** | 🔜 | EA. The benchmark first | ✨ | Compare two rankings | Show which queries got better and worse between two runs | A ranking change is reviewed by its effect, not by its total |
| **V0.14.7** | 🔜 | EA. The benchmark first | ✨ | Your own questions as a benchmark | Let an administrator keep queries with their expected file and run them | A workspace has its own score, kept on the server |
| **V0.14.8** | 🔜 | EA. The benchmark first | 🔧 | Speed beside relevance | Record the time per query group in the same run | A gain in relevance that doubles the time is visible |
| **V0.14.9** | 🔜 | EA. The benchmark first | 📘 | Extraction quality fixtures | Keep the expected text of one hard file per format | A reader change that loses a table or heading fails |
| **V0.14.10** | 🔜 | EB. More files read | ✨ | Read: CSV and TSV | Accept the format and read as a table with the header repeated in every passage, the separator and encoding detected | A fixture is uploaded, previewed and found by a word only it holds |
| **V0.14.11** | 🔜 | EB. More files read | ✨ | Read: OpenDocument text | Accept the format and read `.odt` with headings, lists and tables | A fixture is uploaded, previewed and found by a word only it holds |
| **V0.14.12** | 🔜 | EB. More files read | ✨ | Read: OpenDocument sheets | Accept the format and read `.ods` like Excel | A fixture is uploaded, previewed and found by a word only it holds |
| **V0.14.13** | 🔜 | EB. More files read | ✨ | Read: OpenDocument slides | Accept the format and read `.odp` like PowerPoint | A fixture is uploaded, previewed and found by a word only it holds |
| **V0.14.14** | 🔜 | EB. More files read | ✨ | Read: RTF | Accept the format and read text and headings of `.rtf` | A fixture is uploaded, previewed and found by a word only it holds |
| **V0.14.15** | 🔜 | EB. More files read | ✨ | Read: EPUB | Accept the format and read chapters in order with their titles | A fixture is uploaded, previewed and found by a word only it holds |
| **V0.14.16** | 🔜 | EB. More files read | ✨ | Read: Jupyter notebooks | Accept the format and read cells in order, code and text apart, outputs left out by default | A fixture is uploaded, previewed and found by a word only it holds |
| **V0.14.17** | 🔜 | EB. More files read | ✨ | Read: log files | Accept the format and read `.log` by time blocks with a cap per file | A fixture is uploaded, previewed and found by a word only it holds |
| **V0.14.18** | 🔜 | EB. More files read | ✨ | Read: XML | Accept the format and read elements as text with their path | A fixture is uploaded, previewed and found by a word only it holds |
| **V0.14.19** | 🔜 | EB. More files read | ✨ | Read: HTML saved from a page | Accept the format and keep the article and leave out menus, scripts and styles | A fixture is uploaded, previewed and found by a word only it holds |
| **V0.14.20** | 🔜 | EB. More files read | ✨ | Read: reStructuredText | Accept the format and read `.rst` headings and directives | A fixture is uploaded, previewed and found by a word only it holds |
| **V0.14.21** | 🔜 | EB. More files read | ✨ | Read: AsciiDoc | Accept the format and read `.adoc` headings and blocks | A fixture is uploaded, previewed and found by a word only it holds |
| **V0.14.22** | 🔜 | EB. More files read | ✨ | Read: Org mode | Accept the format and read `.org` headings, states and dates | A fixture is uploaded, previewed and found by a word only it holds |
| **V0.14.23** | 🔜 | EB. More files read | ✨ | Read: LaTeX | Accept the format and read `.tex` sections without markup | A fixture is uploaded, previewed and found by a word only it holds |
| **V0.14.24** | 🔜 | EB. More files read | ✨ | Read: subtitles | Accept the format and read `.srt` and `.vtt` with their times as locators | A fixture is uploaded, previewed and found by a word only it holds |
| **V0.14.25** | 🔜 | EB. More files read | ✨ | Read: calendars | Accept the format and read `.ics` events with dates and places | A fixture is uploaded, previewed and found by a word only it holds |
| **V0.14.26** | 🔜 | EB. More files read | ✨ | Read: contacts | Accept the format and read `.vcf` names, organizations and notes | A fixture is uploaded, previewed and found by a word only it holds |
| **V0.14.27** | 🔜 | EB. More files read | ✨ | Read: JSON Lines | Accept the format and read `.jsonl` one record at a time | A fixture is uploaded, previewed and found by a word only it holds |
| **V0.14.28** | 🔜 | EB. More files read | ✨ | Read: diagrams as text | Accept the format and read Mermaid, PlantUML and draw.io labels | A fixture is uploaded, previewed and found by a word only it holds |
| **V0.14.29** | 🔜 | EB. More files read | ✨ | Read: HEIC and AVIF photos | Accept the format and accept, preview and describe like other images | A fixture is uploaded, previewed and found by a word only it holds |
| **V0.14.30** | 🔜 | EB. More files read | ✨ | Read: ZIP archives | Accept the format and offer to unpack an uploaded archive into a folder within the import limits | A fixture is uploaded, previewed and found by a word only it holds |
| **V0.14.31** | 🔜 | EB. More files read | ✨ | Read: Outlook mailboxes | Accept the format and read `.pst` and `.mbox` message by message as a job | A fixture is uploaded, previewed and found by a word only it holds |
| **V0.14.32** | 🔜 | EB. More files read | ✨ | Read: Visio drawings | Accept the format and read page names and shape text of `.vsdx` | A fixture is uploaded, previewed and found by a word only it holds |
| **V0.14.33** | 🔜 | EB. More files read | ✨ | Read: Apple iWork | Accept the format and read the preview PDF inside Pages, Numbers and Keynote files | A fixture is uploaded, previewed and found by a word only it holds |
| **V0.14.34** | 🔜 | EC. Documents read better | ✨ | Scans read with text recognition | Read image-only PDF pages with Tesseract when it is installed, in the background | A scanned contract is found by a sentence in it and cites its page |
| **V0.14.35** | 🔜 | EC. Documents read better | ✨ | Text in screenshots | Run the same recognition on images that hold text | A screenshot of an error is found by its message |
| **V0.14.36** | 🔜 | EC. Documents read better | ✨ | Recognition languages | Let a workspace choose the languages to recognise | A French scan keeps its accents |
| **V0.14.37** | 🔜 | EC. Documents read better | 🔧 | Recognition says how sure it is | Mark recognised text and its confidence, and never verify it by itself | A citation of a scan says it was recognised |
| **V0.14.38** | 🔜 | EC. Documents read better | 🔧 | PDF columns in reading order | Order two-column pages by column, not by line | The fixture's sentences are whole |
| **V0.14.39** | 🔜 | EC. Documents read better | 🔧 | PDF tables as rows | Keep a table's cells with their header | A figure in a table is cited with its row and column |
| **V0.14.40** | 🔜 | EC. Documents read better | 🔧 | PDF headings and outline | Use the outline and type size as heading paths | A passage names its chapter |
| **V0.14.41** | 🔜 | EC. Documents read better | 🔧 | Headers and footers left out | Drop lines repeated on most pages | A company name in every footer no longer fills results |
| **V0.14.42** | 🔜 | EC. Documents read better | 🔧 | Word comments and tracked changes | Read comments apart and index the text as accepted | A deleted sentence is not found; a comment is, labelled |
| **V0.14.43** | 🔜 | EC. Documents read better | 🔧 | Word tables and footnotes | Keep table headers with rows and footnotes with their mark | Both are in the right passage |
| **V0.14.44** | 🔜 | EC. Documents read better | 🔧 | Slides with notes and order | Read titles, body, notes and table cells in visual order | A result names the slide's title |
| **V0.14.45** | 🔜 | EC. Documents read better | 🔧 | Excel formulas and named ranges | Index names and, on request, formulas beside values | `TotalRevenue` finds its cell |
| **V0.14.46** | 🔜 | EC. Documents read better | 🔧 | Excel dates and numbers as shown | Read cells with their number format | A date is found as people read it |
| **V0.14.47** | 🔜 | EC. Documents read better | 🔧 | Hidden sheets and rows labelled | Say when text comes from a hidden sheet or row | Nobody is surprised by a hit they cannot see |
| **V0.14.48** | 🔜 | EC. Documents read better | 🔧 | Mail threads | Join messages of one thread by their identifiers and trim quoted replies | A thread shows once with its messages in order |
| **V0.14.49** | 🔜 | EC. Documents read better | ✨ | Mail attachments as evidence | Keep attachments as files linked to their message | An attached PDF is found and leads back to the mail |
| **V0.14.50** | 🔜 | EC. Documents read better | 🔧 | OneNote pages with their section | Keep section and page titles as heading path | A passage names its page |
| **V0.14.51** | 🔜 | EC. Documents read better | 🔧 | Encoding detected | Detect Windows-1252, UTF-16 and other encodings | An old French text file shows its accents |
| **V0.14.52** | 🔜 | EC. Documents read better | 🔧 | Password-protected files say so | Recognise an encrypted document and ask for an unprotected copy | The file's page states the reason instead of a failure |
| **V0.14.53** | 🔜 | EC. Documents read better | 🔧 | Partial readings kept | Keep the pages read when one page fails, with what is missing | One bad page no longer loses a 400-page file |
| **V0.14.54** | 🔜 | EC. Documents read better | 🔧 | Very large files in parts | Index a file beyond the text cap in parts and say what is left out | The page shows how much of the file is searchable |
| **V0.14.55** | 🔜 | ED. Code understood | ✨ | Symbols: C | Accept its files and read declarations with the C grammar, with passages cut at them | The fixture's functions and types are found under Code symbols |
| **V0.14.56** | 🔜 | ED. Code understood | ✨ | Symbols: C++ | Accept its files and read declarations with the C++ grammar, with passages cut at them | The fixture's functions and types are found under Code symbols |
| **V0.14.57** | 🔜 | ED. Code understood | ✨ | Symbols: Ruby | Accept its files and read declarations with the Ruby grammar, with passages cut at them | The fixture's functions and types are found under Code symbols |
| **V0.14.58** | 🔜 | ED. Code understood | ✨ | Symbols: Kotlin | Accept its files and read declarations with the Kotlin grammar, with passages cut at them | The fixture's functions and types are found under Code symbols |
| **V0.14.59** | 🔜 | ED. Code understood | ✨ | Symbols: Swift | Accept its files and read declarations with the Swift grammar, with passages cut at them | The fixture's functions and types are found under Code symbols |
| **V0.14.60** | 🔜 | ED. Code understood | ✨ | Symbols: Scala | Accept its files and read declarations with the Scala grammar, with passages cut at them | The fixture's functions and types are found under Code symbols |
| **V0.14.61** | 🔜 | ED. Code understood | ✨ | Symbols: shell scripts | Accept its files and read declarations with the Shell grammar, with passages cut at them | The fixture's functions and types are found under Code symbols |
| **V0.14.62** | 🔜 | ED. Code understood | ✨ | Symbols: PowerShell | Accept its files and read declarations with the PowerShell grammar, with passages cut at them | The fixture's functions and types are found under Code symbols |
| **V0.14.63** | 🔜 | ED. Code understood | ✨ | Symbols: SQL | Accept its files and read declarations with the SQL grammar, with passages cut at them | The fixture's functions and types are found under Code symbols |
| **V0.14.64** | 🔜 | ED. Code understood | ✨ | Symbols: CSS | Accept its files and read declarations with the CSS grammar, with passages cut at them | The fixture's functions and types are found under Code symbols |
| **V0.14.65** | 🔜 | ED. Code understood | ✨ | Symbols: HCL and Terraform | Accept its files and read declarations with the Terraform grammar, with passages cut at them | The fixture's functions and types are found under Code symbols |
| **V0.14.66** | 🔜 | ED. Code understood | ✨ | Symbols: Dart | Accept its files and read declarations with the Dart grammar, with passages cut at them | The fixture's functions and types are found under Code symbols |
| **V0.14.67** | 🔜 | ED. Code understood | ✨ | Symbols: Lua | Accept its files and read declarations with the Lua grammar, with passages cut at them | The fixture's functions and types are found under Code symbols |
| **V0.14.68** | 🔜 | ED. Code understood | ✨ | Symbols: Elixir | Accept its files and read declarations with the Elixir grammar, with passages cut at them | The fixture's functions and types are found under Code symbols |
| **V0.14.69** | 🔜 | ED. Code understood | ✨ | Vue, Svelte and Astro files | Read the script and template parts with their own grammars | A component is found by a method inside it |
| **V0.14.70** | 🔜 | ED. Code understood | ✨ | Build and pipeline files | Read `Dockerfile`, `Makefile`, workflow and Compose files by target, job and service | A job name finds its definition |
| **V0.14.71** | 🔜 | ED. Code understood | ✨ | Protocol and schema files | Read `.proto`, GraphQL and OpenAPI operations as symbols | An operation's name finds its definition |
| **V0.14.72** | 🔜 | ED. Code understood | 🔧 | Symbols carry their documentation | Attach the comment above a declaration to its symbol | Searching the comment's words finds the function |
| **V0.14.73** | 🔜 | ED. Code understood | 🔧 | Signatures in results | Show parameters and return type of a symbol | Two overloads can be told apart |
| **V0.14.74** | 🔜 | ED. Code understood | ✨ | Where a symbol is used | List mentions of a symbol across files, grouped by file | A function's page answers who calls it by name |
| **V0.14.75** | 🔜 | ED. Code understood | 🔧 | Test files recognised | Label tests by path and content and rank them after code unless asked | `login` lists the implementation first |
| **V0.14.76** | 🔜 | ED. Code understood | 🔧 | Generated and vendored code recognised | Label generated, minified and vendored files and leave them out by default | A lock file no longer fills a results page |
| **V0.14.77** | 🔜 | ED. Code understood | 🔧 | Notebook and script imports linked | Turn imports into links between files | A file's connections show what it uses |
| **V0.14.78** | 🔜 | ED. Code understood | 🔧 | Commit messages searchable | Index the messages of the commits that last changed each file | A reason written only in a commit is found |
| **V0.14.79** | 🔜 | EE. Passages and languages | 🔧 | Representation column (was V0.11.201) | Add `chunks.representation` (text, picture description, image facts, digest, recognised text) and cite only text in one query | Image search and citations behave as before |
| **V0.14.80** | 🔜 | EE. Passages and languages | 🔧 | Context in embedded passages (was V0.11.221) | Embed a passage with its folder, kind, locator, title and heading | The paraphrase group gains |
| **V0.14.81** | 🔜 | EE. Passages and languages | ✨ | Word endings by language (was V0.11.210) | Let a workspace choose its language and add stemmed words beside the exact ones | `policies` finds `policy` and `décisions` finds `décision` |
| **V0.14.82** | 🔜 | EE. Passages and languages | 🔧 | Language of each file | Detect a file's language and use its word endings | A mixed French and English workspace searches both well |
| **V0.14.83** | 🔜 | EE. Passages and languages | 🔧 | Compound words | Split German and Dutch compounds at indexing | `Vertrag` finds `Mietvertrag` |
| **V0.14.84** | 🔜 | EE. Passages and languages | 🔧 | Chinese, Japanese and Korean words | Index two-character pieces where words have no spaces | A Japanese phrase in the fixture is found |
| **V0.14.85** | 🔜 | EE. Passages and languages | 🔧 | Arabic and Hebrew folding | Fold letter forms and marks at indexing and in the query | A word is found with and without its marks |
| **V0.14.86** | 🔜 | EE. Passages and languages | 🔧 | Numbers and units | Treat `10 MB`, `10MB` and `10 megabytes` alike | Each form finds the others |
| **V0.14.87** | 🔜 | EE. Passages and languages | 🔧 | Dates as people write them | Read dates in text into one form kept beside the passage | `March 2025` finds `2025-03-14` |
| **V0.14.88** | 🔜 | EE. Passages and languages | 🔧 | Identifiers split and whole | Search `getUserName`, `get_user_name` and `user name` alike with the exact form first | The identifier group of the benchmark holds |
| **V0.14.89** | 🔜 | EE. Passages and languages | 🔧 | Passages overlap at a cut | Repeat the last sentence at a cut inside a section | An answer that spans a cut is found |
| **V0.14.90** | 🔜 | EE. Passages and languages | 🔧 | Lists and tables stay whole | Cut between items, never inside a row | No passage starts in the middle of a row |
| **V0.14.91** | 🔜 | EE. Passages and languages | 🔧 | Short files joined to their folder | Give a one-line note its folder and title as context | A two-word note is found by its folder's subject |
| **V0.14.92** | 🔜 | EE. Passages and languages | 🔧 | Repeated passages folded | Keep one passage for text repeated in many files, with its places | A licence header appears once in results |
| **V0.14.93** | 🔜 | EE. Passages and languages | 🔧 | Only changed passages embedded | Compare hashes before embedding | A one-line edit of a long file embeds one passage |
| **V0.14.94** | 🔜 | EE. Passages and languages | 🔧 | A new embedding model without a gap | Fill new vectors beside the old and switch at the end | Meaning search never stops during a change of model |
| **V0.14.95** | 🔜 | EF. A query language people can guess | ✨ | Exact phrases | Match words in quotes in order | `"connection pool"` leaves out files with the words apart |
| **V0.14.96** | 🔜 | EF. A query language people can guess | ✨ | Words left out | Leave out words and phrases after a minus sign | `deploy -docker` holds no result with docker |
| **V0.14.97** | 🔜 | EF. A query language people can guess | ✨ | Either word | Accept `OR` between words and groups | `invoice OR receipt` finds both |
| **V0.14.98** | 🔜 | EF. A query language people can guess | ✨ | Whole words only | Turn off prefix matching with a trailing full stop or quotes | `"auth"` no longer finds `author` |
| **V0.14.99** | 🔜 | EF. A query language people can guess | ✨ | Filter by typing type: | Accept `type:` for file kind, with completion in the search box and the same filter shown as a chip | Typing it and choosing it in the menu give the same address and results |
| **V0.14.100** | 🔜 | EF. A query language people can guess | ✨ | Filter by typing lang: | Accept `lang:` for language, with completion in the search box and the same filter shown as a chip | Typing it and choosing it in the menu give the same address and results |
| **V0.14.101** | 🔜 | EF. A query language people can guess | ✨ | Filter by typing in: | Accept `in:` for folder, with completion in the search box and the same filter shown as a chip | Typing it and choosing it in the menu give the same address and results |
| **V0.14.102** | 🔜 | EF. A query language people can guess | ✨ | Filter by typing from: | Accept `from:` for source, with completion in the search box and the same filter shown as a chip | Typing it and choosing it in the menu give the same address and results |
| **V0.14.103** | 🔜 | EF. A query language people can guess | ✨ | Filter by typing by: | Accept `by:` for last author, with completion in the search box and the same filter shown as a chip | Typing it and choosing it in the menu give the same address and results |
| **V0.14.104** | 🔜 | EF. A query language people can guess | ✨ | Filter by typing label: | Accept `label:` for label, with completion in the search box and the same filter shown as a chip | Typing it and choosing it in the menu give the same address and results |
| **V0.14.105** | 🔜 | EF. A query language people can guess | ✨ | Filter by typing is: | Accept `is:` for evidence state, with completion in the search box and the same filter shown as a chip | Typing it and choosing it in the menu give the same address and results |
| **V0.14.106** | 🔜 | EF. A query language people can guess | ✨ | Filter by typing before: | Accept `before:` for dates before a day, with completion in the search box and the same filter shown as a chip | Typing it and choosing it in the menu give the same address and results |
| **V0.14.107** | 🔜 | EF. A query language people can guess | ✨ | Filter by typing after: | Accept `after:` for dates after a day, with completion in the search box and the same filter shown as a chip | Typing it and choosing it in the menu give the same address and results |
| **V0.14.108** | 🔜 | EF. A query language people can guess | ✨ | Filter by typing name: | Accept `name:` for file name, with completion in the search box and the same filter shown as a chip | Typing it and choosing it in the menu give the same address and results |
| **V0.14.109** | 🔜 | EF. A query language people can guess | ✨ | Filter by typing has: | Accept `has:` for what a file has, such as comments, tasks or cards, with completion in the search box and the same filter shown as a chip | Typing it and choosing it in the menu give the same address and results |
| **V0.14.110** | 🔜 | EF. A query language people can guess | 🔧 | All the words of a long question | A query uses its first 12 words and drops the rest in silence; use the rarest ones and say which | A pasted sentence of 30 words finds its file |
| **V0.14.111** | 🔜 | EF. A query language people can guess | 🔧 | Misspelt words | Offer and, when nothing matches, use the nearest indexed word, saying so | `kuberentes` shows results for `kubernetes` with a way back |
| **V0.14.112** | 🔜 | EF. A query language people can guess | ✨ | Words that mean the same | Use approved glossary terms and their other names in search | Searching an abbreviation finds its full form |
| **V0.14.113** | 🔜 | EF. A query language people can guess | ✨ | A workspace's own synonyms | Let administrators approve pairs of words, suggested from searches without results | An approved pair works at the next search |
| **V0.14.114** | 🔜 | EF. A query language people can guess | 🔧 | Nothing found, what now | Say which word or filter removed every result and offer to drop it | One click turns an empty page into results |
| **V0.14.115** | 🔜 | EF. A query language people can guess | 🔧 | Query explained | Show how a query was read: words, phrases, filters and what was added | Nobody has to guess why a file came first |
| **V0.14.116** | 🔜 | EG. Ranking | 🔧 | Ranking signals (was V0.11.220) | Raise passages cited by approved cards or linked often, lower those needing review, put the current version first | The stale-trap and multi-hop groups gain and no group drops |
| **V0.14.117** | 🔜 | EG. Ranking | 🔧 | Titles and headings weigh more | Weigh a match in the title, heading and name above one in the body | The file named after the query comes first |
| **V0.14.118** | 🔜 | EG. Ranking | 🔧 | Words near each other | Raise passages where the words are close | A sentence with both words beats two far apart |
| **V0.14.119** | 🔜 | EG. Ranking | 🔧 | Rare words weigh more in names | Do not let a common folder word outrank a rare match | `api billing` finds the billing file first |
| **V0.14.120** | 🔜 | EG. Ranking | 🔧 | One result per file by default | Group a file's passages under its best, with the rest one click away | Ten passages of one file take one place |
| **V0.14.121** | 🔜 | EG. Ranking | 🔧 | Copies folded in results | Show one of near-identical files with a count of the others | Five copies of a policy show once, the verified one first |
| **V0.14.122** | 🔜 | EG. Ranking | 🔧 | Diverse first page | Avoid ten results of one folder when others match as well | The first page of a broad query names several sources |
| **V0.14.123** | 🔜 | EG. Ranking | ✨ | Rerank with a local model | Reorder the top 50 with a small cross-encoder when one is set | The paraphrase group gains within a recorded time budget |
| **V0.14.124** | 🔜 | EG. Ranking | 🔧 | Ranking profile measured | Run the benchmark with each template's ranking | No template makes a group worse than General |
| **V0.14.125** | 🔜 | EG. Ranking | ✨ | Pinned results | Let administrators pin a file or card to a query | The pinned answer shows first, labelled, and its use is counted |
| **V0.14.126** | 🔜 | EG. Ranking | 🔧 | Results people open | Use which results are opened, kept per workspace and without names, as a small signal | Turning it off changes nothing else, and the benchmark does not drop |
| **V0.14.127** | 🔜 | EG. Ranking | ✨ | Why this result | Show the signals that placed a result | An administrator can explain a surprising order |
| **V0.14.128** | 🔜 | EH. Vectors at size | 🔧 | Vectors loaded without a stall | Load a workspace's vectors in the background and answer by keywords until ready | The first search after a start is never slow |
| **V0.14.129** | 🔜 | EH. Vectors at size | 🔧 | Vectors kept on disk | Map the vector file instead of rebuilding it at each start | A restart is ready for meaning search in seconds |
| **V0.14.130** | 🔜 | EH. Vectors at size | ✨ | Approximate search for large workspaces | Add a graph index above a size, with exact rescoring | A million passages answer in under 100 ms with recall above 0.95 |
| **V0.14.131** | 🔜 | EH. Vectors at size | 🔧 | Quantized first pass | Compare one byte per dimension first and rescore the best | Memory falls to a quarter with no group dropping |
| **V0.14.132** | 🔜 | EH. Vectors at size | 🔧 | Vector memory shared fairly | Unload the least used workspace first and say so in System | The budget is never passed |
| **V0.14.133** | 🔜 | EH. Vectors at size | 🔧 | Vectors checked against passages | Find passages without a vector and vectors without a passage | Maintenance repairs both and reports the counts |
| **V0.14.134** | 🔜 | EH. Vectors at size | 🔧 | Embedding in larger batches | Size batches by the provider's limits instead of a fixed 32 | Filling a workspace uses fewer requests |
| **V0.14.135** | 🔜 | EH. Vectors at size | ✨ | A built-in embedding model | Offer a small model that runs in the server without another program | Meaning search works on a fresh personal install after one download |
| **V0.14.136** | 🔜 | EH. Vectors at size | 🔧 | Embedding progress and cost | Show what is left, the pace and the cost before starting | An administrator can stop and continue it |
| **V0.14.137** | 🔜 | EI. Understanding beyond passages | ✨ | File digests (was V0.11.222) | Keep three to five sentences, key terms and the questions a file answers, made in the background, opt-in with the cost shown | A digest is made once and again only when the file changes |
| **V0.14.138** | 🔜 | EI. Understanding beyond passages | 🔧 | Digests in search and CAIRN (was V0.11.223) | Search digests, resolve them to passages and give them to CAIRN instead of a new summary | A file is found by its gist and the citation is a passage |
| **V0.14.139** | 🔜 | EI. Understanding beyond passages | ✨ | Folder digests | Summarise a folder from its files' digests | A folder's page says what is in it |
| **V0.14.140** | 🔜 | EI. Understanding beyond passages | ✨ | Topics of a workspace | Group files by meaning, named by their key terms | The map can be read by topic |
| **V0.14.141** | 🔜 | EI. Understanding beyond passages | ✨ | People, products and places | List names found in evidence with the files that mention them | A product's page lists its documents and decisions |
| **V0.14.142** | 🔜 | EI. Understanding beyond passages | ✨ | Questions a passage answers | Index generated questions beside passages, labelled | The question group gains |
| **V0.14.143** | 🔜 | EI. Understanding beyond passages | ✨ | Contradictions pointed out | Suggest pairs of passages that disagree on a date, number or decision for review | A reviewer sees both sides and nothing is changed |
| **V0.14.144** | 🔜 | EI. Understanding beyond passages | ✨ | Newer version suggested | Suggest that a file replaces another from names, dates and content | One click marks the old one superseded |
| **V0.14.145** | 🔜 | EI. Understanding beyond passages | ✨ | Related files | Show the nearest files and cards on a file's page with the reason | A reader finds the next document without searching |
| **V0.14.146** | 🔜 | EI. Understanding beyond passages | 🔧 | Brief notices drift | Say how much changed since CAIRN's brief was approved | An administrator knows when to refresh it |
| **V0.14.147** | 🔜 | EJ. The search page | 🔧 | Results as you type | Show the first results after a pause without losing the full search on Enter | No request is sent for each letter |
| **V0.14.148** | 🔜 | EJ. The search page | 🔧 | Search from anywhere | Open search from every page with one key and keep the page behind | Escape returns to the same place |
| **V0.14.149** | 🔜 | EJ. The search page | 🔧 | Preview beside the list | Show the file at the matching lines beside the results | A person reads five results without leaving the page |
| **V0.14.150** | 🔜 | EJ. The search page | 🔧 | Keyboard through results | Move, open, preview and cite with keys | The whole page works without a mouse |
| **V0.14.151** | 🔜 | EJ. The search page | 🔧 | Counts beside each filter | Show how many results each filter value has | A filter that gives nothing is greyed |
| **V0.14.152** | 🔜 | EJ. The search page | ✨ | Sort by date or name | Sort results by relevance, date or name | The choice is in the address |
| **V0.14.153** | 🔜 | EJ. The search page | ✨ | Recent and frequent searches | Offer a person's last searches, kept on their account, with a way to clear them | They appear in an empty search box |
| **V0.14.154** | 🔜 | EJ. The search page | ✨ | Alerts on a saved search | Tell a person when something new matches a saved search | One notice a day at most, with what is new |
| **V0.14.155** | 🔜 | EJ. The search page | ✨ | Export results | Save the list of results as CSV or Markdown with links | The file opens in a spreadsheet and holds only what the person can read |
| **V0.14.156** | 🔜 | EJ. The search page | ✨ | Act on several results | Label, move, verify or add to a task from the results | The change is previewed and can be undone |
| **V0.14.157** | 🔜 | EJ. The search page | ✨ | Search inside one file | Find words inside an open file, a PDF included, with next and previous | Matches are counted and highlighted |
| **V0.14.158** | 🔜 | EJ. The search page | ✨ | Search across workspaces, complete | Cover code symbols, tasks, projects and chats in the search across workspaces | One search answers where something is, with its workspace named |
| **V0.14.159** | 🔜 | EJ. The search page | ✨ | Similar to this | Start a search from a passage or a pasted text | The nearest passages come back without their own file |
| **V0.14.160** | 🔜 | EJ. The search page | ✨ | Search by picture | Find images like a given one when an embedding model reads pictures | A screenshot finds its older version |
| **V0.14.161** | 🔜 | EJ. The search page | 🔧 | Highlights that match | Mark the words that matched, stems and other names included | Every result shows at least one marked reason |
| **V0.14.162** | 🔜 | EK. Sources kept in step | 🔧 | Repository files by priority | Index README, docs and recently changed files first | A large repository is useful within a minute |
| **V0.14.163** | 🔜 | EK. Sources kept in step | 🔧 | Several branches of a repository | Follow more than one branch with each file's branch named | A search can be limited to a branch |
| **V0.14.164** | 🔜 | EK. Sources kept in step | ✨ | Tags and releases | Keep release notes and tags as evidence | `v2.1` finds what changed in it |
| **V0.14.165** | 🔜 | EK. Sources kept in step | ✨ | Wikis of repositories | Follow a repository's wiki as a source | A wiki page is found and cited |
| **V0.14.166** | 🔜 | EK. Sources kept in step | ✨ | Pull request diffs | Index the changed lines of merged pull requests | Why a line changed can be found by its code |
| **V0.14.167** | 🔜 | EK. Sources kept in step | 🔧 | Large tracker syncs resume | Continue a sync by cursor after any stop, page by page | Fifty thousand issues finish without a restart from zero |
| **V0.14.168** | 🔜 | EK. Sources kept in step | 🔧 | Deleted issues and files | Mark evidence removed at its source instead of leaving it | A search no longer finds what is gone, and its card says so |
| **V0.14.169** | 🔜 | EK. Sources kept in step | 🔧 | Index state per source | Show indexed, waiting, failed and skipped for each source with the reasons | An administrator can answer why a file is not found |
| **V0.14.170** | 🔜 | EK. Sources kept in step | 🔧 | Skipped files reviewable | List what was skipped and why, with *Index anyway* where allowed | A useful file over the limit is one click away |
| **V0.14.171** | 🔜 | EK. Sources kept in step | ✨ | Exclusion rules by folder | Let administrators leave folders and patterns out of the index in any workspace | An excluded file stays readable and is not found |
| **V0.14.172** | 🔜 | EK. Sources kept in step | ✨ | Re-index only what changed | Re-read only the formats a new indexer version changed | An upgrade that changes PDF reading leaves code alone |
| **V0.14.173** | 🔜 | EL. What is not found | ✨ | Looked for, not found (was V0.11.224) | Show administrators searches without results or a citation, aggregated within the retention rules | The top unanswered searches appear without anyone's name |
| **V0.14.174** | 🔜 | EL. What is not found | ✨ | Turn a gap into a task | Make a task or a request for evidence from an unanswered search | The person who writes it is told what was asked |
| **V0.14.175** | 🔜 | EL. What is not found | 🔧 | Search health over time | Chart searches, zero-result rate and opened results by week | An administrator sees whether a change helped |
| **V0.14.176** | 🔜 | EL. What is not found | ✨ | Judged answers improve ranking | Feed good and wrong answer marks to the workspace's own benchmark | A corrected answer becomes a test |
| **V0.14.177** | 🔜 | EL. What is not found | 🔧 | Coverage by folder and kind | Show how much of each folder is searchable by words, meaning and digests | The weakest folder is named |
| **V0.14.178** | 🔜 | EM. Every format seen | 🔧 | Preview: tables | Show CSV and sheets as a grid with sorting, filter and a fixed header | A table of 50,000 rows scrolls and is not downloaded whole |
| **V0.14.179** | 🔜 | EM. Every format seen | 🔧 | Preview: PDF pages | Show PDF pages in the app with the cited lines marked | A citation opens its page with the sentence highlighted |
| **V0.14.180** | 🔜 | EM. Every format seen | 🔧 | Preview: code | Colour code and link line numbers | A link to a line opens it in view |
| **V0.14.181** | 🔜 | EM. Every format seen | 🔧 | Preview: notebooks | Show cells with their code and text | A notebook reads as in its own program |
| **V0.14.182** | 🔜 | EM. Every format seen | 🔧 | Preview: diagrams | Draw Mermaid and draw.io files without running anything from them | A hostile diagram runs no script |
| **V0.14.183** | 🔜 | EM. Every format seen | 🔧 | Preview: mail | Show sender, dates, body and attachments of a message | Remote images are never fetched |
| **V0.14.184** | 🔜 | EM. Every format seen | 🔧 | Preview: pictures | Zoom, turn and step through images of a folder | The keyboard moves between them |
| **V0.14.185** | 🔜 | EM. Every format seen | 🔧 | Preview: sound and video | Play accepted recordings in the app with their transcript when there is one | A transcript line starts playing at its time |
| **V0.14.186** | 🔜 | EM. Every format seen | ✨ | Sound and video accepted | Accept common recordings within the size limits and find them by name | A meeting recording is kept as evidence |
| **V0.14.187** | 🔜 | EM. Every format seen | ✨ | Recordings transcribed | Transcribe recordings with a local speech program when one is set, in the background | A sentence said in a meeting is found with its time |
| **V0.14.188** | 🔜 | EM. Every format seen | 🔧 | Preview: archives | List the contents of an archive without unpacking it | A file inside can be opened if its kind is accepted |
| **V0.14.189** | 🔜 | EM. Every format seen | 🔧 | Preview failures say what to do | Show the reason and the original's download when a preview cannot be made | No preview ends in an empty frame |
| **V0.14.190** | 🔜 | EN. Search for scripts and agents | 🔧 | Search API with the same language | Accept the query language, sorting and grouping in the search routes | A script gets the page's results in its order |
| **V0.14.191** | 🔜 | EN. Search for scripts and agents | 🔧 | Search over MCP, complete | Give outside agents filters, symbols, cards, related files and digests | An agent finds a decision by its number |
| **V0.14.192** | 🔜 | EN. Search for scripts and agents | 🔧 | Passages with their surroundings | Let a reader ask for the lines before and after a passage | An agent no longer opens a whole file for one paragraph |
| **V0.14.193** | 🔜 | EN. Search for scripts and agents | 🔧 | CAIRN plans its searches | Let CAIRN try other words, a filter or a name when a search finds little, within its steps | The multi-hop group gains in the evaluation |
| **V0.14.194** | 🔜 | EN. Search for scripts and agents | 🔧 | CAIRN says what it searched | Show the queries and filters of an answer with their counts | A person repeats a search with one click |
| **V0.14.195** | 🔜 | EN. Search for scripts and agents | 🔧 | Search results fit the model | Choose how many passages to send from the model's window | A small local model is never sent more than it reads |
| **V0.14.196** | 🔜 | EN. Search for scripts and agents | ✨ | Answer from tables | Let CAIRN count, sum and filter a sheet with a checked expression instead of reading rows | A total is right and cites the range |
| **V0.14.197** | 🔜 | EN. Search for scripts and agents | ✨ | Compare documents | Compare two or more files by topic with citations on each side | A contract comparison names every changed clause |
| **V0.14.198** | 🔜 | EN. Search for scripts and agents | 🔧 | Evaluation of answers grows | Extend `ask-eval` with French, tables, code and long documents | The set has a hundred cases and a floor per group |
| **V0.14.199** | 🔜 | EO. Closing | 📘 | Search guide rewritten | Describe the query language, filters, ranking and formats with examples that run | Each example gives its result on the benchmark workspace |
| **V0.14.200** | 🔜 | EO. Closing | 🔒 | Security review of 0.14 | Review the new readers, archive unpacking, recognition programs, synonyms and alerts | No open high or medium finding |
| **V0.14.201** | 🔜 | EO. Closing | 📘 | Walkthrough of 0.14 | Search the benchmark workspace as three roles and tick or narrow each row | Every row is ✅ or narrowed with its reason |

## Decisions to agree before V0.14.1

| # | Decision | Options | Proposed |
|---|---|---|---|
| D1 | Text recognition of scans | (a) Tesseract as an optional program, like LibreOffice; (b) a vision model; (c) both | (c): Tesseract first, no AI needed; the model only where one is set |
| D2 | Index refresh | (a) one version bump per row; (b) bumps gathered at the end of a track | (b), so a server re-indexes a few times and not eighty |
| D3 | Languages of word endings | (a) English and French; (b) all the stemmer offers | (b), with English and French measured by the benchmark |

## Verification and handoff

The checks of [CONTRIBUTING.md](../CONTRIBUTING.md) run on every row; a row that adds logic adds its test. A check that was not run is written as not run in the changelog. The line closes when its last track is done and the maintainer has ticked or narrowed each row; the [0.15 line](RELEASES_0.15.md) follows. A new stored field, kind or entity includes its migration in both dialects and its place in workspace archives in the same row. The order is a plan, not a calendar.
