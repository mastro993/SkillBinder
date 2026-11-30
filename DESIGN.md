---
version: alpha
name: SkillBinder
description: Split columns. A calm native macOS tool with a tinted sidebar beside a flat page column, split by one hairline, with one blue accent for primary actions, focus, and checked controls.
colors:
  background: "#FFFFFF"
  foreground: "#1B1E23"
  sidebar: "#E9EDF2"
  sidebar-foreground: "#3C4045"
  sidebar-accent: "#D7DBE2"
  muted: "#EFF3F8"
  muted-foreground: "#5F646B"
  border: "#E2E7EC"
  hairline: "#EBEFF4"
  scrollbar-thumb: "#9CA2AA"
  scrollbar-thumb-hover: "#7D838B"
  popover: "#FFFFFF"
  ring: "#0077B6"
  primary: "#0077B6"
  primary-hover: "#026EA8"
  primary-active: "#04659B"
  primary-foreground: "#FFFFFF"
  accent-soft: "#E4F2FE"
  accent-soft-foreground: "#046094"
  success: "#2B9A66"
  success-text: "#18794E"
  warning: "#FFC53D"
  warning-text: "#A35A00"
  danger: "#CE2C31"
  danger-text: "#CE2C31"
  info: "#0797B9"
  info-text: "#0B7491"
  background-dark: "#181A1D"
  foreground-dark: "#E9EBEE"
  sidebar-dark: "#0D0F12"
  sidebar-foreground-dark: "#B6BBC1"
  sidebar-accent-dark: "#24272A"
  muted-dark: "#25282C"
  muted-foreground-dark: "#A0A5AB"
  border-dark: "#2A2D31"
  hairline-dark: "#212427"
  scrollbar-thumb-dark: "#55595F"
  scrollbar-thumb-hover-dark: "#6E7379"
  popover-dark: "#1D1F23"
  ring-dark: "#1E84C4"
  primary-dark: "#0077B6"
  primary-hover-dark: "#1E84C4"
  primary-active-dark: "#2F91D1"
  accent-soft-dark: "#133146"
  accent-soft-foreground-dark: "#8FCCFB"
  success-text-dark: "#3DD68C"
  warning-text-dark: "#FFCA16"
  danger-text-dark: "#FF6369"
  info-text-dark: "#4CCCE6"
  preset-gray: "#737373"
  preset-red: "#DC2626"
  preset-orange: "#EA580C"
  preset-yellow: "#CA8A04"
  preset-green: "#16A34A"
  preset-blue: "#2563EB"
  preset-purple: "#9333EA"
  preset-pink: "#DB2777"
  preset-gray-dark: "#A3A3A3"
  preset-red-dark: "#F87171"
  preset-orange-dark: "#FB923C"
  preset-yellow-dark: "#FACC15"
  preset-green-dark: "#4ADE80"
  preset-blue-dark: "#60A5FA"
  preset-purple-dark: "#C084FC"
  preset-pink-dark: "#F472B6"
typography:
  title-lg:
    fontFamily: SF Pro
    fontSize: 20px
    fontWeight: 600
    lineHeight: 1.3
  title-md:
    fontFamily: SF Pro
    fontSize: 16px
    fontWeight: 600
    lineHeight: 1.4
  title-sm:
    fontFamily: SF Pro
    fontSize: 14px
    fontWeight: 600
    lineHeight: 1.4
  body-md:
    fontFamily: SF Pro
    fontSize: 14px
    fontWeight: 400
    lineHeight: 1.4
  body-sm:
    fontFamily: SF Pro
    fontSize: 13px
    fontWeight: 400
    lineHeight: 1.4
  label-md:
    fontFamily: SF Pro
    fontSize: 13px
    fontWeight: 520
    lineHeight: 1.4
  label-sm:
    fontFamily: SF Pro
    fontSize: 12px
    fontWeight: 520
    lineHeight: 1.4
  caption:
    fontFamily: SF Pro
    fontSize: 12px
    fontWeight: 400
    lineHeight: 1.4
  caption-sm:
    fontFamily: SF Pro
    fontSize: 11px
    fontWeight: 520
    lineHeight: 1.4
  micro:
    fontFamily: SF Pro
    fontSize: 10px
    fontWeight: 600
    lineHeight: 1.2
  mono-sm:
    fontFamily: SF Mono
    fontSize: 12px
    fontWeight: 400
    lineHeight: 1.4
