//! Agents' plugin records in the synthetic home, written at build time because Claude Code and
//! GitHub Copilot record each install's folder as an absolute path. The plugins' own files are in
//! `fixtures/synthetic/home/.claude/plugins`; `settings.json` there turns `frontend-design` off.
//! Copilot's `fstack` is a copy of Claude Code's, recorded one release behind; Copilot's
//! `settings.json` and Codex's `config.toml`, which knows `fedemas` and nothing else, are in
//! the fixture as they are. Pi's checkout of `fstack` is a copy of Claude Code's too; its
//! `settings.json`, its npm package, and Gemini CLI's extension are in the fixture. Deep Agents,
//! Qoder, and Kode each have a copy of `fstack` from `fedemas`, the only marketplace they know.
//! Grok's `frontend-design` is a copy of Claude Code's, on in Grok; its `config.toml`, which
//! knows `claude-plugins-official` and nothing else, is in the fixture.
//! Qwen Code's `fstack` extension is a copy of Claude Code's, converted from `fedemas`, and
//! CodeBuddy's `fstack`, recorded as Claude Code records it, is too. Droid's `fstack` is a copy
//! converted as Droid converts it, from the marketplace Droid names `fstack` after its repository.
//! The agents that install from a repository's root are in [`repository_rows`].

mod repository_rows;

use super::copy_tree;
use serde_json::json;
use std::{fs, path::Path};

/// Writes `installed_plugins.json` and `known_marketplaces.json` under `home`'s Claude Code
/// plugins folder: `fstack`, `frontend-design` (Off), `release-kit` (sharing `release-notes`
/// with the library), and the local `notes` at user scope, and `expo` at project scope, which
/// is never listed.
pub(super) fn write(home: &Path) -> anyhow::Result<()> {
    let plugins = home.join(".claude/plugins");
    let install = |folder: &str, version: &str| {
        json!([{
            "scope": "user",
            "installPath": plugins.join("cache").join(folder),
            "version": version,
            "installedAt": "2026-11-20T10:00:00.000Z",
        }])
    };
    let records = json!({"version": 2, "plugins": {
        "fstack@fedemas": install("fedemas/fstack/0.9.0", "0.9.0"),
        "frontend-design@claude-plugins-official":
            install("claude-plugins-official/frontend-design/1.1.1", "1.1.1"),
        "release-kit@northwind": install("northwind/release-kit/2.0.0", "2.0.0"),
        "notes": install("local/notes/1.0.0", "1.0.0"),
        "expo@claude-plugins-official": [{
            "scope": "project",
            "projectPath": home.join("projects/app"),
            "installPath": plugins.join("cache/claude-plugins-official/expo/1.0.0"),
            "version": "1.0.0",
        }],
    }});
    let github = |repo: &str| json!({"source": {"source": "github", "repo": repo}});
    let marketplaces = json!({
        "fedemas": github("mastro993/fstack"),
        "claude-plugins-official": github("anthropics/claude-plugins-official"),
        "northwind": {"source": {"source": "git",
            "url": "https://git.example.invalid/northwind/agent-plugins.git"}},
    });
    fs::write(
        plugins.join("installed_plugins.json"),
        serde_json::to_string_pretty(&records)? + "\n",
    )?;
    fs::write(
        plugins.join("known_marketplaces.json"),
        serde_json::to_string_pretty(&marketplaces)? + "\n",
    )?;
    copilot(home)?;
    pi(home)?;
    deepagents(home)?;
    qoder(home)?;
    kode(home)?;
    grok(home)?;
    qwen(home)?;
    codebuddy(home)?;
    droid(home)?;
    repository_rows::write(home)
}

/// Copies Claude Code's `fstack` to Pi's checkout of its repository, which Pi's `settings.json`
/// lists as `git:github.com/mastro993/fstack`.
fn pi(home: &Path) -> anyhow::Result<()> {
    copy_tree(
        &home.join(".claude/plugins/cache/fedemas/fstack/0.9.0"),
        &home.join(".pi/agent/git/github.com/mastro993/fstack"),
    )
}

/// Writes GitHub Copilot's `config.json` with `fstack` from `fedemas` at 0.8.0, one release
/// behind Claude Code's, its files copied from Claude Code's install.
fn copilot(home: &Path) -> anyhow::Result<()> {
    let copilot = home.join(".copilot");
    let fstack = copilot.join("installed-plugins/fedemas/fstack");
    copy_tree(
        &home.join(".claude/plugins/cache/fedemas/fstack/0.9.0"),
        &fstack,
    )?;
    let config = json!({"installedPlugins": [{
        "name": "fstack",
        "marketplace": "fedemas",
        "version": "0.8.0",
        "installed_at": "2026-11-20T10:00:00.000Z",
        "enabled": true,
        "cache_path": fstack,
        "installed_source": {"source": "github", "repo": "mastro993/fstack"},
    }]});
    fs::write(
        copilot.join("config.json"),
        "// User settings belong in settings.json.\n// This file is managed automatically.\n"
            .to_owned()
            + &serde_json::to_string_pretty(&config)?
            + "\n",
    )?;
    Ok(())
}

