# skillbinder-design

SkillBinder's design system: the tokens, the app's Rune kit, and feature metrics, built on `rune` and `rune-kit`. [`DESIGN.md`](../../DESIGN.md) is the source of truth for every token; this crate holds their code form. The build plan is [docs/design-system/plan.md](../../docs/design-system/plan.md) ([ADR 0013](../../docs/adr/0013-design-system-inset-canvas.md), partly superseded by [ADR 0045](../../docs/adr/0045-design-tokens-generate-a-rune-kit.md)).

## Explore

- **Stories.** `stories::stories()`, behind `native-test`, is Rune's playground: the token scales (`Tokens/Type`, `Tokens/Spacing`, `Tokens/Radius`) and one story per catalogued component (ADR 0045). A `native-test` app opens it with ⌘⇧D (Ctrl+Shift+D elsewhere), or at launch with `--playground ["<story>"]`; `--playground "<story>" --snap <path>` writes that story's PNG with no window.
- **Catalog.** [Below](#catalog).
- **Tests.** `cargo test -p skillbinder-design --features native-test`.

## Catalog

Components are rebuilt on Rune as pages are ported. Each rebuilt component adds its row: its story's path first, then its tier (atom, molecule, or organism), purpose, and main props. `cargo test -p skillbinder-design --features native-test` fails while a row names a story the playground lacks.

| Story | Tier | Purpose | Main props |
| --- | --- | --- | --- |
| `Atoms/Logo` | atom | `Logo` (`src/logo.rs`): what an avatar or pill draws for an agent or a skill directory: a retained `Glyph` or a `Mono` logo in the tint, or a `Color` logo in its own colors, grayscale when `gray`. `Logo::el(size, tint, gray)`. | `Logo` kind and icon, `size`, `tint`, `gray` |
| `Molecules/AvatarStack` | molecule | `avatar_stack` (`src/avatar_stack.rs`): logos as 18-point circles ringed 2 points in the fill behind them and overlapping by 5; a color logo on white clipped to the circle, a mono logo or glyph on the muted fill. The first `limit` show, then a `+N` circle whose text is a label keyed `avatar-more`. | `logos`, `limit`, `ring` |
| `Atoms/Chip` | atom | `chip` (`src/chip.rs`): a small fully rounded tag in `caption-sm`: `Neutral` (muted fill, a folder tag), `Outline` (page fill in a `border` outline, a workspace or preset chip), `Accent` (`accent-soft`, "New"). `ChipTone::label` and `ink` draw its content in the tone's ink. | `tone`, `children` |
| `Atoms/ToggleChip` | atom | `ToggleChip` (`src/toggle_chip.rs`): a chip a press turns on and off: outlined while off, `accent-soft` while on, with a dashed off outline for a choice not applied yet. A button with a pressed state, reached by Tab and pressed by Enter or Space; an off chip takes the `muted` fill and the hand cursor under the pointer, an inert chip neither and ignores a press. | `key`, `on`, `dashed`, `inert`, `label`, `help`, `child`, `on_press` |
| `Atoms/StatusGlyph` | atom | `status_glyph` (`src/status_glyph.rs`): an icon at `sm` in a status `-text` tone (`Info`, `Warning`, `Danger`) with a tooltip; an image named by the tooltip's first line. | `key`, `status`, `icon`, `tooltip` |
| `Molecules/EmptyState` | molecule | `EmptyState` (`src/empty_state.rs`): a glyph, or the caller's own logo at `lg`, in a 40-point `muted` square, one `title-sm` line keyed `{key}-title`, and under it an optional `body-sm` muted line keyed `{key}-description` and an optional action. | `key`, `icon` or `media`, `title`, `description`, `action` |
| `Atoms/SectionHeader` | atom | `section_header` (`src/section_header.rs`): a `caption-sm` muted label with an optional trailing action, such as the placement popover's "Your agents". | `key`, `title`, `action` |
| `Molecules/SkillCard` | molecule | `skill_card` (`src/skill_card.rs`): a skill's grid tile: the caller's title line, a description in at most two `caption` muted lines (keyed `description`), and a footer at the foot, on the `library` tile metrics. `faded` draws the description at `opacity::INACTIVE`. The caller keys the card, makes it pressable, and sets its hover fill. | `title`, `description`, `footer`, `faded` |
| `Molecules/CardList` | molecule | `card_list` (`src/card_list.rs`): a flat card of rows, `border` outline rounded `lg`, its rows inside the rounded corners and parted by Kit's `Divider` in `hairline`, inset by the rows' padding. | `rows`, the caller's `key` |
| `Molecules/SplitButton` | molecule | `SplitButton` (`src/split_button.rs`): a small primary action joined to a menu of the other ways to do it, such as Add skill: a chevron half keyed `{key}-menu`, their joined corners square, parted by a line in `primary-active`. The caller wraps the menu half in its own kit `Menu`. Inert, both halves dim, ignore a press, and keep their focus. | `key`, `label`, `menu`, `icon`, `open`, `inert`, `help`, `on_press`, `on_menu` |
| `Atoms/Notice` | atom | `warning_notice` and `danger_notice` (`src/notice.rs`): the `alert-circle` glyph at `sm` and a `caption` line in a status tone, on no fill: the warning tone says why something needs the user, the danger tone why something cannot go ahead. `page_notice` is a page's or a dialog's, in `body-sm`, in any `Status` tone, and wraps beside its glyph. Its text carries the key. | `key`, `message`, `status` |
| `Atoms/Flash` | atom | `flash` (`src/flash.rs`): an `accent-soft` fill pinned over its parent that fades from `opacity::INACTIVE` to nothing over `FADE` (0.28 s), drawing the eye to something that just moved there. The parent adds it last; a new key plays it again. Assistive technology does not read it. | `key` |
| `Molecules/Breadcrumb` | molecule | `breadcrumb` and `crumb` (`src/breadcrumb.rs`): a page header's breadcrumb: a `crumb` links to a page above, muted in `body-md`, then the current page's title in `title-sm`, which truncates, parted by chevrons. | `above`, `title`; a crumb's `key`, `label`, `open` |
| `Organisms/Markdown` | organism | `untrusted_markdown` and `skill_file` (`src/markdown.rs`): Markdown from an author the app does not trust, as selectable text. Only an `http` or `https` address is a link, opened in the browser; an image shows as its alternative text and raw HTML as written, so nothing loads and nothing is hidden. `skill_file` lists YAML frontmatter as keys and values in a card, keyed `{key}-frontmatter`, over the text. | `key`, `source` |
| `Organisms/DiffView` | organism | `diff_view` (`src/diff_view.rs`): a patch's files in one scrolling list over rune-kit's `DiffView`, unified, its long lines scrolling sideways: a sticky header with a fold chevron, an A, M, or D mark, the path, a change of mode, how many changed lines are too long to show in full, and `figures` (`+2 −1`); old and new line numbers, a `+` or `−`, and the kit's change backgrounds; long unchanged stretches fold into "N unchanged lines". The window's state is a `KeepsDiff`: it holds the `DiffState`, which `changed_files` reads from a patch off the UI thread, and says why a file shows no lines. | `key`, the state |

## Tokens

| Module | Holds | Source |
| --- | --- | --- |
| `kit::kit(dark)` | A `rune_kit::Kit`: the palette, radii, the twelve type slots, and the shadows, from `Kit::neutral(dark)` with `DESIGN.md`'s values set. It carries `Extra`, so `kit.ext::<Extra>()` borrows it. | `colors`, `rounded`, `typography`, `elevation` |
| `kit::Extra` | The colors the palette has no field for, in the kit's mode: `sidebar-foreground`, `scrollbar-thumb*`, `primary-hover`, `primary-active`, `accent-soft*`, `preset-*` (`presets()` lists them). | `colors` |
| `tokens::space` | Spacing `2xs`…`3xl` and fixed heights (controls, sidebar row, list row, header). | `spacing` |
| `tokens::radius` | Corner radii `xs`…`full`. | `rounded` |
| `tokens::text` | Type levels `title-lg`…`mono-sm` as Rune `TextStyle`: size, weight (medium is 520), line height in points; `mono-sm` takes Rune's mono family. | `typography` |
| `tokens::icon` | Icon sizes 12, 14, 16, 20. | Layout prose |
| `tokens::opacity` | `INACTIVE` 0.5, `DISABLED` 0.4, `WASH` 0.7. | Components prose |
| `dialog` | `window_sized(window)`, a picker or long list dialog's size: 92% of the window's width and 90% of its height; `SEARCH_WIDTH`, its search field's; `selected_width(dialog)`, the skill picker's Selected pane's; `PROMPT_WIDTH` and `CONFIRM_WIDTH`, a short prompt's and a confirmation's. | Layout prose |
| `page`, `sidebar`, `library`, `explore`, `sync` | Feature metrics, each an alias of a scale token or a layout measurement from a prototype. `page` is the page column's gutter and block gap, shared by every page. | the scales |
| `glyphs::glyphs(base)` | The glyphs rune-kit's components draw, which `kit(dark)` sets: retained Hugeicons artwork, apart from the eye glyphs only a password field draws. | `assets/hugeicons` |
| `FONT_FAMILIES` | `("system-ui", "ui-monospace")`, for Rune's `AppSpec::families`. | Typography prose |

Where the kit has no field for a `DESIGN.md` role, the palette takes it under a kit name: the sidebar canvas is `c.bg_deep`, a selected sidebar row `c.pressed`, a popover and dialog fill `c.layer_01`, the hover fill `c.hover`, a divider `c.border_muted`, a status `-text` tone `c.<status>.fg`, and its fill `c.<status>.icon`. A type level is a `TextStyle`, applied with `El::font`: `text(s).font(tokens::text::BODY_SM)`.

`src/tokens.rs` and `src/kit.rs` are generated; never edit them by hand. To change a token, edit `DESIGN.md`, run `cargo run -p xtask -- design-tokens`, lint with `npx -y @google/design.md@0.4.0 lint DESIGN.md`, and commit the spec with the regenerated files. `cargo run -p xtask -- verify` fails while they disagree.
