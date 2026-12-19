//! What a blocking change is (ADR 0007) and what it says while it runs: the menu's header and the
//! command's progress line.

/// The change the app is blocked for.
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
}

impl Activity {
    /// What the change says while it runs: the menu's Presets header and the command's progress
    /// line.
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
    use super::Activity;

    #[test]
    fn titles_name_each_change() {
        let importing = Activity::Importing { skills: 6 };
        assert_eq!(importing.title(), "Importing 6 skills");
        let adding = |slugs: &[&str]| Activity::Adding {
            skills: slugs.iter().map(|slug| (*slug).to_owned()).collect(),
        };
        assert_eq!(adding(&["pdf"]).title(), "Adding pdf");
        let turning_on = |agents: &[&str]| Activity::TurningOn {
            agents: agents.iter().map(|agent| (*agent).to_owned()).collect(),
        };
        assert_eq!(turning_on(&["Cursor"]).title(), "Adding skills to Cursor");
        assert_eq!(turning_on(&["A", "B"]).title(), "Adding skills to 2 agents");
    }
}
