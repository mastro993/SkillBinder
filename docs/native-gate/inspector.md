# Rune's inspector

A `native-test` build opens Rune's inspector so agents and people can drive the real app on an isolated data folder (ADR 0046). The [prerequisites and checks](checks.md) cover the isolated startup, the renderer smoke, and development worlds.

## Open Rune's inspector

With `--mcp`, a `native-test` build passes Rune `--inspect-socket <path> --inspect-background`: the window opens without taking focus, and Rune's inspector listens on a socket only the account can open (mode 0600). The path is derived from the data folder as the command socket's is: `<data>/inspect.sock`, or, when that is too long for a socket, a file named after the folder in the temporary folder (`$XDG_RUNTIME_DIR` on Linux), and a named pipe on Windows. The app prints it on stderr as `Inspector: rune inspect --socket <path>`. `--mcp` conflicts with `--smoke-test`, and an ordinary build refuses it, so no release build opens an inspector.

```sh
cargo run -p skillbinder --features native-test --locked -- \
  --mcp --data-dir /tmp/skillbinder-mcp-fixture
```

`xtask dev <name> -- --mcp` prints the same line for its world before it launches. Drive the app with the `rune` command from the pinned Rune revision; install it once with `cargo install --git https://github.com/anomalyco/rune --rev <the workspace's Rune revision> --locked rune-cli`. Each call names the socket, so one agent can drive several worlds:

```sh
rune inspect --socket <path> tree
rune inspect --socket <path> input '[{"type":"click","key":"nav-sync"}]'
rune inspect --socket <path> wait --text "Sync your library between computers"
rune inspect --socket <path> snap /tmp/library.png
rune inspect --socket <path> call quit '{"confirm":true}'
```

`.mcp.json` and `.codex/config.toml` start the same tools as the `skillbinder-inspector` MCP server: `cargo run -q -p xtask --locked -- inspect-mcp [--world <name>]` derives the world's socket path as the app does (the `default` world unless named) and runs `rune inspect mcp --socket <path>` on it; `.codex/config.toml` passes it `XDG_RUNTIME_DIR`, which Codex otherwise withholds from servers. A client starts it before any world runs, so it says on stderr how to start the world; the adapter connects on each call, so its tools answer once the world runs. It has ten tools (`rune_windows`, `rune_tree`, `rune_tree_diff`, `rune_action`, `rune_input`, `rune_wait`, `rune_clock`, `rune_snap`, `rune_capture_save`, `rune_a11y_audit`) and none quits the app, so quit with `call quit` above.

- `action` names the tree revision it read, and any frame since, even one a `snap` drew, refuses it as a stale tree revision; read the tree right before it, or use `input`, which presses keyed elements without one.
- A window in the background (`"offscreen": true` in a reply) draws when a call asks, so after a change from outside the window, such as the command line, `wait` for the text or key you expect before reading `tree`.
- A key event takes its name, `{"type":"key","name":"Escape"}`; typing is `{"type":"type","text":"…"}`.
- `snap` refuses to overwrite a file, and `quit` needs `confirm: true`.
- `wait` matches visible text or a key, not an accessible description.
- With the inspector open, Rune never shows the system's file and folder pickers: Add workspace and Choose Image… wait until `input` answers them with `{"type":"file-dialog","path":"<absolute path>"}` or `{"type":"file-dialog-cancel"}`. Launch without `--mcp` to check the system's own panel.
- Send typing and the key that confirms it in separate `input` calls; in one batch a name field can save only its first character.

A `native-test` build adds one keyed element, `test-controls`, on every page. Its custom accessibility actions hold a state real timing passes too fast to catch, as [activation progress](../features/native/activation-progress.md#native-test-controls) describes: `hold-strip`, `release-strip`, `hold-toast`, and `release-toast`. Run one with the tree's revision, `rune inspect --socket <path> action --revision <n> --key test-controls --action custom --custom-id hold-toast` (the MCP tool takes `"action":"custom","customId":"hold-toast"`); the element's description then says what is held, as `strip released, toast held`. On Windows and Wayland add `--no-await-frame` (`"awaitFrame":false`): Rune presents no frame there whose pixels are the ones shown, and the action changes only the description, so the call would otherwise time out waiting for one.

A new world opens on onboarding. Walk it through the inspector, or skip it once with `xtask dev <name> -- --smoke-test`, which imports nothing. Then fill the library with `skillbinder import --all --replace` on the world's command socket (the synthetic world holds one skill in two agents, so a plain `--all` stops to ask). `skillbinder workspace add <folder>` adds workspaces; the projects folder `xtask dev` prints adds the world's two.

`cargo run -p xtask --locked -- mcp-smoke <native-test app> <rune>` checks the adapter against a build. It onboards a temporary world that way, launches the app on it with `--mcp`, and through `rune inspect mcp` reads the tree, clicks to Sync and back, types Unicode text into Library's search, presses Escape, waits for each result, captures the window, and runs `hold-toast`; then it quits the app through the inspector and prints `MCP_SMOKE_OK`. The `Native builds` workflow runs it on macOS ARM64, Windows, and Linux X11, with the `rune` command built from the pinned revision. Inspector automation proves native rendered interaction, not visual parity or packaged-app behavior.

## Capture a story

A `native-test` build mounts the design system's playground (ADR 0045): ⌘⇧D (Ctrl+Shift+D elsewhere) opens it over the app, and `--playground ["<story>"]` opens it at launch. With `--snap <path>`, Rune renders that story with no window, writes the PNG, and exits:

```sh
cargo run -p skillbinder --features native-test --locked -- \
  --data-dir "$(mktemp -d)" --playground "Tokens/Type" --snap /tmp/type.png
```

Give a capture a data folder of its own: on a running world's, the launch only hands off to that app, and a capture exits without the quit that drains the engine. The design crate's README lists the stories.
