# RepoMemo documentation

One page per task. Find your role, then follow the guide named for the task. Each task has a single canonical guide; other pages link to it instead of repeating it.

New here? Start with the [README](../README.md) to choose how to run RepoMemo.

## I use RepoMemo

| Task | Guide |
|---|---|
| Install RepoMemo: what to download and which guide to follow | [Install](INSTALL.md) |
| Understand what RepoMemo offers, add evidence, search, ask and keep memory | [User guide](USER_GUIDE.md) |
| Search, Ask, citations and what they prove | [Search, Ask and citations](SEARCH_AND_ASK.md) |
| Run the review lifecycle: states, comments, tasks, notifications | [Collaboration](COLLABORATION.md) |
| Look up exactly how a feature behaves | [Functional mindmap](../mindmap/FUNCTIONAL_MINDMAP.md) |
| Fix something that does not work when I start or sign in | [Troubleshooting](TROUBLESHOOTING.md) |

## I own a workspace or organization

| Task | Guide |
|---|---|
| Invite people, set roles, choose AI settings, link repositories, pick a template | [User guide, § For admins](USER_GUIDE.md#12-for-admins) |
| Write my own workspace template | [Writing a workspace template](TEMPLATES.md) |

## I install and run a server (system administrator)

| Task | Guide |
|---|---|
| Follow the whole setup path, and know which account does each step | [Administrator guide](ADMIN_GUIDE.md) |
| Choose containers or a direct install, size the host, make the first backup | [Deploying RepoMemo](DEPLOYMENT.md) |
| Install from a release in containers | [Quick start](QUICK_START.md) |
| Install without containers and put a front door in front | [Front doors](FRONT_DOORS.md) |
| Upgrade or roll back a direct install | [Direct install upgrade](DIRECT_UPGRADE.md) |
| Check a release image before running it | [Verifying images](VERIFYING_IMAGES.md) |
| Hand a team the desktop app | [Desktop app administrator guide](DESKTOP_ADMIN.md), [where it keeps files](DESKTOP_FILES.md) |
| Read what to expect before upgrading from an older release | [Upgrading](../UPGRADING.md), and the *Upgrading* part of each [changelog](../CHANGELOG.md) entry |

## I operate and secure a server

| Task | Guide |
|---|---|
| Health, logs, jobs, backup, restore and limits | [Production guide](../mindmap/technical/operations.md) |
| Day-to-day procedures: health, logs, jobs, backup, restore, upgrade, rollback | [Operator runbook](RUNBOOK.md) |
| Run on PostgreSQL: set it up, move to it, recover to a chosen minute | [RepoMemo on PostgreSQL](POSTGRESQL.md) |
| The command console | [Admin console](../mindmap/technical/admin-console.md) |
| Describe the use of cloud AI for a data protection review | [Cloud AI and data protection](DATA_PROTECTION.md) |
| Rotate secrets, manage tokens and sessions, TLS, proxies, audit | [Security administration](SECURITY_ADMIN.md) |
| Team access, identity rollout and pending validation | [Team access](TEAM_ACCESS.md) |
| Run team access day to day: setup order, joiners and leavers, recovery drills, limits | [Team access operating guide](TEAM_ACCESS_OPERATIONS.md) |
| How sign-in, tokens and permissions work | [Authentication and authorization](../mindmap/technical/auth-and-authorization.md) |
| Diagnose a start or first-run error | [Troubleshooting](TROUBLESHOOTING.md) |
| Every server setting | [Development commands](DEVELOPMENT_COMMANDS.md) |

## I use the API

| Task | Guide |
|---|---|
| Read and write from a script with a token, step by step | [Using the API from scripts](API.md) |
| Receive events from a workspace: each event, its fields and an example | [Webhook events](WEBHOOK_EVENTS.md) |
| Every route, with its method, path and role | [API reference](../mindmap/technical/api-reference.md) |
| Authentication and tokens | [Authentication and authorization](../mindmap/technical/auth-and-authorization.md) |

## I work on RepoMemo

| Task | Guide |
|---|---|
| Build, run and test it | [Development commands](DEVELOPMENT_COMMANDS.md), [Windows setup](WINDOWS_SETUP.md) |
| How it works | [Technical mindmap](../mindmap/TECHNICAL_MINDMAP.md) |
| Trace a request or a background job to its code and data | [Request and job trace](../mindmap/technical/request-and-job-trace.md) |
| What shipped and what comes next | [Roadmap](../mindmap/ROADMAP.md), [plan up to 1.0](../mindmap/plans/2026-12-23-road-to-1.0.md), [0.5 releases](../mindmap/RELEASES_0.5.md), [0.6 releases](../mindmap/RELEASES_0.6.md), [0.6 closing record](../mindmap/technical/release-evidence-0.6.30.md), [0.7 releases](../mindmap/RELEASES_0.7.md), [0.7 closing record](../mindmap/technical/release-evidence-0.7.20.md), [0.8 releases](../mindmap/RELEASES_0.8.md), [0.8 closing record](../mindmap/technical/release-evidence-0.8.20.md) |
| Why a choice was made | [Architecture decisions](decisions/) |
| Write or review code | [Code quality referential](CODE_QUALITY.md) |
| Visual rules | [Design](../DESIGN.md), [Product](../PRODUCT.md) |

Historical pages ([implementation tracker](IMPLEMENTATION_TRACKER.md), [phase specifications](phases/), [architecture plans](architecture/)) are kept as records and are not maintained.
