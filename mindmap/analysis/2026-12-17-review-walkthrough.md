# Walkthrough of the review block (V0.11.418 to V0.11.466)

> **Date:** 2026-12-17 · **Code:** V0.11.466 · **Row:** V0.11.467 in [RELEASES_0.11](../RELEASES_0.11.md) · **Review:** [Polish review of 2026-12-16](../RELEASES_0.11.md) · **For:** the maintainer, by hand

Nothing here was run by the author of the rows: every row from V0.11.418 is 🧪 (built, checked by reading, `typecheck` or the
check scripts it names, never seen working in a live app). Work through the five tries, then the table. A row you have seen work
becomes ✅ in [RELEASES_0.11](../RELEASES_0.11.md); one that does not works becomes a new row. Rows already narrowed say why.

## 1. Five things to try

**Due dates in two time zones** (V0.11.418 to 424, 448)
1. In Profile, choose *Europe/Paris*. Make a task with the due date 10 December in the new-task form.
2. Read it in the task list, on its page, in Profile's tasks and in My work: each says 10 Dec.
3. Choose *America/Los_Angeles* and read the same four places: still 10 Dec, not the 9th.
4. Move the due date to today: the dashboard and overview do not count the task as overdue until tomorrow.
5. Change the due date to `tomorrow` through the API (`PUT /v1/tasks/{id}`): `400`.

**A non-Latin title** (V0.11.425 to 427)
1. Rename a workspace and a file with a 120-character title in Chinese: both save; one more character is refused.
2. Make a task with a 180-character Arabic title and a comment of 5,000 characters in Chinese: both save.
3. Paste a title with a line break (or a right-to-left override) into a task, a project, a milestone and a memory card: each
   answers that control characters are not allowed.

**A conflict from the list** (V0.11.428 to 430)
1. Open the task list in two tabs. In tab A rename a task; in tab B change its priority from the list.
2. Tab B shows the conflict toast and the rename is still there. *Apply again* keeps a named state if you had chosen one.
3. With a personal access token, `PUT /v1/tasks/{id}` without `expected_version` still works; from the browser it is `428`.

**A 930 px window** (V0.11.456, 457, 461, 462)
1. Narrow the browser or the desktop window to 930 px: the account controls at the top right show and nothing scrolls sideways.
2. At 899 px the narrow layout takes over. At 1280 and 1920 px nothing looks different from before.
3. Look at the rail, the account controls, the chat input, the icon picker, the rich-text toolbar, the overview legends and
   the relation map's selection list: the spacing and heights moved by a pixel or two at most, and focus rings still show.

**The API checks in CI, and *Download my data*** (V0.11.436 to 447, 463, 464)
1. Open the last run of the workflow that has the compose job: the sweep, both matrices, the token-scope script, the two-step,
   backup, mail, repository, connector, CAIRN and personal checks are green, and the Windows job refuses the planted folders.
2. Profile › *Your data* › *Download my data* saves `repomemo-my-data.json` and the toast gives its size. Read it: your own
   account, devices, token names, tasks, comments, chats and memory; no password hash, no token secret, no colleague's task
   description. With an API token, `GET /v1/me/export` is refused.

## 2. Every row

