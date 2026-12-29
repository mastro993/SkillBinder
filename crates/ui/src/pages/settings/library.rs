//! Settings › Library & sync: the library folder with Reveal, whether SkillBinder can write it,
//! and the Git row (onboarding S3) and the remote, both facts.

use super::catalog::{Group, SettingRow, button};
use crate::git_setup::{self, GitButton, GitFacts};
use crate::skill_updates::GIT_NEEDED;
use crate::state::State;
use rune::{El, Tx, text};
use rune_kit::{ButtonVariant, Kit};
use skillbinder_design::tokens::text as style;

/// The Git row's line while Git is found.
const GIT_FOUND: &str = "Syncs your library and updates skills from their sources.";

pub(super) fn groups(s: &State, k: &Kit) -> Vec<Group> {
    let bootstrap = &s.snapshot.bootstrap;
    let path = bootstrap.library_path.clone();
    let revealed = path.clone();
    let reveal = move |_: &mut State, tx: &mut Tx| {
        let _ = tx.reveal_path(&revealed);
    };
    let (key, variant) = ("settings-reveal-library", ButtonVariant::Neutral);
    let folder = SettingRow::new("settings-library-folder", "Library folder")
        .line(
            path.as_str(),
            folder_line("settings-library-path", &path, k),
        )
        .keywords(&["path", "location", "managed library"])
        .control(button("Reveal", key, variant, false, reveal, k));
    let (value, line) = match bootstrap.storage_writable {
        true => (
            "Writable",
            "SkillBinder can save changes to the library folder.",
        ),
        false => (
            "Read-only",
            "SkillBinder can't save changes to the library folder.",
        ),
    };
    let storage = SettingRow::new("settings-storage", "Storage")
        .detail(line)
        .keywords(&["writable", "permissions", "disk"])
        .fact("settings-storage-value", value);
    let remote = s.snapshot.sync.remote.as_ref();
    let remote = remote.map_or("Local only", |remote| remote.url.as_str());
    let remote = SettingRow::new("settings-remote", "Remote")
        .detail("Set it up in Sync.")
        .keywords(&["repository", "github", "url", "push", "pull"])
        .fact("settings-remote-value", remote);
    vec![
        Group::titled("Library", vec![folder, storage]),
        Group::titled("Sync", vec![git(s, k), remote]),
    ]
}

/// A folder under a row's name, in the muted mono style, cut short where the row is too narrow.
pub(super) fn folder_line(key: impl Into<String>, folder: &str, k: &Kit) -> El {
    text(folder)
        .key(key.into())
        .font(style::MONO_SM)
        .color(k.c.text_muted)
        .truncate()
        .min_w(0.0)
}

/// Git's version, or the step's primary action with its status line, and the package manager's
/// command on Linux under them (S3).
fn git(s: &State, k: &Kit) -> SettingRow {
    let row = SettingRow::new("settings-git-row", "Git").keywords(&["install", "version"]);
    let facts = GitFacts::of(&s.snapshot.bootstrap);
    if let Some(version) = facts.found {
        return row.detail(GIT_FOUND).fact("settings-git", version);
    }
    let actions = facts.actions();
    let primary = match (actions.install, actions.download_primary) {
        (true, _) => Some(GitButton::Install),
        (false, true) => Some(GitButton::Download),
        (false, false) => None,
    };
    let command = actions.command;
    let command = command.map(|command| git_setup::command_box(s, command, k));
    let under = git_setup::status_line(s, "settings-git-line", k)
        .into_iter()
        .chain(command);
    let row = row.detail(GIT_NEEDED).under(under);
    match primary {
        Some(button) => {
            let blocked = s.gate.blocked(&s.snapshot);
            row.control(git_setup::button(button, true, blocked, k))
        }
        None => row,
    }
}
