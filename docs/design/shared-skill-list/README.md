# Shared skill list design reference

The owner approved variant C, "Add menu", of `prototypes/place-pages.html` on 2026-11-30, for [ADR 0042](../../adr/0042-library-and-place-pages-share-one-skill-list.md). It is the design reference for the place pages on the shared skill list. Build its layout, hierarchy, copy, icons, states, and behavior with rune-kit components first; Library is the first page on the shared list in the Rune build ([spec](../../specs/shared-skill-list.md#the-rune-build)). Its sizes and colors are guidance (see [scoped-pages](../scoped-pages/README.md#build-with-kit)). The settled points are in [decisions.md](decisions.md).

![Variant C on acme-web](screenshots/workspace-page-C.png)

## The approved variant

- **Header:** the place's head (glyph, name, path), the active preset's chip on an agent's page, then Add skill as a split button. Its menu reads "From library…", "Import N found…", a separator, and "Ignore all found" (L7).
- **Toolbar** (fixed while the list scrolls), in order:
  - the search, flexible;
  - the segments All · On here · Not in library · Ignored, with counts (L4);
  - the Updates chip, with the `upload-circle` glyph and its count;
  - a flexible gap;
  - List and Grid.

  A narrow window folds the segments into one menu button (A1).
- **List:** one card sorted by slug, as today.
  - **Library skill rows:** a workspace row ends with the avatar stack and chevron, then Delete (L3); an agent's or Universal's row ends with Delete only (L6).
  - **Found rows:** marked Not in library, or Ignored, with the actions of found-skills U3, U4, and U7.
  - **Plugin rows** (#253): the plugin chip, read-only.
- **Grid:** a tile for every kind of row (A4).
- **States:** Default, the Not in library filter, No match ("No skills match" with Clear filters), Grid, the placement menu open, the Undo toast, and an empty page (docs-site: its glyph, "No skills in docs-site", "No agents here yet", and Add skill).

Library shows unchanged in the prototype for comparison. Its own toolbar keeps All · Active · Inactive.

## Variants the owner did not pick

| Letter | Variant | Where Ignore all and Import… go |
|---|---|---|
| A | Header actions (like Langdock) | Import… beside Add skill in the header, Ignore all under ⋯ |
| B | Context line (like Calendly's count and VS Code's sections) | a slim line above the list while found skills are listed |
| D | Toolbar end | at the toolbar's end, before List and Grid; crowds the toolbar first |

## References

- Langdock, Integrations: status chips over one grid, and an Add menu that holds Import. https://mobbin.com/screens/650a94a4-adcc-4196-ac7d-36bfbb659f3c
- Calendly, Integrations: an "All · Connected (2)" filter scoped to the page. https://mobbin.com/screens/126d45b7-8e22-4a4f-9c38-c39f12967a94
- Midday, Apps: segments and search on one line, and grid tiles with actions in the footer. https://mobbin.com/screens/03313f42-04ef-4481-80db-96429e4a63c7
- Deputy, Integrations: Connected and Add more as tabs. https://mobbin.com/screens/055def2c-c480-402e-acc4-d92812318385
- VS Code's Extensions view (https://code.visualstudio.com/docs/configure/extensions/extension-marketplace) and Linear's display options (https://linear.app/docs/display-options): one row anatomy in every view, and each view turns options off instead of owning its own UI.

## Folder layout

- `source/place-pages.html.parts/`: the prototype's source, built on the scoped-pages kit. Rebuild the bundle with `python3 -I ../scoped-pages/source/kit/inline.py source/place-pages.html prototypes/place-pages.html`, run from this folder.
- `prototypes/place-pages.html`: the bundle, which opens on variant C. Open it at least 1100 px wide to see all four segments.
- `screenshots/`: variant C in the light theme.
