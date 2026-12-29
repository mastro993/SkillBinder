//! Molecule. A list row of a card, such as a setting or an agent: optional leading media, a
//! `title-sm` title over one muted line, whatever sits under them, and a control at its end. The
//! row itself is no control; Kit's `ListRow` is the one a press opens.

use crate::tokens::{space, text as style};
use rune::{El, col, row, text};
use rune_kit::Kit;

/// Digits of one width, so a value keeps its place as it changes.
const TABULAR: &str = "'tnum' 1";

/// A row keyed `key`, a group named by its title. The title is a text keyed `{key}-title`, and a
/// [`ListRow::detail`] one keyed `{key}-detail`.
pub struct ListRow {
    key: String,
    title: String,
    title_help: Option<String>,
    line: Line,
    leading: Option<El>,
    under: Vec<El>,
    end: End,
}

/// The line under the title.
enum Line {
    None,
    /// `caption` in the muted ink, cut short where the row is too narrow, when its tooltip
    /// shows it whole.
    Text(String),
    /// The caller's own, such as a path in monospace.
    Own(El),
}

/// What the row ends in.
enum End {
    None,
    Control(El),
    /// A value the user can't change, a text with this key.
    Fact(String, String),
}

impl ListRow {
    /// The row reading `title`.
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            title_help: None,
            line: Line::None,
            leading: None,
            under: Vec::new(),
            end: End::None,
        }
    }

    /// A tooltip on the title, such as what an agent calls a plugin.
    pub fn title_help(self, help: impl Into<String>) -> Self {
        Self {
            title_help: Some(help.into()),
            ..self
        }
    }

    /// A muted line under the title.
    pub fn detail(self, detail: impl Into<String>) -> Self {
        Self {
            line: Line::Text(detail.into()),
            ..self
        }
    }

    /// `line` under the title, drawn by the caller.
    pub fn line(self, line: El) -> Self {
        Self {
            line: Line::Own(line),
            ..self
        }
    }

    /// `leading` before the title, such as an avatar.
    pub fn leading(self, leading: El) -> Self {
        Self {
            leading: Some(leading),
            ..self
        }
    }

    /// `under` below the title and its line, such as a command to copy.
    pub fn under(self, under: impl IntoIterator<Item = El>) -> Self {
        Self {
            under: under.into_iter().collect(),
            ..self
        }
    }

    /// `trailing` at the row's end, such as a switch or a button.
    pub fn trailing(self, trailing: El) -> Self {
        Self {
            end: End::Control(trailing),
            ..self
        }
    }

    /// `value`, a text keyed `key` in the muted ink and tabular figures, at the row's end: a fact
    /// the user can't change. Cut short in a narrow row, its tooltip shows it whole.
    pub fn fact(self, key: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            end: End::Fact(key.into(), value.into()),
            ..self
        }
    }

    /// Draws it across its card.
    pub fn build(self, k: &Kit) -> El {
        let Self {
            key,
            title,
            title_help,
            line,
            leading,
            under,
            end,
        } = self;
        let name = text(title.as_str())
            .key(format!("{key}-title"))
            .font(style::TITLE_SM)
            .color(k.c.text_base)
            .truncate()
            .min_w(0.0);
        let name = match title_help {
            Some(help) => name.help(help),
            None => name,
        };
        let line = match line {
            Line::None => None,
            Line::Text(detail) => Some(
                text(detail.as_str())
                    .key(format!("{key}-detail"))
                    .font(style::CAPTION)
                    .color(k.c.text_muted)
                    .truncate()
                    .min_w(0.0)
                    .help(detail),
            ),
            Line::Own(line) => Some(line),
        };
        let end = match end {
            End::None => None,
            End::Control(control) => Some(control),
            End::Fact(key, value) => Some(
                text(value.as_str())
                    .key(key)
                    .font(style::BODY_SM.features(TABULAR))
                    .color(k.c.text_muted)
                    .truncate()
                    .shrink()
                    .min_w(0.0)
                    .help(value),
            ),
        };
        let body = col()
            .grow(1.0)
            .shrink()
            .min_w(0.0)
            .gap(space::XXS)
            .child(name)
            .children(line)
            .children(under);
        row()
            .key(key)
            .role("group")
            .label(title)
            .w_full()
            .min_h(space::LIST_ROW)
            .px(space::LG)
            .py(space::MD)
            .gap(space::LG)
            .items_center()
            .children(leading)
            .child(body)
            .children(end)
    }
}

#[cfg(test)]
mod tests {
    use super::ListRow;
    use crate::kit::kit;
    use crate::testing::drawn;
    use crate::tokens::space;
    use rune::{El, ElementInfo, col, text};
    use rune_kit::{Button, Kit};

    const DETAIL: &str = "SkillBinder can save changes to the library folder, wherever it is.";

    fn rows(k: &Kit) -> El {
        let full = ListRow::new("full", "Storage")
            .leading(text("logo").key("media"))
            .detail(DETAIL)
            .under([text("under").key("under")])
            .trailing(Button::new("Reveal").build(k).key("control"));
        let own = ListRow::new("own", "Library folder")
            .title_help("Where your skills live")
            .line(text("~/skills").key("path"));
        col()
            .w_full()
            .child(
                ListRow::new("bare", "Version")
                    .fact("fact", "0.2.0")
                    .build(k),
            )
            .child(own.build(k))
            .child(full.build(k))
    }

    fn find(elements: &[ElementInfo], key: &str) -> ElementInfo {
        let found = elements.iter().find(|e| e.key.as_deref() == Some(key));
        found.cloned().unwrap_or_else(|| panic!("{key} is missing"))
    }

    #[test]
    fn a_row_is_a_group_named_by_its_title_with_each_part_in_its_place_in_both_modes() {
        for dark in [false, true] {
            let k = kit(dark);
            let elements = drawn(rows, dark);
            let shown = |key: &str| find(&elements, key);
            for (key, title) in [
                ("bare", "Version"),
                ("own", "Library folder"),
                ("full", "Storage"),
            ] {
                let row = shown(key);
                assert_eq!(row.role, "group");
                assert_eq!(row.accessible_name.as_deref(), Some(title));
                assert!(row.rect[3] >= space::LIST_ROW, "{key} is a row tall");
                let title_text = shown(&format!("{key}-title"));
                assert_eq!(title_text.text.as_deref(), Some(title));
            }
            assert!(
                elements
                    .iter()
                    .all(|e| e.key.as_deref() != Some("bare-detail"))
            );
            assert_eq!(shown("path").text.as_deref(), Some("~/skills"));
            let help = shown("own-title").help;
            assert_eq!(help.as_deref(), Some("Where your skills live"));
            let fact = shown("fact");
            assert_eq!(fact.text.as_deref(), Some("0.2.0"));
            assert_eq!(fact.text_color, Some(k.c.text_muted));
            let detail = shown("full-detail");
            assert_eq!(detail.text_color, Some(k.c.text_muted));
            assert_eq!(
                detail.help.as_deref(),
                Some(DETAIL),
                "cut short, it reads whole"
            );
            let (left, top) = (|key| shown(key).rect[0], |key| shown(key).rect[1]);
            assert!(left("bare-title") < left("fact"));
            assert!(left("media") < left("full-title"));
            assert!(left("full-title") < left("control"));
            assert!(top("full-title") < top("full-detail"));
            assert!(top("full-detail") < top("under"));
            let end = shown("control").rect[0] + shown("control").rect[2];
            assert!(end <= shown("full").rect[2], "the control stays in the row");
        }
    }
}
