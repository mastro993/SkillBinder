# UI acceptance evidence

What the automated tests of the window cover. `crates/ui`'s tests run with `cargo test -p skillbinder-ui --all-features`, and the design system's with `cargo test -p skillbinder-design --features native-test`. Explore's are in [their own page](acceptance-evidence-explore.md), and what a person or an agent checked in the running app is in the [recorded evidence](../../native-gate.md).

## Derivations

Plain tests on a test snapshot, with no window:

- **What a page lists** (`snapshot_query`). A skill is Active when the active preset holds it for one of your agents, or a workspace holds it, also one whose folder is missing. It is Inactive when only another preset holds it, or the active one holds it only for an agent that is not yours. All, Active, and Inactive partition the library by name. Updates keeps only a newer version at the source. Each filter combines with the folder tab and the search, each count applies the others, and the open popover's skill stays listed.
- **Where a skill can be on.** A global skill directory linked to the universal one is one Universal entry naming every reader. Directories that resolve to one folder share a pill. A workspace without agents offers your agents' directories. Turning a pill off from All agents keeps the others as a fixed list, and turning the last one off empties the preset's list or deactivates the workspace.
- **Found skills.** A workspace lists every skill found in its folder that is not in library, an agent only those in its own directory, and an ignored slug is ignored on every page.
- **Navigation** (`state::nav`). The app starts on Library, Back and Forward walk the visited routes, and a page whose skill, plugin, workspace, or agent is gone falls back.
- **The gate, the menu bar menu, and the reorder** of rows and tabs: what blocks, what each item shows and whether it acts, and the order a drop saves.
- **Logos.** An agent draws its color logo, then its monochrome one, then the terminal glyph, and every inventoried logo is in the tables.

## The window, headless

These run the real app over an engine in a temporary folder on Rune's headless runtime, with no window or GPU (ADR 0046). Each frame also fails on siblings Rune can't tell apart.

- **Shell and sidebar.** The toggle, the resize grip and its saved width, folding, the app menu's shortcuts, Back waiting for an open dialog, the hand cursor over what a press runs and the arrow over a disabled control, and the error notice. Presets and workspaces: adding, renaming with a refused name, cloning, deleting, dragging, and picking a color, a custom color, and an icon.
- **Library, skill, workspace, and agent pages.** The list and grid, search, filters, and empty states; folder tabs, dragged, renamed, and scrolled; the placement popover, opened with Space, keeping Tab inside, and giving the focus back on Escape; updates and their outcome; Undo after a removal, and the question about an edited copy.
- **Dialogs.** Each takes the focus, gives it back on Escape, and confirms nothing on Return. A dialog holds while its change runs and closes when it lands. Covered: Import skills, the Add skill picker, the copies review, the update review, Add repository, the skill detail, installing a plugin, the first launch's questions, and the delete confirmations.
- **Progress strip and toasts** (#98). The strip takes input from the click, shows after 300 ms, stays at least 500 ms, and ends in its toast, as the Done pill, or closed. A toast closes after 5 seconds, pauses under the pointer, and gives way to a newer one.
- **Plugins, Sync, Settings, and onboarding**, with the Git setup and the update and new agent notices.
- **Lifecycle.** The menu bar icon following its switch, a refused icon, a tray host that goes away, closing the last window, a background launch, a launch window that cannot open, and quitting once.
- **Commands** (`commands`). What the `skillbinder` command and the MCP server run on the app's state.

## The design system

Every component is drawn in the light and dark modes on the headless runtime, by its role and accessible name:

- Chips and toggle chips, header tabs, split buttons, and select tiles: their fills, their inactive states, which keep the focus and ignore a press, and a press or Space choosing them.
- Avatars and avatar stacks, as wide as their circles and collapsing into `+N`; status glyphs named by their tooltip's first line; logos and icons matching their retained artwork.
- List rows, skill cards, card lists, section headers, empty states, notices, and breadcrumbs: their parts, in order, and long text wrapping or clamping.
- The diff view: each file's mark, path, and figures, folded unchanged lines, long lines scrolling sideways, and why a file shows no lines.
- Markdown and frontmatter: an image and raw HTML shown as text, and only a web address as a link.
- The tokens and the kit: both modes' colors, the type levels, and the Hugeicons artwork the kit draws. Every catalog row has a playground story.
