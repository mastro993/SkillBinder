//! Agents' plugins (ADR 0034, 0041): only your agents' plugins are read (A6), and reading them
//! leaves the agent's files as they were.
#![expect(
    clippy::unwrap_used,
    reason = "Test assertions report fixture and operation failures."
)]
#[allow(dead_code, reason = "Not every test crate uses every helper.")]
#[path = "support/fixture.rs"]
mod support;

use skillbinder_engine::Engine;
use skillbinder_proto::{PluginAgent, PluginsSnapshot};
use std::{collections::BTreeMap, fs, path::Path};
use support::{Fixture, write_skill};

/// Claude Code's records for `fstack@fedemas`, installed at user scope with one skill.
fn install_fstack(claude: &Path) {
    let root = claude.join("plugins/cache/fedemas/fstack/0.9.0");
    write_skill(&root.join("skills"), "feature-design", "Shape an idea.");
    let records = serde_json::json!({"version": 2, "plugins": {"fstack@fedemas": [
        {"scope": "user", "installPath": root, "version": "0.9.0"}
    ]}});
    fs::write(
        claude.join("plugins/installed_plugins.json"),
        records.to_string(),
    )
    .unwrap();
    fs::write(
        claude.join("settings.json"),
        r#"{"enabledPlugins": {"fstack@fedemas": true}}"#,
    )
    .unwrap();
}

async fn plugins(engine: &Engine) -> PluginsSnapshot {
    engine.read_plugins().await.unwrap();
    engine.current_plugins().unwrap()
}

/// Every file under `root` with its bytes.
fn tree(root: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut files = BTreeMap::new();
    let mut queue = vec![root.to_owned()];
    while let Some(folder) = queue.pop() {
        for entry in fs::read_dir(&folder).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                queue.push(path);
            } else {
                files.insert(path.display().to_string(), fs::read(&path).unwrap());
            }
        }
    }
    files
}

#[tokio::test]
async fn dropping_an_agent_drops_its_plugins_and_leaves_its_files() {
    let fixture = Fixture::new();
    let claude = fixture.home.join(".claude");
    write_skill(&claude.join("skills"), "review", "Review code.");
    install_fstack(&claude);
    let engine = fixture.open();
    assert!(engine.current_plugins().unwrap().reading);
    let skills = dunce::canonicalize(claude.join("skills"))
        .unwrap()
        .display()
        .to_string();
    engine
        .choose_agents([skills.clone()].into(), [skills.clone()].into())
        .await
        .unwrap();
    engine.finish_onboarding(None).await.unwrap();
    let before = tree(&claude.join("plugins"));
    let settings = fs::read(claude.join("settings.json")).unwrap();

    let listed = plugins(&engine).await;
    assert!(!listed.reading && listed.errors.is_empty());
    let [fstack] = listed.plugins.as_slice() else {
        panic!("{:?}", listed.plugins)
    };
    assert_eq!(fstack.name, "fstack");
    assert_eq!(fstack.installs[0].agent, PluginAgent::ClaudeCode);
    assert_eq!(engine.snapshot().await.unwrap().plugins, listed);

    engine
        .set_agents_chosen([skills].into(), false)
        .await
        .unwrap();
    let dropped = plugins(&engine).await;
    assert!(dropped.plugins.is_empty() && dropped.errors.is_empty());
    assert_eq!(tree(&claude.join("plugins")), before);
    assert_eq!(fs::read(claude.join("settings.json")).unwrap(), settings);
}
