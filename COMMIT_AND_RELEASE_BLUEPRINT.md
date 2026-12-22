# Commit standard and release planning: a blueprint

A way to plan, build, record and commit software in small numbered releases. Copy this file into a project, replace the `<…>` placeholders, and follow it.

## Contents

1. [Principles](#1-principles)
2. [Version numbers](#2-version-numbers)
3. [The documents](#3-the-documents)
4. [Release plan file, one per minor line](#4-release-plan-file-one-per-minor-line)
5. [Writing a release row](#5-writing-a-release-row)
6. [Changelog](#6-changelog)
7. [Commit standard](#7-commit-standard)
8. [The cycle for one release](#8-the-cycle-for-one-release)
9. [Changing the plan](#9-changing-the-plan)
10. [Closing a minor line](#10-closing-a-minor-line)
11. [Rules for an AI assistant](#11-rules-for-an-ai-assistant)
12. [Starting on a new project](#12-starting-on-a-new-project)

---

## 1. Principles

- **One release, one change, one commit.** Each can be read, tested and reverted alone.
- **Plan before building.** A release exists as a row, with a test for "done", before any code.
- **Say what is true.** "Built" and "validated" are different states. A check that was not run is written as not run.
- **Documentation ships with the change**, in the same commit.
- **History is never rewritten.** Shipped numbers never change; only unshipped rows move.

## 2. Version numbers

`MAJOR.MINOR.PATCH`

| Part | Meaning | Example |
|---|---|---|
| `MAJOR` | `0` until the first stable release, then breaking changes | `1.0.0` |
| `MINOR` | A **line**: one theme, planned in one file | `0.4.x` = "Deployment" |
| `PATCH` | One release: one row, one commit | `0.4.17` |

- The product version in the code equals the number of the release being committed.
- Set the version **everywhere at once** (manifests, lock files, config examples, README) with one script, and have CI fail when two files disagree.
- Versions only go up. A skipped number stays skipped.

## 3. The documents

| File | Holds | Updated |
|---|---|---|
| `docs/ROADMAP.md` | Current version, what comes next, every line at a glance | Every release |
| `docs/RELEASES_<MAJOR>.<MINOR>.md` | The plan and index of one line | Every release |
| `CHANGELOG.md` | What changed for the people who use it | Every release |
| `docs/USER_GUIDE.md` | How the product is used | When something visible changes |
| `docs/OVERVIEW.md` | What the product does and how it works | When behaviour, interfaces, settings or data change |
| `docs/plans/YYYY-MM-DD-<line>-<topic>.md` | Longer design for a group of releases | Before the group starts |
| `README.md` | Current version | Every release |

## 4. Release plan file, one per minor line

A new minor line gets a new file. Template:

```markdown
# <Project> releases: <MAJOR.MINOR> (<line name>)

> **Current:** `V<x.y.z>` (<YYYY-MM-DD>) · **Next:** <the next release or block>

> **Theme:** <one sentence: what this line achieves> · **Baseline:** <the version it starts from> · **Related:** [Roadmap](ROADMAP.md) · [Plan](plans/<file>.md)

**Status:** <proposed | in progress | closed> on <YYYY-MM-DD>. One commit per row, named
`v<MAJOR.MINOR.PATCH> <Title>`. Split a row that is too large before building it, and
renumber only unshipped rows.

**Tracks:** A. <name> (V<first> to V<last>) · B. <name> (V<first> to V<last>) · …

**Entry:** <what must be true before the first row starts>

**Exit:** <what must be true to close the line: measurable>

**Scope control:** <what this line will not do, and where such ideas go>

**Type:** ✨ Feature · 🔧 Enhancement · 🐞 Fix · 🔒 Security · 📘 Update (docs, process, evidence, release).

**Status:** ✅ shipped and validated · 🧪 built, not validated · 🔄 in progress · 🔜 planned.

## Every release

| Release | Status | Track | Type | Area | What changes | Done when |
|---|---|---|---|---|---|---|
| **V<x.y.0>** | 🔜 | A. <name> | 📘 | Plan | Record this file and the roadmap section | Both exist and no product code changes |
| **V<x.y.1>** | 🔜 | A. <name> | ✨ | <short title> | <the change, in one or two sentences> | <an observable result> |

## Decisions to agree before building

| # | Decision | Options | Proposed |
|---|---|---|---|
| D1 | <question> | (a) … (b) … | <choice, then **Taken:** with the date> |

## Verification and handoff

<What must be run, walked through or reviewed before the line closes, and who does it.>
```

### Tracks

A track is a group of rows with one purpose, for example "Foundations", "Screens", "Closing". Rows inside a track are independent unless a row says otherwise. Order tracks so that:

1. Fixes for serious problems come first.
2. Shared building blocks come before the things that use them.
3. Data or schema changes come before the features that add to them.
4. The line ends with a **closing track**: documentation, security review, walkthrough.

## 5. Writing a release row

| Column | Rule |
|---|---|
| **Release** | `**V0.4.7**` |
| **Status** | Starts `🔜`. When built: `🧪 <date>`. After a person has tried it: `✅ <date>` |
| **Area** | A short title in sentence case. It becomes the commit title |
| **What changes** | Imperative, concrete, one change. Name the finding or request it answers |
| **Done when** | Something a person or a test can observe. Not "code is written" |

**Good row**

| Release | Status | Track | Type | Area | What changes | Done when |
|---|---|---|---|---|---|---|
| **V0.4.7** | 🔜 | B. Accounts | 🔒 | Sign-in attempts are limited | Lock an account for ten minutes after five wrong passwords | The sixth attempt is refused even with the right password, and works again after ten minutes |

**Too large** (split it): "Rework accounts and permissions".
**Not testable** (rewrite it): "Improve sign-in" / "Sign-in is better".

A row is the right size when it can be described by one title, built in one sitting and reverted without breaking another row.

## 6. Changelog

Newest first. One entry per release.

```markdown
## V<x.y.z> (<YYYY-MM-DD>)

<The release title>

### Added | Changed | Fixed | Removed | Security
- <What is different for the person using it, in plain words. Say the old behaviour when it helps.>

### Upgrading
- <Only when there is something to do: a command, a setting, a migration.>

### Checks
- <What was run and passed. What was not run. What to try by hand.>
```

- Write for the user, not the developer: "Saving a profile with a bad name now changes nothing", not "reordered validation".
- Include only the sections that apply. **Checks** is always there.
- State limits and known gaps here.

## 7. Commit standard

```text
v<MAJOR.MINOR.PATCH> <Title in sentence case>

- <area>: <what changed>
- <area>: <what changed>
- docs: CHANGELOG entry, release row, roadmap, README version
```

**Title**

- Starts with a lowercase `v` and the release number, one space, then the title.
- Sentence case, no final period, about 60 characters at most.
- Says the outcome, not the activity: "Sign-in attempts are limited", not "Update auth.js".
- Matches the *Area* of the release row and the title in the changelog.

**Body**

- One blank line after the title.
- A short bullet list, usually two to five lines, one per area.
- Each bullet is `<area>: <what changed>`, lowercase area, no final period.
- The last bullet is `docs:`.
- No paragraphs, no file lists, no authorship or tool trailers.

**Areas** (choose yours and keep them stable): `server`, `web`, `mobile`, `cli`, `storage`, `api`, `tools`, `deps`, `ci`, `security`, `tests`, `docs`.

**Example**

```text
v0.4.7 Sign-in attempts are limited

- server: five wrong passwords lock the account for ten minutes
- web: the sign-in page says when to try again
- tests: the sixth attempt is refused
- docs: CHANGELOG entry, release row, roadmap, user guide, README version
```

**Rules**

- One release per commit, and one commit per release.
- Stage only what belongs to the release. Leave unrelated files alone.
- Never commit secrets or local settings.
- Committing and pushing are separate steps. Push only when the owner asks.

## 8. The cycle for one release

1. **Read** the row and the code it touches. If the *done when* already holds, drop the row and say so.
2. **Prepare**: set the version everywhere and update configuration or examples the change needs.
3. **Build** the smallest complete change. Reuse what exists.
4. **Check**: format, lint, type check, tests for what you touched. Add one test for new logic. Record anything not run.
5. **Document**: changelog entry, release row (`🧪` and date), roadmap header, README version, and the guides if behaviour changed.
6. **Commit** in the format of section 7.
7. **Hand over**: what changed and what to try by hand.
8. After a person confirms it, mark the row `✅` with the date.

Only then start the next release.

## 9. Changing the plan

| Situation | What to do |
|---|---|
| A row is too large | Split it before building; renumber the unshipped rows after it |
| An unplanned fix is urgent | Add a row with the next free number and build it |
| Planned numbers have been passed | Give the row the next free number and add "(was V<old>)" to its title |
| A row is no longer wanted | Keep it, mark it dropped, and say why in one line |
| A row could only be done in part | Narrow its *done when*, say so in the changelog, add a row for the rest |
| Work moves to another line | Leave "→ V<new>" on the old row |

Shipped rows and released database migrations are never edited.

## 10. Closing a minor line

Finish with these rows, in order:

1. **Guides follow the changes**: user and reference documents match the product.
2. **Security review** of everything changed in the line; no open high or medium finding.
3. **Walkthrough**: a person tries each row and ticks its *done when*, or narrows it with a reason.
4. **Close**: the file's header says closed, the roadmap points at the next line.

## 11. Rules for an AI assistant

Add these to the project's assistant instructions file:

- Build the releases in the order of the plan, one at a time. Finish and commit one before starting the next.
- For each: prepare the version and configuration, run the checks, then update the release row and changelog, then commit.
- Use the commit format exactly. No co-author lines.
- Never push, publish or delete without being asked.
- Do not start servers or long builds unless allowed; say what was not verified.
- Never mark a row `✅`: only a person's test does that.
- If something fails or cannot be done, say so in the changelog and in the reply.

## 12. Starting on a new project

- [ ] Create `docs/ROADMAP.md` with the current version and the planned lines.
- [ ] Create `docs/RELEASES_0.1.md` from the template in section 4.
- [ ] Create `CHANGELOG.md`.
- [ ] Add a script that sets the version in every file, with a check for CI.
- [ ] Choose the list of commit areas.
- [ ] Add section 11 to the assistant instructions.
- [ ] Commit the plan as `v0.1.0 Release plan`.
