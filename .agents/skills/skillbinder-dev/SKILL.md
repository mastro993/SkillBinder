---
name: skillbinder-dev
description: Run SkillBinder from this checkout on a development world, a fake machine, and drive it through Rune's inspector. Use when asked to run, launch, screenshot, or drive the app, or to check a change in the real app.
---

# Run SkillBinder on a development world

A development world is a copy of the synthetic world at `.skillbinder-dev/<name>/` in the checkout: fictional agents, projects, a skill source, a Sync remote, a catalog, and app update manifests. The app runs on it beside the user's installed SkillBinder and every other world, and never touches the user's library, agents, or home.

- Launch every run this way. A plain `cargo run -p skillbinder` opens the user's real library and agents; use it only when the user asks for real data.
- Give each parallel task its own `<name>`; `default` is shared by every session in the checkout.

Run the commands below from the checkout's root. [Launch on the synthetic world](../../../docs/native-gate/checks.md#launch-on-the-synthetic-world) and [Open Rune's inspector](../../../docs/native-gate/inspector.md) hold the details.

## Launch

1. **Get the pinned `rune` command.** It must be built from the Rune revision the workspace pins (`rune` in the root `Cargo.toml`, `RUNE_REV` in `xtask/src/manifests.rs`); another revision may not speak the same protocol. `rune --version` ends with the first 12 characters of its revision. When it is missing or differs, install it:

   ```sh
   cargo install --git https://github.com/anomalyco/rune --rev <RUNE_REV> --locked rune-cli
   ```

2. **Skip a new world's onboarding**, while it isn't running, unless onboarding is what you check. A world is new when `.skillbinder-dev/<name>/` doesn't exist yet or you just used `--fresh`, and it opens on onboarding until this run, or Skip and Continue in its window, finishes it:

   ```sh
   cargo run -p xtask --locked -- dev <name> -- --smoke-test --allow-unported
   ```

   It prints `NATIVE_SMOKE_OK` and exits. It imports nothing and adds a Library folder named "Smoke".

3. **Launch in the background:**

   ```sh
   cargo run -p xtask --locked -- dev <name> -- --mcp
   ```

   It stays attached until the app quits. Once cargo has built xtask, xtask prints the world's absolute path (`<world>` below), its projects folder, its Sync remote's `file://` URL, the command line, and `Inspector: rune inspect --socket <path>`; `<socket>` below is that path. Only then does cargo build and start the app, which prints its own `Inspector:` line on stderr once it runs. The socket line arrives before the app is built, so retry `rune inspect --socket <socket> wait --key skill-list-search --timeout 30` while it can't connect. If it times out, read `tree`: an element keyed `onboarding` means the world is still onboarding, so finish it in the window, or quit, do step 2, and launch again. The window opens without taking focus; leave it in the background. Launching a world that already runs only brings its window forward.

4. **Fill the library and add the workspaces once**, while the app runs, on the world's command line:

   ```sh
   cargo run -p skillbinder-cli --locked -- --data-dir .skillbinder-dev/<name>/data import --all --replace
   cargo run -p skillbinder-cli --locked -- --data-dir .skillbinder-dev/<name>/data workspace add .skillbinder-dev/<name>/projects
   ```

   The world holds `sql-review` in Claude Code and in Cursor on purpose, so the import needs `--replace` to replace Cursor's copy. The second command adds `atlas-web` and `orbit-api`. Then `wait --text atlas-web` before reading the tree (see Drive). The same command line takes any `skillbinder` command. Before onboarding it answers only `status`, and with no app running it starts one without the world's home and catalog.

5. **Quit** when done: `rune inspect --socket <socket> call quit '{"confirm":true}'`. The `xtask dev` process then exits. No MCP tool quits.

`--fresh` rebuilds the world, which then needs steps 2 and 4 again. It refuses while the world runs.

## Drive

- **MCP:** the `skillbinder-inspector` server in `.mcp.json` drives the `default` world only. The client starts it with the session, before any world runs, so it warns on stderr; its tools (`rune_tree`, `rune_input`, `rune_action`, `rune_wait`, `rune_snap`, and more) answer once the world runs, in JSON text. Missing tools mean the server didn't start at session start: no pinned `rune` on PATH, or `cargo run -q -p xtask` was busy (another build held the cargo lock) or slow (xtask's first build in a fresh checkout). Either way, use the command, which needs no server.
- **The command** drives any world, and two at once, since each call names its socket:

