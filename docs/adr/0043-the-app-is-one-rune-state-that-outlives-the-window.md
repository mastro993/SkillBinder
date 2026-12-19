# The app is one Rune state that outlives the window, fed from the client's tokio runtime

Partly supersedes ADR 0021: what the window refuses is a field of the app's one state, not a GPUI global, and a menu bar action runs against that state whether or not a window is open.

The desktop app moves from GPUI, GPUI Kit, and the `gpui-mcp` fork to Rune (`github.com/anomalyco/rune`). Rune paths below are in that repository at revision `9e87603527d5`. On GPUI the app's state is spread over a window-owned `NativeView` entity (`crates/ui/src/native_view.rs`), nine `Entity<InputState>`, and a `Gate` global that exists because the menu bar menu must read running work while no window is open (ADR 0021). Rune has no entities and no globals: an app is one state type `S`, a `fn view(&S, &mut Cx<S>) -> El`, and handlers `|s: &mut S, tx: &mut Tx|`. The client keeps publishing `watch::Sender<Arc<AppSnapshot>>` on the tokio runtime that `apps/desktop` owns, and that does not change.

**One state, with the window's part inside it.** `crates/ui` owns `State`, built once by `apps/desktop` and alive from launch to quit, whether or not a window shows. What belongs to one showing of the window lives in `window`, created when the window opens and dropped when it closes, so a window opened again starts on Library with no dialog, strip, or toast (menu bar spec A6), as it does today because `NativeView` dies with its window:

```rust
pub struct State {
    svc: Services,              // AppHandle<State>, tokio Handle, Client, watch::Receiver
    snapshot: Arc<AppSnapshot>, // replaced only in `poll`
    gate: Gate,                 // change, busy, commands: today's fields
    tray: TrayState,            // the last drawn TrayMenu and the handle (ADR 0047)
    window: Option<WindowState>,
}

pub struct WindowState {
    nav: Nav,                   // Route and history, starting on Library
    pages: Pages,               // per page: filter, selection, text
    dialog: DialogState,        // at most one open flow
    strip: Option<Strip>,       // the progress strip this window shows
    toasts: Toasts,
}
```

Rune's hooks are `fn` pointers (`AppSpec` at `crates/rune-host/src/app/spec.rs:9-51`), so they capture nothing: the services have to live in `State`. The state is built with `AppSpec::without_init` (`spec.rs:85`), `App::new`, `App::handle`, then `App::with_state` (`run.rs:216`). `Gate` becomes a plain field, so the window and the menu read the same value with no global.

**Two ways in, by kind of data.**

- The snapshot is a level: only the newest matters. `setup` (`spec.rs:36`) spawns one tokio task that awaits `changed()` and calls the `Waker` (`crates/rune-core/src/lib.rs:151`); `poll` (`spec.rs:46`) borrows the receiver and replaces `State::snapshot` when the `Arc` differs. `poll` is also the one place that derives what follows a change: the tray menu (ADR 0047) and anything keyed on the snapshot.
- An operation's result is an event: each one must land, in order. A handler clones what it needs and spawns the client call on the tokio runtime; the task ends with `AppHandle::update` (`crates/rune-host/src/app/handle.rs:260`), whose closure runs on the UI thread, in call order, even with no window.

**Flows stay enums.** `DialogState` stays one enum with one variant per flow, as today (`crates/ui/src/native_view.rs`), drawn by one `match`. GPUI cancelled a flow's work by dropping its `Task`; Rune has no such drop, so a variant that awaits work holds a `rune::machine::Attempt` issued by a `Seq` (`crates/rune-core/src/machine.rs:53,57`), the landing closure carries it back, and a result whose attempt the state no longer holds changes nothing. That replaces `dialogs_opened` and the stored `Task` fields.

**Commands keep their shape.** The command socket's app side (`crates/ui/src/commands`, ADR 0022) stays async functions on tokio. Where they took `&mut AsyncApp`, they take a small `Ui` handle: `read(f)` and `update(f)` are `AppHandle::update` plus a oneshot for the answer. `plan`, `reads`, `resolve`, and consent over the peer do not change.

**Quit.** The engine drain stays synchronous in `on_quit` (`crates/rune-host/src/app/hooks.rs:275`), as it is in `on_app_quit` today.

**Layout of `crates/ui`.**

