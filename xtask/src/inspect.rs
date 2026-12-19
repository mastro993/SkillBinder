//! `inspect-mcp`: Rune's inspector MCP adapter on a development world's socket, which `.mcp.json`
//! starts (ADR 0046). The adapter speaks JSON-RPC on stdout, so this writes nothing there.

use crate::dev;
use crate::manifests::{RUNE_GIT, RUNE_REV};
use anyhow::{Context as _, bail};
use std::{
    ffi::OsString,
    io::ErrorKind,
    path::Path,
    process::{Command, ExitStatus},
};

const USAGE: &str = "Usage: cargo run -q -p xtask -- inspect-mcp [--world <name>]";

pub(crate) fn run(root: &Path, args: impl IntoIterator<Item = OsString>) -> anyhow::Result<()> {
    let name = parse(args)?;
    let socket = dev::inspector_socket(&dev::world(root, &name))?;
    // A client starts its servers before an agent launches a world, and the adapter connects
    // on each call, so its tools answer once the world runs.
    if !socket.exists() {
        eprintln!(
            "Nothing listens on {} yet; start the {name} world with `cargo run -p xtask -- dev {name} -- --mcp`.",
            socket.display()
        );
    }
    let status = adapter(&socket)?;
    if !status.success() {
        std::process::exit(status.code().unwrap_or(1));
    }
    Ok(())
}

fn parse(args: impl IntoIterator<Item = OsString>) -> anyhow::Result<String> {
    let args: Vec<OsString> = args.into_iter().collect();
    match args.as_slice() {
        [] => Ok("default".to_owned()),
        [flag, name] if flag == "--world" => {
            let name = name.to_str().map(str::to_owned);
            dev::checked(name.with_context(|| format!("A world's name is UTF-8\n{USAGE}"))?)
        }
        _ => bail!("{USAGE}"),
    }
}

/// Runs `rune inspect mcp` on `socket` with this process's stdin, stdout, and stderr.
fn adapter(socket: &Path) -> anyhow::Result<ExitStatus> {
    let status = Command::new("rune")
        .args(["inspect", "mcp", "--socket"])
        .arg(socket)
        .status();
    match status {
        Err(error) if error.kind() == ErrorKind::NotFound => bail!(
            "No `rune` command on PATH; install the pinned one with `cargo install --git {RUNE_GIT} --rev {RUNE_REV} --locked rune-cli`."
        ),
        status => status.context("Could not run `rune inspect mcp`"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(args: &[&str]) -> anyhow::Result<String> {
        parse(args.iter().map(OsString::from))
    }

    #[test]
    fn drives_the_default_world_unless_named() -> anyhow::Result<()> {
        assert_eq!(parsed(&[])?, "default");
        assert_eq!(parsed(&["--world", "second"])?, "second");
        for args in [
            &["second"][..],
            &["--world"],
            &["--world", "a", "b"],
            &["--world", "../a"],
        ] {
            assert!(parsed(args).is_err(), "{args:?}");
        }
        Ok(())
    }
}
