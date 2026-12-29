//! `mcp-smoke`: drives a `native-test` app on a temporary world through Rune's inspector MCP
//! adapter, as an agent does (ADR 0046): the tree, input (a click, a key by name, and typed text),
//! a wait, a capture, and a custom action on `test-controls`, then quits it through the inspector.

use crate::dev;
use anyhow::{Context as _, bail, ensure};
use serde_json::{Value, json};
use std::{
    ffi::OsString,
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
    process::{Child, ChildStdin, Command, ExitStatus, Stdio},
    sync::mpsc::{self, Receiver},
    thread,
    time::{Duration, Instant},
};

const RPC_TIMEOUT: Duration = Duration::from_secs(15);
const START_TIMEOUT: Duration = Duration::from_secs(30);
/// The onboarding smoke run walks every route the world has, each within 30 seconds.
const ONBOARD_TIMEOUT: Duration = Duration::from_secs(180);
/// What the smoke types: accents and CJK, which need font fallback.
const TYPED: &str = "Smoke café 日本語";

struct Guard(Child);

impl Drop for Guard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

struct Rpc {
    _adapter: Guard,
    input: ChildStdin,
    output: Receiver<Value>,
    next_id: u64,
}

impl Rpc {
    fn start(rune: &Path, socket: &Path) -> anyhow::Result<Self> {
        let mut adapter = Command::new(rune)
            .args(["inspect", "mcp", "--socket"])
            .arg(socket)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .context("Could not start `rune inspect mcp`")?;
        let input = adapter.stdin.take().context("The adapter has no stdin")?;
        let output = adapter.stdout.take().context("The adapter has no stdout")?;
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            for line in BufReader::new(output).lines() {
                let Ok(line) = line else { break };
                if let Ok(value) = serde_json::from_str(&line)
                    && tx.send(value).is_err()
                {
                    break;
                }
            }
        });
        Ok(Self {
            _adapter: Guard(adapter),
            input,
            output: rx,
            next_id: 1,
        })
    }

    /// Opens the session as Claude Code and Codex do: `initialize`, then `notifications/initialized`.
    fn initialize(&mut self) -> anyhow::Result<()> {
        let init = json!({"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"skillbinder-mcp-smoke","version":"1"}});
        self.request("initialize", init)?;
        self.send(&json!({"jsonrpc":"2.0","method":"notifications/initialized"}))
    }

    fn send(&mut self, message: &Value) -> anyhow::Result<()> {
        writeln!(self.input, "{message}").context("Could not write an MCP message")?;
        self.input.flush().context("Could not flush an MCP message")
    }

    fn request(&mut self, method: &str, params: Value) -> anyhow::Result<Value> {
        let id = self.next_id;
        self.next_id += 1;
        self.send(&json!({"jsonrpc":"2.0","id":id,"method":method,"params":params}))?;
        let deadline = Instant::now() + RPC_TIMEOUT;
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            let reply = self
                .output
                .recv_timeout(remaining)
                .with_context(|| format!("MCP {method} timed out"))?;
            if reply.get("id") != Some(&json!(id)) {
                continue;
            }
            if let Some(error) = reply.get("error") {
                bail!("MCP {method} failed: {error}");
            }
            return reply.get("result").cloned().context("MCP result missing");
        }
    }

    /// Calls `tool`; the adapter answers with the inspector's result, or its error, as JSON text.
    fn call(&mut self, tool: &str, arguments: Value) -> anyhow::Result<Result<Value, String>> {
        let result = self.request("tools/call", json!({"name":tool,"arguments":arguments}))?;
        let text = result
            .pointer("/content/0/text")
            .and_then(Value::as_str)
            .with_context(|| format!("{tool} returned no text"))?;
        if result.get("isError") == Some(&Value::Bool(true)) {
            return Ok(Err(text.to_owned()));
        }
        Ok(Ok(serde_json::from_str(text).with_context(|| {
            format!("{tool} returned invalid JSON")
        })?))
    }

    fn tool(&mut self, tool: &str, arguments: Value) -> anyhow::Result<Value> {
        self.call(tool, arguments)?
            .map_err(|error| anyhow::anyhow!("{tool} failed: {error}"))
    }

    fn input(&mut self, events: Value) -> anyhow::Result<()> {
        self.tool("rune_input", json!({ "events": events }))
            .map(drop)
    }

    fn wait(&mut self, condition: Value) -> anyhow::Result<()> {
        let mut arguments = condition.clone();
        arguments["timeout"] = json!(RPC_TIMEOUT.as_secs() - 1);
        self.tool("rune_wait", arguments)
            .with_context(|| format!("The window never matched {condition}"))
            .map(drop)
    }
}

