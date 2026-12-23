//! Add skill on a place's page (ADR 0007, design L7): the split button that ends the header,
//! whose main half opens the skill picker and whose menu lists the other ways to add, and the
//! button of a page with nothing to list. Both are inert while a change blocks the window or
//! the workspace's folder is missing, which their tooltip then says.

use crate::dialogs::skill_picker;
use crate::pages::{Menu, close_menu, open_menu};
use crate::place::{Place, Resolved};
use crate::state::State;
use rune::{El, Tx};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit, Menu as KitMenu, MenuItem, Placement};
use skillbinder_design::icons::{LIBRARIES, PLUS};
use skillbinder_design::split_button::SplitButton;

/// The header's button.
const SPLIT: &str = "add-skill";
/// Its menu half, which takes the focus back from what the menu opens.
const MENU: &str = "add-skill-menu";
const EMPTY: &str = "add-skill-empty";

/// The header's Add skill for the place `at`, and its menu in `layer` while open.
pub(super) fn split(s: &State, at: &Place, place: &Resolved, k: &Kit, layer: &mut Vec<El>) -> El {
    let window = s.window.as_ref();
    let menu = window.and_then(|window| window.pages.menu.as_ref());
    let open = matches!(menu, Some(Menu::Add));
    let library = MenuItem::new("From library…")
        .key("add-from-library")
        .icon(&LIBRARIES)
        .on_select_tx(pick(at, MENU));
    SplitButton::new(SPLIT, "Add skill", "More ways to add")
        .icon(&PLUS)
        .open(open)
        .inert(inert(s, place))
        .help(missing(place))
        .on_press(pick(at, SPLIT))
        .on_menu(|s: &mut State| open_menu(s, Menu::Add))
        .build(k, |half| {
            KitMenu::new("add-skill-ways")
                .trigger(half)
                .open(open)
                .placement(Placement::BottomEnd)
                .item(library)
                .on_close(close_menu)
                .build(k, layer)
        })
}

/// The Add skill of a page with nothing to list.
pub(super) fn button(s: &State, at: &Place, place: &Resolved, k: &Kit) -> El {
    let button = Button::new("Add skill")
        .variant(ButtonVariant::Submit)
        .control_size(ControlSize::Small)
        .icon(&PLUS)
        .aria_disabled(inert(s, place))
        .on_press(pick(at, EMPTY));
    let button = match missing(place) {
        Some(why) => button.help(why),
        None => button,
    };
    button.build(k).key(EMPTY)
}

/// Opens the picker for the place `at`, the focus returning to the control keyed `opener`.
fn pick(at: &Place, opener: &'static str) -> impl Fn(&mut State, &mut Tx) + 'static {
    let at = at.clone();
    move |s: &mut State, tx: &mut Tx| {
        close_menu(s);
        skill_picker::open(s, tx, at.clone(), opener);
    }
}

fn inert(s: &State, place: &Resolved) -> bool {
    s.gate.blocked(&s.snapshot) || place.missing()
}

fn missing(place: &Resolved) -> Option<&'static str> {
    place
        .missing()
        .then_some("The workspace folder is missing.")
}
