use crate::{LibrarySnapshot, ScanSnapshot, SkillId, SkillUpdate, SyncSnapshot, Workspace};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// An onboarding step, in the order onboarding shows them.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum OnboardingStep {
    /// Application data is not writable.
    DataLocation,
    /// No usable Git was found.
    Git,
    /// Choose the agents SkillBinder manages.
    Agents,
    /// Install the `skillbinder` command, or skip it (ADR 0027).
    CommandLine,
    /// Connect the chosen agents to the MCP server, or skip it (ADR 0027).
    ConnectAgents,
    /// Import the skills found in your agents' global skill directories, or skip it.
    Import,
}
/// An onboarding step that applies on this device, and whether its fact is settled.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct StepStatus {
    /// The step.
    pub step: OnboardingStep,
    /// Its fact is settled, so onboarding moves past it.
    pub done: bool,
}
/// Onboarding derived from saved facts, never from a stored position.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Onboarding {
    /// The steps that apply on this device, in order.
    pub steps: Vec<StepStatus>,
    /// The import step is done: the library exists and its first import was applied or skipped.
    pub finished: bool,
}
impl Onboarding {
    /// The first step that is not done, or `None` once every step is.
    pub fn current(&self) -> Option<OnboardingStep> {
        self.steps
            .iter()
            .find(|status| !status.done)
            .map(|status| status.step)
    }
}
/// How Git can be installed on this computer (ADR 0011).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum GitInstall {
    /// Apple's Command Line Tools installer, `xcode-select --install`.
    AppleInstaller,
    /// `winget install --id Git.Git -e --source winget`, which asks for permission itself.
    Winget,
    /// The package manager's command for the user to copy and run, such as `sudo apt install git`.
    Command(String),
    /// Only Git's download page.
    DownloadOnly,
}
/// Bootstrap result used before enabling product screens.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Bootstrap {
    /// Onboarding's steps and whether it finished.
    pub onboarding: Onboarding,
    /// Trusted Git executable version, if supported.
    pub git_version: Option<String>,
    /// The version of a Git older than 2.39, found while no usable one is.
    pub outdated_git: Option<String>,
    /// How Git can be installed on this computer.
    pub git_install: GitInstall,
    /// winget, started to install Git, exited without installing it.
    pub git_install_failed: bool,
    /// Whether application data can be written.
    pub storage_writable: bool,
    /// App-owned application data location.
    pub data_path: String,
    /// App-owned managed library location.
    pub library_path: String,
    /// App-owned diagnostics location.
    pub logs_path: String,
}
/// Machine-local preferences.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Preferences {
    /// Sidebar width in logical pixels, clamped to 192 through 400.
    pub sidebar_width: f32,
    /// Whether the sidebar is hidden.
    #[serde(default)]
    pub sidebar_collapsed: bool,
    /// Color scheme; preferences stored before it existed follow the system.
    #[serde(default)]
    pub appearance: Appearance,
    /// Sidebar sections whose rows are hidden; preferences stored before it existed fold none.
    #[serde(default)]
    pub folded_sections: BTreeSet<SidebarSection>,
    /// How Library lays out skills; preferences stored before it existed show a list.
    #[serde(default)]
    pub library_view: LibraryView,
    /// Whether the menu bar or system tray icon shows, keeping the app running once its window
    /// closes (ADR 0020); preferences stored before it existed show it.
    #[serde(default = "shown")]
    pub show_in_tray: bool,
}
fn shown() -> bool {
    true
}
/// Library layout.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LibraryView {
    /// One row per skill.
    #[default]
    List,
    /// Cards in columns that follow the window width.
    Grid,
}
/// A foldable sidebar section.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SidebarSection {
    /// User-ordered presets; preferences saved before presets fold them as `folders`.
    #[serde(alias = "folders")]
    Presets,
    /// The added workspaces.
    Workspaces,
    /// Your agents, alphabetically.
    Agents,
}
/// Color scheme preference.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Appearance {
    /// Follows the window appearance.
    #[default]
    System,
    /// Always light.
    Light,
    /// Always dark.
    Dark,
}
impl Appearance {
    /// Preference after a two-state toggle, given whether the system is currently dark.
    ///
    /// The toggle shows the opposite of what is visible. Landing on the system appearance
    /// clears the override, so the toggle can always return to following the system; any
    /// other result is stored as an explicit override. Only user interaction calls this, so
    /// an override that later matches the system is kept.
    pub fn toggled(self, system_dark: bool) -> Self {
        let dark = match self {
            Self::System => !system_dark,
            Self::Light => true,
            Self::Dark => false,
        };
        if dark == system_dark {
            Self::System
        } else if dark {
            Self::Dark
        } else {
            Self::Light
        }
    }
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            sidebar_width: 232.0,
            sidebar_collapsed: false,
            appearance: Appearance::System,
            folded_sections: BTreeSet::new(),
            library_view: LibraryView::List,
            show_in_tray: true,
        }
    }
}
/// One immutable projection published by the client.
#[derive(Clone, Debug)]
pub struct AppSnapshot {
    /// Monotonic client request generation.
    pub generation: u64,
    /// Most recent background refresh failure, cleared by a successful refresh.
    pub background_error: Option<crate::AppError>,
    /// Boot and prerequisite state.
    pub bootstrap: Bootstrap,
    /// Library if onboarding has completed.
    pub library: Option<LibrarySnapshot>,
    /// Home folder that holds the agents' global skill directories.
    pub home: String,
    /// Registry agents, by display name.
    pub agents: Vec<crate::AgentOption>,
    /// Added workspaces in user order.
    pub workspaces: Vec<Workspace>,
    /// Skills the last completed scan found.
    pub scan: Option<ScanSnapshot>,
    /// A scan is running; `scan` keeps the previous results until it completes.
    pub scanning: bool,
    /// The found skills the user ignored on this device, including ones no scan finds now
    /// (ADR 0033): each one's key, the normalized slug, with the slug as it was ignored.
    pub ignored: BTreeMap<String, String>,
    /// Update state of the library skills whose source was checked for their current content.
    pub updates: BTreeMap<SkillId, SkillUpdate>,
    /// An update check is running; `updates` keeps the previous results until it completes.
    pub checking: bool,
    /// Update all while it runs: how many of its skills are done, of how many.
    pub updating: Option<(usize, usize)>,
    /// The last Update all's outcome, until the next Update all starts or a source check
    /// completes.
    pub update_all_outcome: Option<crate::UpdateOutcome>,
    /// Explore's catalog and how its last refresh went.
    pub explore: crate::ExploreSnapshot,
    /// Your plugin agents' plugins, as the last read found them.
    pub plugins: crate::PluginsSnapshot,
    /// Git connection and status.
    pub sync: SyncSnapshot,
    /// The Git operation the user asked for while it runs.
    pub syncing: Option<crate::SyncAction>,
    /// How far the change that writes and removes copies has got while it runs, or `None`.
    pub activation: Option<crate::ActivationProgress>,
    /// Local appearance preferences.
    pub preferences: Preferences,
    /// The running version, its channel, and what the last app update check found.
    pub app_update: crate::AppUpdateSnapshot,
}

