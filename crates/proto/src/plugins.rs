//! Agents' plugins (ADR 0034, 0041): what each of your plugin agents has installed at user scope,
//! read from the agent's own records. SkillBinder never writes them; a plugin skill is never a
//! library skill.

use crate::AppError;

/// An agent with a plugin installer SkillBinder can run, whose plugins are read while it is one
/// of your agents. Agents join a few per slice (`docs/specs/plugins/plugin-agents.md`).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum PluginAgent {
    /// Reads `~/.claude/plugins`.
    ClaudeCode,
    /// GitHub Copilot CLI; reads `~/.copilot`.
    GitHubCopilot,
    /// Reads `~/.codex`.
    Codex,
    /// Reads `~/.pi/agent`; calls a plugin a package.
    Pi,
    /// Reads `~/.gemini/extensions`; calls a plugin an extension.
    GeminiCli,
    /// Deep Agents Code (`dcode`); reads `~/.deepagents`.
    DeepAgents,
    /// Qoder CLI (`qodercli`); reads `~/.qoder`.
    Qoder,
    /// Kode CLI; reads `~/.kode`.
    Kode,
    /// Grok Build; reads `~/.grok`.
    Grok,
    /// Reads `~/.qwen`, whose plugins are extensions.
    QwenCode,
    /// Reads `~/.codebuddy`.
    CodeBuddy,
    /// Factory's Droid; reads `~/.factory`.
    Droid,
    /// Snowflake's Cortex Code; reads `~/.snowflake/cortex`.
    Cortex,
    /// Nous Research's Hermes Agent; reads `~/.hermes`.
    HermesAgent,
    /// Reads `~/.agents/plugins`.
    Goose,
    /// Reads `~/.reasonix`.
    Reasonix,
    /// Reads `~/.kiro/powers`, whose plugins are powers.
    KiroCli,
}

impl PluginAgent {
    /// Every plugin agent, in the order their rows list.
    pub const ALL: [Self; 17] = [
        Self::ClaudeCode,
        Self::GitHubCopilot,
        Self::Codex,
        Self::Pi,
        Self::GeminiCli,
        Self::DeepAgents,
        Self::Qoder,
        Self::Kode,
        Self::Grok,
        Self::QwenCode,
        Self::CodeBuddy,
        Self::Droid,
        Self::Cortex,
        Self::HermesAgent,
        Self::Goose,
        Self::Reasonix,
        Self::KiroCli,
    ];

    /// The agent's name as the user knows it.
    pub fn name(self) -> &'static str {
        match self {
            Self::ClaudeCode => "Claude Code",
            Self::GitHubCopilot => "GitHub Copilot",
            Self::Codex => "Codex",
            Self::Pi => "Pi",
            Self::GeminiCli => "Gemini CLI",
            Self::DeepAgents => "Deep Agents",
            Self::Qoder => "Qoder",
            Self::Kode => "Kode",
            Self::Grok => "Grok Build",
            Self::QwenCode => "Qwen Code",
            Self::CodeBuddy => "CodeBuddy",
            Self::Droid => "Droid",
            Self::Cortex => "Cortex Code",
            Self::HermesAgent => "Hermes Agent",
            Self::Goose => "Goose",
            Self::Reasonix => "Reasonix",
            Self::KiroCli => "Kiro CLI",
        }
    }

    /// Its registry id, which says whether it is one of your agents and names its logo.
    pub fn id(self) -> &'static str {
        match self {
            Self::ClaudeCode => "claude-code",
            Self::GitHubCopilot => "github-copilot",
            Self::Codex => "codex",
            Self::Pi => "pi",
            Self::GeminiCli => "gemini-cli",
            Self::DeepAgents => "deepagents",
            Self::Qoder => "qoder",
            Self::Kode => "kode",
            Self::Grok => "grok",
            Self::QwenCode => "qwen-code",
            Self::CodeBuddy => "codebuddy",
            Self::Droid => "droid",
            Self::Cortex => "cortex",
            Self::HermesAgent => "hermes-agent",
            Self::Goose => "goose",
            Self::Reasonix => "reasonix",
            Self::KiroCli => "kiro-cli",
        }
    }

    /// Its installer updates one plugin, so a behind install gets Update; Codex's only update
    /// refreshes a whole marketplace, Gemini CLI's asks its own consent again, and Kode, Reasonix,
    /// and Kiro CLI have none (A8).
    pub fn updates(self) -> bool {
        match self {
            Self::ClaudeCode
            | Self::GitHubCopilot
            | Self::Pi
            | Self::DeepAgents
            | Self::Qoder
            | Self::Grok
            | Self::QwenCode
            | Self::CodeBuddy
            | Self::Droid
            | Self::Cortex
            | Self::HermesAgent
            | Self::Goose => true,
            Self::Codex | Self::GeminiCli | Self::Kode | Self::Reasonix | Self::KiroCli => false,
        }
    }

    /// The agent's own word for a plugin, which a tooltip shows beside "plugin" (P5).
    pub fn word(self) -> &'static str {
        match self {
            Self::ClaudeCode
            | Self::GitHubCopilot
            | Self::Codex
            | Self::DeepAgents
            | Self::Qoder
            | Self::Kode
            | Self::Grok
            | Self::CodeBuddy
            | Self::Droid
            | Self::Cortex
            | Self::HermesAgent
            | Self::Goose
            | Self::Reasonix => "plugin",
            Self::Pi => "package",
            Self::GeminiCli | Self::QwenCode => "extension",
            Self::KiroCli => "power",
        }
    }
}

