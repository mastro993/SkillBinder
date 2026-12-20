//! A found skill's versions in its row (D4, D5, D9): one version's details and the copies it
//! replaces, or the "N versions" disclosure that opens a radio per version, each with its
//! details. Choosing a radio plans that version.

use super::{ImportSkills, choose_version, edit};
use crate::pages::import::found::location_label;
use crate::pages::import::list::Row;
use crate::pages::import::review::replaced_in;
use crate::pages::library::dates;
use crate::state::State;
use chrono::Utc;
use rune::{El, col, icon, row, text};
use rune_kit::{
    Badge, BadgeVariant, Button, ButtonVariant, ControlSize, Kit, RadioGroup, RadioItem,
};
use skillbinder_design::icons::{ARROW_DOWN, ARROW_RIGHT};
use skillbinder_design::notice::{danger_notice, warning_notice};
use skillbinder_design::tokens::{icon as glyph, space, text as style};
use skillbinder_proto::{AppSnapshot, Candidate, ValidationStatus};

/// Whether a version can be imported: it is not blocked and has files.
fn importable(version: &Candidate) -> bool {
    version.validation != ValidationStatus::Blocked && version.file_count > 0
}

/// A version's radio label: when it was modified, then Invalid or Blocked (D4).
fn version_label(version: &Candidate) -> String {
    let modified = version
        .modified
        .and_then(dates::from_unix)
        .map(|time| format!("Modified {}", dates::relative(time, Utc::now())));
    let status = match version.validation {
        ValidationStatus::Valid | ValidationStatus::Warning => None,
        ValidationStatus::Invalid => Some("Invalid".to_owned()),
        ValidationStatus::Blocked => Some("Blocked".to_owned()),
    };
    [
        Some(modified.unwrap_or_else(|| "Modified at an unknown time".to_owned())),
        status,
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" · ")
}

/// A row's versions, keyed under `import-versions-<key>`.
pub(super) fn view(s: &State, dialog: &ImportSkills, found: &Row<'_>, k: &Kit) -> El {
    let key = found.key();
    let versions = &found.skill.versions;
    let replaced = replacements(s, found, k);
    let shown = found.shown();
    let column = col()
        .key(format!("import-versions-{key}"))
        .min_w(0.0)
        .gap(space::XXS);
    if versions.len() == 1 {
        let details = shown.map(|version| details(&s.snapshot, version, k));
        return column.children(details).children(replaced);
    }
    let open = dialog.expanded.contains(key);
    let toggled = key.to_owned();
    let disclosure = Button::new(format!("{} versions", versions.len()))
        .variant(ButtonVariant::Ghost)
        .control_size(ControlSize::Small)
        .leading(icon(
            if open { &ARROW_DOWN } else { &ARROW_RIGHT },
            glyph::SM,
        ))
        .expanded(open)
        .on_press(move |s: &mut State| expand(s, &toggled))
        .build(k)
        .key(format!("import-versions-toggle-{key}"));
    let column = column.gap(space::SM).child(row().child(disclosure));
    if !open {
        let messages = shown.map_or_else(Vec::new, |version| messages(version, k));
        return column.children(messages).children(replaced);
    }
    let chosen = dialog
        .choices
        .get(key)
        .or(found.item.map(|item| &item.candidate_id));
    let locked = dialog.choosing.is_some() || dialog.refreshing();
    let mut radios = RadioGroup::new()
        .key(format!("import-version-group-{key}"))
        .label(format!("Versions of {key}"))
        .hide_label()
        .disabled(locked);
    for version in versions {
        let planned = found
            .item
            .is_some_and(|item| item.candidate_id == version.id);
        let label = version_label(version);
        let matches = version.matches_source.then(|| {
            Badge::new("Matches source")
                .variant(BadgeVariant::Subtle)
                .build(k)
        });
        let named = row()
            .gap(space::SM)
            .items_center()
            .child(
                text(label.clone())
                    .font(style::CAPTION)
                    .color(k.c.text_base),
            )
            .children(matches);
        let about = col()
            .min_w(0.0)
            .gap(space::XXS)
            .child(named)
            .child(details(&s.snapshot, version, k))
            .children(
                planned
                    .then(|| replacements(s, found, k))
                    .into_iter()
                    .flatten(),
            );
        let (key, id) = (key.to_owned(), version.id.clone());
        radios = radios.item(
            RadioItem::new(label, chosen == Some(&version.id))
                .key(format!("import-version-{}", version.id))
                .content(about)
                .aria_disabled(!importable(version))
                .on_select(move |s: &mut State| choose_version(s, &key, &id)),
        );
    }
    column.child(radios.build(k))
}

