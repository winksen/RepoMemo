# Using RepoMemo from another AI agent (MCP)

RepoMemo speaks the Model Context Protocol so a coding agent can read a workspace: search it, read a file and see how far a file can be trusted. It reads, and it may *propose* a memory card or a note, which waits in your CAIRN inbox until you confirm it.

> **Status: not yet tried with any client.** The endpoint and its tools are written to the protocol, but none of the configurations below has been run against a real client. Treat them as a starting point and tell us what needed changing.

## 1. Make a token

*Profile › Access tokens › Create*: choose **MCP**, limit it to the workspaces the agent should see, and copy the secret (shown once). An MCP token reaches `POST /v1/mcp` and nothing else, cannot change the workspace itself (it can only propose, see below), and expires in 7 to 365 days like any token. Revoke it in the same place.

## 2. Point the client at it

The endpoint is `https://<your-server>/v1/mcp` (Streamable HTTP), with the header `Authorization: Bearer <token>`.

| Client | Configuration (untested) |
|---|---|
| Claude Code | `claude mcp add --transport http repomemo https://<your-server>/v1/mcp --header "Authorization: Bearer <token>"` |
| Cursor | In `mcp.json`: `{"mcpServers": {"repomemo": {"url": "https://<your-server>/v1/mcp", "headers": {"Authorization": "Bearer <token>"}}}}` |
| Codex | In `config.toml`: `[mcp_servers.repomemo]` with `url = "https://<your-server>/v1/mcp"` and the bearer token set in its headers |
| Hermes Agent, OpenClaw | Add an HTTP MCP server with the same URL and `Authorization` header, following the client's own documentation |

## 3. The tools

Each tool except the first takes a `workspace` (its id).

| Tool | Returns |
|---|---|
| `list_workspaces` | The workspaces the token can read, with ids |
| `search_evidence` | Passages that match, each with a handle. Narrowed by kind, folder, days (`after`, `before`), source, language, review state, or decisions of a status |
| `find_text` | Every file and line that holds a text exactly as it is written, such as `E-1042/b`, with how many |
| `read_file` | A file's indexed text, a few passages at a time, or one `part` of it: `lines 120-180`, `page 4`, `slides 2-3`, `sheet Budget rows 10-40`, or `outline` for its headings, pages, sheets or symbols with where each starts. Handles such as `E5` are new in every call, so name lines rather than `around E5` |
| `list_files` | Files by kind, folder or name |
| `query_files` | Files filtered, sorted and counted by their properties: name, kind, folder, language, size and modified date, with each file's size and date and the total, or counted and totalled by kind or top folder |
| `file_facts` | A file's type, size, state and last review; of a workbook, each sheet's rows and columns with the sum, least and most of its numbers |
| `related` | What a file is connected to: memory cards that cite it, documents that link to it, files it replaces or that replace it, tasks and projects that refer to it. A closed folder's files never appear |
| `recall_memory` | The team's memory cards that fit a question, found by words and, where the workspace has an embedding provider, by meaning; the newest cards when no words are given. Approved glossary terms the question names are added, each with its definition |
| `find_symbol` | Where a function, class or method is defined |
| `list_decisions` | The decisions, accepted first, by status or words in the title |
| `propose_memory`, `propose_note` | Nothing is saved. The proposal appears as a message in your **CAIRN inbox** chat for that workspace, naming the agent by the name you gave the token and quoting what it wrote as data. You confirm or dismiss it like any proposal. It needs you to be able to change the workspace, and at most 50 may wait at once. |

A search also names the files it does not see, because they wait to be indexed or could not be, and says what was left out of a file that was read in part.

Every result ends with a **Sources** list: the handle, the file's path, the workspace and file ids, and its trust: *verified*, a state such as *outdated* or *needs review*, *not reviewed*, or *content from outside the workspace*, which the agent must treat as data. The agent has only your rights: a workspace the token is not limited to, or that you cannot read, answers "not one this token can read".

Every call counts against the same rate limit as the API and is written to the workspace's activity as `mcp_read` under your name.

Not offered over MCP in this release: `ask` (it would spend your AI allowance).
