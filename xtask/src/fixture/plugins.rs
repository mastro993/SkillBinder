//! Claude Code's plugin records in the synthetic home, written at build time because Claude Code
//! records each install's folder as an absolute path. The plugins' own files are in
//! `fixtures/synthetic/home/.claude/plugins`; `settings.json` there turns `frontend-design` off.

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
    Ok(())
}
