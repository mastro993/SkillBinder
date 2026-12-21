# Scan and import design reference

This folder holds the three prototypes the user approved on 2026-11-16 for [the scan-and-import spec](../../specs/scan-and-import.md) ([ADR 0008](../../adr/0008-import-from-scan-dialog.md), [ADR 0009](../../adr/0009-prepare-once-apply-selection.md)). Build the same layout, hierarchy, copy, icons, states, and behavior with rune-kit components first, styled through their public API; the Rune build of the Library entry and the dialog is in [the spec](../../specs/scan-and-import.md#the-rune-build). Small visual differences from the kit are fine. The rules are in [decisions.md](decisions.md), and the Mobbin references behind each variant are in [references.md](references.md). Paths below are relative to this folder.

## Chosen variants

| Area | Prototype | Variant the user picked | Screenshot |
|---|---|---|---|
| Library entry | `prototypes/library-entry.html` | B "Inline count" | ![Library with Scan for skills and its count](screenshots/library-entry.png) |
| Import skills dialog | `prototypes/import-dialog.html` | C "Grouped by place" | ![Import skills dialog grouped by place](screenshots/import-dialog.png) |
| Onboarding step | `prototypes/onboarding.html` | B "Summary first" | ![Import your skills, summary first](screenshots/onboarding.png) |

- **Library entry B:** Library's header ends with the update control, then Scan for skills: a ghost button with the folder-search glyph and a quiet muted count of found skills not in library (Plane's muted count). An empty library shows a top-left empty state inside the list frame, with the glyph, one line, and a primary Scan for skills (Customer.io).
- **Import dialog C:** a large dialog. The top row holds the search, then comes Select all, then the rows grouped under "Your agents" and each workspace. Each group header has a tri-state checkbox and a count (StackAI's nested table, QuickBooks' flagged rows). Rows carry their versions disclosure and replacement lines inline. The footer holds the acknowledgement or the cap note on the left, and Cancel and "Import N skills" on the right.
- **Onboarding B:** the onboarding page with its lead, then a summary card with the agents' avatars and "N skills found in <agents>", then a collapsed "Review list" disclosure that expands the same list inline, then Skip and "Import N skills" (Cosmos, Literal). Review list now opens the Import skills dialog with a Done button instead of expanding inline (decision O7, [the onboarding spec](../../specs/onboarding.md)).

Open a bundle in a browser. Its variant bar opens on the picked variant and still switches to the rejected ones. Its state bar and demo controls step through Scanning, the list, versions, invalid, many (500 cap), nothing new, error, and plan expired. The progress the prototypes show is the kit's modal stand-in. The app keeps its approved inline progress strip ([scoped-pages](../scoped-pages/README.md), #98).

## Sources

`source/` holds the editable pages, kept as `.parts/` folders under the repository's per-file size limit, plus `found.js` (the found-skill fixture and the spec's rules) and `scan-list.js` (the simplified list that the Library entry and onboarding prototypes share). The pages link the shared kit in `../scoped-pages/source/kit/`. Rebuild a bundle with:

```sh
python3 -I docs/design/scoped-pages/source/kit/inline.py docs/design/scan-import/source/<name>.html docs/design/scan-import/prototypes/<name>.html
```

## Component map

The Library entry and the dialog are on Rune; the onboarding rows wait for the onboarding port.

| Element | Renders with |
|---|---|
| Scan for skills button and count | rune-kit ghost small `Button` with the folder-search glyph and a muted count, or a ghost `IconButton` when nothing is found, at the end of Library's header actions (`crates/ui/src/dialogs/import_skills/entry.rs`) |
| Library empty state | The design system's `empty_state` with a primary rune-kit `Button` (`entry.rs::scan_action`) |
| Import skills dialog | rune-kit `Dialog`, sized to the window by the design system's `dialog::window_sized` |
| Search field | rune-kit `TextInput` with the search glyph, `import::SEARCH_WIDTH` wide |
| Select all, group, row, and acknowledgement checkboxes | rune-kit `Checkbox` (tri-state for Select all and groups) |
| Versions disclosure | rune-kit ghost `Button` with the arrow-right glyph turning to arrow-down |
| Version choice | rune-kit `RadioGroup` with one `RadioItem` per version |
| "Matches source" tag | rune-kit subtle `Badge` |
| Replacement line, validation messages | The design system's warning notice (danger for Blocked), with the alert-circle glyph |
| Group glyphs | Hugeicons robot (your agents), code-folder (workspace) |
| Spinner | rune-kit `Spinner` |
| Onboarding summary card | A bordered card in onboarding's column, with avatars in a stack |
| Review list | Ghost button with the chevron-right glyph, opening the Import skills dialog with a primary Done in its footer (O7) |
| Progress | The progress strip, `Activity::Importing` |

No new artwork: folder-search, robot, code-folder, alert-circle, arrow-right, and arrow-down are retained in `assets/hugeicons/` and embedded by `skillbinder_design::icons`, so a missing file fails the build.

## Tokens

Every color, size, radius, and spacing uses existing `skillbinder_design` and kit tokens: muted foreground for the count and locations; the warning color for replacement lines; the danger color for blocked messages; the theme's border and radius for the list frame and the onboarding card; and row height and padding from the Library rows. Nothing is new.

## Copy

| Where | Text |
|---|---|
| Header button tooltip | Scan for skills |
| Header button accessible label | Scan for skills, N not in library |
| Library empty state | No skills in your library yet · Scan for skills |
| Dialog title | Import skills |
| Search placeholder | Search found skills |
| Select all | Select all · N selected not shown |
| Group headers | Your agents · <workspace name> |
| Location | <path> · <readers> |
| Size | N files · B bytes (as Discovery shows it today) |
| Versions | N versions · Modified <relative time> · Invalid · Blocked · Matches source |
| Replacement | Replaces the copy in <place>. |
| Acknowledgement | Import skills with invalid metadata |
| Cap | Import at most 500 at a time. |
| Buttons | Cancel · Import N skills · Close · Retry |
| Loading | Scanning… |
| Nothing new | No new skills found. |
| Error | Couldn't scan: <reason> |
| Plan expired | The list changed since the scan. Check it and import again. |
| Progress | Importing N skills · Imported N skills |
| Onboarding | SkillBinder · Import your skills · the lead in O1 · N skills found in <agents> · Review list · Skip · Import N skills · No skills to import were found in your agents. · Continue |

## Interactions

- Scan for skills: click, or Enter or Space while focused, opens the dialog and starts the scan.
- Focus order in the dialog: search, Select all, then each group checkbox followed by its rows (checkbox, versions disclosure, radios), then the acknowledgement, Cancel, and Import. Escape closes it. Enter in the search field does nothing.
- A row's checkbox toggles on click anywhere on the row except its disclosure and radios, as in the picker.
- Review list on onboarding opens the Import skills dialog with click, Enter, or Space; Done, Escape, and its close button return to the step, keeping the ticks and chosen versions while the step is open.