/// Claude Code's `fstack` copied to `to`.
fn fstack_at(home: &Path, to: &Path) -> anyhow::Result<()> {
    copy_tree(&home.join(".claude/plugins/cache/fedemas/fstack/0.9.0"), to)
}

fn write_json(path: &Path, value: &serde_json::Value) -> anyhow::Result<()> {
    fs::create_dir_all(path.parent().unwrap_or(path))?;
    fs::write(path, serde_json::to_string_pretty(value)? + "\n")?;
    Ok(())
}

/// Writes Deep Agents' records: `fstack` at 0.9.0, turned on, and `fedemas` added.
fn deepagents(home: &Path) -> anyhow::Result<()> {
    let root = home.join(".deepagents");
    let fstack = root.join("plugins/cache/fedemas/fstack/0.9.0");
    fstack_at(home, &fstack)?;
    let state = root.join(".state");
    write_json(
        &state.join("installed_plugins.json"),
        &json!({"version": 2, "plugins": {
            "fstack@fedemas": [{"installPath": fstack, "version": "0.9.0"}],
        }}),
    )?;
    write_json(
        &state.join("plugin_state.json"),
        &json!({"version": 1, "enabledPlugins": {"fstack@fedemas": true}}),
    )?;
    write_json(
        &state.join("plugin_marketplaces.json"),
        &json!({"version": 1, "marketplaces": {
            "fedemas": {"source_type": "github", "source": "mastro993/fstack",
                "install_location": root.join("plugins/marketplaces/fedemas")},
            "langchain-plugins": null,
        }}),
    )
}

/// Writes Qoder's records: `fstack` at 0.8.0, one release behind Claude Code's.
fn qoder(home: &Path) -> anyhow::Result<()> {
    let plugins = home.join(".qoder/plugins");
    let fstack = plugins.join("cache/fedemas/fstack/0.8.0");
    fstack_at(home, &fstack)?;
    write_json(
        &plugins.join("installed_plugins_v2.json"),
        &json!({"version": 2, "plugins": {"fstack@fedemas": [{"scope": "user",
            "installPath": fstack, "version": "0.8.0",
            "installedAt": "2026-11-20T10:00:00.000Z"}]}}),
    )?;
    write_json(
        &plugins.join("known_marketplaces.json"),
        &json!({"fedemas": {"source": {"source": "github", "repo": "mastro993/fstack"},
            "installLocation": plugins.join("marketplaces/fedemas"),
            "lastUpdated": "2026-11-20T10:00:00.000Z"}}),
    )
}

/// Writes Kode's records: `fstack`, turned off, with no version.
fn kode(home: &Path) -> anyhow::Result<()> {
    let root = home.join(".kode");
    let fstack = root.join("plugins/installed/fstack/fedemas");
    fstack_at(home, &fstack)?;
    write_json(
        &root.join("installed-skill-plugins.json"),
        &json!({"fstack@fedemas": {"plugin": "fstack", "marketplace": "fedemas",
            "scope": "user", "kind": "plugin-pack", "pluginRoot": fstack, "isEnabled": false,
            "installedAt": "2026-11-20T10:00:00.000Z", "skills": [], "commands": [],
            "sourceMarketplacePath": "github:mastro993/fstack"}}),
    )?;
    write_json(
        &root.join("plugins/known_marketplaces.json"),
        &json!({"fedemas": {"source": {"source": "github", "repo": "mastro993/fstack"},
            "installLocation": root.join("plugins/marketplaces/fedemas"),
            "lastUpdated": "2026-11-20T10:00:00.000Z"}}),
    )
}

/// Writes Grok's `registry.json` with `frontend-design` from `claude-plugins-official`, its
/// files copied from Claude Code's install as Grok copies them out of the marketplace's clone.
fn grok(home: &Path) -> anyhow::Result<()> {
    let installed = home.join(".grok/installed-plugins");
    let frontend = installed.join("frontend-design-a187e751");
    copy_tree(
        &home.join(".claude/plugins/cache/claude-plugins-official/frontend-design/1.1.1"),
        &frontend,
    )?;
    let registry = json!({"version": 1, "repos": {"frontend-design-a187e751": {
        "kind": {"type": "Local", "source_path":
            home.join(".grok/marketplace-cache/783232b622f8182e/plugins/frontend-design")},
        "installed_at": "2026-11-20T10:00:00.000000+00:00",
        "updated_at": "2026-11-20T10:00:00.000000+00:00",
        "path": frontend,
        "plugins": {"frontend-design": {"version": "1.1.1"}},
        "marketplace": {
            "source_url_or_path": "https://github.com/anthropics/claude-plugins-official.git",
            "source_display_name": "claude-plugins-official",
            "plugin_subdir": "plugins/frontend-design",
        },
    }}});
    fs::write(
        installed.join("registry.json"),
        serde_json::to_string_pretty(&registry)? + "\n",
    )?;
    Ok(())
}

