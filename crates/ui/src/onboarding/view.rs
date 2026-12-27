//! Onboarding's frame (design F1 to F4, P1): the shown step in a centered column under
//! "SkillBinder · Step N of M" and its title, with Back at the left of the button row and the
//! step's actions at its right.

use super::{agents, command_line, connect, data_location, git, go, import, shown, still};
use crate::state::State;
use rune::{El, ScrollSpec, col, el, row, text};
use rune_kit::{Button, ButtonVariant, Kit};
use skillbinder_design::icons::ARROW_LEFT;
use skillbinder_design::onboarding::{BUTTONS_GAP, COLUMN, FADE, WIDE_COLUMN};
use skillbinder_design::section_header::section_header;
use skillbinder_design::tokens::{space, text as style};
use skillbinder_proto::OnboardingStep;

/// A step's part of the frame.
pub(super) struct StepView {
    pub(super) title: &'static str,
    /// Its column is [`WIDE_COLUMN`] rather than [`COLUMN`].
    pub(super) wide: bool,
    /// What sits under the title: the lead, then the step's content.
    pub(super) body: Vec<El>,
    /// The button at the left of the button row, after Back, such as Skip.
    pub(super) leading: Option<El>,
    /// The buttons at the right of the button row, the primary last.
    pub(super) actions: Vec<El>,
}

/// The shown step in its frame.
pub(crate) fn view(s: &State, k: &Kit) -> El {
    let Some(place) = shown(s) else {
        return el();
    };
    let StepView {
        title,
        wide,
        body,
        leading,
        actions,
    } = match place.step {
        OnboardingStep::DataLocation => data_location::view(s, k),
        OnboardingStep::Git => git::view(s, &place, k),
        OnboardingStep::Agents => agents::view(s, &place, k),
        OnboardingStep::CommandLine => command_line::view(s, &place, k),
        OnboardingStep::ConnectAgents => connect::view(s, &place, k),
        OnboardingStep::Import => import::view(s, k),
    };
    // A held step keeps the frame until it moves on by itself or by its own Continue, so going
    // elsewhere would only redirect that move.
    let still = still(s);
    let back = place.back.map(|step| {
        Button::new("Back")
            .variant(ButtonVariant::Neutral)
            .icon(&ARROW_LEFT)
            .aria_disabled(still)
            .on_press(move |s: &mut State| go(s, step))
            .build(k)
            .key("onboarding-back")
    });
    // A done step gone back to leads on to the next one, except Choose your agents, whose Continue
    // saves the choice again.
    let forward = place
        .forward
        .filter(|_| place.step != OnboardingStep::Agents)
        .map(|step| {
            let on = move |s: &mut State| go(s, step);
            let submit = ButtonVariant::Submit;
            button("Continue", "onboarding-continue", submit, still, on, k)
        });
    let width = if wide { WIDE_COLUMN } else { COLUMN };
    let head = col()
        .gap(space::XS)
        .child(section_header(
            "onboarding-eyebrow",
            place.eyebrow(),
            None,
            k,
        ))
        .child(
            text(title)
                .key("onboarding-title")
                .role("heading")
                .font(style::TITLE_LG)
                .color(k.c.text_base),
        );
    // The content and buttons sit centered together. Content taller than the window scrolls at the
    // window's edge, never inside the column, and fades out over the buttons, which stay in view
    // (design A4).
    let content = col()
        .key(format!("onboarding-{:?}", place.step))
        .w_full()
        .shrink()
        .min_h(0.0)
        .items_center()
        .scroll(ScrollSpec::default())
        .scroll_edge_fade(FADE)
        // A tile the focus brings into view stops clear of the fade.
        .scroll_margin(FADE)
        .child(
            col()
                .key("onboarding-content")
                .w(width)
                .pt(space::XXL)
                .pb(FADE)
                .gap(space::XL)
                .child(head)
                .children(body),
        );
    let buttons = row()
        .key("onboarding-buttons")
        .w(width)
        .pt(BUTTONS_GAP - FADE)
        .pb(space::XXL)
        .gap(space::MD)
        .items_center()
        .children(back)
        .children(leading)
        .child(el().grow(1.0))
        .children(actions)
        .children(forward);
    col()
        .key("onboarding")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .items_center()
        .justify_center()
        .child(content)
        .child(buttons)
}

/// A step's button keyed `key`, which does nothing while `inactive`.
pub(super) fn button(
    label: &str,
    key: &str,
    variant: ButtonVariant,
    inactive: bool,
    press: impl Fn(&mut State) + 'static,
    k: &Kit,
) -> El {
    Button::new(label)
        .variant(variant)
        .aria_disabled(inactive)
        .on_press(press)
        .build(k)
        .key(key)
}

/// A step's primary button, or an outline one once the step is `settled`, when the frame's
/// Continue is the primary.
pub(super) fn primary(settled: bool) -> ButtonVariant {
    match settled {
        true => ButtonVariant::Neutral,
        false => ButtonVariant::Submit,
    }
}

/// The muted text under a step's title.
pub(super) fn lead(line: &str, k: &Kit) -> El {
    text(line)
        .key("onboarding-lead")
        .font(style::BODY_MD)
        .color(k.c.text_muted)
        .wrap()
}

/// A muted `body-sm` line keyed `key` under the lead.
pub(super) fn note(line: &str, key: &str, k: &Kit) -> El {
    text(line)
        .key(key)
        .font(style::BODY_SM)
        .color(k.c.text_muted)
        .wrap()
}
