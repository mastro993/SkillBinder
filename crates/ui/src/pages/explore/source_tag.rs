//! The tag saying where a result comes from: its creator, one of your repositories, or skills.sh.
//! A press on the first two narrows Explore to the source.

use super::cards::{caption, creator_avatar, pressable};
use super::pick;
use super::query::{Found, Local, Source, creator_of, repository_glyph};
use crate::state::State;
use rune::{El, Tx, icon, row};
use rune_kit::Kit;
use skillbinder_design::explore::SOURCE_AVATAR;
use skillbinder_design::icons::GLOBE;
use skillbinder_design::tokens::{icon as glyph, space};
use skillbinder_proto::{CatalogOrigin, CatalogSkill, owner_repo};

/// `found`'s source tag, its tooltip naming the repository; none for a skill whose creator or
/// repository is gone.
pub(super) fn view(s: &State, local: Local, found: Found, k: &Kit) -> Option<El> {
    let key = format!("explore-source-{}", found.key());
    let skill = match found {
        Found::Skill(skill) => skill,
        Found::Result(_) => return Some(skills_sh(key, found.url(), k)),
    };
    let (mark, name, tooltip, source) = match &skill.origin {
        CatalogOrigin::SkillsSh { .. } => return Some(skills_sh(key, found.url(), k)),
        CatalogOrigin::Curated { .. } => curated(s, local, skill, k)?,
        CatalogOrigin::Repository { .. } => listed(local, skill, k)?,
    };
    let drawn = tag(mark, &name, k).help(tooltip);
    let narrow = move |s: &mut State, tx: &mut Tx| pick(s, Some(source.clone()), tx);
    Some(pressable(drawn, key, &name, narrow))
}

/// A tag's mark, name, tooltip, and the source it narrows to.
type Parts = (El, String, String, Source);

fn curated(s: &State, local: Local, skill: &CatalogSkill, k: &Kit) -> Option<Parts> {
    let creator = creator_of(local.catalog, skill)?;
    Some((
        creator_avatar(s, creator, SOURCE_AVATAR, k),
        creator.name.clone(),
        owner_repo(&skill.source.url),
        Source::Creator(creator.id.clone()),
    ))
}

fn listed(local: Local, skill: &CatalogSkill, k: &Kit) -> Option<Parts> {
    let repository = local.repository_of(skill)?;
    let mark = icon(repository_glyph(&repository.url), glyph::XS);
    Some((
        mark.color(k.c.text_muted).a11y_hidden(),
        owner_repo(&repository.url),
        repository.url.clone(),
        Source::Repository(repository.id.clone()),
    ))
}

fn skills_sh(key: String, url: &str, k: &Kit) -> El {
    let mark = icon(&GLOBE, glyph::XS).color(k.c.text_muted).a11y_hidden();
    tag(mark, "skills.sh", k)
        .key(key)
        .help(format!("{} · skills.sh", owner_repo(url)))
}

fn tag(mark: El, name: &str, k: &Kit) -> El {
    row()
        .gap(space::XS)
        .items_center()
        .child(mark)
        .child(caption(name, k))
}
