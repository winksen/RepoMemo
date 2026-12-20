# Walkthrough of the UX block (V0.11.328 to V0.11.480)

> **Date:** 2026-12-20 · **Code:** V0.11.480 · **Row:** V0.11.417 of the [UX plan](../plans/2026-12-14-0.11-ux.md) · **For:** the maintainer, by hand

The sheet is prepared; **no line in it has been walked**. Look at each screen at 400, 1280 and 1920 px, in light and dark, and
tick the *done when* of its rows. A row you have seen work becomes ✅ in [RELEASES_0.11](../RELEASES_0.11.md); one that does not
becomes a new row.

## 1. Screens

| Screen | 400 light | 400 dark | 1280 light | 1280 dark | 1920 light | 1920 dark |
|---|---|---|---|---|---|---|
| Sign in | | | | | | |
| Organizations | | | | | | |
| Organization | | | | | | |
| Dashboard | | | | | | |
| Workspace overview | | | | | | |
| Evidence | | | | | | |
| Documents | | | | | | |
| Repositories | | | | | | |
| File page | | | | | | |
| Memory | | | | | | |
| Memory card | | | | | | |
| Decisions | | | | | | |
| Map | | | | | | |
| Review | | | | | | |
| Tasks (list) | | | | | | |
| Tasks (board) | | | | | | |
| Task page | | | | | | |
| Projects | | | | | | |
| Project page | | | | | | |
| Health | | | | | | |
| Retrieval | | | | | | |
| People | | | | | | |
| Workspace settings | | | | | | |
| Organization administration | | | | | | |
| CAIRN page and floating chat | | | | | | |
| CAIRN administration | | | | | | |
| System | | | | | | |
| Profile | | | | | | |

## 2. Rows

