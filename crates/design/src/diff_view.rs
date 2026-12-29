//! Organism. A patch's files in one scrolling list, unified, over rune-kit's `DiffView`: each
//! file under a sticky header with a fold chevron, its mark (A added, M changed, D removed), its
//! path, its change of mode, such as a script made executable, how many of its changed lines are
//! too long to show in full, and its figures. A line shows its old and new numbers, a `+` or `−`,
//! and the kit's change background. Long lines scroll sideways under the numbers, while the
//! headers, the notes, and the fold rows' words stay in sight, and a long unchanged stretch folds
//! into one row that unfolds on a press. The window's state keeps the [`DiffState`], and
//! [`changed_files`] reads the patch into one off the UI thread.

use crate::icons::{ARROW_DOWN, ARROW_RIGHT};
use crate::tokens::{icon as glyph, radius, space, text as style};
use rune::{Color, El, Tx, col, icon, row, text};
use rune_kit::diff::{
    self, DiffRowKind, DiffRowMeta, DiffState, DiffView, Expand, FileDiff, FileStatus, LineKind,
    PreparedDiff,
};
use rune_kit::{IconButton, IconButtonVariant, Kit};

/// Unchanged lines kept around each change.
const CONTEXT: u32 = 3;
/// The bytes of a line the kit draws, once a tab fills up to the next stop of [`TAB`] columns.
const DRAWN: usize = 4096;
const TAB: usize = 4;
const HEADER_HEIGHT: f32 = space::CONTROL_MD + space::MD;

/// `patch`'s files, ready to show. The patch is text from an author the app does not trust, and
/// the kit drops terminal escapes with what they enclose, and the carriage return a line ends in,
/// so these characters show as `␛` and `␍` and hide nothing.
pub fn changed_files(patch: &str) -> PreparedDiff {
    let patch = patch.replace('\u{1b}', "␛").replace('\r', "␍");
    PreparedDiff::new(diff::parse_folded(&patch, CONTEXT))
}

/// A window's state that keeps the diff the window shows.
pub trait KeepsDiff: 'static {
    /// The diff, to draw.
    fn diff(&self) -> &DiffState;
    /// The diff, to fold and scroll.
    fn diff_mut(&mut self) -> &mut DiffState;
    /// Why the file at `file` shows no lines, when the state knows. Without one, it reads as an
    /// empty file or a change of mode.
    fn file_note(&self, file: usize) -> Option<String>;
}

/// The files of `s`'s diff, keyed `key`, filling the height given. A file's chevron is keyed
/// `fold-{file}`, its folded lines `unfold-{file}-{gap}`.
pub fn diff_view<S: KeepsDiff>(key: &str, s: &S, k: &Kit) -> El {
    let view = DiffView::new(S::diff, S::diff_mut).code_font(style::MONO_SM);
    let files = 0..s.diff().files().len();
    let gutters: Vec<f32> = files
        .map(|file| view.annotation_gutter_w(s.diff(), file))
        .collect();
    let (header_kit, note_kit, row_kit) = (k.clone(), k.clone(), k.clone());
    let list = view
        .key(key)
        .header_height(HEADER_HEIGHT)
        .file_header(move |s, file, collapsed| header::<S>(s.diff(), file, collapsed, &header_kit))
        .file_note(move |s, file| {
            let words = s.file_note(file);
            let words = words.unwrap_or_else(|| no_lines(&s.diff().files()[file]).to_owned());
            note(words, &note_kit)
        })
        .decorate_row(move |s, row, el| match row.kind {
            DiffRowKind::Gap(gap) => unfold::<S>(s.diff(), row.file, gap, &row_kit),
            DiffRowKind::Line => signed(row, gutters[row.file], el, &row_kit),
            DiffRowKind::FileHeader | DiffRowKind::FileNote => el,
        })
        .scroll_bar(true)
        .build(s, k);
    col()
        .key(format!("{key}-frame"))
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .radius(radius::MD)
        .clip_rounded(radius::MD)
        .border(1.0, k.c.border_base)
        .child(list)
}

