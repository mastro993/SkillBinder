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
| `Molecules/CardList` | molecule | `card_list` (`src/card_list.rs`): a flat card of rows, `border` outline rounded `lg`, its rows inside the rounded corners and parted by Kit's `Divider` in `hairline`, inset by the rows' padding. | `rows`, the caller's `key` |
| `Atoms/Notice` | atom | `warning_notice` (`src/notice.rs`): the `alert-circle` glyph at `sm` and a `caption` line in the warning tone, on no fill, saying why something needs the user. Its text carries the key. | `key`, `message` |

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
| `page`, `sidebar`, `library`, `explore`, `sync` | Feature metrics, each an alias of a scale token or a layout measurement from a prototype. `page` is the page column's gutter and block gap, shared by every page. | the scales |
| `glyphs::glyphs(base)` | The glyphs rune-kit's components draw, which `kit(dark)` sets: retained Hugeicons artwork, apart from the eye glyphs only a password field draws. | `assets/hugeicons` |
| `FONT_FAMILIES` | `("system-ui", "ui-monospace")`, for Rune's `AppSpec::families`. | Typography prose |

Where the kit has no field for a `DESIGN.md` role, the palette takes it under a kit name: the sidebar canvas is `c.bg_deep`, a selected sidebar row `c.pressed`, a popover and dialog fill `c.layer_01`, the hover fill `c.hover`, a divider `c.border_muted`, a status `-text` tone `c.<status>.fg`, and its fill `c.<status>.icon`. A type level is a `TextStyle`, applied with `El::font`: `text(s).font(tokens::text::BODY_SM)`.

`src/tokens.rs` and `src/kit.rs` are generated; never edit them by hand. To change a token, edit `DESIGN.md`, run `cargo run -p xtask -- design-tokens`, lint with `npx -y @google/design.md@0.4.0 lint DESIGN.md`, and commit the spec with the regenerated files. `cargo run -p xtask -- verify` fails while they disagree.