pub(crate) fn run(mut args: impl Iterator<Item = OsString>) -> anyhow::Result<()> {
    let app = PathBuf::from(args.next().context("Missing native-test app binary")?);
    let rune = PathBuf::from(args.next().context("Missing rune binary")?);
    ensure!(args.next().is_none(), "Unexpected mcp-smoke argument");
    let world = tempfile::tempdir().context("Could not create a temporary world")?;
    if let Err(error) = smoke(&app, &rune, world.path()) {
        let kept = world.keep();
        return Err(error.context(format!(
            "The world and its log are kept at {}",
            kept.display()
        )));
    }
    println!("MCP_SMOKE_OK: tree, input, wait, snap, a custom action, and quit");
    Ok(())
}

fn smoke(app: &Path, rune: &Path, world: &Path) -> anyhow::Result<()> {
    let data = world.join("data");
    onboard(app, world)?;
    let mut app = Guard(
        Command::new(app)
            .arg("--mcp")
            .arg("--data-dir")
            .arg(&data)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .context("Could not start the native-test app")?,
    );
    let socket = dev::inspector_socket(world)?;
    let mut rpc = Rpc::start(rune, &socket)?;
    rpc.initialize()?;
    let tools = rpc.request("tools/list", json!({}))?;
    for tool in [
        "rune_tree",
        "rune_input",
        "rune_wait",
        "rune_snap",
        "rune_action",
    ] {
        let listed = tools["tools"].as_array().into_iter().flatten();
        ensure!(
            listed.into_iter().any(|listed| listed["name"] == tool),
            "The adapter lists no {tool}"
        );
    }
    let deadline = Instant::now() + START_TIMEOUT;
    while let Err(error) = rpc.call("rune_wait", json!({"key":"skill-list-search","timeout":1}))? {
        ensure!(
            app.0.try_wait()?.is_none(),
            "The app exited before its inspector answered"
        );
        ensure!(
            Instant::now() < deadline,
            "Library never showed through the inspector: {error}"
        );
        thread::sleep(Duration::from_millis(200));
    }
    exercise(&mut rpc, world)?;
    quit(rune, &socket, &mut app)
}

/// Finishes onboarding with the smoke run, as CI does for its world.
fn onboard(app: &Path, world: &Path) -> anyhow::Result<()> {
    let log = world.join("onboarding.log");
    let mut smoke = Guard(
        Command::new(app)
            .args(["--smoke-test", "--data-dir"])
            .arg(world.join("data"))
            .stdin(Stdio::null())
            .stdout(std::fs::File::create(&log)?)
            .stderr(Stdio::null())
            .spawn()
            .context("Could not run the smoke test to finish onboarding")?,
    );
    let status = exited(&mut smoke, ONBOARD_TIMEOUT, "The smoke test kept running")?;
    let stdout = std::fs::read_to_string(&log)?;
    ensure!(
        status.success() && stdout.contains("NATIVE_SMOKE_OK"),
        "The smoke test could not finish onboarding: {stdout}"
    );
    Ok(())
}

