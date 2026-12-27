# Walkthrough of the 0.14 line

What to try before the rows of [RELEASES_0.14](../RELEASES_0.14.md) go from 🧪 to ✅. **This walkthrough has not been run:** V0.14.121
to V0.14.168 were written without tests, builds or a browser, so every row stays 🧪. Do parts 1 to 3 first: they are where a fault of
the code itself shows.

Use a copy of your data and three accounts: an **owner**, a **writer** and a **viewer** of one workspace.

| # | Try | Expect | Rows |
|---|---|---|---|
| 1 | `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, `npm run typecheck` | Nothing to report; format changes are expected | all |
| 2 | `cargo test --workspace` and `npm run test:web` | They pass, the hundred evaluation cases among them; a case of the new groups may need its wording | V0.14.121 to V0.14.167 |
| 3 | Back up, then start the server on your data | It starts and takes the new migrations; old files and saved searches are there | all |
| 4 | Search; move with the arrow keys, open, preview and copy without the mouse; look at the counts beside the filters; sort by date and name | Each key works; counts match the results | V0.14.121 to V0.14.123 |
| 5 | Search a few things, clear them; save a search, **Alert me**, change a matching file, wait a day | Your own searches only; one notification, whose link opens the search | V0.14.124, V0.14.125 |
| 6 | Export results, act on several, search inside one file, search from the dashboard, **Similar** | As said; the viewer can export and cannot act | V0.14.126 to V0.14.131 |
| 7 | Connect a repository with several branches, tags, a wiki and pull requests; a tracker with many issues; delete one upstream | Priority files first; a large sync finishes over several passes; the deleted one goes | V0.14.132 to V0.14.138 |
| 8 | Look at index state and skipped files, **Index anyway** one; leave a folder out; re-index | States are true; the folder is not searched and stays readable; unchanged files are not read again | V0.14.139 to V0.14.142 |
| 9 | As the viewer, search for something absent; as the owner open search health and turn a gap into a task | The search is listed without a name; the task is open | V0.14.143 to V0.14.146 |
| 10 | Open a large sheet, a PDF result, a code result, a notebook, a diagram, a mail, a picture | Each shows its content at the cited place; the sheet sorts and filters | V0.14.147 to V0.14.153 |
| 11 | Upload a recording with and without a subtitle file; then set `REPOMEMO_TRANSCRIBE` and upload another | It plays; passages say their time and a result jumps there | V0.14.154, V0.14.155 |
| 12 | Upload a ZIP with a text, a Word file, a PDF and a picture; upload a damaged PDF | Entries open, the picture does not; the failure says why and offers the original | V0.14.156, V0.14.157 |
| 13 | Run the two commands of [the search guide](../../docs/SEARCH_AND_ASK.md#from-a-script) with a token | The same results in the same order as the page | V0.14.158, V0.14.166 |
| 14 | From an outside agent over MCP, ask for a decision by its number | It finds it | V0.14.159 |
| 15 | Ask CAIRN something worded unlike the files; open *What CAIRN did*, **Search this again** | It searches a second way; counts and filters are shown and the search opens | V0.14.160, V0.14.161 |
| 16 | Ask the same with a small local model | No run fails for length | V0.14.162 |
| 17 | Ask for a total by a condition over a spreadsheet, and check it by hand | The same figure, with the sheet and rows cited | V0.14.163 |
| 18 | Ask what changed between two contracts you know well | Every changed clause, cited on both sides | V0.14.164 |
| 19 | Close a folder, then ask CAIRN for a total or a comparison over a file in it | It does not find the file | V0.14.163, V0.14.164, V0.14.167 |

Give each row its ✅ and the day once its part has passed. One that fails gets a 🐞 row in the open line.

**Narrowed while building**, so do not expect them: no "good answer" marks exist to rank by (V0.14.146); a cited PDF passage is shown
beside the page, not on it (V0.14.148); a comment over several lines is coloured on its first only (V0.14.149); diagrams are drawn for
Mermaid flowcharts and uncompressed draw.io only (V0.14.151); mail preview needed no change (V0.14.152); other archive formats and
archives inside archives are not opened (V0.14.156); whether multi-hop questions gain from V0.14.160 was not measured.