/// Opens or closes the versions of the skill `key`.
fn expand(s: &mut State, key: &str) {
    edit(s, |dialog| {
        if !dialog.expanded.remove(key) {
            dialog.expanded.insert(key.to_owned());
        }
    });
}

/// A version's locations as "directory · readers", its size, and its validation messages.
fn details(snapshot: &AppSnapshot, version: &Candidate, k: &Kit) -> El {
    let muted = |line: String| {
        text(line)
            .font(style::CAPTION)
            .color(k.c.text_muted)
            .truncate()
            .min_w(0.0)
    };
    let places = version
        .locations
        .iter()
        .map(|location| muted(location_label(location, snapshot)));
    let size = format!(
        "{} files · {} bytes",
        version.file_count, version.total_bytes
    );
    let facts = row()
        .min_w(0.0)
        .wrap()
        .gap(space::LG)
        .children(places)
        .child(muted(size));
    col()
        .min_w(0.0)
        .gap(space::XXS)
        .child(facts)
        .children(messages(version, k))
}

/// A version's validation messages, a blocking one in the danger tone.
fn messages(version: &Candidate, k: &Kit) -> Vec<El> {
    let id = &version.id;
    let messages = version.messages.iter().enumerate();
    messages
        .map(|(index, message)| {
            let key = format!("import-validation-{id}-{index}");
            match message.status {
                ValidationStatus::Blocked => danger_notice(key, message.message.as_str(), k),
                _ => warning_notice(key, message.message.as_str(), k),
            }
        })
        .collect()
}

/// "Replaces the copy in <place>." for each copy the planned version replaces.
fn replacements(s: &State, found: &Row<'_>, k: &Kit) -> Vec<El> {
    let snapshot = &s.snapshot;
    let replaces = found.item.map_or(&[][..], |item| item.replaces.as_slice());
    replaces
        .iter()
        .enumerate()
        .map(|(index, directory)| {
            let place = replaced_in(
                directory,
                &snapshot.agents,
                &snapshot.workspaces,
                &snapshot.home,
            );
            let key = format!("import-replaces-{}-{index}", found.key());
            warning_notice(key, format!("Replaces the copy in {place}."), k)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use skillbinder_proto::CandidateId;

    fn version(modified: Option<u64>, validation: ValidationStatus, files: u64) -> Candidate {
        Candidate {
            id: CandidateId("a@/h/a".to_owned()),
            key: "a".to_owned(),
            preferred: true,
            matches_source: false,
            modified,
            skill_id: None,
            held: None,
            slug: "a".to_owned(),
            description: String::new(),
            locations: Vec::new(),
            validation,
            messages: Vec::new(),
            total_bytes: 1,
            file_count: files,
        }
    }

    #[test]
    fn a_version_reads_when_it_changed_and_why_it_cannot_be_imported() {
        let unknown = version(None, ValidationStatus::Valid, 1);
        assert_eq!(version_label(&unknown), "Modified at an unknown time");
        assert!(importable(&unknown));

        let invalid = version(Some(0), ValidationStatus::Invalid, 1);
        assert!(version_label(&invalid).starts_with("Modified "));
        assert!(version_label(&invalid).ends_with(" · Invalid"));
        assert!(importable(&invalid));

        let blocked = version(None, ValidationStatus::Blocked, 1);
        assert_eq!(
            version_label(&blocked),
            "Modified at an unknown time · Blocked"
        );
        assert!(!importable(&blocked));
        assert!(!importable(&version(None, ValidationStatus::Valid, 0)));
    }
}