```sh
rune inspect --socket <socket> tree
rune inspect --socket <socket> input '[{"type":"click","key":"nav-library"}]'
rune inspect --socket <socket> wait --key skill-list-search --timeout 10
rune inspect --socket <socket> snap <new path>.png
```

- `tree` answers `{frame, idle, revision, window, tree: {elements, accessibility}}`, each element with `key`, `path`, `role`, `label`, `description`, `text`, `focused`, and `rect`.
- `tree` reads the last drawn frame. In the background (replies say `"offscreen": true`) it can lag behind a change made outside the window, such as on the command line: `wait` for the text or key you expect first, which draws a new frame.
- Keys to know: `onboarding` (its steps' controls start with `onboarding-` or `git-`), `nav-library`, `nav-explore`, `nav-sync`, `nav-settings`, `nav-universal`, `nav-agent-<id>`, `nav-workspace-<id>`, `skill-list-search`, `settings-search`, `settings-<section>-tab` (`all`, `general`, `agents`, `library`, `updates`, `troubleshooting`), `test-controls`.
- `input` takes a JSON array of events: `{"type":"click","key":"…"}`, `{"type":"type","text":"…"}`, `{"type":"key","name":"Escape"}` (a key's `name` is case-sensitive).
- `wait` takes `--text` (visible text) or `--key`, never an accessible description; `--timeout` is in seconds.

## Screenshots

`snap` (`rune_snap` with a `path`) renders the window from the app itself, covered or not. It refuses to overwrite a file, so give each capture a new path outside the checkout.

The world's paths contain the user's account name, and a workspace's header, Settings, Sync, and error messages show them. Crop them out, or show a remote through an `insteadOf` URL, before sharing a screenshot, and say what you cropped.

The design system's stories: ⌘⇧D (Ctrl+Shift+D elsewhere) opens the playground over the app, and `--playground ["<story>"]` opens it at launch. To write one story's PNG with no window, give the run a data folder of its own, never a running world's, and remove it after ([Capture a story](../../../docs/native-gate/inspector.md#capture-a-story)):

```sh
data=$(mktemp -d)
cargo run -p skillbinder --features native-test --locked -- \
  --data-dir "$data" --playground "Tokens/Type" --snap <new path>.png
rm -rf "$data"
```

## The world

`fixtures/synthetic/README.md` lists what the world holds and which states it exercises (updates, Blocked, Invalid, same-slug conflicts, Explore's catalog, a repository to add). Its knobs, as app arguments after `--` unless noted:

- **No Git:** `--git-dir <empty folder>`; link a `git` executable into it later to bring Git back.
- **Onboarding's command and agents steps:** `--app-bundle .skillbinder-dev/<name>/data/fixture-applications/SkillBinder.app`, with an executable at its `Contents/MacOS/skillbinder-cli`. Three buttons reach past the world to the user's own machine, so press them only when the user asked: Install Git starts the system's real installer, and Set up opens the user's Cursor or VS Code while its tile is ticked. Untick those two first.
- **Beta:** `--app-version 0.1.1-beta.12`.
- **App updates:** `--app-bundle .skillbinder-dev/<name>/data/fixture-applications/SkillBinder.app` (create the folder); the world's `app-updates/` offers the update.
- **Offline:** rename the world's `catalog/` or `app-updates/` folder.
- **Installs and Sync on local repositories:** the app's Git reads only `<world>/home/.gitconfig`, so add `[url "file://<repo>.git"] insteadOf = <URL the app uses>` there. A rewrite to a local port that never answers holds an install or Sync in progress.
- **Workspaces:** step 4 adds them.
- **Activation progress:** `test-controls` has the custom actions `hold-strip`, `release-strip`, `hold-toast`, and `release-toast`. Read the tree right before each one and pass its `revision`: `rune inspect --socket <socket> action --revision <n> --key test-controls --action custom --custom-id hold-toast`, or `rune_action` with `"action":"custom","customId":"hold-toast"`. Anything, even a `snap`, can move the revision, and the action is then refused as "stale tree revision": read the tree again and retry once. Once one runs, the element's description says what is held, as `strip released, toast held`. A held strip shows 50% once it reveals and never ends; a held toast stays until released ([test controls](../../../docs/features/native/activation-progress.md#native-test-controls)). Start the change with the world's command line, such as `preset activate <name>`.
