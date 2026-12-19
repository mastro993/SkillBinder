# Native checks run on Rune's headless runtime, an in-app smoke test, and Rune's inspector

On GPUI the app is checked three ways: test-window tests, a `--smoke-test` run that prints `NATIVE_SMOKE_OK`, and the `gpui-mcp` bridge, through which agents drive a development world (ADR 0029) with about seventy MCP tools, including `execute_app_command` for the test commands `holds`, `add_workspace`, and `gallery`. All of it is behind the non-default `native-test` feature, because AGENTS.md allows no production debug server. The fork goes with GPUI (ADR 0043), so each of the three needs a home on Rune. Rune paths below are in `github.com/anomalyco/rune` at revision `9e87603527d5`.

**Four layers, kept distinct when recording verification.**

1. **Headless runtime tests, in `cargo test`.** A test builds the real `App<State>` with fake services and calls `App::headless_runtime` (`crates/rune-host/src/app/headless.rs:25`): no window, no GPU, a virtual clock. It drives by key or by role and name with `click` and `click_by_role` (`crates/rune-runtime/src/runtime/api/elements.rs:87,167`), `key` (`runtime/input/keys/focused.rs:166`), and `paste` (`runtime/input/api.rs:320`), and asserts on `rt.state` and on what `find_all_by_role` returns (`elements.rs:100`). These replace the test-window tests in `crates/design` and `crates/ui`, and run on all three systems in the workspace tests. They prove behavior and the accessibility tree, not native rendering.
2. **The smoke test, in the real window.** `--smoke-test` keeps its contract: exit 0 after printing `NATIVE_SMOKE_OK`, or fail. Its steps run on a thread of their own: each acts through `AppHandle::update` and asserts the last presented frame through `Tx::read_elements` (`crates/rune-el/src/el/tx/elements.rs:65`), reading it again until the assertion holds or the step times out; after the last step the app quits, and its quit hook prints the line once the engine has drained. Driving the steps from `App::on_frame_drawn` (`crates/rune-host/src/app/observability.rs:82`), as first planned, stalls on a step that changes nothing, such as Return in a dialog that refuses it, because such a step draws no frame to report. A Rune diagnostic of severity error or fatal (ADR 0048) fails the run. The steps come from an exhaustive `match` over `Route`, one per variant, so a new route fails to compile until it has a step, and a step fails when its route shows the unported view (ADR 0044). They keep today's assertions: Unicode text, input focus, modal focus capture and restoration, and the refusal of implicit confirmation from Enter. Host errors that describe the display, input, or driver, such as Xvfb without a pointer device or nested Weston without GL, are printed as today and fail nothing; only an error or fatal Rune diagnostic or a failed assertion does. While pages are being ported, `native.yml` on the branch passes `--allow-unported`, a `native-test` flag that skips unported routes and prints their names; the cut-over unit deletes it. This proves a native window, the GPU path, and the fonts on each system.
3. **The inspector, for agents and people.** `apps/desktop`'s `native-test` feature enables `rune/tooling`. With `--mcp`, such a build passes `--inspect-socket <path> --inspect-background` to Rune through `App::args` (`crates/rune-host/src/app/run.rs:223`). The path is derived from the world's data folder by the rule the command socket already uses (`crates/proto/src/command_line.rs:36-62`), so it fits `sun_path`. Agents drive it with the `rune inspect --socket <path>` command or its MCP adapter, `rune inspect mcp --socket <path>` (`crates/rune-cli/src/inspect/parse.rs:106`). The adapter takes one socket, so `.mcp.json` starts it through `cargo run -q -p xtask -- inspect-mcp`, which derives the default world's socket path as the app does and runs the adapter on it, in place of `gpui-mcp`; `xtask dev` prints each world's path, and an agent driving another world, or two at once, passes `--socket <path>` to `rune inspect` per command. A `native-test` build also forwards its own `--playground <story>` and `--snap <path>` arguments into that vector, so one story's capture (ADR 0045) works there and in no other build. `--inspect-background` shows the window without activating it (`crates/rune-devtools/src/tooling/inspect_socket.rs:291`), which is what `GPUI_MCP_BACKGROUND=1` did.
4. **The interaction checklist, by a person or an agent on the inspector.** Physical input that none of the layers above presses, such as a native folder picker, an installer's password prompt, or IME composition, is checked through `docs/native-gate/interaction-checklist.md` on each system and recorded as evidence. Cut-over needs it on the Rune build on all three (ADR 0044).

**Test commands without an app-command tool.** The adapter has ten tools and none runs an app command (`crates/rune-cli/src/inspect_mcp/catalog.rs:131-200`).

