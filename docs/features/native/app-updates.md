# App updates in place

A newer SkillBinder on the user's channel downloads in the background, waits beside the installed app or, on Windows, in application data, and installs when the app quits ([spec](../../specs/app-updates.md) rules 5–14, 17, 22, 23; ADR 0017, ADR 0018, ADR 0019). Checks, the channel, Settings › Updates, and the download-only notice are in [Settings](settings-agents.md#settings--updates); the architecture is in [Native app updates](../../architecture/native-app-updates.md).

## Per platform

| Platform | What it does now |
|---|---|
| macOS, from `/Applications` or `~/Applications` | Downloads, verifies, stages, and installs in place at quit or Restart. |
| macOS, anywhere else | Download-only: "Move SkillBinder to Applications to update automatically." |
| macOS, Applications folder the user can't write, holding a bundle they can | Downloads, verifies, and stages in `<data>/app-update/`, and swaps the bundle's `Contents` at quit or Restart, writing nothing in the Applications folder. |
| macOS, a bundle the user can't write in an Applications folder they can't write | Download-only: "SkillBinder can't write to its folder." |
| Windows, installed by the setup program | Downloads and verifies the newer setup program, and runs it silently at quit or Restart. |
| Windows, any other copy (no `unins000.exe` beside `skillbinder.exe`) | Download-only: "This copy wasn't installed by the SkillBinder installer." |
| Linux, as an AppImage in a folder the user can write | Downloads and verifies the newer AppImage, stages it beside the running one, and swaps it in at quit or Restart. |
| Linux, as an AppImage in a folder the user can't write | Download-only: "SkillBinder can't write to its folder." |
| Development build (no bundle, and on Linux no `$APPIMAGE`) | Download-only, "Download it from the release page.", or the Windows line above. An unstamped build never checks. |

## Download and staging (macOS)

A check that finds a newer version for a copy in Applications downloads its disk image at once, with no notice. Settings shows "Downloading 0.2.0… 42%" with Check now disabled. The image streams into `<data>/updates/<version>/archive` while it is hashed; it must be at most 512 MiB and match the manifest's signed size and SHA-256, or it is removed and logged ("App update <v> was discarded: …"), and the next check tries again. A failed download ends the check as failed: an automatic one changes nothing, last checked included, and Check now reads "Couldn't check for updates.". The image is attached read-only with no Finder window, `SkillBinder.app` is copied out with `ditto`, and the copy is kept only when `codesign --verify --deep --strict` accepts it as signed with SkillBinder's Developer ID, the team compiled into the build. The image is detached even when a step fails, and the download folder is removed.

The verified copy becomes `.skillbinder-update-<version>.app` beside `SkillBinder.app`, or in `<data>/app-update/` when only the bundle can be written, which leaves the running bundle sealed, and the update is **ready**: Settings reads "SkillBinder 0.2.0 is ready." with the primary Restart and the ghost What's new, and the notice appears. It stays ready across launches while that bundle is there and newer than the running version. A newer version found while one is ready downloads quietly, with the ready state still shown, and replaces the staged bundle once it is verified; the notice then names the newer version. A check that finds the staged version again downloads nothing.

Switching to Stable discards a staged beta, removing its bundle, so the app never installs a beta the user just opted out of. A staged release stays ready on either channel.

## The ready notice

"SkillBinder 0.2.0 is ready" in medium weight, "Restart now, or it installs when you quit." muted, then Dismiss and the primary Restart, at the window's bottom-right like the download-only notice, with no auto-hide. It never shows during onboarding and is taken down while the progress strip is up.

- **Restart** quits through the normal quit path, which installs the update and opens the app again. While Sync, Push, Update all, an install from Explore, or a blocking change runs, Restart is disabled, here and in Settings, with the tooltip "Available when Sync finishes", "Available when Push finishes", "Available when Update all finishes", "Available when installing finishes", or "Available when the change finishes".
- **Menu:** the menu bar or system tray menu shows the same state: `Restart to install SkillBinder 0.2.0`, disabled under the same blockers, `Download SkillBinder 0.2.0…` for a copy that can't install it, and `Check for app updates`, which is Check now ([Menu bar menu](menu-bar.md#app-updates)). Restart from the menu works with no window open.
- **Dismiss** hides the notice until the next launch. Settings still shows the ready update with its own Restart.

## Install at quit

Quitting by any route installs a ready update once the engine has drained its work. `SkillBinder.app` is renamed to `.skillbinder-old-<running version>.app`, then the staged bundle to `SkillBinder.app`; if the second rename fails, the original is renamed back, the running version stays, and the failure is logged, and the next launch offers the update again while its bundle is there. Where the update staged in `<data>/app-update/`, only `Contents` moves: the bundle's to `<data>/app-update/.skillbinder-old-<running version>.Contents`, then the staged one into the bundle, with the same rollback. After Restart the app releases its instance lock and runs `open -n` on `SkillBinder.app`, which is the new version, or the old one when the install failed. The next launch removes `.skillbinder-old-*` and any partial staging in the staging folder, and any staged bundle that is not the saved ready version.

## Windows

