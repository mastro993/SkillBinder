//! The detail dialog's file list: Kit's tree, folders first and collapsed, each with how many
//! files it holds; files are not openable.

use crate::state::State;
use rune::{El, Icon};
use rune_kit::{FileNode, FileTree, Kit, Tree, TreeItem, TreeModel, TreeStyle};
use skillbinder_design::explore::{TREE_INDENT, TREE_ROW};
use skillbinder_design::icons::{BOOK, FOLDER, SOURCE_CODE};
use skillbinder_design::tokens::text as style;
use skillbinder_proto::CatalogPreview;
use std::sync::Arc;

/// The tree of `files`, each a `/`-separated path under the skill's folder.
pub(super) fn tree(files: &[String]) -> TreeModel<FileNode<()>> {
    FileTree::new()
        .compact_folders(false)
        .key("explore-detail-tree")
        .build(files.iter().map(|path| (path, ())))
}

/// The tree of `preview`'s files, as tall as its visible rows, since the dialog scrolls rather
/// than the tree.
pub(super) fn view(s: &State, preview: &Arc<CatalogPreview>, k: &Kit) -> El {
    let mut look = TreeStyle::from_kit(k)
        .label(style::MONO_SM, k.c.text_base, k.c.text_base)
        .chevron(k.glyph.chevron_down);
    look.row_height = TREE_ROW;
    look.indent = TREE_INDENT;
    look.selected = k.c.hover;
    let rows = s.preview.files.visible_len();
    let preview = Arc::clone(preview);
    Tree::new(
        |s: &State| &s.preview.files,
        |s: &mut State| &mut s.preview.files,
        FileNode::label,
    )
    .row(move |node, _| row(node, &preview.files))
    .style(look)
    .name("Files")
    .build(s, k)
    .h(rows as f32 * TREE_ROW)
}

fn row(node: &FileNode<()>, files: &[String]) -> TreeItem {
    let item = TreeItem::new(node.name.as_str()).icon(art(node));
    match node.dir {
        true => item.badge(held(&node.path, files).to_string()),
        false => item,
    }
}

fn art(node: &FileNode<()>) -> &'static Icon {
    if node.dir {
        &FOLDER
    } else if node.name.ends_with(".md") || node.name.ends_with(".txt") {
        &BOOK
    } else {
        &SOURCE_CODE
    }
}

/// How many of `files` the folder at `folder` holds, at any depth.
fn held(folder: &str, files: &[String]) -> usize {
    let inside = |path: &&String| {
        let rest = path.strip_prefix(folder);
        rest.is_some_and(|rest| rest.starts_with('/'))
    };
    files.iter().filter(inside).count()
}

#[cfg(test)]
mod tests {
    use super::{held, tree};

    #[test]
    fn folders_come_first_and_collapsed_with_the_files_they_hold() {
        let files = [
            "SKILL.md",
            "scripts/check.sh",
            "rules/style.md",
            "AGENTS.md",
            "rules/deep/naming.md",
            "rules-old.md",
        ]
        .map(str::to_owned);
        let tree = tree(&files);
        let top: Vec<_> = tree.children(None).collect();
        assert_eq!(
            top,
            ["rules", "scripts", "AGENTS.md", "rules-old.md", "SKILL.md"]
        );
        let rules: Vec<_> = tree.children(Some("rules")).collect();
        assert_eq!(rules, ["rules/deep", "rules/style.md"]);
        assert_eq!(tree.visible_len(), top.len(), "folders start collapsed");
        assert_eq!(held("rules", &files), 2);
        assert_eq!(held("rules/deep", &files), 1);
    }
}
