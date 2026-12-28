# Recorded evidence, December 2026: Settings on Rune

## Settings and its notices (#340)

On 2026-12-27, a macOS ARM64 session drove the real app on development worlds through Rune's inspector, drawn offscreen by a local launch flag that is not in the repository. The flag's build also printed what Rune's tray reported. A script checked 23 steps on a fresh world run as 0.1.0 from a fixture bundle in its Applications folder, and the rest was driven step by step on earlier builds of the same change.

- **Tabs and search.** Settings opened on every section. Searching "menu" kept only Show in menu bar, with the other sections' tabs disabled; "zzz" showed "No settings found"; leaving and coming back cleared the search.
- **Menu bar switch.** Turning it off removed Rune's status item and turning it on created it again, as Rune's tray reported.
- **Command line tool.** Install linked `skillbinder` in the world's writable `usr/local/bin` and toasted "skillbinder is installed."; Uninstall removed the link. No administrator prompt shows for a writable folder.
- **Theme.** Choosing Light and Dark, and pressing the sidebar's toggle, changed the page at once.
- **Agents.** Turning Cursor off read "Its skills stay in place."; turning it on ended in "Cursor is on" and its folder. Connect ran this machine's Claude Code against the world's home, whose settings then named SkillBinder's server, with every control that touches the command inactive while it ran; Disconnect removed it.
- **Updates.** The rows read the version, "Up to date · checked just now", "SkillBinder 0.2.0 is ready." with Restart and What's new, "SkillBinder 0.2.0 is available." with why, and, with `app-updates/` renamed, "Couldn't check for updates. Check your connection.". Beta staged 0.2.1-beta.3 and Stable dropped it. A beta build on Stable said when it moves.
- **Notices.** The ready notice, the download-only one, and the new agent notice with one agent and with two stacked over the change's toast. Dismiss, Not now, and Review… answered them; Review… opened the Agents tab. The close button showed under the pointer.
- **First launch.** From `Downloads`, "Move SkillBinder to Applications?" opened first, and with both Applications folders read-only Move said "Couldn't move SkillBinder. Drag it to Applications yourself.". As an AppImage, Add wrote the entry and the icon under the world's `.local/share`, and "Updated to SkillBinder 0.2.0" offered Release notes.
- **Smallest window.** At 860 × 588 the tabs scroll sideways beside the search and every Updates row fits.

Rune's accessibility audit of the page, with contrast, found only targets under 24 points, at rune-kit's own sizes.

Offscreen, a snapshot that arrives with no input, such as a check's result, is drawn only at the next input: Rune's offscreen loop runs no frame for it. A real window draws it (ADR 0043).

Not run: [checklist](interaction-checklist.md) row 16, which needs a person at the screen for Finder, the administrator's password, the status item, and the window's own chrome; a Move that succeeds, which puts the original in the Trash; Copy configuration on the real clipboard; Connect for Codex, VS Code, and Cursor; Windows and Linux beyond what CI runs.
