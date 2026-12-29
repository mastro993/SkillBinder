//! How History draws: a muted heading per day over one card of its changes, each with the device
//! that made it, its skills as chips, and its time. A change opens in place to list its skills,
//! each with why and Restore this version, Bring back, or Current version, then a merge's choices:
//! "Kept <device>'s <slug>" and, where the remote's version won, Restore <device>'s version.

use super::super::pending::{UNNAMED, caption, device, line, mark, revealed, section, skill_row};
use super::super::{copy, days, inactive, working};
use super::{History, show_more, toggle};
use crate::dialogs::sync::{self as dialogs, Restoring};
use crate::pages::explore::cards::pressable;
use crate::state::State;
use chrono::{DateTime, Local};
use rune::{El, col, icon, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Divider, Kit};
use skillbinder_design::card_list::card_list;
use skillbinder_design::chip::{ChipTone, chip};
use skillbinder_design::flash::flash;
use skillbinder_design::icons::{ARROW_DOWN, ARROW_RIGHT, GIT_MERGE};
use skillbinder_design::tokens::{icon as glyph, space, text as style};
use skillbinder_proto::{ChangeKind, ChangedSkill, Choice, SyncChange};
use std::collections::BTreeMap;

/// How much of a commit's id its row's keys hold.
const SHORT: usize = 12;

/// The section, once the library has a change to show.
pub(in crate::pages::sync) fn view(s: &State, history: &History, k: &Kit) -> Option<El> {
    if history.changes.is_empty() {
        return None;
    }
    let shown = Shown {
        s,
        history,
        newest: days::newest(&history.changes),
        now: Local::now(),
        k,
    };
    let days = days::days(&history.changes, &shown.now);
    let days = days.into_iter().enumerate().map(|(index, day)| {
        let changes = day.changes.into_iter().map(|change| shown.change(change));
        let heading = caption(format!("sync-day-{index}-heading"), day.heading, k);
        col()
            .key(format!("sync-day-{index}"))
            .w_full()
            .gap(space::XS)
            .child(row().px(space::XXS).child(heading))
            .child(card_list(changes, k))
    });
    let days = col()
        .key("sync-days")
        .w_full()
        .gap(space::MD)
        .children(days);
    let more = history.next.as_ref().map(|_| {
        let button = match history.more {
            Some(_) => working("Show more", k),
            None => Button::new("Show more").variant(ButtonVariant::Neutral),
        };
        let button = button
            .control_size(ControlSize::Small)
            .aria_disabled(inactive(s) || history.more.is_some())
            .on_press(show_more)
            .build(k)
            .key("sync-history-more");
        row().key("sync-history-foot").pt(space::XXS).child(button)
    });
    let blocks = [days].into_iter().chain(more);
    Some(section("sync-history-title", "History", blocks, k).key("sync-history"))
}

/// What every change's row draws from.
struct Shown<'a> {
    s: &'a State,
    history: &'a History,
    /// Each skill's newest change, by commit.
    newest: BTreeMap<&'a str, &'a str>,
    now: DateTime<Local>,
    k: &'a Kit,
}

