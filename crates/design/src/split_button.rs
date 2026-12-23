//! Molecule. A split button: a small primary action joined to a menu of the other ways to do it,
//! as Add skill's. The menu half is a chevron beside the action, their joined corners square,
//! parted by a line in the pressed fill. The caller wraps the menu half in its own kit `Menu`,
//! whose open state it keeps.

use crate::icons::ARROW_DOWN;
use crate::kit::Extra;
use crate::tokens::{icon as glyph, space};
use rune::{El, Icon, IntoPressHandler, el, icon, row};
use rune_kit::{Button, ButtonMetrics, ButtonVariant, ControlSize, Kit};

/// An action and its menu, joined, built with [`SplitButton::build`].
pub struct SplitButton {
    key: String,
    action: Button,
    menu: Button,
    inert: bool,
    help: Option<String>,
}

impl SplitButton {
    /// The action keyed `key` and labeled `label`, and the menu half keyed `<key>-menu`, which
    /// `menu` names and explains.
    pub fn new(key: impl Into<String>, label: &str, menu: &str) -> Self {
        let half = |label: &str| {
            Button::new(label)
                .variant(ButtonVariant::Submit)
                .control_size(ControlSize::Small)
        };
        Self {
            key: key.into(),
            action: half(label),
            menu: half(menu)
                .label_with(|_, ink| icon(&ARROW_DOWN, glyph::XS).color(ink))
                .help(menu),
            inert: false,
            help: None,
        }
    }

    /// The action's glyph.
    pub fn icon(self, glyph: &'static Icon) -> Self {
        Self {
            action: self.action.icon(glyph),
            ..self
        }
    }

    /// Whether the menu is open.
    pub fn open(self, open: bool) -> Self {
        Self {
            menu: self.menu.expanded(open),
            ..self
        }
    }

    /// Dims both halves, which then ignore a press and keep their focus.
    pub fn inert(self, inert: bool) -> Self {
        Self { inert, ..self }
    }

    /// Both halves' tooltip, such as why they are inert.
    pub fn help(self, help: Option<&str>) -> Self {
        Self {
            help: help.map(str::to_owned),
            ..self
        }
    }

    /// Runs `f` when the action is pressed.
    pub fn on_press<M>(self, f: impl IntoPressHandler<M>) -> Self {
        Self {
            action: self.action.on_press(f),
            ..self
        }
    }

    /// Runs `f`, which opens the menu, when the menu half is pressed.
    pub fn on_menu<M>(self, f: impl IntoPressHandler<M>) -> Self {
        Self {
            menu: self.menu.on_press(f),
            ..self
        }
    }

    /// The two halves, drawn for `k`, the menu half inside what `menu` makes of it.
    pub fn build(self, k: &Kit, menu: impl FnOnce(El) -> El) -> El {
        let metrics = k.metrics.button.unwrap_or_else(|| ButtonMetrics::kit(k));
        let small = metrics.small;
        let corner = small.radius;
        let half = |button: Button| {
            let button = button.aria_disabled(self.inert);
            match &self.help {
                Some(help) => button.help(help.as_str()),
                None => button,
            }
        };
        let action = half(self.action)
            .build(k)
            .corners([corner, 0.0, 0.0, corner])
            .key(self.key.as_str());
        let opener = half(self.menu)
            .build(k)
            .px(space::XS)
            .corners([0.0, corner, corner, 0.0])
            .key(format!("{}-menu", self.key));
        let line = (!self.inert).then(|| {
            el().key("line")
                .w(1.0)
                .h(small.height)
                .fill(k.ext::<Extra>().primary_active)
        });
        // Unaligned, so the line runs as tall as the halves.
        row()
            .key(format!("{}-split", self.key))
            .child(action)
            .children(line)
            .child(menu(opener))
    }
}

#[cfg(test)]
mod tests {
    use super::SplitButton;
    use crate::icons::PLUS;
    use crate::kit::{Extra, kit};
    use crate::testing::window;
    use crate::tokens::space;
    use rune::{Cx, El, ElementInfo, Runtime};
    use rune_kit::{Menu, MenuItem, Placement};

