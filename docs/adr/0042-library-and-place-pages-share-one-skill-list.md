# Library and place pages share one skill list, which each page configures

Library and the place pages (a workspace's, an agent's, and Universal's page) answer the same question, which skills and where they are on, but each built its own frame, toolbar, list, and empty state around shared rows. A change had to be made twice, and the pages read as different apps. The owner asked for one UI that each page personalizes. This partly supersedes ADR 0036 and the scoped-pages design's list-only rule ([spec](../specs/shared-skill-list.md), [design](../design/shared-skill-list/README.md)).

Every page that lists skills now uses one skill list. Each page provides a profile: what it lists, which filter segments it offers, what its rows end with, and how it reads when empty. The frame, toolbar, list or grid, and empty state are built once from it:

- **One frame.** The toolbar stays fixed and the list scrolls under it, on every page.
- **One toolbar.** The search, the page's filter segments with counts, the Updates chip, and the List and Grid switch. Library's segments stay All · Active · Inactive. A place page's segments are All · On here · Not in library · Ignored, where the Not in library count replaces the "N not in library" line. When the window is too narrow for the segments, they fold into one menu button on every page.
- **One empty state.** When a filter or the search matches nothing, the page shows "No skills match" with Clear filters. A page with nothing to list keeps its own empty state.
- **Shared choices.** List or Grid is one choice for every page, kept across launches. The place pages share one filter, which carries from page to page as the search does. Library keeps its own.
- **Rows stay per page.** A workspace row shows where the skill is on with Library's avatar-stack trigger, which opens a menu of only that workspace's agents, and keeps Delete. A row on an agent's or Universal's page ends with Delete only, since its agent is fixed. Found rows and ignored rows keep their actions.
- **Add skill on a place page is a split button.** Its menu holds From library…, Import N found…, and Ignore all found, so the toolbar keeps only the controls that narrow the list.

Behavior is unchanged: what each page lists (ADR 0007, 0036, 0041), how a removal works and is undone, how an import works, and how an ignore works.

## Considered Options

- Unifying only the code and keeping each page's look was rejected by the owner: the pages would still read as different apps.
- Making a place page Library narrowed to that place, with Library's placement popover on every row, was rejected. A place page would then edit other places, and the approved remove-and-Undo flow (ADR 0007) would give way to the popover.
- Three place segments (All · On here · Not in library), with ignored skills counted under Not in library, were rejected: the user could not list only the ignored skills. Using Library's All · Active · Inactive on place pages was also rejected, because there Inactive would have to mean "found here and not managed".
- Keeping a separate filter and view for each page, or resetting the filter whenever a page opens, were rejected in favor of one view everywhere and one shared filter for the place pages.
- A read-only stack of the other agents on an agent page's rows, or Library's full popover there, were rejected. The page edits only its own agent, and Library already shows where else a skill is on.
- For the found-skill tools, three layouts were rejected in favor of the Add menu: Import… and Add skill in the header with Ignore all under ⋯ (variant A), a line above the list shown while found skills are listed (B), and the tools at the toolbar's end (D). D crowds the toolbar first; A and B add controls that the Add menu holds in one place.

## Consequences

- ADR 0036's rejection of a filter on the place pages no longer holds, and its "N not in library" line, Ignore all, and Import… leave the search row. Ignore, Stop ignoring, and Import… on each found row stay.
- The scoped-pages design's rule that place pages are list-only, and its 220-point search field (D8), no longer hold.
- Library's toolbar gains the narrow-width fold. Nothing else in Library changes.
- A plugin skill that an agent's page lists (ADR 0041) counts under On here, since that agent loads it. The agent's sidebar count includes it too ([plugins](../specs/plugins.md) A18), so the two agree.
- A new kind of list entry, such as #253's plugin skills, is added once to the shared list instead of once per page.
