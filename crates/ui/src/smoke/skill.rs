//! A library skill's page: it shows its slug and reads its `SKILL.md`, frontmatter first, and
//! Return on Library in its header leads back.

use super::driver::{Driver, ensure};
use crate::state::{Route, State};
use rune::{Key, KeyEvent, Mods};
use skillbinder_proto::SkillId;

const CRUMB: &str = "crumb-library";

pub(super) fn steps(driver: &Driver) -> Result<(), String> {
    let Some(id) = driver.read(shown)? else {
        return Err("the window shows no skill's page".to_owned());
    };
    let file = format!("skill-{id}");
    driver.expect("the page reads the skill's SKILL.md", move |_, frame| {
        ensure(frame.shows("skill-page"), "the page is not on screen")?;
        ensure(
            frame.shows_text_in("header", id.as_str()),
            "its header lacks the slug",
        )?;
        ensure(
            frame.shows_text_in(&format!("{file}-frontmatter"), id.as_str()),
            "its frontmatter is not on screen",
        )
    })?;
    driver.act(|_, tx| tx.focus(CRUMB, true));
    driver.expect("Library in the header takes focus", |_, frame| {
        ensure(frame.focus_within(CRUMB), "focus is elsewhere")
    })?;
    driver.act(|_, tx| {
        tx.send_key(KeyEvent {
            key: Key::Enter,
            mods: Mods::NONE,
        });
    });
    driver.expect("Return leads back to Library", |_, frame| {
        ensure(frame.shows("library"), "Library is not on screen")
    })
}

fn shown(s: &State) -> Option<SkillId> {
    match s.window.as_ref()?.nav.route() {
        Route::Skill(id) => Some(id.clone()),
        _ => None,
    }
}