rounded:
  xs: 4px
  sm: 6px
  md: 8px
  lg: 10px
  xl: 12px
  full: 9999px
spacing:
  2xs: 2px
  xs: 4px
  sm: 6px
  md: 8px
  lg: 12px
  xl: 16px
  2xl: 24px
  3xl: 32px
  control-sm: 24px
  control-md: 32px
  sidebar-row: 32px
  list-row: 56px
  header: 52px
elevation:
  flat: none
  raised: "0 0 0 0.5px rgba(0,0,0,0.08), 0 1px 2px 0 rgba(0,0,0,0.08)"
  overlay: "0 0 0 1px {colors.foreground}/10%, 0 10px 15px -3px rgba(0,0,0,0.1), 0 4px 6px -4px rgba(0,0,0,0.1)"
  modal: "0 20px 25px -5px rgba(0,0,0,0.1), 0 8px 10px -6px rgba(0,0,0,0.1)"
components:
  button-primary:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.primary-foreground}"
    typography: "{typography.label-md}"
    rounded: "{rounded.sm}"
    padding: 0 12px
    height: 32px
  button-primary-hover:
    backgroundColor: "{colors.primary-hover}"
    textColor: "{colors.primary-foreground}"
  button-primary-active:
    backgroundColor: "{colors.primary-active}"
    textColor: "{colors.primary-foreground}"
  button-secondary:
    backgroundColor: "{colors.background}"
    textColor: "{colors.foreground}"
    typography: "{typography.label-md}"
    rounded: "{rounded.sm}"
    padding: 0 12px
    height: 32px
  button-ghost-hover:
    backgroundColor: "{colors.muted}"
    textColor: "{colors.foreground}"
  button-danger:
    backgroundColor: "{colors.danger}"
    textColor: "{colors.primary-foreground}"
    typography: "{typography.label-md}"
    rounded: "{rounded.sm}"
    padding: 0 12px
    height: 32px
  button-small:
    typography: "{typography.label-sm}"
    rounded: "{rounded.sm}"
    padding: 0 8px
    height: 24px
  input:
    backgroundColor: "{colors.muted}"
    textColor: "{colors.foreground}"
    typography: "{typography.body-sm}"
    rounded: "{rounded.sm}"
    padding: 0 8px
    height: 32px
  chip:
    backgroundColor: "{colors.muted}"
    textColor: "{colors.muted-foreground}"
    typography: "{typography.caption-sm}"
    rounded: "{rounded.full}"
    padding: 2px 8px
  chip-accent:
    backgroundColor: "{colors.accent-soft}"
    textColor: "{colors.accent-soft-foreground}"
    typography: "{typography.caption-sm}"
    rounded: "{rounded.full}"
    padding: 2px 8px
  chip-outline:
    backgroundColor: "{colors.background}"
    textColor: "{colors.foreground}"
    typography: "{typography.caption-sm}"
    rounded: "{rounded.full}"
    padding: 2px 8px
  count:
    textColor: "{colors.muted-foreground}"
    typography: "{typography.caption-sm}"
  section-header:
    textColor: "{colors.muted-foreground}"
    typography: "{typography.caption-sm}"
    padding: 8px 8px 4px
  sidebar-row:
    backgroundColor: "{colors.sidebar}"
    textColor: "{colors.sidebar-foreground}"
    typography: "{typography.body-md}"
    rounded: "{rounded.md}"
    padding: 0 8px
    height: 32px
  sidebar-row-selected:
    backgroundColor: "{colors.sidebar-accent}"
    textColor: "{colors.foreground}"
  list-row:
    backgroundColor: "{colors.background}"
    textColor: "{colors.foreground}"
    typography: "{typography.title-sm}"
    padding: 8px 12px
    height: 56px
  list-row-hover:
    backgroundColor: "{colors.muted}"
    textColor: "{colors.foreground}"
  list-row-subtitle:
    textColor: "{colors.muted-foreground}"
    typography: "{typography.caption}"
  card:
    backgroundColor: "{colors.background}"
    textColor: "{colors.foreground}"
    rounded: "{rounded.lg}"
  popover:
    backgroundColor: "{colors.popover}"
    textColor: "{colors.foreground}"
    typography: "{typography.body-sm}"
    rounded: "{rounded.xl}"
    padding: 8px
  dialog:
    backgroundColor: "{colors.popover}"
    textColor: "{colors.foreground}"
    typography: "{typography.body-sm}"
    rounded: "{rounded.xl}"
    padding: 16px
  dialog-title:
    textColor: "{colors.foreground}"
    typography: "{typography.title-md}"
  notice-warning:
    textColor: "{colors.warning-text}"
    typography: "{typography.caption}"
  notice-danger:
    textColor: "{colors.danger-text}"
    typography: "{typography.caption}"
  notice-success:
    textColor: "{colors.success-text}"
    typography: "{typography.caption}"
  notice-info:
    textColor: "{colors.info-text}"
    typography: "{typography.caption}"
  status-dot-success:
    backgroundColor: "{colors.success}"
    size: 8px
    rounded: "{rounded.full}"
  status-dot-warning:
    backgroundColor: "{colors.warning}"
    size: 8px
    rounded: "{rounded.full}"
  status-dot-info:
    backgroundColor: "{colors.info}"
    size: 8px
    rounded: "{rounded.full}"
  focus-ring:
    backgroundColor: "{colors.ring}"
  divider:
    backgroundColor: "{colors.hairline}"
  border:
    backgroundColor: "{colors.border}"
  scrollbar-thumb:
    backgroundColor: "{colors.scrollbar-thumb}"
  code-block:
    backgroundColor: "{colors.muted}"
    textColor: "{colors.foreground}"
    typography: "{typography.mono-sm}"
    rounded: "{rounded.md}"
    padding: 8px 12px
  title-large:
    textColor: "{colors.foreground}"
    typography: "{typography.title-lg}"
  body-text:
    textColor: "{colors.foreground}"
    typography: "{typography.body-md}"
  avatar-overflow:
    backgroundColor: "{colors.muted}"
    textColor: "{colors.foreground}"
    typography: "{typography.micro}"
    rounded: "{rounded.full}"
