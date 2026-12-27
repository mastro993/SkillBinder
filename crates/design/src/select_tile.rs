//! Molecule. A tile that is picked whole: a `border` outline rounded `lg` around optional media,
//! such as a logo, a `title-sm` name that wraps, and an optional line under it, with its indicator
//! at the top right. It fills its share of a row and stretches to the row's height.
//!
//! A tile that picks several is a checkbox, and one that picks one of a set is a radio, drawn with
//! Kit's own indicator: a click, or Space while it has focus, picks it, and the focus ring shows on
//! the tile. A picked tile is outlined 2 points in `primary`. A tile with a corner, such as a
//! connected mark or a spinner, shows it in place of the indicator and is no control; so is a tile
//! with nothing to run, which shows its indicator as a picture.

use crate::tokens::{radius, space, text as style};
use rune::{Cursor, El, col, el, row, text};
use rune_kit::{Acts, Checkbox, FocusRingMetrics, Kit, RadioItem, headless};

/// How wide a tile's outline is, plain and picked. An outline is drawn inside the tile, so
/// picking one never moves its content.
const OUTLINE: f32 = 1.0;
const PICKED: f32 = space::XXS;

/// What a tile picks.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Pick {
    /// One of several that are each on or off.
    Many,
    /// One of a set.
    One,
}

/// A tile that is picked whole, built with [`SelectTile::build`].
pub struct SelectTile {
    key: String,
    pick: Pick,
    name: String,
    selected: bool,
    media: Option<El>,
    detail: Option<El>,
    description: Option<String>,
    corner: Option<El>,
    acts: Option<Acts>,
}

impl SelectTile {
    /// The tile keyed `key`, named `name`, that turns on and off among others.
    pub fn checkbox(key: impl Into<String>, name: impl Into<String>, selected: bool) -> Self {
        Self::new(key.into(), name.into(), selected, Pick::Many)
    }

    /// The tile keyed `key`, named `name`, that is one radio of a set.
    pub fn radio(key: impl Into<String>, name: impl Into<String>, selected: bool) -> Self {
        Self::new(key.into(), name.into(), selected, Pick::One)
    }

    fn new(key: String, name: String, selected: bool, pick: Pick) -> Self {
        Self {
            key,
            pick,
            name,
            selected,
            media: None,
            detail: None,
            description: None,
            corner: None,
            acts: None,
        }
    }

    /// Shows `media`, such as a logo, above the name.
    pub fn media(self, media: El) -> Self {
        Self {
            media: Some(media),
            ..self
        }
    }

    /// The line under the name, such as a muted folder, which assistive technology reads as
    /// `description`.
    pub fn detail(self, detail: El, description: impl Into<String>) -> Self {
        Self {
            detail: Some(detail),
            description: Some(description.into()),
            ..self
        }
    }

    /// Shows `corner` in place of the indicator; the tile is then no control.
    pub fn corner(self, corner: El) -> Self {
        Self {
            corner: Some(corner),
            ..self
        }
    }

