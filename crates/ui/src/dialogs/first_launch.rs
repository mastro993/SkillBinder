//! What a launch asks before anything else, onboarding included (app updates spec rules 21, 23).
//! On macOS, launched from outside `/Applications` and `~/Applications`: whether to move there.
//! Move copies the app and quits, and the moved copy starts; Not now goes on, and the next launch
//! asks again. On Linux, launched as an AppImage: once, whether to add SkillBinder to the
//! applications menu; Not now, or closing the dialog, declines. A Move or an Add that fails says
//! so in the dialog, which stays open.

#[cfg(test)]
mod tests;

use super::{DialogState, footer};
use crate::short_work;
use crate::state::State;
use rune::{El, col, text};
use rune_kit::{Button, ButtonVariant, Dialog, Kit};
use skillbinder_design::dialog::PROMPT_WIDTH;
use skillbinder_design::notice::page_notice;
use skillbinder_design::status_glyph::Status;
use skillbinder_design::tokens::{space, text as style};
use skillbinder_proto::AppUpdateSnapshot;

/// What the launch asks.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Offer {
    MoveToApplications,
    ApplicationsMenu,
}

/// What the dialog says.
struct Copy {
    key: &'static str,
    title: &'static str,
    body: &'static str,
    accept: &'static str,
    failed: &'static str,
}

impl Offer {
    fn copy(self) -> Copy {
        match self {
            Self::MoveToApplications => Copy {
                key: "move-to-applications",
                title: "Move SkillBinder to Applications?",
                body: "SkillBinder updates itself only from your Applications folder.",
                accept: "Move",
                failed: "Couldn't move SkillBinder. Drag it to Applications yourself.",
            },
            Self::ApplicationsMenu => Copy {
                key: "applications-menu",
                title: "Add SkillBinder to your applications menu?",
                body: "Open SkillBinder from the menu like your other apps.",
                accept: "Add",
                failed: "Couldn't add SkillBinder to the applications menu.",
            },
        }
    }
}

pub(crate) struct FirstLaunch {
    offer: Offer,
    /// Move or Add runs.
    pending: bool,
    failed: bool,
}

impl FirstLaunch {
    pub(super) fn pending(&self) -> bool {
        self.pending
    }
}

/// The dialog a launch's first window opens with, if it has anything to ask.
pub(crate) fn first(update: &AppUpdateSnapshot) -> DialogState {
    let offer = if update.outside_applications {
        Offer::MoveToApplications
    } else if update.offer_applications_menu {
        Offer::ApplicationsMenu
    } else {
        return DialogState::None;
    };
    DialogState::FirstLaunch(FirstLaunch {
        offer,
        pending: false,
        failed: false,
    })
}

pub(super) fn view(s: &State, dialog: &FirstLaunch, k: &Kit, layer: &mut Vec<El>) {
    let &FirstLaunch {
        offer,
        pending,
        failed,
    } = dialog;
    let copy = offer.copy();
    let key = copy.key;
    let not_now = Button::new("Not now")
        .variant(ButtonVariant::Ghost)
        .disabled(pending)
        .on_press(decline)
        .build(k)
        .key(format!("{key}-not-now"));
    let accept = Button::new(copy.accept)
        .variant(ButtonVariant::Submit)
        .disabled(pending || s.gate.blocked(&s.snapshot))
        .on_press(accept)
        .build(k)
        .key(format!("{key}-accept"));
    let line = text(copy.body)
        .key(format!("{key}-body"))
        .font(style::BODY_SM)
        .color(k.c.text_base)
        .wrap();
    let failed = failed.then(|| {
        let key = format!("{key}-failed");
        page_notice(key, Status::Danger, copy.failed, k)
    });
    Dialog::new(key, copy.title)
        .open(true)
        .fit()
        .width(PROMPT_WIDTH)
        .body_padded(true)
        .close_disabled(pending)
        .on_close(decline)
        .child(col().gap(space::MD).child(line).children(failed))
        .footer(footer(not_now, accept))
        .build(k, layer);
}

/// Runs `edit` on the dialog, if it is open.
fn edit<T>(s: &mut State, edit: impl FnOnce(&mut FirstLaunch) -> T) -> Option<T> {
    match &mut s.window.as_mut()?.dialog {
        DialogState::FirstLaunch(dialog) => Some(edit(dialog)),
        _ => None,
    }
}

/// Move, or Add.
fn accept(s: &mut State) {
    let Some(offer) = edit(s, |dialog| dialog.offer) else {
        return;
    };
    let client = s.svc.client.clone();
    let accepting = async move {
        let accepted = match offer {
            Offer::MoveToApplications => client.move_to_applications().await,
            Offer::ApplicationsMenu => client.answer_applications_menu(true).await,
        };
        // The dialog says what failed, in place of the error notice.
        Ok(accepted.is_ok())
    };
    let started = short_work::run(s, accepting, move |s, accepted| {
        landed(s, offer, matches!(accepted, Ok(true)));
    });
    if started {
        edit(s, |dialog| dialog.pending = true);
    }
}

/// Moved, the app quits and the moved copy starts, so the dialog stays; added, the dialog closes.
fn landed(s: &mut State, offer: Offer, accepted: bool) {
    match (accepted, offer) {
        (true, Offer::MoveToApplications) => s.svc.app.quit(),
        (true, Offer::ApplicationsMenu) => super::close(s),
        (false, _) => {
            edit(s, |dialog| {
                dialog.pending = false;
                dialog.failed = true;
            });
        }
    }
}

/// Not now, and closing the dialog, which answers the applications menu's question for good.
fn decline(s: &mut State) {
    let declined = edit(s, |dialog| dialog.offer);
    super::close(s);
    if declined == Some(Offer::ApplicationsMenu) {
        let client = s.svc.client.clone();
        let declining = async move { client.answer_applications_menu(false).await };
        short_work::run(s, declining, |_, _| {});
    }
}
