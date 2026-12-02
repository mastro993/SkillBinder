//! The agents' own programs, which Connect (ADR 0026) and plugin commands (ADR 0034) run: found
//! on the environment's `PATH`, then in the agents' usual install locations, and run in the home,
//! as that home's user.

use super::{Stopped, directories, run};
use crate::{places::Places, shutdown::Shutdown};
use skillbinder_proto::{AppError, AppResult, ErrorCategory};
use std::{
    ffi::OsStr,
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

/// The agents' programs, as this app finds them.
#[derive(Clone)]
pub(crate) struct Installers {
    pub(crate) places: Places,
    /// Where programs are looked for, in order; also the `PATH` they run with, before the
    /// system's folders, so a script such as an npm install finds `node`.
    directories: Vec<PathBuf>,
    shutdown: Shutdown,
}

impl Installers {
    /// Looks for programs on the environment's `PATH` and in the agents' usual install locations.
    pub(crate) fn new(places: Places, shutdown: Shutdown) -> Self {
        let path = places.get("PATH").map(OsStr::new);
        let directories = directories(path, install_folders(&places));
        Self {
            places,
            directories,
            shutdown,
        }
    }

    /// Looks for programs in `directories` only.
    #[cfg(test)]
    pub(crate) fn at(places: Places, directories: Vec<PathBuf>, shutdown: Shutdown) -> Self {
        Self {
            places,
            directories,
            shutdown,
        }
    }

    /// Runs `tool` with `args`, returning its error output, where a program that exits 0 when
    /// it fails says why. A missing program is `{tool} not found.`; a failure is the program's
    /// last line of error output, its whole output logged under the error's id.
    pub(crate) fn run_tool(
        &self,
        tool: &str,
        args: &[impl AsRef<OsStr>],
        timeout: Duration,
    ) -> AppResult<String> {
        let program = self
            .find(tool)
            .ok_or_else(|| AppError::not_found(format!("{tool} not found.")))?;
        self.run(&program, args, timeout).map_err(|failure| {
            let line = failure.lines().last().unwrap_or_default().trim().to_owned();
            AppError::new(
                ErrorCategory::Storage,
                if line.is_empty() {
                    format!("{tool} failed.")
                } else {
                    line
                },
                "Try again. See logs for details.",
            )
            .because(format_args!("{tool} failed: {failure}"))
        })
    }

    /// The first `tool` in the search directories, not resolved, so a script's own folder stays
    /// the one it was found in.
    pub(crate) fn find(&self, tool: &str) -> Option<PathBuf> {
        let names: Vec<String> = if cfg!(windows) {
            vec![format!("{tool}.exe"), format!("{tool}.cmd")]
        } else {
            vec![tool.to_owned()]
        };
        self.directories.iter().find_map(|directory| {
            names
                .iter()
                .map(|name| directory.join(name))
                .find(|candidate| candidate.is_file())
        })
    }

    /// Runs `program` in the home, as that home's user, returning its error output; a failure is
    /// its error output, else its output, else what stopped it.
    pub(crate) fn run(
        &self,
        program: &Path,
        args: &[impl AsRef<OsStr>],
        timeout: Duration,
    ) -> Result<String, String> {
        let home = &self.places.home;
        let mut command = Command::new(program);
        command.args(args).current_dir(home).env("HOME", home);
        if cfg!(windows) {
            command.env("USERPROFILE", home);
        }
        // The system's own folders come last, so a script's `#!/usr/bin/env bash` runs even when
        // the app's PATH is empty.
        let system = if cfg!(windows) {
            &[][..]
        } else {
            &["/usr/bin", "/bin", "/usr/sbin", "/sbin"][..]
        };
        let path = self.directories.iter().map(PathBuf::as_path);
        if let Ok(path) = std::env::join_paths(path.chain(system.iter().map(Path::new))) {
            command.env("PATH", path);
        }
        let output = run(&mut command, timeout, Some(&self.shutdown)).map_err(|stopped| {
            let tool = program.file_stem().unwrap_or_default().to_string_lossy();
            match stopped {
                Stopped::Start => format!("{tool} could not start."),
                Stopped::TimedOut | Stopped::OutputTimedOut => {
                    format!("{tool} took too long. Try again.")
                }
                Stopped::Cancelled => "SkillBinder is shutting down.".to_owned(),
                Stopped::Pipes | Stopped::Wait | Stopped::Unreadable => format!("{tool} failed."),
            }
        })?;
        let said = |bytes: &[u8]| String::from_utf8_lossy(bytes).trim().to_owned();
        let error = said(&output.stderr);
        if output.status.success() {
            return Ok(error);
        }
        Err(if error.is_empty() {
            said(&output.stdout)
        } else {
            error
        })
    }
}

/// Where the agents' programs are installed besides the PATH: the native installers' and npm's
/// folders, and VS Code's own `bin`, whose `code` the user may never have added to the PATH.
fn install_folders(places: &Places) -> Vec<PathBuf> {
    let home = &places.home;
    let mut folders = vec![home.join(".local").join("bin")];
    if cfg!(windows) {
        folders.extend(places.variable("APPDATA").map(|data| data.join("npm")));
        folders.extend(
            places
                .variable("LOCALAPPDATA")
                .map(|data| data.join("Programs").join("Microsoft VS Code").join("bin")),
        );
    } else {
        folders.push(home.join(".claude").join("local"));
    }
    if cfg!(target_os = "macos") {
        let bundle = "Visual Studio Code.app/Contents/Resources/app/bin";
        folders.push(Path::new("/Applications").join(bundle));
        folders.push(home.join("Applications").join(bundle));
    }
    folders
}