impl Shown<'_> {
    /// One change: its device over its chips, then its time; opened, a row per skill and choice.
    fn change(&self, change: &SyncChange) -> El {
        let k = self.k;
        let key = format!("sync-change-{}", short(change));
        let open = self.history.open.contains(&change.commit);
        let opened = open.then(|| {
            let skills = change.skills.iter().map(|skill| {
                let end = self.end(&key, change, skill);
                skill_row(&key, skill, false, Some(end), k)
            });
            let choices = change.choices.iter();
            let choices = choices.map(|choice| self.choice(&key, change, choice));
            col()
                .w_full()
                .child(Divider::horizontal().build(k).fill(k.c.border_muted))
                .child(
                    col()
                        .w_full()
                        .py(space::XS)
                        .children(skills)
                        .children(choices),
                )
        });
        let fresh = self.history.fresh.as_ref();
        let fresh = fresh.filter(|(commits, _)| commits.contains(&change.commit));
        let flashing = fresh.and_then(|(_, flash)| flash.on(None));
        col()
            .key(key.as_str())
            .w_full()
            .child(self.head(&key, change, open))
            .children(opened)
            .children(flashing.map(|key| flash(key, k)))
    }

    /// The change's own row, which opens it and closes it.
    fn head(&self, key: &str, change: &SyncChange, open: bool) -> El {
        let k = self.k;
        let time = days::time(change, &self.now);
        let who = change.device.as_deref();
        let this = who == Some(self.s.snapshot.sync.device.as_str());
        let (shown, more) = days::chips(&change.skills);
        let more = (more > 0).then(|| caption(format!("{key}-more"), format!("+{more} more"), k));
        // A merge that only kept the remote's versions contributed no skill.
        let chips = (!shown.is_empty()).then(|| {
            row()
                .w_full()
                .flex_wrap()
                .gap(space::XS)
                .items_center()
                .children(shown.iter().map(|skill| skill_chip(key, skill, k)))
                .children(more)
        });
        let words = col()
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .gap(space::SM)
            .child(device(&format!("{key}-device"), who, this, k))
            .children(chips);
        let chevron = match open {
            true => &ARROW_DOWN,
            false => &ARROW_RIGHT,
        };
        let drawn = row()
            .w_full()
            .gap(space::MD)
            .px(space::LG)
            .py(space::MD)
            .items_center()
            .child(words)
            .child(caption(format!("{key}-time"), time.as_str(), k))
            .child(icon(chevron, glyph::XS).color(k.c.text_muted).a11y_hidden());
        let count = copy::skills(change.skills.len());
        let name = format!("{}, {time}, {count}", who.unwrap_or(UNNAMED));
        let commit = change.commit.clone();
        pressable(drawn, format!("{key}-head"), &name, move |s: &mut State| {
            toggle(s, &commit);
        })
        .expanded(open)
        .hover_fill(k.c.hover)
    }

    /// What a skill's row ends in: "Current version" for the change that made it, else Restore
    /// this version, or Bring back for a skill `change` removed.
    fn end(&self, key: &str, change: &SyncChange, skill: &ChangedSkill) -> El {
        let slug = skill.slug.as_str();
        let removed = skill.kind == ChangeKind::Removed;
        let newest = self.newest.get(slug) == Some(&change.commit.as_str());
        if newest && !removed {
            return caption(format!("{key}-current-{slug}"), "Current version", self.k);
        }
        let label = match removed {
            true => "Bring back",
            false => "Restore this version",
        };
        self.restore(change, slug, &change.commit, removed, label.to_owned())
    }

    /// A merge's `choice`: "Kept <device>'s <slug>" and, where the remote's version won, Restore
    /// <device>'s version, which restores the merging device's from the merge.
    fn choice(&self, key: &str, change: &SyncChange, choice: &Choice) -> El {
        let k = self.k;
        let slug = choice.slug.as_str();
        let kept = text(copy::kept(choice.device.as_deref(), slug))
            .key(format!("{key}-kept-{slug}"))
            .font(style::BODY_SM)
            .color(k.c.text_base)
            .truncate()
            .min_w(0.0);
        let restore = choice.unpicked.as_deref().map(|unpicked| {
            let device = change.device.as_deref().unwrap_or("this device");
            let label = format!("Restore {device}'s version");
            self.restore(change, slug, unpicked, false, label)
        });
        line(k)
            .key(format!("{key}-choice-{slug}"))
            .child(
                icon(&GIT_MERGE, glyph::SM)
                    .color(k.c.text_muted)
                    .a11y_hidden(),
            )
            .child(col().grow(1.0).shrink().min_w(0.0).child(kept))
            .children(restore)
    }

    /// The button `label` on a row of `change`, which asks before `slug` goes back to its version
    /// in `commit`.
    fn restore(
        &self,
        change: &SyncChange,
        slug: &str,
        commit: &str,
        removed: bool,
        label: String,
    ) -> El {
        let key = format!("sync-restore-{}-{slug}", short(change));
        let restoring = Restoring {
            slug: slug.to_owned(),
            commit: commit.to_owned(),
            removed,
            day: days::day(change, &self.now),
            time: days::time(change, &self.now),
        };
        let opener = key.clone();
        revealed(label, format!("Restore {slug}"))
            .variant(ButtonVariant::Neutral)
            .aria_disabled(inactive(self.s))
            .on_press(move |s: &mut State| dialogs::restore(s, restoring.clone(), opener.clone()))
            .build(self.k)
            .key(key)
            .group_opacity(0.0, 1.0)
    }
}

fn short(change: &SyncChange) -> String {
    change.commit.chars().take(SHORT).collect()
}

/// A skill chip: its kind mark and its slug, outlined, since a muted fill would vanish into the
/// row's hover.
fn skill_chip(key: &str, skill: &ChangedSkill, k: &Kit) -> El {
    let tone = ChipTone::Outline;
    let slug = skill.slug.as_str();
    let name = tone.label(slug, k).key(format!("{key}-chip-{slug}"));
    chip(tone, [mark(&format!("{key}-chip"), skill, k), name], k)
}