---

# SkillBinder design

## Overview

SkillBinder is a native macOS-first desktop app for developers who use several coding agents. It keeps a library of skills and copies the active ones into each agent's skill folders and into workspaces. The UI should feel like a calm, trustworthy system utility: quiet surfaces, clear hierarchy, color only where it carries meaning.

The direction is **Split columns** (chosen 2026-11-19, after the GitHub Copilot desktop app; it replaces the 2026-11-18 Inset canvas panel). The window is two flat columns: the sidebar on a tinted canvas and the page on the plain page fill, split by one `border` line. Each column's top row is the 52 px header: the traffic lights and window controls over the sidebar, the page's title and actions over the page, with a `border` line under the page's. One blue accent (chosen 2026-11-20 in the palette playground, `docs/design/palette/`) marks the primary action, focus, links, checked controls, progress, and highlight chips. The current selection is a neutral fill, and the neutrals carry a faint cool slate tint. Everything else stays neutral.

The design is built from GPUI Kit components, themed through Kit's theme and styled through their public API. The tokens above are the source of truth; the design-system crate holds their generated code form (see Implementation).

## Colors

Light values are the plain names; each color that changes in dark mode has a `-dark` sibling. A color with no `-dark` sibling keeps its value in both modes.

- **sidebar**: the sidebar column's canvas, behind the traffic lights and the sidebar rows. Never used as a card or control fill.
- **background**: the page column and its header, cards, and list rows. In dark mode it is a step lighter than the canvas.
- **foreground / muted-foreground**: primary text and secondary text (descriptions, counts, section headers, placeholders). `muted-foreground` passes 4.5:1 on `background`, `muted`, and `sidebar`, and on the sidebar's hover and neutral active-preset fills. A selected sidebar row draws its count in its label color, since muted text is too faint on `sidebar-accent`.
- **sidebar-foreground**: unselected sidebar labels. **sidebar-accent**: the selected sidebar row, drawn as a flat neutral fill a step darker than the canvas (dark: a step lighter); at 50% it is the row hover.
- **muted**: neutral fills: hover, input fields, segmented tracks, code blocks. It is the only hover fill; do not mix in foreground-at-alpha hovers.
- **border**: control and card outlines, the line between the sidebar and the page, and the line under the page header. **hairline**: dividers between rows and inside cards.
- **popover**: menus, popovers, dialogs, tooltips.
- **primary** (blue): the primary button, links, the focus ring (`ring`), selected checkboxes and switches. One primary action per view.
- **accent-soft / accent-soft-foreground**: the tinted chip for a highlighted state, such as Updates or a chosen filter.
- **success, warning, danger, info**: status fills (dots, button fills, progress). Their `-text` siblings are the readable text and icon colors for notices on `background`. `info` is the update cyan of the approved prototypes. `danger` is the destructive button fill in both modes.
- **preset-***: the categorical palette a user picks a preset's color from (gray, red, orange, yellow, green, blue, purple, pink), toned to keep contrast on both sidebars. It colors a preset's dot and glyph and nothing else. A custom preset color is the same in both modes.

