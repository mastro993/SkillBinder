//! The dialog's frame (D1, D10, D12): Kit's dialog titled Import skills at most of the window,
//! holding Scanning…, the reason a scan failed, No new skills found., or the search over the
//! list, which scrolls under it, then the footer. A press outside does nothing.

use super::{End, ImportSkills, Phase, edit, import, prepare, rows};
use crate::dialogs::close;
use crate::pages::import::list::{Selection, import_label};
use crate::state::State;
use rune::{El, ScrollSpec, col, el, row, text};
use rune_kit::{Button, ButtonVariant, Checkbox, Dialog, Kit, Spinner, TextInput};
use skillbinder_design::dialog::{SEARCH_WIDTH, window_sized};
use skillbinder_design::icons::SEARCH;
use skillbinder_design::notice::{danger_notice, warning_notice};
use skillbinder_design::tokens::{icon as glyph, space, text as style};
use skillbinder_proto::{FoundImport, MAX_IMPORT};

/// The open dialog in a window `window` wide and tall.
pub(in crate::dialogs) fn view(
    s: &State,
    dialog: &ImportSkills,
    window: (f32, f32),
    k: &Kit,
    layer: &mut Vec<El>,
) {
    let (width, height) = window_sized(window);
    let body = match &dialog.phase {
        Phase::Scanning => centered(
            row()
                .gap(space::SM)
                .items_center()
                .child(Spinner::new().build(k))
                .child(message("Scanning…", "import-scanning", k)),
        ),
        Phase::Failed(reason) => centered(danger_notice(
            "import-failed",
            format!("Couldn't scan: {reason}"),
            k,
        )),
        Phase::Empty => centered(message("No new skills found.", "import-empty", k)),
        Phase::Ready(found) => ready(s, dialog, found, k),
    };
    Dialog::new("import-skills", "Import skills")
        .open(true)
        .width(width)
        .height(height)
        .click_outside(false)
        .on_close(close)
        .focus_return(dialog.opener.as_str())
        .child(body)
        .footer(footer(s, dialog, k))
        .build(k, layer);
}

/// A `body-md` line in the muted tone, keyed `key`.
fn message(line: &str, key: &str, k: &Kit) -> El {
    text(line)
        .key(key)
        .font(style::BODY_MD)
        .color(k.c.text_muted)
}

/// `content` in the middle of the dialog's body.
fn centered(content: El) -> El {
    col().w_full().grow(1.0).min_h(0.0).center().child(content)
}

/// The search and, once Import was refused because the list changed, the line saying so, over
/// the list, which scrolls on its own (D2, D11).
fn ready(s: &State, dialog: &ImportSkills, found: &FoundImport, k: &Kit) -> El {
    let search = TextInput::new(&dialog.search)
        .placeholder("Search found skills")
        .label("Search found skills")
        .leading_icon(&SEARCH)
        .leading_icon_size(glyph::SM)
        .width(Some(SEARCH_WIDTH))
        .on_edit_opt(|s: &mut State| super::open_in(s.window.as_mut()).map(|d| &mut d.search))
        .build(k)
        .key("import-search");
    let changed = dialog.changed.then(|| changed_line(k));
    let top = col()
        .px(space::XL)
        .gap(space::LG)
        .child(search)
        .children(changed);
    let list = col()
        .key("import-scroll")
        .w_full()
        .grow(1.0)
        .shrink()
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .scroll_edge_fade(space::XL)
        .child(
            col()
                .px(space::XL)
                .pb(space::XL)
                .child(rows::view(s, dialog, found, k)),
        );
    col()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .pt(space::XL)
        .gap(space::LG)
        .child(top)
        .child(list)
}

/// The line saying Import was refused because the list changed (D11).
pub(crate) fn changed_line(k: &Kit) -> El {
    let line = "The list changed since the scan. Check it and import again.";
    warning_notice("import-changed", line, k)
}

/// The footer of each phase: Close and Retry once a scan failed, Close once it found nothing,
/// else the cap note or the acknowledgement at the start, then Cancel and Import, or Done, at the
/// end.
fn footer(s: &State, dialog: &ImportSkills, k: &Kit) -> El {
    let bar = row()
        .w_full()
        .padding(space::XL)
        .gap(space::MD)
        .items_center();
    let button = |label: &str, key: &str, variant| {
        Button::new(label)
            .variant(variant)
            .on_press(close)
            .build(k)
            .key(key)
    };
    let found = match &dialog.phase {
        Phase::Failed(_) => {
            let retry = Button::new("Retry")
                .variant(ButtonVariant::Submit)
                .on_press(prepare)
                .build(k)
                .key("import-retry");
            let close = button("Close", "import-close", ButtonVariant::Neutral);
            return bar.justify_end().child(close).child(retry);
        }
        Phase::Empty => {
            let close = button("Close", "import-close", ButtonVariant::Submit);
            return bar.justify_end().child(close);
        }
        Phase::Scanning => None,
        Phase::Ready(found) => Some(found),
    };
    let chosen = found.map(|found| dialog.chosen(found, &s.snapshot));
    let note = chosen.as_ref().and_then(|chosen| notice(dialog, chosen, k));
    let bar = bar.children(note).child(el().grow(1.0));
    if dialog.end == End::Done {
        return bar.child(button("Done", "import-done", ButtonVariant::Submit));
    }
    let count = chosen.as_ref().map_or(0, |chosen| chosen.ids.len());
    let ready = chosen
        .as_ref()
        .is_some_and(|chosen| chosen.ready(dialog.acknowledge_invalid));
    let busy = dialog.busy() || s.gate.blocked(&s.snapshot);
    let variant = match dialog.refreshing() {
        true => ButtonVariant::Loading,
        false => ButtonVariant::Submit,
    };
    let apply = Button::new(import_label(count))
        .variant(variant)
        .aria_disabled(busy || !ready)
        .on_press(import)
        .build(k)
        .key("import-apply");
    bar.child(button("Cancel", "import-cancel", ButtonVariant::Neutral))
        .child(apply)
}

/// The cap note while more than one import's worth is ticked (D8), else the acknowledgement
/// while an invalid skill is ticked (D6).
fn notice(dialog: &ImportSkills, chosen: &Selection, k: &Kit) -> Option<El> {
    if chosen.over() {
        let line = format!("Import at most {MAX_IMPORT} at a time.");
        return Some(warning_notice("import-cap", line, k));
    }
    if !chosen.invalid {
        return None;
    }
    let acknowledge = Checkbox::new(dialog.acknowledge_invalid)
        .label("Import skills with invalid metadata")
        .on_toggle(|s: &mut State| {
            edit(s, |dialog| {
                dialog.acknowledge_invalid = !dialog.acknowledge_invalid
            });
        })
        .build(k)
        .key("import-acknowledge");
    Some(acknowledge)
}
