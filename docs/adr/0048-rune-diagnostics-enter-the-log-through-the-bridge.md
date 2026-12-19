# Rune's diagnostics enter the log through the `log` bridge, and its stderr prints stay on stderr

Partly supersedes ADR 0031: the `ui` lines are no longer GPUI's and Kit's `log` records but Rune's structured diagnostics, forwarded by the desktop; what Rune prints to stderr is not in the file.

ADR 0031 made `logs/skillbinder.log` the one structured log. The toolkit's part of it came for free: GPUI and GPUI Kit log through the `log` facade, the desktop installs the engine's `Bridge` as the process's logger, and every record whose target is not `skillbinder*` becomes a `ui` line with the fixed message `record` (`crates/engine/src/logging/bridge.rs`, spec rule 21). Rune does not use the `log` facade. Paths below are in `github.com/anomalyco/rune` at revision `9e87603527d5`. The lockfile of an app that depends on `rune` and `rune-kit` has 85 packages and no `log`, no `wgpu` (the GPU layer is Rune's own `rune-gpu`), and no `rune-log`, which is only a development dependency of `rune` (`crates/rune/Cargo.toml:585`). Rune reports in two ways:

- **Structured diagnostics.** `rune::on_diagnostic(hook)` (`crates/rune-core/src/diagnostic.rs:557`) delivers a `Diagnostic` (`diagnostic.rs:314`) with a subsystem, a severity of degraded, error, or fatal (`diagnostic.rs:43`), a stable code, a message, and the window when there is one. These are the failures a user's report needs: no GPU adapter, a lost device, a software fallback, a stalled UI thread. Rune dedupes them and mutes a code after 16 distinct messages (`diagnostic.rs:38`).
- **Plain prints.** About 340 `eprintln!` calls across `rune-host`, `rune-shell`, `rune-runtime`, the render core, and `rune-gpu`: development warnings and detail, with no level and no stable text.

**Diagnostics go through the bridge.** After it installs the bridge and before `App::run`, `apps/desktop` installs one hook:

```rust
rune::on_diagnostic(|d| {
    let level = match d.severity() { Degraded => log::Level::Warn, _ => log::Level::Error };
    log::log!(target: &format!("rune::{}", d.subsystem().as_str()), level, "{}: {}", d.code(), d.message());
});
```

The line is the shape spec rule 21 already has, with `rune::` where `gpui::` was:

```text
ERROR ui record target=rune::gpu text="gpu_device_lost: …"
```

The window key is appended to the text when the diagnostic names one. The engine does not change: `Bridge` already maps the target to the `ui` area, applies the level filter of `SKILLBINDER_LOG`, redacts, and queues. The hook must not block or re-enter Rune; it formats one record and hands it to the bridge, whose writer runs on its own thread behind a bounded queue.

**Prints stay on stderr.** A development run shows them in the terminal beside the console sink's lines. A packaged app has no terminal, so they are lost there, as any dependency's `eprintln!` is.

**The app's own lines do not change.** The desktop's and `crates/ui`'s records keep their `skillbinder*` targets and stay `app` lines.

| | In the file | Levelled | Engine change | New dependency or `unsafe` |
| --- | --- | --- | --- | --- |
| Diagnostics through the bridge (chosen) | failures | yes | none | none |
| A public typed engine entry for diagnostics | failures | yes | a public API with one caller | none |
| Capture stderr into the log | everything | no | none | a redirect of file descriptor 2 |
| Nothing | nothing | – | none | none |

**Observed** in a prototype on macOS arm64: Rune's prints went to stderr only. A debug build printed "an `update` closure blocked 1512 ms on the main thread" during the quit drain (ADR 0043); the warning is debug-only. No diagnostic was raised on a working GPU, so the hook's output was not seen in a run; its API is as cited.

## Considered Options

- A public typed entry on the engine's `Logger` for toolkit diagnostics, giving `code=` and `window=` as fields, was rejected. `Logger::event` and `Area` are private to the engine on purpose, the bridge is the existing door for records from outside it, and the code is still greppable at the start of `text`.
- Capturing stderr into the file was rejected. Redirecting file descriptor 2 needs `unsafe` or a new dependency, both of which the workspace refuses; it would also swallow the console sink's own output unless that moved to another descriptor, and it would put unlevelled, unstable text into a log whose point is that every line has a level and a fixed message.
- Logging nothing from Rune was rejected. A user whose window is blank because the GPU device was lost would send a log that says nothing about it.
- Asking Rune to route its prints through a hook is not rejected; it is an upstream request, and this decision does not wait for it.

## Consequences

- `crates/engine/src/logging/filter.rs` and `bridge.rs` keep their code. Their comments change, saying `ui` is Rune's diagnostics and any other crate's `log` records, and their tests' `gpui` targets become `rune::` ones (`bridge.rs:104,107,121,142`) in unit 1.
- `docs/specs/diagnostic-logs.md` rule 21 changes its example target from `gpui::text_system` to a `rune::` one, in the first unit (ADR 0044).
- The smoke test (ADR 0046) observes the same diagnostics with a scoped tap (`tap_diagnostics`, `diagnostic.rs:598`) and fails on error or fatal, so a run that printed `NATIVE_SMOKE_OK` rendered without one.
- A `ui` line from Rune always means a failure or a degraded path; detail GPUI logged at `DEBUG` has no counterpart in the file.
