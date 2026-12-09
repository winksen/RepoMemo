# Briefs: BP. Less noise (V0.11.151 to V0.11.161)

Procedure: [README](README.md). The rule: [README › The words of the product](README.md#the-words-of-the-product) and decision D8.

**What counts as noise here:**
- grey paragraphs that explain the panel (`className="shared-muted-copy"`: 245 of them, about 25 per large panel file);
- `description=` props of `PanelHeading` and `EmptyState` that restate the title;
- sparkle icons;
- pills such as "AI" or "New";
- cards inside cards;
- toasts that narrate ("Successfully saved your changes!");
- confirmations for actions that can be undone;
- grey mock charts.

**How to cut text.** Keep the one sentence a person needs *to act*: what this panel changes, or what is missing. Move the rest, word for word, into the matching section of [USER_GUIDE.md](../../../docs/USER_GUIDE.md) (or the admin guide for administration panels), and link it with *Learn more*. The link opens the guide on the repository or the docs site that `docs/README.md` names. Nothing that was true is lost: it moves.

## V0.11.151 Words rule

- **Do:**
  - Write `scripts/check-words.mjs` with its test `scripts/check-words.test.mjs`. It reads `apps/desktop/src/**/*.tsx` (not tests) and measures the literal text inside:
    - an element with `shared-muted-copy`, `rm-field-hint`, `rm-panel-heading-description`, `rm-dialog-description` or `rm-checkbox-description`;
    - a `description=` or `hint=` string prop.
  - Text over 120 characters fails.
  - It also fails on: `Successfully`, `successfully`, `!` at the end of a toast string (`showToast("…!")`), `AI-powered`, `magic`, `seamless`, `effortless`, and the `Sparkle` icon import.
  - An owed list `scripts/words-owed.json` maps `file:line` to the row that fixes it (V0.11.152 to V0.11.154). The check passes while every offender is owed.
  - Add `"words:check": "node scripts/check-words.mjs"` to `package.json` and run it in CI's web job (`.github/workflows/ci.yml`).
- **Watch:** template strings (`{...}`) are measured on their literal parts. Do not try to evaluate code.
- **Docs:** add a *Words* section to DESIGN.md with the rule and five before/after examples taken from the real offenders.

## V0.11.152 to V0.11.154 Help text

| Row | Scope (directories under `apps/desktop/src/`) |
|---|---|
| V0.11.152 workspace | `web/workspace/`, `components/Workspace*.tsx`, `components/ConnectorsPanel.tsx`, `components/AiSettingsGroup.tsx`, `AiPolicySettings.tsx`, `UpkeepSetting.tsx`, `web/settings/` |
| V0.11.153 administration | `web/cairn-admin/`, `web/system/`, `web/Organization*.tsx`, `components/OrganizationTemplatesPanel.tsx`, `IdentitySettings.tsx`, `MailSettingsPanel.tsx`, `PlatformSetup.tsx`, `SystemConsole.tsx` |
| V0.11.154 everything else | all that is left, until `words-owed.json` is empty |

- **For each offender:** keep one sentence of 120 characters or fewer, or none, and add *Learn more* when you moved text.
- **Before and after:**
  - The current text *"A routine runs a request on a schedule as its owner, with read tools only, and posts the answer in a chat of its own and tells its owner."* becomes *"Runs a request on a schedule, with read tools only."* plus *Learn more*.
  - *"Choose how this workspace looks. Everyone in the organization sees the icon and the color."* becomes *"Everyone in the organization sees the icon and colour."*
- **Watch:**
  - Security warnings that a person must read before acting stay. For example: an admin token "acts as you"; a backup key is shown once. Shorten them, do not drop them.
  - Remove the entry from `words-owed.json` in the same commit.
- **Tests:** update tests that assert on the removed sentences. Assert on the kept sentence or on the role instead.

## V0.11.155 Toasts and errors

- **Read:** `components/ui/toast.tsx` (`showToast`), `lib/api/core.ts` (how errors become messages), and the server's error codes in `apps/server/src/errors.rs`.
- **Do:**
  - Create `lib/errorText.ts`: a table from the server's `code` to one plain sentence, with the server's own message as the fallback and the request id kept (V0.11.6).
  - Route every error toast through it.
  - Shorten success toasts to the fact: *Saved*, *Moved to the trash*, *Invitation sent to ana@…*.
- **Tests:** a known code shows its sentence; an unknown one shows the server's message; the request id is still copyable.

## V0.11.156 Labels and buttons

- **Do:**
  - Labels: sentence case, a verb first (*Add member*, not *Member add* or *New*).
  - Remove the icon from a `Button` whose label already says the action, except the primary action of a page and icon-only buttons.
  - Every `IconButton` keeps an `aria-label`.
- **Watch:** keyboard shortcuts named in labels must still match the shortcut sheet (`components/ShortcutSheet.tsx`).

## V0.11.157 One mark for CAIRN

- **Do:**
  - Replace `Sparkle` imports with `CairnIcon` (`components/CairnIcon.tsx`) where the action involves CAIRN, or with nothing where the icon only decorated. Known places: `web/repositories/RepositoryPage.tsx`, `web/workspace/PeopleSection.tsx`.
  - Make one `GeneratedLabel` component reading *Written by CAIRN*, and use it wherever generated text is shown: summaries, the brief, digests later, and answers on the Overview.
- **Check:** `words:check` fails on a `Sparkle` import from now on.

## V0.11.158 No frames inside frames

- **Do:**
  - Find card classes nested in card classes. Extend `scripts/check-styles.mjs` with a rule: a selector or a JSX tree where a `*-card` or `shared-overview-*` container holds another such container fails.
  - Remove the inner border, background and shadow.
  - Keep `box-shadow` only on menus, dialogs, toasts and the floating CAIRN button.
- **Tests:** the style check's test file gets one failing and one passing case.

## V0.11.159 Say it once

- **Do:**
  - Remove headings that repeat their tab's name right under the tab bar.
  - Remove counts shown both in a tab and in the heading below it: keep the tab's count.
  - Remove `description` lines that restate the `title`.
  - Record each removal in the page inventory (`mindmap/technical/page-inventory.md`).

## V0.11.160 No placeholder charts

- **Do:** `EmptyDonut` in `DashboardOverview.tsx` (class `shared-overview-mock`) and the greyed bars of the trend draw a fake chart when there is no data. Replace both, in `DonutCard` and `TrendCard`, with an `EmptyState`: one line saying what fills the chart (*Files you add appear here*), plus the action when the reader can take it (*Add files*).
- **Tests:** a workspace with no files renders no `svg` in the Overview's chart card.

## V0.11.161 Undo over confirm

- **Read:** the uses of `ConfirmDialog` (9 files) and `showToast` with an action (V0.11.5).
- **Do:**
  - For trash, move, archive, dismiss, snooze and label removal: run the action at once and show a toast with *Undo*, which calls the inverse route that already exists.
  - Keep dialogs for deleting forever, restoring a backup, handing over, revoking a token, and anything else with no inverse.
  - List each changed action and its inverse in the changelog.
- **Watch:** a bulk action of 10 items is undone with one Undo, so the inverse must take the same selection.
