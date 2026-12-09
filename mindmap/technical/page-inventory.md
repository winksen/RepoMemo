# Page inventory of the web client

Written at V0.11.115 for the [ship plan](../plans/2026-12-09-0.11-ship.md). It lists every page and panel a person can reach in the web client (`apps/desktop/src/web/`), so that the *Pages in the Overview's style* track (V0.11.130 to V0.11.150) and the *Less noise* track (V0.11.151 to V0.11.161) each close named entries, and no page is forgotten.

## How to read it

- **Place:** the address from `web/router.ts`, or the panel's name where it has no address of its own.
- **Component files:** the files that draw it (the first two, then a count). The full set is whatever `web/`, `components/` and their subfolders hold for that address.
- **`PageHeader`:** the page draws its title through `components/ui/page-header.tsx`.
- **Overview style:** the page uses the Overview's cards (`shared-overview-*` classes). Only the dashboard and the workspace Overview do today.
- **Help (chars):** the longest help string found in those files (`shared-muted-copy` text or a `description=`). The count is read from the source with a throw-away search, so a string built from several parts is counted by its largest literal. V0.11.151 adds the real check (`npm run words:check`) and replaces these numbers.
- **Empty, Loading, Error:** whether the files hold an empty state, a loading state and an error path (`showToast` or an error branch). `yes` means *present somewhere in the files*, not that every list or form has one. V0.11.128 and V0.11.149 tighten the first two.
- **Closed by:** the row that brings the entry to the Overview's style, and the row that cuts its words. `—` means the entry is not in that track. `done` means it already is.

## Entries

