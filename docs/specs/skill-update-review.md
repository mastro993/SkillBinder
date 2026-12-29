# Review a skill's changes before updating it

ADR: [0037](../adr/0037-updating-one-skill-shows-its-changes-first.md), which reverses "Update and Update all apply at once, without review" for one skill's Update. Design: [docs/design/skill-update-diff](../design/skill-update-diff/README.md) (decisions R1–R13). Glossary: [domain.md](../agents/domain.md). Builds on ADR 0005 (records and sources) and the command line's updates ([command-line-updates](../features/native/command-line-updates.md)).

## Problem

Update replaces a library skill's content with its source's current content at once. The user sees what changed only after it has landed. A skill is instructions that agents follow, so an unseen update is a supply-chain risk.

## Outcome

The user clicks Update on `pdf` and sees, before anything is written, that its update changes `SKILL.md` and `scripts/extract.py`, adds `scripts/fill_form.py`, and removes `reference.md`, line by line. They click Update, and exactly those changes land, or they click Cancel and nothing changes. We know it works when every file the update would change shows in the dialog, and what lands always equals what was shown.

## Scope

In:
- A review dialog behind Update on one skill: its page header, and its row's or tile's context menu in Library.
- Reloading the review when the source or the library content moved before Update.
- `skillbinder update <slug>… --diff` and the MCP server's `update_skills` `diff` action, both read-only.

Out:
- Update all, wherever it runs, which stays unreviewed.
- Choosing or editing individual changes.
- Reinstall, which restores recorded content and has nothing new to review.
- Screens for editing a source.

## Decisions

1. Update on one skill always opens the review, and nothing is written until Update is clicked in it (user).
2. Update all stays unreviewed, from Library's header, the menu bar menu, `update --all`, and the MCP server (user).
3. `update <slug>… --diff` and MCP `update_skills` `diff` show the changes and write nothing. `update <slug>` keeps applying without asking (user).
4. The layout is variant A "Stacked files": every changed file in one scrolling list, unified lines (user; R1).
5. When the source or the library content moved between the review and Update, the dialog shows the newest changes and the user clicks Update again (user; R9).

## Assumptions

