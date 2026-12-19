//! Native desktop lifecycle with one embedded engine and an executable-owned runtime.
#![allow(clippy::print_stdout, clippy::print_stderr)]

mod command_server;
mod diagnostics;
mod instance;
#[cfg(feature = "native-test")]
mod native_test;

use skillbinder_client::Client;
#[cfg(not(feature = "native-test"))]
use skillbinder_engine::EngineConfig;
use skillbinder_engine::{Bridge, Console, Engine, LogConfig, Logger, QuitCause};
use skillbinder_ui::{Commands, Launch, OnQuit};
use std::io::IsTerminal;

/// How long an app started in the background waits for its first command.
const BACKGROUND_GRACE: std::time::Duration = std::time::Duration::from_secs(30);

fn main() -> std::process::ExitCode {
    if let Err(error) = run() {
        report(format_args!("Could not start SkillBinder: {error}"));
        log::logger().flush();
        return std::process::ExitCode::FAILURE;
    }
    std::process::ExitCode::SUCCESS
}

/// A failure goes to the log once it is open, and to stderr before (diagnostic logs spec rule 21).
fn report(message: std::fmt::Arguments<'_>) {
    if log::log_enabled!(log::Level::Error) {
        log::error!("{message}");
    } else {
        eprintln!("{message}");
    }
}

/// Which lines the log writes and the console shows: `SKILLBINDER_LOG` filters both, and
/// without it a debug build echoes `DEBUG` while a release build echoes only to a terminal
/// (diagnostic logs spec rule 22).
fn log_config() -> LogConfig {
    let setting = std::env::var_os("SKILLBINDER_LOG");
    let console = if cfg!(debug_assertions) {
        Console::Development
    } else if std::io::stderr().is_terminal() {
        Console::Terminal
    } else {
        Console::Hidden
    };
    LogConfig::new(
        setting
            .as_ref()
            .map(|setting| setting.to_string_lossy())
            .as_deref(),
        console,
    )
}

/// Sends this app's `log` records, and Rune's diagnostics (ADR 0048), to the log.
fn install_logging(bridge: Bridge) -> anyhow::Result<()> {
    let level = bridge.max_level();
    log::set_boxed_logger(Box::new(bridge))?;
    log::set_max_level(level);
    Ok(())
}