fn header<S: KeepsDiff>(diff: &DiffState, file: usize, collapsed: bool, k: &Kit) -> El {
    let changed = &diff.files()[file];
    let path = changed.path();
    let (added, removed) = (changed.additions(), changed.deletions());
    let (mark, name, tone) = match changed.status {
        FileStatus::Added => ("A", "Added", k.c.success.fg),
        FileStatus::Deleted => ("D", "Removed", k.c.danger.fg),
        FileStatus::Modified | FileStatus::Renamed | FileStatus::Copied => {
            ("M", "Changed", k.c.warning.fg)
        }
    };
    let (chevron, action) = if collapsed {
        (&ARROW_RIGHT, "Expand")
    } else {
        (&ARROW_DOWN, "Collapse")
    };
    let fold = IconButton::new(chevron)
        .variant(IconButtonVariant::GhostMuted)
        .label(format!("{action} {path}"))
        .on_press(move |s: &mut S, tx: &mut Tx| toggle(s.diff_mut(), file, tx))
        .build(k)
        .key(format!("fold-{file}"))
        .expanded(!collapsed);
    let mono = |words: String, tone: Color| text(words).font(style::MONO_SM).color(tone);
    let line = || col().w_full().h(1.0).fill(k.c.border_base).a11y_hidden();
    let content = row()
        .w_full()
        .grow(1.0)
        .px(space::MD)
        .gap(space::MD)
        .items_center()
        .child(fold)
        .child(mono(mark.to_owned(), tone).label(name))
        .child(
            mono(path.to_owned(), k.c.text_base)
                .truncate_head()
                .min_w(0.0)
                .grow(1.0),
        )
        .children(mode_change(changed).map(|change| mono(change, k.c.text_muted)))
        .children(
            cut_lines(changed).map(|cut| text(cut).font(style::CAPTION).color(k.c.warning.fg)),
        )
        .child(figures(added, removed, k));
    col()
        .w_full()
        .h(HEADER_HEIGHT)
        .fill(k.c.layer_01)
        .children((file > 0).then(line))
        .child(content)
        .child(line())
}

/// `+additions −deletions` in their tones.
pub fn figures(additions: usize, deletions: usize, k: &Kit) -> El {
    let figure = |sign: char, count: usize, tone| {
        text(format!("{sign}{count}"))
            .font(style::MONO_SM)
            .color(tone)
    };
    row()
        .gap(space::SM)
        .child(figure('+', additions, k.c.success.fg))
        .child(figure('−', deletions, k.c.danger.fg))
}

/// Folds or unfolds `file`, whose header may be the one stuck over the list's top.
fn toggle(diff: &mut DiffState, file: usize, tx: &mut Tx) {
    let stuck = diff.sticky_file() == Some(file);
    diff.set_collapsed(file, !diff.collapsed(file));
    if stuck {
        diff.scroll_to_file(file, tx);
    }
}

/// The unchanged lines folded before the change at `gap`; a press shows them all.
fn unfold<S: KeepsDiff>(diff: &DiffState, file: usize, gap: usize, k: &Kit) -> El {
    let hidden = diff.hidden(file, gap).unwrap_or(0);
    let words = match hidden {
        1 => "1 unchanged line".to_owned(),
        count => format!("{count} unchanged lines"),
    };
    let button = row()
        .key(format!("unfold-{file}-{gap}"))
        .w_full()
        .h(space::CONTROL_MD)
        .px(space::LG)
        .items_center()
        .fill(k.c.hover)
        .hover(k.c.pressed)
        .role("button")
        .label(format!("Show {words}"))
        .focusable(true)
        .on_press(move |s: &mut S, _: &mut Tx| s.diff_mut().expand(file, gap, Expand::All))
        .child(
            row()
                .gap(space::MD)
                .items_center()
                .sticky_left(space::LG)
                .child(
                    icon(&ARROW_RIGHT, glyph::SM)
                        .color(k.c.text_muted)
                        .a11y_hidden(),
                )
                .child(text(words).font(style::CAPTION).color(k.c.text_muted)),
        );
    // The list keys the row itself.
    col().w_full().child(button)
}

/// `line` with its `+` or `−`, for a line only one side has, in the inset the kit leaves between
/// the numbers, `gutter` wide, and the text.
fn signed(line: DiffRowMeta, gutter: f32, el: El, k: &Kit) -> El {
    let (sign, tone) = match (line.old_line, line.new_line) {
        (None, Some(_)) => ("+", k.c.success.fg),
        (Some(_), None) => ("−", k.c.danger.fg),
        (Some(_), Some(_)) | (None, None) => return el,
    };
    let sign = text(sign).font(style::MONO_SM).color(tone).a11y_hidden();
    el.child(sign.key("sign").absolute(gutter, 0.0))
}

fn note(words: String, k: &Kit) -> El {
    let words = text(words).font(style::CAPTION).color(k.c.text_muted);
    row()
        .w_full()
        .px(space::LG)
        .py(space::MD)
        .child(words.sticky_left(space::LG))
}

/// `mode 100644 → 100755`, when `file` changes its mode.
fn mode_change(file: &FileDiff) -> Option<String> {
    let (old, new) = (file.old_mode.as_ref()?, file.new_mode.as_ref()?);
    (old != new).then(|| format!("mode {old} → {new}"))
}

