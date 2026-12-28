---
name: RepoMemo Neutral Research Canvas
description: A light, composed productivity workspace that places a local knowledge task beside its inspectable context.
colors:
  canvas: "#f2f2f2"
  surface: "#ffffff"
  surface-subtle: "#fafafa"
  ink: "#262626"
  ink-muted: "#616161"
  divider: "#e6e6e6"
  action-blue: "#1228ce"
  action-blue-soft: "#f0f3ff"
  suggestion-wash: "#f4e7d2"
typography:
  display:
    fontFamily: "Fjalla One, Arial Narrow, sans-serif"
    fontSize: "30px"
    fontWeight: 400
    lineHeight: 1.12
    letterSpacing: "-0.025em"
  body:
    fontFamily: "Plus Jakarta Sans Variable, Segoe UI, system-ui, sans-serif"
    fontSize: "14px"
    fontWeight: 400
    lineHeight: 1.55
rounded:
  control: "8px"
  plane: "12px"
sizes:
  control-height: "36px"
  control-height-touch: "40px"
  control-height-xs: "28px"
  control-height-sm: "32px"
  control-height-lg: "44px"
  control-height-xl: "48px"
  icon-button-compact: "32px"
spacing:
  compact: "8px"
  module: "16px"
  panel: "24px"
  section: "32px"
---

# Design System: RepoMemo

## Overview

**Creative North Star: "Neutral Research Canvas"**

RepoMemo is a quiet working surface for understanding local project material. It follows the practical productivity composition approved from the Rox reference: a narrow icon rail, one generous primary canvas, and a fixed contextual note. The product rejects a system-monitor dashboard; the task is always more visually important than the application's machinery.

The reader should be able to select a workspace, search or ask a question, and inspect the supporting local context without scanning colored telemetry. Provenance is represented by meaningful source names, citations, paths, and concise counts.

## Color and tone

Light mode is the product's default. The physical scene is a developer working through a project on a normal desktop display, with enough contrast for long reading and no themed ambient field. White is the working surface; a neutral grey (saturation 0, in both themes) establishes gutters and inactive controls; thin grey dividers define regions.

Blue (`--color-accent`, `hsl(233 84% 44%)`) is the only expressive color, as shipped; the green accent that older stylesheets declared is dead and gone. It denotes keyboard focus, a direct primary action, and an active tab. Green, amber, and red remain semantic exception colors only; they never brand broad regions. A warm suggestion wash may appear only behind actionable assistant recommendations, never as general decoration.

## Typography

Body text is Plus Jakarta Sans (with Segoe UI and the system sans as fallbacks) in a straightforward product-editor rhythm; page titles use the compact display face, Fjalla One. Supporting copy is 14px and deliberately spacious. Monospace is limited to file paths, identifiers, ranges, and code.

- Page title: 28–32px / display face / -0.025em.
- Panel title: 16px / 600.
- Body: 14px / 1.55, at 65–75ch where reading matters.
- Metadata: 12px / 400, neutral gray.

## Layout

Desktop uses a 64px icon rail, a flexible primary canvas, and a 400px contextual right pane. The global title bar is light, compact, and divided from content by a single hairline. The primary and contextual columns scroll independently when needed. On narrow screens, the rail becomes a horizontal icon strip and contextual panes move below the primary task.

Pages take one of three widths from tokens: **reading** (`--page-reading`, 760 px) for text, which every paragraph and every Markdown body keeps to; **form** (`--page-form`, 960 px) for settings, which the body of `SectionedSettings` and every `SettingsPanel` keep to; and **full** for lists, tables, boards and the map, which use the whole page. A page never sets a pixel width of its own. The wide layout needs a window of at least `--window-min-width` (900 px); below it the narrow layout takes over, so nothing is cut at the right edge.

The Workspace route uses the central canvas to browse and create workspaces. Its right note gives local context and one next action; it deliberately omits diagrams, pipeline meters, and repeated system totals. Search, Ask, Summary, Artifacts, Memory, and Settings retain this task-plus-context relationship.

### Layout rules

