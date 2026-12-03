#![expect(clippy::unwrap_used, reason = "Fixture failures must abort the test.")]

mod codebuddy;
mod codex;
mod commands;
mod copilot;
mod cortex;
mod deepagents;
mod droid;
mod gemini;
mod goose;
mod grok;
mod hermes;
mod install;
mod kiro;
mod kode;
mod pi;
mod qoder;
mod qwen;
mod reasonix;

use super::*;
use crate::logging::{LogConfig, Logger};
use serde_json::json;
use std::path::Path;
use tempfile::TempDir;

/// A home with Claude Code's records as a real install writes them, and the logs beside it.
struct World {
    root: TempDir,
    environment: BTreeMap<String, String>,
}

/// Every plugin agent.
const ALL: [&str; 15] = [
    "claude-code",
    "github-copilot",
    "codex",
    "deepagents",
    "qoder",
    "kode",
    "grok",
    "qwen-code",
    "codebuddy",
    "droid",
    "cortex",
    "hermes-agent",
    "goose",
    "reasonix",
    "kiro-cli",
];

const FSTACK_SKILLS: [&str; 10] = [
    "code-review",
    "create-issues",
    "design-system",
    "feature-design",
    "implement",
    "pr-open",
    "tdd",
    "technical-writing",
    "ux-brainstorm",
    "writing",
];

fn write(path: &Path, contents: impl AsRef<[u8]>) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, contents).unwrap();
}

fn skill(folder: &Path, slug: &str) {
    write(
        &folder.join(slug).join("SKILL.md"),
        format!(
            "---\nname: {slug}\ndescription: The {slug} skill.\nlicense: MIT\n---\n\n# {slug}\n"
        ),
    );
}

impl World {
    fn new() -> Self {
        let world = Self {
            root: tempfile::tempdir().unwrap(),
            environment: BTreeMap::new(),
        };
        world.claude(
            &world.home().join(".claude"),
            &world.home().join(".claude/plugins"),
        );
        world
    }

    fn home(&self) -> PathBuf {
        self.root.path().join("home")
    }

    /// Writes Claude Code's settings under `config` and its plugins under `plugins`.
    fn claude(&self, config: &Path, plugins: &Path) {
        let cache = plugins.join("cache");
        let fstack = cache.join("fedemas/fstack/0.9.0");
        write(
            &fstack.join(".claude-plugin/plugin.json"),
            json!({"name": "fstack", "version": "0.9.0",
                "description": "Design, prototype, plan, and ship features with coding agents."})
            .to_string(),
        );
        write(
            &fstack.join("README.md"),
            "# fstack\n\nSee [the guide](docs/guide.md).\n",
        );
        for slug in FSTACK_SKILLS {
            skill(&fstack.join("skills"), slug);
        }
        let frontend = cache.join("claude-plugins-official/frontend-design/1.1.1");
        write(
            &frontend.join(".claude-plugin/plugin.json"),
            json!({"name": "frontend-design"}).to_string(),
        );
        skill(&frontend.join("skills"), "frontend-design");
        let matt = cache.join("claude-plugins-official/mattpocock-skills/49dd158d1076");
        skill(&matt.join("skills"), "grill-me");
        let review = cache.join("claude-plugins-official/review-kit/2.0.0");
        write(
            &review.join("plugin.json"),
            json!({"skills": ["./extra/reviewing", "./more"]}).to_string(),
        );
        skill(&review.join("extra"), "reviewing");
        skill(&review.join("more"), "linting");
        let notes = cache.join("notes/1.0.0");
        skill(&notes.join("skills"), "notes");
        let expo = cache.join("claude-plugins-official/expo/1.0.0");
        skill(&expo.join("skills"), "expo-deploy");
        let record = |path: &Path, version: &str| {
            json!({"scope": "user", "installPath": path, "version": version,
                "installedAt": "2026-11-20T10:00:00.000Z"})
        };
        write(
            &plugins.join("installed_plugins.json"),
            json!({"version": 2, "plugins": {
                "fstack@fedemas": [record(&fstack, "0.9.0")],
                "frontend-design@claude-plugins-official": [record(&frontend, "1.1.1")],
                "mattpocock-skills@claude-plugins-official": [record(&matt, "49dd158d1076")],
                "review-kit@claude-plugins-official": [record(&review, "2.0.0")],
                "notes": [record(&notes, "1.0.0")],
                "expo@claude-plugins-official": [{"scope": "project",
                    "projectPath": "/work/app", "installPath": expo, "version": "1.0.0"}],
            }})
            .to_string(),
        );
        write(
            &plugins.join("known_marketplaces.json"),
            json!({
                "fedemas": {"source": {"source": "github", "repo": "mastro993/fstack"}},
                "claude-plugins-official": {
                    "source": {"source": "github", "repo": "anthropics/claude-plugins-official"},
                    "installLocation": plugins.join("marketplaces/official"),
                },
            })
            .to_string(),
        );
        write(
            &plugins.join("marketplaces/fedemas/.claude-plugin/marketplace.json"),
            json!({"name": "fedemas", "plugins": [{"name": "fstack", "source": "./"}]}).to_string(),
        );
        write(
            &plugins.join("marketplaces/official/.claude-plugin/marketplace.json"),
            json!({"name": "claude-plugins-official", "plugins": [
                {"name": "frontend-design", "source": "./plugins/frontend-design",
                    "description": "Distinctive, intentional visual design for new UI."},
                {"name": "mattpocock-skills", "source": {"source": "url",
                    "url": "https://github.com/mattpocock/skills.git", "sha": "49dd158d"}},
                {"name": "review-kit", "source": {"source": "git-subdir",
                    "url": "https://github.com/acme/agent-plugins.git",
                    "path": "plugins/review-kit", "ref": "main"}},
            ]})
            .to_string(),
        );
        write(
            &config.join("settings.json"),
            json!({"theme": "dark", "enabledPlugins": {
                "fstack@fedemas": true,
                "frontend-design@claude-plugins-official": false,
            }})
            .to_string(),
        );
    }

