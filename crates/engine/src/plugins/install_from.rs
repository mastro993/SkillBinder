//! Where an agent installs a plugin from (design T6, P9), from what its installer takes: a
//! marketplace, as the installer calls it, a repository's root, an npm package, or nothing
//! SkillBinder can name. A plugin's formats are read from its installs' folders. An installer that
//! takes only a repository's root can't use a plugin that lives in a folder of one, or whose
//! location no agent records; one that takes Claude Code plugins can't use a plugin from no
//! marketplace without a Claude manifest. A local plugin has no source to install from (A2), nor
//! has any plugin for an installer that takes only its own catalog or a folder, and an agent whose
//! records couldn't be read is never offered Install, since what it knows is unknown.

use super::{Files, Marketplaces, droid, merge::address, qwen};
use skillbinder_proto::*;
use std::{collections::BTreeMap, path::Path};

/// What an agent's installer takes.
#[derive(Clone, Copy, Debug)]
pub(super) enum Takes {
    /// Claude Code plugins from a marketplace, as the installer calls it.
    Marketplace(Called),
    /// Pi packages: an npm package, or a repository's root holding `skills/` or a `package.json`
    /// `pi` key, as `npm:<package>` or `git:<host>/<path>`.
    PiPackage,
    /// A repository's root holding a format the installer takes, on the hosts it reads, as its
    /// URL.
    RepositoryRoot(fn(Formats) -> bool, Hosts),
    /// Nothing SkillBinder can name: Kiro CLI installs a power only from its own catalog or a
    /// folder.
    Nothing,
}

/// The hosts a repository installer reads.
#[derive(Clone, Copy, Debug)]
pub(super) enum Hosts {
    Any,
    /// Only github.com, as Reasonix reads.
    GitHub,
}

/// What a marketplace installer calls a marketplace, which its key for a plugin names.
#[derive(Clone, Copy, Debug)]
pub(super) enum Called {
    /// Its name, as `<p>@<m>`, adding the marketplace first.
    Name,
    /// Its repository's last path segment, as Droid names a marketplace it adds:
    /// `<p>@<segment>`, adding the marketplace first.
    RepositoryName,
    /// Its GitHub repository as `owner/repo`, as `<owner/repo>:<p>`, which reads the marketplace
    /// from the repository, so none is added: Qwen Code's extensions.
    GitHubRepository,
}

/// The formats a plugin's folders hold, each one some installer takes.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Formats {
    /// `.claude-plugin/plugin.json`.
    claude: bool,
    /// `.codex-plugin/plugin.json`.
    codex: bool,
    /// `gemini-extension.json` at the root.
    gemini: bool,
    /// An Agent Plugins `plugin.json` at the root.
    agent_plugins: bool,
    /// A root `skills/` folder or a `package.json` `pi` key.
    pi: bool,
}

impl Formats {
    /// What the plugin installed at `root` holds.
    pub(super) fn of(root: &Path) -> Self {
        let pi_key = super::json::read::<serde_json::Value>(&root.join("package.json"))
            .ok()
            .flatten()
            .is_some_and(|package| package.get("pi").is_some());
        Self {
            claude: root.join(".claude-plugin/plugin.json").is_file(),
            codex: root.join(".codex-plugin/plugin.json").is_file(),
            gemini: root.join("gemini-extension.json").is_file(),
            agent_plugins: root.join("plugin.json").is_file(),
            pi: pi_key || root.join("skills").is_dir(),
        }
    }

    /// Either's formats.
    pub(super) fn union(self, other: Self) -> Self {
        Self {
            claude: self.claude || other.claude,
            codex: self.codex || other.codex,
            gemini: self.gemini || other.gemini,
            agent_plugins: self.agent_plugins || other.agent_plugins,
            pi: self.pi || other.pi,
        }
    }

    /// A Claude Code plugin, which Cortex Code installs.
    pub(super) fn claude(self) -> bool {
        self.claude
    }

    /// A Claude Code or Codex plugin, which Reasonix installs.
    pub(super) fn claude_or_codex(self) -> bool {
        self.claude || self.codex
    }

    /// A Gemini extension, which Gemini CLI installs.
    pub(super) fn gemini(self) -> bool {
        self.gemini
    }

    /// An Agent Plugins package, which Hermes Agent installs.
    pub(super) fn agent_plugins(self) -> bool {
        self.agent_plugins
    }

    /// An Agent Plugins package or a Gemini extension, which Goose installs.
    pub(super) fn agent_plugins_or_gemini(self) -> bool {
        self.agent_plugins || self.gemini
    }
}

/// Where an install comes from.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum Source {
    /// A marketplace, added first when the agent lacks it, and what the installer calls it.
    Marketplace {
        name: String,
        called: String,
        step: Option<MarketplaceStep>,
    },
    /// A repository's root, as `host/owner/repo`.
    Repository(String),
    /// An npm package.
    Npm(String),
}

impl Source {
    /// How an install's consent names it: the marketplace, the repository, or the package.
    pub(super) fn label(&self) -> &str {
        match self {
            Self::Marketplace { name, .. } => name,
            Self::Repository(address) => address,
            Self::Npm(package) => package,
        }
    }