| Row | Area | Done when | Status | Seen |
|---|---|---|---|---|
| V0.11.328 | Every page has a width | On a 2560 px window no form field or paragraph is wider than its token, and lists still use the whole page | 🧪 2026-12-14 | |
| V0.11.329 | Long names never push the layout | A 200-character file name, an unbroken URL and a long e-mail fit their row on every list and page at 400 and 1280 px | 🧪 2026-12-14 | |
| V0.11.330 | Nothing hides under the CAIRN button | Scrolled to the end, no row, pagination or save button of any page is under the button | 🧪 2026-12-14 | |
| V0.11.331 | Toolbar block | No toolbar built on it overflows its panel between 400 and 2560 px, and DESIGN.md lists it | 🧪 2026-12-14 | |
| V0.11.332 | Filters block | A list with eight filters shows one button and its chips, and removing a chip refreshes the list | 🧪 2026-12-14 | |
| V0.11.333 | Detail page block | DESIGN.md lists it and the block's test shows both columns and the stacked order | 🧪 2026-12-14 | |
| V0.11.334 | Properties block | DESIGN.md lists it, and a value with a menu is reachable and changeable by keyboard | 🧪 2026-12-14 | |
| V0.11.335 | Disclosure block | DESIGN.md lists it, and an opened section is still open after a reload | 🧪 2026-12-14 | |
| V0.11.336 | Tabs block | DESIGN.md lists it, and the workspace tab row uses it with no visible change | 🧪 2026-12-14 | |
| V0.11.337 | Save bar | Changing one setting at the top of a long form shows Save without scrolling, and Discard restores the values | 🧪 2026-12-14 | |
| V0.11.338 | Inputs with units and short fields | No number field in settings is wider than 200 px, and each says its unit | 🧪 2026-12-14 | |
| V0.11.339 | The style check guards the fit | The check fails on a sample of each and passes on main | 🧪 2026-12-14 | |
| V0.11.340 | Workspace sections in six groups | The row shows every group at 1280 px with no *More*, and every old address opens the same section | 🧪 2026-12-14 | |
| V0.11.341 | A group's sections under its tab | Every section is two clicks or fewer from any other, and the count shows on both | 🧪 2026-12-14 | |
| V0.11.342 | Templates follow the groups | `npm run templates:check` passes and a renamed section shows its name inside its group | 🧪 2026-12-14 | |
| V0.11.343 | Breadcrumbs on detail pages | Each crumb opens its page, and the last one is the current page | 🧪 2026-12-14 | |
| V0.11.344 | A rail for many workspaces | With 40 workspaces in 4 organizations, one is found by typing two letters | 🧪 2026-12-14 | |
| V0.11.345 | The palette opens on recent places | Ctrl K then Enter reopens the previous page | 🧪 2026-12-14 | |
| V0.11.346 | Every settings area says its scope | From any settings area the four others are one click away | 🧪 2026-12-14 | |
| V0.11.347 | AI settings say where a value comes from | A workspace that inherits its model names the organization and opens its AI section in one click | 🧪 2026-12-14 | |
| V0.11.348 | A header that fits narrow windows | At 400 px the header is one line and every action is reachable | 🧪 2026-12-14 | |
| V0.11.349 | Grouped settings sections | A link to a subsection opens it, and an old link opens its group | 🧪 2026-12-14 | |
| V0.11.350 | Workspace settings, one subject at a time | No workspace settings screen shows two unrelated panels | 🧪 2026-12-14 | |
| V0.11.351 | The template has its own panel | The look panel holds name, description, icon and colour only | 🧪 2026-12-14 | |
| V0.11.352 | Organization administration regrouped | Members fit at 1000 px with their actions in a menu | 🧪 2026-12-14 | |
| V0.11.353 | Profile regrouped | Each profile screen holds one subject, and sessions and tokens sort by date | 🧪 2026-12-14 | |
| V0.11.354 | System settings are searchable | Typing "mail" shows only the mail settings | 🧪 2026-12-14 | |
| V0.11.355 | CAIRN administration in task order | A new installation opens on Setup, and routines are found under their own name | 🧪 2026-12-14 | |
| V0.11.356 | Sign-in settings by provider | At most five fields show before *Advanced* is opened | 🧪 2026-12-14 | |
| V0.11.357 | Mail settings in two parts | A test mail can be sent without scrolling | 🧪 2026-12-14 | |
| V0.11.358 | CAIRN models as a table | The models section fits at 1000 px, and editing a model opens it alone | 🧪 2026-12-14 | |
| V0.11.359 | Limits read as a sentence | Every limit says its unit and its rule in words | 🧪 2026-12-14 | |
| V0.11.360 | Tasks toolbar | The toolbar is one line at 1280 px | 🧪 2026-12-14 | |
| V0.11.361 | Task rows without three dropdowns | A task row fits at 1000 px and its three values still change from the row | 🧪 2026-12-14 | |
| V0.11.362 | A board that fits | A board of eight states scrolls inside its panel, not the page | 🧪 2026-12-14 | |
| V0.11.363 | One selection bar | Selecting tasks or files shows the same bar | 🧪 2026-12-14 | |
| V0.11.364 | Evidence toolbar | The toolbar is one line at 1280 px | 🧪 2026-12-14 | |
| V0.11.365 | Evidence cards of one height | A grid of mixed names lines up, and the list sorts by name, size and date | 🧪 2026-12-14 | |
| V0.11.366 | Retrieval filters out of sight | Results start under one line of controls (D3) | 🧪 2026-12-14 | |
| V0.11.367 | Retrieval in two columns | The first result is visible without scrolling at 1280 by 800 px | 🧪 2026-12-14 | |
| V0.11.368 | Memory list | Memory and evidence lists have the same controls in the same places | 🧪 2026-12-14 | |
| V0.11.369 | Decisions and glossary lists | Both lists sort, filter and open an item alike | 🧪 2026-12-14 | |
| V0.11.370 | Projects list | Projects sort by target date | 🧪 2026-12-14 | |
| V0.11.371 | People and activity apart | Each tab holds one subject | 🧪 2026-12-14 | |
| V0.11.372 | System users | Users fit at 1000 px | 🧪 2026-12-14 | |
| V0.11.373 | One log viewer | The three pages filter and open entries alike | 🧪 2026-12-14 | |
| V0.11.374 | Banners become toasts and empty states | `FeedbackNotice` is used nowhere, and a failed load can be retried in place | 🧪 2026-12-14 | |
| V0.11.375 | Empty lists say what to do | No list is blank, and a no-match list clears its filters in one click | 🧪 2026-12-14 | |
| V0.11.376 | File page in two columns | The preview is the largest thing on the page at 1280 px | 🧪 2026-12-14 | |
| V0.11.377 | File page tabs | The file page has no `<dialog>`, and each tab has its address | 🧪 2026-12-14 | |
| V0.11.378 | Task page in two columns | Every property changes from the side column without scrolling | 🧪 2026-12-14 | |
| V0.11.379 | Task page actions in one menu | The task header is one line at 1280 px | 🧪 2026-12-14 | |
| V0.11.380 | Project page in two columns | The project's state is visible on every tab | 🧪 2026-12-14 | |
| V0.11.381 | Memory card page in two columns | The card's text and its state are both visible at 1280 by 800 px | 🧪 2026-12-14 | |
| V0.11.382 | Repository page in two columns | Sync is one click from the repository page | 🧪 2026-12-14 | |
| V0.11.383 | Organization page header | The organization page's header matches the workspace page's | 🧪 2026-12-14 | |
| V0.11.384 | Chats by date | A chat from last week is found by its title in two keystrokes | 🧪 2026-12-14 | |
| V0.11.385 | Answers at reading width | A wide table in an answer never scrolls the chat sideways | 🧪 2026-12-14 | |
| V0.11.386 | Sources as numbered chips | An answer with ten sources takes one line for them | 🧪 2026-12-14 | |
| V0.11.387 | Long tool output folds | A long tool result takes six lines until opened | 🧪 2026-12-14 | |
| V0.11.388 | One chat header | The chat header is one line at 1280 px and in the floating chat | 🧪 2026-12-14 | |
| V0.11.389 | A floating chat that fits the window | At 400 by 700 px the message box and the last answer are both visible | 🧪 2026-12-14 | |
| V0.11.390 | Dialogs scroll inside | On a 700 px high window every dialog's buttons are visible | 🧪 2026-12-14 | |
| V0.11.391 | A new workspace in steps | Each step fits without scrolling at 1280 by 800 px | 🧪 2026-12-14 | |
| V0.11.392 | Linking a repository in steps | At most four fields show on any step | 🧪 2026-12-14 | |
| V0.11.393 | A recurring task reads as a sentence | The form shows at most five fields before *More options* | 🧪 2026-12-14 | |
| V0.11.394 | Optional fields marked, labels kept | No field is labelled only by its placeholder | 🧪 2026-12-14 | |
| V0.11.395 | The danger zone as rows | Every danger zone has the same rows | 🧪 2026-12-14 | |
| V0.11.396 | The dashboard leads with your work | What is due today is the first thing on the dashboard | 🧪 2026-12-14 | |
| V0.11.397 | The overview leads with what needs attention | A failed file shows at the top of the overview with its fix | 🧪 2026-12-14 | |
| V0.11.398 | The onboarding checklist folds | A dismissed checklist stays gone after a reload | 🧪 2026-12-14 | |
| V0.11.399 | Each health problem has one fix | Every problem can be fixed or opened from its row | 🧪 2026-12-14 | |
| V0.11.400 | Icon buttons and tooltips | No `title` attribute explains a control | 🧪 2026-12-14 | |
| V0.11.401 | Buttons say what they do | No button reads OK, Submit or Yes | 🧪 2026-12-14 | |
| V0.11.402 | Sentence case everywhere | No title-cased label remains outside product names | 🧪 2026-12-14 | |
| V0.11.403 | Spacing from tokens | The check passes and refuses a new raw spacing | 🧪 2026-12-14 | |
| V0.11.404 | One hover and one selected state | Rows of tasks, files, members and chats react alike | 🧪 2026-12-14 | |
| V0.11.405 | States through Badge | No pill class outside `Badge` remains | 🧪 2026-12-14 | |
| V0.11.406 | Dates, sizes and numbers in one format | No page formats a date or a size of its own | 🧪 2026-12-14 | |
| V0.11.407 | Missing ids answer 404 | A request for an id that does not exist answers 404 on every route, never 500 | 🧪 2026-12-15 | |
| V0.11.408 | Forbidden, not bad request, on workspace creation | A member, viewer or outsider creating a workspace gets 403 with the reason | 🧪 2026-12-15 | |
| V0.11.409 | Limited tokens cannot list members | A workspace-limited token gets 403 on the member list and still reads its workspaces | 🧪 2026-12-15 | |
| V0.11.410 | Titles refuse control characters | A title with a line break or BEL answers 400; ordinary and non-Latin titles still work | 🧪 2026-12-15 | |
| V0.11.411 | The System area needs an admin scope for tokens | A read or write token gets 403 on every System route and CAIRN administration; an admin token reads them; a session is unchanged | 🧪 2026-12-15 | |
| V0.11.412 | API checks and the invitation note | On a fresh server the sweep reports no server error and the matrix has no mismatch | 🧪 2026-12-15 | |
| V0.11.477 | The same shortcuts on every list (was V0.11.413) | Both keys work on tasks, evidence, memory and projects | 🧪 2026-12-20 | |
| V0.11.478 | Focus after every action (was V0.11.414) | After a deletion, focus is on the next item on every list | 🧪 2026-12-20 | |
| V0.11.479 | The guide follows the new layout (was V0.11.415) | The guide names every section where it now is | 🧪 2026-12-20 | |
| V0.11.480 | DESIGN.md layout chapter (was V0.11.416) | Each block of track BY is in DESIGN.md with its rule | 🧪 2026-12-20 | |
