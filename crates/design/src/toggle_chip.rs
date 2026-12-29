//! Atom. A chip a press turns on and off: outlined while off and `accent-soft` while on, as the
//! Updates chip, or with a dashed off outline for a choice that is not applied yet, as the
//! placement popover's pills. A toggle button: Tab reaches it, Enter and Space press it, and it
//! is a button with a pressed state. Hover adds the `muted` fill to an off chip, and the hand
//! cursor shows, unless the chip is inert.

use crate::chip::ChipTone;
use crate::library::{DASH, DASH_GAP, DASHED_INK};
use crate::tokens::{radius, space};
use rune::{Cursor, El, IntoPressHandler, row};
use rune_kit::{Acts, FocusRingMetrics, Kit, headless::Button};

/// A chip a press turns on and off, built with [`ToggleChip::build`].
pub struct ToggleChip {
    key: String,
    on: bool,
    dashed: bool,
    inert: bool,
    label: Option<String>,
    help: Option<String>,
    children: Vec<El>,
    acts: Acts,
}

impl ToggleChip {
    /// The chip keyed `key`, on when `on`.
    pub fn new(key: impl Into<String>, on: bool) -> Self {
        Self {
            key: key.into(),
            on,
            dashed: false,
            inert: false,
            label: None,
            help: None,
            children: Vec::new(),
            acts: Acts::new(),
        }
    }

    /// Draws the off chip inside a dashed outline, for a choice that is not applied yet.
    pub fn dashed(self, dashed: bool) -> Self {
        Self { dashed, ..self }
    }

    /// Draws the chip with no hover or hand cursor and ignores a press, for a chip a press would
    /// do nothing to, such as while the app is busy. It keeps its focus.
    pub fn inert(self, inert: bool) -> Self {
        Self { inert, ..self }
    }

    /// Names the chip for assistive technology.
    pub fn label(self, label: impl Into<String>) -> Self {
        Self {
            label: Some(label.into()),
            ..self
        }
    }

    /// The tooltip.
    pub fn help(self, help: impl Into<String>) -> Self {
        Self {
            help: Some(help.into()),
            ..self
        }
    }

    /// Adds a child: the chip's glyph, logo, or label, in the order added.
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    /// Runs `handler` on the app's state, and its transaction if it takes one, when a press, or
    /// Enter or Space, toggles the chip.
    pub fn on_press<M>(mut self, handler: impl IntoPressHandler<M>) -> Self {
        self.acts.press_handler(handler.into_tx_handler());
        self
    }

    /// The chip, drawn for `k`.
    pub fn build(self, k: &Kit) -> El {
        let tone = if self.on {
            ChipTone::Accent
        } else {
            ChipTone::Outline
        };
        let shape = row()
            .items_center()
            .gap(space::XS)
            .px(space::MD)
            .py(space::XXS)
            .radius(radius::FULL)
            .fill(tone.fill(k))
            .children(self.children);
        let shape = match (self.on, self.dashed) {
            (true, _) => shape,
            (false, true) => shape
                .border(1.0, k.c.text_base.alpha(DASHED_INK))
                .border_dash(DASH, DASH_GAP),
            (false, false) => shape.border(1.0, k.c.border_base),
        };
        let shape = if self.inert {
            shape
        } else {
            let hover = if self.on { tone.fill(k) } else { k.c.hover };
            shape.cursor(Cursor::Pointer).hover_fill(hover)
        };
        let ring = k
            .metrics
            .focus_ring
            .unwrap_or_else(|| FocusRingMetrics::kit(k));
        let mut button = Button::new(shape).pressed(self.on);
        if !self.inert {
            button = button.with_acts(self.acts);
        }
        if let Some(label) = self.label {
            button = button.label(label);
        }
        let chip = k.focus_ring(button.build(), ring.width, ring.offset);
        let chip = match self.help {
            Some(help) => chip.help(help),
            None => chip,
        };
        chip.key(self.key)
    }
}

#[cfg(test)]
mod tests {
    use super::ToggleChip;
    use crate::chip::ChipTone;
    use crate::kit::{Extra, kit};
    use rune::rune_json::Value;
    use rune::{Cursor, Cx, El, Env, Key, KeyEvent, Mods, Runtime, text};

    /// What the chips' presses did.
    #[derive(Default)]
    struct World {
        dark: bool,
        updates: bool,
        pill: bool,
        busy: bool,
        presses: usize,
    }

    fn view(w: &World, _: &mut Cx<World>) -> El {
        let k = kit(w.dark);
        let label = |s: &str| ChipTone::Outline.label(s, &k);
        let updates = ToggleChip::new("updates", w.updates)
            .label("Updates")
            .help("Updates")
            .child(label("3"))
            .on_press(|w: &mut World| w.updates = !w.updates);
        let pill = ToggleChip::new("pill", w.pill)
            .dashed(true)
            .label("Universal")
            .inert(w.busy)
            .child(label("Universal"))
            .on_press(|w: &mut World| {
                w.pill = !w.pill;
                w.presses += 1;
            });
        rune::row()
            .gap(8.0)
            .items_center()
            .child(updates.build(&k))
            .child(pill.build(&k))
            .child(text("after").key("after"))
    }

    fn runtime(dark: bool) -> Runtime<World> {
        started(World {
            dark,
            ..World::default()
        })
    }

