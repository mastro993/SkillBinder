//! What a blocking change is (ADR 0007) and what it says: the strip's label and title, the menu's
//! header and the command's progress line while it runs, and the toast once it lands.

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Activity {
    /// Activating the preset named `preset`.
    Switching { preset: String },
    /// Deleting the active preset named `preset`, which activates the Default preset.
    DeletingActive { preset: String },
    /// Applying an import of `skills` reviewed skills.
    Importing { skills: usize },
    /// Adding these library skills, by slug, to a workspace or your agents.
    Adding { skills: Vec<String> },
    /// Turning on the agents of these Agents rows, by name, which applies the active preset to
    /// them.
    TurningOn { agents: Vec<String> },
    /// Turning library skill `skill` on (`on`) or off at `place`, from the place popover.
    Placing {
        skill: String,
        place: String,
        on: bool,
    },
}

/// What a blocking change reports when it lands.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct Landing {
    /// The skills an import brought into the library.
    pub(crate) imported: usize,
}

impl Activity {
    /// The running pill's label.
    pub(crate) fn label(&self) -> &'static str {
        match self {
            Self::Switching { .. } | Self::DeletingActive { .. } => "Switching…",
            Self::Importing { .. } => "Importing…",
            Self::Adding { .. } | Self::TurningOn { .. } | Self::Placing { on: true, .. } => {
                "Adding…"
            }
            Self::Placing { on: false, .. } => "Removing…",
        }
    }

    /// The first line of the running pill's tooltip, the menu's Presets header, and the
    /// command's progress line while the change runs.
    pub(crate) fn title(&self) -> String {
        match self {
            Self::Switching { preset } => format!("Switching to {preset}"),
            Self::DeletingActive { .. } => "Switching to Default".to_owned(),
            Self::Importing { skills: count } => skills("Importing", *count),
            Self::Adding { skills } => named("Adding", skills),
            Self::TurningOn { agents } => match agents.as_slice() {
                [agent] => format!("Adding skills to {agent}"),
                agents => format!("Adding skills to {} agents", agents.len()),
            },
            Self::Placing { skill, place, on } => match on {
                true => format!("Adding {skill} to {place}"),
                false => format!("Removing {skill} from {place}"),
            },
        }
    }

    /// The toast once the change lands with nothing for the user.
    pub(crate) fn toast(&self, landing: &Landing) -> String {
        match self {
            Self::Switching { preset } => format!("Switched to {preset}"),
            Self::DeletingActive { preset } => format!("Deleted {preset} · Switched to Default"),
            Self::Importing { .. } => skills("Imported", landing.imported),
            Self::Adding { skills } => named("Added", skills),
            Self::TurningOn { agents } => match agents.as_slice() {
                [agent] => format!("{agent} is on"),
                [first, second] => format!("{first} and {second} are on"),
                agents => format!("{} agents are on", agents.len()),
            },
            Self::Placing { skill, place, on } => match on {
                true => format!("Added {skill} to {place}"),
                false => format!("Removed {skill} from {place}"),
            },
        }
    }
}

/// `<verb> 1 skill` or `<verb> <n> skills`.
fn skills(verb: &str, count: usize) -> String {
    match count {
        1 => format!("{verb} 1 skill"),
        count => format!("{verb} {count} skills"),
    }
}

/// `<verb> <slug>` for one skill, otherwise `<verb> <n> skills`.
fn named(verb: &str, slugs: &[String]) -> String {
    match slugs {
        [slug] => format!("{verb} {slug}"),
        slugs => skills(verb, slugs.len()),
    }
}

#[cfg(test)]
mod tests {
    use super::{Activity, Landing};

    fn switching() -> Activity {
        Activity::Switching {
            preset: "Frontend".to_owned(),
        }
    }

    #[test]
    fn labels_titles_and_toasts_name_each_change() {
        let deleting = Activity::DeletingActive {
            preset: "Frontend".to_owned(),
        };
        let importing = Activity::Importing { skills: 6 };
        let imported = |count| Landing { imported: count };
        assert_eq!(switching().label(), "Switching…");
        assert_eq!(deleting.label(), "Switching…");
        assert_eq!(importing.label(), "Importing…");
        assert_eq!(importing.title(), "Importing 6 skills");
        assert_eq!(switching().toast(&imported(0)), "Switched to Frontend");
        assert_eq!(
            deleting.toast(&imported(0)),
            "Deleted Frontend · Switched to Default"
        );
        assert_eq!(importing.toast(&imported(6)), "Imported 6 skills");
        assert_eq!(importing.toast(&imported(1)), "Imported 1 skill");
        let adding = |slugs: &[&str]| Activity::Adding {
            skills: slugs.iter().map(|slug| (*slug).to_owned()).collect(),
        };
        assert_eq!(adding(&["pdf"]).label(), "Adding…");
        assert_eq!(adding(&["pdf"]).title(), "Adding pdf");
        assert_eq!(adding(&["pdf"]).toast(&imported(0)), "Added pdf");
        assert_eq!(
            adding(&["pdf", "a", "b"]).toast(&imported(0)),
            "Added 3 skills"
        );
        let turning_on = |agents: &[&str]| Activity::TurningOn {
            agents: agents.iter().map(|agent| (*agent).to_owned()).collect(),
        };
        assert_eq!(turning_on(&["Cursor"]).label(), "Adding…");
        assert_eq!(turning_on(&["Cursor"]).title(), "Adding skills to Cursor");
        assert_eq!(turning_on(&["A", "B"]).title(), "Adding skills to 2 agents");
        assert_eq!(turning_on(&["Cursor"]).toast(&imported(0)), "Cursor is on");
        assert_eq!(
            turning_on(&["Windsurf", "Kiro CLI"]).toast(&imported(0)),
            "Windsurf and Kiro CLI are on"
        );
        assert_eq!(
            turning_on(&["A", "B", "C"]).toast(&imported(0)),
            "3 agents are on"
        );
        let placing = |on| Activity::Placing {
            skill: "pdf".to_owned(),
            place: "Claude Code".to_owned(),
            on,
        };
        assert_eq!(placing(true).label(), "Adding…");
        assert_eq!(placing(true).title(), "Adding pdf to Claude Code");
        assert_eq!(
            placing(true).toast(&imported(0)),
            "Added pdf to Claude Code"
        );
        assert_eq!(placing(false).label(), "Removing…");
        assert_eq!(placing(false).title(), "Removing pdf from Claude Code");
        assert_eq!(
            placing(false).toast(&imported(0)),
            "Removed pdf from Claude Code"
        );
    }
}
