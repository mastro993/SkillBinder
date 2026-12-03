//! Agents' plugins (ADR 0034, 0041). One table row per plugin agent reads that agent's records
//! into the same [`Installed`], so nothing outside the row knows the agent's format; plugins are
//! then matched across agents (A5) and their manifests read. SkillBinder only reads here, and
//! changes a plugin only by running the agent's own installer: the agent that installed a plugin
//! owns its files and settings.

mod claude;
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
mod install_from;
mod json;
mod kiro;
mod kode;
mod listing;
mod manifest;
mod merge;
mod pi;
mod qoder;
mod qwen;
mod reasonix;
#[cfg(test)]
mod tests;
mod yaml;

use install_from::{Called, Formats, Hosts, Takes};

use crate::{
    logging::{Area, Level, Logger},
    places::Places,
    storage,
};
use skillbinder_proto::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Read,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, MutexGuard},
};

/// The largest README or SKILL.md a page shows, as a library skill's preview.
const PREVIEW_LIMIT: u64 = 128 * 1024;

/// One plugin an agent's records list, before plugins are matched across agents.
#[derive(Debug)]
struct Installed {
    name: String,
    /// The agent's own name for it, which its installer takes, such as `fstack@fedemas`.
    key: String,
    source: PluginSource,
    install: PluginInstall,
    /// The folder the agent installed it in.
    root: PathBuf,
    /// The marketplace entry's description, for a manifest that has none.
    listed_description: Option<String>,
}

/// What one agent's records hold: its user-scope installs, and the marketplaces it knows, each
/// with its repository when recorded.
#[derive(Debug, Default)]
struct Records {
    installed: Vec<Installed>,
    marketplaces: Marketplaces,
}

/// Marketplaces by name, each with its repository when recorded.
type Marketplaces = BTreeMap<String, Option<String>>;

/// A marketplace an install came from, with its repository when its agent records it.
type Market = (String, Option<String>);

/// One plugin agent's row: what reads its records, logging what it reads around, what its
/// installer takes, and the program and arguments that change a plugin, given the agent's own
/// name for it; `None` where its installer lacks that action (A8).
struct Row {
    agent: PluginAgent,
    read: fn(&Places, &Logger) -> AppResult<Records>,
    takes: Takes,
    program: &'static str,
    arguments: fn(PluginAction, &str) -> Option<Vec<String>>,
}

const TABLE: [Row; 17] = [
    Row {
        agent: PluginAgent::ClaudeCode,
        read: claude::read,
        takes: Takes::Marketplace(Called::Name),
        program: "claude",
        arguments: claude::arguments,
    },
    Row {
        agent: PluginAgent::GitHubCopilot,
        read: copilot::read,
        takes: Takes::Marketplace(Called::Name),
        program: "copilot",
        arguments: copilot::arguments,
    },
    Row {
        agent: PluginAgent::Codex,
        read: codex::read,
        takes: Takes::Marketplace(Called::Name),
        program: "codex",
        arguments: codex::arguments,
    },
    Row {
        agent: PluginAgent::Pi,
        read: pi::read,
        takes: Takes::PiPackage,
        program: "pi",
        arguments: pi::arguments,
    },
    Row {
        agent: PluginAgent::GeminiCli,
        read: gemini::read,
        takes: Takes::RepositoryRoot(Formats::gemini, Hosts::Any),
        program: "gemini",
        arguments: gemini::arguments,
    },
    Row {
        agent: PluginAgent::DeepAgents,
        read: deepagents::read,
        takes: Takes::Marketplace(Called::Name),
        program: "dcode",
        arguments: deepagents::arguments,
    },
    Row {
        agent: PluginAgent::Qoder,
        read: qoder::read,
        takes: Takes::Marketplace(Called::Name),
        program: "qodercli",
        arguments: qoder::arguments,
    },
    Row {
        agent: PluginAgent::Kode,
        read: kode::read,
        takes: Takes::Marketplace(Called::Name),
        program: "kode",
        arguments: kode::arguments,
    },
    Row {
        agent: PluginAgent::Grok,
        read: grok::read,
        takes: Takes::Marketplace(Called::Name),
        program: "grok",
        arguments: grok::arguments,
    },
    Row {
        agent: PluginAgent::QwenCode,
        read: qwen::read,
        takes: Takes::Marketplace(Called::GitHubRepository),
        program: "qwen",
        arguments: qwen::arguments,
    },
    Row {
        agent: PluginAgent::CodeBuddy,
        read: codebuddy::read,
        takes: Takes::Marketplace(Called::Name),
        program: "codebuddy",
        arguments: codebuddy::arguments,
    },
    Row {
        agent: PluginAgent::Droid,
        read: droid::read,
        takes: Takes::Marketplace(Called::RepositoryName),
        program: "droid",
        arguments: droid::arguments,
    },
    Row {
        agent: PluginAgent::Cortex,
        read: cortex::read,
        takes: Takes::RepositoryRoot(Formats::claude, Hosts::Any),
        program: "cortex",
        arguments: cortex::arguments,
    },
    Row {
        agent: PluginAgent::HermesAgent,
        read: hermes::read,
        takes: Takes::RepositoryRoot(Formats::agent_plugins, Hosts::Any),
        program: "hermes",
        arguments: hermes::arguments,
    },
    Row {
        agent: PluginAgent::Goose,
        read: goose::read,
        takes: Takes::RepositoryRoot(Formats::agent_plugins_or_gemini, Hosts::Any),
        program: "goose",
        arguments: goose::arguments,
    },
    Row {
        agent: PluginAgent::Reasonix,
        read: reasonix::read,
        takes: Takes::RepositoryRoot(Formats::claude_or_codex, Hosts::GitHub),
        program: "reasonix",
        arguments: reasonix::arguments,
    },
    Row {
        agent: PluginAgent::KiroCli,
        read: kiro::read,
        takes: Takes::Nothing,
        program: "kiro-cli",
        arguments: kiro::arguments,
    },
];

