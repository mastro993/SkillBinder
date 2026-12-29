# The menu bar menu is drawn by Rune's tray on all three systems

Partly supersedes ADR 0021: its typed `TrayMenu` model, its gate rule, and its lifecycle stay, but Rune's `Tray` draws the menu in place of `tray-icon`, `muda`, and `ksni`, and a menu that is open is no longer updated in place.

ADR 0021 chose `tray-icon` with `muda` on macOS and Windows and `ksni` on Linux because GPUI had no tray. Rune has one (`crates/rune-shell/src/tray.rs:1-22`; paths are in `github.com/anomalyco/rune` at revision `9e87603527d5`): `NSStatusItem` on macOS, `Shell_NotifyIcon` on its own hidden window and thread on Windows, and StatusNotifierItem with `com.canonical.dbusmenu` over Rune's own D-Bus code on Linux, with no GTK. The app moves to Rune (ADR 0043), whose event loop is its own, so the two crates' assumptions about GPUI's loop no longer hold either way.

**One model, as before.** `crates/ui` still derives the typed `TrayMenu` from the snapshot and the gate, as a pure function with its unit tests. `poll` (ADR 0043) derives it after every change, and when it differs from the last one drawn it maps it to `Vec<TrayItem>` (`Action` and `Check`, `tray.rs:86`) and calls `Tray::set_menu` (`crates/rune-shell/src/tray/handle.rs:17`), and `Tray::set_icon` (`handle.rs:68`) when the dot changes. The state keeps the last drawn model, so an unchanged menu costs a comparison.

```rust
struct TrayState { tray: Option<Tray>, drawn: TrayMenu }
```

**Creation follows the preference.** The tray exists while `Preferences.show_in_tray` is on. `Tray::new(spec, on_event)` (`handle.rs:10`) runs on the main thread before `App::run` at launch, and again in the handler that turns the switch on. Turning the switch off drops the `Tray`, which removes the icon at once, and quits when no window shows (menu bar spec rule 5, `crates/ui/src/tray.rs:50-52`). An error leaves `tray` as `None`, which is the unavailable tray of ADR 0020.

**Clicks and icon per system.** The spec is `TraySpec::new(id, title, icon)` (`tray.rs:186`). On macOS and Linux it sets `menu_on_primary_click` (`tray.rs:209`), so every click shows the menu. On Windows it doesn't: a left click sends `TrayEvent::Activate` and a right click opens the menu (`tray.rs:4-7`), as spec D8 asks. On macOS and Windows the icon is the template PNG from `assets/tray/`, through `TrayIcon::from_png(..).template(true)` (`crates/rune-shell/src/tray/icon.rs:162,307`). Rune tints it there, on Windows by the taskbar's theme (`icon.rs:295-299`). On Linux, where `template` is ignored, the icon is the black or white PNG for the system appearance, set again with `set_icon` when the appearance changes. The dot variant replaces it on every system while rule D6 applies.

**Events.** `on_event` runs on the main thread on macOS and on the tray's own thread on Windows and Linux. It only forwards: `TrayEvent::Menu(id)` (`tray.rs:140`) becomes `AppHandle::update(|s, tx| tray::dispatch(s, id, tx))` (`crates/rune-host/src/app/handle.rs:260`), which runs on the UI thread in order, with or without a window, and `TrayEvent::Activate` on Windows becomes Open SkillBinder the same way. The action then runs against the one state, so the strip, the optimistic active preset, and the toast behave as they do for the sidebar, and the two paths of ADR 0021, through the open window's view or through the client, become one. Open SkillBinder calls `AppHandle::open` (`handle.rs:46`), or `activate(token)` (`handle.rs:96`) when the host hands over an activation token; Quit calls `AppHandle::quit` (`handle.rs:119`).

**Whether the icon shows.** `Tray::host_shown` (`handle.rs:188`) is `Some(true)` on macOS, and on Windows and Linux reports whether a host displays the icon, with `TrayEvent::HostChanged` when that changes. Closing the last window keeps the app running only while the tray exists and `host_shown()` is `Some(true)`, and otherwise quits; `HostChanged(false)` with no window showing is handled as `watcher_offline` is today. On Linux `Tray::new` succeeds with no host and the icon appears when one starts, so GNOME without the extension reports `Some(false)` and keeps quit-on-close.

**Lifecycle.** The app runs with `App::keep_running` (`crates/rune-host/src/app/run.rs:251`). Showing the window sets the Dock icon with `AppHandle::set_dock_icon(true)` (`handle.rs:160`), and closing the last window with the icon shown sets it to `false`, which is the Regular and Accessory policies of ADR 0021.

| | `tray-icon` + `muda` + `ksni` | Rune `Tray` |
| --- | --- | --- |
| Extra dependencies | three, target-gated | none; it is in `rune`'s default features (`dbus` on Linux) |
| Runs on Rune's loop | untested; written against GPUI's and a Win32 pump | yes |
| Tray host known on Linux | `ksni` errors and `watcher_offline` | `host_shown`, `HostChanged` |
| Checked items, template icon | yes | yes |
| Open menu updated in place | yes | no on macOS, as observed |
| Clicks reach state | channel awaited by a GPUI task | `AppHandle::update` |

**Observed** in a prototype on macOS arm64, driven by UI scripting: `Tray::new` before `run()` took 62 to 150 ms and `host_shown()` was `Some(true)`; the template PNG from `assets/tray/` was accepted; the menu listed its items; `MenuOpened` and `Menu(id)` arrived on the main thread; a check mark moved after `set_menu`; Open SkillBinder opened the window of an app started with no window; Quit ran the engine drain. Snapshots kept landing in state while the menu was open, but the open menu did not change: a label stayed the same for 4 s while about 20 snapshots landed, and showed the new value at the next open (`crates/rune-shell/src/tray/macos.rs:267,314` defers updates while the menu shows). Rune's README names `App::tray`, which does not exist; `Tray::new` is the API.

## Considered Options

- Keeping `tray-icon`, `muda`, and `ksni` was rejected. It keeps the live open menu, but three dependencies stay for what the toolkit now does, and whether `tray-icon` runs on Rune's macOS and Windows loops is unknown and would be the project's to find out and maintain.
- Keeping only `ksni` on Linux was rejected. `host_shown` and `HostChanged` give ADR 0020 what `ksni` was kept for.
- Rebuilding the menu from `TrayEvent::MenuOpened` only, and not in `poll`, was rejected. The callback runs off the UI thread on two systems and would have to block on the state to answer in time; a menu kept current in `poll` is already right when it opens.
- Patching Rune to update an open menu was rejected. The project does not fork dependency sources; it is a request to make upstream.

## Consequences

- `tray-icon`, `muda`, and `ksni` leave `crates/ui`, `xtask/src/graph.rs`, and the third-party notices; `crates/ui/src/tray/native.rs` and `linux.rs` are deleted.
- While the menu is open on macOS, a running switch's progress does not move; it is right at the next open. Windows and Linux were not run. The user accepted this, and it is asked upstream as anomalyco/rune#10215; the app adopts the fix at the Rune bump that brings it.
- Native menus still cannot show preset colors, so presets show by name.
- Not run: Windows, Linux with and without a tray host, and the Dock icon switching.