    /// Runs `f` on the app's state `S` when the tile is picked, or toggled for a checkbox.
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        let mut acts = Acts::new();
        acts.press(f);
        self.acts = Some(acts);
        self
    }

    /// The tile, drawn for `k`.
    pub fn build(self, k: &Kit) -> El {
        let Self {
            key,
            pick,
            name,
            selected,
            media,
            detail,
            description,
            corner,
            acts,
        } = self;
        let acts = acts.filter(|_| corner.is_none());
        let words = col()
            .w_full()
            .min_w(0.0)
            .gap(space::XXS)
            .child(
                text(name.as_str())
                    .key(format!("{key}-name"))
                    .font(style::TITLE_SM)
                    .color(k.c.text_base)
                    .wrap(),
            )
            .children(detail);
        let content = col()
            .grow(1.0)
            .min_w(0.0)
            .gap(space::MD)
            .children(media)
            .child(words);
        let corner = corner.unwrap_or_else(|| indicator(pick, selected, k));
        let (width, outline) = match selected {
            true => (PICKED, k.c.bg_accent),
            false => (OUTLINE, k.c.border_weak),
        };
        let shape = row()
            .grow(1.0)
            .min_w(0.0)
            .items_start()
            .gap(space::MD)
            .padding(space::LG)
            .radius(radius::LG)
            .fill(k.c.page)
            .border(width, outline)
            .child(content)
            .child(corner);
        let Some(acts) = acts else {
            let shape = shape.role("group").label(name);
            let shape = match description {
                Some(description) => shape.description(description),
                None => shape,
            };
            return shape.key(key);
        };
        let shape = shape.cursor(Cursor::Pointer);
        let tile = match pick {
            Pick::Many => {
                let tile = headless::Checkbox::new(selected, shape).label(name);
                let tile = match description {
                    Some(description) => tile.description(description),
                    None => tile,
                };
                tile.with_acts(acts).build()
            }
            Pick::One => {
                let tile = headless::RadioItem::new(key.as_str(), name)
                    .checked(selected)
                    .visual(shape);
                let tile = match description {
                    Some(description) => tile.description(description),
                    None => tile,
                };
                tile.with_acts(acts).build()
            }
        };
        let ring = k
            .metrics
            .focus_ring
            .unwrap_or_else(|| FocusRingMetrics::kit(k));
        k.focus_ring(tile, ring.width, ring.offset).key(key)
    }
}

/// Kit's own checkbox or radio as a picture: the tile is the control, so the indicator takes no
/// focus or press and says nothing.
fn indicator(pick: Pick, selected: bool, k: &Kit) -> El {
    let drawn = match pick {
        Pick::Many => Checkbox::new(selected).build(k),
        Pick::One => RadioItem::new("", selected).hide_label().build(k),
    };
    el().child(drawn.focusable(false)).a11y_hidden()
}

#[cfg(test)]
mod tests {
    use super::SelectTile;
    use crate::kit::kit;
    use crate::testing::window;
    use rune::rune_json::Value;
    use rune::{Cx, El, ElementInfo, Key, KeyEvent, Mods, Runtime, row, text};

    /// What the tiles' picks did.
    struct World {
        dark: bool,
        on: bool,
        side: usize,
    }

    fn world(dark: bool) -> Runtime<World> {
        let init = match dark {
            true => || World {
                dark: true,
                on: false,
                side: 0,
            },
            false => || World {
                dark: false,
                on: false,
                side: 0,
            },
        };
        window(init, view, dark)
    }

    fn view(w: &World, _: &mut Cx<World>) -> El {
        let k = kit(w.dark);
        let folder = || text("~/.claude/skills").key("folder");
        let claude = SelectTile::checkbox("claude", "Claude Code", w.on)
            .media(text("logo").key("logo"))
            .detail(folder(), "~/.claude/skills")
            .on_select(|w: &mut World| w.on = !w.on);
        let connected = SelectTile::checkbox("codex", "Codex", true)
            .corner(text("Connected").key("connected"))
            .on_select(|w: &mut World| w.on = !w.on);
        let picture = SelectTile::checkbox("cursor", "Cursor", true);
        let sides = [("mine", "This device"), ("theirs", "The remote")];
        let sides = sides.into_iter().enumerate().map(|(index, (key, name))| {
            SelectTile::radio(key, name, w.side == index)
                .on_select(move |w: &mut World| w.side = index)
                .build(&k)
        });
        rune::col()
            .w_full()
            .gap(8.0)
            .child(
                row()
                    .w_full()
                    .gap(8.0)
                    .child(claude.build(&k))
                    .child(connected.build(&k))
                    .child(picture.build(&k)),
            )
            .child(row().w_full().gap(8.0).children(sides))
    }

    fn find(rt: &Runtime<World>, key: &str) -> ElementInfo {
        let found = rt.elements().into_iter();
        let mut keyed = found.filter(|e| e.key.as_deref() == Some(key));
        keyed.next().unwrap_or_else(|| panic!("{key} shows"))
    }

    fn node(tree: &Value, key: &str) -> Option<Value> {
        if tree["key"] == key {
            return Some(tree.clone());
        }
        let children = tree["children"].as_array()?;
        children.iter().find_map(|child| node(child, key))
    }

