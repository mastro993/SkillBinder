//! Agents' plugin records in the synthetic home, written at build time because Claude Code and
//! GitHub Copilot record each install's folder as an absolute path. The plugins' own files are in
//! `fixtures/synthetic/home/.claude/plugins`; `settings.json` there turns `frontend-design` off.
//! Copilot's `fstack` is a copy of Claude Code's, recorded one release behind; Copilot's
//! `settings.json` and Codex's `config.toml`, which knows `fedemas` and nothing else, are in
//! the fixture as they are. Pi's checkout of `fstack` is a copy of Claude Code's too; its
//! `settings.json`, its npm package, and Gemini CLI's extension are in the fixture.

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
    pi(home)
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
