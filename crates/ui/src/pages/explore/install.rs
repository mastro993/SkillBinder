//! Explore's Install action on a card, a row, or the detail dialog: Install, Installing while it
//! runs, or "In library"; unavailable, saying why, for a slug the library holds from elsewhere,
//! without Git, and for a skills.sh result with no folder in its repository. A failed install
//! keeps Install and adds one error line; a finished one toasts with Show in Library (I1 to I7).

use super::cards::caption;
use super::git_missing;
use super::query::{Found, Offer, not_found};
use crate::state::State;
use crate::toasts;
use rune::{El, icon, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit, Spinner};
use skillbinder_client::Client;
use skillbinder_design::icons::TICK;
use skillbinder_design::notice::danger_notice;
use skillbinder_design::tokens::{icon as glyph, space};
use skillbinder_proto::{Resolution, SkillId};

/// Why Install and Install all are unavailable without Git.
pub(super) const NEEDS_GIT: &str = "Installing needs Git";

/// `found`'s action at the end of its card or row, or in its dialog's header.
pub(crate) fn action(s: &State, found: Found, k: &Kit) -> El {
    if found.in_library(&s.snapshot) {
        return in_library(k);
    }
    let slug = found.slug();
    let installing = found.installing(&s.snapshot);
    let label = match installing {
        true => "Installing",
        false => "Install",
    };
    let button = Button::new(format!("{label} {slug}"))
        .control_size(ControlSize::Small)
        .label_with(move |font, ink| text(label).font(font).color(ink));
    let button = match (installing, unavailable(s, found)) {
        (_, Some(why)) => button
            .variant(ButtonVariant::Outline)
            .aria_disabled(true)
            .help(why),
        (true, None) => button
            .variant(ButtonVariant::Loading)
            .aria_disabled(true)
            .leading(Spinner::new().size(glyph::SM).build(k)),
        (false, None) => {
            let offer = found.offer();
            button
                .variant(ButtonVariant::Outline)
                .on_press(move |s: &mut State| install(s, offer.clone()))
        }
    };
    button
        .build(k)
        .key(format!("explore-install-{}", found.key()))
}

/// Why `found` can't be installed, if it can't.
fn unavailable(s: &State, found: Found) -> Option<String> {
    if found.collides(&s.snapshot) {
        let slug = found.slug();
        return Some(format!("Your library has another skill named {slug}"));
    }
    if git_missing(s) {
        return Some(NEEDS_GIT.to_owned());
    }
    let missing = found.is_missing(&s.snapshot);
    missing.then(|| not_found(found.url()))
}

/// The quiet mark of a skill the library holds from the same source.
fn in_library(k: &Kit) -> El {
    let mark = icon(&TICK, glyph::XS).color(k.c.text_muted).a11y_hidden();
    row()
        .key("in-library")
        .gap(space::XS)
        .items_center()
        .min_h(space::CONTROL_SM)
        .child(mark)
        .child(caption("In library", k))
}

/// The line saying why `found` has no Install, or why its last one failed.
pub(crate) fn error_line(s: &State, found: Found, k: &Kit) -> Option<El> {
    let line = found.problem(&s.snapshot)?;
    let key = format!("explore-install-error-{}", found.key());
    Some(danger_notice(key, line, k))
}

/// Installs `offer` while the page stays usable; the projection shows it installing, and its
/// failure.
fn install(s: &mut State, offer: Offer) {
    let (app, client) = (s.svc.app.clone(), s.svc.client.clone());
    s.svc.client.runtime().spawn(async move {
        if offer.clone().install(&client).await.is_ok() {
            let slug = landed_slug(&client, offer);
            app.update(move |s, _| installed(s, slug));
        }
    });
}

/// The slug `offer` landed under: its folder's once a skills.sh result was resolved.
fn landed_slug(client: &Client, offer: Offer) -> String {
    let resolutions = &client.snapshot().explore.resolutions;
    match (resolutions.get(&offer.found().key()), &offer) {
        (Some(Resolution::Resolved(skill)), Offer::SkillsSh(_)) => skill.slug.clone(),
        _ => offer.found().slug().to_owned(),
    }
}

/// An install landed: the window's toast says so and offers Show in Library, wherever the user is
/// by then.
pub(super) fn installed(s: &mut State, slug: String) {
    if let Some(window) = &mut s.window {
        let line = format!("Installed {slug}");
        toasts::offer_library(window, line, SkillId(slug));
    }
}
