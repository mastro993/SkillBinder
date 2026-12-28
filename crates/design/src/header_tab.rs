//! Atom. A page header's tab, such as a Library folder or a Settings section: a small ghost button
//! in the muted ink, and the chosen one in the text ink on the muted fill. [`tab_divider`] parts
//! the first tab, which shows everything, from the rest.

use crate::tokens::space;
use rune::{El, Tx, el};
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
    let selected = state == TabState::Selected;
    let fill = k.c.hover;
    let tab = match selected {
        true => Button::new(name)
            .variant(ButtonVariant::Ghost)
            .skin_with(move |skin| ButtonSkin { fill, ..skin }),
        false => Button::new(name).variant(ButtonVariant::GhostMuted),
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
    use super::{TabState, header_tab, tab_divider};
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
        row()
            .role("tablist")
            .child(all)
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
}