    /// Plugin `name` from here, as the installer taking `takes` writes it.
    pub(super) fn key(&self, name: &str, takes: Takes) -> String {
        match (self, takes) {
            (Self::Marketplace { called, .. }, Takes::Marketplace(Called::GitHubRepository)) => {
                format!("{called}:{name}")
            }
            (Self::Marketplace { called, .. }, _) => format!("{name}@{called}"),
            (Self::Repository(address), Takes::PiPackage) => format!("git:{address}"),
            (Self::Repository(address), _) => format!("https://{address}"),
            (Self::Npm(package), _) => format!("npm:{package}"),
        }
    }
}

/// What `agent` can do with a plugin it lacks.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum InstallFrom {
    Source(Source),
    /// Its installer doesn't take the plugin (P9).
    CantUse,
}

/// Where `agent` installs the plugin whose files are `files` from, given what each agent read
/// knows of marketplaces; no source (A2) or an unread agent is an error.
pub(super) fn install_from(
    files: &Files,
    agent: PluginAgent,
    marketplaces: &BTreeMap<PluginAgent, Marketplaces>,
) -> AppResult<InstallFrom> {
    let known = marketplaces.get(&agent).ok_or_else(|| {
        AppError::new(
            ErrorCategory::Validation,
            format!("Couldn't read {}'s plugins.", agent.name()),
            "Check the agent's plugins with its own command. See logs for details.",
        )
    })?;
    let local = files.markets.is_empty() && files.location.is_none() && files.npm.is_none();
    if local {
        return Err(no_source());
    }
    match super::row(agent).takes {
        Takes::Marketplace(calls) if !files.markets.is_empty() => {
            marketplace(files, calls, known, marketplaces).map(InstallFrom::Source)
        }
        Takes::Marketplace(_) if files.formats.claude => Err(no_source()),
        Takes::Marketplace(_) => Ok(InstallFrom::CantUse),
        Takes::PiPackage => Ok(match &files.npm {
            Some(package) => InstallFrom::Source(Source::Npm(package.clone())),
            None => root(files, files.formats.pi, Hosts::Any),
        }),
        Takes::RepositoryRoot(takes, hosts) => Ok(root(files, takes(files.formats), hosts)),
        Takes::Nothing => Err(no_source()),
    }
}

/// The plugin's repository, when it lives at the root of one with `format` on a host the
/// installer reads.
fn root(files: &Files, format: bool, hosts: Hosts) -> InstallFrom {
    let Some(location) = files
        .location
        .as_ref()
        .filter(|l| l.path.is_none() && format)
    else {
        return InstallFrom::CantUse;
    };
    let repository = address(&location.repository);
    match hosts {
        Hosts::GitHub if !repository.starts_with("github.com/") => InstallFrom::CantUse,
        _ => InstallFrom::Source(Source::Repository(repository)),
    }
}

/// The marketplace an agent installs from, of those the plugin's installs came from: one it knows,
/// else one whose repository an agent records, which it adds first unless its installer reads
/// the marketplace from the repository; either only when its installer can take it.
fn marketplace(
    files: &Files,
    calls: Called,
    known: &Marketplaces,
    marketplaces: &BTreeMap<PluginAgent, Marketplaces>,
) -> AppResult<Source> {
    let markets = &files.markets;
    let knows = markets.iter().find_map(|(name, _)| {
        let called = calls.name(name, known.get(name)?.as_deref())?;
        Some(Source::Marketplace {
            name: name.clone(),
            called,
            step: None,
        })
    });
    if let Some(source) = knows {
        return Ok(source);
    }
    markets
        .iter()
        .filter(|(name, _)| !known.contains_key(name))
        .find_map(|(name, repository)| {
            let repository = repository.clone().or_else(|| {
                marketplaces
                    .values()
                    .find_map(|known| known.get(name).cloned().flatten())
            })?;
            let called = calls.name(name, Some(&repository))?;
            let step = match calls {
                Called::GitHubRepository => None,
                _ => Some(MarketplaceStep {
                    name: name.clone(),
                    repository,
                }),
            };
            Some(Source::Marketplace {
                name: name.clone(),
                called,
                step,
            })
        })
        .ok_or_else(no_source)
}

impl Called {
    /// What the installer calls marketplace `name` at `repository`; `None` when it can't name it.
    fn name(self, name: &str, repository: Option<&str>) -> Option<String> {
        match self {
            Self::Name => Some(name.to_owned()),
            Self::RepositoryName => {
                repository.map(|repository| droid::marketplace_name(repository).to_owned())
            }
            Self::GitHubRepository => repository.and_then(qwen::repository),
        }
    }
}

fn no_source() -> AppError {
    AppError::new(
        ErrorCategory::Validation,
        "No source to install from.",
        "Install it with the agent's own command.",
    )
}

/// The refusal of an install `agent` can't use (P9).
pub(super) fn cant_use(agent: PluginAgent) -> AppError {
    AppError::new(
        ErrorCategory::Validation,
        format!("{} can't use this plugin.", agent.name()),
        "Install it in an agent that takes its format.",
    )
}
