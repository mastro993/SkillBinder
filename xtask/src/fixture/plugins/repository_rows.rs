//! The records of the agents that install a plugin from its repository's root, written at build
//! time because each holds a copy of another agent's plugin: Cortex Code's `fstack` and Reasonix's
//! `frontend-design` are Claude Code's, and Goose's `northwind-review` is Gemini CLI's. Hermes
//! Agent's `lint-kit` and Kiro CLI's `figma` power are in the fixture as they are.

use super::{super::copy_tree, write_json};
use serde_json::json;
use std::path::Path;

pub(super) fn write(home: &Path) -> anyhow::Result<()> {
    cortex(home)?;
    goose(home)?;
    reasonix(home)
}

/// Writes Cortex Code's `registry.json` with `fstack` installed from `mastro993/fstack`, its files
/// copied from Claude Code's install, so it is one plugin with Claude Code's.
fn cortex(home: &Path) -> anyhow::Result<()> {
    let plugins = home.join(".snowflake/cortex/plugins");
    copy_tree(
        &home.join(".claude/plugins/cache/fedemas/fstack/0.9.0"),
        &plugins.join("fstack"),
    )?;
    write_json(
        &plugins.join("registry.json"),
        &json!({"fstack": {
            "source": "github:mastro993/fstack#main",
            "installedAt": "2026-11-20T10:00:00.000Z",
            "updatedAt": "2026-11-20T10:00:00.000Z",
            "active": true,
            "lastUpdateError": null,
        }}),
    )
}

/// Copies Gemini CLI's `northwind-review` to Goose's plugins, installed from the same repository.
fn goose(home: &Path) -> anyhow::Result<()> {
    let review = home.join(".agents/plugins/northwind-review");
    copy_tree(&home.join(".gemini/extensions/northwind-review"), &review)?;
    std::fs::remove_file(review.join(".gemini-extension-install.json"))?;
    write_json(
        &review.join(".goose-plugin-install.json"),
        &json!({
            "source": "https://git.example.invalid/northwind/review-extension",
            "source_type": "git",
            "format": "gemini",
            "auto_update": false,
            "last_update_check": null,
        }),
    )
}

/// Writes Reasonix's `plugin-packages.json` with `frontend-design` from its folder of
/// `claude-plugins-official`'s repository, its files copied from Claude Code's install.
fn reasonix(home: &Path) -> anyhow::Result<()> {
    let reasonix = home.join(".reasonix");
    copy_tree(
        &home.join(".claude/plugins/cache/claude-plugins-official/frontend-design/1.1.1"),
        &reasonix.join("plugins/frontend-design"),
    )?;
    write_json(
        &reasonix.join("plugin-packages.json"),
        &json!({"version": 1, "plugins": [{
            "name": "frontend-design",
            "source": "https://github.com/anthropics/claude-plugins-official/tree/main/plugins/frontend-design",
            "root": "plugins/frontend-design",
            "version": "1.1.1",
            "description": "Frontend design skill for UI/UX implementation",
            "manifestKind": "claude",
            "enabled": true,
            "commit": "e599fbcef8b361848e833ec5e3f5de10f450dac7",
            "generation": 1,
        }]}),
    )
}