Each shape of the layout blocks (track BY of the [UX plan](mindmap/plans/2026-12-14-0.11-ux.md)); the blocks themselves are under *Building blocks*.

| Part | Do | Don't |
|---|---|---|
| Page width | Take one of the three tokens: reading, form or full | Set a pixel width on a page, or let a paragraph run the full width |
| Long names | Cut with `Truncate`, full value in its tooltip, and `min-width: 0` on the parent | Let a name or path push the page sideways |
| Toolbar | One `Toolbar`: search, filters, then view switch and actions | Write a second control row for a list |
| Filters | Keep two or three in the toolbar, the rest in `FilterMenu` with `FilterChips` | Show every filter at once |
| Detail pages | `DetailLayout` with a `PropertyList` in the side column | Build a two-column layout of your own, or a dropdown per property |
| Settings | One subject per screen in `SectionedSettings`, grouped, each panel saving itself | Stack unrelated panels, or merge forms |
| Long forms | `SaveBar` at the end; rarely changed fields in a `Disclosure` | Hide a required field, or keep a save button out of view |
| Second-level navigation | `Tabs`; what does not fit goes behind *More* | Scroll a tab row sideways |
| Room for CAIRN | Leave the bottom right corner clear for the chat button | Put a page's main action under it |

## Components

Controls (text fields, dropdowns and buttons) are 36px tall, 40px on touch screens (narrow windows), with a 2px border, softly rounded at 8px, and communicate through text and icons rather than colored blocks. They take their size from the control tokens (`--control-height`, `--control-height-touch`, and the smaller and larger steps `--control-height-xs`, `-sm`, `-lg`, `-xl` and `-chip` for toolbars, rows and chips; a button that is a row or a card takes `--row-height` or `--card-height`; also `--control-radius`, `--control-border`, `--control-padding-x`), never from a pixel value of their own. Surfaces use one faint divider or a very soft offset shadow, never both by default. Selected rows use neutral surfaces with stronger ink or a neutral boundary: every row and card, in tables, lists, menus, the rail and the chat list, takes `--row-hover` when hovered and `--row-selected` when selected or current. Never pair accent-colored text or icons with an accent-tint background on a component or button—at rest, selected, or hovered. Reserve accent backgrounds for solid primary actions and accent color for focus and restrained status signals. Logo artwork remains black, white and pure grey; do not recolor it with the accent. Suggested actions can use the reserved warm wash and a small trailing action control. Inputs are white with a subtle border and blue focus outline.

### Shared UI primitives

The web client uses shadcn's source-owned component pattern. Components live in
`apps/desktop/src/components/ui/`, remain editable in this repository, and use
Radix only for interaction behavior. There are three button treatments and one
icon shape, and no others:

- `Button variant="main"`: the single decisive action in a group.
- `Button variant="secondary"`: every other action (the default).
- `Button variant="danger"`: the decisive action of a destructive confirmation.
- `IconButton`: a button with one icon and a required label.

`Dropdown` has one accessible visual treatment for all selects: its trigger
takes the width of its content (at least 160 px) in a toolbar and fills its
field in a form; its list is at most 320 px tall and scrolls inside the window;
it opens above a dialog. `Input` and `Textarea` own all text-entry fields: a
calm neutral boundary at rest and a solid blue boundary on hover and focus.
A composite field (the note editor, the console prompt) draws that same
boundary around its parts from the control tokens. An `Input` can carry a
`prefix` (`https://`) or a `suffix` (the unit: `tokens`, `days`, `MB`) inside
its border, read with the field; a number field says its unit that way rather
than in its label, and is never wider than 200 px.
Control-state transitions use the shared ease-in-out curve; buttons never move
position on hover. A `Button` is `type="button"` unless it says `type="submit"`.
A filter that picks several values is a disclosure whose summary takes the
`rm-dropdown-trigger` class, with rows like a dropdown's. No page sets a
trigger's height, border, corner or text size. Do not introduce another button
or dropdown treatment without updating this system deliberately.

### Layers

Every `z-index` in the stylesheets is one of the layer tokens of
`styles/01-tokens-and-shared-web.css` (0, -1 and auto are the only literals),
so a menu can never open behind the thing that holds it:

