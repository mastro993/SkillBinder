//! Dialog sizes (`DESIGN.md` § Layout): a picker or a long list takes most of the window, and a
//! short question little of it.

/// Width of the search field in a window-sized dialog, measured from the approved skill picker
/// and import prototypes.
pub const SEARCH_WIDTH: f32 = 280.0;
/// Width of a prompt whose question and choices are short.
pub const PROMPT_WIDTH: f32 = 320.0;
/// Width of a confirmation, whose question names what it acts on.
pub const CONFIRM_WIDTH: f32 = 420.0;
/// The share of the window's width and height a window-sized dialog takes.
const WINDOW_SHARE: (f32, f32) = (0.92, 0.9);
/// The share of its dialog's width the skill picker's Selected pane takes, measured from its
/// approved prototype.
const SELECTED_SHARE: f32 = 0.38;

/// The width and height of a window-sized dialog in a window `size` wide and tall.
pub fn window_sized((width, height): (f32, f32)) -> (f32, f32) {
    (width * WINDOW_SHARE.0, height * WINDOW_SHARE.1)
}

/// The width of the Selected pane in a skill picker `dialog` points wide.
pub fn selected_width(dialog: f32) -> f32 {
    dialog * SELECTED_SHARE
}

#[cfg(test)]
mod tests {
    use super::window_sized;

    #[test]
    fn a_window_sized_dialog_leaves_a_margin_of_the_window_around_it() {
        assert_eq!(window_sized((1000.0, 800.0)), (920.0, 720.0));
    }
}
