# Recorded evidence, December 2026: Sync

## On Rune (#339)

On 2026-12-29, a macOS ARM64 session checked the Rune build of the Sync page on a synthetic world (`xtask fixture`), drawn offscreen and driven through Rune's inspector. Its Git rewrote `https://github.com/ada/skills.git` to a local bare repository, so nothing reached the network. The device was renamed `Studio`; a second clone of the repository, committing as `MacBook Air`, stood in for another computer.

- **Smoke.** `--smoke-test`, without `--allow-unported`, printed `NATIVE_SMOKE_OK`, checking a preset switch, Library, Explore, a skill, a workspace, Universal, Claude Code, Sync, and Settings, and a plugin on the synthetic world.
- **Connect and Push.** The setup column connected the empty repository and showed "9 skills changed on this device" with each skill's why. Push ended in "Pushed to github.com/ada/skills", the card read "Up to date", and History showed one change with nine skills; the remote's log read `Studio: add api-design, add changelog-writer and 7 more`.
- **Restore and Undo.** After an edit to `sql-review` was pushed, Restore this version on the first change put its `SKILL.md` back byte for byte and ended in "Restored sql-review · push to share it". Undo returned the pushed version, "Discarded the change to sql-review", and the card read "Up to date".
- **Conflict.** With `sql-review` changed on both sides, the card read "1 skill changed on both sides", both groups tagged it, and Resolve… kept Sync inactive until a side was picked. Taking MacBook Air's ended in "Synced with github.com/ada/skills"; History's merge read "Kept MacBook Air's sql-review" with Restore Studio's version.
- **Unreachable.** With the repository moved away, Check now showed "Can't reach the remote" with no error notice; once it was back, Try again read "Up to date".
- **A held Push.** Against a local port that never answers, the button read "Pushing…" with a spinner, Check now and ⋯ were inactive, and the sidebar's Sync row spun. It then failed with the error notice, which this session found one word wide and which now takes its full width.
- **Disconnect.** It asked first, then showed the setup column holding the same URL and branch.

Light and dark were both seen. A real network remote, a credential prompt, Windows, and Linux were not exercised, and this does not establish visual parity with main.