fn exercise(rpc: &mut Rpc, world: &Path) -> anyhow::Result<()> {
    let tree = rpc.tool("rune_tree", json!({}))?;
    ensure!(
        element(&tree, "test-controls").is_some(),
        "The tree lists no test-controls"
    );
    rpc.input(json!([{"type":"click","key":"nav-sync"}]))?;
    rpc.wait(json!({"key":"sync-setup"}))?;
    rpc.input(json!([{"type":"click","key":"nav-library"}]))?;
    rpc.wait(json!({"key":"skill-list-search"}))?;
    rpc.input(json!([{"type":"click","key":"skill-list-search"},{"type":"type","text":TYPED}]))?;
    rpc.wait(json!({"text":"No skills match"}))?;
    ensure!(
        search(&rpc.tool("rune_tree", json!({}))?) == Some((TYPED, true)),
        "The search does not show the typed text with focus"
    );
    rpc.input(json!([{"type":"key","name":"Escape"}]))?;
    settle(rpc, "Escape left focus in the search", |tree| {
        search(tree) == Some((TYPED, false))
    })?;
    let capture = world.join("library.png");
    rpc.tool("rune_snap", json!({ "path": capture }))?;
    let png = std::fs::read(&capture).context("The capture was not written")?;
    ensure!(png.starts_with(b"\x89PNG"), "The capture is not a PNG");
    hold_toast(rpc)?;
    settle(rpc, "hold-toast did not hold the toast", |tree| {
        element(tree, "test-controls").and_then(|controls| controls["description"].as_str())
            == Some("strip released, toast held")
    })
}

/// Runs `test-controls`' `hold-toast`. An action names the tree's revision, so on a screen that
/// changed since it is refused as stale; it reads the tree again and retries once. Unlike
/// the inputs here, it waits for no new frame: the action changes only a description, and on
/// Windows and Wayland Rune presents no frame whose pixels are the ones shown.
fn hold_toast(rpc: &mut Rpc) -> anyhow::Result<()> {
    let mut attempts = 0;
    loop {
        let revision = rpc.tool("rune_tree", json!({}))?["revision"].clone();
        let action = json!({"revision":revision,"key":"test-controls","action":"custom","customId":"hold-toast","awaitFrame":false});
        match rpc.call("rune_action", action)? {
            Ok(_) => return Ok(()),
            Err(error) if error.contains("stale") && attempts == 0 => attempts += 1,
            Err(error) => bail!("hold-toast failed: {error}"),
        }
    }
}

/// Reads the tree until `ready` holds of it.
fn settle(rpc: &mut Rpc, what: &str, ready: impl Fn(&Value) -> bool) -> anyhow::Result<()> {
    let deadline = Instant::now() + RPC_TIMEOUT;
    loop {
        if ready(&rpc.tool("rune_tree", json!({}))?) {
            return Ok(());
        }
        ensure!(Instant::now() < deadline, "{what}");
        thread::sleep(Duration::from_millis(100));
    }
}

/// The adapter has no quit tool, so the smoke quits through the `rune inspect` command.
fn quit(rune: &Path, socket: &Path, app: &mut Guard) -> anyhow::Result<()> {
    let status = Command::new(rune)
        .args(["inspect", "--socket"])
        .arg(socket)
        .args(["call", "quit", r#"{"confirm":true}"#])
        .stdout(Stdio::null())
        .status()
        .context("Could not run `rune inspect call quit`")?;
    ensure!(status.success(), "The inspector refused to quit the app");
    let status = exited(app, START_TIMEOUT, "The app kept running after quit")?;
    ensure!(status.success(), "The app quit unsuccessfully: {status}");
    Ok(())
}

/// Waits up to `within` for `process` to exit; `what` says what went wrong when it doesn't.
fn exited(process: &mut Guard, within: Duration, what: &str) -> anyhow::Result<ExitStatus> {
    let deadline = Instant::now() + within;
    loop {
        if let Some(status) = process.0.try_wait()? {
            return Ok(status);
        }
        ensure!(Instant::now() < deadline, "{what}");
        thread::sleep(Duration::from_millis(150));
    }
}

fn element<'a>(tree: &'a Value, key: &str) -> Option<&'a Value> {
    let elements = tree.pointer("/tree/elements")?.as_array()?;
    elements.iter().find(|element| element["key"] == key)
}

/// The search field's text and whether it has focus.
fn search(tree: &Value) -> Option<(&str, bool)> {
    let elements = tree.pointer("/tree/elements")?.as_array()?;
    let field = elements.iter().find(|element| {
        element["path"]
            .as_str()
            .is_some_and(|path| path.contains("/skill-list-search/"))
            && element["text"].is_string()
    })?;
    Some((field["text"].as_str()?, field["focused"] == true))
}
