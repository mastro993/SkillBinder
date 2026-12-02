# Synthetic world

A small fictional machine for native-test runs, so testing never reads or writes your own agents, projects, or library. Every skill, project, and person here is made up.

Run a development build on a copy of it with `cargo run -p xtask --locked -- dev [<name>]`, which builds the world at `.skillbinder-dev/<name>/` in the checkout on first use. To build it elsewhere, run `cargo run -p xtask --locked -- fixture <new directory>` and launch with the command it prints (see [native checks](../../docs/native-gate/checks.md#launch-on-the-synthetic-world)). The world holds:

| Path | Built from | What it exercises |
|---|---|---|
| `home/` | `home/` here | Agents' global skill directories: Claude Code, Cursor, Universal (`.agents/skills`), GitHub Copilot, and, with no skills, Gemini CLI, Deep Agents, Qoder, and Kode. |
| `home/.claude/plugins/` | `home/` here, and `installed_plugins.json` and `known_marketplaces.json` written by the task with absolute install paths | Claude Code's plugins: `fstack` (`fedemas`, 10 skills, 0.9.0, a README with a local link), `frontend-design` turned off in `home/.claude/settings.json`, `release-kit` (`northwind`) sharing `release-notes` with the library, the local `notes`, and `expo` installed for one project only, which is never listed. |
| `home/.copilot/`, `home/.codex/` | `home/` here, and Copilot's `config.json` and its copy of `fstack` written by the task | GitHub Copilot's `fstack` from `fedemas` at 0.8.0, one release behind Claude Code's, so it shows Update; Codex knows `fedemas` and no other marketplace, so installing `frontend-design` there adds `claude-plugins-official` first. Put fake `copilot` and `codex` programs first on the app's `PATH` to install without the network. |
| `home/.pi/`, `home/.gemini/extensions/` | `home/` here, and Pi's checkout of `fstack`, copied from Claude Code's by the task | Pi has `fstack` from its repository, the same plugin as Claude Code's, and the npm package `@northwind/pi-tools`; it can't use `frontend-design`, which lives in a folder of its marketplace's repository. Gemini CLI has the extension `northwind-review` from its repository, which Claude Code can't use and Pi can install from the repository's root; Gemini CLI can't use `fstack`. A development world gives the app no `PATH` and its programs are looked for in Homebrew's folders and `/usr/local/bin` before `home/.local/bin`: put fake `pi` and `gemini` programs in `home/.local/bin` where neither is installed, or rewrite `https://git.example.invalid/northwind/review-extension` to a local repository in `home/.gitconfig` for a real Pi. |
| `home/.deepagents/`, `home/.qoder/`, `home/.kode/` | records written by the task, each with a copy of Claude Code's `fstack` | `fstack` from `fedemas`, the only marketplace each knows: Deep Agents' at 0.9.0, Qoder's at 0.8.0, so it shows Update, and Kode's turned off with no version, never Update. Put fake `dcode`, `qodercli`, and `kode` programs in `home/.local/bin`, as for Pi, to run their commands without the network. |
| `home/.grok/` | `home/` here, and Grok's `registry.json` and its copy of `frontend-design` written by the task | Grok Build's `frontend-design` from `claude-plugins-official`, on there though Off in Claude Code; Grok knows no other marketplace, so installing `fstack` there adds `fedemas` first. Put a fake `grok` first on the app's `PATH` to install without the network. |
| `home/.qwen/` | written by the task, a copy of Claude Code's `fstack` | Qwen Code's `fstack` extension, converted from `fedemas`; its row's name says "Qwen Code calls plugins extensions" in a tooltip. Installing another plugin there runs `qwen extensions install <repository>:<plugin> --consent`, adding no marketplace first. |
| `home/.codebuddy/` | written by the task, a copy of Claude Code's `fstack` | CodeBuddy's `fstack` from `fedemas` at 0.9.0, recorded as Claude Code records it; it knows `fedemas` only, so installing `frontend-design` there adds `claude-plugins-official` first. |
| `home/.factory/` | written by the task, a copy of Claude Code's `fstack` | Droid's `fstack` at 0.9.0 from `mastro993/fstack`, which Droid names `fstack` though its listing says `fedemas`, so it is one plugin with Claude Code's; its row has the square terminal glyph, since Droid has no logo. Installing `frontend-design` there adds `claude-plugins-official` first, then runs `droid plugin install frontend-design@claude-plugins-official --scope user`. |
| `home/.agents/skills/` | `home/` here and the first snapshot of each source | Skills a `skills` CLI install would leave, with `home/.agents/.skill-lock.json` naming their source. |
| `projects/` | `projects/` here | Pick this folder to add `atlas-web` and `orbit-api` as workspaces; `scratch-notes` has no agent skill directory and is skipped. |
| `sources/<name>.git` | `sources/<name>/<n>/`, one commit per numbered snapshot, oldest first | A local skill source: the installed skills come from snapshot 1, so the skills snapshot 2 changes show an update. |
| `remotes/<name>.git` | `remotes/<name>/`, one commit | A Sync remote holding a library pushed from another machine. |
| `repositories/<name>.git` | `repositories/<name>/`, one commit | A repository to add under Explore's Your repositories: `team-skills` lists 14 skills. |
| `catalog/` | `catalog/` here | Explore's catalog, laid out like the CDN's `v1/`: four fictional creators and their skills, three with avatars, and `search/pdf.json`, skills.sh's answer to a search for "pdf": three fictional skills on github.com, one with no folder in its repository; any other search answers that skills.sh is unavailable. Launch with `--catalog-dir`; rename the folder to go offline, or delete `catalog/v1` to need a newer app. |
| `app-updates/` | built by the task | App update manifests laid out like the Pages site's `updates/v1/`: Stable offers 0.2.0 and Beta 0.2.1-beta.3, each with all three platforms' archives, signed with a key made when the world is built, whose public half is `key.pub`. Launch with `--update-dir`; rename the folder to go offline. |
| `data/` | nothing | Created by the app on first launch: start with onboarding. |

States the world holds:

- **Same slug, different content:** `sql-review` in Claude Code and in Cursor.
- **Invalid:** `broken-frontmatter` has malformed YAML.
- **Warning:** `oncall-handbook`'s description exceeds 1,024 characters.
- **Blocked:** `plugin-bundle` holds a `.claude-plugin/plugin.json`, and `team-skills`' `legacy-plugin` a `.codex-plugin/plugin.json`, so Install all ends with one failure.
- **Updates:** `api-design` and `incident-runbook` change in the source's snapshot 2.
- **In library in Explore:** `pdf-tools` in the universal agents' directory records Northwind Labs' repository, which the catalog lists it from; once imported, its Explore card shows "In library". Its host never resolves, so its update check fails.
- **Unreadable plugins:** replace `home/.claude/plugins/installed_plugins.json` with malformed JSON to see "Couldn't read Claude Code's plugins".
- **Workspace copy of a library skill:** `atlas-web` holds `release-notes` with the same content as Claude Code's.

Descriptions avoid `: `, which ends a plain YAML scalar, except where a skill is meant to be invalid. A `.gitkeep` keeps an empty directory in Git; the task creates the directory without it.
