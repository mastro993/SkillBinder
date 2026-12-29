//! Settings › Updates (app updates spec rules 18, 19, 24): the running version in tabular figures,
//! the channel as Kit's segmented control, the Check automatically switch, and the status line
//! with its action at the row's end: Check now, Restart for a ready update, or Download for one
//! this copy can't install. Copy always names SkillBinder: "update" alone means a skill update.

#[cfg(test)]
mod tests;

use super::catalog::{Group, SettingRow, button, caption};
use crate::app_update::{reason_line, restart_button};
use crate::pages::library::dates::{from_unix, relative};
use crate::short_work::ask;
use crate::state::State;
use chrono::Utc;
use rune::{El, Tx, row, text};
use rune_kit::{ButtonVariant, Kit, SegmentedControl, Spinner, Switch};
use skillbinder_design::tokens::{icon as glyph, space, text as style};
use skillbinder_proto::{AppResult, AppUpdateSnapshot, AppUpdateState, Channel, CheckFailure};
use std::future::Future;

const CHANNELS: [(Channel, &str); 2] = [(Channel::Stable, "Stable"), (Channel::Beta, "Beta")];

/// What the Status row's action does.
#[derive(Clone, Debug, Eq, PartialEq)]
enum Action {
    None,
    /// Check now, inactive while a check runs.
    CheckNow {
        enabled: bool,
    },
    /// Download and What's new, both opening the release page.
    Download {
        notes_url: String,
    },
    /// Restart, and What's new, which opens the release page.
    Restart {
        notes_url: String,
    },
}

/// The Status row: its line, a muted line under it, whether a spinner leads it, and its action.
#[derive(Clone, Debug, Eq, PartialEq)]
struct Status {
    line: String,
    detail: Option<&'static str>,
    spinner: bool,
    action: Action,
}

/// Rule 18's row for `update` at Unix time `now`.
fn status(update: &AppUpdateSnapshot, now: u64) -> Status {
    let line = |line: String, action| Status {
        line,
        detail: None,
        spinner: false,
        action,
    };
    let check_now = Action::CheckNow { enabled: true };
    let waits = Action::CheckNow { enabled: false };
    match &update.state {
        AppUpdateState::Off => line("Updates are off in this build.".to_owned(), Action::None),
        AppUpdateState::Idle { last_failure: None } => {
            let checked = update.last_checked.and_then(from_unix).zip(from_unix(now));
            let text = checked.map_or_else(
                || "Not checked yet".to_owned(),
                |(checked, now)| format!("Up to date · checked {}", relative(checked, now)),
            );
            line(text, check_now)
        }
        AppUpdateState::Idle {
            last_failure: Some(CheckFailure::Offline),
        } => line(
            "Couldn't check for updates. Check your connection.".to_owned(),
            check_now,
        ),
        AppUpdateState::Idle {
            last_failure: Some(CheckFailure::Failed),
        } => line("Couldn't check for updates.".to_owned(), check_now),
        AppUpdateState::Checking => Status {
            spinner: true,
            ..line("Checking…".to_owned(), waits)
        },
        AppUpdateState::Downloading { version, percent } => {
            let percent = percent.map(|percent| format!(" {percent}%"));
            let percent = percent.unwrap_or_default();
            line(format!("Downloading {version}…{percent}"), waits)
        }
        AppUpdateState::Ready { version, notes_url } => line(
            format!("SkillBinder {version} is ready."),
            Action::Restart {
                notes_url: notes_url.clone(),
            },
        ),
        AppUpdateState::DownloadOnly {
            version,
            notes_url,
            reason,
        } => Status {
            detail: Some(reason_line(*reason)),
            ..line(
                format!("SkillBinder {version} is available."),
                Action::Download {
                    notes_url: notes_url.clone(),
                },
            )
        },
    }
}

/// The line under the channel while a beta build follows Stable (rule 19).
fn channel_line(update: &AppUpdateSnapshot) -> Option<String> {
    let current = &update.current;
    (update.channel == Channel::Stable && current.beta.is_some())
        .then(|| format!("You'll move to Stable at its first release after {current}."))
}

