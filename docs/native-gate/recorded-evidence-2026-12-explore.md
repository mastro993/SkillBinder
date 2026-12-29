# Recorded evidence, December 2026: Explore on Rune

## Explore, its dialogs, and Show in Library (#337)

On 2026-12-28, a macOS ARM64 session drove the real app on a synthetic world through Rune's inspector, drawn offscreen by a local launch flag that is not in the repository. The world's catalog and skills.sh answers came from fixture folders, and its Git configuration sent the catalog's URLs to local repositories.

- **Search.** "pdf" listed three local results at once, then three from skills.sh under "Searching skills.sh", with a chip for each source.
- **Detail dialog.** A card and a row opened it on its close button. It showed About, the file tree, whose folders expand, Details, and SKILL.md, and Escape gave focus back to the card or the row, also after a skills.sh result's folder was found.
- **Install.** From the dialog, it ended in "In library" and "Installed pdf-tools"; Show in Library opened Library on the skill with its New chip, which opening its page cleared. The error lines read "Couldn't find this skill in ferrous/pdf-kit", "Couldn't install: no connection.", and "Couldn't install. Check your access to inkwell/skills.".
- **Your repositories.** Add repository read "Not a Git URL", "Listing…", and "acme/team-skills · 14 skills" before Add, and the new row opened expanded. Install all ended in "Installed 13 · 1 failed" and kept "Install all (1)". Remove asked first, and Undo brought the repository back with its listing.
- **Private repository.** A local HTTP server that asks for a password stood in for one. With no saved credential nothing asked for one and the dialog read "Couldn't reach this repository. Check the URL and your Git access."; with one in Git's `store` helper it listed 14 skills and added them.
- **Catalog and Git states.** Offline, no Git, both at once, and "Couldn't load the catalog", whose Retry loaded it. Without Git the dialogs read "Preview needs Git" and "Adding a repository needs Git".
- **Light mode and the smallest window.** At 860 × 588 the Trending tiles first let "In library" run past their edge; now the installs shorten, which a headless test covers.

The renderer smoke, also offscreen, passed with Explore's steps and skipped only Sync. Rune's accessibility audit of the page, with contrast, found only targets under 24 points, at rune-kit's own sizes, and labels that say more than the visible text.

Offscreen, a snapshot that arrives with no input is drawn only at the next input, as recorded for [Settings](recorded-evidence-2026-12-settings.md).

Not run: [checklist](interaction-checklist.md) row 17, which needs a person at the screen: a real private host with the keychain or an SSH key, the browser, the live catalog and skills.sh, and Git's real installer; VoiceOver; Windows and Linux beyond what CI runs.