/// How many of `file`'s changed lines the kit cuts, ending them in `…`, if it cuts any.
fn cut_lines(file: &FileDiff) -> Option<String> {
    let changed = file.hunks.iter().flat_map(|hunk| &hunk.lines);
    let changed = changed.filter(|line| line.kind != LineKind::Context);
    match changed.filter(|line| drawn(&line.text) > DRAWN).count() {
        0 => None,
        1 => Some("1 line too long to show in full".to_owned()),
        count => Some(format!("{count} lines too long to show in full")),
    }
}

/// The bytes the kit draws `line` in, if it cuts nothing.
fn drawn(line: &str) -> usize {
    let (mut columns, mut bytes) = (0, 0);
    for character in line.chars() {
        let fill = match character {
            '\t' => TAB - 1 - columns % TAB,
            _ => 0,
        };
        columns += 1 + fill;
        bytes += character.len_utf8() + fill;
    }
    bytes
}

/// Why `file` has no lines when the caller does not know.
fn no_lines(file: &FileDiff) -> &'static str {
    match mode_change(file) {
        Some(_) => "Only the file's mode changes",
        None => "Empty file",
    }
}

/// A diff alone, for the tests and the story.
#[cfg(any(test, feature = "native-test"))]
impl KeepsDiff for DiffState {
    fn diff(&self) -> &DiffState {
        self
    }

    fn diff_mut(&mut self) -> &mut DiffState {
        self
    }

    fn file_note(&self, file: usize) -> Option<String> {
        let binary = self.files().get(file)?.binary;
        binary.then(|| "Binary file changed".to_owned())
    }
}

/// A patch with a file of each kind a review shows, for the tests and the story.
#[cfg(any(test, feature = "native-test"))]
pub(crate) const SAMPLE: &str = "\
diff --git a/SKILL.md b/SKILL.md
--- a/SKILL.md
+++ b/SKILL.md
@@ -1,11 +1,12 @@
 ---
 name: pdf
-description: Reads PDFs
+description: Reads and fills PDFs
+license: MIT
 ---
 # PDF
 
 Read a PDF.
 
 1. Open it.
 2. Read each page.
 3. Say what it holds.
diff --git a/form.pdf b/form.pdf
Binary files a/form.pdf and b/form.pdf differ
diff --git a/notes.md b/notes.md
deleted file mode 100644
--- a/notes.md
+++ /dev/null
@@ -1,1 +0,0 @@
-Old notes.
diff --git a/scripts/fill.py b/scripts/fill.py
new file mode 100644
--- /dev/null
+++ b/scripts/fill.py
@@ -0,0 +1,1 @@
+fill()
diff --git a/scripts/read.py b/scripts/read.py
old mode 100644
new mode 100755
";

#[cfg(test)]
mod tests {
    use super::{SAMPLE, changed_files, diff_view};
    use crate::kit::kit;
    use crate::testing::window;
    use rune::{Cx, El, Runtime};
    use rune_kit::diff::DiffState;

    fn view(diff: &DiffState, cx: &mut Cx<DiffState>) -> El {
        let list = diff_view("diff", diff, &kit(cx.system_dark()));
        rune::col().w_full().h_full().child(list)
    }

    fn sample(dark: bool) -> Runtime<DiffState> {
        window(|| changed_files(SAMPLE).into_state(), view, dark)
    }

    fn press(rt: &mut Runtime<DiffState>, key: &str) {
        rt.click(key);
        rt.frame(0.0);
    }

    /// What the elements in `role` read, in order.
    fn read(rt: &Runtime<DiffState>, role: &str) -> Vec<String> {
        let elements = rt.elements().into_iter();
        let of_role = elements.filter(|e| e.role == role && !e.exiting);
        of_role.filter_map(|e| e.accessible_name).collect()
    }

    #[test]
    fn each_file_shows_its_mark_path_and_figures_in_both_modes() {
        for dark in [false, true] {
            let rt = sample(dark);
            assert_eq!(
                read(&rt, "heading"),
                [
                    "SKILL.md, 2 added, 1 removed",
                    "form.pdf, 0 added, 0 removed",
                    "notes.md, 0 added, 1 removed",
                    "scripts/fill.py, 1 added, 0 removed",
                    "scripts/read.py, 0 added, 0 removed",
                ]
            );
            let elements = rt.elements();
            let marks: Vec<_> = elements
                .iter()
                .filter(|e| {
                    matches!(
                        e.accessible_name.as_deref(),
                        Some("Added" | "Changed" | "Removed")
                    )
                })
                .filter_map(|e| e.text.as_deref())
                .collect();
            assert_eq!(marks, ["M", "M", "D", "A", "M"]);
            let texts = read(&rt, "text");
            for shown in ["+2", "−1", "+0", "−0", "scripts/fill.py"] {
                assert!(texts.iter().any(|text| text == shown), "{shown}: {texts:?}");
            }
        }
    }