| Token | Value | For |
|---|---|---|
| `--layer-raised` | 1 | a part lifted above its neighbours (table headers, map controls) |
| `--layer-sticky` | 10 | a menu attached to a control (the file type filter) |
| `--layer-float` | 20 | the assistant dock's button on narrow screens |
| `--layer-sheet` | 800 | the backdrop of the assistant sheet, and `--layer-sheet-panel` 801 for its panel |
| `--layer-overlay` | 900 | the backdrop of a dialog |
| `--layer-dialog` | 901 | dialogs |
| `--layer-popover` | 950 | dropdown lists, action menus, mention lists: above dialogs |
| `--layer-toast` | 1000 | toasts |

### Icons

Every icon next to text takes one of three sizes from `ICON_SIZE`
(`components/ui/icon.ts`): `sm` 14px in dense rows and badges, `md` 16px next to
text and inside controls, `lg` 18px in panel headings. Larger icons are
illustrations (empty states, setup steps, file and folder tiles, avatars) and
keep their own size.

### Building blocks

Shared pieces beyond the primitives, in `apps/desktop/src/components/ui/` with
their styles in `styles/14-building-blocks.css`. Use them instead of building a
page's own version, and add to this list when a new one is added.

- **`Field`** (and `FieldRow`): a label tied to its control, an optional muted
  hint and, while the field is invalid, a one-line message under it. A required
  or malformed field is marked `aria-invalid` (only its border turns red) and
  says why in that line; it is a field state, never a banner or a tinted fill.
  Server errors stay toasts. `optional` adds a muted "(optional)" after the
  label of a field that may stay empty; every field has a label, never only a
  placeholder. `width="short"` (200 px) suits a number or a port
  and `width="medium"` (360 px) a name; the default takes the row. `FieldRow`
  puts fields side by side and stacks
  them on narrow screens. See "Forms" below for when a field marks itself.
- **`Checkbox`**: a 16 px box (accent when checked), its label and an optional muted
  description, built on Radix; the label toggles it. Use it for a choice in a
  list or a form; use `Switch` for a setting that applies at once.
- **`Switch`**: an on and off setting, a 36 by 20 px track with a round thumb,
  built on Radix. Give it a `label` beside it (for example "On" or "Off"), an
  `aria-label`, or a `<label htmlFor>` tied to its `id`. It does not replace a
  `Checkbox`: use a checkbox to pick items, a switch for a state.
- **`Button` with `busy`**: while work is in progress a spinner replaces the
  button's icon, the label stays, the button is disabled and `aria-busy` is
  set. Use it on the button that started the work instead of a hand-made
  spinner. `Spinner` is the same turning ring for inline use.
- **`IconButton`**: a square button with one icon and a required `label` (its
  accessible name), 32 px (`size="sm"`, in rows and menus) or the control
  height (`md`, beside fields). `appearance="plain"` is bare until hovered;
  `pressed` marks a toggle that is on. An icon-only button is always an
  `IconButton`, never a `Button` with an `aria-label`. It is the third button
  treatment next to `main` and `secondary` (decision 18).
- **`Tooltip`**: a short neutral label (inverted greys) above a control, on
  hover and on keyboard focus, built on Radix. `IconButton` shows its `label`
  in one. Use it instead of a `title` attribute to explain a control; wrap a
  disabled control in a `span` so the tooltip can still open.
- **`Button variant="danger"`**: the solid decisive action of a destructive
  confirmation (`--color-danger` fill, white text). Use it only for the one
  button that deletes or removes something for good in a dialog's footer; the
  row button that opens that dialog stays `secondary`.
- **`ConfirmDialog` and `useConfirm`**: a question in the app's own dialog, never
  `window.confirm`. `const confirm = useConfirm(); if (!(await confirm({ title,
  description, action, danger }))) return;` resolves `true` on the decisive
  action and `false` on Cancel, Escape or a click outside. Name the action after
  what it does ("Delete", not "OK") and set `danger` when it cannot be undone.
  `ConfirmProvider` is mounted once in `SharedWebApp`.
