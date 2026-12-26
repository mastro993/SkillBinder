# Scoped-pages design reference

This folder holds the four prototypes the user approved on 2026-11-09 for the redesign in [ADR 0007](../../adr/0007-pages-list-active-skills.md) (#98–#102). They are the design reference for those surfaces. Build the same layout, hierarchy, copy, icons, states and behavior, with rune-kit's components first, styled through their public API, then the design system's. Small visual differences are fine: the prototypes' sizes and colors are guidance, not values to match exactly (user, 2026-11-11). Behavior stays in ADR 0007 and the issues. The design decisions the user settled are in [decisions.md](decisions.md); where an issue's text disagrees with one, the decision holds.

Paths below are relative to this folder.

## Scope

The surfaces the redesign changes:

- Library: the filter row, rows, placement area, grid and placement popover (#99).
- The workspace page (#101), and the agent and Universal pages (#102), headers included.
- The Add skill picker (#100).
- The blocking progress strip, its wash and its end toast (#98, with `Adding…` from #100).

The prototypes also draw a mock sidebar and the Library header for context. The app keeps its own sidebar and Library header.

## Chosen variants

| Area | Issue | Prototype | Variant the user picked |
|---|---|---|---|
| Library | #99 | `prototypes/library.html` | A "Popover", filter style "Segmented" |
| Workspace, agent and Universal pages | #101, #102 | `prototypes/scoped-pages.html` | C "Agents menu" |
| Add skill picker | #100 | `prototypes/picker.html` | C "Two panes" |
| Progress | #98 | `prototypes/progress.html` | D "Inline" strip |

Open a bundle in a browser. Its variant bar switches variants, and its demo controls set the speed and the problems a change meets. The progress prototype's "Quick 0.6s" speed is a demo control: the change ends inside the 500 ms minimum, so the strip shows its hold at 100%.

## Build with Kit

Each control comes from Rune's kit, "Kit" below, styled through its public API; the app keeps no look-alike of a Kit control. A generic piece the kit lacks comes from the design system (`crates/design`). The user settled these on 2026-11-11:

1. **The end-of-change toast is Kit's toast** at the bottom-right (bottom center until 2026-11-25, when every toast and notice joined one stack): a Kit `Toast` in its `ToastRegion`, with a × on hover, closing after 5 s and pausing while hovered. It replaces the prototype's inverted chip (Progress C4).
2. **Tooltips are Rune's defaults** everywhere, on Kit controls and on any other element. There is no custom delay.
3. **The Library toolbar is 32 px**, Kit's standard height: the search field, the Updates chip and both segmented switches.
4. **Agent avatars are the design system's `avatar_stack`.** A logo clipped to the circle is fine. The ring that separates overlapping avatars keeps the row's color while the pointer is on the placement button, and takes the open highlight while the popover is open.

The Undo toasts on the workspace and agent pages follow from Kit first ([decisions.md](decisions.md) General 1): they are the same Kit `Toast`, with an Undo action (D4).

| Element | Component |
|---|---|
| Buttons: Clear filters, Review and Close, dialog buttons | Kit `Button` |
| Icon buttons: Delete, a card's × | Kit `IconButton` |
| Add skill in a page's header | the design system's `SplitButton`, opening Kit's `Menu` |
| Checkboxes | Kit `Checkbox`, with its Hugeicons tick |
| Search fields | Kit `TextInput` |
| Status filter, List/Grid switch, the picker's folders | Kit `SegmentedControl` |
| Updates chip | the design system's `ToggleChip`, with a focus ring for keyboard focus only |
| Folder tag, place chip, preset chip, "Not in library" and "Ignored" | the design system's `chip` |
| Skill rows and tiles | Kit `ListRow` in the design system's `card_list`, and its `skill_card` |
| A row's agents menu | Kit `Menu` with checkable items |
| All agents switch | `Switch` |
| Skill-directory pills | the design system's `ToggleChip`, dashed while off; the Library popover's are labeled since 2026-11-26 ([place-popover](../place-popover/README.md)) |
| Agent avatars and stacks | the design system's `avatar_stack`, with its `+N` circle |
| Placement popover | Kit's raised popover surface, which opens above its trigger near the window's bottom |
| Copies review, confirmations, picker | Kit `Dialog`; the review's rows are `ListRow`s in `card_list`, each reason a `warning_notice` |
| Toasts | `Toast` in a `ToastRegion` |
| Spinner | Kit `Loader` |
| Progress line | `Progress`, as a 2 px line with no track, clipped to the pill |
| Strip's error notice | `Callout::danger`, in the toasts' `ToastRegion` above any toast |

## Frosted wash instead of blur

The approved progress variant dimmed and blurred the window behind the strip. The first native build had no backdrop or element blur, and AGENTS.md forbids patching dependencies to add one, so the prototype uses a frosted wash, which the Rune build keeps: the page `background` at 70% opacity over the whole window, sidebar included. The pill sits above the wash, and a transparent blocker sits below it. No `blur()` or `backdrop-filter` is left in any bundle. Natively the wash is one window-sized element filled with `background` at `opacity::WASH` (0.7); the traffic lights and the window frame, which AppKit draws, stay unwashed. Issue #98's text said 55%; the user settled it at 70% (Progress C1).

## Approved additions

The user's follow-up answers added or confirmed these:

- **Picker (#100): an All pill** first in each workspace card's pill row. It is on for every new pick, with the tooltip "Includes agents added later".
- **Workspace and agent pages (#101, #102): a search field** about 220 wide above the card. It narrows rows by slug or description, ignoring case, keeps its query across pages, and is hidden when the place holds nothing. With no match, the page shows the `search` glyph and `No skills match '<query>'`. The pages are list-only: no folder tabs and no grid. *(Superseded 2026-11-30 by [shared-skill-list](../shared-skill-list/README.md), ADR 0042: the pages share Library's toolbar, with a flexible search, a status filter, Updates, and Grid. They still have no folder tabs.)*
- **Library (#99):** turning All agents off keeps the agents held now as an explicit list. The prototype already did this.
- **Progress (#98):** none.

## States

Each state below has an illustrative screenshot, `references/<area>/<NN>-<state>-<light|dark>.png`.

**Library** (`library.html`, data: Default active, 18 skills, 3 workspaces):
01 `all` (All 18 · Active 13 · Inactive 5, Updates 3); 02 `active`; 03 `inactive` (5 dimmed rows); 04 `updates` (chip on: k8s-debug, pdf-tools, storybook); 05 `folder-search` (Backend tab and "debug"; folder tags hidden); 06 `no-match` ("No skills match" and Clear filters); 07 `hover-active`; 08 `hover-inactive` (the dashed "+" circle shows); 09 `hover-place` (the placement button's highlight over the row's hover fill); 10 `pop-agents-2ws` (popover: All agents on, two workspaces holding the skill, docs-site's "No agents yet" and its 12 off pills on 3 lines); 11 `pop-inactive`; 12 `pop-docs-site` (opened above the row, a pill hovered); 13 `pop-docs-site-on` (that pill on: the workspace line loses "No agents yet" and the popover shrinks, still above); 14 `pop-bottom`; 15 `all-agents-off` (the 4 agent pills stay on); 16 `grid` (4 columns); 17 `grid-pop` (aligned to the placement's leading edge, kept 8 px inside the window); 18 `grid-hover-inactive`.

**Picker** (`picker.html`, variant C): 01 `empty` (opened from acme-web: 3 already-here rows ticked and greyed, "Nothing selected", Add disabled); 02 `selected-3` (cards with All on, the 12 pills wrapping onto a second line, `Add 3`); 03 `all-off` (a used directory unticked: All off); 04 `no-agent` ("Pick an agent", Add disabled with "Pick an agent for changelog"); 05 `no-match` (chip counts 0, "No skills match" and Clear search); 06 `already-here` (tooltip "Already here"); 07 `folder-chip` (Backend chosen); 08 `docs-site` (a workspace with no agents: nothing ticked, All on, Add disabled); 09 `docs-site-carry` (the next pick starts with the pills last ticked); 10 `agent` (Claude Code: place chip and preset chip "Default", slug-only cards); 11 `pill-tooltip` (a pill's two-line tooltip).

**Progress** (`progress.html`, variant D; Default → Frontend writes 20 pairs): 00 `idle` (the Library before any change); 01 `appear-10` (the wash, then `Switching…` `10%`); 02 `strip-45` (the sidebar already shows Frontend active); 03 `adding-50` (`Adding…`); 04 `importing-50` (`Importing…`); 05 `finishing-100` (held at 100% with a full line); 06 `done-2` (`Done · 2 need attention` with Review and Close; the wash stays); 07 `review` (the review list `2 need attention`); 08 `toast-switched` ("Switched to Frontend"); 09 `deleting-45` (deleting the active preset switches to Default); 10 `toast-deleted` ("Deleted Frontend · Switched to Default").

**Workspace, agent and Universal pages** (`scoped-pages.html`, variant C): 01 `ws-list` (acme-web: header, search, 5 rows); 02 `ws-menu-all` (agents menu, All agents on); 03 `ws-menu-untick` (Universal unticked: All off, the button reads "Claude Code, Cline, Cursor, fx, Warp"); 04 `ws-confirm-last` ("Remove tailwind-helper from acme-web?"); 05 `ws-undo-toast` ("Removed e2e-playwright · Undo"); 06 `ws-edited-ask` ("You changed this skill here", Keep and Remove); 07 `ws-empty` (docs-site: "No agents here yet" and Add skill); 08 `ws-search` ("comp"); 09 `agent-claude` (logo, path, preset chip "Default", Add skill, 6 rows); 10 `universal-members` (the member stack's tooltip "Used by …"); 11 `agent-undo-toast`; 12 `ws-search-none` (no match); 13 `agent-chip-tooltip` ("Saved to Default"); 14 `trash-tooltip` ("Remove from acme-web").

The prototypes have no data for these, so they have no screenshot: a workspace whose folder is missing, the unsettled-copy warning glyph before the placement area, the `+N` avatar overflow, the narrow count chips (under 440 px), the Library's edited-copy confirm, and the items in D10.

## Reference screenshots

`references/<area>/` holds 108 PNGs of the states above, light and dark, rendered from the prototypes on 2026-11-09 at 2x with the app's color tokens and its 232 px sidebar. They show hover, tooltip, popover and toast states that take interaction to reach, and they serve PR before-and-after images. They illustrate the design; they are not a pass criterion. Check a native surface against the prototype by eye: layout, hierarchy, copy, icons, states and behavior. Nothing regenerates them, so when a prototype changes a state, recapture that screenshot from the prototype or delete it. An open bundle draws the kit's fallback colors and a 170 px mock sidebar, so a recaptured screenshot differs slightly from the others; that is fine for an illustration.

## Folder layout

- `source/`: the prototypes' sources: the pages, the kit (`kit.css`, `icons.js`, `data.js`, `shell.js`), the inliner `kit/inline.py` and the icon generator `kit/gen_icons.py`. A file over the repository's size limit is kept as a `<name>.parts/` folder whose parts join in numeric order; the inliner reads it as one file.
- `prototypes/`: the four self-contained bundles the inliner builds from `source/`. They draw only retained Hugeicons from `assets/hugeicons` and agent logos from `assets/agent-logos`, under those assets' licenses.
- `references/<area>/`: the illustrative screenshots.
- `fixture/`: a native fixture with the prototypes' data, for interaction checks and side-by-side comparison ([fixture/README.md](fixture/README.md)).
- `decisions.md`: the settled design decisions.

## Change a prototype

After a user decision changes the design:

1. Edit the page's or the kit's source in `source/`. Keep each part under about 12 KB; split a growing one at a blank line into the next number.
2. After an asset change, regenerate the icons: `python3 -I source/kit/gen_icons.py <repo root> source/kit/icons.js.parts/2-generated.js`.
3. Rebuild the bundle: `python3 -I source/kit/inline.py source/<area>.html prototypes/<area>.html`. Edit the bundle only this way.
4. Open the bundle and check the changed states, then recapture or delete their screenshots in `references/`.
5. Record the decision in `decisions.md`, and commit the source, the bundle and the screenshots together.
