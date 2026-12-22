# Launch post drafts

Draft text for announcing RepoMemo. Fill the `[...]` placeholders before posting. Not a product document: delete when used.

## r/SideProject

**Title:** I built RepoMemo, a self-hosted memory for a team's technical knowledge (cited answers, works without AI). Looking for feedback

**Body:**

Hi all, I've been building RepoMemo for a while and it's at the stage where I need people other than me to try it.

**The problem:** a team's engineering knowledge is scattered across code, Markdown, Word/Excel/PDF files, emails, screenshots, runbooks and people's heads. Nobody can find the thing that was decided six months ago, or why.

**What it does:**
- You put your **evidence** in one place: notes, uploaded files and folders, Office documents, PDFs, emails, images and git repositories.
- It indexes everything, so you can **search** by keyword and by meaning.
- If you connect an AI provider (Ollama locally, or OpenRouter), you can **ask questions** and get answers with a **citation to the file and lines** they came from.
- **Memory cards** keep conclusions linked to the evidence behind them, so you can see when the evidence changes.
- Workspaces, roles, comments, tasks and a review queue for teams.

**Principles I'm trying to hold to:**
- **Evidence first.** Storing, browsing and search work with no AI at all. AI answers only from your indexed evidence.
- **Private by default.** Self-hosted; nothing goes to an AI provider until an admin turns one on. No telemetry.

**Stack:** Rust (Axum) server, SQLite plus a file store, a React web client, and a Tauri desktop app. There is a one-person Windows edition (no account, everything stays on your computer) and a Docker server for teams.

**Honest status:** this is an early version (0.11, not 1.0). It is not code-signed, so Windows SmartScreen will warn you. Expect rough edges, and please don't put your only copy of anything in it yet.

**What I'd love feedback on:**
1. Is the problem real for you, or do you solve it another way (Notion, wikis, plain grep)?
2. Does the first five minutes make sense? Where did you get stuck?
3. What would you need before trusting it with a team's knowledge?

Repo and install guide: [link]
Screenshots and a short demo are below / in the comments.

Happy to answer anything, including the harsh stuff.

## Other places, and what to change

| Where | Angle | Notes |
|---|---|---|
| r/selfhosted | Self-hosted server, Docker quick start, no telemetry | Lead with the compose setup. Needs a working image or release first. Read its rules on AI-built projects. |
| r/rust (Showcase) | Axum + SQLite + Tauri architecture | Drop the product pitch, talk about design choices. |
| r/LocalLLaMA | Cited answers over your own files with Ollama or llama.cpp | Only if local models work well in your hands. |
| Show HN | Same as SideProject, shorter | Wait until a release can be downloaded. |

## Media to capture (one theme, light or dark, not both)

1. **Hero GIF, 20 to 30 s:** add a file or folder, search for something, ask a question, click the citation to the exact lines. This is the whole pitch.
2. Screenshot: **Ask answer with citations**.
3. Screenshot: **search results** with filters.
4. Screenshot: **memory card** linked to its evidence.
5. Screenshot: **workspace overview** or Health page.
6. Optional: CAIRN chat, and the setup flow (`docker compose up` to first login).

Use a demo workspace with neutral sample content, not real company data. Record at 1280x720, keep GIFs under 10 MB (Reddit) and put the best one first.