#[cfg(test)]
mod tests {
    use super::{Appearance, Preferences};

    #[test]
    fn appearance_toggle_overrides_then_returns_to_system() {
        for system_dark in [false, true] {
            let opposite = if system_dark {
                Appearance::Light
            } else {
                Appearance::Dark
            };
            assert_eq!(Appearance::System.toggled(system_dark), opposite);
            assert_eq!(opposite.toggled(system_dark), Appearance::System);
        }
        // An override that came to match the system still flips what is visible.
        assert_eq!(Appearance::Dark.toggled(true), Appearance::Light);
        assert_eq!(Appearance::Light.toggled(false), Appearance::Dark);
    }

    #[test]
    fn preferences_saved_before_sidebar_collapse_still_load() -> serde_json::Result<()> {
        let preferences: Preferences = serde_json::from_str(r#"{"sidebar_width":300.0}"#)?;
        assert_eq!(preferences.sidebar_width, 300.0);
        assert!(!preferences.sidebar_collapsed);
        assert!(preferences.folded_sections.is_empty());
        assert_eq!(preferences.library_view, super::LibraryView::List);
        Ok(())
    }

    #[test]
    fn preferences_saved_before_the_tray_show_it() -> serde_json::Result<()> {
        let preferences: Preferences = serde_json::from_str(r#"{"sidebar_width":300.0}"#)?;
        assert!(preferences.show_in_tray);
        Ok(())
    }

    #[test]
    fn sections_folded_as_folders_stay_folded_as_presets() -> serde_json::Result<()> {
        let preferences: Preferences =
            serde_json::from_str(r#"{"sidebar_width":300.0,"folded_sections":["folders"]}"#)?;
        assert_eq!(
            preferences.folded_sections,
            [super::SidebarSection::Presets].into()
        );
        Ok(())
    }
}
