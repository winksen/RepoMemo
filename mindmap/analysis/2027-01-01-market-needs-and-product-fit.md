# What people need, and how well RepoMemo fits

> **Date:** 2027-01-01 · **Code:** V0.15.70 · **For:** the maintainer
> **Acted on:** the maintainer reviewed it on 2027-01-02, and the [0.15 index](../RELEASES_0.15.md#agreed-on-2027-01-02) holds what was agreed. The pre-release called V0.15.72 below is now V0.15.71.
> **Part 1** lists the needs found outside, rated. **Part 2** compares them with what RepoMemo does today and says what to keep, remove and adapt.

## The short answer

1. **The problem is real.** Finding information is the top source of friction for developers, and people distrust what they find because it is often out of date.
2. **The best opening is not "search with citations".** That is crowded. It is **knowing when something stopped being true**, for people and for the coding agents they use. RepoMemo already does the hard part: it flags a memory card when the passage it cites changes.
3. **The product is too wide, and nobody outside has used it.** There is no downloadable release, the connection to coding agents has never been tried with a real client, and the first pilots come after about 1,400 more planned rows.
4. **The next step is users, not features.** Publish, get five teams on it, and pause most of the roadmap until they have spoken.

---

# Part 1. What people need

## How this was researched, and its limits

| Source | How it was read | Weight |
|---|---|---|
| Hacker News | Full threads and comments, through its public API | High: users' own words |
| GitHub issues of Outline, BookStack, Docmost, Onyx, AnythingLLM, Open WebUI and others | Votes and comments, through its API | High: people asking for something in a product they use |
| Surveys (Atlassian, Stack Overflow) | Through press coverage, not the originals | Medium: large samples; Atlassian sells to this market |
| Blogs and DEV posts | Read in full where quoted | Low to medium: many authors sell a tool |
| **Reddit** | **Not read.** It refuses automated reading, and a public archive was blocked in this session | Gap |
| **X / Twitter** | **Not read.** Nothing usable came up in search | Gap |

Hacker News leans towards English-speaking engineers, so needs outside software are under-represented. **No one was interviewed.** Everything here is a reason to go and ask, not proof that someone will adopt or pay.

## Ratings

- **Pain:** how much it hurts, 1 to 5.
- **Proof:** **A** many independent users say it · **B** several users, or one good source · **C** mostly vendors or thin.
- **Fit today:** how well RepoMemo answers it now, 1 to 5, read from the code and guides. I did not run the product.
- **Crowding:** how many others already serve it.
- **Confidence:** my judgment, in percent, that serving this need would win users for RepoMemo. It is an estimate, not a measurement.

| # | Need | Pain | Proof | Fit today | Crowding | Confidence |
|---|---|:-:|:-:|:-:|---|:-:|
| N1 | Know whether what I found is **still true** | 5 | A | 5 | Low, but growing | **80%** |
| N2 | Keep knowledge **on our own ground** | 4 | A | 5 | Medium | **75%** |
| N3 | Give **coding agents** the team's current context | 5 | A | 3 | Very high | **65%** |
| N4 | **Check an answer** at its exact source | 4 | A | 5 | High | **60%** |
| N5 | Recover **why** something was decided, without extra writing | 5 | A | 3 | Medium | **60%** |
| N6 | **Find** the answer across scattered places | 5 | A | 3 | Very high | **50%** |
| N7 | **Review and approve** knowledge before people rely on it | 3 | B | 5 | Medium | **50%** |
| N8 | **Leave Confluence Data Center** and stay self-hosted | 4 | B | 2 | High | **40%** |
| N9 | Chat privately with my own documents (one person) | 3 | B | 4 | Very high | **25%** |
| N10 | Collect **audit evidence** (SOC 2, ISO 27001) | 4 | B | 2 | Very high | **15%** |
| N11 | Legal cases, medical files, user research, security questionnaires | ? | C | 2 | High | **15%** |
| N12 | Plan projects and tasks inside the knowledge tool | 2 | B | 4 | Very high | **10%** |

Three more are **conditions of entry**. They win nobody, but lacking them loses people:

| # | Condition | Proof | Today |
|---|---|:-:|---|
| C1 | Something to download that installs in minutes | A | **Missing** |
| C2 | Company sign-in that works | A | Built, never tried with a real provider |
| C3 | Signs that the project is safe and will last | A | Partly |

## The needs in detail

### N1. Know whether what I found is still true

The strongest and least served need. It appears in wikis, in enterprise search, in AI answers and in agent memory alike.

- "Out-of-date documentation can be worse than no documentation at all when it is actively wrong." ([HN](https://news.ycombinator.com/item?id=44510470))
- On Glean at work: "It frequently gives me outdated information, or uses questions I asked in slack as answers." ([HN](https://news.ycombinator.com/item?id=50532812))
- "Every single project at work that has documentation/ADRs/etc ends up stale … and it pollutes context more than it helps." ([HN](https://news.ycombinator.com/item?id=49955890))
- One team checked 500 answers of its AI assistant and found **11% relied on outdated content presented as current**. Each was correctly cited, so its quality checks stayed green. ([DEV](https://dev.to/kirandeepjassalcrypto/our-rag-bot-recommended-a-plan-we-killed-5-months-ago-the-stale-index-grounded-but-wrong-answers-23lo); one author, self-reported)
- BookStack's request for a status and review workflow is its second most voted: [102 votes](https://github.com/BookStackApp/BookStack/issues/473).

**What they want:** a warning at the moment of reading, old versions retired, and a named person to confirm.

**Others are starting:** ClickHouse Loom now warns about stale agent notes (described in the [DEV post quoted in N3](https://dev.to/zlareb1/your-coding-agents-memory-goes-stale-heres-what-six-developers-tried-n9b)), and Onyx has an [open request](https://github.com/onyx-dot-app/onyx/issues/19564) for answers that know about versions and conflicts. The opening will not stay open.

### N2. Keep knowledge on our own ground

- "I'd prefer not to send proprietary code to third-party servers." ([HN](https://news.ycombinator.com/item?id=46427260)) Another reply: "It just has to be local." ([HN](https://news.ycombinator.com/item?id=46427647))
- On a hosted "company brain": "I personally would only use something like this if I knew it was open source and that data could live on my own servers." ([HN](https://news.ycombinator.com/item?id=48391261))
- Someone in a heavily regulated field wanted to buy that same product and could not, because of where the data goes. ([HN](https://news.ycombinator.com/item?id=48398113))

**Caution:** this is a filter, not a reason to switch. People choose a tool for what it does, then reject it if it is not self-hosted.

### N3. Give coding agents the team's current context

Huge interest and a real argument about the answer.

- "Agents don't need memory, they need documentation" drew [392 points and 312 comments](https://news.ycombinator.com/item?id=49945933) in October 2026.
- Support for `AGENTS.md`, a shared instruction file, got [5,196 votes](https://github.com/anthropics/claude-code/issues/6235) on Claude Code.
- "A memory saved three months ago is presented to the agent with the same authority as one saved yesterday." (Claude Code issue, quoted in [DEV](https://dev.to/zlareb1/your-coding-agents-memory-goes-stale-heres-what-six-developers-tried-n9b))
- "One agent learns why you dropped Redis. Another suggests Redis tomorrow." ([DEV](https://dev.to/icegaming/why-your-ai-coding-agent-forgets-team-decisions-and-what-to-store-instead-46in); the author sells a tool)

**Against it:** many say Markdown files in the repository are enough, some say agents ignore such tools after a while, and a GitHub search for agent memory with MCP returns about 7,500 repositories. Most launches of *shared team* memory got fewer than 10 points on Hacker News. Another memory store will not be noticed. Memory that **says when it is stale** might be.

### N4. Check an answer at its exact source

- Stack Overflow's 2026 survey, as reported: **48%** trust AI output when they can easily verify it, **6.6%** would trust it for an important decision, and **78.7%** say source attribution matters. ([The Register](https://theregister.com/software/2026/10/10/stack-overflow-survey-finds-devs-hooked-on-ai-but-not-totally-sold-on-its-judgment/5301662), [IT Brief](https://itbrief.com.au/story/stack-overflow-survey-shows-developers-trust-ai-with-caveats); read through search summaries, check before quoting publicly)
- Onyx users asked for [links to exact pages](https://github.com/onyx-dot-app/onyx/issues/4786).

**Caution:** every competitor now claims citations. This is expected, not a difference.

### N5. Recover why, without extra writing

The clearest description of the pain is [one thread](https://news.ycombinator.com/item?id=47368874): a senior engineer spent three weeks as a "code archaeologist". Answers were "buried in closed PRs with no descriptions, 18-month-old Slack threads, and the heads of two engineers who left". Decision records "lasted 6 weeks". "Every solution requires someone to manually write something. Nobody does."

- "ADRs, Notion docs, and Confluence pages die because they're separate from the code." ([HN](https://news.ycombinator.com/item?id=47369466))
- **A fair warning** from someone who worked on this 25 years ago: with one-click approval, a busy engineer "is just going to do the easiest thing". ([HN](https://news.ycombinator.com/item?id=47370776))

**What they want:** decisions drafted from pull requests, tickets and chat, with a person only confirming.

### N6. Find the answer across scattered places

- Finding information is developers' **top friction, named by 51%**, first in 2025 as well. ([InfoQ on Atlassian 2026](https://infoq.com/news/2026/10/atlassian-devex-2026))
- "I feel like I spend hours each week sifting through Confluence … the search is impressively useless." ([HN, 47 comments](https://news.ycombinator.com/item?id=44507780))

**Why only 50%:** the pain is enormous, but the winners connect to *everything*. Onyx's most wanted features are mostly connectors, and its founders call connectors a "huge reason" people deploy it ([HN](https://news.ycombinator.com/item?id=46045987)). It has 34,000 stars and a funded team. RepoMemo cannot win a race on connectors.

### N7. Review and approve

"We're in a weird regulatory environment where the documentation is created by someone else, but reviewed and approved by another person." ([HN](https://news.ycombinator.com/item?id=40834049)) A second person described [the same problem](https://news.ycombinator.com/item?id=40834902). Real, but for fewer teams.

### N8. Leave Confluence Data Center

Atlassian stopped selling it to new customers on 30 March 2026, and it becomes **read-only on 28 March 2029**. ([Atlassian](https://www.atlassian.com/licensing/data-center-end-of-life)) Some teams cannot move to the cloud by law. One said after the earlier Server closure: "By law we are not allowed to use a cloud solution." ([HN](https://news.ycombinator.com/item?id=34464636))

**Caution:** they want a *wiki* that non-technical people can edit. XWiki, BookStack, Docmost, BlueSpice and now [Mattermost](https://mattermost.com/newsroom/press-releases/mattermost-launches-migration-program-to-move-confluence-data-center-deployments-in-air-gapped-on-prem-and-classified-environments-to-zero-trust-agent-native-mattermost-docs/) are waiting for them.

### N9 to N12. Tempting, but weaker for us

- **N9, one person.** Plenty of interest, but Hacker News shows dozens of NotebookLM alternatives, nearly all under 25 points, against AnythingLLM (70,000 stars), Open Notebook (43,000) and Google's own product.
- **N10, audit evidence.** The pain is real: "Oftentimes evidence is screenshots of the running environment (vomit)." ([HN](https://news.ycombinator.com/item?id=48492685)) But buyers expect controls mapped to standards and automatic collection from cloud accounts. That is another product. **Note the word:** when people search for "evidence" software, they mostly find audit and legal tools.
- **N11, other professions.** I found mostly vendor pages, so the pain is unknown, not absent.
- **N12, tasks and projects.** Docmost's two main board requests have [21](https://github.com/docmost/docmost/issues/1395) and 17 votes. In the threads I read about lost knowledge, nobody asked for a task tracker; they already have one.

### The conditions of entry

- **C1, a download.** On Onyx: "Its requirement is 4 vCPU and 10GB RAM? I wish I can take out components." ([HN](https://news.ycombinator.com/item?id=46052554)) A single program with SQLite is a real advantage here, once someone can get it.
- **C2, sign-in.** The most voted request of several products: Outline local accounts [275](https://github.com/outline/outline/issues/1881), Open WebUI [83](https://github.com/open-webui/open-webui/issues/483), Docmost [64](https://github.com/docmost/docmost/issues/22).
- **C3, trust.** r/selfhosted now [limits AI-assisted projects](https://news.ycombinator.com/item?id=46677446). Advice to self-hosters is to check that "more than one person is meaningfully involved" and to treat an app without a security policy, backups and export as an experiment ([XDA](https://www.xda-developers.com/self-hosted-app-abandonment-speeding-up-reaching-projects-trust/)). RepoMemo has the last three. It has one contributor and about 1,800 commits in seven months, and that will be questioned.

---

# Part 2. What RepoMemo offers today: an honest critique

## The facts

| Fact | Figure |
|---|---|
| Releases with a file to download | **0** (three releases, none with files; the `v0.15.42` release run was cancelled) |
| GitHub stars · forks · known outside users | 2 · 0 · none recorded |
| Rows built but not confirmed by hand (🧪), lines 0.12 to 0.22 | 636 |
| Rows still to build (🔜), same lines | 1,581 |
| Rows before the first pilot (V0.22.21) | about 1,400 |
| Code, client and server | about 290,000 lines |
| … in files named for CAIRN, agents, chat | about 40,000 |
| … for tasks and projects | about 15,000 |
| … for memory, decisions and review, **the actual difference** | about 10,000 |
| … for MCP, **the door to coding agents** | about 430, and [never tried with any client](../../docs/MCP.md) |

Line counts go by file name and include tests, so read them as proportions. MCP also reuses CAIRN's tools.

## The critique

**1. You built the answer to the right problem, then buried it.** Cards tied to exact passages, flagged when that passage changes, with reviewers, approval and replaced decisions: among the tools I looked at, none puts that whole chain together for a team, though some have started on parts of it. Yet the README leads with storing, indexing, searching and asking, which everyone offers.

**2. Breadth is hiding quality.** A workspace has more than a dozen sections. The complaint made about Onyx applies here: "full of features ticked off a list that nobody has actually tried to use." ([HN](https://news.ycombinator.com/item?id=46046530)) 636 unconfirmed rows say the same thing in our own words.

**3. The order of work is backwards.** Pilots sit in the last line, after notes for one person, team chat, enterprise policy and finished screens. Each of those is a guess. If the guess is wrong, you learn it after about 1,400 rows.

**4. "For one person, teams and enterprises" is three products.** They want different things and have different rivals. One developer cannot win all three.

**5. The first minutes have a wall.** CAIRN cannot be asked anything in a new workspace until an administrator has read and approved its brief. Careful, but a person trying the product meets a wait instead of an answer.

**6. Saving knowledge still depends on people writing it.** That is exactly what users say fails. Pull requests are already imported, but nothing drafts a decision from them.

**7. Chat is a blind spot.** People keep saying the "why" is in Slack. RepoMemo sends digests to Slack but reads nothing from it.

## Keep

| What | Serves | Why |
|---|---|---|
| Memory cards linked to passages, and the *needs review* flag | N1 | The core. Nothing else here is as distinctive |
| Decisions, with status and replacement | N1, N5 | Gives agents and people the current answer, not the old one |
| Evidence states, reviewers, review dates, approval | N1, N7 | Asked for by users elsewhere |
| Health checks, above all "a removed code symbol still mentioned in docs" | N1 | Excellent demonstration, and needs no AI |
| Repositories, and GitHub, GitLab and Jira as sources | N3, N5 | Where the reasons are |
| Search, and Ask with exact citations | N4, N6 | Expected by everyone; keep it good, stop extending it |
| MCP, and proposals that wait for a person | N3 | Small today, and the most important door |
| Self-hosting, no telemetry, export, backups, works without AI | N2, C3 | Passes the filter that rejects others |

## Remove or hide

Nothing has been published in the current form, so removing costs users nothing today. It will never be this cheap again. I suggest **hiding first** (one switch, off by default), then deleting what no pilot misses.

| What | Do | Why |
|---|---|---|
| Milestones, project updates, recurring tasks, workflow states, bulk changes, task views, CSV import, five levels of sub-tasks | **Hide, then delete** | N12: teams have a tracker. Keep one simple follow-up task linked to a file or card |
| CAIRN routines, playbooks, shared chats, personal memory, file moving by chat | **Hide** | Clever, unrequested, and it competes with the assistant people already pay for |
| Organization templates with versions, public snapshots | **Hide** | No demand found |
| Line 0.17, for one person (200 rows) | **Drop from 1.0** | N9: weakest odds. Keep the personal edition as the quickest way to *try* RepoMemo |
| Line 0.19, for enterprises (200 rows) | **Park**, except proving one real sign-in provider | No enterprise adopts an unproven one-person project first |
| Line 0.18, for teams (200 rows) | **Park** chat, presence and planning | Those rows copy tools teams already have |

## Adapt and reorient

**New promise**, to test in front of people:

> *Your team's decisions, tied to their source, and flagged when they stop being true. For your people and your coding agents, on your own server.*

**First audience:** software teams of about 5 to 50 who use coding agents and will not send their knowledge to someone else's cloud.

| # | Change | Need | Size |
|---|---|---|---|
| 1 | **Publish a downloadable pre-release.** Already V0.15.72. Move everything else behind it | C1 | Small |
| 2 | **Try MCP with Claude Code, Cursor and Codex**, and fix what breaks | N3 | Small |
| 3 | **Warn agents clearly:** every result says current, changed since, or replaced by what. The trust label exists; check that real agents act on it | N1, N3 | Small |
| 4 | **Let people ask at once.** Make the brief an improvement to approve later, not a gate | C1 | Small |
| 5 | **Draft decisions from merged pull requests:** decision, reason, scope, who and when, each tied to its source, for a person to edit or dismiss. Measure how many are edited, since blind approval is the known danger | N5 | Medium |
| 6 | **Let agents propose a decision**, not only a card or a note | N3, N5 | Small |
| 7 | **Live with Markdown in the repository.** Users say it wins. Treat decision files there as the original, and add what Git cannot: links, staleness, review | N3, N5 | Medium |
| 8 | **Cut the workspace to five sections:** Sources, Search, Decisions and memory, Review, Settings | All | Medium |
| 9 | **Test the word "evidence"** with five people. "Sources" may say it better outside audit and law | N10 | Small |
| 10 | **Only if a pilot asks:** read chosen Slack threads; improve the Confluence import, which takes only HTML exports and drops macros | N5, N8 | Medium |

## Prove it before building more

Find **five teams** and watch each for two weeks.

| Ask or watch | Good sign | Stop sign |
|---|---|---|
| Install alone and get a first useful answer | Under 15 minutes | They need your help |
| "When did old information last cost you time?" | A recent, specific story | "It's annoying, I suppose" |
| A card is flagged as out of date | They open it and fix it | They ignore the queue |
| Their agent uses RepoMemo | Still connected in week two | Switched off, or back to Markdown files |
| You ask to take it away | They object | They shrug |

**What would change my mind:** if the flags are ignored, N1 is a problem people complain about but will not work on, and the product needs another centre. If agents never call it, drop N3 and serve teams that must review and approve (N7). If two or more teams arrive from Confluence, raise N8.

## The bottom line

The foundation is unusually careful, and the idea at its centre is better than the way it is presented. The risk is not that RepoMemo lacks something. It is that it keeps growing without anyone telling you which tenth of it matters.