- **`Dialog`**: the one modal: a title, an optional description, a body and a
  footer of actions, built on Radix. Its `size` is `sm` (420 px, a question),
  `md` (560 px, a small form; the default when it has a body) or `lg` (760 px,
  long content such as a version or the palette). It focuses its first writable
  field when it opens, Escape closes it, focus returns to what opened it, and
  the footer puts Cancel before the decisive action. A dialog with fields takes
  `onSubmit`, so Enter in a field runs the decisive action, and that footer
  button says `type="submit"`. Never build a modal of your own.
- **`ActionMenu`**: the "more actions" button of a row or card (`IconButton` plus
  a Radix menu); a destructive item is marked `destructive` and opens a
  confirmation rather than acting at once.
- **`Pagination`** (with `usePagedList`): a list that can pass 24 rows shows 24 a
  page, with "1–24 of 60" and previous and next buttons under it; it is hidden
  while everything fits. A filter returns the list to its first page.
- **`LoadingState`** and **`Spinner`**: a turning ring and one muted line with
  `role="status"` for something still loading. Word the label `Loading <thing>`
  (`Loading jobs`); the component adds the ellipsis. Use `Spinner` alone inside
  a button or a line of text.
- **`EmptyState`**: what a list shows when it has nothing in it: an optional
  illustration-sized icon, a title, one muted sentence and at most one action,
  centred in its panel. Say what to do next, not only that nothing is there.
- **`Badge`**: a short label for a state, role or kind. Neutral surface, border
  and grey text; a `tone` (`success`, `warning`, `danger`, `info`) only adds a
  small status dot, never a tinted fill with same-hue text. An optional `icon`
  goes before the text. Do not invent a tag or chip class.
- **`SegmentedControl`**: one choice out of a few that are all shown at once,
  as joined segments (Radix Toggle Group): sign in or create account, a view
  switch, a filter, the sheets of a workbook. Arrow keys move between the
  segments and the chosen one cannot be turned off. Options have a label, an
  optional icon and count, or only an icon with a `name`. For many options use
  a `Dropdown`.
- **`PanelHeading`**: the heading of a panel: a Phosphor icon, the title (an `h2`;
  `level={3}` for a part of a panel), an optional muted `description` at the end
  (a count or a state) and optional `actions` (buttons, a status). Panel titles
  are 16 px at most; the page title is the `PageHeader`.
