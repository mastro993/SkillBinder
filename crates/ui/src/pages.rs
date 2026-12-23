//! One module per page: its state, view, handlers, and the queries only it reads. A page not on
//! this branch yet keeps only the queries other code reads, until it is ported (ADR 0044).

pub(crate) mod agents;
pub(crate) mod explore;
pub(crate) mod import;
pub(crate) mod library;
pub(crate) mod place;
pub(crate) mod skill;
pub(crate) mod sync;
pub(crate) mod workspace;

use crate::skill_list::SkillList;
use crate::snapshot_query::library_skill;
use crate::state::State;
use rune::PointerPress;
use skillbinder_proto::{AppSnapshot, FolderId, SkillId};

/// What the pages keep between frames.
#[derive(Default)]
pub(crate) struct Pages {
    pub(crate) list: SkillList,
    pub(crate) menu: Option<Menu>,
    pub(crate) library: library::LibraryPage,
    pub(crate) place: place::PlacePage,
    pub(crate) skill: skill::SkillPage,
    /// The skill whose place popover is open, on whichever page shows its trigger.
    pub(crate) popover: Option<SkillId>,
}

/// The menu open on the page.
pub(crate) enum Menu {
    /// A folder tab's, at the pointer.
    Folder(FolderId, PointerPress),
    /// A skill's, at the pointer, with its Move to folder submenu open or not.
    Skill {
        id: SkillId,
        at: PointerPress,
        moving: bool,
    },
    /// The toolbar's segments, folded into one menu on a narrow page.
    Filters,
}

impl Menu {
    /// The library skill the menu acts on.
    fn skill(&self) -> Option<&SkillId> {
        match self {
            Self::Skill { id, .. } => Some(id),
            Self::Folder(..) | Self::Filters => None,
        }
    }
}

pub(crate) fn open_menu(s: &mut State, menu: Menu) {
    if let Some(window) = &mut s.window {
        window.pages.menu = Some(menu);
    }
}

pub(crate) fn close_menu(s: &mut State) {
    if let Some(window) = &mut s.window {
        window.pages.menu = None;
    }
}

impl Pages {
    /// Follows `snapshot`: a popover or a menu whose skill is gone closes.
    pub(crate) fn follow(&mut self, snapshot: &AppSnapshot) {
        let gone = |id: &SkillId| library_skill(snapshot, id).is_none();
        self.popover.take_if(|id| gone(id));
        self.menu.take_if(|menu| menu.skill().is_some_and(gone));
        self.list.follow(snapshot);
    }

    /// The window left its page: what belongs to one page closes.
    pub(crate) fn leave(&mut self) {
        self.popover = None;
        self.menu = None;
        self.library.leave();
        self.skill = skill::SkillPage::default();
    }
}
