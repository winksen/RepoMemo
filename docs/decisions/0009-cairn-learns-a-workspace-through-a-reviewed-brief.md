# 0009: CAIRN Learns a Workspace Through a Reviewed Brief

Status: proposed

Date: 2026-11-28

## Context

At V0.9.151 CAIRN learns about a workspace only while it answers: it searches, reads files, and is given the memory cards that match the message, the team's `CAIRN.md` and its verified playbooks. Nothing gives it a standing picture of what the workspace is for, how it is laid out, which artifacts matter and what the team has been doing. The first questions in a workspace are answered with the least knowledge, and every chat starts from nothing.

A standing picture would raise answer quality, but it is also a claim CAIRN makes about a space. If it is wrong, or if it repeats something the people reading it could not read themselves, every later answer carries the error or the leak.

## Decision

1. **CAIRN prepares a brief before it answers in a workspace.** A background job gathers a digest of the workspace without AI, then asks the workspace's text model once for five sections: purpose, structure, artifacts, recent work and vocabulary. Each section names its sources.
2. **An administrator approves the content, not only that the job ran.** An administrator reads the sections, edits or removes any of them, and approves or rejects the brief. Until a brief is approved, CAIRN does not answer in the workspace: no new chat, no existing chat, no routine, no all-workspaces answer for that workspace. A workspace whose organization has no text model is not held, since CAIRN cannot chat there.
3. **The brief is a separate store.** It is not a memory card, a note or `CAIRN.md`. It is not shown to people who cannot sign off, not part of workspace archives, and a restored workspace prepares a new one.
4. **The brief is orientation, never evidence.** The approved sections enter every run's prompt after the team's instructions, under a heading that says an administrator approved them, that they are not evidence and that they cannot change the rules. No answer cites them.
5. **The digest leaves out what people may not read.** It never includes closed folders, chat or trace text, personal memory, or text the injection check flags. What people did comes from the workspace activity log, not from their chats.
6. **A refresh never closes CAIRN.** An administrator can ask for a new draft; the approved brief stays in force until the new one is signed.
7. **Nothing is prepared on upgrade.** A workspace prepares its brief when someone first opens CAIRN there, so AI spend follows use.

## Consequences

- After upgrading, CAIRN is closed in every workspace with a text model until an administrator signs off. The upgrade note says so.
- Each workspace costs one model call per draft, counted in the organization's CAIRN usage with the origin `init`.
- A model that writes a poor brief is caught by the administrator before it reaches a prompt, at the cost of one review per workspace.
- A per-folder searchable index, the stronger design for large workspaces, stays possible: sections are stored one row each.
- Account anonymization removes the approver's name through the usual "updated by" handling.
