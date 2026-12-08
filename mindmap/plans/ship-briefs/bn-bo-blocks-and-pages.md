# Briefs: BN. Building blocks and BO. Pages in the Overview's style (V0.11.125 to V0.11.150)

Procedure: [README](README.md). The look these rows build: [ship plan §3](../2026-12-09-0.11-ship.md#3-the-look-what-the-overviews-style-means). Design rules: [DESIGN.md](../../../DESIGN.md).

## Rules for every row of these two tracks

- **Reuse before you add.** These already exist and are used widely:
  - in `apps/desktop/src/components/ui/`: `PageHeader` (`page-header.tsx`), `PanelHeading` (80 files), `EmptyState` (44 files), `Skeleton` with `SkeletonList`, `SkeletonCards` and `PageSkeleton` (`skeleton.tsx`), `table.tsx`, `dialog.tsx`, `SegmentedControl`, `Pagination`;
  - the Overview's pieces: in `web/DashboardOverview.tsx` (`Tile`, `Donut`, `EmptyDonut`, `EvidenceChart`, `Switching`) and in `web/workspace/OverviewCharts.tsx` (`BreakdownDonut`, `WorkspaceEvidenceCards`), with their classes `shared-overview-*` in `styles/02-controls-and-app-shell.css`.
  - Extend them. Never write a second header, card or table component.
- **New styles go in `styles/14-building-blocks.css`**, using the existing tokens of `styles/01-tokens-and-shared-web.css`. No new colour value: pure greys, and colour for state only. `npm run styles:check` (if present, otherwise `node scripts/check-styles.mjs`) must pass. It fails on unused classes, so delete what a page no longer uses.
- **A page row moves layout only.**
  - Words stay as they are; BP trims them.
  - Behaviour stays as it is: the same requests, the same actions, the same keyboard paths.
  - If a page's data is not enough for a tile the row lists (for example "last backup"), check whether the existing response carries it. If it does not, drop that tile and say so in the changelog. Do not add a route in a BO row.
- **Tests** live in `apps/desktop/src/test/`. For a page row:
  - update the page's existing test so it finds the new structure by role and name, not by class;
  - add one assertion that each tile shows its figure.
  - `buildingBlocks.test.tsx` covers the blocks.
- **Accessibility:**
  - tiles are a list (`role="list"`) with each figure labelled by its name;
  - a chart has a text alternative (the figures as a visually hidden table or an `aria-label` sentence);
  - the section list of a settings page is a `nav` with `aria-current` on the open section.
- **Width check.** Each page row ends with a look at 960 px and 390 px in both themes. Write in *Try it* what to look at.

## V0.11.125 Chart blocks

- **Do:**
  - Create `components/blocks/FigureTiles.tsx` (from `Tile` and the tile rows of `DashboardOverview.tsx` and `OverviewSection.tsx`).
  - Create `components/blocks/DonutCard.tsx` (from `Donut`, `EmptyDonut` and `BreakdownDonut`, merged into one with a `rows` and `selected` API).
  - Create `components/blocks/TrendCard.tsx` (from `EvidenceChart`).
  - Create `components/blocks/PeriodMenu.tsx` (the 7, 30 and 90 days menu V0.11.90 added).
  - Keep `percentText`, `slicePath` and `barPath` exported from one place, `components/blocks/chartGeometry.ts`, and re-export from the old file until callers move.
- **Watch:** this is a pure refactor. The dashboard, the workspace Overview and the organization Overview must render identical markup apart from wrapper elements. Snapshot the three before you change them, with `container.innerHTML` in a temporary test, and compare.
- **Docs:** add the three blocks to DESIGN.md › Building blocks, each with when to use it.

## V0.11.126 Page header

- **Do:** extend `PageHeader` with `scope` and `period` slots on the right and the "no rule under it" style. Move the dashboard, the workspace and organization Overviews and the Organizations page onto it.
- **Watch:** `PageHeader` is already used in 10 files. Keep its props backwards compatible.

## V0.11.127 Settings panel

- **Do:**
  - Create `components/blocks/SettingsPanel.tsx`: title (through `PanelHeading`), one line, the body, a footer with actions on the right, and `variant="danger"`.
  - Create `components/blocks/SectionedSettings.tsx`: a left `nav` of sections and the open section on the right, its key in the address (`?section=`).
  - Move `WorkspaceCustomization.tsx`, `AiSettingsGroup.tsx` and `web/workspace/DangerZone.tsx` onto them.
- **Watch:** saving stays per panel. Do not merge forms.

## V0.11.128 Card skeletons

- **Do:**
  - Add `SkeletonTiles` and `SkeletonChart` to `skeleton.tsx`.
  - Find page bodies that show `LoadingState` (12 files) or a centred `Spinner` while their first request runs, and give each a skeleton of its layout.
  - Leave spinners inside buttons (`busy`).
- **Tests:** in `buildingBlocks.test.tsx`, a skeleton announces its label once.

## V0.11.129 Table

- **Do:** add `components/blocks/DataTable.tsx` over `ui/table.tsx`:
  - columns with optional sort;
  - a sticky header;
  - row hover;
  - an actions column on the right through an `ActionMenu`;
  - an empty row with an `EmptyState`;
  - `Pagination`.
  - Move `web/system/Users.tsx` onto it as the first user.

## V0.11.130 to V0.11.150, page by page

| Row | Files to change | Notes |
|---|---|---|
| V0.11.130 Workspace Settings | `web/workspace/SettingsSection.tsx`, the panels it renders (`components/AiSettingsGroup.tsx`, `AiPolicySettings.tsx`, `WorkspaceAccessPolicy.tsx`, `WorkspaceGuests.tsx`, `ConnectorsPanel.tsx`, `WorkspaceExportSettings.tsx`, `WorkspaceImport.tsx`, `WorkspaceTrashSettings.tsx`, `UpkeepSetting.tsx`, `web/settings/*`, `DangerZone.tsx`) | Sections: General, Access, AI and CAIRN, Connections, Data, Danger zone. Map every panel to one section in the changelog, and keep its permission checks |
| V0.11.131 File page | `web/ArtifactDetail.tsx`, `components/DocumentViewer.tsx`, `components/ArtifactVersionsPanel.tsx`, `web/TaskReferences.tsx` | Tiles from fields already in the detail response: kind, size, passages, cited by, last change |
| V0.11.132 Memory card page | `web/MemoryCardDetail.tsx`, `components/MemoryHistoryPanel.tsx`, `MemoryApprovalPanel.tsx`, `MemoryChangesPanel.tsx` | Approval keeps its own panel; the history goes in a card |
| V0.11.133 Task page | `web/TaskPage.tsx`, `TaskDiscussion.tsx`, `TaskRelations.tsx`, `TaskReferences.tsx` | The edit-conflict panel of V0.11.9 must still show beside the task |
| V0.11.134 Project page | `web/ProjectPage.tsx`, `ProjectBrief.tsx`, `ProjectMilestones.tsx`, `ProjectUpdates.tsx` | The weekly trend uses `TrendCard` with counts of tasks whose state category became *done* per week, from the task list the page already loads. If the page does not load the tasks, use the milestone counts and drop the trend; say so |
| V0.11.135 Repository page | `web/repositories/RepositoryPage.tsx`, `RepositorySettings.tsx`, `components/LanguageChart.tsx` | The language chart becomes a `DonutCard` |
| V0.11.136 Knowledge map | `web/map/KnowledgeMapPanel.tsx`, `SelectionPanel.tsx`, `Coverage.tsx`, `EdgeTable.tsx` | The graph keeps its keyboard navigation (`RelationGraph.tsx`); test it |
| V0.11.137 CAIRN page | `web/CairnPage.tsx`, `components/AssistantPanel.tsx` (934 lines: only its layout wrappers) | The inbox stays pinned first (V0.11.29); the thread keeps *Jump to latest* (V0.11.54) |
| V0.11.138 CAIRN administration | `web/CairnAdminArea.tsx`, `web/cairn-admin/*.tsx`, `UsagePanel.tsx` | Usage: `DonutCard` by kind and `TrendCard` of tokens by day, from what `UsagePanel` already receives |
| V0.11.139 System overview | `web/system/Overview.tsx` | Tiles only from the overview response; a missing figure is left out |
| V0.11.140 System lists | `web/system/Users.tsx`, `Jobs.tsx`, `Logs.tsx`, `Audit.tsx` | Filters in the header; their state in the address so a reload keeps them |
| V0.11.141 Backups and maintenance | `web/system/Backups.tsx`, `Maintenance.tsx` | Restore keeps its typed confirmation |
| V0.11.142 System settings | `web/system/Settings.tsx`, `SettingControl.tsx` | Sections follow the groups of DEVELOPMENT_COMMANDS |
| V0.11.143 Organization settings | `web/Organization.tsx`, `OrganizationPage.tsx`, `components/OrganizationTemplatesPanel.tsx`, `IdentitySettings.tsx`, `web/cairn-admin/OrganizationCairnPanel.tsx` | |
| V0.11.144 Profile | `web/Profile.tsx`, `components/TwoStepPanel.tsx`, `SessionsPanel.tsx`, `ApiTokensPanel.tsx`, `PersonalMemoryPanel.tsx`, `CairnPreferencesPanel.tsx`, `LinkedProviderPanel.tsx` | Each section has its own address; the user menu links to them |
| V0.11.145 Notifications and mentions | `web/Notifications.tsx`, `Mentions.tsx`, `components/NotificationsMenu.tsx` | Unread in a heavier weight, not a colour |
| V0.11.146 Review and health | `components/ReviewQueuePanel.tsx`, `WorkspaceHealthPanel.tsx` | Count tiles act as filters (buttons with `aria-pressed`) |
| V0.11.147 Sign-in pages | `web/AuthCanvas.tsx`, `components/AuthFrame.tsx`, `ProviderSignIn.tsx`, `PasswordResetPage.tsx`, `InvitePage.tsx`, `VerifyEmailPage.tsx`, `TwoStepEnrolment.tsx` | No decoration behind the card; one heading and one line |
| V0.11.148 Dialogs and palette | `components/ui/dialog.tsx`, `confirm-dialog.tsx`, `TypeToConfirmDialog.tsx`, `web/CommandPalette.tsx`, `SearchHitCard.tsx` | Three widths: `sm` 420, `md` 560, `lg` 760 px. Every dialog picks one |
| V0.11.149 Empty states | every `EmptyState` caller | Make `description` optional and drop it where the title says enough. BP's words check will count what is left |
| V0.11.150 Narrow screens and themes | `styles/13-narrow-screens.css` and the pages of this track | Fix only overflow, clipping and contrast; record each fix in the page inventory |
