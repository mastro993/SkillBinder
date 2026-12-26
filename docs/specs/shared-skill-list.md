# One skill list for Library and the place pages

ADR: [0042](../adr/0042-library-and-place-pages-share-one-skill-list.md), which partly supersedes [0036](../adr/0036-pages-list-their-found-and-ignored-skills.md) and the [scoped-pages](../design/scoped-pages/README.md) list-only rule; builds on [0007](../adr/0007-pages-list-active-skills.md) and [0041](../adr/0041-library-lists-plugin-skills-which-stay-their-plugins.md). Design: [docs/design/shared-skill-list](../design/shared-skill-list/README.md), rules in [decisions.md](../design/shared-skill-list/decisions.md) (L1–L7, A1–A5). Glossary: place page ([domain-app.md](../agents/domain-app.md)).

## Problem

Library, a workspace's page, an agent's page, and Universal's page answer one question: which skills, and where are they on? Their rows are already shared (`SkillItem` and `RowEnd` in `crates/ui/src/native_view/library_items.rs`), but everything around the rows is built twice:

- **Frame:** Library uses `toolbar_page`; the place pages use `scoped_page`, and the whole page scrolls.
- **Toolbar:** `library_toolbar` on Library; a 220-point search and `found_tools` on the place pages.
- **List:** `skill_list` or a grid on Library; `page_list` on the place pages.
- **Empty state:** `empty_results` with Clear filters on Library; "No skills match '<query>'" on the place pages.
- **Derivation:** `library_skills` and `filter_counts` on Library; `workspace_skills`, `agent_skills`, `found_here`, and `matching` on the place pages.

Every change to the list is made twice, and the next one, #253's plugin skills on Library and on agent pages, would be too. To the user, the pages read as different apps.

## Outcome

Library and every place page share the same frame, toolbar, list, grid, and empty state, and each page offers only what makes sense where it is. We know it works when:

- on a workspace's page, the user picks Not in library, switches to Grid, opens Claude Code, and still sees Not in library in a grid;
- the user imports from Add skill's menu;
- adding #253's plugin row touches one list instead of two.

## Scope

In:
- Library, workspace, agent, and Universal pages on one skill list.
- The place pages gain the status segments, the Updates chip, List and Grid, and Clear filters.
- Add skill's menu on the place pages, and the workspace row's trigger without its text label.
- A narrow window folds the segments into a menu button, on every page.

Out:
- Explore, the Import skills dialog, the Add skill picker, and Settings.
- What each page lists (ADR 0007, 0036, 0041), the remove-and-Undo flow, import and ignore rules.
- Found skills in Library (ADR 0036: Scan for skills stays the one prompt to import).
- Library's placement popover, folder tabs, and segments, apart from the fold.
- Sidebar counts.

## Behavior

Decisions:

1. **D1 (L1):** every page that lists skills uses one skill list, configured by a profile for that page.
2. **D2 (L2):** the place pages gain the Updates chip, a status filter, List and Grid, and "No skills match" with Clear filters. This reverses ADR 0036's rejected filter and scoped-pages' list-only rule.
3. **D3 (L3):** a workspace row shows where the skill is on with Library's avatar-stack trigger and chevron, which opens a menu of only that workspace's agents. Delete stays.
4. **D4 (L4):** a place page's segments are All · On here · Not in library · Ignored, with counts.
5. **D5 (L5):** List or Grid is one choice for every page, kept across launches. The place pages share one filter for the session, which carries from page to page. Library keeps its own.
6. **D6 (L6):** a row on an agent's or Universal's page ends with Delete only.
7. **D7 (L7):** on a place page, Add skill is a split button. Its menu holds From library…, Import N found…, and Ignore all found.

### What each control does

- **Segments:**
  - On here keeps the library skills on there, and on an agent's page its plugin skills (A3).
  - Not in library keeps the found skills that are not ignored.
  - Ignored keeps the ignored ones.
  - Counts follow the search, as Library's do.
- **Updates** keeps the skills with an update from their source. It combines with a segment and with the search. Found skills never have one.
- **Clear filters** resets the page's segment, its Updates chip, and the search. On Library, it keeps the folder tab.
- **Add skill:**
  - The main half opens the Add skill picker, as today.
  - From library… does the same.
  - Import N found… opens the Import skills dialog with only this place's found skills that are not ignored, as Import… did (U6).
  - Ignore all found ignores every one of them, including those the filters hide, as Ignore all did (U5).
  - When nothing is found, both found items are disabled.
  - The control is inert while a change blocks the app or the workspace's folder is missing.

## Assumptions