| Place | Component files | `PageHeader` | Overview style | Help (chars) | Empty | Loading | Error | Closed by (layout) | Closed by (words) |
|---|---|---|---|---:|---|---|---|---|---|
| /dashboard (Dashboard) | `Dashboard.tsx`, `DashboardOverview.tsx` | yes | yes | 79 | yes | yes | yes | — | V0.11.152 |
| /spaces (workspace list, landing) | `WorkspaceLanding.tsx` | no | no | 0 | no | no | no | — | V0.11.152 |
| /orgs (Organizations) | `Organizations.tsx` | yes | no | 91 | yes | no | no | — | V0.11.153 |
| /orgs/new (New organization) | `components/NewOrganizationDialog.tsx` | no | no | 96 | no | no | yes | V0.11.148 | V0.11.153 |
| /orgs/:id (Organization overview) | `Organization.tsx`, `OrganizationPage.tsx` | no | no | 114 | yes | yes | yes | V0.11.143 | V0.11.153 |
| /orgs/:id/workspaces | `OrganizationPage.tsx` | no | no | 64 | yes | yes | no | V0.11.143 | V0.11.153 |
| /orgs/:id/administration | `OrganizationPage.tsx`, `components/OrganizationTemplatesPanel.tsx` +1 | no | no | 235 | yes | yes | yes | V0.11.143 | V0.11.153 |
| /cairn, /cairn/:chat (CAIRN) | `CairnPage.tsx`, `cairn.ts` | yes | no | 0 | yes | yes | no | V0.11.137 | V0.11.157 |
| /cairn/admin (administration shell) | `CairnAdminArea.tsx`, `cairn-admin/CairnAdminPanel.tsx` | yes | no | 119 | yes | yes | yes | V0.11.138 | V0.11.153 |
| /cairn/admin/models | `cairn-admin/ModelsPanel.tsx` | no | no | 132 | yes | yes | yes | V0.11.138 | V0.11.153 |
| /cairn/admin/organizations | `cairn-admin/OrganizationCairnPanel.tsx` | no | no | 99 | yes | yes | yes | V0.11.138 | V0.11.153 |
| /cairn/admin/guardrails | `cairn-admin/BudgetFields.tsx`, `cairn-admin/ChangeLimitFields.tsx` +3 | no | no | 0 | no | no | yes | V0.11.138 | V0.11.153 |
| /cairn/admin/abilities | `cairn-admin/AbilitiesPanel.tsx`, `cairn-admin/ToolSwitches.tsx` +1 | no | no | 193 | yes | yes | yes | V0.11.138 | V0.11.153 |
| /cairn/admin/memory | `cairn-admin/MemoryPanel.tsx`, `cairn-admin/PersonalMemoryPolicy.tsx` | no | no | 81 | yes | yes | no | V0.11.138 | V0.11.153 |
| /cairn/admin/setup | `cairn-admin/SetupPanel.tsx`, `cairn-admin/WelcomeFields.tsx` +1 | no | no | 74 | yes | yes | yes | V0.11.138 | V0.11.153 |
| /cairn/admin/usage | `cairn-admin/UsagePanel.tsx` | no | no | 113 | yes | yes | no | V0.11.138 | V0.11.153 |
| /cairn/admin/history | `cairn-admin/HistoryPanel.tsx` | no | no | 96 | yes | yes | no | V0.11.138 | V0.11.153 |
| /profile | `Profile.tsx` | yes | no | 148 | yes | yes | yes | V0.11.144 | V0.11.154 |
| /notifications | `Notifications.tsx` | yes | no | 87 | yes | yes | yes | V0.11.145 | V0.11.154 |
| Mentions (inside Notifications) | `Mentions.tsx` | no | no | 153 | no | no | no | V0.11.145 | V0.11.154 |
| /system/overview | `system/Overview.tsx`, `SystemArea.tsx` +1 | yes | no | 78 | yes | yes | yes | V0.11.139 | V0.11.153 |
| /system/usage | `system/Usage.tsx` | no | no | 23 | no | yes | no | V0.11.139 | V0.11.153 |
| /system/users | `system/Users.tsx` | no | no | 19 | yes | yes | yes | V0.11.140 | V0.11.153 |
| /system/settings | `system/Settings.tsx`, `system/SettingControl.tsx` | no | no | 105 | yes | yes | yes | V0.11.142 | V0.11.153 |
| /system/logs | `system/Logs.tsx` | no | no | 89 | yes | yes | yes | V0.11.140 | V0.11.153 |
| /system/jobs | `system/Jobs.tsx` | no | no | 34 | yes | yes | yes | V0.11.140 | V0.11.153 |
| /system/audit | `system/Audit.tsx` | no | no | 241 | yes | yes | yes | V0.11.140 | V0.11.153 |
| /system/console | `components/SystemConsole.tsx` | no | no | 79 | no | no | yes | — | V0.11.153 |
| System › Backups and maintenance | `system/Backups.tsx`, `system/Maintenance.tsx` | no | no | 588 | yes | yes | yes | V0.11.141 | V0.11.153 |
| /spaces/:id/overview | `workspace/OverviewSection.tsx`, `workspace/OverviewCharts.tsx` +2 | yes | yes | 169 | yes | yes | yes | done | V0.11.152 |
| /spaces/:id/evidence | `workspace/EvidenceSection.tsx` | no | no | 38 | yes | yes | yes | — | V0.11.152 |
| /spaces/:id/documents | `components/DocumentViewer.tsx`, `WorkspaceDetail.tsx` | yes | no | 113 | yes | yes | yes | — | V0.11.152 |
| /spaces/:id/repositories | `repositories/RepositoriesPanel.tsx`, `repositories/RepositoryCard.tsx` +1 | no | no | 0 | yes | yes | yes | V0.11.135 | V0.11.152 |
| Repository page | `repositories/RepositoryPage.tsx`, `repositories/FileBrowser.tsx` +1 | no | no | 243 | yes | yes | yes | V0.11.135 | V0.11.154 |
| /spaces/:id/retrieval | `workspace/RetrievalSection.tsx`, `CrossSearch.tsx` +1 | no | no | 108 | yes | no | yes | V0.11.148 | V0.11.152 |
| /spaces/:id/map (Knowledge map) | `map/KnowledgeMapPanel.tsx`, `map/Coverage.tsx` +4 | no | no | 51 | yes | yes | yes | V0.11.136 | V0.11.152 |
| /spaces/:id/health | `components/WorkspaceHealthPanel.tsx` | no | no | 91 | yes | no | yes | V0.11.146 | V0.11.152 |
| /spaces/:id/review | `components/ReviewQueuePanel.tsx`, `components/ReviewOwnershipPanel.tsx` +1 | no | no | 0 | yes | yes | yes | V0.11.146 | V0.11.152 |
| /spaces/:id/memory | `workspace/MemorySection.tsx`, `components/MemoryApprovalPanel.tsx` +2 | no | no | 143 | yes | yes | yes | — | V0.11.152 |
| /spaces/:id/tasks | `workspace/TasksSection.tsx`, `TaskBoard.tsx` +6 | no | no | 136 | yes | yes | yes | — | V0.11.152 |
| /spaces/:id/projects | `workspace/ProjectsSection.tsx` | no | no | 0 | yes | yes | yes | V0.11.134 | V0.11.152 |
| /spaces/:id/people | `workspace/PeopleSection.tsx`, `AccountEvents.tsx` +1 | no | no | 221 | yes | no | yes | — | V0.11.152 |
| /spaces/:id/settings | `workspace/SettingsSection.tsx`, `workspace/DangerZone.tsx` +11 | no | no | 315 | yes | yes | yes | V0.11.130 | V0.11.152 |
| File page (/spaces/:id/artifacts/:file) | `ArtifactDetail.tsx`, `components/ArtifactVersionsPanel.tsx` | no | no | 72 | yes | yes | yes | V0.11.131 | V0.11.154 |
| Memory card page | `MemoryCardDetail.tsx` | yes | no | 127 | yes | yes | yes | V0.11.132 | V0.11.154 |
| Task page | `TaskPage.tsx`, `TaskDiscussion.tsx` +2 | no | no | 114 | yes | yes | yes | V0.11.133 | V0.11.154 |
| Project page | `ProjectPage.tsx`, `ProjectBrief.tsx` +2 | no | no | 103 | yes | yes | yes | V0.11.134 | V0.11.154 |
| Connectors (Profile) | `components/ConnectorsPanel.tsx`, `components/ApiTokensPanel.tsx` +1 | no | no | 344 | yes | yes | yes | V0.11.144 | V0.11.154 |
| Sign-in, registration, reset, invitation, verification | `AuthCanvas.tsx`, `components/AuthFrame.tsx` +4 | no | no | 0 | no | yes | yes | V0.11.147 | V0.11.154 |
| Server setup (first start) | `setup/ServerSetup.tsx`, `setup/WelcomeStep.tsx` +5 | no | no | 129 | no | yes | yes | V0.11.147 | V0.11.154 |
| Command palette | `CommandPalette.tsx` | no | no | 0 | yes | no | no | V0.11.148 | — |
| Not found | `App.tsx` | no | no | 0 | no | no | no | V0.11.149 | — |


