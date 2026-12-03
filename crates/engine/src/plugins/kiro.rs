//! Kiro CLI's row, confirmed against Kiro CLI 3.8.1's `--help` and a real install and uninstall,
//! signed out. Kiro calls a plugin a power. `~/.kiro/powers/installed.json` lists each installed
//! power by name (`installedPowers`), in `powers/installed/<name>/`: an Agent Plugins package or a
//! `POWER.md` whose front matter describes it. Kiro records no source, so a power is local to it
//! (A2). `kiro-cli powers install` takes only a name from Kiro's own catalog or a folder, so
//! SkillBinder installs nothing into Kiro CLI; `powers uninstall <name>` takes the power's name.
//! Kiro has no update and never turns a power off.

use super::{Installed, Records, json, manifest};
use crate::{logging::Logger, payload, places::Places};
use serde::Deserialize;
use skillbinder_proto::*;
use std::path::Path;

#[derive(Deserialize, Default)]
struct Powers {
    #[serde(default, rename = "installedPowers")]
    installed: Vec<Power>,
}

#[derive(Deserialize)]
struct Power {
    name: String,
}

/// `kiro-cli powers uninstall <name>`; nothing else runs from SkillBinder.
pub(super) fn arguments(action: PluginAction, key: &str) -> Option<Vec<String>> {
    match action {
        PluginAction::Uninstall => Some(["powers", "uninstall", key].map(str::to_owned).into()),
        PluginAction::Install | PluginAction::Update => None,
    }
}

pub(super) fn read(places: &Places, _: &Logger) -> AppResult<Records> {
    let powers = places.home.join(".kiro/powers");
    let listed: Powers = json::read(&powers.join("installed.json"))?.unwrap_or_default();
    let mut installed = Vec::new();
    for power in listed.installed {
        let root = powers.join("installed").join(&power.name);
        let about = manifest::about(&root, &["plugin.json"]);
        let description = about.description.or_else(|| described(&root));
        installed.push(Installed {
            key: power.name.clone(),
            name: power.name,
            source: PluginSource::Local,
            install: PluginInstall {
                agent: PluginAgent::KiroCli,
                version: about.version,
                off: false,
            },
            root,
            listed_description: description,
        });
    }
    Ok(Records {
        installed,
        marketplaces: Default::default(),
    })
}

/// The description in a power's `POWER.md` front matter; one that can't be read says nothing,
/// since the power is still installed.
fn described(root: &Path) -> Option<String> {
    let bytes = json::bytes(&root.join("POWER.md")).ok()??;
    payload::name_and_description(&bytes)?.1
}