    fn read(rt: &Runtime<World>, key: &str) -> Value {
        node(&rt.accessibility_json(), key).unwrap_or_else(|| panic!("{key} is read"))
    }

    fn checked(rt: &Runtime<World>, key: &str) -> bool {
        let read = read(rt, key);
        let states = read["states"].as_array();
        states.is_some_and(|states| states.iter().any(|state| state == "checked"))
    }

    fn press(rt: &mut Runtime<World>, key: Key) {
        rt.key(KeyEvent {
            key,
            mods: Mods::default(),
        });
        rt.frame(1.0 / 60.0);
    }

    #[test]
    fn a_checkbox_tile_is_one_named_checkbox_a_click_or_space_toggles_in_both_modes() {
        for dark in [false, true] {
            let mut rt = world(dark);
            let tile = read(&rt, "claude");
            assert_eq!(tile["role"], "check-box");
            assert_eq!(tile["name"], "Claude Code");
            assert_eq!(tile["description"], "~/.claude/skills");
            assert!(!checked(&rt, "claude"));
            rt.click("folder");
            rt.frame(1.0 / 60.0);
            assert!(rt.state.on, "a press anywhere on it toggles it");
            assert!(checked(&rt, "claude"));
            press(&mut rt, Key::Text(" ".into()));
            assert!(!rt.state.on, "Space toggles the focused tile");
        }
    }

    #[test]
    fn the_indicator_takes_no_focus_of_its_own() {
        let mut rt = world(false);
        let mut focused = Vec::new();
        for _ in 0..3 {
            press(&mut rt, Key::Tab);
            let at = rt.elements().into_iter().find(|element| element.focused);
            focused.extend(at.and_then(|element| element.key));
        }
        assert_eq!(focused, ["claude", "mine", "theirs"], "each tile once");
    }

    #[test]
    fn a_picked_tile_is_outlined_in_primary_and_its_content_stays_put() {
        for dark in [false, true] {
            let k = kit(dark);
            let mut rt = world(dark);
            let plain = (find(&rt, "claude"), find(&rt, "claude-name").rect);
            assert_eq!(plain.0.border_color, Some(k.c.border_weak));
            rt.click("claude");
            rt.frame(1.0 / 60.0);
            rt.settle_all();
            rt.frame(1.0 / 60.0);
            let picked = (find(&rt, "claude"), find(&rt, "claude-name").rect);
            assert_eq!(picked.0.border_color, Some(k.c.bg_accent));
            assert_eq!((plain.0.rect, plain.1), (picked.0.rect, picked.1));
        }
    }

    #[test]
    fn a_tile_with_a_corner_or_nothing_to_run_is_no_control() {
        let mut rt = world(false);
        for key in ["codex", "cursor"] {
            let tile = read(&rt, key);
            assert_eq!(tile["role"], "group", "{key}");
            assert!(!find(&rt, key).focusable, "{key}");
            rt.click(key);
            rt.frame(1.0 / 60.0);
            assert!(!rt.state.on, "{key} toggles nothing");
        }
        assert_eq!(read(&rt, "codex")["name"], "Codex");
        assert_eq!(find(&rt, "connected").text.as_deref(), Some("Connected"));
    }

    #[test]
    fn a_radio_tile_picks_one_of_its_set() {
        let mut rt = world(false);
        assert_eq!(read(&rt, "mine")["role"], "radio-button");
        assert!(checked(&rt, "mine") && !checked(&rt, "theirs"));
        rt.click("theirs");
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.side, 1);
        assert!(!checked(&rt, "mine") && checked(&rt, "theirs"));
    }

    #[test]
    fn tiles_share_a_row_evenly_and_stretch_to_its_height() {
        let rt = world(false);
        let [claude, codex, cursor] = ["claude", "codex", "cursor"].map(|key| find(&rt, key).rect);
        assert_eq!((claude[2], claude[3]), (codex[2], codex[3]));
        assert_eq!((claude[2], claude[3]), (cursor[2], cursor[3]));
    }
}
