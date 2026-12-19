//! Found skills: the not-in-library candidates grouped into one skill per key, each with its
//! versions, and where a version was found, as the dialog, the place pages, and the command say.

use crate::pages::import::review::place_name;
use crate::pages::library::copies::shown_dir;
use skillbinder_proto::{AppSnapshot, Candidate, CandidateLocation};
use std::{collections::BTreeMap, path::Path};

/// One found skill and its versions, in the order the scan lists them.
pub(crate) struct FoundSkill<'a> {
    pub key: &'a str,
    pub versions: Vec<&'a Candidate>,
}

/// Groups `listed` by key, keeping the order of each key's first version.
pub(crate) fn found_skills<'a>(listed: &[&'a Candidate]) -> Vec<FoundSkill<'a>> {
    let mut skills: Vec<FoundSkill<'a>> = Vec::new();
    let mut index: BTreeMap<&str, usize> = BTreeMap::new();
    for &candidate in listed {
        match index.get(candidate.key.as_str()) {
            Some(&at) => skills[at].versions.push(candidate),
            None => {
                index.insert(&candidate.key, skills.len());
                skills.push(FoundSkill {
                    key: &candidate.key,
                    versions: vec![candidate],
                });
            }
        }
    }
    skills
}

/// Where a version was found: its skill directory with home as `~`, then the Agents rows or the
/// workspace that read it, as the app names places.
pub(crate) fn location_label(location: &CandidateLocation, snapshot: &AppSnapshot) -> String {
    let directory = skill_directory(location);
    let shown = shown_dir(&directory, &snapshot.home);
    let place = place_name(
        &directory,
        &snapshot.agents,
        &snapshot.workspaces,
        &snapshot.home,
    );
    if place == shown {
        shown
    } else {
        format!("{shown} · {place}")
    }
}

/// The directory holding a found skill's folder at `location`: its skill directory, or for a
/// skill nested deeper, the folder it sits in.
pub(crate) fn skill_directory(location: &CandidateLocation) -> String {
    Path::new(&location.display_path)
        .parent()
        .map_or_else(String::new, |parent| parent.display().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use skillbinder_proto::{CandidateId, ValidationStatus};

    fn version(id: &str, key: &str, preferred: bool, validation: ValidationStatus) -> Candidate {
        Candidate {
            id: CandidateId(id.to_owned()),
            key: key.to_owned(),
            preferred,
            matches_source: false,
            modified: None,
            skill_id: None,
            held: None,
            slug: key.to_owned(),
            description: String::new(),
            locations: Vec::new(),
            validation,
            messages: Vec::new(),
            total_bytes: 1,
            file_count: 1,
        }
    }

    #[test]
    fn versions_group_by_key_in_the_order_the_scan_lists_them() {
        let a1 = version("a1", "a", false, ValidationStatus::Valid);
        let b = version("b", "b", true, ValidationStatus::Valid);
        let a2 = version("a2", "a", true, ValidationStatus::Valid);
        let skills = found_skills(&[&a1, &b, &a2]);
        let keys: Vec<_> = skills.iter().map(|skill| skill.key).collect();
        assert_eq!(keys, ["a", "b"]);
        let ids: Vec<_> = skills[0].versions.iter().map(|v| v.id.0.as_str()).collect();
        assert_eq!(ids, ["a1", "a2"]);
    }
}