/// Version, Channel, Check automatically in a build with the release stamp, and Status.
pub(super) fn groups(s: &State, k: &Kit) -> Vec<Group> {
    let update = &s.snapshot.app_update;
    let now = u64::try_from(Utc::now().timestamp()).unwrap_or_default();
    let version = SettingRow::new("settings-version-row", "Version")
        .keywords(&["about", "release", "build"])
        .fact("settings-version", update.current.to_string());
    let moves = channel_line(update).map(|line| caption("settings-channel-line", line, k));
    let channel = SettingRow::new("settings-channel-row", "Channel")
        .detail("Beta gets new versions first.")
        .keywords(&["stable", "beta", "release channel"])
        .under(moves)
        .control(channel(update.channel, k));
    let stamped = update.state != AppUpdateState::Off;
    let auto_check = stamped.then(|| auto_check(update.auto_check, k));
    let status = status_row(s, status(update, now), k);
    let rows = [version, channel]
        .into_iter()
        .chain(auto_check)
        .chain([status]);
    vec![Group::new(rows.collect())]
}

fn channel(chosen: Channel, k: &Kit) -> El {
    let labels = CHANNELS.map(|(_, label)| label);
    let index = CHANNELS.iter().position(|(channel, _)| *channel == chosen);
    let mut control = SegmentedControl::new(&labels, index)
        .fit()
        .key("settings-channel")
        .label("Channel")
        .on_pick(|s: &mut State, index: usize, _: &mut Tx| {
            let (channel, _) = CHANNELS[index];
            let client = s.svc.client.clone();
            save(s, async move { client.set_update_channel(channel).await });
        });
    for (index, (_, label)) in CHANNELS.iter().enumerate() {
        let name = label.to_lowercase();
        control = control.segment_key(index, format!("settings-channel-{name}"));
    }
    control.build(k)
}

fn auto_check(on: bool, k: &Kit) -> SettingRow {
    let switch = Switch::new(on)
        .key("settings-auto-check")
        .label("Check automatically")
        .hide_label()
        .on_toggle(move |s: &mut State| {
            let client = s.svc.client.clone();
            save(s, async move { client.set_update_auto_check(!on).await });
        });
    SettingRow::new("settings-auto-check-row", "Check automatically")
        .detail("At launch and every hour.")
        .keywords(&["automatic updates", "background"])
        .control(switch.build(k))
}

/// Saves an update setting beside any other work; a refusal shows in the error notice.
fn save(s: &State, saving: impl Future<Output = AppResult<()>> + Send + 'static) {
    ask(s, saving, |s, saved, _| {
        if let Err(error) = saved {
            s.show_error(error);
        }
    });
}

/// Status: its line under the title, a spinner leading it while checking, the reason under it, and
/// its actions at the row's end.
fn status_row(s: &State, status: Status, k: &Kit) -> SettingRow {
    let Status {
        line,
        detail,
        spinner,
        action,
    } = status;
    let words = text(line.as_str())
        .key("settings-update-status")
        .font(style::CAPTION)
        .color(k.c.text_muted)
        .truncate()
        .min_w(0.0)
        .shrink();
    let spinner = spinner.then(|| Spinner::new().size(glyph::SM).build(k).a11y_hidden());
    let shown = row()
        .min_w(0.0)
        .gap(space::SM)
        .items_center()
        .children(spinner)
        .child(words);
    let setting = SettingRow::new("settings-status-row", "Status")
        .line(line, shown)
        .keywords(&["check now", "restart", "download", "what's new"])
        .under(detail.map(|detail| caption("settings-update-detail", detail, k)));
    let actions = actions(s, action, k);
    match actions.is_empty() {
        true => setting,
        false => setting.control(row().gap(space::MD).items_center().children(actions)),
    }
}

fn actions(s: &State, action: Action, k: &Kit) -> Vec<El> {
    let neutral = ButtonVariant::Neutral;
    // Opens the release page.
    let opens = |label, key, variant, url: String| {
        let open = move |_: &mut State, tx: &mut Tx| {
            let _ = tx.open_url(&url);
        };
        button(label, key, variant, false, open, k)
    };
    let whats_new = |url| {
        opens(
            "What's new",
            "settings-whats-new",
            ButtonVariant::Ghost,
            url,
        )
    };
    match action {
        Action::None => Vec::new(),
        Action::CheckNow { enabled } => {
            let check = |s: &mut State, _: &mut Tx| s.svc.client.check_app_update();
            let key = "settings-check-now";
            vec![button("Check now", key, neutral, !enabled, check, k)]
        }
        Action::Download { notes_url } => vec![
            opens("Download", "settings-download", neutral, notes_url.clone()),
            whats_new(notes_url),
        ],
        Action::Restart { notes_url } => vec![
            restart_button(s, "settings-restart", k),
            whats_new(notes_url),
        ],
    }
}
