//! Settings › General, the Theme select, the menu bar or system tray switch, and the command line
//! tool's row, and Settings › Troubleshooting, Reveal logs.

use super::catalog::{Group, SettingRow, button};
use super::{SettingsPage, command_line, page};
use crate::state::State;
use crate::{appearance, preferences};
use rune::{El, Tx};
use rune_kit::{ButtonVariant, ControlSize, Kit, Select, SelectAppearance, SelectOption, Switch};
use skillbinder_design::settings::SELECT_WIDTH;
use skillbinder_proto::Appearance;

const THEMES: [(Appearance, &str); 3] = [
    (Appearance::System, "System"),
    (Appearance::Light, "Light"),
    (Appearance::Dark, "Dark"),
];
/// macOS calls the place the icon shows the menu bar; Windows and Linux, the system tray (A2).
const TRAY: &str = if cfg!(target_os = "macos") {
    "Show in menu bar"
} else {
    "Show in system tray"
};

pub(super) fn groups(s: &State, page: &SettingsPage, k: &Kit, layer: &mut Vec<El>) -> Vec<Group> {
    let theme = SettingRow::new("settings-theme-row", "Theme")
        .detail("Follow the system, or always use light or dark.")
        .keywords(&["appearance", "dark mode", "light mode", "color scheme"])
        .control(theme(s, page, k, layer));
    let on = preferences::chosen(s).show_in_tray;
    let tray = Switch::new(on)
        .key("settings-tray")
        .label(TRAY)
        .hide_label()
        .on_toggle(move |s: &mut State| {
            preferences::save(s, |saved| saved.show_in_tray = !on, |_| {});
        });
    let tray = SettingRow::new("settings-tray-row", TRAY)
        .detail("Closing the window keeps SkillBinder running behind its icon.")
        .keywords(&[
            "menu bar",
            "system tray",
            "icon",
            "background",
            "close",
            "quit",
        ])
        .control(tray.build(k));
    let command_line = command_line::setting(s, page, k);
    vec![Group::new(vec![theme, tray, command_line])]
}

/// The select of [`THEMES`], which applies the choice at once and saves it.
fn theme(s: &State, page: &SettingsPage, k: &Kit, layer: &mut Vec<El>) -> El {
    let chosen = preferences::chosen(s).appearance;
    let label = |(_, label): &(Appearance, &'static str)| *label;
    let current = THEMES.iter().find(|(theme, _)| *theme == chosen);
    let options = THEMES
        .iter()
        .map(|theme| SelectOption::new(label(theme), label(theme)));
    Select::options("settings-theme", options)
        .label("Theme")
        .current(current.map(label))
        .appearance(SelectAppearance::Field)
        .control_size(ControlSize::Small)
        .width(SELECT_WIDTH)
        .open(page.picks_theme)
        .on_toggle(|s: &mut State| pick_theme(s, |open| !open))
        .on_close(|s: &mut State| pick_theme(s, |_| false))
        .on_choose(|s: &mut State, picked: &str, _: &mut Tx| {
            pick_theme(s, |_| false);
            let theme = THEMES.iter().find(|(_, label)| *label == picked);
            if let Some((theme, _)) = theme {
                appearance::choose(s, *theme);
            }
        })
        .build(k, layer)
}

/// Opens the Theme select, or closes it.
fn pick_theme(s: &mut State, open: fn(bool) -> bool) {
    if let Some(page) = page(s) {
        page.picks_theme = open(page.picks_theme);
    }
}

pub(super) fn troubleshooting(s: &State, k: &Kit) -> Vec<Group> {
    let folder = s.snapshot.bootstrap.logs_path.clone();
    let reveal = move |_: &mut State, tx: &mut Tx| {
        let _ = tx.reveal_path(&folder);
    };
    let variant = ButtonVariant::Neutral;
    let logs = SettingRow::new("settings-logs", "Logs")
        .detail("What SkillBinder recorded. Attach them to a bug report.")
        .keywords(&["debug", "diagnostics", "bug", "report"])
        .control(button(
            "Reveal logs",
            "reveal-logs",
            variant,
            false,
            reveal,
            k,
        ));
    vec![Group::new(vec![logs])]
}
