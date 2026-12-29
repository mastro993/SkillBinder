# Recorded evidence, December 2026: the cut-over to Rune

What was checked on the migration branch before it merges to `main` (ADR 0044). Each page's own run is in its evidence: [Explore](recorded-evidence-2026-12-explore.md), [Plugins](recorded-evidence-2026-12-plugins.md#on-rune-338), [Sync](recorded-evidence-2026-12-sync.md), and [Settings](recorded-evidence-2026-12-settings.md). "Offscreen" is a `native-test` build given Rune's `--inspect-socket <path> --realtime`, which draws the app without a window, through a local change that is not in the repository.

## macOS ARM64, 2026-12-29

- **Smoke.** `--smoke-test` printed `NATIVE_SMOKE_OK` over a preset switch, Library, Explore, a skill, a workspace, Universal, Claude Code, Sync, and Settings: 60 of 60 runs offscreen, and 90 of 90 with six at once and every core busy. #346 had recorded random failures, 6 of 30 and 3 of 42, in the strip, search, and Scan for skills steps. They did not come back, but neither did they on the commit that recorded them, 88 of 88 offscreen, so these runs do not say what caused them. In the real windows of `Native builds`, the smoke passed all 48 times it ran from 2026-12-24 to 2026-12-29.
- **A click as an update check ends.** #346 also recorded a click on a Library row, sent as a check ends, being lost. Sent 2 to 8 milliseconds after the check, on the same commit and on the branch, the click opened the skill 85 of 85 times. The cause was not found.
- **Window-wide touches**, compared before and after in captures: content past a page's edge fades instead of being cut, and a grid tile focused from the keyboard draws the kit's ring. The hand cursor is covered headless.
- **A conflict choice and a newer push (#353)**, on a development world and a clone of its remote. The remote's version was chosen in Resolve…, the clone pushed again, and Sync was pressed. Before the fix, Sync ended "Up to date" on the newer version. After it, the page said "The skills changed on both sides changed. Choose again.", offered Resolve…, and left the library and the remote as they were. `skillbinder sync resolve` exited 2 with the same words and nothing written, and worked when run again; the MCP `resolve` action did the same.
- **Package.** `xtask package` built `SkillBinder.app` and its disk image. Beside v0.2.1-beta.34, the last release before Rune, the bundle holds the same files and `THIRD_PARTY_LICENSES.txt`, the same `Info.plist` but for the version, and asks for no entitlement, as that one. Both executables printed their version. The smoke build, signed ad hoc with the hardened runtime that releases use, passed 3 of 3.

## The menu bar menu, macOS ARM64, 2026-12-20 (#329)

A script drove System Events to read and press the status item's menu, and Rune's inspector for the window, on a development world:

- The menu showed the skill updates' status, the presets as typed with the active one checked, the app update group, Open SkillBinder, and Quit SkillBinder ⌘Q. Picking another preset switched to it and moved the check.
- Closing the window from Explore kept the app and took its Dock icon away. Open SkillBinder opened the window on Library, in front, with the Dock icon. Quit with no window open ended the session and the process.
- With `show_in_tray` off, no icon showed, and closing the window quit.

## Not run

- The [interaction checklist](interaction-checklist.md) as a whole on the Rune build on any system. On macOS, rows 16 to 19 need a person at the screen; on Windows and Linux only `Native builds` ran.
- An update of an installed app from the last release before Rune to a Rune build, on any system. The updater and the packaging code are unchanged from that release; only a published, signed beta can show the whole path.
- The menu bar menu on Windows, and on Linux with and without a tray host.
- VoiceOver, Narrator, and Orca.