/// Where a plugin itself lives: a repository, and the folder in it when it is not the root. It
/// can differ from its marketplace's repository.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PluginLocation {
    /// The repository as the record gives it: `owner/repo` on GitHub, `host/path` as Pi writes
    /// it, or a Git URL.
    pub repository: String,
    /// The plugin's folder in the repository, `/`-separated; `None` at its root.
    pub path: Option<String>,
    /// The branch or tag the record pins, if any.
    pub git_ref: Option<String>,
}

impl PluginLocation {
    /// The repository's web address, which opens in the browser.
    pub fn url(&self) -> String {
        repository_url(&self.repository)
    }
}

/// `repository`'s web address: a GitHub `owner/repo` on github.com, `host/path` and an SSH
/// address such as `git@github.com:owner/repo.git` on their host over HTTPS, a URL as it is; each
/// without `.git`.
pub fn repository_url(repository: &str) -> String {
    let address = if repository.contains("://") {
        repository.to_owned()
    } else if let Some((host, path)) = repository
        .strip_prefix("git@")
        .and_then(|rest| rest.split_once(':'))
    {
        format!("https://{host}/{path}")
    } else if repository
        .split('/')
        .next()
        .is_some_and(|host| host.contains('.'))
    {
        format!("https://{repository}")
    } else {
        format!("https://github.com/{repository}")
    };
    address
        .trim_end_matches('/')
        .trim_end_matches(".git")
        .to_owned()
}

/// Where a plugin comes from.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PluginSource {
    /// A marketplace, installed as `name@marketplace`.
    Marketplace {
        /// The marketplace's name, such as `claude-plugins-official`.
        name: String,
        /// The marketplace's own repository, when the agent records it.
        repository: Option<String>,
        /// Where the plugin itself lives, when the marketplace says.
        plugin: Option<PluginLocation>,
    },
    /// A Git repository, installed straight from it.
    Git(PluginLocation),
    /// An npm package.
    Npm(String),
    /// No source: synced or loaded from a folder; it can't be installed elsewhere.
    Local,
}

impl PluginSource {
    /// How the list names the source: the marketplace's name, the repository, the package, or
    /// "Local".
    pub fn label(&self) -> &str {
        match self {
            Self::Marketplace { name, .. } => name,
            Self::Git(location) => &location.repository,
            Self::Npm(package) => package,
            Self::Local => "Local",
        }
    }

    /// The repository the plugin page links to: the plugin's own, else its marketplace's.
    pub fn repository(&self) -> Option<&str> {
        match self {
            Self::Marketplace {
                plugin: Some(location),
                ..
            }
            | Self::Git(location) => Some(&location.repository),
            Self::Marketplace { repository, .. } => repository.as_deref(),
            Self::Npm(_) | Self::Local => None,
        }
    }
}

/// One plugin across your plugin agents: same name and location, or, where no location is
/// recorded, same name and marketplace (A5). Local plugins are also keyed by their agent.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct PluginId(pub String);

impl std::fmt::Display for PluginId {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// A plugin installed for one agent.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PluginInstall {
    /// The agent that installed it.
    pub agent: PluginAgent,
    /// The version the agent recorded, a release such as `0.9.0` or a commit id.
    pub version: Option<String>,
    /// The agent turned the plugin off; it is still installed (P7).
    pub off: bool,
}

/// A skill a plugin ships.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PluginSkill {
    /// Its folder's name.
    pub slug: String,
    /// The slug compared under NFKC and full case folding, as [`LibrarySnapshot::keys`] holds
    /// library skills' slugs.
    ///
    /// [`LibrarySnapshot::keys`]: crate::LibrarySnapshot::keys
    pub key: String,
    /// The front matter's description, empty when it has none.
    pub description: String,
}

