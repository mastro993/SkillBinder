# Shared skill list: design decisions

The owner settled these on 2026-11-30. Behavior is in [the spec](../../specs/shared-skill-list.md) and [ADR 0042](../../adr/0042-library-and-place-pages-share-one-skill-list.md). They add to [scoped-pages' decisions](../scoped-pages/decisions.md) and [found-skills-on-pages' decisions](../found-skills-on-pages/decisions.md), whose ids stay valid except where a decision below replaces them. The ids are stable, so issues can cite them.

- **L1** One skill list with a profile for each page. Library and the workspace, agent, and Universal pages share one frame (a fixed toolbar over the scrolling list), one toolbar, one list or grid, and one empty state. *(Replaces scoped-pages' list-only rule and D8.)*
- **L2** The place pages gain the Updates chip, a status filter, the List and Grid switch, and "No skills match" with Clear filters. *(Replaces found-skills U8's "No skills match '<query>'".)*
- **L3** A workspace row shows where the skill is on with Library's avatar-stack trigger and chevron, with no text label. It opens the existing menu of only that workspace's agents. Delete stays beside it.
- **L4** A place page's segments are All · On here · Not in library · Ignored, each with its count. A segment at 0 still shows. The "N not in library" text goes. *(Replaces found-skills U2's count text.)*
- **L5** List or Grid is one choice for every page, kept across launches. The place pages share one status filter and Updates chip, which carry from page to page for the session. Library keeps its own.
- **L6** A row on an agent's or Universal's page ends with Delete only.
- **L7** Variant C, "Add menu". On a place page, Add skill is a split button. Its main half opens the Add skill picker, as today. Its menu holds "From library…", "Import N found…", a separator, and "Ignore all found". When nothing is found, the two found items are disabled. *(Replaces found-skills U5's tools in the search row.)*

## Assumptions (the owner can overrule)

- **A1** When the window is too narrow for the segments, they fold into one menu button reading the chosen segment and its count, such as "All 9 ▾". This applies on every page, Library included.
- **A2** Delete stays visible on every row, as today. Found rows' actions still appear on hover or focus (U4).
- **A3** A plugin skill on an agent's page counts under On here, which matches that agent's sidebar count ([plugins](../../specs/plugins.md) A18).
- **A4** In Grid, a found tile shows its directory line in its footer, and Ignore and Import… appear on hover. An ignored tile shows Stop ignoring. A plugin tile is read-only.
- **A5** The "No skills on in <place>" line (U9) shows only under All with no search, as today.
