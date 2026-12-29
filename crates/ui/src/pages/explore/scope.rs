//! The sources over Explore's results: "All", then a chip per creator and repository with its
//! count, then skills.sh's; and the picked source's header with Clear filter.

use super::cards::{caption, creator_avatar, skill_count};
use super::query::{Chip, Local, Remote, Source, repository_glyph};
use super::{ExplorePage, pick, repositories};
use crate::state::State;
use rune::{Color, El, Icon, Tx, col, icon, row, text};
use rune_kit::{IconButton, IconButtonVariant, Kit};
use skillbinder_design::chip::ChipTone;
use skillbinder_design::explore::{SCOPE_AVATAR, SOURCE_AVATAR};
use skillbinder_design::icons::GLOBE;
use skillbinder_design::toggle_chip::ToggleChip;
use skillbinder_design::tokens::{icon as glyph, space, text as style};
use skillbinder_proto::owner_repo;

/// The chips over the results; picking the picked one again returns to every source.
pub(super) fn chips(
    s: &State,
    local: Local,
    search: &str,
    picked: Option<&Source>,
    remote: &Remote,
    k: &Kit,
) -> El {
    let all = SourceChip {
        key: "explore-chip-all".to_owned(),
        name: "All".to_owned(),
        mark: None,
        count: None,
        source: None,
    };
    let sources = local
        .chips(search, picked)
        .into_iter()
        .map(|(chip, count)| {
            let source = chip.source();
            let on = picked == Some(&source);
            let (key, name, mark) = match chip {
                Chip::Creator(creator) => (
                    format!("explore-chip-{}", creator.id),
                    creator.name.clone(),
                    creator_avatar(s, creator, SOURCE_AVATAR, k),
                ),
                Chip::Repository(repository) => (
                    format!("explore-chip-repository-{}", repository.id),
                    owner_repo(&repository.url),
                    mark(repository_glyph(&repository.url), ink(on, k)),
                ),
            };
            SourceChip {
                key,
                name,
                mark: Some(mark),
                count: Some(count),
                source: Some(source),
            }
        });
    let on = picked == Some(&Source::SkillsSh);
    let skills_sh = SourceChip {
        key: "explore-chip-skills-sh".to_owned(),
        name: "skills.sh".to_owned(),
        mark: Some(mark(&GLOBE, ink(on, k))),
        count: remote.count(),
        source: Some(Source::SkillsSh),
    };
    let chips = [all].into_iter().chain(sources).chain([skills_sh]);
    row()
        .key("explore-chips")
        .w_full()
        .flex_wrap()
        .gap(space::SM)
        .children(chips.map(|chip| chip.build(picked, k)))
}

/// A chip that narrows Explore to `source`, or to every source for none.
struct SourceChip {
    key: String,
    name: String,
    mark: Option<El>,
    count: Option<usize>,
    source: Option<Source>,
}

impl SourceChip {
    fn build(self, picked: Option<&Source>, k: &Kit) -> El {
        let Self {
            key,
            name,
            mark,
            count,
            source,
        } = self;
        let on = picked == source.as_ref();
        let mut chip = ToggleChip::new(key.as_str(), on).label(name.as_str());
        if let Some(mark) = mark {
            chip = chip.child(mark);
        }
        let word = |word: String, ink| text(word).font(style::CAPTION_SM).color(ink);
        chip = chip.child(word(name, ink(on, k)));
        if let Some(count) = count {
            let tone = match on {
                true => ink(on, k),
                false => k.c.text_muted,
            };
            let count = word(count.to_string(), tone).key(format!("{key}-count"));
            chip = chip.child(count);
        }
        let next = source.filter(|_| !on);
        chip.on_press(move |s: &mut State, tx: &mut Tx| pick(s, next.clone(), tx))
            .build(k)
    }
}

/// A chip's ink, `on` or off.
fn ink(on: bool, k: &Kit) -> Color {
    match on {
        true => ChipTone::Accent.ink(k),
        false => ChipTone::Outline.ink(k),
    }
}

fn mark(art: &'static Icon, ink: Color) -> El {
    icon(art, glyph::XS).color(ink).a11y_hidden()
}

/// The picked source's header: a creator's avatar, name, and how many skills; a repository's
/// glyph, name, URL, and Install all; or skills.sh's; then Clear filter. None for a source that
/// is gone.
pub(super) fn header(s: &State, shown: &ExplorePage, local: Local, k: &Kit) -> Option<El> {
    let source = shown.source.as_ref()?;
    let (leading, title, subtitle, action) = match source {
        Source::Creator(id) => {
            let mut creators = local.catalog.creators.iter();
            let creator = creators.find(|creator| &creator.id == id)?;
            let skills = local.results("", Some(source)).len();
            let avatar = creator_avatar(s, creator, SCOPE_AVATAR, k);
            let skills = caption(skill_count(skills), k);
            (avatar, creator.name.clone(), Some(skills), None)
        }
        Source::Repository(id) => {
            let repository = local.repository(id)?;
            (
                repositories::tile(&repository.url, k),
                owner_repo(&repository.url),
                Some(repositories::url_line(&repository.url, k)),
                Some(repositories::install_all_control(s, shown, repository, k)),
            )
        }
        Source::SkillsSh => {
            let globe = icon(&GLOBE, glyph::MD).color(k.c.text_muted).a11y_hidden();
            let globe = row().size(SCOPE_AVATAR, SCOPE_AVATAR).center().child(globe);
            (globe, "skills.sh".to_owned(), None, None)
        }
    };
    let title = text(title)
        .key("explore-scope-title")
        .font(style::TITLE_SM)
        .color(k.c.text_base)
        .truncate()
        .min_w(0.0);
    let clear = IconButton::new(k.glyph.close)
        .variant(IconButtonVariant::Ghost)
        .label("Clear filter")
        .help("Clear filter")
        .on_press(|s: &mut State, tx: &mut Tx| pick(s, None, tx))
        .build(k)
        .key("explore-clear-filter");
    let words = col()
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .child(title)
        .children(subtitle);
    let header = row()
        .key("explore-scope")
        .w_full()
        .gap(space::LG)
        .items_center()
        .child(leading)
        .child(words)
        .children(action)
        .child(clear);
    Some(header)
}