/// Writes Qwen Code's `fstack` extension as converting `fstack` from `fedemas` leaves it, its
/// files copied from Claude Code's install.
fn qwen(home: &Path) -> anyhow::Result<()> {
    let fstack = home.join(".qwen/extensions/fstack");
    copy_tree(
        &home.join(".claude/plugins/cache/fedemas/fstack/0.9.0"),
        &fstack,
    )?;
    let manifest = json!({"name": "fstack", "version": "0.9.0",
        "description": "Design, prototype, plan, and ship features with coding agents."});
    let install = json!({
        "source": "https://github.com/mastro993/fstack",
        "type": "git",
        "pluginName": "fstack",
        "originSource": "Claude",
        "marketplaceConfig": {"name": "fedemas", "plugins": [{"name": "fstack", "source": "./"}]},
    });
    fs::write(
        fstack.join("qwen-extension.json"),
        serde_json::to_string_pretty(&manifest)? + "\n",
    )?;
    fs::write(
        fstack.join(".qwen-extension-install.json"),
        serde_json::to_string_pretty(&install)? + "\n",
    )?;
    Ok(())
}

/// Writes CodeBuddy's records with `fstack` from `fedemas` at 0.9.0, its files copied from
/// Claude Code's install; it knows `fedemas` and nothing else.
fn codebuddy(home: &Path) -> anyhow::Result<()> {
    let plugins = home.join(".codebuddy/plugins");
    let fstack = plugins.join("cache/fedemas/fstack/0.9.0");
    copy_tree(
        &home.join(".claude/plugins/cache/fedemas/fstack/0.9.0"),
        &fstack,
    )?;
    let records = json!({"version": 2, "plugins": {"fstack@fedemas": [{
        "scope": "user",
        "installPath": fstack,
        "version": "0.9.0",
        "installedAt": "2026-11-20T10:00:00.000Z",
        "lastUpdated": "2026-11-20T10:00:00.000Z",
    }]}});
    let marketplaces = json!({"fedemas": {
        "manifestName": "fedemas",
        "type": "github",
        "source": {"source": "github", "repo": "mastro993/fstack"},
        "installLocation": plugins.join("marketplaces/fedemas"),
        "autoUpdate": true,
    }});
    fs::write(
        plugins.join("installed_plugins.json"),
        serde_json::to_string_pretty(&records)? + "\n",
    )?;
    fs::write(
        plugins.join("known_marketplaces.json"),
        serde_json::to_string_pretty(&marketplaces)? + "\n",
    )?;
    fs::write(
        home.join(".codebuddy/settings.json"),
        "{\n  \"enabledPlugins\": {\n    \"fstack@fedemas\": true\n  }\n}\n",
    )?;
    Ok(())
}

/// Writes Droid's records with `fstack` at 0.9.0 from `mastro993/fstack`, which Droid names
/// `fstack` though its listing says `fedemas`; its files are copied from Claude Code's install,
/// converted to `.factory-plugin/plugin.json` as Droid converts them.
fn droid(home: &Path) -> anyhow::Result<()> {
    let plugins = home.join(".factory/plugins");
    let fstack = plugins.join("cache/fstack-a3fd608dda39/fstack-a3fd608dda39/d9e78ca5fbf5");
    copy_tree(
        &home.join(".claude/plugins/cache/fedemas/fstack/0.9.0"),
        &fstack,
    )?;
    fs::create_dir_all(fstack.join(".factory-plugin"))?;
    fs::rename(
        fstack.join(".claude-plugin/plugin.json"),
        fstack.join(".factory-plugin/plugin.json"),
    )?;
    fs::remove_dir(fstack.join(".claude-plugin"))?;
    let clone = plugins.join("marketplaces/fstack");
    let install = json!({"schemaVersion": 1, "pluginId": "fstack@fstack", "entry": {
        "scope": "user",
        "installPath": fstack,
        "version": "d9e78ca5fbf5",
        "source": "fstack",
        "installedAt": "2026-11-20T10:00:00.000Z",
        "lastUpdated": "2026-11-20T10:00:00.000Z",
    }});
    let marketplace = json!({"name": "fstack", "entry": {
        "autoUpdate": true,
        "source": {"source": "github", "repo": "mastro993/fstack"},
        "installLocation": clone,
    }});
    let listing = json!({"name": "fedemas", "plugins": [{"name": "fstack", "source": "./"}]});
    for (path, value) in [
        (
            plugins.join("installed_plugins/fstack-fstack-user-08c4a5014982.json"),
            install,
        ),
        (
            plugins.join("known_marketplaces/fstack-a3fd608dda39.json"),
            marketplace,
        ),
        (clone.join(".claude-plugin/marketplace.json"), listing),
    ] {
        fs::create_dir_all(path.parent().unwrap_or(&plugins))?;
        fs::write(path, serde_json::to_string_pretty(&value)? + "\n")?;
    }
    fs::write(
        home.join(".factory/settings.json"),
        "{\n  \"enabledPlugins\": {\n    \"fstack@fstack\": true\n  }\n}\n",
    )?;
    Ok(())
}