- **A1** The review compares the skill's current library content with the fetched content, so a drifted skill's local edits show as removed lines, under a warning (R8). *If wrong:* compare the recorded content, and warn without showing the edits.
- **A2** Every entry point keeps the label "Update" (R13). *If wrong:* "Update…" on the context menu and buttons.
- **A3** A binary file, and a text file over 128 KiB on either side (the skill page's preview limit), show one line instead of their lines. All changes together are capped at 4 MiB of patch, and files past the cap are listed without lines (R5). *If wrong:* other limits.
- **A4** Renames show as a removed file and an added file. *If wrong:* detect renames.
- **A5** After Update, the dialog closes and the page shows today's "Updated 1 · 0 failed" or "Couldn't update: <reason>" (R11). *If wrong:* keep the dialog open with the error.
- **A6** `update <slug>… --diff` prints, for each named skill with an update, a header line (`pdf: github.com/anthropics/skills · skills/pdf · 5 files changed, +29 −8`) and then its patch, in plain text. With `--json` it prints the reviews. A named skill without an update gets "<slug> has no update.". The flag conflicts with `--all`. *If wrong:* other output.
- **A7** `--diff` and the `diff` action need Git (command line rule 5). They answer while a change runs, and the engine runs them after it.
- **A8** A file's executable bit is part of its content in the patch (`old mode`, `new mode`), and the file's header in the dialog shows it as "mode 100644 → 100755".

## Behavior

1. **Open.** Update on one skill opens the review dialog in its Fetching state (R7). The engine fetches the source into the update cache, checks the skill's folder out into staging, and inspects it as Update does.
2. **Refusals.** Content an update would refuse (blocked, invalid skill metadata, no files, a submodule, over 5,000 entries, the source no longer holding the skill) shows the update's own text in the Couldn't fetch notice, without Retry (R10). A fetch failure shows Git's reason with Retry.
3. **Changes.** The dialog lists every added, changed, and removed file, sorted by path, with the summary under the title (R2–R5). An unchanged file is not listed.
4. **Drift.** When the skill has drifted, the warning notice shows above the files (R8, A1).
5. **Update.** Update fetches the source again and checks it out.
   - When the fetched tree equals the reviewed tree and the library content's digest equals the reviewed digest, it replaces the skill exactly as Update does today: one journal, the new record, managed copies rewritten, and a scan.
   - Otherwise it writes nothing and returns the new review from that checkout. The dialog shows it with the source-moved notice (R9).
6. **Cancel.** Cancel, Escape, the backdrop, and the close button discard the review. The staging checkout is removed when the review is built, so nothing is left behind.
7. **Busy.** While a blocking change, an import, Update all, or a Git operation runs, the page's and menu's Update stay inactive, as today. In an open review, Update is inactive while one of these runs, and it becomes active again when the change ends.
8. **Command line.** `update <slug>… --diff` and `update_skills` `diff` build the same reviews and print them (A6). They hold nothing and change nothing.

## Design

```mermaid
sequenceDiagram
  participant UI as Review dialog
  participant C as Client
  participant E as Engine worker
  UI->>C: review_update(pdf)
  C->>E: fetch, checkout, diff (similar)
  E-->>UI: UpdateReview {from digest, to tree, files, patch}
  UI->>C: update_reviewed(pdf, from, to)
  C->>E: fetch, checkout, compare
  alt unchanged
    E-->>UI: Updated(outcome)
  else moved
    E-->>UI: Moved(new UpdateReview)
  end
```

- **Proto** (decisions 1, 5): `UpdateReview { id, source, from, to, drifted, files: Vec<ReviewedFile>, patch }` where `from` is the library content's digest, `to` is the fetched tree, and `drifted` says the library content's tree differs from the skill's record when the review is built (R8). `ReviewedFile { path, change: Added | Changed | Removed, additions, deletions, shown: Lines | Binary { before, after } | TooLarge | PastCap }`. `ReviewedUpdate { id, from, to }`, and `ReviewedOutcome::{Updated(UpdateOutcome), Moved { moved: Source | Library, review }}`, `moved` choosing R9's notice. These are typed contracts with no I/O, in `crates/proto/src/update_review.rs`.
- **Engine** (behaviors 1–5): a new `crates/engine/src/sources/review.rs`.
  - `State::review_update(id)` reuses `update_skill`'s fetch, `checkout`, and `refusal`, and returns the review.
  - `State::update_reviewed(reviewed)` refactors `apply.rs`'s `update_skill` so that the checkout is compared with `from` and `to` before `replace`. A mismatch builds the review from the same checkout, with no second fetch.
  - The patch is built in-process with `similar` (a line diff over lines ending at `\n`, as rune-kit reads them, each text file's whole text as context so the dialog can unfold every stretch it folds past three lines, `diff --git a/<path> b/<path>` headers), and rune-kit's `diff::parse_folded` reads it. A file with a NUL byte in its first 8,000 bytes, or one that is not UTF-8, is binary, as Git decides. Paths are relative to the skill folder, with `/` separators.
  - Logs under `Area::Update`: `review built` with slug, files, and bytes, and `review moved`.
  - Workspace dependency `similar = "2.7"`, added to the engine's row in `xtask/src/graph.rs` (ADR 0037).
- **Client**: `Client::review_update(id)` and `Client::update_reviewed(reviewed)` on the runtime, like `update_skills`. `update_reviewed` refreshes and scans on `Updated`; the dialog then closes and the page shows the outcome, or the dialog shows a `Moved` review.
- **Design system** (R3–R4): the organism `crates/design/src/diff_view.rs`. `changed_files` reads a patch into rune-kit's `PreparedDiff`, off the UI thread, with an escape character shown as `␛` and a carriage return as `␍`, so that neither hides anything. `diff_view` draws rune-kit's `DiffView`, unified, its long lines scrolling sideways under the numbers, over a `DiffState` the window's state keeps and hands over through the trait `KeepsDiff`; the same trait says why a file shows no lines (R5). The file headers, the "<N> unchanged lines" rows, and the `+` and `−` signs are the crate's own, with the app's icons. It has headless tests, a story, and a README catalog row, and holds no slug or source.
- **UI** (R1–R13):
  - `crates/ui/src/dialogs/update_review.rs` holds the dialog, `DialogState::UpdateReview`. Its phase is `Fetching`, `Ready { review, moved, updating }`, or `Failed` with whether Retry can help. A fetch or an Update carries an attempt, so one that lands after its dialog closed, or after a newer one started, shows nothing.
  - While Update runs, the gate refuses other work and the dialog holds the page, so only its landing ends it (R11).
  - Changes whose patch does not hold exactly the listed files, in order, are refused with "These changes could not be shown.", so what the user approves is what the lines show.
  - A skill page's header (`pages/skill/header.rs`) and a row's or tile's menu in Library (`pages/library/skill_menu.rs`) open it, and get the focus back once it closes.
- **Command line and MCP** (behavior 8): `update` gains `--diff` (clap `conflicts_with = "all"`), a `Find` request that answers `Output::Reviews(ReviewsOutput { reviews: Vec<UpdateReview>, current })`, `current` naming the skills without an update; JSON names a review's `id` `slug`. `apps/cli/src/mcp/inputs/updates.rs` gains `diff`, with `skill_slugs`, which returns `reviews`.
- **Rollout**: no stored data, schema, or flag. Update's behavior changes in one release.

## Acceptance

Fixture: a local bare repository holds `skills/pdf`. The library's `pdf` records commit 1. Commit 2 changes `SKILL.md` and `scripts/extract.py`, adds `scripts/fill_form.py` and the binary `assets/form-sample.pdf`, and removes `reference.md`.

1. **Review.** Update on `pdf`'s page opens "Update pdf" with five files sorted by path, statuses A, M, and D, the right +/− figures, and "Binary file changed" for the PDF. Nothing in the library folder changes, and no staging folder is left.
2. **Apply.** Update in the dialog lands commit 2's content and record, rewrites `pdf`'s managed copies, and shows "Updated 1 · 0 failed".
3. **Cancel.** Cancel, then Escape after reopening, leave the library, its record, and its copies unchanged.
4. **Drift.** After a line is added to the library's `pdf/SKILL.md` outside SkillBinder, the review shows that line as removed, under the R8 warning.
5. **Source moved.** Commit 3 is pushed after the review opens. Update writes nothing and shows commit 3's changes with the R9 notice, and a second Update lands commit 3.
6. **Library moved.** A Pull changes `pdf` after the review opens. Update writes nothing and shows the changes now, with R9's library notice.
7. **Refusal.** A commit that breaks `SKILL.md`'s metadata shows the update's refusal text, without Retry, and Update inactive.
8. **Fetch failure.** With the remote moved away, the dialog shows "Couldn't fetch pdf's source: …" with Retry.
9. **Limits.** A 200 KiB text file shows "Too large to show (over 128 KiB)". A skill whose changes pass 4 MiB lists the rest as not shown.
10. **Update all.** Library's header, the menu, and `update --all` update without any dialog.
11. **Command line.** `skillbinder update pdf --diff` prints the header line and a patch that `git apply --check --directory=skills/pdf` accepts from the library's folder, and changes nothing. `--json` returns the review. `update pdf --diff --all` is a usage error. MCP `update_skills` `diff` returns the same reviews.
12. **Checks pass:** `cargo fmt --all --check`, workspace Clippy, `cccc .`, workspace tests, `cargo run -p xtask -- verify`, and a locked release build.

## Slices

1. **Review before Update in the window.**
   - Delivers: the proto types, `sources/review.rs` with the patch builder, `update_reviewed`, the client calls, the design system's diff view, and the review dialog behind every single-skill Update.
   - Checks: 1–10, 12.
   - Tests:
     - engine tests in `crates/engine/tests/updates.rs` against local bare remotes: the files and patch, binary and too-large entries, the cap, the source and library moving, refusals, and no staging left;
     - headless tests of the diff view in `crates/design` and of the dialog in `crates/ui/src/dialogs/update_review/tests.rs`;
     - a native check on a development world: open, Update, Cancel, and drift.
   - Docs: `docs/features/native/library-and-organization.md` (Skill updates), `library-rows.md` (the card and menu Update), the glossary's update entry, `docs/architecture/native.md` if state flow changes, and the design system README.
   - Depends on: nothing.
2. **Review from the command line and the MCP server.**
   - Delivers: `update <slug>… --diff`, `Output::Reviews`, and `update_skills` `diff`.
   - Checks: 11, 12.
   - Tests: `commands::tests` for the plan and output, `apps/cli` grammar tests, and `mcp::tests::tools` for the `diff` action's request and result.
   - Docs: `docs/features/native/command-line-updates.md`, `docs/features/native/mcp-server.md`, `docs/specs/command-line.md`'s table, and the command line skill's reference if it lists `update`.
   - Depends on: slice 1.
