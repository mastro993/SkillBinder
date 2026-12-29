//! Cursor's MCP install link: the server's name and its `mcp.json` entry as base64 JSON, which
//! Cursor shows the user to accept (<https://cursor.com/docs/mcp/install-links>). The engine opens
//! it with the system's own opener, since the interface's toolkit opens only web and mail links.

use skillbinder_proto::{AppError, AppResult, ErrorCategory};
use std::{
    path::Path,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

/// How long the system's opener may take to say that no app opens the link.
const ANSWER: Duration = Duration::from_secs(5);

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// The link that asks Cursor to add `name`, running `command mcp`.
pub(super) fn cursor(name: &str, command: &Path) -> String {
    let server = serde_json::json!({ "command": command.to_string_lossy(), "args": ["mcp"] });
    let query = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("name", name)
        .append_pair("config", &base64(server.to_string().as_bytes()))
        .finish();
    format!("cursor://anysphere.cursor-deeplink/mcp/install?{query}")
}

/// Standard base64 with padding.
pub(super) fn base64(bytes: &[u8]) -> String {
    let mut encoded = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let [a, b, c] = [0, 1, 2].map(|index| chunk.get(index).copied().unwrap_or(0));
        let bits = u32::from(a) << 16 | u32::from(b) << 8 | u32::from(c);
        for (position, shift) in [18, 12, 6, 0].into_iter().enumerate() {
            if position <= chunk.len() {
                encoded.push(char::from(ALPHABET[(bits >> shift & 0x3f) as usize]));
            } else {
                encoded.push('=');
            }
        }
    }
    encoded
}

/// Opens Cursor's install `link` in Cursor, which then asks the user.
pub(crate) fn open(link: &str) -> AppResult<()> {
    let mut opener = opener();
    opener.arg(link);
    started(opener, ANSWER).map_err(|cause| {
        AppError::new(
            ErrorCategory::NotFound,
            "Couldn't open Cursor's install link.",
            "Open Cursor once, then try again.",
        )
        .because(format_args!("opening Cursor's install link: {cause}"))
    })
}

/// The system's program that opens a link in the app registered for its scheme.
#[cfg(target_os = "macos")]
fn opener() -> Command {
    Command::new("/usr/bin/open")
}

/// The system's program that opens a link in the app registered for its scheme.
#[cfg(windows)]
fn opener() -> Command {
    let root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
    let mut opener = Command::new(Path::new(&root).join(r"System32\rundll32.exe"));
    opener.arg("url.dll,FileProtocolHandler");
    opener
}

/// The system's program that opens a link in the app registered for its scheme.
#[cfg(not(any(target_os = "macos", windows)))]
fn opener() -> Command {
    Command::new("xdg-open")
}

/// Starts `opener` and waits up to `answer` for it to fail. One still running then has opened the
/// app and stays with it. The app may inherit its output, so nothing reads that.
fn started(mut opener: Command, answer: Duration) -> Result<(), String> {
    let mut child = opener
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| error.to_string())?;
    let start = Instant::now();
    while start.elapsed() < answer {
        match child.try_wait().map_err(|error| error.to_string())? {
            Some(status) if status.success() => return Ok(()),
            Some(status) => return Err(status.to_string()),
            None => thread::sleep(Duration::from_millis(20)),
        }
    }
    Ok(())
}

#[cfg(all(test, unix))]
mod tests {
    use super::{Command, Duration, started};

    #[test]
    fn an_opener_that_fails_is_refused_and_one_that_stays_with_its_app_is_not() {
        let shell = |script: &str| {
            let mut opener = Command::new("/bin/sh");
            opener.args(["-c", script]);
            opener
        };
        let long = Duration::from_secs(10);
        assert_eq!(started(shell("exit 0"), long), Ok(()));
        assert!(started(shell("exit 3"), long).is_err_and(|cause| cause.contains('3')));
        assert!(started(Command::new("/nowhere/xdg-open"), long).is_err());
        assert_eq!(started(shell("sleep 1"), Duration::from_millis(50)), Ok(()));
    }
}
