//! The desktop app's interface on Rune: one state that outlives the window (ADR 0043), the shell
//! with its pages and dialogs, the menu bar menu (ADR 0047), and the `skillbinder` command's app
//! side (ADR 0022).

mod activity;
mod agent_choice;
mod app_update;
mod appearance;
mod commands;
mod copied;
mod dialogs;
mod flash;
mod git_setup;
mod images;
mod logos;
mod name_field;
mod notices;
mod onboarding;
mod pages;
mod place;
mod place_popover;
mod preferences;
mod presets;
mod removal;
mod reorder;
mod shell;
mod short_work;
mod skill_list;
mod skill_updates;
#[cfg(feature = "native-test")]
pub mod smoke;
mod snapshot_query;
mod state;
mod strip;
#[cfg(feature = "native-test")]
mod test_controls;
#[cfg(test)]
mod testing;
mod toasts;
mod tray;
mod workspace_icon;

pub use commands::{Commands, Connection, Session};
pub use state::{Launch, OnQuit, Services, State, app};

/// The playground a `native-test` build mounts (ADR 0045): the design system's stories. It has no
/// bar, so the app's layout stays as it is, and it is on in release builds too.
#[cfg(feature = "native-test")]
pub fn playground() -> rune::Playground<State> {
    skillbinder_design::stories::stories()
        .bar(false)
        .enabled(true)
}
