//! Dragging one item of a run to a new place along one axis. Once the dragged item's middle
//! passes a neighbour's, the run shows the order a drop would save, and the dragged item follows
//! the pointer over the slot it would land in. Releasing it saves that order, which shows until
//! the save lands; a refused save, Escape, or a release where it started goes back to the stored
//! order. Library's folder tabs and the sidebar's presets and workspaces use it.

use rune::{Cursor, El};

/// Where an item lies along the run's axis: where it starts and how long it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Span {
    pub start: f32,
    pub len: f32,
}

impl Span {
    /// The span of `rect`, `[x, y, w, h]`, along the horizontal axis.
    pub(crate) fn across(rect: [f32; 4]) -> Self {
        Self {
            start: rect[0],
            len: rect[2],
        }
    }

    /// The span of `rect`, `[x, y, w, h]`, along the vertical axis.
    pub(crate) fn down(rect: [f32; 4]) -> Self {
        Self {
            start: rect[1],
            len: rect[3],
        }
    }

    fn middle(self) -> f32 {
        self.start + self.len / 2.0
    }
}

/// A run's drag, and the order it shows in place of the stored one.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Reorder<K> {
    /// The order shown in place of the stored one: the drag's, then its save's.
    shown: Option<Vec<K>>,
    drag: Option<Dragged<K>>,
}

impl<K> Default for Reorder<K> {
    fn default() -> Self {
        Self {
            shown: None,
            drag: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Dragged<K> {
    key: K,
    /// Every item's span as the drag started, in the stored order.
    spans: Vec<(K, Span)>,
    /// How far the pointer has travelled along the axis since the press.
    travel: f32,
}

impl<K: Clone + PartialEq> Reorder<K> {
    /// The order to draw: the drag's or its save's while it holds exactly `stored`'s items,
    /// otherwise `stored`.
    pub(crate) fn order(&self, stored: &[K]) -> Vec<K> {
        match &self.shown {
            Some(shown)
                if shown.len() == stored.len() && stored.iter().all(|key| shown.contains(key)) =>
            {
                shown.clone()
            }
            _ => stored.to_vec(),
        }
    }

    /// How far to draw `key` from `slot`, where its slot starts now: with the pointer while it is
    /// dragged, otherwise not at all.
    pub(crate) fn offset(&self, key: &K, slot: f32) -> f32 {
        let Some(drag) = self.drag.as_ref().filter(|drag| &drag.key == key) else {
            return 0.0;
        };
        let start = drag
            .spans
            .iter()
            .find_map(|(item, span)| (item == key).then_some(span.start));
        start.map_or(0.0, |start| start + drag.travel - slot)
    }

    /// `item`, the element of `key`, under a closed hand once the pointer drags it.
    pub(crate) fn grabbed(&self, key: &K, item: El) -> El {
        match &self.drag {
            Some(drag) if &drag.key == key && drag.travel != 0.0 => item.cursor(Cursor::Grabbing),
            _ => item,
        }
    }

    /// The pointer pressed `key`, when the run's items lie at `spans`, in the stored order.
    pub(crate) fn start(&mut self, key: K, spans: Vec<(K, Span)>) {
        if spans.iter().any(|(item, _)| item == &key) {
            self.drag = Some(Dragged {
                key,
                spans,
                travel: 0.0,
            });
        }
    }

    /// The pointer has travelled `travel` since the press: the run shows the order a drop would
    /// save, the dragged item among the others by where its middle is.
    pub(crate) fn follow(&mut self, travel: f32) {
        let Some(drag) = &mut self.drag else {
            return;
        };
        drag.travel = travel;
        let Some(span) = drag
            .spans
            .iter()
            .find_map(|(item, span)| (item == &drag.key).then_some(*span))
        else {
            return;
        };
        let middle = span.middle() + travel;
        let others: Vec<&(K, Span)> = drag
            .spans
            .iter()
            .filter(|(item, _)| item != &drag.key)
            .collect();
        let before = others
            .iter()
            .filter(|(_, other)| other.middle() < middle)
            .count();
        let mut order: Vec<K> = others.into_iter().map(|(item, _)| item.clone()).collect();
        order.insert(before, drag.key.clone());
        self.shown = Some(order);
    }

    /// The pointer let go, or the drag was `cancelled`: the order to save, while it differs from
    /// the stored one, which shows until [`Self::settle`].
    pub(crate) fn release(&mut self, cancelled: bool) -> Option<Vec<K>> {
        let drag = self.drag.take()?;
        let stored: Vec<K> = drag.spans.into_iter().map(|(item, _)| item).collect();
        match self.shown.take() {
            Some(order) if !cancelled && order != stored => {
                self.shown = Some(order.clone());
                Some(order)
            }
            _ => None,
        }
    }

    /// The save landed or was refused: the stored order shows again.
    pub(crate) fn settle(&mut self) {
        if self.drag.is_none() {
            self.shown = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Reorder, Span};

    /// Three tabs, 40 points wide, 10 apart.
    fn spans() -> Vec<(&'static str, Span)> {
        ["a", "b", "c"]
            .into_iter()
            .zip([0.0, 50.0, 100.0])
            .map(|(key, start)| (key, Span { start, len: 40.0 }))
            .collect()
    }

    #[test]
    fn the_order_follows_the_dragged_middle_past_its_neighbours() {
        let stored = ["a", "b", "c"];
        let mut reorder = Reorder::default();
        reorder.start("a", spans());
        reorder.follow(45.0);
        assert_eq!(reorder.order(&stored), stored, "short of b's middle");
        reorder.follow(55.0);
        assert_eq!(reorder.order(&stored), ["b", "a", "c"]);
        reorder.follow(120.0);
        assert_eq!(reorder.order(&stored), ["b", "c", "a"]);
        assert_eq!(reorder.offset(&"a", 100.0), 20.0, "it follows the pointer");
        assert_eq!(reorder.offset(&"b", 0.0), 0.0);
        assert_eq!(reorder.release(false), Some(vec!["b", "c", "a"]));
        assert_eq!(reorder.order(&stored), ["b", "c", "a"], "shown while saved");
        reorder.settle();
        assert_eq!(reorder.order(&stored), stored);
    }

    #[test]
    fn a_drop_where_it_started_or_a_cancelled_drag_saves_nothing() {
        let stored = ["a", "b", "c"];
        let mut reorder = Reorder::default();
        reorder.start("b", spans());
        reorder.follow(10.0);
        assert_eq!(reorder.release(false), None);
        reorder.start("b", spans());
        reorder.follow(-60.0);
        assert_eq!(reorder.release(true), None);
        assert_eq!(reorder.order(&stored), stored);
    }

    #[test]
    fn a_shown_order_that_no_longer_holds_the_stored_items_gives_way() {
        let mut reorder = Reorder::default();
        reorder.start("a", spans());
        reorder.follow(60.0);
        let _ = reorder.release(false);
        assert_eq!(reorder.order(&["a", "b", "c", "d"]), ["a", "b", "c", "d"]);
    }
}
