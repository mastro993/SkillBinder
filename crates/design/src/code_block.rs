//! Molecule. A command to copy: the command in `mono-sm` on the `muted` fill, wrapping, with
//! Kit's copy button at its end, which reads Copied behind a check while `copied`.

use crate::tokens::{radius, space, text as style};
use rune::{El, Tx, row, text};
use rune_kit::{ButtonVariant, ControlSize, CopyButton, Kit};

/// The block keyed `key` holding `command`. Copy, keyed `{key}-copy`, puts the command on the
/// clipboard, then runs `on_copy` on the app's state `S`, which remembers for a moment that it is
/// `copied`.
pub fn code_block<S: 'static>(
    key: &str,
    command: &str,
    copied: bool,
    on_copy: impl Fn(&mut S, &mut Tx) + 'static,
    k: &Kit,
) -> El {
    let copy = CopyButton::new(command)
        .show_label(true)
        .label("Copy")
        .variant(ButtonVariant::Ghost)
        .control_size(ControlSize::Small)
        .copied(copied)
        .on_copy(on_copy)
        .build(k)
        .key(format!("{key}-copy"));
    let line = text(command)
        .key(format!("{key}-command"))
        .font(style::MONO_SM)
        .color(k.c.text_base)
        .wrap()
        .grow(1.0)
        .min_w(0.0);
    row()
        .key(key)
        .w_full()
        .items_center()
        .gap(space::MD)
        .pl(space::LG)
        .pr(space::XS)
        .py(space::XS)
        .radius(radius::MD)
        .fill(k.c.hover)
        .child(line)
        .child(copy)
}

#[cfg(test)]
mod tests {
    use super::code_block;
    use crate::kit::kit;
    use crate::testing::window;
    use rune::{Cx, El, ElementInfo, Runtime};

    const COMMAND: &str = "sudo apt install git";

    fn view(copied: &bool, cx: &mut Cx<bool>) -> El {
        let k = kit(cx.system_dark());
        let on_copy = |copied: &mut bool, _: &mut _| *copied = true;
        code_block("git", COMMAND, *copied, on_copy, &k)
    }

    fn find(rt: &Runtime<bool>, key: &str) -> ElementInfo {
        let found = rt.elements().into_iter();
        let mut keyed = found.filter(|e| e.key.as_deref() == Some(key));
        keyed.next().unwrap_or_else(|| panic!("{key} shows"))
    }

    #[test]
    fn copy_puts_the_command_on_the_clipboard_then_reads_copied_in_both_modes() {
        for dark in [false, true] {
            let mut rt = window(|| false, view, dark);
            let clipboard = rune::clipboard::memory();
            rt.use_clipboard(&clipboard);
            let command = find(&rt, "git-command");
            assert_eq!(command.text.as_deref(), Some(COMMAND));
            assert_eq!(find(&rt, "git").effective_fill, Some(kit(dark).c.hover));
            let named = |rt: &Runtime<bool>| find(rt, "git-copy").accessible_name;
            assert_eq!(named(&rt).as_deref(), Some("Copy"));

            rt.click("git-copy");
            rt.frame(1.0 / 60.0);
            assert_eq!(
                clipboard.text().as_deref().map(String::as_str),
                Some(COMMAND)
            );
            assert!(rt.state, "it tells the app");
            assert_eq!(named(&rt).as_deref(), Some("Copied"));
        }
    }
}