/// A plugin installed for at least one of your plugin agents.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Plugin {
    /// Its identity across agents.
    pub id: PluginId,
    /// Its name, as `name@marketplace` installs it.
    pub name: String,
    /// The manifest's description, else its marketplace entry's; empty when neither has one.
    pub description: String,
    /// Where it comes from.
    pub source: PluginSource,
    /// Its skills, by slug.
    pub skills: Vec<PluginSkill>,
    /// One install per agent that has it, in [`PluginAgent::ALL`]'s order.
    pub installs: Vec<PluginInstall>,
    /// Your plugin agents without it that have no source to install it from (A2): it is local,
    /// or it comes from a marketplace they lack whose repository no agent records.
    pub no_source: Vec<PluginAgent>,
    /// Your plugin agents without it whose installers can't use it (P9): they don't take any of
    /// its formats, or take only a repository's root while it lives in a folder of one, or where
    /// no agent records.
    pub cant_use: Vec<PluginAgent>,
    /// The agents whose install pins its version, so far only Pi's `npm:<package>@<version>` or
    /// Git ref: their installer's update never moves it, so they never get Update (A10).
    pub pinned: Vec<PluginAgent>,
}

impl Plugin {
    /// The install for `agent`, if it has the plugin.
    pub fn install(&self, agent: PluginAgent) -> Option<&PluginInstall> {
        self.installs.iter().find(|install| install.agent == agent)
    }

    /// Installed and on in at least one of your plugin agents, so its skills are Active (L3).
    pub fn on_anywhere(&self) -> bool {
        self.installs.iter().any(|install| !install.off)
    }

    /// `agent`'s install is a release lower than another install's (P8, A10): it gets Update
    /// where its installer updates one plugin (A8). Versions that aren't releases, such as
    /// commit ids, never compare.
    pub fn behind(&self, agent: PluginAgent) -> bool {
        if !agent.updates() || self.pinned.contains(&agent) {
            return false;
        }
        let Some(own) = self
            .install(agent)
            .and_then(|install| release(install.version.as_deref()?))
        else {
            return false;
        };
        self.installs
            .iter()
            .filter_map(|install| release(install.version.as_deref()?))
            .any(|other| other > own)
    }

    /// The highest installed version: the highest release when several compare as numbers,
    /// else the first one recorded.
    pub fn version(&self) -> Option<&str> {
        let versions = || self.installs.iter().filter_map(|i| i.version.as_deref());
        versions()
            .filter_map(|version| Some((release(version)?, version)))
            .max_by(|a, b| a.0.cmp(&b.0))
            .map(|(_, version)| version)
            .or_else(|| versions().next())
    }
}

/// `version`'s numbers when it reads as a release, such as `v1.2.3`; a commit id gives `None`.
/// Trailing zeros are dropped, so `1.2` and `1.2.0` compare equal.
fn release(version: &str) -> Option<Vec<u64>> {
    let core = version.strip_prefix('v').unwrap_or(version);
    let core = core.split(['-', '+']).next()?;
    let mut numbers: Vec<u64> = core
        .split('.')
        .map(|part| part.parse().ok())
        .collect::<Option<_>>()?;
    while numbers.last() == Some(&0) {
        numbers.pop();
    }
    Some(numbers)
}

/// What a plugin command does to one agent's install (design T6).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PluginAction {
    /// Installs the plugin, adding its marketplace first when the agent lacks it, after the user
    /// confirmed the plan (P6, P11).
    Install,
    /// Updates the install, which is behind (P8).
    Update,
    /// Uninstalls it, after the user confirmed (A1).
    Uninstall,
}

/// A plugin command: `action` on `plugin` in `agent`, run through the agent's own installer.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PluginChange {
    /// The plugin, as the last read lists it.
    pub plugin: PluginId,
    /// The agent whose install changes.
    pub agent: PluginAgent,
    /// What the command does.
    pub action: PluginAction,
    /// For Install, the plan the user consented to (P11); the install runs only while the plan is
    /// still the same, so it never runs a step the user didn't see.
    pub confirmed: Option<PluginInstallPlan>,
}

/// What installing a plugin into an agent does, which its consent names (P11): where it comes
/// from, what it adds, any marketplace the agent must add first (P6), and the commands.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PluginInstallPlan {
    /// The source as the list names it, such as `fedemas`.
    pub source: String,
    /// The skills the plugin adds.
    pub skills: usize,
    /// The hook commands it adds.
    pub hooks: usize,
    /// The MCP servers it adds.
    pub mcp_servers: usize,
    /// The marketplace added first, when the agent lacks it.
    pub marketplace: Option<MarketplaceStep>,
    /// Each command run, in order, as a terminal would show it.
    pub commands: Vec<String>,
}

