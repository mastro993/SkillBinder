# DESIGN.md generates a Rune `Kit` in Rust, and the design crate builds on rune-kit

Partly supersedes ADR 0013: `DESIGN.md` stays the source of truth and the look stays, but the design crate builds on Rune's kit, the generator writes a Rust `Kit` in place of the GPUI Kit theme file, the gallery becomes playground stories, and the off-token ratchet counts Rune's literals.

The migration to Rune (ADR 0043) keeps the look. Rune paths below are in `github.com/anomalyco/rune` at revision `9e87603527d5`. Today `xtask design-tokens` writes two files from `DESIGN.md`: `crates/design/themes/skillbinder.json`, which GPUI Kit loads and components read through `cx.theme()`, and `crates/design/src/tokens.rs`, the Rust scales plus the colors that have no Kit theme key. rune-kit has no theme file format. Its theme is a value, `rune_kit::Kit` (`crates/rune-kit-core/src/tokens/kit.rs:519`): a `Palette` of named colors (`kit.rs:25`), `Elevation` shadows (`kit.rs:116`), twelve fixed `Type` slots (`kit.rs:175`), `Radius` (`kit.rs:209`), built-in `Glyphs` (`kit.rs:153`), and per-control `Metrics` (`crates/rune-kit-core/src/tokens/metrics.rs:181`). Tokens the kit has no slot for go in a `KitExt` type, derived from the kit and read with `kit.ext::<T>()` (`crates/rune-kit-core/src/tokens/ext.rs:41,167`).

**The generator writes a `Kit`.** `xtask design-tokens` keeps `tokens.rs` and replaces the theme file with `crates/design/src/kit.rs`:

```rust
// @generated from DESIGN.md
pub fn kit(dark: bool) -> Kit {
    let base = Kit::neutral(dark);
    Kit {
        c: Palette { page: .., bg_base: .., text_base: .., bg_accent: .., ..base.c.clone() },
        radius: Radius { xs: 4.0, sm: 6.0, md: 8.0, lg: 10.0, xl: 12.0 },
        ty: .., elevation: .., glyph: .., ..base
    }
}
pub struct Extra { pub sidebar: Color, pub sidebar_accent: Color, pub hairline: Color, .. }
impl KitExt for Extra { fn derive(kit: &Kit) -> Self { /* by kit.dark */ } }
```

`Kit::neutral` is at `crates/rune-kit-core/src/tokens/neutral.rs:17`. The generator's map from a `DESIGN.md` role to a `Palette` field replaces its map to Kit theme keys, and keeps both of today's refusals: a role with no destination, and a slot the kit needs with no role. A role with no `Palette` field goes to `Extra`. The eleven type levels stay in `tokens.rs` as `TextStyle` values (`crates/rune-core/src/tok.rs:93`, whose `weight` is an `f32`, so 520 is a value), and the generator also assigns the nearest level to each of the kit's twelve slots so kit components use the app's type. The font families are `("system-ui", "ui-monospace")` (`AppSpec::families`, `crates/rune-host/src/app/spec.rs:32`). `Kit::glyph` is set to Hugeicons artwork through `Icon::svg` (`crates/rune-text-types/src/icon/mod.rs:35`), so no kit-drawn glyph shows.

**Components.** `crates/design` depends on `rune` and `rune-kit` only. A component stays one flat file with plain props and callbacks.

| Today in `crates/design` | On Rune |
| --- | --- |
| button, checkbox, spinner, tooltip, separator, menu, diff_view | rune-kit `Button`, `Checkbox`, `Spinner`, `Tooltip`, `Divider`, `Menu`, `DiffView` |
| close_button, count, notice, key_value_list | `IconButton`, `Badge`, `Callout`, `DescriptionList` |
| dialog_frame, dialog_header, dialog_footer | `Dialog` (`crates/rune-kit-core/src/overlays/dialog/builder.rs:17`, footer at `:492`) |
| popover_panel, segmented_filter, search_field, inline_name_field | `Popover`, `SegmentedControl`, `TextInput` |
| card_list, skill_card, surface, text, icon, focus_ring | `Card`, the kit's elevation, type, and ring, and `rune::icon` (`crates/rune-el/src/el.rs:506`) |
| split_button, avatar_stack, chip, empty_state, select_tile, status_glyph, section_header, list_row, code_block, breadcrumb | built in the crate on `El` and kit tokens; rune-kit has none (its code block is inside `Markdown`) |
| the sidebar's resize handle | rune-kit `SplitView`, which has the grip |