- **A1:** when the toolbar is too narrow for the segments, they fold into one menu button, such as "All 9 ▾", on every page. *If wrong:* the toolbar wraps onto a second line instead.
- **A2:** Delete stays visible on every row, as today. *If wrong:* it appears on hover, like the found rows' actions.
- **A3:** on an agent's page, a plugin skill counts under On here, which matches that agent's sidebar count ([plugins](plugins.md) A18). *If wrong:* plugin skills get their own segment.
- **A4:** in Grid, a found tile shows its directory in its footer, with Ignore and Import… on hover. A plugin tile is read-only.
- **A5:** the "No skills on in <place>" line shows only under All with no search.
- **A6:** the place pages' filter lasts the session, like Library's, and resets to All at launch.
- **A7:** Explore stays on its own toolbar. It already shares the frame, and its rows are catalog entries.

## Design

This design shipped in the frozen build, before the Rune migration ([ADR 0044](../adr/0044-the-rune-migration-rewrites-the-ui-in-place.md)). [The Rune build](#the-rune-build) says how the Rune port realizes it.

```mermaid
flowchart LR
  R[Route] --> P[ListProfile]
  S[AppSnapshot] --> Q[snapshot_query::skill_list]
  P --> Q
  F[LibraryFilter / PlaceFilter + search] --> Q
  Q --> M[ListModel: entries + counts]
  M --> T[toolbar]
  M --> L[list or grid]
  M --> E[empty state]
  T & L & E --> TP[toolbar_page frame]
```

- **No engine or proto change.** Every input is in `AppSnapshot` today (D1).
- **The profile** (D1, D4, D6):
  - A new `crates/ui/src/native_view/skill_list.rs`, with `skill_list/` submodules, defines `ListProfile`, one variant per page: `Library { folder }`, `Workspace(&Workspace)`, and `Agents { place, row, ids }`. It is built from the route.
  - Each part a page offers is typed data on the profile, never a boolean. The segments are an enum per profile kind (`ActiveFilter` for Library, a new `PlaceStatus` for the place pages), and the row end stays `RowEnd`.
  - Every match on the profile is exhaustive, so a new page fails to compile until it says what it shows.
- **One derivation** (D1, D4):
  - `snapshot_query/skill_list.rs` turns a profile, the active preset, the filter, and the search into a `ListModel`.
  - Its entries are `ListEntry::Library(&Skill)` or `ListEntry::Found(FoundRow)`. #253 adds `Plugin` here, once.
  - Its counts are per profile kind.
  - It reuses `library_skills`, `workspace_skills`, `agent_skills`, `found_here`, and `matching`. The sidebar keeps calling `agent_skills` and `workspace_skills` for its counts.
  - It is pure, so derivation unit tests cover the segments, Updates, and search.
- **Filter state** (D5):
  - `NativeView` keeps `library_filter: LibraryFilter` and gains `place_filter: PlaceFilter { status: PlaceStatus, updates: bool }`, which every place page reads. Both last the session (A6).
  - `library_view`, already persisted in preferences, becomes the view for every page.
- **One renderer** (D1, D2):
  - Every profile renders through `toolbar_page`, and `scoped_page` and `scoped_list` go.
  - The toolbar is built from the profile: the search (flexible; the place pages' 220-point width goes, but Settings keeps `SEARCH_WIDTH`), `SegmentedFilter` with the profile's segments, the Updates chip, and the view segments. Library's `library_toolbar` and `library_filters` move here.
  - The list is one card of `row_frame` rows that dispatch on `ListEntry`: `skill_row` for library skills, and `found_row` for found ones.
  - The grid is `skill_card` for library skills, plus a found tile built from the same design-system `SkillCard` with the found row's chip, footer, and buttons (A4).
  - `page_list`'s merge by slug and its nothing-on line (A5) move into the list. `found_tools` goes.
- **The fold** (A1): `SegmentedFilter` in `crates/design` gains a collapsed form. It is a small `Button` with the chosen segment, its count, and a chevron, opening the design system's `Menu`. The toolbar chooses it below a breakpoint constant beside `NARROW_LIST` in `skillbinder_design::library`, measured from the page column's laid-out width.
- **One empty state** (D2): narrowing to nothing shows "No skills match" with Clear filters, which resets the profile's filter and the search. A page with nothing to list keeps its own empty state: Library's `library_empty` or folder note, a workspace's with Add skill, an agent's with Add skill.
- **Add skill's menu** (D7):
  - A new design-system molecule, `SplitButton`, is built from the kit's button and menu through their public API.
  - Following the new-component rule in AGENTS.md, it gets one flat file, its tier in the doc comment, a headless test of its states and accessible names ("Add skill", "More ways to add"), a story, and a README catalog row.
  - `add_skill_button` in `skill_picker.rs` uses it on the place pages. Its items call `open_skill_picker`, `open_import_dialog_for`, and `ignore_found`.
- **Workspace row trigger** (D3): `workspace_agents_button` in `workspace_page/agents.rs` drops its text label ("All agents", a name, or a count) and keeps the logo stack and chevron. Its accessible name keeps naming the agents. The menu is unchanged.
- **Cleanup:**
  - These go: `scoped_page`, `scoped_list`, `page_list`, `found_tools`, `library_results`, `empty_results`, and the per-page `workspace_list` and `agent_list` builders.
  - `render_library`, `render_workspace`, and `render_agent_page` shrink to building their profile and their empty state.
- **Rollout:** UI only, with no stored data and no feature flag. The view preference keeps its key.

## The Rune build

Library and the place pages share one skill list on Rune, in `crates/ui/src/skill_list.rs` and its folder: the search, the layout, the toolbar, rows, tiles, the card, the grid, and "No skills match". Each page keeps what is its own: its filters, what a row marks and ends in, and its empty state.

- **Derivation.** `crates/ui/src/snapshot_query.rs` stays pure.
  - Library: a `Query` (folder tab, search, filter, and the skill whose popover is open, which stays listed) gives `library_skills` and `filter_counts`. `Places` gives each skill's `SkillPlaces`, its agents and workspaces for the placement area and the popover.
  - A place page: `place_list` (`snapshot_query/place_list.rs`) takes a `Resolved` place (`place.rs`), the active preset, the search, and the `PlaceFilter`. It gives the entries, sorted by slug, and the counts. An entry is a library skill, a plugin's skill, or a found skill.
  - Unit tests cover the segments, Updates, the search, and the counts.
- **Page state.** The window's `Pages` keeps one `SkillList` (the search and the layout) and one open menu for every page, `LibraryPage` for the folder tab, the filter, and the folders' edit and drag, and one `PlacePage` for the filter every place page shares. The skill whose popover is open is kept beside them. It all lasts the session. The layout is saved to preferences: a pick shows at once and is undone if the save is refused, and a switch back before an earlier save lands saves too, so the last pick is the one kept.
- **Toolbar** (`skill_list/toolbar.rs`): rune-kit's text input, its segmented control with a count after each label, the design system's toggle chip for Updates, and an icon segmented control for List and Grid. The page passes its segments as data. Below `FOLD_SEGMENTS` of the page column's laid-out width the segments fold into an outline button, "Show: <segment>", whose rune-kit menu picks a segment; Updates and the layout stay.
- **List and grid** (`skill_list/item.rs`, `skill_list/plugin_item.rs`): List is one card of rune-kit list rows divided by inset hairlines; Grid is the design system's skill cards in auto-filled columns. A library skill's context menu holds "Active in <preset>" in Library only, Update while the skill has one, which opens its review (ADR 0037), and Move to folder. Empty states use the design system's empty state.
- **Library** (`pages/library/list.rs`): each row or tile ends in its warning glyph and place trigger. The trigger and the popover (`place_popover.rs`) are drawn on rune-kit's raised popover and anchored to the trigger, with pills from the design system's toggle chip. A pill's change runs through the progress strip as a blocking change.
- **Place pages** (`pages/place.rs`): one view draws a workspace's, an agent's, and Universal's page.
  - `head.rs` draws the header's title and the active preset's chip, and `end.rs` a library row's end: a workspace row's agents menu (`agents_menu.rs`), then Delete.
  - Delete and its Undo are `removal.rs`, which runs the save as the window's short work, with no strip.
  - `found.rs` draws the found and ignored skills ([found-skills-on-pages](found-skills-on-pages.md#the-rune-build)).
- **Add skill** (`pages/place/add.rs`): the design system's `SplitButton` with rune-kit's menu. The picker is `dialogs/skill_picker.rs`; its Add runs on the strip as a blocking change.
- **Not yet on Rune:** plugin skills in Library's list, and a plugin skill's page, come with Plugins.
- **Tests.** Headless runtime tests in `crates/ui` cover each acceptance item ([ADR 0046](../adr/0046-native-checks-run-on-runes-headless-runtime-and-inspector.md)). The native smoke opens a row's popover and a folder tab in Library and visits a workspace's, Universal's, and an agent's page. On the workspace's page it adds a skill through the picker, deletes it, and restores it with Undo.

## Acceptance

1. **One frame.** On every page, the toolbar stays put while the list scrolls under it, with the same edge fades as Library.
Checks 2–8 run on a development world (`xtask dev`), with its projects added as workspaces. Its atlas-web holds `release-notes` and finds `component-patterns`; its Claude Code holds three skills and finds `broken-frontmatter`.

2. **Place toolbar.** atlas-web reads: search, All 2 · On here 1 · Not in library 1 · Ignored 0, the Updates chip, and List and Grid. No "not in library" line and no Ignore all or Import… buttons in the toolbar.
3. **Segments.**
   - On atlas-web, Not in library lists only `component-patterns`, and On here only `release-notes`.
   - After ignoring `broken-frontmatter` on Claude Code, Ignored lists only it, and Not in library shows 0.
   - Each segment combines with Updates and the search.
4. **Carry-over.** With Not in library chosen on atlas-web, opening Claude Code shows Not in library. Library still shows its own segment. Grid chosen on any page shows Grid on every page, also after a relaunch.
5. **No match.** Searching `zzz` on any page shows "No skills match" and Clear filters. Clear filters returns the page to All, Updates off, and an empty search.
6. **Grid.** A place page in Grid shows a tile for every row kind:
   - a library skill: the trigger and Delete on a workspace, Delete on an agent;
   - a found skill: Ignore and Import… on hover;
   - an ignored skill: Stop ignoring.
7. **Add menu.** On atlas-web:
   - Add skill opens the picker;
   - its menu lists From library…, Import 1 found…, and Ignore all found;
   - Import 1 found… opens the Import skills dialog with only `component-patterns`;
   - Ignore all found marks it Ignored.

   On orbit-api, with nothing found, the two found items are disabled.
8. **Rows.** A workspace row ends with the avatar stack, chevron, and Delete, with no text label. Its menu still lists only that workspace's agents and stays open while toggling. An agent row ends with Delete only. Delete and Undo work as today.
9. **Fold.** At a window too narrow for the segments, every page shows one button with the chosen segment and its count, such as "All 2 ▾", whose menu picks a segment.
10. **Unchanged.** What each page lists, sidebar counts, Library's popover and folder tabs, and the empty states of a page with nothing to list are unchanged.
11. **Checks pass:** `cargo fmt --all --check`, workspace Clippy, `cccc .`, workspace tests, `cargo run -p xtask -- verify` (the off-token baseline lowered where literals go), and a locked release build.

## Slices

1. **One skill list.**
   - Delivers:
     - `ListProfile`, `snapshot_query::skill_list`, and the shared renderer and empty state;
     - Library and the place pages render through it, with the place pages on `toolbar_page`;
     - their toolbar for now is the search plus today's found tools, at flexible width.
   - Checks: 1, 5, 10, 11.
   - Tests:
     - derivation unit tests for each profile, with a fixture in `snapshot_query/fixture.rs`;
     - the existing page tests moved onto the profile;
     - a native check of Library, atlas-web, orbit-api, and Claude Code on a development world.
   - Docs:
     - `docs/features/native/library-rows.md`;
     - `docs/features/native/workspaces-and-scanning.md`;
     - `docs/architecture/native.md`, if it names the page modules.
   - Depends on: nothing.
2. **Filters and Grid on the place pages.**
   - Delivers:
     - `PlaceStatus` and `PlaceFilter`, the segments with counts, and the Updates chip;
     - the shared view preference, and grid tiles for found and ignored skills;
     - the fold in `SegmentedFilter`, with its gallery entry and test.
   - Checks: 2 (without the Add menu), 3, 4, 6, 9.
   - Tests:
     - derivation tests of the segments and counts;
     - a design-crate headless test of the folded `SegmentedFilter`;
     - a native check of the carry-over and of Grid.
   - Docs: `docs/features/native/workspaces-and-scanning.md`, `docs/features/native/ignored-skills.md`, and the design system's README.
   - Depends on: 1.
3. **Add skill's menu and the workspace row's trigger.**
   - Delivers:
     - `SplitButton` in the design system, with its catalog row, gallery entry, and test;
     - Add skill's menu on the place pages, which removes the found tools from the toolbar;
     - `workspace_agents_button` without its label.
   - Checks: 2, 7, 8.
   - Tests:
     - a design-crate headless test of `SplitButton`;
     - UI tests that the menu's items call the picker, the narrowed import, and ignore;
     - a native check of the menu and the row.
   - Docs:
     - `docs/features/native/imports.md`;
     - `docs/features/native/ignored-skills.md`;
     - `docs/features/native/workspace-activation.md`;
     - the design system's README.
   - Depends on: 1.

#253 (plugin skills in Library and on agent pages) depends on slice 1: its plugin row becomes `ListEntry::Plugin`.

## Open questions

None.