    fn places(&self) -> Places {
        Places {
            home: self.home(),
            environment: self.environment.clone(),
        }
    }

    fn log(&self) -> Logger {
        Logger::start(
            self.root.path().join("logs"),
            &self.home(),
            LogConfig::default(),
        )
        .unwrap()
    }

    fn read(&self, chosen: &[&str]) -> Found {
        let chosen = chosen.iter().map(|id| (*id).to_owned()).collect();
        read(&self.places(), &chosen, &self.log())
    }

    /// Reads the `chosen` agents' plugins into `plugins`.
    fn refresh(&self, plugins: &Plugins, chosen: &[&str]) {
        let chosen = chosen.iter().map(|id| (*id).to_owned()).collect();
        plugins
            .refresh(&self.places(), &chosen, &self.log())
            .unwrap();
    }

    fn installed_plugins(&self) -> PathBuf {
        self.home().join(".claude/plugins/installed_plugins.json")
    }
}

fn plugin<'a>(found: &'a Found, name: &str) -> &'a Plugin {
    found
        .plugins
        .iter()
        .find(|plugin| plugin.name == name)
        .unwrap_or_else(|| panic!("{name} is not listed: {:?}", found.plugins))
}

#[test]
fn user_scope_plugins_are_listed_and_project_ones_are_not() {
    let found = World::new().read(&["claude-code"]);
    assert!(found.errors.is_empty(), "{:?}", found.errors);
    let names: Vec<&str> = found.plugins.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "frontend-design",
            "fstack",
            "mattpocock-skills",
            "notes",
            "review-kit"
        ]
    );
    let fstack = plugin(&found, "fstack");
    assert_eq!(fstack.source.label(), "fedemas");
    assert_eq!(
        fstack.description,
        "Design, prototype, plan, and ship features with coding agents."
    );
    let slugs: Vec<&str> = fstack.skills.iter().map(|s| s.slug.as_str()).collect();
    assert_eq!(slugs, FSTACK_SKILLS);
    assert_eq!(fstack.skills[3].description, "The feature-design skill.");
    assert_eq!(
        fstack.installs,
        [PluginInstall {
            agent: PluginAgent::ClaudeCode,
            version: Some("0.9.0".to_owned()),
            off: false,
        }]
    );
}

#[test]
fn each_marketplace_entry_shape_gives_the_plugin_its_own_location() {
    let found = World::new().read(&["claude-code"]);
    let location = |name: &str| match &plugin(&found, name).source {
        PluginSource::Marketplace {
            plugin: Some(location),
            ..
        } => (location.repository.clone(), location.path.clone()),
        other => panic!("{name} has no location: {other:?}"),
    };
    // A folder of the marketplace's own repository, its root, another repository's root, and a
    // folder of another repository.
    let official = "anthropics/claude-plugins-official".to_owned();
    assert_eq!(
        location("frontend-design"),
        (official, Some("plugins/frontend-design".into()))
    );
    assert_eq!(location("fstack"), ("mastro993/fstack".into(), None));
    assert_eq!(
        location("mattpocock-skills"),
        ("https://github.com/mattpocock/skills.git".into(), None)
    );
    assert_eq!(
        location("review-kit"),
        (
            "https://github.com/acme/agent-plugins.git".into(),
            Some("plugins/review-kit".into())
        )
    );
    assert_eq!(plugin(&found, "notes").source, PluginSource::Local);
}

