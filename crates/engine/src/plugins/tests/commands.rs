//! Plugin commands against a fake `claude` that records its arguments and edits the records as
//! the real one would, so a command's effect shows on the next read (design T11).

use super::*;
use crate::{programs::Installers, shutdown::Shutdown};
#[cfg(unix)]
use std::thread;

/// A program at `directory/name` running `script`.
#[cfg(unix)]
pub(super) fn stub(directory: &Path, name: &str, script: &str) {
    use std::os::unix::fs::PermissionsExt;
    let path = directory.join(name);
    write(&path, format!("#!/usr/bin/env sh\n{script}\n"));
    fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
}

/// The world's Claude Code plugins, read, and the installers found only in `bin`.
fn setup(world: &World) -> (Plugins, Installers, PathBuf) {
    setup_for(world, &["claude-code"])
}

/// The world's plugins of the `chosen` agents, read, and the installers found only in `bin`.
pub(super) fn setup_for(world: &World, chosen: &[&str]) -> (Plugins, Installers, PathBuf) {
    let bin = world.root.path().join("bin");
    fs::create_dir_all(&bin).unwrap();
    let plugins = Plugins::default();
    world.refresh(&plugins, chosen);
    let installers = Installers::at(world.places(), vec![bin.clone()], Shutdown::default());
    (plugins, installers, bin)
}

fn change(plugins: &Plugins, name: &str, action: PluginAction) -> PluginChange {
    PluginChange {
        plugin: plugin_named(&plugins.current().unwrap(), name).id.clone(),
        agent: PluginAgent::ClaudeCode,
        action,
        confirmed: None,
    }
}

#[cfg(unix)]
#[test]
fn uninstall_and_update_run_claudes_own_commands_and_write_nothing_else() {
    let world = World::new();
    let (plugins, installers, bin) = setup(&world);
    let records = world.installed_plugins();
    let mut after: serde_json::Value =
        serde_json::from_slice(&fs::read(&records).unwrap()).unwrap();
    after["plugins"]
        .as_object_mut()
        .unwrap()
        .remove("fstack@fedemas");
    let after = after.to_string();
    let next = world.root.path().join("next.json");
    write(&next, &after);
    let calls = world.root.path().join("calls");
    stub(
        &bin,
        "claude",
        &format!(
            "echo \"$HOME $*\" >> '{}'\n[ \"$2\" = uninstall ] && cp '{}' '{}'\nexit 0",
            calls.display(),
            next.display(),
            records.display()
        ),
    );
    let mut expected = tree(&world.home());
    expected.insert(records.clone(), after.into_bytes());

    let update = change(&plugins, "review-kit", PluginAction::Update);
    plugins.change(&installers, &update, &world.log()).unwrap();
    let uninstall = change(&plugins, "fstack", PluginAction::Uninstall);
    plugins
        .change(&installers, &uninstall, &world.log())
        .unwrap();

    let home = world.home();
    assert_eq!(
        fs::read_to_string(&calls)
            .unwrap()
            .lines()
            .collect::<Vec<_>>(),
        [
            format!(
                "{} plugin update review-kit@claude-plugins-official --scope user",
                home.display()
            ),
            format!(
                "{} plugin uninstall fstack@fedemas --scope user",
                home.display()
            ),
        ]
    );
    // Check 21: only what the installer wrote changed.
    assert_eq!(tree(&home), expected);
    world.refresh(&plugins, &["claude-code"]);
    let current = plugins.current().unwrap();
    assert!(current.plugin(&uninstall.plugin).is_none());
}

#[cfg(unix)]
#[test]
fn a_failing_installer_reports_its_last_line_of_error_output() {
    let world = World::new();
    let (plugins, installers, bin) = setup(&world);
    stub(
        &bin,
        "claude",
        "echo 'Uninstalling fstack' >&2\necho 'Error: plugin is in use' >&2\nexit 1",
    );
    let uninstall = change(&plugins, "fstack", PluginAction::Uninstall);
    let error = plugins
        .change(&installers, &uninstall, &world.log())
        .unwrap_err();
    assert_eq!(error.message, "Error: plugin is in use");
}

#[test]
fn a_missing_program_says_so_as_connect_does() {
    let world = World::new();
    let (plugins, installers, _) = setup(&world);
    let uninstall = change(&plugins, "fstack", PluginAction::Uninstall);
    let error = plugins
        .change(&installers, &uninstall, &world.log())
        .unwrap_err();
    assert_eq!(error.message, "claude not found.");
}

#[test]
fn a_plugin_the_last_read_does_not_list_runs_nothing() {
    let world = World::new();
    let (plugins, installers, _) = setup(&world);
    let gone = PluginChange {
        plugin: PluginId("gone@fedemas".into()),
        agent: PluginAgent::ClaudeCode,
        action: PluginAction::Uninstall,
        confirmed: None,
    };
    let error = plugins
        .change(&installers, &gone, &world.log())
        .unwrap_err();
    assert_eq!(error.message, "The plugin is no longer installed.");
}

#[cfg(unix)]
#[test]
fn an_agent_runs_one_plugin_command_at_a_time() {
    let world = World::new();
    let (plugins, installers, bin) = setup(&world);
    let (started, go) = (
        world.root.path().join("started"),
        world.root.path().join("go"),
    );
    stub(
        &bin,
        "claude",
        &format!(
            "touch '{}'\nwhile [ ! -f '{}' ]; do sleep 0.01; done\nexit 0",
            started.display(),
            go.display()
        ),
    );
    let update = change(&plugins, "review-kit", PluginAction::Update);
    let first = {
        let (plugins, installers, log) = (plugins.clone(), installers.clone(), world.log());
        thread::spawn(move || plugins.change(&installers, &update, &log))
    };
    while !started.exists() {
        thread::yield_now();
    }
    let uninstall = change(&plugins, "fstack", PluginAction::Uninstall);
    let refused = plugins
        .change(&installers, &uninstall, &world.log())
        .unwrap_err();
    assert_eq!(refused.category, ErrorCategory::Busy);
    write(&go, "");
    first.join().unwrap().unwrap();
    // Once the first ends, the agent takes the next command.
    plugins
        .change(&installers, &uninstall, &world.log())
        .unwrap();
}
