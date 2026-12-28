//! The notices: what the window asks or offers by itself once onboarding is done, at its
//! bottom-right corner over the change's toast, until the user answers. A newer SkillBinder is
//! [`app_update`]'s, and agents found since are [`new_agent`]'s. Each is taken down while the
//! progress strip is up, takes no focus, and shows its close button while hovered.

mod app_update;
mod new_agent;

use crate::state::{State, WindowState};
use rune::{El, Tx, col, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit, Toast};
use skillbinder_design::tokens::{space, text as style};
use std::collections::BTreeSet;

/// What this launch's windows have said so far, which a window opened again doesn't repeat (ADR
/// 0020).
#[derive(Default)]
pub(crate) struct Said {
    /// The first window opened, with whatever the launch asks first.
    pub(crate) asked_first: bool,
    /// The app update notice was dismissed, so it stays hidden until the next launch.
    app_update_dismissed: bool,
    /// The "Updated to" toast showed.
    updated: bool,
}

/// The window's part of the notices.
#[derive(Default)]
pub(crate) struct Notices {
    /// The notice under the pointer.
    hovered: Option<Notice>,
    /// The global skill directories answered in this window, left out until the snapshot counts
    /// them as asked.
    answered: BTreeSet<String>,
    /// What showed at the last frame, so a notice that comes or goes asks for its motion.
    drawn: (Option<app_update::Offer>, BTreeSet<String>),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Notice {
    AppUpdate,
    NewAgent,
}

/// Whether the window may show a notice: after onboarding, while no progress strip is up.
fn ready(s: &State, window: &WindowState) -> bool {
    s.snapshot.bootstrap.onboarding.finished && window.strip.is_none()
}

/// The notices the window shows, the app update's first.
pub(crate) fn view(s: &State, window: &WindowState, k: &Kit) -> impl Iterator<Item = El> {
    let app_update = app_update::view(s, window, k);
    app_update.into_iter().chain(new_agent::view(s, window, k))
}

/// Runs the notices' frame: the first launch of a newer version says so once, and a notice that
/// comes or goes moves.
pub(crate) fn tick(s: &mut State, tx: &mut Tx) {
    app_update::announce(s);
    let Some(window) = &s.window else {
        return;
    };
    let agents = crate::agent_choice::dirs(&new_agent::waiting(s, window));
    let shown = (app_update::offer(s, window), agents);
    if let Some(window) = &mut s.window
        && window.notices.drawn != shown
    {
        window.notices.drawn = shown;
        tx.animated();
    }
}

/// A notice as Kit's toast: its `media`, then its `title`, a text keyed `{key}-title`, over its
/// muted `line`, keyed `{key}-line`, then its `buttons` at the right.
struct Card {
    notice: Notice,
    key: &'static str,
    media: Option<El>,
    title: String,
    line: &'static str,
    buttons: [El; 2],
    closes: Closes,
}

/// When a notice shows its close button.
#[derive(Clone, Copy, PartialEq)]
enum Closes {
    Always,
    WhileHovered,
}

impl Card {
    /// Draws it in `window`; its close button runs `close`.
    fn build(self, window: &WindowState, close: impl Fn(&mut State) + 'static, k: &Kit) -> El {
        let Self {
            notice,
            key,
            media,
            title,
            line,
            buttons,
            closes,
        } = self;
        let words = col()
            .w_full()
            .child(
                text(title.as_str())
                    .key(format!("{key}-title"))
                    .font(style::TITLE_SM)
                    .color(k.c.text_base)
                    .wrap(),
            )
            .child(
                text(line)
                    .key(format!("{key}-line"))
                    .font(style::BODY_MD)
                    .color(k.c.text_muted)
                    .wrap(),
            );
        let body = col().w_full().gap(space::MD).children(media).child(words);
        let buttons = row()
            .w_full()
            .gap(space::MD)
            .justify_end()
            .children(buttons);
        let mut card = Toast::custom(key, body)
            .child(buttons)
            .on_hover_change(move |s: &mut State, on, _| hover(s, notice, on));
        if closes == Closes::Always || window.notices.hovered == Some(notice) {
            card = card.on_close(close);
        }
        card.build(k).label(title)
    }
}

fn hover(s: &mut State, notice: Notice, on: bool) {
    if let Some(window) = &mut s.window {
        let hovered = &mut window.notices.hovered;
        match on {
            true => *hovered = Some(notice),
            false => *hovered = hovered.filter(|shown| *shown != notice),
        }
    }
}

/// A notice's small button keyed `key`.
fn button(
    label: &str,
    key: &str,
    variant: ButtonVariant,
    press: impl Fn(&mut State, &mut Tx) + 'static,
    k: &Kit,
) -> El {
    Button::new(label)
        .variant(variant)
        .control_size(ControlSize::Small)
        .on_press(press)
        .build(k)
        .key(key)
}