- **`PageHeader`**: the one header of a page: the `breadcrumb` (drawn in the top
  bar over the content, beside the search bar, which glides aside when breadcrumbs are turned on), the title (the
  page's only `h1`, 28 to 32 px), a description of one line, `controls` and
  actions at the end. The tab bar keeps its line; no rule under the header. Every page builds its trail with `breadcrumbs()`
  (`web/breadcrumbs.ts`), which starts at the Dashboard and draws
  its steps in words only (Dashboard is a house icon), in one bar; steps that do not fit go behind
  a "…" menu (`components/ui/breadcrumb-trail.tsx`). Breadcrumbs are off until a
  person turns them on in the account menu (`lib/breadcrumbSetting.ts`). A panel inside a page
  uses `PanelHeading`.
- **`DetailLayout`**: the shape of every detail page (a file, a task, a
  project): its `PageHeader`, the content in a main column and the
  properties in a 320 px side column (`aside`). Under 1000 px the side column
  moves above the content; in reading order it comes after it. A detail page
  writes no column layout of its own.
- **`PropertyList`**: the label and value rows of a side column (state,
  owner, dates, path, size). A property with `options` and `onChange` is a
  button that opens a menu of its choices, by mouse or keyboard (Enter, the
  arrows, Escape); without them it is plain text. Use it in the side column
  of `DetailLayout` instead of a dropdown per property. Its menu is
  `ValueMenu`, which a list row uses for a value it can change in place (a
  task's state, assignee and priority) instead of a full dropdown.
- **`Disclosure`**: a part of a form or page closed by default (*Advanced*,
  *More options*) behind a toggle with a turning caret. Opening it is kept for
  the signed-in person under its `id`, so it is still open after a reload.
  Put rarely changed settings in it, never a required field.
- **`Table`** (and the `rm-table` styles): the one look for a data table: a box
  that scrolls sideways on narrow screens, a header that stays in view past
  640 px, a hover on each row and numbers (`className="rm-table-number"`)
  right-aligned in tabular figures. Use `<Table>` around a `<thead>` and a
  `<tbody>`; do not style a table of your own.
- **`Combobox`**: chooses one item out of many by typing part of its name (a
  Radix Popover with a search field and a list of matches; arrow keys move,
  Enter chooses, Escape closes). It looks like a `Dropdown`. Use a `Dropdown` for
  a handful of options and a `Combobox` where scrolling the whole list would be
  slow: files, people, tasks.
- **`FilePicker`**: the one box for choosing files: an upload icon, a title
  (what to choose, then what was chosen), one muted line and *Browse*. The
  native input covers it, so a click, the keyboard and a dropped file work. A
  hidden input behind a `Button` ("New version", "Change picture", attach in
  the chat) is the other way; never show a bare file input.
- **`Toolbar`**: the controls above a list in one order: `search` (a
  `SearchField`) at the start, the filters as its children, then `end` (the
  view switch and actions) held at the end of the row, all with one gap. On a
  narrow panel it wraps onto a second line, never overflows. A list writes no
  toolbar row of its own.
- **`FilterMenu`** and **`FilterChips`**: a list keeps two or three filters
  in its `Toolbar`; the rest go into `FilterMenu`, a *Filters* button with
  the number that are on, opening a popover of fields. `FilterChips`, under
  the toolbar, shows each filter that is on as a chip that turns it off, and
  *Clear all*. Do not show a row of every filter at once.
- **`SelectionBar`**: what can be done to the items selected in a list: *n
  selected*, the actions and *Clear*, in place of the list's toolbar while
  something is selected. Tasks and evidence use it; a list writes no bulk bar
  of its own.
- **`Truncate`**: a name that may be too long for its row (a file, a path, an
  address) on one line, cut with an ellipsis, with the full text in a
  `Tooltip`. Its parent lets it shrink (`min-width: 0`). Elsewhere a long word
  breaks rather than widen its box, so nothing pushes a page sideways.
- **`SearchField`**: the text field for filtering a list: a search icon, a clear
  button once there is text and Escape to clear it. Use it for a filter that
  narrows a list as you type; a search that needs a button to run stays a
  `Field` with an `Input`.
- **`CopyButton`**: copies a value to the clipboard. The icon becomes a check
  (and the word "Copied") for two seconds; if the browser refuses, a toast says
  so and the text is left to copy by hand. Icon-only by default (give it a
  `label`), or a button with a word through `text`. Every copy action uses it.
- **`Time`**: a moment as a relative time ("3h ago") in a `<time>` element,
  with the exact date and time in a tooltip. Dates and sizes in text come from
  `web/format.ts` (`formatDate`, `formatTime`, `formatBytes`, `formatDuration`),
  never from a local function.
- **`FigureTiles`** (in `components/blocks/`): the row of counts at the top of a
  dashboard or an Overview: an icon, a name and a number, a skeleton while a
  number is not known. Pass the tiles as data; do not write the `dl` by hand.
- **`DonutCard`**: how a whole divides between its parts, as a ring with its
  list. Choosing a part brings its slice forward; a row that gathers the small
  ones opens a menu of what is in it. With nothing to divide a greyed ring
  stands in. The geometry (`slicePath`, `barPath`) is in `chartGeometry.ts`.
- **`TrendCard`**: each day of a period as a bar beside the same day of the
  period before, with the change between the two. Pair it with **`PeriodMenu`**,
  the one menu that chooses 7, 30 or 90 days.
- **`SaveBar`**: the bar held at the foot of a long form while it has
  changes: *n unsaved changes*, *Discard* and *Save changes*. It guards the
  page through `useUnsavedChanges`, so leaving with changes asks first, and
  shows nothing while there are none. Put it last in the form's page; a
  short form keeps its own Save button.
- **`DangerRow`**: one action of a danger zone: its title, one line of what it
  does, and its button at the end, which opens a confirmation (typing the name
  for what removes a workspace). Every destructive action of a settings area
  is one of these rows.
- **`SettingsPanel`**: one group of settings: its title with an icon (through
  `PanelHeading`), one line, the body and a `footer` of actions on the right.
  `variant="danger"` is for what changes or removes things for everyone: only the
  heading icon turns red. Saving stays per panel; do not merge forms.
- **`Tabs`** (in `components/blocks/`): a row of tabs with the line under the
  open one sliding from tab to tab. Tabs that do not fit go behind *More*
  (with `more`, which is always there). The workspace row uses it; tabs inside a page keep the open tab in
  the address with `useAddressTab` (`?tab=`). A page writes no tab row of its
  own.
- **`InheritedFrom`** (in `components/`): a setting a workspace takes from its
  organization says so in one line ("From your organization: Acme · default
  model …") with a link to where it is set, instead of repeating the field.
- **`SectionedSettings`**: a list of sections at the left and the open one at
  the right, its key in the address (`?section=`) so a link opens it. Sections
  with a `group` sit under its heading, one subject per section, keyed
  `group.subject` (`?section=connections.webhooks`); an old key that names a
  group opens its first section. The list has the grey border of an
  organization card; the open section sits on a grey panel
  (`--color-surface-3`), as does each settings group of a tabbed System or
  CAIRN page, and a panel inside a panel draws no second one.
- **Skeletons** (`ui/skeleton.tsx`): while a page body or a panel loads its first
  request it shows the shape of what is coming (`SkeletonTiles`, `SkeletonChart`,
  `SkeletonList`, `SkeletonCards`, `PageSkeleton`), never a centred spinner. Each
  says what loads once, as a `status`. A spinner stays inside a button (`busy`).
- **`DataTable`** (over `Table`): a list of records as columns, with optional sort
  (a column with `compare` gets a header button and `aria-sort`), a sticky header,
  row hover, an actions column on the right through `ActionMenu`, an `EmptyState`
  in place of the rows and `Pagination`. Rows arrive already filtered; filters
  live in the page header or a toolbar above. New data tables use it.
- **`FilterTiles`**: count tiles that filter the list under them. Each is a button
  with `aria-pressed`; the one pressed is told apart by a stronger border and a
  heavier figure, never a colour, and pressing it again shows everything. Use it
  where a summary of counts and a list of the same things sit together (the review
  queue, workspace health).
- **Option list** (`rm-option-list` with `rm-option` rows): the rows of any list
  you pick from by keyboard or mouse: the command palette, mention suggestions,
  the folder picker and the chat list. One row height (the control height), one
  highlight for hover and for the active row (`aria-selected`, `aria-pressed` or
  `aria-current`), one focus ring. `rm-option-text` stacks a title over a small
  line; `rm-option-row` holds an option next to a menu button.

### Notifications

Errors and success confirmations are toasts, never inline banners. They stack at
the bottom right, dismiss themselves after a few seconds (errors stay longer),
pause while hovered, and can be closed manually. Use `showToast` or `<Toast>`
from `components/ui/toast.tsx`. A toast is a solid fill in its status color
(red error, green success, amber warning, blue info) with white text and a
white icon, and no border. This is the one place a colored fill is used for
status; it still never pairs tinted fills with same-hue text.

Every change confirms itself: a mutation ends in a success toast ("Comment
added.") or in a change the person can see (a card moved to another column, a
secret dialog opening), and a failure in an error toast. Do not add a toast for
the start of work that announces its own end, such as a repository sync.

### Forms

- **Marking mistakes.** A control inside a `Field` that the browser refuses on
  submit (`required`, `type="email"` or `"url"`, `minLength`, a range) marks
  itself: `aria-invalid`, a one-line message under it ("Title is required.",
  "Enter a value from 1 to 65535."), focus on the first one, and it clears as
  soon as the value is valid. Nothing is sent while a field is refused. A rule
  only the page knows is passed as `invalid` and `message`. API errors are
  toasts, never a message under a field.
- **Sending.** Enter in a single-line field submits its form; Ctrl+Enter
  (Cmd+Enter on macOS) submits from a `Textarea` and from the note editor, and a
  muted hint under the field says so (`submitHint()`). A button that sends is
  the form's one `type="submit"` button and shows `busy` while it works.
- **Unsaved changes.** A form that holds work (System settings, a note being
  written, a memory card being edited, a new workspace name) asks "Discard
  unsaved changes?" through `useConfirm` before the page changes, and the browser
  warns before the tab closes (`useUnsavedChanges`). A draft that the page
  keeps while someone moves between sections of a workspace does not ask.
- **Focus.** After a dialog closes, focus is on the control that opened it; after
  a deletion it moves to the next item, else the previous one, else the heading
  of the list. A button disabled while its work runs has focus again when it is
  enabled. After a move to another page it is at the start of the page.

### No tinted neutrals

Backgrounds, borders and body text are true neutral greys (saturation 0) in both
themes. Do not give surfaces and text a shared hue (blue-grey, green-grey and so
on) and do not pair a color-tinted background with same-hue text; it reads as
generic AI-generated styling. Color appears only as the single accent and the
semantic status colors, used sparingly and never as a tinted fill with matching
text.

This applies to hover and focus states too. When asked to change one property of
a state (for example a danger hover border), change only that property; never add
a tinted background or recolor the text to match.

## Words

Words are the heaviest part of a page, so they are kept short (decision D8). A help line (`shared-muted-copy`, a field `hint`, a dialog or panel `description`) is **at most 120 characters** and says only what a person needs to act: what the panel changes, or what is missing. The rest moves, word for word, into the guide, behind a *Learn more* link. `npm run words:check` measures it; what is still over is listed in `scripts/words-owed.json` with the row that fixes it, and the list only shrinks.

A toast says the fact, never that it went well: no "Successfully", no "!". Product copy has no "AI-powered", "magic", "seamless" or "effortless", and no sparkle icon: CAIRN has its own mark.

Before and after, taken from the real offenders:

| Before | After |
|---|---|
| A routine runs a request on a schedule as its owner, with read tools only, and posts the answer in a chat of its own and tells its owner. | Runs a request on a schedule, with read tools only. *Learn more* |
| Choose how this workspace looks. Everyone in the organization sees the icon and the color. | Everyone in the organization sees the icon and colour. |
| Successfully saved your changes! | Saved |
| Bring in a workspace exported from RepoMemo as a new workspace, with its files, memory and tasks, as a copy. | Imports an exported workspace as a copy. *Learn more* |
| `<Sparkle />` before a button that asks CAIRN | the CAIRN mark, or nothing |

## Frames

A card holds rows, not other cards: a `*-card` or `shared-overview-*` container inside another draws no border, background or shadow of its own (`npm run styles:check` fails a nested card selector). `box-shadow` belongs to what floats: menus, popovers, dialogs, toasts and the floating CAIRN button.

## Do's and don'ts

- Do make the primary task the largest, brightest surface.
- Do expose local evidence in a calm companion pane instead of permanent telemetry.
- Do reserve blue for action, current state, and focus.
- Do use a building block above before writing a page's own heading, tag, tab, loading line, empty line, dialog or confirmation.
- Do take sizes, colours and layers from the tokens; `npm run styles:check` refuses a new bare element style, raw colour, raw layer or raw control height.
- Do take every gap, margin and padding from the spacing tokens (`--space-2` to `--space-128`, named by their size in pixels; a value between two steps takes the nearer one); `styles:check` refuses a new raw spacing value.
- Don't push a page sideways: no `width` or `min-width` over 480 px (a page keeps to a width token as its `max-width`), and no `white-space: nowrap` without an ellipsis or a scroll; `styles:check` refuses both.
- Don't make the dark theme the default, and don't use grids, terminal motifs, traced diagrams, or dashboard metric strips as the default experience.
- Don't repeat workspace state in a graph, metrics row, and readiness tracker.
- Don't use all-caps technical labels or monospace as ordinary interface copy.

## Problems while using the app

One screen, `ErrorScreen`: a large drawing, a title, one or two sentences and the buttons, in place of the page. It covers no network, a server that does not answer, an ended session, a page file that will not load and a crash. A crash inside one panel stays small.
