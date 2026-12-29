//! One module per page: its state, view, handlers, and the queries only it reads.

pub(crate) mod agents;
pub(crate) mod explore;
pub(crate) mod import;
pub(crate) mod library;
pub(crate) mod place;
pub(crate) mod plugins;
pub(crate) mod settings;
pub(crate) mod skill;
pub(crate) mod sync;
pub(crate) mod workspace;

use crate::skill_list::SkillList;
use crate::snapshot_query::library_skill;
use crate::state::State;
use rune::PointerPress;
use skillbinder_proto::{AppSnapshot, FolderId, SkillId, WorkspaceId};

/// What the pages keep between frames.
#[derive(Default)]
pub(crate) struct Pages {
    pub(crate) list: SkillList,
    pub(crate) menu: Option<Menu>,
    pub(crate) library: library::LibraryPage,
    pub(crate) explore: explore::ExplorePage,
    pub(crate) place: place::PlacePage,
    pub(crate) plugins: plugins::PluginsPage,
    pub(crate) skill: skill::SkillPage,
    pub(crate) settings: settings::SettingsPage,
    pub(crate) sync: sync::SyncPage,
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
    /// The agents of a skill's row on a workspace's page.
    Agents {
        workspace: WorkspaceId,
        skill: SkillId,
    },
    /// The ways to add a skill on a place's page.
    Add,
    /// Sync's other remote actions.
    Sync,
}

impl Menu {
    /// Whether what the menu acts on is gone: its skill, the skill from the workspace, or the
    /// remote, with Git.
    fn is_gone(&self, snapshot: &AppSnapshot) -> bool {
        match self {
            Self::Skill { id, .. } => library_skill(snapshot, id).is_none(),
            Self::Agents { workspace, skill } => {
                let mut workspaces = snapshot.workspaces.iter();
                !workspaces.any(|w| &w.id == workspace && w.skills.contains_key(skill))
            }
            Self::Sync => {
                snapshot.sync.remote.is_none() || snapshot.bootstrap.git_version.is_none()
            }
            Self::Folder(..) | Self::Filters | Self::Add => false,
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
        let popover = &mut self.popover;
        popover.take_if(|id| library_skill(snapshot, id).is_none());
        self.menu.take_if(|menu| menu.is_gone(snapshot));
        self.list.follow(snapshot);
        self.sync.follow(snapshot);
    }

    /// The window left its page: what belongs to one page closes.
    pub(crate) fn leave(&mut self) {
        self.popover = None;
        self.menu = None;
        self.library.leave();
        self.explore.leave();
        self.place.leave();
        self.plugins.leave();
        self.settings.leave();
        self.sync.leave();
        self.skill = skill::SkillPage::default();
    }
}
