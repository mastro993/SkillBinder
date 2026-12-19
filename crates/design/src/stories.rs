//! The playground's stories (ADR 0045), in `native-test` builds only: the token scales today, and
//! a story for each component in the README's catalog as components are rebuilt on Rune. A
//! `native-test` app mounts them; `--playground "<story>" --snap <path>` captures one with no
//! window.

#[cfg(test)]
mod tests;

use crate::kit::kit;
use crate::tokens::{radius, space, text as style};
use rune::{El, Playground, Story, col, el, text};
use rune_kit::Kit;

/// A story drawn from the kit alone, by its playground path.
type Stateless = (&'static str, fn(&Kit) -> El);

const STORIES: [Stateless; 3] = [
    ("Tokens/Type", type_levels),
    ("Tokens/Spacing", spacing),
    ("Tokens/Radius", radii),
];

/// Every story, for a playground on any app state `S`.
pub fn stories<S: 'static>() -> Playground<S> {
    STORIES
        .into_iter()
        .fold(Playground::new(), |playground, (name, view)| {
            let story = Story::new(name, || (), move |_: &(), cx| view(&kit(cx.system_dark())));
            playground.story(story)
        })
}

/// Each type level, named, in its own style.
fn type_levels(k: &Kit) -> El {
    sheet(k, style::ALL, |level| {
        text("Skills bind your agents")
            .font(*level)
            .color(k.c.text_base)
    })
}

/// Each spacing value as a bar that long.
fn spacing(k: &Kit) -> El {
    sheet(k, space::ALL, |value| {
        el().w(*value).h(space::MD).fill(k.c.bg_accent)
    })
}

/// Each corner radius on a square control.
fn radii(k: &Kit) -> El {
    sheet(k, radius::ALL, |value| {
        let side = space::CONTROL_MD;
        el().w(side).h(side).radius(*value).fill(k.c.bg_accent)
    })
}

/// One entry per token, its `DESIGN.md` name over its sample.
fn sheet<T>(k: &Kit, tokens: &[(&str, T)], sample: impl Fn(&T) -> El) -> El {
    let entries = tokens.iter().map(|(name, token)| {
        let name = text(*name).font(style::MONO_SM).color(k.c.text_muted);
        col().gap(space::XXS).child(name).child(sample(token))
    });
    col()
        .gap(space::LG)
        .padding(space::XL)
        .fill(k.c.page)
        .children(entries)
}