## Typography

The system font (SF Pro through `.SystemUIFont`) everywhere, SF Mono for paths and commands. Every level uses a line box 1.4 times its size, tighter than GPUI's default, except `title-lg` and `micro`. The medium weight is 520, not 500: GPUI resolves 500 to SF Pro Regular.

- **title-lg** 20/600: onboarding step titles and page titles.
- **title-md** 16/600: dialog titles and the page header's place name.
- **title-sm** 14/600: list row titles (skill slugs), card titles.
- **body-md** 14/400: sidebar labels and body copy.
- **body-sm** 13/400: menu items, dialog body, inputs.
- **label-md** 13/520 and **label-sm** 12/520: button labels at Kit's medium and small sizes, chips.
- **caption** 12/400: row descriptions, notices, details.
- **caption-sm** 11/520: section headers, counts, folder tags. Counts use tabular figures.
- **micro** 10/600: the `+N` overflow in avatar stacks only.
- **mono-sm** 12/400: paths and commands, such as the page header's folder.

## Layout

A 4 px rhythm with a 6 px half step for tight controls: `2xs` 2, `xs` 4, `sm` 6, `md` 8, `lg` 12, `xl` 16, `2xl` 24, `3xl` 32. Control heights follow Kit: 24 (small) and 32 (medium). The window header is 52; sidebar rows are 32; library list rows are at least 56.

- The window is two flat columns: the sidebar on the canvas and the page on `background`, split by a 1 px `border` line on the sidebar's trailing edge. Each starts with the 52 px header row. Over the sidebar it holds the traffic lights, the sidebar toggle beside them, and back and forward at its trailing edge; while the sidebar is hidden, the toggle, back, and forward sit together after the lights at the start of the page header. The page header holds the page's title (a place's name, a dot, and its folder in `mono-sm`, or Library's folder tabs) and its actions, with a 1 px `border` line under it. The page's content and its header use a 16 px gutter; the content centers at most 960 px wide.
- Icon sizes come from one scale: 12, 14, 16, 20. An inline icon beside caption text is 14; a sidebar or row icon is 16.
- Dialogs are sized from the window (at most 92% wide and 90% tall) or from a fixed width of 320 or 420.

## Elevation & Depth

Four levels, each a set of shadow layers in the `elevation` tokens. Raised and overlay surfaces get a hairline ring plus a soft drop shadow, never a heavy border. GPUI draws a blur about twice as wide as CSS, so blur values here are half the visual target.

A level is `none` or a comma-separated list of layers, each `x y blur spread color` in px, drawn outside the surface. A ring is a layer with no offset or blur and a positive spread. The color is black at an alpha, `rgba(0,0,0,a)`, or a color token, optionally at an alpha: `{colors.foreground}/10%`.

- **Flat**: rows, cards inside the page. A card has a 1 px `border` outline, drawn inside it so a scroll view never clips it, and no shadow.
- **Raised**: the selected segment, the dragged row, a switch's thumb. Ring `rgba(0,0,0,0.08)` at 0.5 px, shadow 0 1 2 `rgba(0,0,0,0.08)`.
- **Overlay**: menus, popovers, the progress pill. Ring `foreground` at 10%, shadows 0 10 15 -3 and 0 4 6 -4 at 10% black. A menu fades the whole set in as it opens.
- **Modal**: dialogs and toasts, Kit's dialog shadow over the dimmed window. GPUI has no backdrop blur; the blocking wash is the page color at 70%.

Flat and raised surfaces fill with `background`, overlay and modal ones with `popover`; a raised surface may take another fill, such as the dragged sidebar row's `sidebar-accent`.

In dark mode shadows fade, so surfaces separate by lightness: canvas `#0D0F12`, page `#181A1D`, popover `#1D1F23`.

## Shapes

