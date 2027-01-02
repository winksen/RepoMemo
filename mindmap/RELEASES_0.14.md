# RepoMemo releases: 0.14 (search and indexing)

> **Current:** `V0.14.264` (2026-12-30) · **Next:** the 🔜 rows below wait for the pilots ([V0.15.86](RELEASES_0.15.md)), except what the published pre-release needs

> **Theme:** Everything people put in is read, found by the words, meaning and names they use, and judged by a benchmark · **Related:** [Roadmap](ROADMAP.md#the-lines-from-012-to-10) · [Plan to 1.0](plans/2026-12-23-road-to-1.0.md) · [Commit standard](../COMMIT_AND_RELEASE_BLUEPRINT.md)

**Why:** CSV, OpenDocument, notebooks, archives and C are refused at upload, code symbols cover 8 languages, scans are not read, a query has no phrase or exclusion, and no relevance figure is measured.

**Status:** proposed on 2026-12-23. One commit per row, named `v0.14.N Title`. Read the code before building a row: if its *done when* already holds, mark it dropped and say so. Split a row that is too large and renumber only unshipped rows. Each built row sets the product version to its own number and updates the changelog, this index, the roadmap and the guides in the same commit.

**Tracks:** EA. The benchmark first (V0.14.1 to V0.14.8) · EP. CAIRN reads the source as it is (V0.14.9 to V0.14.15) · EQ. The index says what it holds (V0.14.16 to V0.14.21) · EC. Documents read better (V0.14.22 to V0.14.41) · EB. More files read (V0.14.42 to V0.14.58) · ED. Code understood (V0.14.59 to V0.14.72) · EE. Passages and languages (V0.14.73 to V0.14.83) · EF. A query language people can guess (V0.14.84 to V0.14.92) · EG. Ranking (V0.14.93 to V0.14.100) · EH. Vectors at size (V0.14.101 to V0.14.108) · EI. Understanding beyond passages (V0.14.109 to V0.14.117) · EJ. The search page (V0.14.118 to V0.14.131) · EK. Sources kept in step (V0.14.132 to V0.14.142) · EL. What is not found (V0.14.143 to V0.14.146) · EM. Every format seen (V0.14.147 to V0.14.157) · EN. Search for scripts and agents (V0.14.158 to V0.14.165) · EO. Closing (V0.14.166 to V0.14.168). · EV. Screen fixes (V0.14.169 onward) · EW. Code quality (V0.14.229 to V0.14.264)

**To validate the line:** [the walkthrough](technical/walkthrough-0.14.md). It has not been run, so the rows stay 🧪.

**What 0.13 left:** its rows are built and wait for [the walkthrough](technical/walkthrough-0.13.md), with real keys; nothing of it holds up this line.

**Entry:** The 0.12 line has closed, so each new column and table is written once for both databases.

**Exit:** The retrieval benchmark runs in CI on both databases with every group above its recorded floor, every accepted format has a fixture, and an administrator can see what is not found.

**Scope control:** Works without AI first; AI-made text stays labelled, opt-in and budgeted. No outside search service.

**Type:** ✨ Feature · 🔧 Enhancement · 🐞 Fix · 🔒 Security · 📘 Update (docs, process, evidence, release).
**Status:** ✅ shipped (with date) · 🧪 built, not validated · 🔄 in progress · 🔜 planned.

## Every release

| Release | Status | Track | Type | Area | What changes | Done when |
|---|---|---|---|---|---|---|
| **V0.14.0** | 🧪 2026-12-26 | EA. The benchmark first | 📘 | The line opens | Read this index against the code, drop rows that already hold, take the decisions below and record what the 0.13 line left | Every row still describes a gap in the code, and each decision has its date |
| **V0.14.1** | 🧪 2026-12-26 | EA. The benchmark first | 📘 | Retrieval benchmark: the files (was V0.11.199) | Add `retrieval-eval-v1` with about 150 made-up files: notes, PDF, Word, Excel, slides, code, issues | The fixture loads in one command and holds no real person or company |
| **V0.14.2** | 🧪 2026-12-26 | EA. The benchmark first | 📘 | Retrieval benchmark: the questions | Label about 120 queries in groups: exact, paraphrase, identifier, file name, French, question, multi-hop, stale trap | Each query names the passages that answer it |
| **V0.14.3** | 🧪 2026-12-26 | EA. The benchmark first | 📘 | Retrieval benchmark: the run | Print recall at 5 and 10, MRR, nDCG at 10, the zero-result rate and the time per group | The run takes under a minute without a model |
| **V0.14.4** | 🧪 2026-12-26 | EA. The benchmark first | 📘 | Retrieval benchmark in CI | Fail when a group drops below its recorded floor, on both databases | A deliberately worse ranking is refused |
| **V0.14.5** | 🧪 2026-12-26 | EA. The benchmark first | 📘 | Recorded vectors for the benchmark | Keep vectors of the fixture so meaning search is measured without a model. Narrowed: the benchmark records and replays them, and the maintainer records them once with a real model | The hybrid groups give the same figures on every machine |
| **V0.14.6** | 🧪 2026-12-26 | EA. The benchmark first | ✨ | Compare two rankings | Show which queries got better and worse between two runs | A ranking change is reviewed by its effect, not by its total |
| **V0.14.7** | 🧪 2026-12-26 | EA. The benchmark first | ✨ | Your own questions as a benchmark | Let an administrator keep queries with their expected file and run them | A workspace has its own score, kept on the server |
| **V0.14.8** | 🧪 2026-12-26 | EA. The benchmark first | 📘 | Extraction quality fixtures | Keep the expected text of one hard file per format | A reader change that loses a table or heading fails |
| **V0.14.9** | 🧪 2026-12-26 | EP. CAIRN reads the source as it is | 🐞 | Layout kept when CAIRN reads | `read_file` joins every line of a passage into one; keep line breaks, indentation and table rows | A Python function and a Markdown table reach the model as they are in the file |
| **V0.14.10** | 🧪 2026-12-26 | EP. CAIRN reads the source as it is | 🐞 | No passage skipped between pages | `read_file` takes six passages but sends 6,000 characters, and drops the rest with the line that says where to go on; end a page at the last passage shown, always say where the next starts, and give no handle to a passage that was not shown | Reading a long file page by page gives every passage once |
| **V0.14.11** | 🧪 2026-12-26 | EP. CAIRN reads the source as it is | 🐞 | Long passages read whole | A passage is cut at 1,800 characters when read, and code passages reach 3,600; go on inside it on the next page | The last line of the longest code passage can be read |
| **V0.14.12** | 🧪 2026-12-26 | EP. CAIRN reads the source as it is | ✨ | Read a named place | Let CAIRN and outside agents ask for lines, a page, a slide, the rows of a sheet, or the text around a passage | "Lines 120 to 180" and "page 4" give that text and nothing else |
| **V0.14.13** | 🧪 2026-12-26 | EP. CAIRN reads the source as it is | ✨ | Outline before reading | Give the headings, symbols, pages or sheets of a file with where each starts | CAIRN opens the right part of a 200-page file in two steps |
| **V0.14.14** | 🧪 2026-12-26 | EP. CAIRN reads the source as it is | ✨ | Exact text, every place | Find a string as it is written, signs included, such as an error code or a setting, and count all its places | `REPOMEMO_AI_PROXY=` and `E-1042/b` are found, with the number of files that hold them |
| **V0.14.15** | 🧪 2026-12-26 | EP. CAIRN reads the source as it is | 🔧 | CAIRN searches with filters | `search_evidence` filters by kind and folder only; add dates, source, language and review state | "What did the accepted decisions of March say" is one search |
| **V0.14.16** | 🧪 2026-12-26 | EQ. The index says what it holds | 🔧 | What was read of each file | Record the pages, sheets, rows and characters read, what was left out at a limit, and why; today a text over 3 million characters, a sheet over 50,000 rows or a workbook over 50 sheets is cut and nothing says so | A file cut at a limit says so on its page and in the console |
| **V0.14.17** | 🧪 2026-12-26 | EQ. The index says what it holds | 🔧 | CAIRN knows what it cannot see | Tell it in its search and read results when a file is waiting, failed or partly read | An answer that rests on a partly read file says so |
| **V0.14.18** | 🧪 2026-12-26 | EQ. The index says what it holds | ✨ | Tables kept as tables | Keep the columns, types and rows of sheets beside their passages, and of CSV files once they are read, for V0.14.163 | A sum over 20,000 rows is right without sending the rows to a model |
| **V0.14.19** | 🧪 2026-12-26 | EQ. The index says what it holds | 🔧 | The same ranking on both databases | PostgreSQL's `ts_rank` does not weigh rare words as SQLite's `bm25` does; score both by one formula | No benchmark group differs by more than three points between the two, and `api billing` finds the billing file first on both |
| **V0.14.20** | 🧪 2026-12-26 | EQ. The index says what it holds | 📘 | The benchmark among many files | Run the same questions with 10,000, 100,000 and 1,000,000 other passages around them, on both databases | Recall and time are recorded for each size, and decide when V0.14.102 is needed |
| **V0.14.21** | 🧪 2026-12-26 | EQ. The index says what it holds | 📘 | The index against whole files | Ask the same questions with passages from the index, then with the whole file given to the model | The questions the index loses are listed with the step that lost them |
| **V0.14.22** | 🧪 2026-12-26 | EC. Documents read better | ✨ | Scans read with text recognition | Read image-only PDF pages with Tesseract when it is installed, in the background, in the languages the workspace chooses | A scanned contract is found by a sentence in it and cites its page, and a French scan keeps its accents |
| **V0.14.23** | 🧪 2026-12-26 | EC. Documents read better | ✨ | Text in screenshots | Run the same recognition on images that hold text | A screenshot of an error is found by its message |
| **V0.14.24** | 🧪 2026-12-26 | EC. Documents read better | 🔧 | Recognition says how sure it is | Mark recognised text and its confidence, and never verify it by itself | A citation of a scan says it was recognised |
| **V0.14.25** | 🧪 2026-12-26 | EC. Documents read better | 🔧 | PDF columns in reading order | Order two-column pages by column, not by line | The fixture's sentences are whole |
| **V0.14.26** | 🧪 2026-12-26 | EC. Documents read better | 🔧 | PDF tables as rows | Keep a table's cells with their header | A figure in a table is cited with its row and column |
| **V0.14.27** | 🧪 2026-12-26 | EC. Documents read better | 🔧 | PDF headings and outline | Use the outline and type size as heading paths | A passage names its chapter |
| **V0.14.28** | 🧪 2026-12-26 | EC. Documents read better | 🔧 | Headers and footers left out | Drop lines repeated on most pages | A company name in every footer no longer fills results |
| **V0.14.29** | 🧪 2026-12-26 | EC. Documents read better | 🔧 | Word comments and tracked changes | Read comments apart and index the text as accepted | A deleted sentence is not found; a comment is, labelled |
| **V0.14.30** | 🧪 2026-12-26 | EC. Documents read better | 🔧 | Word tables and footnotes | Keep table headers with rows and footnotes with their mark | Both are in the right passage |
| **V0.14.31** | 🧪 2026-12-26 | EC. Documents read better | 🔧 | Slides with notes and order | Read titles, body and table cells in visual order; notes are read today | A result names the slide's title |
| **V0.14.32** | 🧪 2026-12-26 | EC. Documents read better | 🔧 | Excel formulas and named ranges | Index names and, on request, formulas beside values | `TotalRevenue` finds its cell |
| **V0.14.33** | 🧪 2026-12-26 | EC. Documents read better | 🔧 | Excel dates and numbers as shown | Read cells with their number format | A date is found as people read it |
| **V0.14.34** | 🧪 2026-12-26 | EC. Documents read better | 🔧 | Hidden sheets and rows labelled | Say when text comes from a hidden sheet or row | Nobody is surprised by a hit they cannot see |
| **V0.14.35** | 🧪 2026-12-26 | EC. Documents read better | 🔧 | Mail threads | Join messages of one thread by their identifiers and trim quoted replies | A thread shows once with its messages in order |
| **V0.14.36** | 🧪 2026-12-26 | EC. Documents read better | ✨ | Mail attachments as evidence | Keep attachments as files linked to their message | An attached PDF is found and leads back to the mail |
| **V0.14.37** | 🧪 2026-12-26 | EC. Documents read better | 🔧 | OneNote pages with their section | Keep section and page titles as heading path | A passage names its page |
| **V0.14.38** | 🧪 2026-12-26 | EC. Documents read better | 🔧 | Encoding detected | Detect Windows-1252, UTF-16 and other encodings | An old French text file shows its accents |
| **V0.14.39** | 🧪 2026-12-26 | EC. Documents read better | 🔧 | Password-protected files say so | Recognise an encrypted document and ask for an unprotected copy | The file's page states the reason instead of a failure |
| **V0.14.40** | 🧪 2026-12-26 | EC. Documents read better | 🔧 | Partial readings kept | Keep the pages read when one page fails, with what is missing | One bad page no longer loses a 400-page file |
| **V0.14.41** | 🧪 2026-12-26 | EC. Documents read better | 🔧 | Very large files in parts | Index a file beyond the text cap in parts, up to a higher limit | A word at the end of a very long file is found |
| **V0.14.42** | 🧪 2026-12-26 | EB. More files read | ✨ | Read: CSV and TSV | Accept the format and read as a table with the header repeated in every passage, the separator and encoding detected | A fixture is uploaded, previewed and found by a word only it holds |
| **V0.14.43** | 🧪 2026-12-26 | EB. More files read | ✨ | Read: OpenDocument text and slides | Accept the formats and read `.odt` with headings, lists and tables, and `.odp` like PowerPoint | A fixture is uploaded, previewed and found by a word only it holds |
| **V0.14.44** | 🧪 2026-12-26 | EB. More files read | ✨ | Read: OpenDocument sheets | Accept the format and read `.ods` like Excel | A fixture is uploaded, previewed and found by a word only it holds |
| **V0.14.45** | 🧪 2026-12-26 | EB. More files read | ✨ | Read: RTF | Accept the format and read text and headings of `.rtf` | A fixture is uploaded, previewed and found by a word only it holds |
| **V0.14.46** | 🧪 2026-12-26 | EB. More files read | ✨ | Read: EPUB | Accept the format and read chapters in order with their titles | A fixture is uploaded, previewed and found by a word only it holds |
| **V0.14.47** | 🧪 2026-12-26 | EB. More files read | ✨ | Read: Jupyter notebooks | Accept the format and read cells in order, code and text apart, outputs left out by default | A fixture is uploaded, previewed and found by a word only it holds |
| **V0.14.48** | 🧪 2026-12-26 | EB. More files read | ✨ | Read: log files | Accept the format and read `.log` by time blocks with a cap per file | A fixture is uploaded, previewed and found by a word only it holds |
| **V0.14.49** | 🧪 2026-12-26 | EB. More files read | ✨ | Read: XML | Accept the format and read elements as text with their path | A fixture is uploaded, previewed and found by a word only it holds |
| **V0.14.50** | 🧪 2026-12-26 | EB. More files read | ✨ | Read: HTML saved from a page | Accept the format and keep the article and leave out menus, scripts and styles | A fixture is uploaded, previewed and found by a word only it holds |
| **V0.14.51** | 🧪 2026-12-26 | EB. More files read | ✨ | Read: reStructuredText, AsciiDoc, Org and LaTeX | Accept the formats and read their headings and text without the markup | A fixture is uploaded, previewed and found by a word only it holds |
| **V0.14.52** | 🧪 2026-12-26 | EB. More files read | ✨ | Read: subtitles | Accept the format and read `.srt` and `.vtt` with their times as locators | A fixture is uploaded, previewed and found by a word only it holds |
| **V0.14.53** | 🧪 2026-12-26 | EB. More files read | ✨ | Read: calendars and contacts | Accept the formats and read `.ics` events with dates and places, and `.vcf` names, organizations and notes | A fixture is uploaded, previewed and found by a word only it holds |
| **V0.14.54** | 🧪 2026-12-26 | EB. More files read | ✨ | Read: JSON Lines | Accept the format and read `.jsonl` one record at a time | A fixture is uploaded, previewed and found by a word only it holds |
| **V0.14.55** | 🧪 2026-12-26 | EB. More files read | ✨ | Read: diagrams as text | Accept the format and read Mermaid, PlantUML and draw.io labels | A fixture is uploaded, previewed and found by a word only it holds |
| **V0.14.56** | 🧪 2026-12-26 | EB. More files read | ✨ | Read: HEIC and AVIF photos | Accept the format and accept, preview and describe like other images | A fixture is uploaded, previewed and found by a word only it holds |
| **V0.14.57** | 🧪 2026-12-26 | EB. More files read | ✨ | Read: ZIP archives | Accept the format and offer to unpack an uploaded archive into a folder within the import limits | A fixture is uploaded, previewed and found by a word only it holds |
| **V0.14.58** | 🧪 2026-12-26 | EB. More files read | ✨ | Read: Outlook mailboxes | Accept the format and read `.pst` and `.mbox` message by message as a job | A fixture is uploaded, previewed and found by a word only it holds |
| **V0.14.59** | 🧪 2026-12-26 | ED. Code understood | ✨ | Symbols: C and C++ | Accept their files and read declarations with their grammars, with passages cut at them | The fixture's functions and types are found under Code symbols |
| **V0.14.60** | 🧪 2026-12-26 | ED. Code understood | ✨ | Symbols: Ruby, Kotlin, Swift and Scala | Accept their files and read declarations with their grammars, with passages cut at them | The fixture's functions and types are found under Code symbols |
| **V0.14.61** | 🧪 2026-12-26 | ED. Code understood | ✨ | Symbols: shell and PowerShell | Read functions of scripts with their grammars, with passages cut at them | The fixture's functions and types are found under Code symbols |
| **V0.14.62** | 🧪 2026-12-26 | ED. Code understood | ✨ | Symbols: SQL, CSS and Terraform | Read declarations with their grammars, with passages cut at them, and accept `.tf` files | The fixture's functions and types are found under Code symbols |
| **V0.14.63** | 🧪 2026-12-26 | ED. Code understood | ✨ | Symbols: Dart, Lua and Elixir | Accept their files and read declarations with their grammars, with passages cut at them | The fixture's functions and types are found under Code symbols |
| **V0.14.64** | 🧪 2026-12-26 | ED. Code understood | ✨ | Vue, Svelte and Astro files | Read the script and template parts with their own grammars | A component is found by a method inside it |
| **V0.14.65** | 🧪 2026-12-26 | ED. Code understood | ✨ | Build and pipeline files | Read `Dockerfile`, `Makefile`, workflow and Compose files by target, job and service | A job name finds its definition |
| **V0.14.66** | 🧪 2026-12-26 | ED. Code understood | ✨ | Protocol and schema files | Read `.proto`, GraphQL and OpenAPI operations as symbols | An operation's name finds its definition |
| **V0.14.67** | 🧪 2026-12-26 | ED. Code understood | 🔧 | Symbols carry their documentation | Attach the comment above a declaration to its symbol | Searching the comment's words finds the function |
| **V0.14.68** | 🧪 2026-12-26 | ED. Code understood | 🔧 | Signatures in results | Show parameters and return type of a symbol | Two overloads can be told apart |
| **V0.14.69** | 🧪 2026-12-26 | ED. Code understood | ✨ | Where a symbol is used | List mentions of a symbol across files, grouped by file | A function's page answers who calls it by name |
| **V0.14.70** | 🧪 2026-12-26 | ED. Code understood | 🔧 | Test, generated and vendored code recognised | Label tests, generated, minified and vendored files by path and content; rank tests after code and leave the others out unless asked. A repository already leaves out lock files, minified and vendored code | `login` lists the implementation first, and an uploaded generated file does not fill a results page |
| **V0.14.71** | 🧪 2026-12-26 | ED. Code understood | 🔧 | Notebook and script imports linked | Turn imports into links between files | A file's connections show what it uses |
| **V0.14.72** | 🧪 2026-12-26 | ED. Code understood | 🔧 | Commit messages searchable | Index the messages of the commits that last changed each file | A reason written only in a commit is found |
| **V0.14.73** | 🧪 2026-12-26 | EE. Passages and languages | 🔧 | Context in embedded passages (was V0.11.221) | Embed a passage with its folder, kind and locator beside the title and heading it has today | The paraphrase group gains |
| **V0.14.74** | 🧪 2026-12-26 | EE. Passages and languages | ✨ | Word endings by language (was V0.11.210) | Let a workspace choose its language and add stemmed words beside the exact ones | `policies` finds `policy` and `décisions` finds `décision` |
| **V0.14.75** | 🧪 2026-12-26 | EE. Passages and languages | ✨ | The language of a workspace | Choose it in the settings of the workspace | A workspace in German finds a word by its other endings |
| **V0.14.76** | 🧪 2026-12-26 | EE. Passages and languages | 🔧 | Language of each file | Detect a file's language and use its word endings | A mixed French and English workspace searches both well |
| **V0.14.77** | 🧪 2026-12-26 | EE. Passages and languages | 🔧 | Words of other scripts | Index two-character pieces of Chinese, Japanese and Korean, and fold the letter forms and marks of Arabic and Hebrew | A Japanese phrase is found, and an Arabic word is found with and without its marks |
| **V0.14.78** | 🧪 2026-12-26 | EE. Passages and languages | 🔧 | Numbers and units | Treat `10 MB`, `10MB` and `10 megabytes` alike | Each form finds the others |
| **V0.14.79** | 🧪 2026-12-26 | EE. Passages and languages | 🔧 | Dates as people write them | Read dates in text into one form kept beside the passage | `March 2025` finds `2025-03-14` |
| **V0.14.80** | 🧪 2026-12-26 | EE. Passages and languages | 🔧 | Identifiers split and whole | The words inside a name are indexed today; read a name typed in the search the same way, with the exact form first | The identifier group of the benchmark holds |
| **V0.14.81** | 🧪 2026-12-26 | EE. Passages and languages | 🔧 | Lists and tables stay whole | Cut between items, never inside a row | No passage starts in the middle of a row |
| **V0.14.82** | 🧪 2026-12-26 | EE. Passages and languages | 🔧 | Vectors of two models kept | Fill the vectors of a new embedding model beside the old ones, and remove the old at the end | Both are there until the last passage has its new vector |
| **V0.14.83** | 🧪 2026-12-26 | EE. Passages and languages | 🔧 | A new embedding model without a gap | Fill new vectors beside the old and switch at the end | Meaning search never stops during a change of model |
| **V0.14.84** | 🧪 2026-12-26 | EF. A query language people can guess | ✨ | Exact phrases and whole words | Match words in quotes in order and as whole words | `"connection pool"` leaves out files with the words apart, and `"auth"` no longer finds `author` |
| **V0.14.85** | 🧪 2026-12-26 | EF. A query language people can guess | ✨ | Words left out | Leave out words and phrases after a minus sign | `deploy -docker` holds no result with docker |
| **V0.14.86** | 🧪 2026-12-26 | EF. A query language people can guess | ✨ | Either word | Accept `OR` between words and groups | `invoice OR receipt` finds both |
| **V0.14.87** | 🧪 2026-12-26 | EF. A query language people can guess | ✨ | Filters typed in the search box | Accept `type:`, `lang:`, `in:` for a folder and `from:` for a source, with completion in the search box and the same filter shown as a chip | Typing it and choosing it in the menu give the same address and results |
| **V0.14.88** | 🧪 2026-12-26 | EF. A query language people can guess | ✨ | More filters typed | Accept `by:` for the last author, `label:`, `is:` for evidence state, `before:`, `after:`, `name:` and `has:` for comments, tasks or cards, with completion in the search box and the same filter shown as a chip | Typing it and choosing it in the menu give the same address and results |
| **V0.14.89** | 🧪 2026-12-26 | EF. A query language people can guess | 🔧 | All the words of a long question | A query uses its first 12 words and drops the rest in silence; use the rarest ones and say which | A pasted sentence of 30 words finds its file |
| **V0.14.90** | 🧪 2026-12-26 | EF. A query language people can guess | 🔧 | Misspelt words | Offer and, when nothing matches, use the nearest indexed word, saying so | `kuberentes` shows results for `kubernetes` with a way back |
| **V0.14.91** | 🧪 2026-12-26 | EF. A query language people can guess | ✨ | Words that mean the same | Use approved glossary terms and their other names in search, and pairs an administrator approves, suggested from searches without results | Searching an abbreviation finds its full form, and an approved pair works at the next search |
| **V0.14.92** | 🧪 2026-12-26 | EF. A query language people can guess | 🔧 | Nothing found, what now | Say which word or filter removed every result and offer to drop it | One click turns an empty page into results |
| **V0.14.93** | 🧪 2026-12-26 | EG. Ranking | 🔧 | Ranking signals (was V0.11.220) | Raise passages cited by approved cards or linked often, lower those needing review, put the current version first, and set the weights of title, path and heading by the benchmark | The stale-trap and multi-hop groups gain and no group drops |
| **V0.14.94** | 🧪 2026-12-26 | EG. Ranking | 🔧 | Words near each other | Raise passages where the words are close | A sentence with both words beats two far apart |
| **V0.14.95** | 🧪 2026-12-26 | EG. Ranking | 🔧 | A first page of several files | Group a file's passages under its best, with the rest one click away (today a file gives up to three), and avoid ten results of one folder when others match as well | Ten passages of one file take one place, and a broad query names several sources |
| **V0.14.96** | 🧪 2026-12-26 | EG. Ranking | 🔧 | Copies folded in results | Show one of near-identical files or passages, with a count of the others the person may read | Five copies of a policy show once, the verified one first, and a licence header appears once |
| **V0.14.97** | 🧪 2026-12-26 | EG. Ranking | ✨ | Rerank with a local model | Reorder the top 50 with a small cross-encoder when one is set | The paraphrase group gains within a recorded time budget |
| **V0.14.98** | 🧪 2026-12-26 | EG. Ranking | 🔧 | Ranking profile measured | Run the benchmark with each template's ranking | No template makes a group worse than General |
| **V0.14.99** | 🧪 2026-12-26 | EG. Ranking | ✨ | Pinned results | Let administrators pin a file or card to a query | The pinned answer shows first, labelled, and its use is counted |
| **V0.14.100** | 🧪 2026-12-26 | EG. Ranking | ✨ | Why these results | Show how the query was read (words, phrases, filters and what was added) and the signals that placed each result | An administrator can explain a surprising order |
| **V0.14.101** | 🧪 2026-12-27 | EH. Vectors at size | 🔧 | Vectors kept on disk | Map the vector file instead of rebuilding it at each start, and answer by keywords until it is ready | A restart is ready for meaning search in seconds, and the first search is never slow |
| **V0.14.102** | 🧪 2026-12-27 | EH. Vectors at size | 🔧 | One byte per dimension first | Compare one byte per dimension first and rescore the best | Memory falls to a quarter with no group dropping |
| **V0.14.103** | 🧪 2026-12-27 | EH. Vectors at size | 🔧 | Large workspaces scanned by several threads | Share the scan among threads; a graph index is not needed, since the scan finds everything (planned as an approximate search) | A million passages answer in about 100 ms |
| **V0.14.104** | 🧪 2026-12-27 | EH. Vectors at size | 🔧 | Vector memory shared fairly | Unload the least used workspace first and say so in System | The budget is never passed |
| **V0.14.105** | 🧪 2026-12-27 | EH. Vectors at size | 🔧 | Vectors checked against passages | Find passages without a vector and vectors without a passage | Maintenance repairs both and reports the counts |
| **V0.14.106** | 🧪 2026-12-27 | EH. Vectors at size | 🔧 | Embedding in larger batches | Size batches by the provider's limits instead of a fixed 32 | Filling a workspace uses fewer requests |
| **V0.14.107** | 🧪 2026-12-27 | EH. Vectors at size | ✨ | A built-in embedding model | Offer a small model that runs in the server without another program | Meaning search works on a fresh personal install after one download |
| **V0.14.108** | 🧪 2026-12-27 | EH. Vectors at size | 🔧 | Embedding progress | Show what is left and the pace while passages are embedded; the cost is said before the start since V0.13.80 | An administrator can stop and continue it |
| **V0.14.109** | 🧪 2026-12-27 | EI. Understanding beyond passages | ✨ | File digests (was V0.11.222) | Keep three to five sentences, key terms and the questions a file answers, made in the background, opt-in with the cost shown | A digest is made once and again only when the file changes |
| **V0.14.110** | 🧪 2026-12-27 | EI. Understanding beyond passages | 🔧 | Digests in search and CAIRN (was V0.11.223) | Search digests, resolve them to passages and give them to CAIRN instead of a new summary | A file is found by its gist or by a question it answers, and the citation is a passage |
| **V0.14.111** | 🧪 2026-12-27 | EI. Understanding beyond passages | ✨ | Folder digests | Summarise a folder from its files' digests | A folder's page says what is in it |
| **V0.14.112** | 🧪 2026-12-27 | EI. Understanding beyond passages | ✨ | Topics of a workspace | Group files by meaning, named by their key terms | The map can be read by topic |
| **V0.14.113** | 🧪 2026-12-27 | EI. Understanding beyond passages | ✨ | People, products and places | List names found in evidence with the files that mention them | A product's page lists its documents and decisions |
| **V0.14.114** | 🧪 2026-12-27 | EI. Understanding beyond passages | ✨ | Contradictions pointed out | Suggest pairs of passages that disagree on a date, number or decision for review | A reviewer sees both sides and nothing is changed |
| **V0.14.115** | 🧪 2026-12-27 | EI. Understanding beyond passages | ✨ | Newer version suggested | Suggest that a file replaces another from names, dates and content | One click marks the old one superseded |
| **V0.14.116** | 🧪 2026-12-27 | EI. Understanding beyond passages | ✨ | Related files | Show the nearest files and cards on a file's page with the reason | A reader finds the next document without searching |
| **V0.14.117** | 🧪 2026-12-27 | EI. Understanding beyond passages | 🔧 | Brief notices drift | Say how much changed since CAIRN's brief was approved | An administrator knows when to refresh it |
| **V0.14.118** | 🧪 2026-12-27 | EJ. The search page | 🔧 | Results as you type | Show the first results after a pause without losing the full search on Enter | No request is sent for each letter |
| **V0.14.119** | 🧪 2026-12-27 | EJ. The search page | 🔧 | Search from anywhere | Open search from every page with one key and keep the page behind | Escape returns to the same place |
| **V0.14.120** | 🧪 2026-12-27 | EJ. The search page | 🔧 | Preview beside the list | Show the file at the matching lines beside the results | A person reads five results without leaving the page |
| **V0.14.121** | 🧪 2026-12-27 | EJ. The search page | 🔧 | Keyboard through results | Move, open, preview and cite with keys | The whole page works without a mouse |
| **V0.14.122** | 🧪 2026-12-27 | EJ. The search page | 🔧 | Counts beside each filter | Show how many results each filter value has | A filter that gives nothing is greyed |
| **V0.14.123** | 🧪 2026-12-27 | EJ. The search page | ✨ | Sort by date or name | Sort results by relevance, date or name | The choice is in the address |
| **V0.14.124** | 🧪 2026-12-27 | EJ. The search page | ✨ | Recent and frequent searches | Offer a person's last searches, kept on their account, with a way to clear them | They appear in an empty search box |
| **V0.14.125** | 🧪 2026-12-27 | EJ. The search page | ✨ | Alerts on a saved search | Tell a person when something new matches a saved search | One notice a day at most, with what is new |
| **V0.14.126** | 🧪 2026-12-27 | EJ. The search page | ✨ | Export results | Save the list of results as CSV or Markdown with links | The file opens in a spreadsheet and holds only what the person can read |
| **V0.14.127** | 🧪 2026-12-27 | EJ. The search page | ✨ | Act on several results | Label, move, verify or add to a task from the results | The change is previewed and can be undone |
| **V0.14.128** | 🧪 2026-12-27 | EJ. The search page | ✨ | Search inside one file | Find words inside an open file, a PDF included, with next and previous | Matches are counted and highlighted |
| **V0.14.129** | 🧪 2026-12-27 | EJ. The search page | ✨ | Search across workspaces, complete | Cover code symbols, tasks, projects and chats in the search across workspaces | One search answers where something is, with its workspace named |
| **V0.14.130** | 🧪 2026-12-27 | EJ. The search page | ✨ | Similar to this | Start a search from a passage or a pasted text | The nearest passages come back without their own file |
| **V0.14.131** | 🧪 2026-12-27 | EJ. The search page | 🔧 | Highlights that match | Mark the words that matched, stems and other names included | Every result shows at least one marked reason |
| **V0.14.132** | 🧪 2026-12-27 | EK. Sources kept in step | 🔧 | Repository files by priority | Index README, docs and recently changed files first | A large repository is useful within a minute |
| **V0.14.133** | 🧪 2026-12-27 | EK. Sources kept in step | 🔧 | Several branches of a repository | Follow more than one branch with each file's branch named | A search can be limited to a branch |
| **V0.14.134** | 🧪 2026-12-27 | EK. Sources kept in step | ✨ | Tags and releases | Keep release notes and tags as evidence | `v2.1` finds what changed in it |
| **V0.14.135** | 🧪 2026-12-27 | EK. Sources kept in step | ✨ | Wikis of repositories | Follow a repository's wiki as a source | A wiki page is found and cited |
| **V0.14.136** | 🧪 2026-12-27 | EK. Sources kept in step | ✨ | Pull request diffs | Index the changed lines of merged pull requests | Why a line changed can be found by its code |
| **V0.14.137** | 🧪 2026-12-27 | EK. Sources kept in step | 🔧 | Large tracker syncs resume | Continue a sync by cursor after any stop, page by page | Fifty thousand issues finish without a restart from zero |
| **V0.14.138** | 🧪 2026-12-27 | EK. Sources kept in step | 🔧 | Deleted issues and files | Mark evidence removed at its source instead of leaving it | A search no longer finds what is gone, and its card says so |
| **V0.14.139** | 🧪 2026-12-27 | EK. Sources kept in step | 🔧 | Index state per source and folder | Show indexed, waiting, failed, skipped and partly read for each source and folder, and what is found by words, meaning and digests | An administrator can answer why a file is not found, and the weakest folder is named |
| **V0.14.140** | 🧪 2026-12-27 | EK. Sources kept in step | 🔧 | Skipped files reviewable | List what was skipped and why, with *Index anyway* where allowed | A useful file over the limit is one click away |
| **V0.14.141** | 🧪 2026-12-27 | EK. Sources kept in step | ✨ | Exclusion rules by folder | Let administrators leave folders and patterns out of the index in any workspace | An excluded file stays readable and is not found |
| **V0.14.142** | 🧪 2026-12-27 | EK. Sources kept in step | ✨ | Re-index only what changed | Re-read only the formats a new indexer version changed | An upgrade that changes PDF reading leaves code alone |
| **V0.14.143** | 🧪 2026-12-27 | EL. What is not found | ✨ | Looked for, not found (was V0.11.224) | Show administrators searches without results or a citation, aggregated within the retention rules | The top unanswered searches appear without anyone's name |
| **V0.14.144** | 🧪 2026-12-27 | EL. What is not found | ✨ | Turn a gap into a task | Make a task or a request for evidence from an unanswered search | The person who writes it is told what was asked |
| **V0.14.145** | 🧪 2026-12-27 | EL. What is not found | 🔧 | Search health over time | Chart searches and the zero-result rate by week | An administrator sees whether a change helped |
| **V0.14.146** | 🧪 2026-12-27 | EL. What is not found | ✨ | Judged answers improve ranking | Feed good and wrong answer marks to the workspace's own benchmark | A corrected answer becomes a test |
| **V0.14.147** | 🧪 2026-12-27 | EM. Every format seen | 🔧 | Preview: tables | Show CSV and sheets as a grid with sorting, filter and a fixed header | A table of 50,000 rows scrolls and is not downloaded whole |
| **V0.14.148** | 🧪 2026-12-27 | EM. Every format seen | 🔧 | Preview: PDF pages | Show PDF pages in the app with the cited lines marked | A citation opens its page with the sentence highlighted |
| **V0.14.149** | 🧪 2026-12-27 | EM. Every format seen | 🔧 | Preview: code | Colour code and link line numbers | A link to a line opens it in view |
| **V0.14.150** | 🧪 2026-12-27 | EM. Every format seen | 🔧 | Preview: notebooks | Show cells with their code and text | A notebook reads as in its own program |
| **V0.14.151** | 🧪 2026-12-27 | EM. Every format seen | 🔧 | Preview: diagrams | Draw Mermaid and draw.io files without running anything from them | A hostile diagram runs no script |
| **V0.14.152** | 🧪 2026-12-27 | EM. Every format seen | 🔧 | Preview: mail | Show sender, dates, body and attachments of a message | Remote images are never fetched |
| **V0.14.153** | 🧪 2026-12-27 | EM. Every format seen | 🔧 | Preview: pictures | Zoom, turn and step through images of a folder | The keyboard moves between them |
| **V0.14.154** | 🧪 2026-12-27 | EM. Every format seen | 🔧 | Sound and video accepted and played | Accept common recordings within the size limits, find them by name and play them in the app, with their transcript when there is one | A meeting recording is kept as evidence, and a transcript line starts playing at its time |
| **V0.14.155** | 🧪 2026-12-27 | EM. Every format seen | ✨ | Recordings transcribed | Transcribe recordings with a local speech program when one is set, in the background | A sentence said in a meeting is found with its time |
| **V0.14.156** | 🧪 2026-12-27 | EM. Every format seen | 🔧 | Preview: archives | List the contents of an archive without unpacking it | A file inside can be opened if its kind is accepted |
| **V0.14.157** | 🧪 2026-12-27 | EM. Every format seen | 🔧 | Preview failures say what to do | Show the reason and the original's download when a preview cannot be made | No preview ends in an empty frame |
| **V0.14.158** | 🧪 2026-12-27 | EN. Search for scripts and agents | 🔧 | Search API with the same language | Accept the query language, sorting and grouping in the search routes | A script gets the page's results in its order |
| **V0.14.159** | 🧪 2026-12-27 | EN. Search for scripts and agents | 🔧 | Search over MCP, complete | Give outside agents filters, symbols, cards, related files and digests | An agent finds a decision by its number |
| **V0.14.160** | 🧪 2026-12-27 | EN. Search for scripts and agents | 🔧 | CAIRN plans its searches | Let CAIRN try other words or a name when a search finds little, within its steps | The multi-hop group gains in the evaluation |
| **V0.14.161** | 🧪 2026-12-27 | EN. Search for scripts and agents | 🔧 | CAIRN says what it searched | Show the queries and filters of an answer with their counts | A person repeats a search with one click |
| **V0.14.162** | 🧪 2026-12-27 | EN. Search for scripts and agents | 🔧 | Search results fit the model | Choose how many passages to send from the model's window | A small local model is never sent more than it reads |
| **V0.14.163** | 🧪 2026-12-27 | EN. Search for scripts and agents | ✨ | Answer from tables | Let CAIRN count, sum and filter a table kept as one (V0.14.18) with a checked expression instead of reading rows | A total is right and cites the range |
| **V0.14.164** | 🧪 2026-12-27 | EN. Search for scripts and agents | ✨ | Compare documents | Compare two or more files by topic with citations on each side | A contract comparison names every changed clause |
| **V0.14.165** | 🧪 2026-12-27 | EN. Search for scripts and agents | 🔧 | Evaluation of answers grows | Extend `ask-eval` with French, tables, code and long documents | The set has a hundred cases and a floor per group |
| **V0.14.166** | 🧪 2026-12-27 | EO. Closing | 📘 | Search guide rewritten | Describe the query language, filters, ranking and formats with examples that run | Each example gives its result on the benchmark workspace |
| **V0.14.167** | 🧪 2026-12-27 | EO. Closing | 🔒 | Security review of 0.14 | Review the new readers, archive unpacking, recognition programs, synonyms and alerts | No open high or medium finding |
| **V0.14.168** | 🧪 2026-12-27 | EO. Closing | 📘 | Walkthrough of 0.14 | Search the benchmark workspace as three roles and tick or narrow each row | Every row is ✅ or narrowed with its reason |
| **V0.14.169** | 🧪 2026-12-27 | EV. Screen fixes | 🔧 | Dashboard opens on its figures | Put the figures and charts first and take the organizations list off the dashboard | The dashboard opens on its totals and lists no organizations |
| **V0.14.170** | 🧪 2026-12-27 | EV. Screen fixes | 🔧 | Search all workspaces is wider | Widen the dialog, stretch the query field and centre smaller filters under it | The query takes the dialog's width with Search at its right and the filters sit centred below |
| **V0.14.171** | 🧪 2026-12-27 | EV. Screen fixes | 🔧 | Search dates are picked from a calendar | Replace the browser's date fields in the search across workspaces with a calendar in the app's style | A date is chosen, cleared and limited by the other one without the browser's own picker |
| **V0.14.172** | 🧪 2026-12-27 | EV. Screen fixes | 🔧 | Dashboard shows what the evidence and tasks are made of | Add a second row of figures from a breakdown per workspace in the dashboard answer | The three cards add up every readable workspace in the one request |
| **V0.14.173** | 🧪 2026-12-27 | EV. Screen fixes | 🔧 | Dashboard cards carry icons | Put an icon mark beside each detail card's title | Every card under the charts is told apart by its icon |
| **V0.14.174** | 🧪 2026-12-27 | EV. Screen fixes | 🔧 | Code counts every file of a repository, not the repository | Leave repository records and removed files out of the types and explain the count | No Repository row is shown and the card says how Code is counted |
| **V0.14.175** | 🧪 2026-12-27 | EV. Screen fixes | 🔧 | Dashboard shows which languages the code is in | Count code files by language and put the card beside the types | The first row holds the types and the languages, and their code totals agree |
| **V0.14.176** | 🧪 2026-12-27 | EV. Screen fixes | 🔧 | Dashboard shows how much is indexed for search | Count indexed files and put a third card on the second row | The second row holds three cards and the ring matches the files indexed |
| **V0.14.177** | 🧪 2026-12-27 | EV. Screen fixes | 🔧 | Workspace filter button sits inside the search field | Move the filter button into the search field | The button is inside the field and the clear button stays beside it |
| **V0.14.178** | 🧪 2026-12-27 | EV. Screen fixes | 🔧 | Workspace filter menu opens to the right | Open the filter menu to the right of its button | The menu opens to the right and flips when there is no room |
| **V0.14.179** | 🧪 2026-12-27 | EV. Screen fixes | 🔧 | Workspace filter menu shows organization icons | Draw each organization's icon in the filter menu | Every entry of the organization list has an icon |
| **V0.14.180** | 🧪 2026-12-27 | EV. Screen fixes | 🔧 | Workspace filters can be reset in one step | Add a reset for every workspace filter | One choice brings the list back to all workspaces in the default order |
| **V0.14.181** | 🧪 2026-12-27 | EV. Screen fixes | 🔧 | Version mismatch is a warning in About, not a toast | Replace the repeated reload toast with a warning in About | No toast appears and About names both versions |
| **V0.14.182** | 🧪 2026-12-27 | EV. Screen fixes | 🔧 | Workspace submenu switches without sliding | Stop animating layout in the workspace submenu | Switching groups shows the row at once with a short fade |
| **V0.14.183** | 🧪 2026-12-27 | EV. Screen fixes | 🔧 | No line under the workspace submenu | Remove the separator under the workspace submenu | The submenu has no line under it; the tab row keeps its own |
| **V0.14.184** | 🧪 2026-12-27 | EV. Screen fixes | 🔧 | Grey line under the submenu options only | Draw a separator no wider than the submenu's options | The line starts at the first option and ends at the last |
| **V0.14.185** | 🧪 2026-12-27 | EV. Screen fixes | 🔧 | Submenu accent lines are as thick as the tab's | Give the connector and the section's highlight the tab line's thickness | All three accent lines are 4 px |
| **V0.14.186** | 🧪 2026-12-27 | EV. Screen fixes | 🔧 | An unreachable server is named in words | Replace the browser's network error with a readable one | No page shows Failed to fetch |
| **V0.14.187** | 🧪 2026-12-27 | EV. Screen fixes | 🔧 | The page waits for the server and reloads its data | Recheck an unreachable server and reload when it returns | The dashboard fills in by itself after a restart |
| **V0.14.188** | 🧪 2026-12-27 | EV. Screen fixes | 🔧 | Narrower main sidebar | Narrow the main sidebar | The sidebar is 248 px and its names still read |
| **V0.14.189** | 🧪 2026-12-27 | EV. Screen fixes | 🔧 | Settings menu is narrower, on a grey panel | Give the settings menu a narrower grey panel | Every settings menu is 180 px on a grey background |
| **V0.14.190** | 🧪 2026-12-27 | EV. Screen fixes | 🔧 | Every setting sits on a grey panel | Draw every setting on the Customization panel | No setting sits directly on the page background |
| **V0.14.191** | 🧪 2026-12-27 | EV. Screen fixes | 🔧 | Workspace colors no longer cover the icons | Keep the icon and color pickers from overlapping | No color covers an icon at any width |
| **V0.14.192** | 🧪 2026-12-27 | EV. Screen fixes | 🔧 | Settings headers sit in a grey border | Frame the settings headers | Every settings header has the organization cards' border |
| **V0.14.193** | 🧪 2026-12-27 | EV. Screen fixes | 🔧 | Settings side menu has the grey border, not the header | Move the border from the header to the side menu | The menu is bordered and the header is not |
| **V0.14.194** | 🧪 2026-12-27 | EV. Screen fixes | 🔧 | Settings descriptions fit on one line | Shorten the page descriptions | Each description is one line |
| **V0.14.195** | 🧪 2026-12-27 | EV. Screen fixes | 🔧 | No scope switcher on the settings pages | Remove the settings scope switcher | No settings page shows the switcher |
| **V0.14.196** | 🧪 2026-12-27 | EV. Screen fixes | 🔧 | Every setting in the menu has an icon | Give each settings section an icon | Every menu entry has an icon |
| **V0.14.197** | 🧪 2026-12-27 | EV. Screen fixes | 🔧 | System and CAIRN are Overview and Settings | Move the System and CAIRN pages into a Settings menu | Both areas have two tabs and every page is one click away |
| **V0.14.198** | 🧪 2026-12-27 | EV. Screen fixes | 🔧 | People and Settings are named tabs | Give People and Settings named tabs | Both tabs show their name and behave like the rest |
| **V0.14.199** | 🧪 2026-12-27 | EV. Screen fixes | 🔧 | Settings has one name and one icon | Give every settings entry one name and icon | Each menu says Settings with a gear |
| **V0.14.200** | 🧪 2026-12-28 | EV. Screen fixes | 🔧 | Every page has a breadcrumb and one layout | Give every page the same header with a breadcrumb | Each page reads tabs, breadcrumb, title, one line, content |
| **V0.14.201** | 🧪 2026-12-28 | EV. Screen fixes | 🔧 | Tabs with submenus show a caret | Show which tabs have submenus | Group tabs with more than one section carry a caret |
| **V0.14.202** | 🧪 2026-12-28 | EV. Screen fixes | 🔧 | The tab bar keeps its line | Restore the line under the tab bar | Every tab bar has its line |
| **V0.14.203** | 🧪 2026-12-28 | EV. Screen fixes | 🔧 | The breadcrumb is in the top bar | Move the breadcrumb to the top bar | Every page shows its trail over the content |
| **V0.14.204** | 🧪 2026-12-28 | EV. Screen fixes | 🔧 | Page content has more room | Give page content more room under the header | Headers and content no longer feel crowded |
| **V0.14.205** | 🧪 2026-12-28 | EV. Screen fixes | 🔧 | Shorter addresses | Shorten and nest the addresses | Every page has a short address that survives a reload |
| **V0.14.206** | 🧪 2026-12-28 | EV. Screen fixes | 🔧 | The breadcrumb sits above the tabs | Move the breadcrumb above the tab bar | The trail is the first thing in the content panel |
| **V0.14.207** | 🧪 2026-12-28 | EV. Screen fixes | 🔧 | Breadcrumb steps have icons | Give breadcrumb steps icons and a grey background | Every step reads as its own item |
| **V0.14.208** | 🧪 2026-12-28 | EV. Screen fixes | 🔧 | Breadcrumbs are off until turned on | Make breadcrumbs optional | Off by default, one switch in the account menu |
| **V0.14.209** | 🧪 2026-12-28 | EV. Screen fixes | 🔧 | The breadcrumb is beside the search bar | Put the breadcrumb beside the search bar | The trail is in the top bar, and nothing moves when off |
| **V0.14.210** | 🧪 2026-12-28 | EV. Screen fixes | 🔧 | Breadcrumb icons line up with their text | Align breadcrumb icons with the text | Icon and text look centred together |
| **V0.14.211** | 🧪 2026-12-28 | EV. Screen fixes | 🔧 | The breadcrumb switch is a radio | Show the breadcrumb switch as a radio | It reads apart from the theme choices |
| **V0.14.212** | 🧪 2026-12-28 | EV. Screen fixes | 🔧 | Breadcrumbs slide in and out | Animate turning breadcrumbs on and off | No jump when the switch changes |
| **V0.14.213** | 🧪 2026-12-28 | EV. Screen fixes | 🔧 | Breadcrumb steps match the search bar | Give breadcrumb steps the search bar's background | Steps are clear in both themes |
| **V0.14.214** | 🧪 2026-12-28 | EV. Screen fixes | 🔧 | The breadcrumb switch is a switch | Use a switch for breadcrumbs | The switch slides and the menu stays open |
| **V0.14.215** | 🧪 2026-12-28 | EV. Screen fixes | 🔧 | Breadcrumb icons are filled | Fill the breadcrumb icons | All icons are filled |
| **V0.14.216** | 🧪 2026-12-28 | EV. Screen fixes | 🔧 | The breadcrumb is one bar beside the section | Draw the breadcrumb as one aligned bar | Same height as the header controls, same left edge as the page |
| **V0.14.217** | 🧪 2026-12-28 | EV. Screen fixes | 🔧 | Turning breadcrumbs on glides | Make the breadcrumb toggle animation smooth | No stutter, and the search bar is centred when off |
| **V0.14.218** | 🧪 2026-12-28 | EV. Screen fixes | 🔧 | The switch sits right and true | Fix the switch's shape and place it right | The thumb is centred in every switch |
| **V0.14.219** | 🧪 2026-12-28 | EV. Screen fixes | 🔧 | The breadcrumb bar fits its content | Size the breadcrumb bar to its content | No empty bar; never past the middle |
| **V0.14.220** | 🧪 2026-12-28 | EV. Screen fixes | 🔧 | Long breadcrumbs fold into a menu | Fold long breadcrumbs | The bar never overflows and every step stays reachable |
| **V0.14.221** | 🧪 2026-12-28 | EV. Screen fixes | 🔧 | A clearer icon for Breadcrumbs | Give the breadcrumb switch a fitting icon | The icon reads as a trail |
| **V0.14.222** | 🧪 2026-12-28 | EV. Screen fixes | 🔧 | A longer, slimmer switch | Refine the switch's shape and motion | Wider, slimmer and steady |
| **V0.14.223** | 🧪 2026-12-28 | EV. Screen fixes | 🔧 | Breadcrumbs are words only | Remove the breadcrumb icons | Steps are text only |
| **V0.14.224** | 🧪 2026-12-28 | EV. Screen fixes | 🔧 | The description sits under its title | Tighten the page header | Title, line and content read together |
| **V0.14.225** | 🧪 2026-12-28 | EV. Screen fixes | 🔧 | The overview starts with its figures | Start the overview with its figures | Figures first; attention is one button |
| **V0.14.226** | 🧪 2026-12-28 | EV. Screen fixes | 🔧 | One screen for a page that fails | Give page failures one screen | Failures look the same and say what to do |
| **V0.14.227** | 🧪 2026-12-28 | EV. Screen fixes | 🔧 | The page says when the connection is lost | Say when the connection is lost | Each case has its screen and the page returns |
| **V0.14.228** | 🧪 2026-12-28 | EV. Screen fixes | 🔧 | Home in the breadcrumb is an icon | Save room in the breadcrumb | Dashboard is a house icon |
| **V0.14.229** | 🧪 2026-12-29 | EW. Code quality | 🐞 | A clean clone compiles again | Commit the generated API description the server is built with | Every file the Rust code embeds is in the repository |
| **V0.14.230** | 🧪 2026-12-29 | EW. Code quality | 📘 | Code quality has a referential and a first review | Write the rules every change and review follows, and review the whole repository against them | The referential is linked for assistants and people, and the review states a score with its evidence |
| **V0.14.231** | 🧪 2026-12-29 | EW. Code quality | 🔒 | Desktop app no longer ships a D-Bus library with a known flaw | Move zbus to its corrected releases | The advisory check of the whole workspace passes |
| **V0.14.232** | 🧪 2026-12-29 | EW. Code quality | 🔧 | CI uses one exact Rust, and no check hides another | Pin the Rust version everywhere and let each check of a job report | A new Rust release changes nothing until the pin is raised, and the web tests run whatever failed before them |
| **V0.14.233** | 🧪 2026-12-30 | EW. Code quality | 🔒 | A backup restores into PostgreSQL 15 and 16 again | Restore a dump whatever version of the tools made it | A backup made with the tools of PostgreSQL 17, which the image has, restores into 15 and later |
| **V0.14.234** | 🧪 2026-12-30 | EW. Code quality | 🔒 | Sealing a backup again can no longer lose it | Keep the old backup whole until the new one is in its place | However the swap ends, one whole backup is in the folder or is put back by the next backup |
| **V0.14.235** | 🧪 2026-12-30 | EW. Code quality | 🔒 | Deeply nested code no longer stops the server | Read any depth of nesting, and cut very long lines, when indexing | A file nested thousands of levels deep, or one very long line, is indexed like any other |
| **V0.14.236** | 🧪 2026-12-30 | EW. Code quality | 🔒 | Organization settings never show another organization | Tie the administration panel to the organization it is for | Switching organization while a list loads shows the right members, next to buttons that act on them |
| **V0.14.237** | 🧪 2026-12-30 | EW. Code quality | 🐞 | Memory cards still say when their source is gone | Keep what a card cites when the file is deleted | A card whose file was deleted asks for review, its history opens, and restoring the file restores the citation |
| **V0.14.238** | 🧪 2026-12-30 | EW. Code quality | 🐞 | An organization's own templates are offered | List the templates an organization saved | A saved template appears in the list and can be adopted by the workspaces of the organization |
| **V0.14.239** | 🧪 2026-12-30 | EW. Code quality | 🐞 | A program can be added to a workspace | Let a workspace add the account of a program | An administrator adds the address of a program as a member and its token works there |
| **V0.14.240** | 🧪 2026-12-30 | EW. Code quality | 🐞 | A task needs only a title | Give a new task a status and a priority when none is sent | The example of the API guide with a title alone makes an open task of medium priority |
| **V0.14.241** | 🧪 2026-12-30 | EW. Code quality | 🐞 | Evidence type filters find every file of their type | Make the filters of the Evidence tab agree with the names shown | Choosing Markdown shows decisions and runbooks written in Markdown, and Code shows API descriptions |
| **V0.14.242** | 🧪 2026-12-30 | EW. Code quality | 🐞 | Small faults the web tests had found | Repair what failing web tests showed once they ran | A chat opens in its own workspace, CSV export works in the desktop app, and an error is said once |
| **V0.14.243** | 🧪 2026-12-30 | EW. Code quality | 🐞 | Small faults the server tests had found | Repair what failing server tests showed once they ran | A missing file is a 404, imported pages keep their spaces, and picking Find files understands a sentence |
| **V0.14.244** | 🧪 2026-12-30 | EW. Code quality | 🔧 | The workspace page is in four parts | Split the most complex component of the web client | Each part has one job, and the page looks and works as before |
| **V0.14.245** | 🧪 2026-12-30 | EW. Code quality | 🔧 | A CAIRN message is handled in steps | Split the function that runs a CAIRN message | Permission, model, quota, memory and tools are each decided in a function of their own |
| **V0.14.246** | 🧪 2026-12-30 | EW. Code quality | 🔧 | Each console command has its own function | Split the function that runs a console command | A command can be read and changed without the other sixty |
| **V0.14.247** | 🧪 2026-12-30 | EW. Code quality | 🔧 | Every test passes | Repair the tests that never kept up with the product | The Rust and web suites are green from start to end |
| **V0.14.248** | 🧪 2026-12-30 | EW. Code quality | 🔧 | Linters hold the code to the referential | Install ESLint and the stricter Clippy rules, with a backlog that can only shrink | A change that adds a violation fails CI, and old ones are counted by file |
| **V0.14.249** | 🧪 2026-12-30 | EW. Code quality | 📘 | A second look before every push | Say who reads a change, how, and what stops it | The referential gives the steps and the pull request template asks for them |
| **V0.14.250** | 🧪 2026-12-30 | EW. Code quality | 📘 | The code quality review after the repairs | Record what became of each finding and score again | Each finding has a state and the commit that repaired it, and the score has its reasons |
| **V0.14.251** | 🧪 2026-12-30 | EW. Code quality | 🐞 | The server starts on PostgreSQL again | Read whether a PostgreSQL database holds RepoMemo in a type the server reads | A server with a PostgreSQL address starts on a new, a current and an older database |
| **V0.14.252** | 🧪 2026-12-30 | EW. Code quality | 🔧 | The server image builds its dependencies once | Install the Rust the code asks for before the dependencies are built | A change of code compiles the crates of the workspace and nothing else |
| **V0.14.253** | 🧪 2026-12-30 | EW. Code quality | 🔧 | CI no longer fails on its own mistakes | Repair the checks that failed whatever the product did | The start of the containers, the upgrade, the copy of the volumes, Clippy and the Windows tests can pass |
| **V0.14.254** | 🧪 2026-12-30 | EW. Code quality | 🔒 | A backup sealed again is on the disk before the old one goes | Write the new files to the disk itself before the old backup is deleted | A power cut right after sealing leaves a whole backup, and a deleted backup stays deleted |
| **V0.14.255** | 🧪 2026-12-30 | EW. Code quality | 🔒 | A restore into PostgreSQL that fails leaves nothing | Test a dump that is cut short and one the database refuses | Both leave the database as it was, with the reason, and the same dump restores afterwards |
| **V0.14.256** | 🧪 2026-12-30 | EW. Code quality | 🐞 | A memory card still names a file that is gone | Keep the title of a deleted file in the card, and offer only what settles the review | The card shows the name of the missing file, also after a save, and does not offer to confirm it |
| **V0.14.257** | 🧪 2026-12-30 | EW. Code quality | 🔧 | What the linters are owed can no longer grow | Compare both backlogs with the commit before | Raising a count by hand is refused, and a warning blocks like an error |
| **V0.14.258** | 🧪 2026-12-30 | EW. Code quality | 🐞 | SQL, YAML and other files are read again too | Name every format whose passages V0.14.235 changed | Every file whose long lines are now cut is indexed again once |
| **V0.14.259** | 🧪 2026-12-30 | EW. Code quality | 🐞 | A program is added however its address is typed | Recognize the account of a program by its stored address | Capitals or a space around the address of a program make no difference |
| **V0.14.260** | 🧪 2026-12-30 | EW. Code quality | 🔒 | Caddy 2.11.9 in the web and edge images | Take the newest release of the web server | The image scan lists 8 findings where it listed 13 |
| **V0.14.261** | 🧪 2026-12-30 | EW. Code quality | 🐞 | A new version is read even while the old one is | Remember a request that comes while its file is being read | A file that changes while it is read is read again when that ends |
| **V0.14.262** | 🧪 2026-12-30 | EW. Code quality | 🔧 | Repository tests pass on any Windows | Give the tests that link a repository the full name of the temporary folder | The Windows tests of CI can pass |
| **V0.14.263** | 🧪 2026-12-30 | EW. Code quality | 🔒 | Repaired D-Bus libraries in the desktop app | Take the versions of zbus and zvariant that repair two new advisories | The advisories check of the whole workspace passes |
| **V0.14.264** | 🧪 2026-12-30 | EW. Code quality | 📘 | The code quality review after a second look | Record what an independent reading found, correct the review and plan what is open | Each finding has a state, wrong claims are corrected, and every open High has a row |
| **V0.14.265** | 🔜 | EW. Code quality | 🔒 | An answer for each finding of the image scan | Build Caddy with the repaired Go libraries, take a release that has them, or accept the eight findings with a reason and a date (the owner decides) | The image scan of CI passes |
| **V0.14.266** | 🔜 | EW. Code quality | 📘 | A green run, then a protected `main` | Push, repair what CI still finds, then require its jobs on `main` (the owner decides) | One run of CI is green and a red one cannot be merged |
| **V0.14.267** | 🔜 | EW. Code quality | 🔧 | The server starts, and the worker runs, in steps | Split `build_state` and `run_pass` | Neither is over the limits of CPLX-1 and CPLX-2 |
| **V0.14.268** | 🔜 | EW. Code quality | 🔧 | Repository sync and workspace import in steps | Split `sync_repo` and `merge_workspace_data` | Neither is over the limits of CPLX-1 and CPLX-2 |
| **V0.14.269** | 🔜 | EW. Code quality | 🔧 | The desktop shell is checked too | Run Clippy and the tests of `repomemo-desktop` in CI, on Windows | A fault in the shell fails CI |
| **V0.14.270** | 🔜 | EW. Code quality | 🐞 | Rare ends of backup, trash and templates | Put back a set-aside backup when the server starts; do not add a citation again that was removed while its file was in the trash; check who owns an organization template before it is read; do not find a card by the title of a deleted file | Each has a test |
| **V0.14.271** | 🔜 | EW. Code quality | 📘 | A person reads the sensitive places | Read the places listed in section 11 of the code quality review | Each is read, and what was found is repaired or has a row |

## Decisions to agree before V0.14.1

Taken as proposed on 2026-12-25, so that the line could start. The maintainer can still change one.

| # | Decision | Options | Proposed |
|---|---|---|---|
| D1 | Text recognition of scans | (a) Tesseract as an optional program, like LibreOffice; (b) a vision model; (c) both | (c): Tesseract first, no AI needed; the model only where one is set |
| D2 | Index refresh | (a) one version bump per row; (b) bumps gathered at the end of a track | (b), so a server re-indexes a few times and not eighty |
| D3 | Languages of word endings | (a) English and French; (b) all the stemmer offers | (b), with English and French measured by the benchmark |
| D4 | Order of the line | (a) as first numbered; (b) how CAIRN reads and what the index says come after the benchmark, and common documents are read better before new formats | **(b), taken on 2026-12-25**: better indexing does not help while CAIRN loses text when it reads |

## Merged and dropped on 2026-12-25

Read against the code and each other before the line opened. The number is the one the row had until then.

| Was | Row | Now | Why |
|---|---|---|---|
| 8 | Speed beside relevance | In V0.14.3 | One run gives both |
| 13 | Read: OpenDocument slides | In V0.14.43 | The same file format inside |
| 21 | Read: AsciiDoc | In V0.14.51 | The same work four times, for formats few people keep |
| 22 | Read: Org mode | In V0.14.51 | The same work four times, for formats few people keep |
| 23 | Read: LaTeX | In V0.14.51 | The same work four times, for formats few people keep |
| 26 | Read: contacts | In V0.14.53 | Two small text formats read alike |
| 32 | Read: Visio drawings | Dropped | Few people keep them, and an exported PDF is read today |
| 33 | Read: Apple iWork | Dropped | Few people keep them, and an exported PDF is read today |
| 36 | Recognition languages | In V0.14.22 | Recognition needs its languages from the first page |
| 56 | Symbols: C++ | In V0.14.59 | The same work with another grammar |
| 58 | Symbols: Kotlin | In V0.14.60 | The same work with another grammar |
| 59 | Symbols: Swift | In V0.14.60 | The same work with another grammar |
| 60 | Symbols: Scala | In V0.14.60 | The same work with another grammar |
| 62 | Symbols: PowerShell | In V0.14.61 | The same work with another grammar |
| 64 | Symbols: CSS | In V0.14.62 | The same work with another grammar |
| 65 | Symbols: HCL and Terraform | In V0.14.62 | The same work with another grammar |
| 67 | Symbols: Lua | In V0.14.63 | The same work with another grammar |
| 68 | Symbols: Elixir | In V0.14.63 | The same work with another grammar |
| 76 | Generated and vendored code recognised | In V0.14.70 | One labelling by path and content |
| 83 | Compound words | Dropped | No workspace needs it yet; the benchmark has no German or Dutch group |
| 85 | Arabic and Hebrew folding | In V0.14.77 | Both change how words are cut, once |
| 89 | Passages overlap at a cut | Dropped | A search gives CAIRN the text around its best passages since V0.11.277, and a repeated sentence would be read twice |
| 92 | Repeated passages folded | In V0.14.96 | Folded in the results only: one stored passage for several files would mix their folders and permissions |
| 93 | Only changed passages embedded | Dropped | Already holds: a passage whose text did not change keeps its vector |
| 98 | Whole words only | In V0.14.84 | Quotes do both |
| 100 | Filter by typing lang: | In V0.14.87 | One mechanism |
| 101 | Filter by typing in: | In V0.14.87 | One mechanism |
| 102 | Filter by typing from: | In V0.14.87 | One mechanism |
| 104 | Filter by typing label: | In V0.14.88 | One mechanism |
| 105 | Filter by typing is: | In V0.14.88 | One mechanism |
| 106 | Filter by typing before: | In V0.14.88 | One mechanism |
| 107 | Filter by typing after: | In V0.14.88 | One mechanism |
| 108 | Filter by typing name: | In V0.14.88 | One mechanism |
| 109 | Filter by typing has: | In V0.14.88 | One mechanism |
| 113 | A workspace's own synonyms | In V0.14.91 | One list of words that mean the same |
| 115 | Query explained | In V0.14.100 | Two halves of one explanation |
| 117 | Titles and headings weigh more | In V0.14.93 | Titles, paths and headings weigh more since V0.11.284; what is left is the size of the weights |
| 119 | Rare words weigh more in names | In V0.14.19 | The same formula does it |
| 122 | Diverse first page | In V0.14.95 | Both decide who fills the first page |
| 126 | Results people open | Dropped | Judged answers (V0.14.146) are a clearer signal, and nobody's opened files need to be kept |
| 128 | Vectors loaded without a stall | In V0.14.101 | A mapped file leaves little to wait for |
| 142 | Questions a passage answers | In V0.14.110 | A digest already holds the questions its file answers |
| 160 | Search by picture | Dropped | No provider offered here gives vectors of pictures; their descriptions are searched |
| 177 | Coverage by folder and kind | In V0.14.139 | One page answers both |
| 186 | Sound and video accepted | In V0.14.154 | A recording is accepted to be played |
| 192 | Passages with their surroundings | In V0.14.12 | The same reading |

## Verification and handoff

The checks of [CONTRIBUTING.md](../CONTRIBUTING.md) run on every row; a row that adds logic adds its test. A check that was not run is written as not run in the changelog. The line closes when its last track is done and the maintainer has ticked or narrowed each row; the [0.15 line](RELEASES_0.15.md) follows. A new stored field, kind or entity includes its migration in both dialects and its place in workspace archives in the same row. The order is a plan, not a calendar.