A mapping is confirmed by the unit that ports the component. Where a kit component's public API cannot give the `DESIGN.md` look, the component is built in the crate on `El`; no dependency source is patched.

**Gallery and component tests.** Each component has a story, `Story::new(name, init, view)` (`crates/rune-devtools/src/playground/story.rs:45`), collected by one generic `stories()` function in the crate behind `native-test`. The app mounts it with `App::playground` (`crates/rune-host/src/app/options.rs:557`) in `native-test` builds, which replaces the gallery page and its app command. Rune reads `--playground` and `--snap` only from the vector the app passes to `App::args`, so a `native-test` build forwards its own two arguments there (ADR 0046), and one story's capture works in that build and no other. The test-window tests become headless runtime tests (ADR 0046): build the component in a small app, drive it by role and name, and assert its variants, states, and accessible name.

**Off-token ratchet.** It stays, with new patterns. Rune takes sizes and alphas as bare `f32` arguments and colors from `rune::hex` (`crates/rune-core/src/color.rs:526`) or `Color` constructors, so `px(…)`, `rgb(0x…)`, and `hsla(…)` match nothing. In `crates/ui/src` outside tests the ratchet counts every float literal other than `0.0` and `1.0`, every `hex(`, `rgb(`, and `rgba(` call, and every `f32` or `f64` constant. While pages are being ported (ADR 0044) the count must be at most today's baseline of 18; the cut-over unit lowers the baseline to the count and restores the equality check.

**Observed** in a prototype on macOS arm64: a `Kit` written as above from a few `DESIGN.md` colors and the five radii rendered them in light and dark, in a window and headless; an `Extra`-style `KitExt` read back through `kit.ext::<T>()`; `system-ui` rendered SF Pro, visibly different from Inter in paired captures; a generic `stories<S>()` whose story owns its state compiled, and `--playground "Atoms/Button" --snap out.png` wrote that one component's PNG with no window.

## Considered Options

- A JSON theme read at startup was rejected. rune-kit has no loader, so the project would write the format, the parser, and the mapping, and a missing key would fail at launch instead of at compile time. A struct literal with `..base` fails to compile when a field is renamed.
- `Kit::from_palette` was rejected (`crates/rune-kit-core/src/tokens/palette.rs:97`). It derives the whole palette from a background, a foreground, and an accent, so `DESIGN.md`'s slate neutrals, hairline, and sidebar tints would be approximations.
- A hand-written `Kit` beside generated scales was rejected. Colors would then have two sources, and `xtask verify` could not tell when they disagree with `DESIGN.md`.
- Mapping all eleven type levels onto the kit's twelve slots and dropping the level tokens was rejected. The slots are the kit's vocabulary, and renaming the app's levels to fit them would rewrite `DESIGN.md`.
- Keeping the gallery as an app page with a test command was rejected. The playground gives the same list, per-story state, and a one-component capture, with no page to maintain.
- Retiring the ratchet was rejected. Bare floats make an off-token value easier to write on Rune than on GPUI, not harder.
- Wrapping every size in a token newtype so the compiler rejects a literal was rejected. Rune's `El` methods take `f32`, so each would need a wrapper.

## Consequences

- `crates/design/themes/skillbinder.json` and the generator's `theme_json` module are deleted; `xtask verify` checks `kit.rs` for staleness as it checked the theme file.
- AGENTS.md's design-system section changes "GPUI Kit" to rune-kit, `cx.theme()` to the kit and `Extra`, and the gallery entry to a story.
- Agent logos that use gradients or clip paths draw as full-color icons or as rasterized SVG images; the two that use a filter or a mask are checked in the unit that ports them.
- Not checked: weight 520 as rendered, and `system-ui` on Windows and Linux.