## Reading the table

- **Pages in the Overview's style today:** the dashboard and the workspace Overview. Every other entry is closed by a BO row.
- **Pages with no `PageHeader`:** the workspace list, the organization pages, every System and CAIRN administration section below its shell, the file, task, project and repository pages, Profile's panels and the sign-in pages. V0.11.126 makes the block, and each BO row applies it.
- **Help text over 120 characters:** the entries whose *Help* figure is above 120 are the first offenders V0.11.151's owed list names (the organization administration, CAIRN models and abilities, System audit, backups and maintenance, workspace settings, people, the repository page and connectors, among them).
- **Entries with no loading state:** Mentions, System › Usage's empty state, the retrieval and health panels, the people section, the command palette and the sign-in empty states. V0.11.128 (skeletons) and V0.11.149 (empty states) read this list.

Update this file in the row that changes an entry, and keep the `Closed by` columns true.

## Narrow screens and themes (V0.11.150)

Found by reading the styles of the blocks added in V0.11.125 to V0.11.149; nothing was looked at on a screen. Only overflow, clipping and contrast were touched.

| Place | Problem | Fix |
|---|---|---|
| Any page with a figure-tile row that is not five long (file, memory card, project, backups, knowledge map: four or five; task: five) | `FigureTiles` set its column count inline, which beat the two-column rule of narrow screens, so a four-tile row stayed four columns on a phone and overflowed | The count is now `data-count` on the row, keyed in `01-tokens-and-shared-web.css`, and the narrow-screen rule names `[data-count]` so it still wins |
| Settings pages with sections (workspace, organization, profile, System) | The list of sections is a 200 px column beside the open section | Under 760 px it stacks, and the list scrolls sideways as one row (V0.11.127) |

Checked and left: the filter tiles, the sort button of the data table, the skeletons and the page header controls use only theme tokens (`--color-*`), so they follow the dark theme; their text sizes and borders were read, not measured.

## Said once (V0.11.159)

| Place | Removed | Why |
|---|---|---|
| /orgs/:id (Overview), By workspace | the heading's *N workspaces* | the Workspaces tile above it says the count |
| System › Jobs & maintenance, Backups | the heading's *N kept* | the *Backups kept* tile says it |
| Workspace › Settings: AI use and limit, Slack digests, Import a folder or a wiki, Outbound webhooks, Public pages | the heading's *administrators* | Settings opens only for administrators and the owner, so each panel said it again |

Checked and left: the System tab *Jobs & maintenance* holds three panels (maintenance, backups, jobs) whose headings name the panel, not the tab, and no workspace tab repeats its name in a heading under the tab bar.
