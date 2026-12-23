# Diagnostic logs: acceptance and slices

Behavior: [diagnostic-logs.md](../diagnostic-logs.md).

## Acceptance

- **AC1** Every line written at the default level matches `^\S+ (ERROR|WARN |INFO |DEBUG) [a-z-]+ +[a-z][a-z ]*[a-z]( [a-z.]+=("([^"\\]|\\.)*"|\S+))*$`.
- **AC2** A launch with three workspaces, a scan, and an update check, with no user action, writes at most 10 lines at the default level, and none of them is about an absent location.
- **AC3** With `SKILLBINDER_LOG=scan=debug`, the same launch writes one `DEBUG scan` line per absent location, and no other area writes `DEBUG`. `SKILLBINDER_LOG=bogus` writes a `WARN session` naming `bogus`.
- **AC4** Each session starts with `session started` holding version, channel, os, arch, pid, and data, and a clean quit ends with `session stopped`.
- **AC5** A source check against a local bare remote that has been deleted writes one `WARN update source check failed` with `url`, `slugs`, `diag`, and a `cause` holding `git fetch` and its exit code. Quitting during a check writes no `WARN` or `ERROR`.
- **AC6** An action that fails on an unwritable library directory returns an `AppError` whose `diagnostic_id` appears in exactly one log line. That line holds `cause` with the path and the io error, and the serialized `AppError` holds no `cause`.
- **AC7** Installing a skill writes exactly one `install started` and one `install finished` line, sharing one `op`, with `took`. Every line that install writes in between, on the worker or on the Git pool thread that fetches it, carries the same `op`. An install whose fetch fails writes one `install failed` line with `diag` and `cause`.
- **AC8** Starting the desktop from Finder with a command socket that cannot bind writes an `ERROR app` line in the log.
- **AC9** A `log::warn!` from a dependency target appears as a `WARN ui record` line with `target` and a quoted `text`, and the line matches AC1.
- **AC10** Redaction holds for fields and causes: a cause holding `https://user:secret@host/x` and the home path is written with `[redacted]` and `~`.
- **AC11** No `Logger::record` remains, and `rg 'map_err\(\|_\| AppError::storage\(\)\)' crates/engine/src` finds nothing.
- **AC12** A debug build launched with no `SKILLBINDER_LOG` prints `DEBUG scan location absent` lines to stderr, and the log file holds none of them. A release build whose stderr is not a terminal prints nothing. In a debug build with `SKILLBINDER_LOG=warn`, the console and the file both show only `WARN` and above.
- **AC13** In a debug build, a scan of 2,000 absent locations loses no `INFO`, `WARN`, or `ERROR` line written during it. If `DEBUG` lines were dropped, the log holds a `WARN session debug lines dropped` line with their count.

## Slices

1. **Readable, levelled lines** (D1–D3). The `Level` and `Area` enums, the event builder, the line format, `LogFilter` and `SKILLBINDER_LOG` through `EngineConfig`, session started, filter, Git, and stopped lines, once per session, the queue that never drops `INFO` and above, and every existing `record` call converted with fixed messages and fields: absent locations become `DEBUG` with a scan summary, and `Cancelled` stops being a failure. Checks: AC1–AC4, AC10, AC13 (with `SKILLBINDER_LOG=scan=debug`), and the first half of AC11. Depends on nothing.
2. **One sink and the console** (D5). The `log` bridge, desktop `eprintln!` diagnostics as `app` lines, the console sink with its own filter, and native-test's smoke logger kept. Checks: AC8, AC9, AC12. Depends on 1.
3. **Causes for Git and the boundary** (ADR 0032). `AppError::cause` and `.because`, Git's cause from stderr, logging once where a public `Engine` method returns the error and in background jobs, no logging where errors are returned, and one source-check line per repository. Checks: AC5, AC6 (for Git). Depends on 1.
4. **Causes for storage.** Sweep every `map_err(|_| AppError::storage())` and other cause-dropping `map_err`, module by module, attaching the operation, the path, and the io error. Checks: AC6 (for storage) and the second half of AC11. Depends on 3.
5. **Trail.** `self.action(Action, …)` around each public `Engine` method that starts an action (`self.queued_action` for a preferences save, which the UI thread queues, so the worker writes its started line), `Logger::for_op` and its swap into `State` during each `call`, started and finished lines with subjects, and the summaries for the catalog, repository listings, app update checks, and activation passes. Checks: AC7, and AC2 again with the summaries in place. Depends on 1. It can run beside 3 and 4.