- `holds`: a `native-test` build adds one keyed element, `test-controls`, whose custom accessibility actions are the holds, declared with `El::a11y_action(id, label, handler)` (`crates/rune-el/src/el/a11y/actions.rs:78`). The inspector's `action` call runs one with `action: "custom"` and its `customId`. The element does not exist in other builds.
- `add_workspace`: no test command. `skillbinder workspace add <folder>` on the world's command socket is the same change (`Change::AddWorkspace`, `crates/proto/src/command_line/request.rs:221`).
- `gallery`: the playground (ADR 0045).

**Nothing listens in a normal build.** The app always calls `App::args` with a vector it builds itself: empty, or under `native-test` the inspector, playground, and snapshot flags it was given. Rune therefore never reads the process arguments or `RUNE_INSPECT_SOCKET` (`crates/rune-devtools/src/tooling/args.rs:301-330`).

| Need | gpui-mcp | Rune |
| --- | --- | --- |
| Tree, find, bounds | `get_ui_tree`, `find_elements` | `tree`, `tree.diff`, `find` |
| Click, keys, text | element and pointer tools | `action`, `input` (click, key, type) |
| Wait | `wait_for_element` | `wait` (key, text, idle) |
| Capture | `screenshot*` | `snap`, `capture.save` |
| Record video | `start_video_recording` | `record.start`, `record.stop` in the protocol, not in the MCP adapter |
| App commands | `execute_app_command` | custom accessibility actions |
| Several apps | `list_apps`, `select_app` | one socket per world, chosen by path |
| Logs | `get_logs` | the world's log file (ADR 0031) |

The protocol's methods are at `crates/rune-devtools/src/tooling/inspect_socket/protocol.rs:392-409`.

**Observed** in a prototype on macOS arm64. Four headless tests, one of which waits for a tokio task to land, compiled in 3.7 s incrementally and ran in 1.3 s. The smoke steps on `on_frame_drawn` asserted two frames, printed the line, quit, and drained. With the inspector: the socket was created with mode 0600; `hello` reported `rune-inspect` v2 and `backgroundLocked: true`; `tree` listed keys, roles, names, bounds, and custom actions; a custom action ran; `input`, `wait`, `snap`, and `a11y-audit` worked; the MCP adapter listed its ten tools and drove a dialog. Gating: a debug build that passes an empty `App::args` ignored `RUNE_INSPECT_SOCKET`; a debug build that lets Rune read the process arguments and environment did listen; a release build without `rune/tooling` ignored both the flag and the variable. What differed from the documentation or from expectation: `action` is refused with "stale tree revision" when the tree changed since it was read, so a step on a changing screen uses `input`; a key event's field is `name`, not `key`; `snap` refuses to overwrite a file; `quit` needs `confirm: true`. Build times: a cold debug build of the prototype took 62 s with 85 packages in its lockfile, against 924 in SkillBinder's today; enabling `rune/tooling` rebuilt in 50 s.

## Considered Options

- Porting the `gpui-mcp` bridge to Rune was rejected. It is a fork to own, and Rune ships the inspector, its command, and the adapter at the same revision as the library.
- A project-owned test socket with its own protocol was rejected. It is the production debug server AGENTS.md forbids unless it is feature-gated, and then it duplicates the inspector.
- Sending test commands through the `skillbinder` command socket was rejected. That socket is the product's interface (ADR 0022), and a `hold` request would exist in release builds.
- Letting Rune parse the process arguments was rejected, as observed: a debug build would then open the inspector for anyone who sets one environment variable.
- Driving the smoke test from outside through the inspector was rejected. CI would need the `rune` command built on three systems, and a failure could not tell an inspector fault from an app fault.
- Pixel goldens in `cargo test`, using `capture_subtree_pixels` (`crates/rune-runtime/src/runtime/subtree_capture.rs:276`), were rejected as the default. Captures differ across systems and fonts; they stay evidence a person looks at.

## Consequences

- Contributors install the `rune` command from the pinned revision, as they installed `gpui-mcp`. `xtask mcp-smoke` checks the adapter against a world as it checks the bridge today.
- The `skillbinder-dev` skill, `.mcp.json`, `docs/native-gate/checks.md`, and `docs/architecture/native.md` are rewritten in the first unit (ADR 0044).
- Every interactive element needs a stable key or an accessible name, since both tests and the inspector find elements that way.
- Rune pins Rust 1.99.1; the prototype built on 1.100.0 with warnings only.
- Not run: the inspector's Windows named pipe, and any of this on Windows or Linux.
