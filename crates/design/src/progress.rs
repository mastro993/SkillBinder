//! The progress strip and the copies review in points: layout measured from the approved progress
//! prototype, variant D (`docs/design/scoped-pages/prototypes/progress.html`).

use crate::tokens::space;

/// Height of the strip's pill.
pub const PILL_HEIGHT: f32 = 34.0;
/// Distance from the window's top edge to the pill.
pub const PILL_TOP: f32 = 10.0;
/// Thickness of the progress line along the pill's bottom edge.
pub const LINE: f32 = space::XXS;
/// Narrowest the percent is drawn, so the pill keeps its width as the figure grows.
pub const PERCENT_MIN: f32 = space::XXXL;
/// Width of the review list.
pub const REVIEW_WIDTH: f32 = 420.0;

/// `percent` as the share of the progress line that is done, from 0 to 1.
pub fn share(percent: u8) -> f32 {
    f32::from(percent.min(100)) / 100.0
}

#[cfg(test)]
mod tests {
    use super::share;

    #[test]
    fn the_share_runs_from_none_to_all_of_the_line() {
        assert_eq!(share(0), 0.0);
        assert_eq!(share(50), 0.5);
        assert_eq!(share(100), 1.0);
        assert_eq!(share(130), 1.0);
    }
}
