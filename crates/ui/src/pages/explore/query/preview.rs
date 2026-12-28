//! What the detail dialog derives from a skill and the snapshot: where its preview stands, the
//! repository's web page, and how a front matter key reads.

use skillbinder_proto::{
    AppSnapshot, CatalogSkill, PreviewState, SkillSource, install_key, normalized_url,
};

/// Where the preview of `skill`'s open dialog stands; `None` until the projection carries it.
pub(crate) fn preview_state<'a>(
    snapshot: &'a AppSnapshot,
    skill: &CatalogSkill,
) -> Option<&'a PreviewState> {
    let preview = snapshot.explore.preview.as_ref()?;
    (install_key(&preview.source) == install_key(&skill.source)).then_some(&preview.state)
}

/// The repository's web page, `https://<host>/<owner>/<repo>`, with SSH and scp-style URLs
/// mapped to HTTPS; on github.com, the folder's page. `None` for a URL with no web page, such as
/// a local repository's.
pub(crate) fn browser_url(source: &SkillSource) -> Option<String> {
    let normalized = normalized_url(&source.url);
    let (scheme, rest) = normalized.split_once("://")?;
    let (authority, repository) = rest.split_once('/')?;
    let host = authority
        .rsplit_once('@')
        .map_or(authority, |(_, host)| host);
    let host = match scheme {
        "https" | "http" => host,
        // An SSH port is not the web server's.
        "ssh" => host.split_once(':').map_or(host, |(host, _)| host),
        _ => return None,
    };
    if host.is_empty() || repository.is_empty() {
        return None;
    }
    let page = format!("https://{host}/{repository}");
    let folder = source.path.trim_matches('/');
    Some(if host == "github.com" && !folder.is_empty() {
        format!("{page}/tree/HEAD/{folder}")
    } else {
        page
    })
}

/// A front matter key as the Details card labels it: `allowed-tools` reads "Allowed tools".
pub(crate) fn front_matter_label(key: &str) -> String {
    let words = key.replace(['-', '_'], " ");
    let mut chars = words.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::snapshot_query::fixture::Fixture;
    use skillbinder_proto::{CatalogOrigin, Preview};

    /// The skill pdf in `creator`'s repository.
    fn skill(creator: &str) -> CatalogSkill {
        CatalogSkill {
            slug: "pdf".to_owned(),
            key: "pdf".to_owned(),
            name: "pdf".to_owned(),
            description: String::new(),
            origin: CatalogOrigin::Curated {
                creator: creator.to_owned(),
            },
            source: SkillSource {
                url: format!("https://git.example.invalid/{creator}/skills.git"),
                reference: None,
                path: "skills/pdf".to_owned(),
            },
            installs_week: 1,
        }
    }

    #[test]
    fn a_preview_belongs_to_the_dialog_of_its_source() {
        let mut snapshot = Fixture::new().build();
        let pdf = skill("northwind");
        assert_eq!(preview_state(&snapshot, &pdf), None);
        let mut spelled = pdf.source.clone();
        spelled.path.push('/');
        snapshot.explore.preview = Some(Preview {
            source: spelled,
            state: PreviewState::Failed,
        });
        assert_eq!(preview_state(&snapshot, &pdf), Some(&PreviewState::Failed));
        assert_eq!(preview_state(&snapshot, &skill("quill")), None);
    }

    #[test]
    fn open_in_browser_maps_every_url_to_the_repository_web_page() {
        let page = |url: &str, path: &str| {
            browser_url(&SkillSource {
                url: url.to_owned(),
                reference: None,
                path: path.to_owned(),
            })
        };
        let pdf = Some("https://github.com/acme/skills/tree/HEAD/skills/pdf".to_owned());
        for url in [
            "https://github.com/Acme/Skills.git",
            "git@github.com:acme/skills.git",
            "ssh://git@github.com/acme/skills",
        ] {
            assert_eq!(page(url, "skills/pdf/"), pdf, "{url}");
        }
        assert_eq!(
            page("https://github.com/acme/skills.git", ""),
            Some("https://github.com/acme/skills".to_owned())
        );
        // Other hosts get the repository's page; an SSH port is dropped.
        assert_eq!(
            page("ssh://git@gitlab.com:2222/Team/Repo.git", "skills/pdf"),
            Some("https://gitlab.com/Team/Repo".to_owned())
        );
        assert_eq!(page("file:///tmp/skills", "skills/pdf"), None);
    }

    #[test]
    fn front_matter_keys_read_as_labels() {
        for (key, label) in [
            ("license", "License"),
            ("allowed-tools", "Allowed tools"),
            ("argument_hint", "Argument hint"),
            ("", ""),
        ] {
            assert_eq!(front_matter_label(key), label);
        }
    }
}