    fn started(world: World) -> Runtime<World> {
        let dark = world.dark;
        let mut rt = Runtime::new(world, view, (320.0, 120.0), Env::new(dark, 1.0));
        rt.frame(0.0);
        rt.settle_all();
        rt.frame(1.0 / 60.0);
        rt
    }

    fn send(rt: &mut Runtime<World>, key: Key) {
        rt.key(KeyEvent {
            key,
            mods: Mods::default(),
        });
        rt.frame(1.0 / 60.0);
    }

    fn node<'a>(tree: &'a Value, key: &str) -> Option<&'a Value> {
        if tree.get("key").and_then(Value::as_str) == Some(key) {
            return Some(tree);
        }
        tree.get("children")?
            .as_array()?
            .iter()
            .find_map(|c| node(c, key))
    }

    fn states(rt: &Runtime<World>, key: &str) -> Vec<String> {
        let tree = rt.accessibility_json();
        let list = node(&tree, key).and_then(|n| n.get("states")?.as_array());
        let all = list.into_iter().flatten().filter_map(Value::as_str);
        all.filter(|s| *s != "focused").map(str::to_owned).collect()
    }

    fn find(rt: &Runtime<World>, key: &str) -> Option<rune::ElementInfo> {
        rt.elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some(key))
    }

    fn centre(rt: &Runtime<World>, key: &str) -> (f32, f32) {
        let rect = find(rt, key).map_or([0.0; 4], |e| e.rect);
        (rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0)
    }

    #[test]
    fn it_is_a_named_button_with_a_pressed_state_in_both_modes() {
        for dark in [false, true] {
            let mut rt = runtime(dark);
            assert_eq!(states(&rt, "updates"), ["unchecked"]);
            let tree = rt.accessibility_json();
            let chip = node(&tree, "updates");
            assert_eq!(chip.and_then(|n| n.get("role")?.as_str()), Some("button"));
            assert_eq!(chip.and_then(|n| n.get("name")?.as_str()), Some("Updates"));
            assert_eq!(
                find(&rt, "updates").and_then(|e| e.help),
                Some("Updates".into())
            );
            send(&mut rt, Key::Tab);
            send(&mut rt, Key::Enter);
            assert!(rt.state.updates);
            assert_eq!(states(&rt, "updates"), ["checked"]);
            send(&mut rt, Key::Text(" ".into()));
            assert!(!rt.state.updates);
            assert_eq!(states(&rt, "updates"), ["unchecked"]);
        }
    }

    #[test]
    fn a_pointer_press_toggles_it() {
        let mut rt = runtime(false);
        let (x, y) = centre(&rt, "pill");
        rt.pointer_move(x, y);
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        assert!(rt.state.pill);
    }

    #[test]
    fn off_is_outlined_dashed_when_asked_and_on_is_accent_soft_in_both_modes() {
        for dark in [false, true] {
            let k = kit(dark);
            let rt = runtime(dark);
            let dashed = k.c.text_base.alpha(crate::library::DASHED_INK);
            let (updates, pill) = (find(&rt, "updates"), find(&rt, "pill"));
            assert_eq!(
                updates.as_ref().and_then(|e| e.border_color),
                Some(k.c.border_base)
            );
            assert_eq!(pill.as_ref().and_then(|e| e.border_color), Some(dashed));
            assert_eq!(updates.and_then(|e| e.effective_fill), Some(k.c.page));
            let rt = started(World {
                dark,
                updates: true,
                pill: true,
                ..World::default()
            });
            let soft = Some(k.ext::<Extra>().accent_soft);
            let on = |key| find(&rt, key).map(|e| (e.effective_fill, e.border_color));
            assert_eq!(on("updates"), Some((soft, None)));
            assert_eq!(
                on("pill"),
                Some((soft, None)),
                "a dashed chip is solid while on"
            );
        }
    }

    #[test]
    fn an_off_chip_takes_the_muted_fill_and_the_hand_cursor_under_the_pointer() {
        let k = kit(false);
        let mut rt = runtime(false);
        let (x, y) = centre(&rt, "pill");
        rt.pointer_move(x, y);
        rt.frame(1.0 / 60.0);
        rt.settle_all();
        assert_eq!(rt.cursor(), Cursor::Pointer);
        assert_eq!(
            find(&rt, "pill").and_then(|e| e.effective_fill),
            Some(k.c.hover)
        );
    }

    #[test]
    fn an_inert_chip_ignores_a_press_keeps_its_focus_and_shows_neither_hover_nor_hand() {
        let k = kit(false);
        let mut rt = started(World {
            busy: true,
            ..World::default()
        });
        send(&mut rt, Key::Tab);
        send(&mut rt, Key::Tab);
        assert!(
            find(&rt, "pill").is_some_and(|e| e.focusable && e.focused),
            "it keeps focus"
        );
        send(&mut rt, Key::Enter);
        assert_eq!(rt.state.presses, 0, "the key press is ignored");
        let (x, y) = centre(&rt, "pill");
        rt.pointer_move(x, y);
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.presses, 0, "the pointer press is ignored");
        assert_ne!(rt.cursor(), Cursor::Pointer);
        assert_eq!(
            find(&rt, "pill").and_then(|e| e.effective_fill),
            Some(k.c.page)
        );
    }
}