    #[derive(Default)]
    struct World {
        open: bool,
        missing: bool,
        ran: Vec<&'static str>,
    }

    fn view(w: &World, cx: &mut Cx<World>) -> El {
        let k = kit(cx.system_dark());
        let mut layer = Vec::new();
        let split = SplitButton::new("add", "Add skill", "More ways to add")
            .icon(&PLUS)
            .open(w.open)
            .inert(w.missing)
            .help(w.missing.then_some("The folder is missing."))
            .on_press(|w: &mut World| w.ran.push("add"))
            .on_menu(|w: &mut World| w.open = !w.open)
            .build(&k, |half| {
                let library = MenuItem::new("From library…").on_select(|w: &mut World| {
                    w.ran.push("library");
                    w.open = false;
                });
                Menu::new("ways")
                    .trigger(half)
                    .open(w.open)
                    .placement(Placement::BottomEnd)
                    .item(library.key("library"))
                    .on_close(|w: &mut World| w.open = false)
                    .build(&k, &mut layer)
            });
        let page = rune::row().px(space::XXXL).py(space::XXXL).child(split);
        rune_kit::root(page, layer)
    }

    fn started(missing: bool, dark: bool) -> Runtime<World> {
        let mut rt = window(World::default, view, dark);
        rt.update(move |w, _| w.missing = missing);
        rt.frame(0.0);
        rt
    }

    fn find(rt: &Runtime<World>, key: &str) -> Option<ElementInfo> {
        let mut elements = rt.elements().into_iter();
        elements.find(|e| e.key.as_deref() == Some(key) && !e.exiting)
    }

    fn press(rt: &mut Runtime<World>, key: &str) {
        rt.click(key);
        rt.frame(0.0);
    }

    #[test]
    fn each_half_is_a_named_button_that_runs_its_own_press_in_both_modes() {
        for dark in [false, true] {
            let mut rt = started(false, dark);
            for name in ["Add skill", "More ways to add"] {
                assert!(rt.find_by_role("button", name).is_ok(), "{name}");
            }
            let help = find(&rt, "add-menu").and_then(|half| half.help);
            assert_eq!(help.as_deref(), Some("More ways to add"));
            press(&mut rt, "add");
            assert!(rt.state.ran == ["add"] && !rt.state.open);
            press(&mut rt, "add-menu");
            assert!(rt.state.open && find(&rt, "library").is_some());
            press(&mut rt, "library");
            assert_eq!(rt.state.ran, ["add", "library"]);
        }
    }

    #[test]
    fn the_halves_join_at_a_line_in_the_pressed_fill_as_tall_as_they_are() {
        for dark in [false, true] {
            let rt = started(false, dark);
            let drawn = ["add", "line", "add-menu"].map(|key| find(&rt, key));
            let [Some(add), Some(line), Some(menu)] = drawn else {
                panic!("both halves and their line show");
            };
            let end = |e: &ElementInfo| e.rect[0] + e.rect[2];
            assert_eq!((end(&add), end(&line)), (line.rect[0], menu.rect[0]));
            let heights = [&line, &menu].map(|e| e.rect[3]);
            assert!(add.rect[3] > 0.0);
            assert_eq!(heights, [add.rect[3]; 2]);
            let pressed = kit(dark).ext::<Extra>().primary_active;
            assert_eq!(line.effective_fill, Some(pressed));
        }
    }

    #[test]
    fn inert_halves_say_why_and_ignore_a_press() {
        let mut rt = started(true, false);
        for key in ["add", "add-menu"] {
            let half = find(&rt, key);
            let why = half.as_ref().and_then(|half| half.help.as_deref());
            assert_eq!(why, Some("The folder is missing."));
            assert!(half.is_some_and(|half| half.disabled), "{key}");
            press(&mut rt, key);
        }
        assert!(rt.state.ran.is_empty() && !rt.state.open);
        assert!(find(&rt, "line").is_none(), "no line between dimmed halves");
    }
}