/// A marketplace an install adds first: its name, and the repository `marketplace add` takes,
/// the marketplace's own and never the plugin's.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MarketplaceStep {
    /// The marketplace's name, such as `claude-plugins-official`.
    pub name: String,
    /// Its repository, as the agent that knows it records it.
    pub repository: String,
}

/// Every plugin your plugin agents have installed, as the last read found them.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PluginsSnapshot {
    /// Sorted by name.
    pub plugins: Vec<Plugin>,
    /// The agents whose records could not be read, and why; their plugins are missing.
    pub errors: Vec<(PluginAgent, AppError)>,
    /// No read has finished yet; later reads keep the last result showing while they run.
    pub reading: bool,
}

impl Default for PluginsSnapshot {
    fn default() -> Self {
        Self {
            plugins: Vec::new(),
            errors: Vec::new(),
            reading: true,
        }
    }
}

impl PluginsSnapshot {
    /// The plugin `id`, while the last read lists it.
    pub fn plugin(&self, id: &PluginId) -> Option<&Plugin> {
        self.plugins.iter().find(|plugin| &plugin.id == id)
    }
}

/// A text file of a plugin, such as its README or a skill's SKILL.md.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PluginFile {
    /// Its text.
    Text(String),
    /// The plugin has no such file.
    Missing,
    /// It is larger than the preview limit.
    TooLarge,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plugin(versions: &[&str]) -> Plugin {
        Plugin {
            id: PluginId("fstack".into()),
            name: "fstack".into(),
            description: String::new(),
            source: PluginSource::Local,
            skills: Vec::new(),
            installs: versions
                .iter()
                .map(|version| PluginInstall {
                    agent: PluginAgent::ClaudeCode,
                    version: Some((*version).to_owned()),
                    off: false,
                })
                .collect(),
            no_source: Vec::new(),
            cant_use: Vec::new(),
            pinned: Vec::new(),
        }
    }

    #[test]
    fn the_version_is_the_highest_release_else_the_first_recorded() {
        assert_eq!(
            plugin(&["0.9.0", "v0.10.1", "0.8.0"]).version(),
            Some("v0.10.1")
        );
        assert_eq!(plugin(&["d9e78ca5fbf5", "1.0.0"]).version(), Some("1.0.0"));
        assert_eq!(plugin(&["d9e78ca5fbf5"]).version(), Some("d9e78ca5fbf5"));
        assert_eq!(plugin(&[]).version(), None);
    }

    #[test]
    fn an_install_is_behind_only_a_higher_release_another_agent_has() {
        let behind = |versions: &[&str]| plugin(versions).behind(PluginAgent::ClaudeCode);
        // Claude Code's install is the first; the others stand for other agents' installs.
        assert!(behind(&["0.8.0", "0.9.0"]));
        assert!(behind(&["v0.9.0", "0.10.0"]));
        assert!(!behind(&["0.9.0", "0.8.0"]));
        assert!(!behind(&["0.9.0", "v0.9.0"]));
        // Equal releases written with fewer parts are not behind.
        assert!(!behind(&["1.2", "1.2.0"]));
        assert!(behind(&["1.2", "1.2.1"]));
        assert!(!behind(&["0.9.0"]));
        // A commit id never compares (A10).
        assert!(!behind(&["d9e78ca5fbf5", "1.0.0"]));
        assert!(!behind(&["1.0.0", "e1f2a3b4c5d6"]));
        // A pinned install's update never moves it.
        let mut pinned = plugin(&["0.8.0", "0.9.0"]);
        pinned.pinned.push(PluginAgent::ClaudeCode);
        assert!(!pinned.behind(PluginAgent::ClaudeCode));
    }

    #[test]
    fn a_plugin_is_on_anywhere_while_one_install_is_not_off() {
        let mut plugin = plugin(&["0.9.0", "0.8.0"]);
        assert!(plugin.on_anywhere());
        plugin.installs[0].off = true;
        assert!(plugin.on_anywhere());
        plugin.installs[1].off = true;
        assert!(!plugin.on_anywhere());
        plugin.installs.clear();
        assert!(!plugin.on_anywhere());
    }

    #[test]
    fn repositories_link_to_their_web_page() {
        assert_eq!(
            repository_url("mastro993/fstack"),
            "https://github.com/mastro993/fstack"
        );
        assert_eq!(
            repository_url("https://github.com/mattpocock/skills.git"),
            "https://github.com/mattpocock/skills"
        );
        assert_eq!(
            repository_url("git@github.com:expo/skills.git"),
            "https://github.com/expo/skills"
        );
        assert_eq!(
            repository_url("gitlab.com/northwind/review-extension"),
            "https://gitlab.com/northwind/review-extension"
        );
    }
}
