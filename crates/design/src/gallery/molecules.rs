//! The gallery's molecules: every variant and state of each molecule, in the current mode.

use super::{section, wrap};
use crate::tokens::space;
use crate::{
    Button, CodeBlock, EmptyState, InlineNameField, KeyValueList, MenuItem, NameFieldSize, Notice,
    NoticeSize, ScrollArea, SearchField, SectionHeader, SegmentedFilter, SelectTile, SplitButton,
    Status, Text,
};
use gpui_kit::component::input::InputState;
use gpui_kit::{AnyElement, App, Div, Entity, IntoElement, ParentElement, Styled, Window, div, px};

/// The width of a molecule shown at a column's width.
const COLUMN: f32 = space::XXXL * 10.;

/// Every molecule's section.
pub(super) fn molecules(window: &mut Window, cx: &mut App) -> Vec<AnyElement> {
    let search = input("gallery-search", window, cx);
    let name = input("gallery-name", window, cx);
    vec![
        section("SearchField and InlineNameField", fields(&search, &name)).into_any_element(),
        section("SectionHeader and SegmentedFilter", headers()).into_any_element(),
        section("Notice", notices()).into_any_element(),
        section("EmptyState", empties()).into_any_element(),
        section("KeyValueList and CodeBlock", facts()).into_any_element(),
        section("ScrollArea and ScrollFades", scrolls()).into_any_element(),
        section("SelectTile", tiles()).into_any_element(),
        section("SplitButton", splits()).into_any_element(),
    ]
}

/// Add skill as a primary split button, its menu with a disabled row, then secondary and
/// inactive.
fn splits() -> Div {
    let split = |id: &'static str, action: Button| {
        SplitButton::new(id, action.label("Add skill")).menu("More ways to add", |_, _| {
            vec![
                MenuItem::new("gallery-split-library", "From library…").icon("libraries"),
                MenuItem::new("gallery-split-import", "Import found…")
                    .icon("import")
                    .disabled(true),
                MenuItem::separator(),
                MenuItem::new("gallery-split-ignore", "Ignore all found").disabled(true),
            ]
        })
    };
    wrap()
        .child(split(
            "gallery-split",
            Button::new("gallery-split-add").primary().small(),
        ))
        .child(split(
            "gallery-split-secondary",
            Button::new("gallery-split-md"),
        ))
        .child(
            split(
                "gallery-split-inactive",
                Button::new("gallery-split-off").primary().small(),
            )
            .inactive(true),
        )
}

/// Checkbox tiles chosen and not, a radio pair, and a tile with a corner.
fn tiles() -> Div {
    let detail = |text: &'static str| Text::new(text).level(crate::tokens::text::CAPTION).muted();
    fn pair(left: impl IntoElement, right: impl IntoElement) -> Div {
        div()
            .flex()
            .items_stretch()
            .gap(px(space::MD))
            .child(left)
            .child(right)
    }
    column()
        .child(pair(
            SelectTile::checkbox("gallery-tile-on", "Chosen")
                .detail(detail("~/.claude/skills"))
                .selected(true),
            SelectTile::checkbox("gallery-tile-off", "Not chosen")
                .detail(detail("~/.cursor/skills")),
        ))
        .child(pair(
            SelectTile::radio("gallery-tile-here", "This device").detail(detail("Not pushed")),
            SelectTile::radio("gallery-tile-there", "Laptop")
                .detail(detail("Updated from its source · just now"))
                .selected(true),
        ))
        .child(pair(
            SelectTile::checkbox("gallery-tile-corner", "With a corner")
                .selected(true)
                .corner(Text::new("Connected")),
            div().flex_1(),
        ))
}

/// An input state the gallery keeps across frames.
fn input(key: &'static str, window: &mut Window, cx: &mut App) -> Entity<InputState> {
    window.use_keyed_state(key, cx, InputState::new)
}

fn column() -> Div {
    div().flex().flex_col().gap(px(space::MD)).w(px(COLUMN))
}

fn fields(search: &Entity<InputState>, name: &Entity<InputState>) -> Div {
    column()
        .child(SearchField::new("gallery-search-field", search))
        .child(SearchField::new("gallery-search-fixed", search).width(COLUMN / 2.))
        .children(
            NameFieldSize::ALL.map(|size| {
                InlineNameField::new(format!("gallery-name-{size:?}"), name).size(size)
            }),
        )
}

fn headers() -> Div {
    column()
        .child(SectionHeader::new("gallery-header", "Workspaces"))
        .child(
            SectionHeader::new("gallery-header-counted", "Selected")
                .count(3)
                .action(
                    Button::new("gallery-header-add")
                        .ghost()
                        .small()
                        .label("Add"),
                ),
        )
        .child(SegmentedFilter::new(
            "gallery-filter",
            [("All", 1234), ("Active", 12), ("Inactive", 0)],
        ))
        .child(
            SegmentedFilter::new(
                "gallery-filter-folded",
                [
                    ("All", 9),
                    ("On here", 3),
                    ("Not in library", 6),
                    ("Ignored", 0),
                ],
            )
            .folded(true),
        )
}

fn notices() -> Div {
    column()
        .children(Status::ALL.map(|status| {
            Notice::new(
                format!("gallery-notice-{status:?}"),
                format!("{status:?} notice"),
            )
            .status(status)
        }))
        .children(NoticeSize::ALL.map(|size| {
            Notice::new(
                format!("gallery-notice-{size:?}"),
                format!("Scanning… ({size:?})"),
            )
            .turning("loading")
            .size(size)
        }))
        .child(Notice::blocking(
            "gallery-notice-blocking",
            Status::Danger,
            "Couldn't save the library",
            "Check that the disk has space. (Diagnostic 42)",
        ))
}

fn empties() -> Div {
    wrap()
        .child(column().child(EmptyState::new("gallery-empty", "No skills match")))
        .child(
            column().child(
                EmptyState::new("gallery-empty-full", "No skills in frontend")
                    .icon("folder")
                    .description("No agents here yet")
                    .action(
                        Button::new("gallery-empty-action")
                            .primary()
                            .small()
                            .label("Add skill"),
                    ),
            ),
        )
}

fn facts() -> Div {
    column()
        .child(
            KeyValueList::new("gallery-facts")
                .mono(
                    "Managed library",
                    "~/Library/Application Support/SkillBinder",
                )
                .row("Storage writable", "Yes")
                .row("Remote", "Local only"),
        )
        .child(CodeBlock::new("gallery-code", "sudo apt install git"))
}

/// More lines than the view shows, so it fades at its bottom edge until scrolled.
fn scrolls() -> Div {
    column().child(
        ScrollArea::new("gallery-scroll")
            .h(px(space::XXXL * 3.))
            .children((1..=12).map(|line| {
                Text::labeled(format!("gallery-scroll-{line}"), format!("Line {line}"))
            })),
    )
}