fn row(agent: PluginAgent) -> &'static Row {
    match agent {
        PluginAgent::ClaudeCode => &TABLE[0],
        PluginAgent::GitHubCopilot => &TABLE[1],
        PluginAgent::Codex => &TABLE[2],
        PluginAgent::Pi => &TABLE[3],
        PluginAgent::GeminiCli => &TABLE[4],
        PluginAgent::DeepAgents => &TABLE[5],
        PluginAgent::Qoder => &TABLE[6],
        PluginAgent::Kode => &TABLE[7],
        PluginAgent::Grok => &TABLE[8],
        PluginAgent::QwenCode => &TABLE[9],
        PluginAgent::CodeBuddy => &TABLE[10],
        PluginAgent::Droid => &TABLE[11],
        PluginAgent::Cortex => &TABLE[12],
        PluginAgent::HermesAgent => &TABLE[13],
        PluginAgent::Goose => &TABLE[14],
        PluginAgent::Reasonix => &TABLE[15],
        PluginAgent::KiroCli => &TABLE[16],
    }
}

/// Where a listed plugin's files are, for its page's README and its skills' pages.
#[derive(Clone, Debug, Default)]
struct Files {
    root: PathBuf,
    /// Each skill's folder, by slug.
    skills: BTreeMap<String, PathBuf>,
    /// Each agent's own name for the plugin, which its installer takes.
    keys: BTreeMap<PluginAgent, String>,
    /// The marketplaces its installs came from, in its installs' order, which an install into
    /// another agent picks from.
    markets: Vec<Market>,
    /// Where it lives, as the first install that records it says, which a repository install
    /// takes (T6).
    location: Option<PluginLocation>,
    /// Its npm package, when an install came from one.
    npm: Option<String>,
    /// The formats its installs' folders hold, which say which installers can use it (P9).
    formats: Formats,
    /// The hook commands and MCP servers it adds, which its install's consent names (P11).
    hooks: usize,
    mcp_servers: usize,
}

/// What a read found: the plugins and errors to show, and where each plugin's files are.
#[derive(Debug, Default)]
struct Found {
    plugins: Vec<Plugin>,
    errors: Vec<(PluginAgent, AppError)>,
    files: BTreeMap<PluginId, Files>,
    /// The marketplaces each agent read knows, which say whether an install adds one (P6).
    marketplaces: BTreeMap<PluginAgent, Marketplaces>,
}

