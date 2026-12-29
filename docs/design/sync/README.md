# Sync: design reference

This folder holds the prototype the user approved on 2026-11-26 for [the sync-history spec](../../specs/sync-history.md) (ADRs [0038](../../adr/0038-sync-history-is-the-librarys-git-history.md), [0039](../../adr/0039-sync-merges-per-skill.md), [0040](../../adr/0040-restore-and-discard-add-changes.md)). Build the same layout, copy, states, and behavior with rune-kit's components and the design system's first. Small visual differences from rune-kit are fine. The rules are in [decisions.md](decisions.md), and where the prototype and decisions.md disagree, decisions.md holds.

## Chosen variant

| Area | Prototype | Variant the user picked | Screenshot |
|---|---|---|---|
| Sync page | `prototypes/sync.html` | A "Stacked" (2026-11-26) | ![The Sync page with changes on both sides, Not synced yet, and an opened History change](screenshots/stacked.png) |

The variant bar still switches to the rejected B "Tabs" (Not synced yet · History · Remote as tabs) and C "Two columns" (History in a right column, a Remote facts card on the left). Its state control walks Up to date, To push, To pull, Both changed, Same skill, Offline, Not connected, and No Git. Copy, Open in browser, and Install Git show placeholder toasts.

## Component map

The page is `crates/ui/src/pages/sync.rs` and its folder; the dialogs are `sync` and `resolve_sync` in `crates/ui/src/dialogs/`. Lowercase names are functions of `crates/design` ([README](../../../crates/design/README.md)).

| Element | Renders with |
|---|---|
| Status card (Y2) | A one-row `card_list`: the tinted glyph tile at `sync::STATUS_TILE`, the title in `title-md`, the line in `body-sm`, which truncates, and rune-kit's `Button`s |
| A running action | The same button in rune-kit's loading look with its `Spinner`, inactive but still holding the keyboard's focus |
| ⋯ menu (Y4) | rune-kit's `Menu` under an `IconButton`; an inactive Pull only or Push only says why in its tooltip |
| Remote facts (Y3) | Muted `caption` text after `xs` glyphs, wrapping |
| Not synced yet (Y5) | A `card_list` of up to two groups; "This device" is an outline `chip`, "Changed on both" rune-kit's warning `Badge` |
| Kind mark | A 16-point tinted square with `+`, `~`, or `−` in `mono-sm`, an image named by its tooltip |
| Discard, Restore this version, Bring back | rune-kit's small `Button`s, shown while the row is hovered or they hold focus |
| History (Y6) | A muted heading per day over a `card_list`; each change is a button that expands in place; skills are outline `chip`s; a new change plays `flash` once |
| Confirmations (Y7) | rune-kit's `Dialog` at `dialog::CONFIRM_WIDTH` |
| Resolve… (Y9) | rune-kit's `Dialog` at `dialog::CONFIRM_WIDTH`, which scrolls, with two `SelectTile` radios per skill |
| Setup column (Y10) | rune-kit's `Field` and `TextInput` in a column of `sync::SETUP_COLUMN`; without Git, the shared Git status line and Install Git or Download Git button |
| Change branch, Rename this device (Y11) | rune-kit's `Dialog` at `dialog::PROMPT_WIDTH` with one `Field` over a muted note |

## Sources

`source/sync.html.parts/` is the editable page. It links the shared kit in `../scoped-pages/source/kit/` and three local scripts:

- `sync-data.js`, the fixture and state;
- `sync-view.js`, the page pieces;
- `sync-icons.js`, the Hugeicons the kit lacks, generated from `@hugeicons/core-free-icons` 4.3.5.

The app retains those glyphs in `assets/hugeicons/`: Clock01, Laptop, ArrowTurnBackward, MoreHorizontal, GitMerge, GitMergeConflict, Download01, Upload01.

Rebuild the bundle with:

```sh
python3 -I docs/design/scoped-pages/source/kit/inline.py docs/design/sync/source/sync.html docs/design/sync/prototypes/sync.html
```
