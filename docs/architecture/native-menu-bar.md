# Native menu bar

The app stays resident behind a menu bar or system tray icon once its window closes ([spec](../specs/menu-bar.md), [design](../specs/menu-bar/design.md), ADR 0020, ADR 0021, ADR 0047; [feature](../features/native/menu-bar.md)). Rune's `Tray` draws the icon and its menu on macOS, Windows, and Linux. The menu is a typed model derived from the app's one state (ADR 0043), and its clicks run against that state whether or not a window shows.

## Ownership

| Where | What |
| --- | --- |
| `crates/proto/src/lifecycle.rs` | `Preferences.show_in_tray`, `true` through `serde(default)` for preferences saved before it. The client's running work on `AppSnapshot`: `updating` (done, total), `update_all_outcome`, and `syncing`. |
| `crates/client/src/update_all.rs` | `Client::update_all`, the [running work](#running-work) below, and the hourly source check. |
| `crates/ui/src/tray.rs` | `TrayState`, a field of `State`: the icon is `Off`, `On` with what it drew last (the `TrayMenu` and whether the desktop was dark), or `Unavailable` once Rune could not show it, which it logs as a warning, until the switch turns off and on. `follow` runs in `poll`, and once in `app` before the app runs, on the main thread as macOS requires: it shows the icon while `show_in_tray` is on, drops it when the switch turns off, then calling `quit_if_unseen` (spec rule 5), and draws what changed. `TrayState::shows` holds while the icon is up and its `host_shown()` is `Some(true)`. `system_tray` makes Rune's `Tray` behind the `Icon` trait; `Services::show_icon` holds it, and headless tests pass `tray/fake.rs` instead. |
| `crates/ui/src/tray/menu.rs` | The pure `TrayMenu::new(snapshot, gate)` model: whether the icon shows its dot, and ordered `TrayItem`s, each an action with a label, whether it is enabled, an optional check, and an optional shortcut key, a disabled label such as the Presets header, or a separator. `TrayAction` ids are stable strings; a preset's is `preset:` and its id. `TrayMenu::drawn` maps it to Rune's items: an action is an `Action`, or a `Check` with its check; a label is an `Action` that can't be picked; Quit carries `mod+q` as its `key_equivalent`. Labels go as typed, since Rune escapes `&` for Win32 and `_` for dbusmenu. `menu/app_update.rs` builds the app update group from `snapshot.app_update`, with Restart enabled unless `restart_waits`: while Sync, Push, an install, an activation, or anything the gate blocks runs. |
| `crates/ui/src/tray/dispatch.rs` | Runs a `TrayAction` on the state, refused as the window refuses it. A preset that is not active switches through `strip::block` as an `Activity::Switching`; Update all spawns `Client::update_all` unless the gate refuses it; Restart calls `request_restart` then `AppHandle::quit`, unless `restart_waits`, and opens the window should the engine refuse. Check for app updates calls `Client::check_app_update`, and Download opens the snapshot's `notes_url` with `Tx::open_url`. Open SkillBinder opens the window. The attention item opens it on the review list through `strip::review_copies`: the Done pill's Review while the pill shows, otherwise the review when nothing blocks and no other dialog is open. The failed outcome's item opens it on Library with the Updates filter on and the outcome above the list. Quit SkillBinder calls `AppHandle::quit`. |
| `crates/ui/src/state/gate.rs` | The `Gate`, a field of `State`: `change`, the blocking change as `Change::Running(Activity)` until it returns and `Change::Showing` while the window's strip is still up after it, `attempt`, the window's dialog operation, and `commands`, the command's short changes. `Gate::running` is the activity only while it runs. `Gate::blocked(snapshot)` holds while any of them is set or `snapshot.updating` is, and `blocked_or_syncing` adds `snapshot.syncing`. |
| `crates/ui/src/strip.rs` | The progress strip (ADR 0007): `block` sets the gate's change, gives the window a `Strip`, runs the operation on the client's runtime, and lands it through `AppHandle::update`, window or not. `tick`, from `poll`, stamps the strip's times on the window's clock, reveals it after 300 ms, and ends it after its 500 ms in a toast, as the Done pill, or closed, clearing the gate; the Done pill ends by itself once no copy waits; with no window, the landing clears it at once. `State::open_window` adopts the strip of a change that runs. |
| `crates/ui/src/toasts.rs` | The one seam for toasts: one at a time, 5 s on the window's clock, paused while hovered. |
| `crates/ui/src/tray/icon.rs` | Turns the PNGs in `assets/tray/` into a `rune::TrayIcon`, plain or with the dot: the 44 px template with `template(true)` on macOS and Windows, which Rune tints for the menu bar or the taskbar's theme, and on Linux every size of the black or white glyph, by whether the desktop is dark. |
| `crates/ui/src/state.rs` | The app runs with `keep_running`. `open_window` creates the window's part on Library, sets the Dock icon with `set_dock_icon(true)`, and opens the window. Closing it drops the window's part, sets the Dock icon off while the tray shows, and calls `quit_if_unseen`, which quits unless the tray shows or a command needs the app ([Native command line](native-command-line.md)). `on_reopen` opens the window when none shows. With `keep_running`, Rune doesn't finish the app when it cannot create the launch window, so `poll` reads `window_error` until `on_ready` says the window showed, and quits the app as failed. |
| `apps/desktop/src/main.rs` | Builds the app with `skillbinder_ui::app` on the main thread, which puts the icon up before `App::run`. A `--background` launch is `windowless` and an `accessory`, and quits after its grace time unless something shows it or a command needs it. |

## Events

Rune calls the tray's handler on the main thread on macOS and on the tray's own thread on Windows and Linux. The handler only forwards each event through `AppHandle::update`, so it runs on the UI thread, in order, with or without a window:

- `Menu(id)` becomes a `TrayAction` and goes to `dispatch`.
- `Activate` opens the window. Only Windows sends it: the spec sets `menu_on_primary_click` everywhere else, so every click there shows the menu, and on Windows a left click opens the window and a right click the menu (D8).
- `HostChanged(false)` opens the window when a host that showed the icon goes away with no window open, so the app never runs unseen. Linux's first word that no host shows the icon opens nothing, so a `--background` launch stays in the background. The icon comes back when a host starts.
- `ThemeChanged(dark)` keeps whether the desktop is dark. On Linux it comes from the XDG appearance portal's `color-scheme`, followed with `rune::desktop_setting` while the icon is up, since hosts there don't tint the glyph; Windows sends it for the taskbar, whose template Rune tints itself.

`poll` runs after each change and derives the menu again: it calls `Tray::set_menu` when the items differ from the drawn ones, and after every click, and `Tray::set_icon` only when the dot or the desktop's appearance changed. Rune never toggles a check itself, but a Qt host such as KDE's ticks a check item when it is clicked, and a click the app refuses, such as on the active preset, leaves the model as it was; sending the menu again puts the check back. On macOS an open menu does not change; it shows the new state at its next open (anomalyco/rune#10215).

## The blocking change

A preset switch from the menu, a command's change, and the window's own run through `strip::block`, which refuses while the gate blocks. The menu reads the gate: while the change runs, its Presets header is the change's title with the activation's percent, and while the gate holds a change, every preset is disabled. In a window the change ends in the progress strip, its toast or its Done pill ([Activation progress](../features/native/activation-progress.md)).

## Running work

Update all and the user's Git operations run in the client, which publishes them on the snapshot, so the window and the menu read the same state and closing the window stops neither.

- `Client::update_all` claims `updating = Some((0, total))` and clears `update_all_outcome` inside the watch's lock before it returns, so a second call refuses with a `Busy` error and one with no update does nothing. It then runs on the client's runtime: each skill through `update_skill`, publishing `(done, total)` after each, stopping at the first error, then one scan and the outcome, with `updating` back to `None`. The menu spawns it and reads its progress from the snapshot.
- The outcome stays until the next Update all starts or a source check, the hourly one or Check now, completes. The check after a scan leaves it, since it would follow Update all's own scan.
- `Client::synchronize`, the user's Git operation, publishes `syncing` while it runs; the background remote refresh at launch and focus does not. Restart's blockers read it.
- A full read of the engine knows nothing of these, so `publish_full` keeps the current `updating`, `update_all_outcome`, and `syncing`.
- `start_source_checks` runs `check_sources(UPDATE_CHECK_INTERVAL)` on a Tokio interval from an hour after launch, beside the app update checks, and refreshes the snapshot.

## Windows of one launch

What lives from launch to quit, the snapshot, the gate, and the tray, is in `State`; what belongs to one showing of the window is `WindowState`, created when it opens and dropped when it closes, so a window opened again starts on Library (A6).

## Dependencies

Rune's tray is in `rune`'s default features (`png` to decode the artwork, `dbus` on Linux, where Rune's own D-Bus code serves the StatusNotifierItem without GTK), so `crates/ui` needs no other crate for it. The project's own code calls no denied standard-library API for it.