#[test]
fn a_manifest_names_skill_folders_and_the_marketplace_fills_a_missing_description() {
    let found = World::new().read(&["claude-code"]);
    let review = plugin(&found, "review-kit");
    let slugs: Vec<&str> = review.skills.iter().map(|s| s.slug.as_str()).collect();
    assert_eq!(slugs, ["linting", "reviewing"]);
    assert_eq!(
        plugin(&found, "frontend-design").description,
        "Distinctive, intentional visual design for new UI."
    );
}

#[test]
fn a_skill_carries_its_slug_folded_as_the_library_compares_slugs() {
    let world = World::new();
    let matt = world
        .home()
        .join(".claude/plugins/cache/claude-plugins-official/mattpocock-skills/49dd158d1076");
    skill(&matt.join("skills"), "Straße-Ｎotes");
    let found = world.read(&["claude-code"]);
    let keys: Vec<(&str, &str)> = plugin(&found, "mattpocock-skills")
        .skills
        .iter()
        .map(|skill| (skill.slug.as_str(), skill.key.as_str()))
        .collect();
    assert_eq!(
        keys,
        [("Straße-Ｎotes", "strasse-notes"), ("grill-me", "grill-me")]
    );
}

#[test]
fn a_plugin_turned_off_is_still_installed_and_off() {
    let found = World::new().read(&["claude-code"]);
    let install = &plugin(&found, "frontend-design").installs[0];
    assert_eq!(install.version.as_deref(), Some("1.1.1"));
    assert!(install.off);
    assert!(!plugin(&found, "fstack").installs[0].off);
}

#[test]
fn a_malformed_record_is_the_agents_error_not_no_plugins() {
    let world = World::new();
    write(
        &world.installed_plugins(),
        "{\"version\": 2, \"plugins\": [",
    );
    let log = world.log();
    let found = read(
        &world.places(),
        &BTreeSet::from(["claude-code".to_owned()]),
        &log,
    );
    assert!(found.plugins.is_empty());
    let [(agent, error)] = found.errors.as_slice() else {
        panic!("{:?}", found.errors)
    };
    assert_eq!(*agent, PluginAgent::ClaudeCode);
    log.flush();
    let lines = fs::read_to_string(world.root.path().join("logs/skillbinder.log")).unwrap();
    let line = lines
        .lines()
        .find(|line| line.contains("plugins unreadable"))
        .unwrap_or_else(|| panic!("{lines}"));
    assert!(line.contains("agent=claude-code"), "{line}");
    assert!(line.contains(&error.diagnostic_id), "{line}");
    assert!(line.contains("installed_plugins.json"), "{line}");
}

#[test]
fn a_broken_marketplace_listing_only_loses_its_plugins_locations() {
    let world = World::new();
    let listing = world
        .home()
        .join(".claude/plugins/marketplaces/official/.claude-plugin/marketplace.json");
    write(&listing, "{\"plugins\": [");
    let log = world.log();
    let found = read(
        &world.places(),
        &BTreeSet::from(["claude-code".to_owned()]),
        &log,
    );
    assert!(found.errors.is_empty(), "{:?}", found.errors);
    assert_eq!(found.plugins.len(), 5);
    let PluginSource::Marketplace {
        repository, plugin, ..
    } = &plugin(&found, "frontend-design").source
    else {
        panic!("not from a marketplace")
    };
    assert_eq!(
        repository.as_deref(),
        Some("anthropics/claude-plugins-official")
    );
    assert_eq!(*plugin, None);
    // Another marketplace's plugin keeps its location.
    assert!(matches!(
        &plugin_location(&found, "fstack"),
        Some(location) if location.repository == "mastro993/fstack"
    ));
    log.flush();
    let lines = fs::read_to_string(world.root.path().join("logs/skillbinder.log")).unwrap();
    let line = lines
        .lines()
        .find(|line| line.contains("marketplace unreadable"))
        .unwrap_or_else(|| panic!("{lines}"));
    assert!(
        line.contains("WARN") && line.contains("marketplace.json"),
        "{line}"
    );
}

