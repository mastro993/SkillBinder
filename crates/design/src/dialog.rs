//! Dialog sizes (`DESIGN.md` § Layout): a picker or a long list takes most of the window.

/// The share of the window's width and height a window-sized dialog takes.
const WINDOW_SHARE: (f32, f32) = (0.92, 0.9);

/// The width and height of a window-sized dialog in a window `size` wide and tall.
pub fn window_sized((width, height): (f32, f32)) -> (f32, f32) {
    (width * WINDOW_SHARE.0, height * WINDOW_SHARE.1)
}

#[cfg(test)]
mod tests {
    use super::window_sized;

    #[test]
    fn a_window_sized_dialog_leaves_a_margin_of_the_window_around_it() {
        assert_eq!(window_sized((1000.0, 800.0)), (920.0, 720.0));
    }
}