- `lib.rs`: builds the `App<State>` from `Services`.
- `state.rs`, `state/`: `State`, `Services`, `Ui`, `setup` and `poll`, `Nav`, `Gate`.
- `shell.rs`, `shell/`: the root view: sidebar, header, strip, toasts, and the `match` over `Route`.
- `pages/<page>.rs`, `pages/<page>/`: one page each: its state struct, view, handlers, and headless tests.
- `dialogs.rs`, `dialogs/`: `DialogState` and one file per flow.
- `commands/`, `tray/`, `snapshot_query/`: kept; they hold no GPUI today or lose only their edges.

A page touches `State` through its own struct in `Pages`, the snapshot, and the gate, so pages port one at a time (ADR 0044). A landing for a window that has since closed finds `window` empty and changes only what outlives it, which is how a blocking change whose window closed ends with no Done pill (menu bar spec).

**Observed** in a prototype on macOS arm64 (Rust 1.100.0, Rune by path): both ways in delivered snapshots with the window open, closed, and never opened; state survived closing and reopening the window. Steady latency from publish to state was under 1 ms to about 4 ms (worst 4.43 ms over 340 snapshots). With no window, `poll` ran after each `update` drain. A dialog built with `close_disabled(true)` (`crates/rune-kit-core/src/overlays/dialog/builder.rs:450`) refused Escape while a tokio operation ran and closed when it landed. `App::run` did not return on macOS after quit. A synchronous `block_on(drain)` in `on_quit` completed for `AppHandle::quit`, `request_quit`, the tray's Quit, the inspector's quit, and an AppKit terminate. `on_quit_cleanup` (`crates/rune-host/src/app/quit_request.rs:202`) was skipped when quit arrived before the first frame, twice out of two tries, and Rune documents it as skipped at session end.

SkillBinder needs no hidden-window launch. `--background` (ADR 0022) is `App::windowless` (`run.rs:229`) with `keep_running` (`run.rs:251`): no window is created, and hooks, the tray, updates, and quit all ran that way. On macOS it also runs as an accessory, `App::accessory` (`crates/rune-host/src/app/options/window_policy.rs:177`), so no Dock icon shows, as `ActivationPolicy::Accessory` does today (`apps/desktop/src/main.rs:270-271`); showing the window later sets the Dock icon (ADR 0047). The unit that ports the command socket checks that a command starting the app shows no window and no Dock icon. The inspector's own background mode is ADR 0046.

## Considered Options

- Landing everything through `AppHandle::update` and dropping `poll` was rejected. It works, but every snapshot is then queued and applied even when a newer one is already waiting, and deriving the tray menu would need a second call site.
- Landing everything through the `Waker` and `poll` was rejected. Operation results would need a shared queue or mutex that `poll` drains, which is what `AppHandle::update` already is.
- Running operations with Rune's `task::spawn` was rejected. It runs blocking closures on Rune's own thread pool (`crates/rune-core/src/task.rs:173`), not futures; the client is async and already has a runtime. Two pools would run the same calls.
- Each flow as its own `rune::machine` type behind a trait was rejected. The flows are a closed set, and one enum with a destructuring `match` makes a new flow fail to compile until it is drawn.
- A second state type for the tray and commands beside the window's state was rejected. It is the `Gate` global again: two owners of running work, kept in step by hand.
- Draining in `on_quit_cleanup` was rejected, as observed above. It would also leave code after `run()` as the only fallback, and `run()` does not return on macOS.
- Rewriting the commands as synchronous handlers was rejected. They await the client and the peer's consent in sequence, which async code states directly.

## Consequences

- `crates/ui` depends on `rune` and `rune-kit` in place of GPUI and GPUI Kit, and on `tokio` for the runtime handle and the snapshot receiver; `xtask/src/graph.rs` records both, and `clippy.toml` still denies tokio's I/O APIs there.
- Only `State::window` is created by opening the window and dropped by closing it; everything else lives without a window.
- A debug build prints Rune's "an `update` closure blocked … on the main thread" warning during the quit drain. It is expected there and nowhere else.
- A text field's value is a `TextEdit` in `Pages` (`TextInput::new(&s.name)`, `crates/rune-kit-core/src/controls/text_input/input.rs:12,47`), not an entity, so the nine `Entity<InputState>` go and a page test reads the text from state.
- Not run: Windows, Linux, quit at OS session end, and `SIGTERM`.