    #[test]
    fn a_line_only_one_side_has_carries_its_sign() {
        let rt = sample(false);
        let elements = rt.elements();
        let signs = elements.iter().filter(|e| e.key.as_deref() == Some("sign"));
        let signs: Vec<_> = signs.filter_map(|e| e.text.as_deref()).collect();
        assert_eq!(signs, ["−", "+", "+", "−", "+"]);
    }

    #[test]
    fn a_file_without_lines_says_why() {
        let texts = read(&sample(false), "text");
        for why in ["Binary file changed", "Only the file's mode changes"] {
            assert!(texts.iter().any(|text| text == why), "{why}: {texts:?}");
        }
    }

    #[test]
    fn a_change_of_mode_shows_beside_changed_lines_too() {
        const PATCH: &str = "diff --git a/a.sh b/a.sh\nold mode 100644\nnew mode 100755\n--- a/a.sh\n+++ \
                     b/a.sh\n@@ -1,1 +1,1 @@\n-one\n+two\n";
        let rt = window(|| changed_files(PATCH).into_state(), view, false);
        let texts = read(&rt, "text");
        assert!(texts.iter().any(|text| text == "mode 100644 → 100755"));
        assert_eq!(read(&rt, "listitem").len(), 2, "both lines show");
    }

    #[test]
    fn unchanged_lines_fold_until_pressed() {
        let mut rt = sample(false);
        let last = "unchanged line 12: 3. Say what it holds.";
        assert!(!read(&rt, "listitem").iter().any(|line| line == last));
        press(&mut rt, "unfold-0-1");
        assert!(read(&rt, "listitem").iter().any(|line| line == last));
    }

    #[test]
    fn a_long_line_scrolls_sideways_while_its_file_and_notes_stay() {
        let long = || {
            let line = format!("license: MIT{}", " or MIT".repeat(60));
            changed_files(&SAMPLE.replace("license: MIT", &line)).into_state()
        };
        let mut rt = window(long, view, false);
        let left = |rt: &Runtime<DiffState>, start: &str| {
            let elements = rt.elements();
            let shown = elements.iter().find(|e| {
                e.role == "text"
                    && e.text
                        .as_deref()
                        .is_some_and(|text| text.starts_with(start))
            });
            shown.map_or_else(|| panic!("{start} is not drawn"), |e| e.rect[0])
        };
        let stays = ["SKILL.md", "5 unchanged lines", "Binary file changed"];
        let before = stays.map(|text| left(&rt, text));
        let line = left(&rt, "license");
        rt.update(|_, tx| tx.scroll_to_x("scroll", 200.0));
        rt.frame(1.0);
        assert_eq!(stays.map(|text| left(&rt, text)), before);
        assert!((left(&rt, "license") - line + 200.0).abs() < 1.0);
    }

    #[test]
    fn a_changed_line_the_kit_cuts_is_said_in_its_files_header() {
        fn of(line: &str) -> DiffState {
            changed_files(&SAMPLE.replace("fill()", line)).into_state()
        }
        let drawn = |rt: &Runtime<DiffState>| {
            let elements = rt.elements().into_iter();
            let texts: Vec<_> = elements.filter_map(|e| e.text).collect();
            let has = |end: &str| texts.iter().any(|text| text.ends_with(end));
            (has("a…"), has("1 line too long to show in full"))
        };
        let whole = window(|| of(&"a".repeat(4096)), view, false);
        assert_eq!(drawn(&whole), (false, false));
        // A tab ends at the next stop of four columns, so this is 4,096 bytes drawn.
        let tabbed = window(|| of(&"abc\t".repeat(1024)), view, false);
        assert_eq!(drawn(&tabbed), (false, false));
        let cut = window(|| of(&"a".repeat(4097)), view, false);
        assert_eq!(drawn(&cut), (true, true));
    }

    #[test]
    fn a_files_chevron_hides_and_shows_its_lines() {
        let mut rt = sample(false);
        let added = "added line 1: fill()";
        press(&mut rt, "fold-3");
        assert!(!read(&rt, "listitem").iter().any(|line| line == added));
        press(&mut rt, "fold-3");
        assert!(read(&rt, "listitem").iter().any(|line| line == added));
    }

    #[test]
    fn a_character_rune_drops_shows_and_hides_nothing_after_it() {
        let patch = "diff --git a/a.md b/a.md\n--- a/a.md\n+++ b/a.md\n@@ -1,1 +1,3 @@\n\
            -one\n+one\r\n+two\u{1b}]0;\n+three\n";
        let files = changed_files(patch).into_files();
        let lines: Vec<&str> = files
            .iter()
            .flat_map(|file| &file.hunks)
            .flat_map(|hunk| &hunk.lines)
            .map(|line| line.text.as_str())
            .collect();
        assert_eq!(lines, ["one", "one␍", "two␛]0;", "three"]);
    }
}
