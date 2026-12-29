# Recorded evidence, December 2026: plugins

## Pi and Gemini CLI (#258)

On 2026-12-02, a macOS ARM64 MCP session checked checks 15–17 of the [Plugins acceptance](../specs/plugins/acceptance.md) on a development world (`xtask dev s7`) built from this branch, with onboarding's agents left as detected and its import skipped.

- **Check 15.** Library's Plugins tab listed `fstack` once, from `fedemas`, with the Claude Code, GitHub Copilot, and Pi logos; hovering them showed "Installed in Claude Code as a plugin", "Installed in GitHub Copilot as a plugin", and "Installed in Pi as a package". Its page listed Pi as "Installed · 0.9.0" beside Claude Code's 0.9.0.
- **Check 17.** On `fstack`'s page, Gemini CLI read "Not installed · Gemini CLI can't use this plugin" with no button. On `frontend-design`'s, Pi read "Not installed · Pi can't use this plugin" with no button, as did Gemini CLI. On `northwind-review`'s, Claude Code, Codex, and GitHub Copilot read "Not installed · <agent> can't use this plugin", Gemini CLI "Installed · 1.2.0" with Uninstall and no Update, and Pi "Not installed" with Install.
- **Check 16, on the world's plugin.** Pi's Install opened "Install northwind-review in Pi?", "From git.example.invalid/northwind/review-extension · 1 skill", and the command `pi install git:git.example.invalid/northwind/review-extension`, with no marketplace step. Confirming ran Pi 1.7.0, which added the source to `packages` in `~/.pi/agent/settings.json` and checked the repository out under `~/.pi/agent/git/`; the page then read Pi "Installed · 1.2.0" on the same row as Gemini CLI's. The world has no `mattpocock-skills`; its install is covered by the engine test `install_into_pi_runs_pi_install_from_the_plugins_own_repository`.
- **Gemini CLI's Uninstall** asked for confirmation, then ran `gemini extensions uninstall northwind-review` through a fake `gemini` in the world's `home/.local/bin` that only recorded its arguments.

A development world gives the app no `PATH`, so its programs are looked for in Homebrew's folders and `/usr/local/bin` before the world's `home/.local/bin`. This machine has Pi in `/opt/homebrew/bin`, so a fake `pi` in `home/.local/bin` never ran: the first Install ran the real Pi, whose clone of `git.example.invalid` failed with "Could not resolve host", and the page showed its error under Pi's row. The install above went through the real Pi with the home's `home/.gitconfig` rewriting `https://git.example.invalid/northwind/review-extension` to a local bare repository holding the fixture's `northwind-review`, so nothing reached the network and nothing was written outside the world. The screenshots show no paths; the one with Pi's error, which named the world's path, was not kept. Windows and Linux were not exercised, and the session does not establish visual parity.

## Cortex Code, Hermes Agent, Goose, Reasonix, and Kiro CLI (#259)

On 2026-12-03, a macOS ARM64 MCP session checked check 18 of the [Plugins acceptance](../specs/plugins/acceptance.md) for S8's rows on a development world (`xtask dev s8 --fresh`) built from this branch, with onboarding's agents left as detected, which chose all five, and its import skipped.

- **Plugins tab.** It listed 8 plugins: Kiro CLI's `figma` as "Local", 0 skills, with Kiro CLI's logo; Hermes Agent's `lint-kit` from `git.example.invalid/northwind/lint-kit`; `northwind-review` once, with the Gemini CLI and Goose logos; and Cortex Code's and Reasonix's copies inside `fstack`'s and `frontend-design`'s logo stacks.
- **Agent's word (P5).** On `figma`'s page, Kiro CLI read "Installed" with Uninstall and no Update, and hovering its name showed "Kiro CLI calls plugins powers".
- **Can't use and no source.** On `fstack`'s page, Goose and Hermes Agent read "Not installed · <agent> can't use this plugin" with no button, Kiro CLI's Install was disabled, and Reasonix offered Install. Every other plugin's Install in Kiro CLI was disabled too.
- **Install dialog.** Reasonix's Install opened "Install fstack in Reasonix?", "From github.com/mastro993/fstack · 10 skills", and the command `reasonix plugin install https://github.com/mastro993/fstack --yes`, with no marketplace step. It was cancelled: this machine has Reasonix in `/opt/homebrew/bin`, which a development world searches before its `home/.local/bin`, so confirming would have run the real one against the network. The commands each row runs are covered by the engine tests in `crates/engine/src/plugins/tests/` (`cortex.rs`, `hermes.rs`, `goose.rs`, `reasonix.rs`, `kiro.rs`), and the commands themselves by real runs in a throwaway home ([Agents](../specs/plugins/plugin-agents.md)).

The screenshots show no paths. Windows and Linux were not exercised, and the session does not establish visual parity.

## On Rune (#338)

On 2026-12-28, a macOS ARM64 session checked the Rune build of Library's Plugins tab, the plugin page, and the plugin skill page on a development world (`xtask dev plugins338`) with its skills imported and its workspaces added, driving it through Rune's inspector.

- **Smoke.** `--smoke-test --allow-unported` printed `NATIVE_SMOKE_OK`, checking `@northwind/pi-tools`'s page, its skill's page, and the Plugins crumb back to Library's Plugins tab.
- **Plugins tab.** "Plugins 8" after All skills; the eight plugins once each, sorted, each with its source, skill count, and agents' logos.
- **Plugin page.** `fstack` showed its source, the repository link `mastro993/fstack`, and 0.9.0; Claude Code, CodeBuddy, Cortex Code, Deep Agents, and Droid "Installed · 0.9.0" with Uninstall; GitHub Copilot "Installed · 0.8.0" with Update and Uninstall; Codex "Not installed" with Install; Gemini CLI and Goose "Not installed · <agent> can't use this plugin" with no button.
- **Install and Uninstall.** Codex's Install opened "Install fstack in Codex?", "From fedemas · 10 skills", and `codex plugin add fstack@fedemas` with Copy; it was cancelled, since a development world finds the machine's real installers first (above). Claude Code's Uninstall asked "Uninstall fstack from Claude Code?" and was cancelled. Running commands, the row's spinner, and a failure's line are covered by the headless tests in `crates/ui/src/pages/plugins/tests/page.rs`.
- **Plugin skill page.** `fstack`'s `tdd` read under Library › Plugins › fstack, with "From plugin fstack", its front matter, and its SKILL.md.
- **Library.** All skills listed plugin skills among library skills with their chip and logos, and the sidebar counted them (Library 26).

Windows and Linux were not exercised, and this does not establish visual parity with main.
