# The Rune migration rewrites the UI in place on one branch, and main stays the GPUI reference

Moving the app to Rune (ADR 0043) touches every file that renders: 152 of the 233 source files in `crates/ui` use GPUI, and 88 of the 93 in `crates/design`. GPUI and Rune cannot share a window or an event loop, so no page can run on one while its neighbour runs on the other. The agreed terms: interface work is frozen on `main` for the migration; the work lives on the long-lived branch `chore/migrate-to-rune`; `main`'s engine, command line, and documentation changes are merged into it, never rebased; each unit is a draft pull request against the branch; the branch merges to `main` once whole, with the checks green on macOS, Windows, and Linux; and the release pipeline does not change.

**In place.** The branch has one `crates/ui`, one `crates/design`, and one lockfile.

- **Unit 1 is a tracer bullet.** It swaps the dependencies, deletes every GPUI module of `crates/ui` and `crates/design`, and lands one journey end to end on Rune: launch on a development world, the shell with the sidebar, one page, one dialog, the menu bar menu, a command over the socket, the smoke test, and quit with the drain. It also retargets the token generator (ADR 0045) and the automation (ADR 0046). The 81 files with no GPUI in them, which hold the snapshot queries, the menu model, the command plan and reads, and their plain tests, stay and keep passing.
- **A later unit ports one page or one flow.** Its source is the frozen file on `main` (`git show main:<path>`), read as the specification of layout, copy, and states; its design-crate components come with it.
- **An unported page is one arm.** `Route` is complete from unit 1: `crates/ui/src/native_view/route.rs` has no GPUI in it and moves as it is. The shell's `match` sends each route that has no page yet to one `unported(route)` view, which names the page and says it is not on this branch yet. The arm goes when the last page lands, and a destructuring `match` then has no wildcard left.

**What is green, and when.** Every unit pull request passes what `checks.yml` runs on any pull request: formatting, Clippy, `cccc`, the workspace tests, `xtask verify`, and the locked release build. Three things stay red until the end and say so by name: the done-check `.github/scripts/rune-migration-check.sh` (its lockfile part turns green in unit 1, its reference part when the last document is updated, its smoke part when every screen renders), the smoke test's full list of screens, and the native run on Windows and Linux, which `native.yml` runs only on `main` or on dispatch and which is dispatched on the branch before cut-over.

**Absorbing `main`.** `main` is merged into the branch at the start of each unit. Engine, protocol, client, command line, and documentation changes merge without conflict because the units do not edit them. A change on `main` that adds to `AppSnapshot` or the commands arrives as a compile error or a failing plain test on the branch, and the unit that merges it handles it. Interface files do not change on `main`, so the deleted GPUI modules do not conflict; if one does change, the merge reports a modify/delete conflict, and the change is re-applied to the Rune page.

## Considered Options

- Side by side, a new `crates/ui-rune` beside the GPUI crates until the last page, was rejected. It promises a running GPUI app on the branch to compare against, but frozen `main` already is that app, one `git worktree` away, built from its own lockfile. On the branch it costs a second desktop binary, both dependency trees in one lockfile (GPUI's has 924 packages), the GPUI-free modules moved into a shared crate both depend on, the graph policy and Clippy policy widened for crates that will be deleted, and the done-check red on its first line until the last day. It also keeps two homes for one concept, which is how they drift.
- A feature flag inside `crates/ui` choosing GPUI or Rune per build was rejected. Every shared module would carry `cfg` on its edges, and both builds would have to stay green on every unit.
- One pull request for the whole migration was rejected. It cannot be reviewed, and nothing runs until everything does.
- Porting on `main` behind the release was rejected. `main` ships nightly, and a build with unported pages would reach Beta users.
- Rebasing the branch onto `main` was rejected by the agreed terms: unit pull requests target the branch, and a rebase rewrites what they were reviewed against.
- Keeping the GPUI modules in the tree, uncompiled, as the porting reference was rejected. They are in `main`'s history at a fixed path, and dead files in the tree would fail the done-check's reference count without telling anyone which are left to port.

## Consequences

- From unit 1 until the last port, the branch runs but is not shippable: most routes show the unported view. Nothing is released from the branch.
- Visual comparison during a port is two worktrees: `main` run through today's `skillbinder-dev` skill and the branch through the retargeted one. Their development worlds are per checkout (ADR 0029), so both run at once.
- The unported view, its copy, and its test are deleted in the unit that ports the last page, with the done-check script itself at cut-over.
- The order of pages is free after unit 1, so units can run in parallel on pages that share no design-crate component; a shared component lands with the first page that needs it.
- The interface freeze on `main` is what keeps merges cheap. An urgent interface fix on `main` is made twice, once per toolkit, until cut-over.