The setup program (`skillbinder-<version>-x86_64-pc-windows-msvc-setup.exe`, Inno Setup 6, `packaging/windows/skillbinder.iss`) installs for the current user with no administrator prompt into `%LOCALAPPDATA%\Programs\SkillBinder`, adds a SkillBinder entry to the Start menu, and registers an uninstaller under Settings › Apps. Uninstalling removes only what setup installed, so `%LOCALAPPDATA%\SkillBinder`, the user's data and library, stays. An app update is the same program: only a copy with Inno's `unins000.exe` beside its executable updates in place, so a development build, or a copy unpacked by hand, never runs a setup program that would install over another copy.

A check that finds a newer version downloads its setup program into `<data>/updates/<version>/archive` with the same size and SHA-256 checks as macOS; the signed manifest is the only proof of the publisher, since the program is not code-signed. The verified program becomes `<data>/updates/.skillbinder-update-<version>.exe`, and the update is ready, with the same notice, Settings row, Restart, Dismiss, and channel rules as on macOS. At launch, the download folders are removed and the staged program is kept while it is the saved ready version and newer than the running one.

At quit, once the engine drained, the app starts the staged program detached: `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /WAITPID=<pid>`, plus `/RELAUNCH=1` after Restart, and exits. Setup waits up to 60 seconds for that process to exit, installs over the old version, keeping the Start menu entry and the uninstaller, and opens the new version only after Restart. While the app still runs after the wait, setup ends without changing anything, and the next launch offers the update again; once the new version runs, a launch removes the staged program: the first one after Quit, but after Restart the one after that, since setup is still running when it opens the new version and Windows won't delete a running program. If the program does not start, the failure is logged, and Restart opens the running version again. A quit caused by logging off or shutting down (`SM_SHUTTINGDOWN`) starts nothing, since Windows could end setup halfway; the update stays ready and installs at the next quit.

## Linux

The release is one AppImage, `skillbinder-<version>-x86_64.AppImage` ([releases](../../release.md)). Its runtime names the file in `$APPIMAGE`, and that file is what an update replaces, wherever the user keeps it, `~/Applications` included. Without `$APPIMAGE`, as in a development build, the copy is NotInstalled; in a folder the user can't write, it is NotWritable. Both are download-only.

A check that finds a newer version downloads its AppImage with the same size and SHA-256 checks as the other platforms; the signed manifest is the only proof of the publisher. The verified file is copied beside the running one as `.skillbinder-update-<version>`, marked executable (0755), and the update is ready, with the same notice, Settings row, Restart, Dismiss, and channel rules as on macOS. At quit the running AppImage is renamed to `.skillbinder-old-<running version>.AppImage` and the staged one to its name, renaming back if the second rename fails; Linux lets a running file be renamed, as the running app keeps the old file open through its mount. After Restart the app releases its instance lock and starts the file at `$APPIMAGE`, the new version. The next launch removes the old file. The file keeps its name, which still names the version first downloaded, so the applications-menu entry keeps working.

The first launch as an AppImage asks once whether to add SkillBinder to the applications menu (see [Setup and shell](setup-and-shell.md)). Add writes `skillbinder.desktop` under `$XDG_DATA_HOME/applications`, or `~/.local/share/applications`, with `Exec` set to the quoted `$APPIMAGE` path and `StartupWMClass=skillbinder`, the window's app id, so the dock groups the window under it; the 256-pixel icon goes to `icons/hicolor/256x256/apps/skillbinder.png` beside it. Each file is written beside its place and renamed into it. Either answer is saved as the device setting `applications_menu_added`, and the app never asks again; there is no Settings row to ask again (A10).

## After an update

The first launch of a version newer than the last one that ran shows the change toast "Updated to SkillBinder 0.2.0" with Release notes, which opens the release page the manifest named, or the GitHub release page of that version. It shows once, after onboarding. A first launch with no earlier version recorded shows none.

## Verification

Domain tests run on every platform with a fixture bundle whose archive is its executable and nothing signed (`UpdatePayload::Executable`): a wrong SHA-256 is discarded (AC3.1), quit swaps the bundle, a failed second rename restores it, and the next launch cleans up (AC3.2), and in a read-only fixture Applications folder (`app_updates_contents.rs`) a writable bundle swaps its `Contents` the same way, writing nothing in that folder, while a read-only bundle is download-only, a newer manifest replaces the staged bundle and a switch to Stable discards a staged beta (AC3.3). On macOS a test also stages a real disk image and sees `codesign` refuse its unsigned bundle and the image detach. The packaged checks AC3.5 to AC3.7 need two notarized builds and are recorded in the [native gate](../../native-gate.md) when run.

Linux domain tests run on every Unix with AppImages that are only text (`UpdatePayload::AppImage`): the staged file is executable and swaps in at Restart, the next launch removes the old one, an AppImage in a read-only folder is NotWritable and a copy without `$APPIMAGE` NotInstalled (AC5.3), and Add writes the entry and icon under the fixture's `~/.local/share` while either answer is never asked again (AC5.2). The packaged checks AC5.1 and AC5.4 need Ubuntu 22.04 and 24.04 and two AppImages, and are recorded in the native gate when run.

Windows domain tests run on every platform too, with a fixture `skillbinder.exe` and setup programs that are only text (`UpdatePayload::Setup`): a copy without `unins000.exe` is download-only (NotInstalled), a staged setup program waits in application data across launches, the silent command line always waits for the app and relaunches only after Restart, a quit as the session ends starts nothing, and a setup program that does not start reopens the app after Restart (AC4.2). The packaged checks AC4.1 and AC4.3 need a Windows machine and two setup programs, and are recorded in the native gate when run.
