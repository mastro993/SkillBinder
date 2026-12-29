//! What preset and workspace rows share: a name field in a row's place, or after the rows for a
//! new one, and the drag that moves a row up or down its section. Rename in a row's menu opens
//! the field; Enter saves, and Escape or leaving the field cancels. Releasing a drag saves the
//! order, which shows until the save lands.

use crate::reorder::{Reorder, Span};
use crate::state::State;
use rune::{Color, Cx, Drag, El, Icon, Phase, TextEdit, Tx, icon, row};
use skillbinder_design::sidebar::INSET;
use skillbinder_design::tokens::{icon as glyph, space};

/// A section's name field and drag.
pub(super) struct Rows<K> {
    pub(super) edit: Option<Edit<K>>,
    pub(super) name: TextEdit,
    /// A new row, by name, and the row it follows, or none for the end, until the snapshot holds
    /// it.
    pub(super) creating: Option<(String, Option<K>)>,
    /// A row's new name, shown in place of its stored one while it saves.
    pub(super) renamed: Option<(K, String)>,
    pub(super) order: Reorder<K>,
}

impl<K: PartialEq> Rows<K> {
    /// The name row `id` shows: its new name while it saves, or `stored`.
    pub(super) fn name<'a>(&'a self, id: &K, stored: &'a str) -> &'a str {
        match &self.renamed {
            Some((renamed, name)) if renamed == id => name,
            _ => stored,
        }
    }
}

impl<K> Default for Rows<K> {
    fn default() -> Self {
        Self {
            edit: None,
            name: TextEdit::default(),
            creating: None,
            renamed: None,
            order: Reorder::default(),
        }
    }
}

/// What the name field names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Edit<K> {
    Create,
    Rename(K),
}

/// Opens `rows`' name field for `edit`, holding `name` and focused by its key `field`, unless
/// anything blocks. It closes the open row menu.
pub(super) fn open<K>(
    s: &mut State,
    rows: fn(&mut State) -> Option<&mut Rows<K>>,
    field: &'static str,
    edit: Edit<K>,
    name: String,
    tx: &mut Tx,
) {
    if s.gate.blocked(&s.snapshot) {
        return;
    }
    if let Some(window) = &mut s.window {
        window.sidebar.menu = None;
    }
    if let Some(rows) = rows(s) {
        rows.edit = Some(edit);
        rows.name = TextEdit::new(name);
        tx.focus(field, true);
        tx.scroll_into_view(field);
    }
}

/// A name field in a row's place: the row's glyph, then the field.
pub(super) fn field_row(key: &str, glyph_of: El, field: El) -> El {
    row()
        .key(format!("{key}-row"))
        .w_full()
        .px(INSET)
        .gap(space::SM)
        .items_center()
        .child(glyph_of)
        .child(field)
}

/// A count as the app shows it, with a comma between each group of three digits.
pub(crate) fn count(value: usize) -> String {
    let digits = value.to_string();
    let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    grouped
}

/// A row's glyph in `tint`.
pub(super) fn row_glyph(art: &'static Icon, tint: Color) -> El {
    icon(art, glyph::MD).color(tint).a11y_hidden()
}

/// The spans every stored row lies at, in `ids`' order, while each has a place.
pub(super) fn spans<K: Clone>(
    ids: &[K],
    key: impl Fn(&K) -> String,
    cx: &Cx<State>,
) -> Option<Vec<(K, Span)>> {
    ids.iter()
        .map(|id| Some((id.clone(), Span::down(cx.layout(&key(id))?))))
        .collect()
}

/// The row's part in a drag: it starts the drag, follows the pointer, and returns the order the
/// release leaves, unless the drag was cancelled, anything blocks, or a row has no place.
pub(super) fn drag<K: Clone + PartialEq>(
    s: &mut State,
    rows: fn(&mut State) -> Option<&mut Rows<K>>,
    id: &K,
    drag: &Drag,
    spans: Option<&[(K, Span)]>,
) -> Option<Vec<K>> {
    let blocked = s.gate.blocked(&s.snapshot);
    let order = &mut rows(s)?.order;
    match (drag.phase, spans) {
        (Phase::Down, Some(spans)) if !blocked => {
            order.start(id.clone(), spans.to_vec());
            None
        }
        (Phase::Down, _) => None,
        (Phase::Move, _) => {
            order.follow(drag.dy);
            None
        }
        (Phase::Up, _) => order.release(drag.cancelled || drag.escaped),
    }
}

/// The saved order landed or was refused: the stored order shows again.
pub(super) fn settle<K: Clone + PartialEq>(
    s: &mut State,
    rows: fn(&mut State) -> Option<&mut Rows<K>>,
) {
    if let Some(rows) = rows(s) {
        rows.order.settle();
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn counts_group_thousands() {
        let shown = [0, 12, 999, 1_000, 12_345, 1_234_567].map(super::count);
        assert_eq!(shown, ["0", "12", "999", "1,000", "12,345", "1,234,567"]);
    }
}
