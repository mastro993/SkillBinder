//! What a `native-test` build adds (ADR 0046): launch arguments that isolate it on a world, the
//! smoke run, Rune's inspector socket behind `--mcp`, and the playground (ADR 0045).

mod arguments;

pub(crate) use arguments::{NativeMode, parse_launch};

use rune::App;
use skillbinder_engine::{Bridge, Engine};
use skillbinder_proto::OrganizationChange;
use skillbinder_proto::command_line::Endpoint;
use skillbinder_ui::State;
use skillbinder_ui::smoke::{self, Smoke};
use std::collections::BTreeSet;
use std::path::Path;

struct SmokeLogger(Bridge);

impl log::Log for SmokeLogger {
    fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
        metadata.level() <= log::Level::Info || self.0.enabled(metadata)
    }

    fn log(&self, record: &log::Record<'_>) {
        if self.0.enabled(record.metadata()) {
            self.0.log(record);
        }
        if record.level() <= log::Level::Info {
            eprintln!("{} {}: {}", record.level(), record.target(), record.args());
        }
    }

    fn flush(&self) {
        self.0.flush();
    }
}

pub(crate) fn initialize_logging(bridge: Bridge, mode: NativeMode) -> anyhow::Result<()> {
    if !matches!(mode, NativeMode::Smoke { .. }) {
        return crate::install_logging(bridge);
    }
    let level = bridge.max_level().max(log::LevelFilter::Info);
    log::set_boxed_logger(Box::new(SmokeLogger(bridge)))?;
    log::set_max_level(level);
    Ok(())
}

pub(crate) fn smoke(mode: NativeMode) -> Option<Smoke> {
    match mode {
        NativeMode::Smoke { allow_unported } => Some(Smoke::new(allow_unported)),
        NativeMode::Interactive | NativeMode::Mcp => None,
    }
}

pub(crate) async fn prepare(engine: &Engine, mode: NativeMode) -> anyhow::Result<()> {
    if !matches!(mode, NativeMode::Smoke { .. }) {
        return Ok(());
    }
    if !engine.bootstrap().await?.onboarding.finished {
        let found: BTreeSet<String> = engine
            .snapshot()
            .await?
            .agents
            .into_iter()
            .filter(|agent| agent.detected)
            .filter_map(|agent| agent.global_skills_dir)
            .collect();
        engine.choose_agents(found.clone(), found).await?;
        engine.finish_onboarding(None).await?;
    }
    let snapshot = engine.snapshot().await?;
    let folders = snapshot.library.iter().flat_map(|l| &l.library.folders);
    if !folders
        .into_iter()
        .any(|folder| folder.name == smoke::FOLDER)
    {
        let name = smoke::FOLDER.to_owned();
        engine
            .change_organization(OrganizationChange::CreateFolder { name })
            .await?;
    }
    let presets = snapshot.library.iter().flat_map(|l| &l.library.presets);
    if !presets
        .into_iter()
        .any(|preset| preset.name == smoke::PRESET)
    {
        let name = smoke::PRESET.to_owned();
        engine
            .change_organization(OrganizationChange::CreatePreset { name })
            .await?;
    }
    Ok(())
}

/// Attaches the smoke run and the playground, and passes Rune the inspector's flags under `--mcp`
/// and the `rune` flags the launch was given.
pub(crate) fn attach(
    app: App<State>,
    data: &Path,
    mode: NativeMode,
    smoke: Option<Smoke>,
    rune: Vec<String>,
) -> App<State> {
    let app = match smoke {
        Some(smoke) => smoke.attach(app),
        None => app,
    };
    let mut arguments = match mode {
        NativeMode::Mcp => {
            let socket = Endpoint::inspector(data, &crate::command_server::private_folder());
            eprintln!("Inspector: rune inspect --socket {}", socket.display());
            vec![
                "--inspect-socket".to_owned(),
                socket.to_string_lossy().into_owned(),
                "--inspect-background".to_owned(),
            ]
        }
        NativeMode::Interactive | NativeMode::Smoke { .. } => Vec::new(),
    };
    arguments.extend(rune);
    app.playground(skillbinder_ui::playground()).args(arguments)
}