Radii scale with the object's size: `xs` 4 for image tiles, `sm` 6 for controls (buttons, inputs, menu rows), `md` 8 for sidebar rows and selections, `lg` 10 for cards and grid tiles, `xl` 12 for menus, popovers, and dialogs, `full` for chips, avatars, dots, and pills.

## Components

- **Buttons**: Kit `Button`. Primary is blue, one per view; secondary is outlined; ghost for toolbar and row actions; danger only for an action that removes something. Labels use `label-md` (small buttons `label-sm`). Disabled buttons lose the hand cursor.
- **Inputs and search**: Kit `Input` on a `muted` fill with a 14 px search glyph.
- **Chips and tags**: Kit `Tag`, or Kit's base toggle for a chip a press turns on and off, fully rounded; neutral by default, `accent-soft` when it marks a highlighted state, and outlined on the page fill for a place something is saved to. An off toggle chip is outlined, or dashed while its choice is not applied yet.
- **Lists**: a card holding rows separated by inset `hairline` dividers; a row has an optional leading icon or logo, a title, a one-line description, and trailing marks. Hover fills `muted`; an inactive row is drawn at 50% opacity.
- **Scroll views**: padding inside, so the `scrollbar-thumb` sits at the edge, never over content; content past an edge fades over `xl` into the fill behind it.
- **Sidebar**: rows on the canvas; the selected row is a flat `sidebar-accent` fill, with no shadow. Section headers in `caption-sm`.
- **Menus and popovers**: `popover` surface at overlay elevation, 8 px padding, rows 32 high with `sm` radius.
- **Dialogs**: Kit `Dialog` with a `title-md` title, `body-sm` body, and a right-aligned footer: secondary then primary, gap 8.
- **Notices**: an icon and caption text in the tone's `-text` color, on no fill; a blocking problem uses Kit `Alert`.
- **Empty states**: Kit `Empty`: glyph, one line, optional action.
- **Toasts**: Kit `Notification`, one bottom-right stack.
- **Tooltips**: Kit `Tooltip`, wrapping past 240 px.
- **Checkboxes, switches, avatars, spinners, progress**: Kit's own, themed through the tokens.

## Do's and Don'ts

- Do take every size, color, radius, and shadow from these tokens; a raw `px(13.)` or hex literal in UI code is a bug.
- Do reach for a GPUI Kit component before building one; the app keeps no look-alike of a Kit control.
- Do keep color meaningful: the accent for primary, focus, and checked or highlighted state; status colors for status. Never color for decoration.
- Don't separate the sidebar from the page with a shadow or a gap; the one `border` line does that.
- Don't use more than one primary button in a view.
- Don't use `FontWeight::MEDIUM`; use the 520 medium weight.
- Don't dim text with ad hoc alphas; use `muted-foreground`, or 50% opacity for an inactive row.

## Implementation

This file is the source of truth for every token. `cargo run -p xtask -- design-tokens` generates their code form in the design-system crate, and every color lands in exactly one of two places:

- **The GPUI Kit theme file** (light and dark, loaded at startup) takes the colors Kit has a key for: `background`, `foreground`, `sidebar`, `sidebar-foreground`, `sidebar-accent`, `muted`, `muted-foreground`, `border`, `popover`, `ring`, `primary` with its hover, active, and foreground, `scrollbar-thumb` with its hover, and the `success`, `warning`, `danger`, and `info` fills. It also takes `radius` (`rounded.sm`) and `radius.lg` (`rounded.lg`). Kit's status `*.foreground` keys (text on a status fill) take whichever of `primary-foreground` and the light `foreground` contrasts more, in both modes; never a `-text` tone.
- **Generated Rust constants** take everything Kit has no key for, as light and dark pairs: `hairline`, `accent-soft`, `accent-soft-foreground`, the `-text` tones, and `preset-*`. The same file holds spacing, type levels, radii, icon sizes, opacity, and the `elevation` shadow layers; a layer's color token must be one Kit has a key for.

The generator fails on a color with no destination rather than skipping it. `cargo run -p xtask -- verify` fails while the generated files disagree with this file, so a token change is an edit here followed by the generator, in one commit. Lint this file with `npx -y @google/design.md@0.4.0 lint DESIGN.md`; the only expected warnings are orphaned `-dark` and `preset-*` colors. The build plan is in [docs/design-system/plan.md](docs/design-system/plan.md).