/// Reads the plugins of the plugin agents among `chosen`, by registry id (A6). One agent's
/// failure is its error, logged with its cause; the other agents still list.
fn read(places: &Places, chosen: &BTreeSet<String>, log: &Logger) -> Found {
    let mut installed = Vec::new();
    let mut errors = Vec::new();
    let mut marketplaces = BTreeMap::new();
    for row in TABLE.iter().filter(|row| chosen.contains(row.agent.id())) {
        match (row.read)(places, log) {
            Ok(records) => {
                installed.extend(records.installed);
                marketplaces.insert(row.agent, records.marketplaces);
            }
            Err(error) => {
                log.event(Level::Warn, Area::Plugins, "plugins unreadable")
                    .field("agent", row.agent.id())
                    .error(&error);
                errors.push((row.agent, error));
            }
        }
    }
    let mut found = merge::found(installed, errors);
    found.marketplaces = marketplaces;
    install::mark_unavailable(&mut found);
    found
}

/// The last read's plugins, shared by the worker's snapshots and the reads that replace them.
#[derive(Clone, Default)]
pub(crate) struct Plugins(Arc<Mutex<Last>>);

#[derive(Default)]
struct Last {
    found: Option<Found>,
    /// Reads started, so a read that finishes after a later one does not replace it.
    started: u64,
    shown: u64,
    /// The agents running a plugin command, one at a time each.
    busy: BTreeSet<PluginAgent>,
}

impl Plugins {
    fn lock(&self) -> AppResult<MutexGuard<'_, Last>> {
        self.0.lock().map_err(|error| {
            AppError::storage().because(format_args!("locking the plugins: {error}"))
        })
    }

    /// The last read's plugins; `reading` until a read has finished.
    pub(crate) fn current(&self) -> AppResult<PluginsSnapshot> {
        let last = self.lock()?;
        Ok(match &last.found {
            Some(found) => PluginsSnapshot {
                plugins: found.plugins.clone(),
                errors: found.errors.clone(),
                reading: false,
            },
            None => PluginsSnapshot::default(),
        })
    }

    /// Reads your plugin agents' plugins now, on the calling thread, and shows them unless a read
    /// started later has finished first.
    pub(crate) fn refresh(
        &self,
        places: &Places,
        chosen: &BTreeSet<String>,
        log: &Logger,
    ) -> AppResult<()> {
        let ticket = {
            let mut last = self.lock()?;
            last.started += 1;
            last.started
        };
        let found = read(places, chosen, log);
        let mut last = self.lock()?;
        if ticket > last.shown {
            last.shown = ticket;
            last.found = Some(found);
        }
        Ok(())
    }

    /// Plugin `id`'s README.
    pub(crate) fn readme(&self, id: &PluginId) -> AppResult<PluginFile> {
        let files = self.files(id)?;
        text_file(&files.root.join("README.md"))
    }

    /// The SKILL.md of plugin `id`'s skill `slug`.
    pub(crate) fn skill_md(&self, id: &PluginId, slug: &str) -> AppResult<PluginFile> {
        let files = self.files(id)?;
        let folder = files
            .skills
            .get(slug)
            .ok_or_else(|| AppError::not_found("The plugin no longer has this skill."))?;
        text_file(&folder.join("SKILL.md"))
    }

    /// `agent`'s own name for plugin `id`, as the last read found it.
    fn key(&self, id: &PluginId, agent: PluginAgent) -> AppResult<String> {
        self.files(id)?.keys.remove(&agent).ok_or_else(gone)
    }

    fn files(&self, id: &PluginId) -> AppResult<Files> {
        self.lock()?
            .found
            .as_ref()
            .and_then(|found| found.files.get(id).cloned())
            .ok_or_else(gone)
    }
}

/// A plugin the last read no longer lists.
fn gone() -> AppError {
    AppError::not_found("The plugin is no longer installed.")
}

/// `path`'s text, up to the preview limit; a missing file is [`PluginFile::Missing`].
fn text_file(path: &Path) -> AppResult<PluginFile> {
    let file = match fs::File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(PluginFile::Missing);
        }
        Err(error) => return Err(storage::error_at("opening", path)(error)),
    };
    let mut bytes = Vec::new();
    file.take(PREVIEW_LIMIT + 1)
        .read_to_end(&mut bytes)
        .map_err(storage::error_at("reading", path))?;
    if bytes.len() as u64 > PREVIEW_LIMIT {
        return Ok(PluginFile::TooLarge);
    }
    Ok(PluginFile::Text(
        String::from_utf8_lossy(&bytes).into_owned(),
    ))
}