fn run() -> anyhow::Result<()> {
    let mut arguments: Vec<_> = std::env::args_os().skip(1).collect();
    if arguments == ["--version"] {
        println!("SkillBinder {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    // The `skillbinder` command starts the app this way: no window and, on macOS, no Dock icon.
    let launch = match arguments
        .iter()
        .position(|argument| argument == "--background")
    {
        Some(index) => {
            arguments.remove(index);
            Launch::Background
        }
        None => Launch::Window,
    };
    #[cfg(feature = "native-test")]
    let (mut config, mode) = native_test::parse_launch(arguments)?;
    #[cfg(not(feature = "native-test"))]
    let mut config = configuration(&arguments)?;
    config.log = log_config();
    let data_dir = config.data_dir.clone();
    let Some(instance) = instance::Instance::acquire(&data_dir)? else {
        // Another SkillBinder runs; a command waits for it, and a person wants its window.
        // A contributor whose `cargo run` lands on the installed app learns why no new one opened.
        if launch == Launch::Window {
            if command_server::open_running(&data_dir) {
                eprintln!("SkillBinder is already running; opened its window.");
            } else {
                eprintln!("SkillBinder is already running.");
            }
        }
        return Ok(());
    };
    // The log opens before the engine, so the engine's opening and this app's records reach it.
    let log = Logger::open_session(&config)?;
    #[cfg(feature = "native-test")]
    native_test::initialize_logging(Bridge::new(log.clone()), mode)?;
    #[cfg(not(feature = "native-test"))]
    install_logging(Bridge::new(log.clone()))?;
    diagnostics::forward();
    #[cfg(target_os = "linux")]
    command_server::record_app_path(&data_dir);
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .thread_name("skillbinder-runtime")
        .build()?;
    let engine = Engine::open(config, log)?;
    #[cfg(feature = "native-test")]
    runtime.block_on(native_test::prepare(&engine, mode))?;
    let client = runtime.block_on(Client::new(engine.clone(), runtime.handle().clone()))?;
    #[cfg(feature = "native-test")]
    let smoke = native_test::smoke(mode);
    let on_quit = quitting(
        engine,
        instance,
        runtime.handle().clone(),
        #[cfg(feature = "native-test")]
        smoke.as_ref().map(skillbinder_ui::smoke::Smoke::outcome),
    );
    let app = skillbinder_ui::app(client, launch, on_quit);
    let commands = Commands::new(app.handle());
    if let Err(error) = command_server::serve(&data_dir, commands, runtime.handle()) {
        log::error!("The skillbinder command can't reach this app: {error:#}");
    }
    if launch == Launch::Background {
        // Should the command that started the app never connect, nothing would need it.
        let app = app.handle();
        runtime.spawn(async move {
            tokio::time::sleep(BACKGROUND_GRACE).await;
            app.update(|s, _| s.quit_if_unseen());
        });
    }
    // Rune reads only these arguments, never the process's or its environment (ADR 0046).
    #[cfg(feature = "native-test")]
    let app = native_test::attach(app, &data_dir, mode, smoke);
    #[cfg(not(feature = "native-test"))]
    let app = app.args(Vec::new());
    app.run();
    Ok(())
}

/// What runs as the app quits, on the UI thread, before any window closes for it: the engine's
/// drain, then the exit a failed window or a smoke run asks for, and a ready app update. AppKit
/// ends the process once the quit hooks return, so nothing after `run` may be relied on.
fn quitting(
    engine: Engine,
    instance: instance::Instance,
    runtime: tokio::runtime::Handle,
    #[cfg(feature = "native-test")] smoke: Option<skillbinder_ui::smoke::Outcome>,
) -> OnQuit {
    Box::new(move |state| {
        if let Err(error) = runtime.block_on(engine.shutdown()) {
            log::error!("Could not finish shutdown: {error}");
            log::logger().flush();
            std::process::exit(1);
        }
        // The engine logged `session stopped` once it drained.
        // A launch whose window failed to open quits as failed.
        if let Some(reason) = state.open_failed() {
            log::error!("The window could not open: {reason}");
            log::logger().flush();
            std::process::exit(1);
        }
        // A ready app update installs now. After Move to Applications or Restart, the app starts
        // again once this one lets go of the instance lock.
        if let Some(relaunch) = engine.finish_app_update(quit_cause()) {
            drop(instance);
            if let Err(error) = relaunch.start() {
                log::error!("Could not open SkillBinder again: {error}");
            }
        }
        log::logger().flush();
        #[cfg(feature = "native-test")]
        if let Some(smoke) = smoke {
            match smoke.verify() {
                Ok(summary) => println!("NATIVE_SMOKE_OK: {summary}"),
                Err(error) => {
                    eprintln!("Native smoke failed: {error}");
                    std::process::exit(1);
                }
            }
        }
    })
}

/// Rune quits the same way when Windows ends the session, so the session itself tells.
#[cfg(windows)]
fn quit_cause() -> QuitCause {
    use winsafe::{GetSystemMetrics, co::SM};
    if GetSystemMetrics(SM::SHUTTINGDOWN) == 0 {
        QuitCause::User
    } else {
        QuitCause::SessionEnd
    }
}

#[cfg(not(windows))]
fn quit_cause() -> QuitCause {
    QuitCause::User
}

#[cfg(not(feature = "native-test"))]
fn configuration(arguments: &[std::ffi::OsString]) -> anyhow::Result<EngineConfig> {
    anyhow::ensure!(
        arguments.is_empty(),
        "Native test arguments require a native-test build"
    );
    Ok(EngineConfig::platform()?)
}
