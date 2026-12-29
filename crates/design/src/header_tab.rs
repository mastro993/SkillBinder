//! Atom. A page header's tab, such as a Library folder or a Settings section: a small ghost button
//! in the muted ink, and the chosen one in the text ink on the muted fill. [`counted_header_tab`]
//! adds a glyph before the name and a count after it, as Library's Plugins tab does.
//! [`tab_divider`] parts the first tabs, which show everything, from the rest.

use crate::tokens::{icon as glyph, space, text as style};
use rune::{El, Icon, Tx, el, icon, text};
use rune_kit::{Button, ButtonSkin, ButtonVariant, ControlSize, Kit};

/// How a header tab stands.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TabState {
    /// Choosing it shows what it names.
    Idle,
    /// The page shows what it names.
    Selected,
    /// Nothing to show: it fades and ignores a press.
    Inactive,
}

/// The tab reading `name`, which runs `on_press` on the app's state `S` unless inactive. The
/// caller keys it, inside an element with the `tablist` role.
pub fn header_tab<S: 'static>(
    name: &str,
    state: TabState,
    on_press: impl Fn(&mut S, &mut Tx) + 'static,
    k: &Kit,
) -> El {
    tab(Button::new(name), state, on_press, k)
}

/// [`header_tab`] with the glyph `art` before its name and `count` after it, a text keyed
/// `count_key` in the tab's ink. The tab's accessible name is its name alone.
pub fn counted_header_tab<S: 'static>(
    name: &str,
    art: &'static Icon,
    (count_key, count): (&str, usize),
    state: TabState,
    on_press: impl Fn(&mut S, &mut Tx) + 'static,
    k: &Kit,
) -> El {
    let count_key = count_key.to_owned();
    let button = Button::new(name)
        .leading_with(move |ink| icon(art, glyph::SM).color(ink).a11y_hidden())
        .trailing_with(move |ink| {
            let count = text(count.to_string()).key(count_key.as_str());
            count.font(style::CAPTION).color(ink)
        });
    tab(button, state, on_press, k)
}

fn tab<S: 'static>(
    button: Button,
    state: TabState,
    on_press: impl Fn(&mut S, &mut Tx) + 'static,
    k: &Kit,
) -> El {
    let selected = state == TabState::Selected;
    let fill = k.c.hover;
    let tab = match selected {
        true => button
            .variant(ButtonVariant::Ghost)
            .skin_with(move |skin| ButtonSkin { fill, ..skin }),
        false => button.variant(ButtonVariant::GhostMuted),
    };
    tab.control_size(ControlSize::Small)
        .aria_disabled(state == TabState::Inactive)
        .on_press(on_press)
        .build(k)
        .role("tab")
        .a11y_selected(selected)
}

/// The line between the first tab and the rest.
pub fn tab_divider(k: &Kit) -> El {
    el().w(1.0).h(space::LG).fill(k.c.border_base)
}

#[cfg(test)]
mod tests {
    use super::{TabState, counted_header_tab, header_tab, tab_divider};
    use crate::icons::PUZZLE;
    use crate::kit::kit;
    use crate::testing::window;
    use rune::{Cx, El, ElementInfo, Runtime, row};

    const TABS: [(&str, TabState); 3] = [
        ("All", TabState::Selected),
        ("Agents", TabState::Idle),
        ("Updates", TabState::Inactive),
    ];

    fn view(_: &Option<&'static str>, cx: &mut Cx<Option<&'static str>>) -> El {
        let k = kit(cx.system_dark());
        let tabs = TABS.map(|(name, state)| {
            let choose = move |chosen: &mut Option<&'static str>, _: &mut _| *chosen = Some(name);
            header_tab(name, state, choose, &k).key(name)
        });
        let [all, agents, updates] = tabs;
        let choose = |chosen: &mut Option<&'static str>, _: &mut _| *chosen = Some("Plugins");
        let count = ("plugins-count", 12);
        let plugins = counted_header_tab("Plugins", &PUZZLE, count, TabState::Idle, choose, &k);
        row()
            .role("tablist")
            .child(all)
            .child(plugins.key("Plugins"))
            .child(tab_divider(&k).key("divider"))
            .child(agents)
            .child(updates)
    }

    fn find(rt: &Runtime<Option<&'static str>>, key: &str) -> ElementInfo {
        let mut elements = rt.elements().into_iter();
        let found = elements.find(|element| element.key.as_deref() == Some(key));
        found.unwrap_or_else(|| panic!("{key} shows"))
    }

    #[test]
    fn each_tab_is_named_and_only_an_active_one_takes_a_press_in_both_modes() {
        for dark in [false, true] {
            let mut rt = window(|| None, view, dark);
            for (name, state) in TABS {
                let tab = find(&rt, name);
                assert_eq!(tab.role, "tab");
                assert_eq!(tab.accessible_name.as_deref(), Some(name));
                assert_eq!(tab.disabled, state == TabState::Inactive, "{name}");
            }
            let fill = |key| find(&rt, key).effective_fill;
            let muted = Some(kit(dark).c.hover);
            assert_eq!(fill("All"), muted, "the chosen one fills");
            assert_ne!(fill("Agents"), muted);
            assert_eq!(find(&rt, "divider").rect[2], 1.0);
            rt.click("Updates");
            rt.frame(1.0 / 60.0);
            assert_eq!(rt.state, None, "an inactive tab ignores a press");
            rt.click("Agents");
            rt.frame(1.0 / 60.0);
            assert_eq!(rt.state, Some("Agents"));
        }
    }

    #[test]
    fn a_counted_tab_is_named_by_its_name_and_shows_its_count() {
        let mut rt = window(|| None, view, false);
        let plugins = find(&rt, "Plugins");
        assert_eq!(plugins.role, "tab");
        assert_eq!(plugins.accessible_name.as_deref(), Some("Plugins"));
        assert_eq!(find(&rt, "plugins-count").text.as_deref(), Some("12"));
        rt.click("Plugins");
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state, Some("Plugins"));
    }
}
