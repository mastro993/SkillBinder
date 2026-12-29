//! Molecule. A flat card of rows: a `border` outline rounded `lg`, its rows kept inside the
//! rounded corners and parted by Kit's divider in `hairline`, inset by the rows' padding.

use crate::tokens::{radius, space};
use rune::{El, col, row};
use rune_kit::{Divider, Kit};

/// `rows` in one card, in order.
pub fn card_list(rows: impl IntoIterator<Item = El>, k: &Kit) -> El {
    let divider = || {
        let rule = Divider::horizontal().build(k).fill(k.c.border_muted);
        row().w_full().px(space::LG).child(rule)
    };
    let parted = rows.into_iter().enumerate().flat_map(|(index, shown)| {
        let before = (index > 0).then(divider);
        before.into_iter().chain([shown])
    });
    col()
        .w_full()
        .radius(radius::LG)
        .clip_rounded(radius::LG)
        .border(1.0, k.c.border_weak)
        .children(parted)
}

#[cfg(test)]
mod tests {
    use super::card_list;
    use crate::testing::drawn;
    use rune::{el, text};
    use rune_kit::Kit;

    fn three(k: &Kit) -> rune::El {
        let rows = ["sql-review", "pdf-tools", "tailwind-helper"].map(|slug| text(slug).key(slug));
        card_list(rows, k).key("list")
    }

    #[test]
    fn rows_keep_their_order_parted_by_one_divider_each_in_both_modes() {
        for dark in [false, true] {
            let elements = drawn(three, dark);
            let shown: Vec<_> = elements.iter().filter_map(|e| e.text.clone()).collect();
            assert_eq!(shown, ["sql-review", "pdf-tools", "tailwind-helper"]);
            let dividers = elements.iter().filter(|e| e.role == "separator").count();
            assert_eq!(dividers, 2, "only between rows");
            let list = elements.iter().find(|e| e.key.as_deref() == Some("list"));
            assert!(list.is_some_and(|list| list.radius > 0.0), "rounded");
        }
    }

    #[test]
    fn one_row_has_no_divider() {
        let elements = drawn(|k| card_list([el().key("only")], k), false);
        assert!(elements.iter().all(|e| e.role != "separator"));
    }
}
