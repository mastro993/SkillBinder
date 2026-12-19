//! The desktop app's interface on Rune: one state that outlives the window (ADR 0043), the shell
//! with its pages and dialogs, and the `skillbinder` command's app side (ADR 0022).

mod activity;
mod commands;
mod dialogs;
mod pages;
mod presets;
mod shell;
mod skill_updates;
#[cfg(feature = "native-test")]
pub mod smoke;
mod snapshot_query;
mod state;
#[cfg(feature = "native-test")]
mod test_controls;
#[cfg(test)]
mod testing;

pub use commands::{Commands, Connection, Session};
pub use state::{Launch, OnQuit, Services, State, app};