| Row | What | Done when | Narrowed | Seen |
|---|---|---|---|---|
| V0.11.418 | Task due dates are checked | `tomorrow` or `2026-13-45` answers 400; `2026-12-10` and an RFC 3339 time are stored as the CSV import stores them |  | ☐ |
| V0.11.419 | A chosen due date is saved as a day | A due date picked in the form is stored as `2026-12-10` and its reminder says "due today", not "due on 2026-12-10 23:59 UTC" |  | ☐ |
| V0.11.420 | Due dates show the day chosen | In UTC+1 and UTC−8 a task due on 10 December shows "10 Dec" in the list, on its page, in the profile and in My work, tasks saved before V0.11.419 included |  | ☐ |
| V0.11.421 | Overdue starts after the due day everywhere | A task due today is not overdue on the dashboard, the overview or in CAIRN's figures, as the user guide already says; a storage test covers a date and a time |  | ☐ |
| V0.11.422 | My work reads a page of tasks | A person assigned 5,000 open tasks gets one page and the right totals |  | ☐ |
| V0.11.423 | A person's time zone | Profile shows the zone and a change survives a reload |  | ☐ |
| V0.11.424 | Days in the person's time zone | A person in UTC−8 is told a task is due on the morning of its day, not the afternoon before |  | ☐ |
| V0.11.425 | Names and titles counted in characters | A 120-character workspace name or file title in Chinese saves and the 121st character is refused |  | ☐ |
| V0.11.426 | Task and comment limits counted in characters | A 180-character Arabic task title and a 5,000-character comment in Chinese save; one more is refused |  | ☐ |
| V0.11.427 | Every title refuses control characters | A line break or BEL in any of them answers 400 and V0.11.410's *done when* holds for tasks |  | ☐ |
| V0.11.428 | Quick task edits send their version | Changing a task's priority from the list after someone renamed it shows the conflict toast and keeps their title |  | ☐ |
| V0.11.429 | Apply again keeps a named state | After a conflict, Apply again keeps the named state the person chose |  | ☐ |
| V0.11.430 | Browser saves need a version | A session save without a version answers 428; a script with a token works as before |  | ☐ |
| V0.11.431 | Webhook deliveries are capped | A negative or huge limit answers at most 200 deliveries | Narrowed: the clamp has been there since V0.8.4; a test pins it | ☐ |
| V0.11.432 | A failed PDF open closes its tab | A failed open shows the error toast and leaves no empty tab |  | ☐ |
| V0.11.433 | A failed import's clean-up is logged | System › Logs names a workspace a failed import could not remove |  | ☐ |
| V0.11.434 | Unused playbooks found by exact name | A playbook nobody read for 90 days is reported even when a longer name holding it was read |  | ☐ |
| V0.11.435 | Numbers in the person's locale | No page formats a number of its own and the test locale applies everywhere |  | ☐ |
| V0.11.436 | Tests for the API-check fixes | `cargo test` covers V0.11.407 to V0.11.411 |  | ☐ |
| V0.11.437 | API checks run anywhere | The checks run against any fresh server and fail the shell when one fails |  | ☐ |
| V0.11.438 | API sweep and matrix in CI | CI fails on any 5xx or a permission mismatch |  | ☐ |
| V0.11.439 | Permission matrix for project work | Every new cell matches the rules or is named in the report |  | ☐ |
| V0.11.440 | Two-step sign-in checks | Each answers as the guide says and a reused code is refused |  | ☐ |
| V0.11.441 | Backup and restore checks | A restored server has the same workspaces, files and tasks | Narrowed: the API restores into a new folder only; the restored contents are compared by `backup:drill` | ☐ |
| V0.11.442 | Mail checks | Each mail arrives once and its link works |  | ☐ |
| V0.11.443 | Repository and webhook checks | Only the signed, fresh call is accepted and the others answer 401 alike. | Narrowed: a replay answers 202 and is not acted on, as the guide says | ☐ |
| V0.11.444 | Connector checks | A connector imports, syncs and refuses a bad signature without a real tracker. | Narrowed: against a server on the same machine; not in CI's container stack | ☐ |
| V0.11.445 | CAIRN checks with the scripted model | Each step answers as the guide says, and a spent budget stops the run |  | ☐ |
| V0.11.446 | Personal edition checks | Each rule is shown by a check, not only by reading |  | ☐ |
| V0.11.447 | Installer checks on Windows | Both are refused in CI |  | ☐ |
| V0.11.448 | A journey in two time zones | The day shown is the day chosen in both zones and the rename survives |  | ☐ |
| V0.11.449 | The route lister follows helpers | Only a route whose way to the data has no authorization call is marked |  | ☐ |
| V0.11.450 | No route without a visible check | The list is empty or each entry has a reason, and CI enforces it |  | ☐ |
| V0.11.451 | The old webhook signature goes | A body-only signature is refused whatever the environment, and neither guide names the setting |  | ☐ |
| V0.11.452 | Unused CAIRN set-up code removed | `cargo check` and clippy pass with no dead code | Narrowed: the two files stay, as the approved brief of CAIRN's prompt and `write_brief` still use them | ☐ |
| V0.11.453 | Bill of materials in a read-only job | The writing job compiles no tool |  | ☐ |
| V0.11.454 | Build leftovers ignored | `git status` is clean after `npm run typecheck` |  | ☐ |
| V0.11.455 | Postman collection kept current | The collection holds every route of the API reference |  | ☐ |
| V0.11.456 | Nothing cut between 900 and 960 px | At 930 px the account controls show and nothing scrolls sideways |  | ☐ |
| V0.11.457 | One page width rule | One rule sets the page's minimum width |  | ☐ |
| V0.11.458 | Spacing tokens in the shared stylesheet | Their baseline entries are gone |  | ☐ |
| V0.11.459 | Spacing tokens in the other stylesheets | No raw spacing is left in the baseline |  | ☐ |
| V0.11.460 | Control heights from tokens | No control height is left in the baseline |  | ☐ |
| V0.11.461 | Elements styled through classes | No bare element is left in the baseline |  | ☐ |
| V0.11.462 | Last raw colours, widths and nowrap | `styles-baseline.json` is empty |  | ☐ |
| V0.11.463 | Download my data: the route | The archive holds the person's own records and nothing of others' content |  | ☐ |
| V0.11.464 | Download my data: the button | A person downloads their data without an administrator |  | ☐ |
| V0.11.465 | Guides follow the fixes | Each changed behavior is in the guides and the mindmaps |  | ☐ |
| V0.11.466 | Security sweep of the block | The review is written and has no open high or medium finding |  | ☐ |

## 3. What this sheet could not settle

- The scope of *Download my data* (one JSON file, no uploaded files, no activity feed or notifications) is the author's reading
  of the row (V0.11.463): say if it should hold more.
- V0.11.456 to V0.11.462 changed hundreds of spacings and heights to the nearest token; only looking can say none matters.
- `docs:check` still fails on older findings (16 routes without a row in the API reference, 0.12 entries without a changelog
  entry): they are not part of this block.
- Rows V0.11.468 to V0.11.470 are the sweep's low findings, still open.