fn plugin_location(found: &Found, name: &str) -> Option<PluginLocation> {
    match &plugin(found, name).source {
        PluginSource::Marketplace { plugin, .. } => plugin.clone(),
        _ => None,
    }
}

#[test]
fn an_unknown_record_version_is_an_error() {
    let world = World::new();
    write(
        &world.installed_plugins(),
        json!({"version": 3, "plugins": {}}).to_string(),
    );
    assert_eq!(world.read(&["claude-code"]).errors.len(), 1);
}

#[test]
fn an_agent_not_chosen_lists_nothing_and_no_records_mean_no_plugins() {
    let world = World::new();
    let found = world.read(&["cursor"]);
    assert!(found.plugins.is_empty() && found.errors.is_empty());
    fs::remove_dir_all(world.home().join(".claude")).unwrap();
    let found = world.read(&["claude-code"]);
    assert!(found.plugins.is_empty() && found.errors.is_empty());
}

#[test]
fn claude_config_dir_and_plugin_cache_dir_move_the_records() {
    let mut world = World::new();
    fs::remove_dir_all(world.home().join(".claude")).unwrap();
    let config = world.root.path().join("config");
    world.claude(&config, &world.home().join("cache-plugins"));
    world
        .environment
        .insert("CLAUDE_CONFIG_DIR".into(), config.display().to_string());
    world.environment.insert(
        "CLAUDE_CODE_PLUGIN_CACHE_DIR".into(),
        "~/cache-plugins".into(),
    );
    let found = world.read(&["claude-code"]);
    assert_eq!(found.plugins.len(), 5, "{:?}", found.errors);
    assert!(plugin(&found, "frontend-design").installs[0].off);
}

#[test]
fn previews_read_the_readme_and_skill_md_of_the_listed_plugin() {
    let world = World::new();
    let plugins = Plugins::default();
    assert!(plugins.current().unwrap().reading);
    let chosen = BTreeSet::from(["claude-code".to_owned()]);
    plugins
        .refresh(&world.places(), &chosen, &world.log())
        .unwrap();
    let current = plugins.current().unwrap();
    assert!(!current.reading);
    let fstack = &plugin_named(&current, "fstack").id;
    let PluginFile::Text(readme) = plugins.readme(fstack).unwrap() else {
        panic!("no README")
    };
    assert!(readme.starts_with("# fstack"));
    let PluginFile::Text(skill_md) = plugins.skill_md(fstack, "feature-design").unwrap() else {
        panic!("no SKILL.md")
    };
    assert!(skill_md.contains("name: feature-design"));
    let notes = &plugin_named(&current, "notes").id;
    assert_eq!(plugins.readme(notes).unwrap(), PluginFile::Missing);
    assert!(plugins.skill_md(fstack, "gone").is_err());
    assert!(plugins.readme(&PluginId("gone".into())).is_err());
}

fn plugin_named<'a>(snapshot: &'a PluginsSnapshot, name: &str) -> &'a Plugin {
    snapshot.plugins.iter().find(|p| p.name == name).unwrap()
}

/// Every file under `root` with its bytes.
fn tree(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut files = BTreeMap::new();
    let mut queue = vec![root.to_owned()];
    while let Some(folder) = queue.pop() {
        for entry in fs::read_dir(&folder).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                queue.push(path);
            } else {
                files.insert(path.clone(), fs::read(&path).unwrap());
            }
        }
    }
    files
}

#[test]
fn reading_and_previews_leave_the_agents_folders_byte_identical() {
    let world = World::new();
    world.copilot(true);
    world.codex();
    world.deepagents();
    world.qoder(&world.home().join(".qoder"));
    world.kode(&world.home().join(".kode"));
    world.cortex(&world.home().join(".snowflake/cortex"), true);
    world.hermes(&world.home().join(".hermes"));
    world.goose(&world.home());
    world.reasonix();
    world.kiro();
    let before = tree(&world.home());
    let plugins = Plugins::default();
    world.refresh(&plugins, &ALL);
    for plugin in plugins.current().unwrap().plugins {
        let _ = plugins.readme(&plugin.id).unwrap();
        for skill in &plugin.skills {
            let _ = plugins.skill_md(&plugin.id, &skill.slug).unwrap();
        }
    }
    assert_eq!(tree(&world.home()), before);
}
